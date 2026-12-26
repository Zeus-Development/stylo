/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! VIPER-PATCH(animation-sample-values): an animation sample that moved
//! only the time sets the animated values on the element's last style,
//! without a cascade.
//!
//! A servo build samples animations in a normal traversal
//! (`animation-sample-replacements`): the animation replacement hints swap the
//! element's transitions and animations levels for the set's values at the
//! context's time, then the whole element cascades again. When the time alone
//! moved, every other input of that cascade is the last one's, so its result
//! is the last style with the animated longhands computed anew. Here that
//! style is built directly: the last style's structs, with each declaration
//! of the new animations level applied through the longhand's own cascade
//! function (`CASCADE_PROPERTY`), the computation the cascade itself runs,
//! and the new rule node.
//!
//! Each of these must hold, or the element cascades as before:
//!
//! - the hint holds the animation replacements and nothing else, as
//!   `finish_restyle`'s `levels_replaced` reads it: no matching, no
//!   recascade, no style attribute, so neither the rules below the animations
//!   level nor the parent's style changed in a way the element reads;
//! - the element has a last primary style with a rule node, no visited style
//!   and no eager pseudo-element style (those cascade from the new primary)
//!   but a `::selection` one that the new primary style leaves as it is
//!   ([`selection_stays`], VIPER-PATCH(selection-sample-values)): one
//!   `::selection` rule in a sheet gives every element of a page such a
//!   style, and it runs no animation of its own;
//! - the last style read no input that no hint follows (font metrics,
//!   container sizes, tree-counting functions, `attr()`), as
//!   `keep_old_style` requires;
//! - neither rule node holds a transitions level, and both animations levels
//!   declare the same longhands, all in [`SAMPLED`]: longhands no other
//!   longhand computes from, so the rest of the style stays. `font-size`
//!   (`em`), `color` (`currentcolor`), `line-height` (`lh`),
//!   `writing-mode`, `direction`, `zoom`, the `font-*` longhands (`ex`,
//!   `ch`) and custom properties are never in it;
//! - no important declaration of the rule node declares one of them;
//! - `opacity` is not zero before or after, since the style adjuster marks a
//!   zero-opacity subtree in the flags the children inherit.
//!
//! In every build with debug assertions, and with the feature
//! `keep-old-style-checked` in any build, each such style is cascaded anyway
//! and must have the cascade's values ([`checked`]).

use crate::computed_value_flags::ComputedValueFlags;
use crate::context::{ElementCascadeInputs, StyleContext, TreeCountingCaches};
use crate::data::{EagerPseudoStyles, ElementData}; // VIPER-PATCH(selection-sample-values)
use crate::dom::{DummyElementContext, TElement};
use crate::properties::{
    ComputedValues, LonghandId, LonghandIdSet, PropertyDeclaration, PropertyDeclarationBlock,
    PropertyDeclarationId, StyleBuilder, CASCADE_PROPERTY,
};
use crate::rule_cache::RuleCacheConditions;
use crate::rule_tree::{CascadeOrigin, StrongRuleNode};
use crate::selector_parser::PseudoElement; // VIPER-PATCH(selection-sample-values)
use crate::shared_lock::StylesheetGuards;
use crate::stylesheets::container_rule::ContainerSizeQuery;
use crate::style_resolver::{PrimaryStyle, ResolvedElementStyles, ResolvedStyle};
use crate::values::computed::Context;
use servo_arc::Arc;
use std::cell::Cell;

/// The longhands a sample may set without a cascade: no other longhand's
/// computed value reads them.
const SAMPLED: [LonghandId; 5] = [
    LonghandId::Opacity,
    LonghandId::Transform,
    LonghandId::Translate,
    LonghandId::Rotate,
    LonghandId::Scale,
];

thread_local! {
    static SAMPLED_COUNT: Cell<usize> = const { Cell::new(0) };
}

/// The elements on this thread whose sample set the animated values without a
/// cascade since the last call, which starts the count again.
pub fn take_sampled() -> usize {
    SAMPLED_COUNT.with(|n| n.replace(0))
}

/// The styles of the element whose `data` holds the animation replacements
/// alone, built from its last style and `inputs` (its new rule nodes, after
/// `replace_rules`), when the module's conditions hold.
pub(crate) fn without_cascade<E: TElement>(
    context: &StyleContext<E>,
    data: &ElementData,
    inputs: &ElementCascadeInputs,
) -> Option<ResolvedElementStyles> {
    let hint = data.hint;
    if !hint.has_animation_hint() || hint.has_non_animation_invalidations() {
        return None;
    }
    let old = data.styles.primary.as_ref()?;
    if old.visited_style().is_some() || !reads_hinted_inputs(old) {
        return None;
    }
    // VIPER-PATCH(selection-sample-values): `::selection`'s style may stay.
    let selection = selection_alone(&data.styles.pseudos)?;
    let old_rules = old.rules.as_ref()?;
    let new_rules = inputs.primary.rules.as_ref()?;
    if inputs.primary.visited_rules.is_some() {
        return None;
    }
    let guards = &context.shared.guards;
    let old_set = animated_longhands(old_rules, guards)?;
    let new_block = animations_block(new_rules, guards);
    let new_set = new_block.map_or(Some(LonghandIdSet::new()), |block| sampled_ids(block))?;
    if old_set != new_set || outranked(new_rules, guards, &new_set) {
        return None;
    }
    if old.get_effects().clone_opacity() == 0. {
        return None;
    }
    let style = sampled_style(context, old, new_rules, new_block)?;
    // VIPER-PATCH(selection-sample-values)
    if selection.is_some_and(|selection| !selection_stays(selection, old, &style)) {
        return None;
    }
    SAMPLED_COUNT.with(|n| n.set(n.get() + 1));
    Some(ResolvedElementStyles {
        primary: PrimaryStyle {
            style: ResolvedStyle(style),
            reused_via_rule_node: false,
        },
        pseudos: data.styles.pseudos.clone(), // VIPER-PATCH(selection-sample-values)
        pseudo_flags: None, // VIPER-PATCH(container-query-dependencies)
    })
}

/// VIPER-PATCH(selection-sample-values): the only eager pseudo-element style
/// of `pseudos`, `::selection`'s (`Some(None)` when there is none), or `None`
/// when another pseudo-element has one.
fn selection_alone(pseudos: &EagerPseudoStyles) -> Option<Option<&Arc<ComputedValues>>> {
    let only = (pseudos.as_array().iter().enumerate())
        .all(|(index, style)| style.is_none() || index == PseudoElement::Selection.eager_index());
    only.then(|| pseudos.get(&PseudoElement::Selection))
}

/// VIPER-PATCH(selection-sample-values): whether the `::selection` style
/// `selection` of an element whose primary style goes from `old` to `new`
/// is the one a cascade from `new` gives. Its rules are the same, so only
/// what it reads of `new` can differ: the inherited values, which are equal
/// (`children_follow_without_recascade`), and a property it inherits
/// explicitly or an input no hint follows, which it must not read.
fn selection_stays(selection: &ComputedValues, old: &ComputedValues, new: &ComputedValues) -> bool {
    selection.visited_style().is_none()
        && reads_hinted_inputs(selection)
        && !(selection.flags).contains(ComputedValueFlags::INHERITS_RESET_STYLE)
        && crate::keep_old_style::children_follow_without_recascade(old, new)
}

/// Whether `old` read only inputs whose changes hint the element.
fn reads_hinted_inputs(old: &ComputedValues) -> bool {
    !old.flags.intersects(
        ComputedValueFlags::DEPENDS_ON_SELF_FONT_METRICS
            | ComputedValueFlags::DEPENDS_ON_INHERITED_FONT_METRICS
            | ComputedValueFlags::USES_CONTAINER_UNITS
            | ComputedValueFlags::tree_counting_function_flags(),
    ) && !old.attribute_references.is_some()
}

/// The declaration block of `rules`' animations level, if it has one.
fn animations_block<'a>(
    rules: &'a StrongRuleNode,
    guards: &'a StylesheetGuards,
) -> Option<&'a PropertyDeclarationBlock> {
    level_block(rules, guards, CascadeOrigin::Animations)
}

fn level_block<'a>(
    rules: &'a StrongRuleNode,
    guards: &'a StylesheetGuards,
    origin: CascadeOrigin,
) -> Option<&'a PropertyDeclarationBlock> {
    rules
        .self_and_ancestors()
        .find(|node| node.cascade_level().origin() == origin)
        .and_then(|node| node.style_source())
        .map(|source| source.read(guards.author))
}

/// The longhands `rules`' animations level declares, all in [`SAMPLED`], or
/// `None` when it declares another or the rules hold a transitions level.
fn animated_longhands(rules: &StrongRuleNode, guards: &StylesheetGuards) -> Option<LonghandIdSet> {
    if level_block(rules, guards, CascadeOrigin::Transitions).is_some() {
        return None;
    }
    animations_block(rules, guards).map_or(Some(LonghandIdSet::new()), sampled_ids)
}

fn sampled_ids(block: &PropertyDeclarationBlock) -> Option<LonghandIdSet> {
    let mut set = LonghandIdSet::new();
    for declaration in block.declarations() {
        match declaration.id() {
            PropertyDeclarationId::Longhand(id) if SAMPLED.contains(&id) => set.insert(id),
            _ => return None,
        }
    }
    Some(set)
}

/// Whether an important declaration of `rules`, or a transitions level,
/// declares one of `longhands`, so that the animations level does not decide
/// it.
fn outranked(rules: &StrongRuleNode, guards: &StylesheetGuards, longhands: &LonghandIdSet) -> bool {
    rules.self_and_ancestors().any(|node| {
        let level = node.cascade_level();
        if level.origin() == CascadeOrigin::Transitions {
            return true;
        }
        if !level.is_important() {
            return false;
        }
        node.style_source().is_some_and(|source| {
            source
                .read(level.guard(guards))
                .declaration_importance_iter()
                .any(|(declaration, importance)| {
                    importance.important() && declares(declaration, longhands)
                })
        })
    })
}

fn declares(declaration: &PropertyDeclaration, longhands: &LonghandIdSet) -> bool {
    match declaration.id() {
        PropertyDeclarationId::Longhand(id) => longhands.contains(id),
        PropertyDeclarationId::Custom(_) => false,
    }
}

/// `old` with `rules` and each declaration of `block` applied by its
/// longhand's cascade function, as the cascade applies the animations level;
/// `None` when the new `opacity` is zero.
fn sampled_style<E: TElement>(
    context: &StyleContext<E>,
    old: &Arc<ComputedValues>,
    rules: &StrongRuleNode,
    block: Option<&PropertyDeclarationBlock>,
) -> Option<Arc<ComputedValues>> {
    let stylist = context.shared.stylist;
    let mut builder = StyleBuilder::for_derived_style(stylist.device(), Some(stylist), old, None);
    builder.rules = Some(rules.clone());
    builder.attribute_references = old.attribute_references.clone();
    let mut conditions = RuleCacheConditions::default();
    let mut tree_counting_caches = TreeCountingCaches::default();
    let mut computed = Context::new_for_animation(
        builder,
        stylist.quirks_mode(),
        &mut conditions,
        ContainerSizeQuery::none(),
        &DummyElementContext,
        &mut tree_counting_caches,
    );
    // The cascade's computation, not an animation's (`opacity` clamps).
    computed.for_animation = false;
    for declaration in block.map_or(&[][..], |block| block.declarations()) {
        let PropertyDeclarationId::Longhand(id) = declaration.id() else {
            return None;
        };
        debug_assert!(SAMPLED.contains(&id));
        // SAFETY: `CASCADE_PROPERTY[id]` takes a declaration of `id`.
        unsafe { (CASCADE_PROPERTY[id as usize])(declaration, &mut computed) };
    }
    let style = computed.builder.build();
    (style.get_effects().clone_opacity() != 0.).then_some(style)
}

/// The checked mode: the sampled style must have the values the cascade gives
/// (`keep_old_style::checked`'s comparison).
#[cfg(any(debug_assertions, feature = "keep-old-style-checked"))]
pub mod checked {
    use crate::style_resolver::ResolvedElementStyles;

    /// Checks `sampled`, built without a cascade, against `cascaded`: the
    /// same rules and values, and the same eager pseudo-element styles.
    pub(crate) fn check(sampled: &ResolvedElementStyles, cascaded: &ResolvedElementStyles) {
        let (style, expected) = (sampled.primary_style(), cascaded.primary_style());
        if style.rules != expected.rules {
            crate::keep_old_style::checked::mismatch(format!(
                "sampled style's rules differ from the cascade's: {style:?}"
            ));
            return;
        }
        // VIPER-PATCH(selection-sample-values): the kept `::selection` style.
        let (kept, cascaded) = (sampled.pseudos.as_array(), cascaded.pseudos.as_array());
        for (kept, cascaded) in kept.iter().zip(cascaded) {
            match (kept, cascaded) {
                (None, None) => {},
                (Some(kept), Some(cascaded)) if kept.rules == cascaded.rules => {
                    crate::keep_old_style::checked::compare_values("sampled", kept, cascaded);
                },
                _ => crate::keep_old_style::checked::mismatch(format!(
                    "sampled element's pseudo-elements differ from the cascade's: {style:?}"
                )),
            }
        }
        crate::keep_old_style::checked::compare_values("sampled", style, expected);
    }
}
