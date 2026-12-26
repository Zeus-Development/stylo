/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Style resolution for a given element or pseudo-element.

use crate::applicable_declarations::ApplicableDeclarationList;
use crate::computed_value_flags::ComputedValueFlags;
use crate::context::{CascadeInputs, ElementCascadeInputs, StyleContext};
use crate::data::{EagerPseudoStyles, ElementStyles};
use crate::dom::{TElement, TNode};
use crate::matching::MatchMethods;
use crate::properties::longhands::display::computed_value::T as Display;
use crate::properties::{ComputedValues, FirstLineReparenting};
use crate::properties::{LonghandId, PropertyDeclaration, PropertyDeclarationId};
use crate::rule_tree::{RuleCascadeFlags, RuleTree, StrongRuleNode};
use crate::selector_parser::{PseudoElement, SelectorImpl};
use crate::shared_lock::StylesheetGuards;
use crate::stylist::RuleInclusion;
use log::Level::Trace;
use selectors::matching::{
    MatchingContext, MatchingForInvalidation, MatchingMode, NeedsSelectorFlags, VisitedHandlingMode,
};
#[cfg(feature = "gecko")]
use selectors::parser::PseudoElement as PseudoElementTrait;
use servo_arc::Arc;

/// Whether pseudo-elements should be resolved or not.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PseudoElementResolution {
    /// Only resolve pseudo-styles if possibly applicable.
    IfApplicable,
    /// Force pseudo-element resolution.
    Force,
}

/// A struct that takes care of resolving the style of a given element.
pub struct StyleResolverForElement<'a, 'ctx, 'le, E>
where
    'ctx: 'a,
    'le: 'ctx,
    E: TElement + MatchMethods + 'le,
{
    element: E,
    context: &'a mut StyleContext<'ctx, E>,
    rule_inclusion: RuleInclusion,
    pseudo_resolution: PseudoElementResolution,
    /// VIPER-PATCH(keep-old-style): the element's old styles, when its
    /// rematch alone may decide whether they stay.
    #[cfg(feature = "servo")]
    keep: Option<crate::keep_old_style::OldStyles>,
    /// VIPER-PATCH(container-query-dependencies): the flags the matching of the
    /// element's eager pseudo-elements set so far.
    pseudo_flags: ComputedValueFlags,
    _marker: ::std::marker::PhantomData<&'le E>,
}

struct MatchingResults {
    rule_node: StrongRuleNode,
    flags: ComputedValueFlags,
}

/// A style returned from the resolver machinery.
pub struct ResolvedStyle(pub Arc<ComputedValues>);

impl ResolvedStyle {
    /// Convenience accessor for the style.
    #[inline]
    pub fn style(&self) -> &ComputedValues {
        &self.0
    }
}

/// The primary style of an element or an element-backed pseudo-element.
pub struct PrimaryStyle {
    /// The style itself.
    pub style: ResolvedStyle,
    /// Whether the style was reused from another element via the rule node (see
    /// `StyleSharingCache::lookup_by_rules`).
    pub reused_via_rule_node: bool,
}

/// A set of style returned from the resolver machinery.
pub struct ResolvedElementStyles {
    /// Primary style.
    pub primary: PrimaryStyle,
    /// Pseudo styles.
    pub pseudos: EagerPseudoStyles,
    /// VIPER-PATCH(container-query-dependencies): the matching flags of the eager
    /// pseudo-elements, of those without a style too; `None` when nothing
    /// was matched (a cascade from the old rules).
    pub pseudo_flags: Option<ComputedValueFlags>,
}

impl ResolvedElementStyles {
    /// Convenience accessor for the primary style.
    pub fn primary_style(&self) -> &Arc<ComputedValues> {
        &self.primary.style.0
    }

    /// Convenience mutable accessor for the style.
    pub fn primary_style_mut(&mut self) -> &mut Arc<ComputedValues> {
        &mut self.primary.style.0
    }
}

impl PrimaryStyle {
    /// Convenience accessor for the style.
    pub fn style(&self) -> &ComputedValues {
        &self.style.0
    }
}

impl From<ResolvedElementStyles> for ElementStyles {
    fn from(r: ResolvedElementStyles) -> ElementStyles {
        ElementStyles {
            primary: Some(r.primary.style.0),
            pseudos: r.pseudos,
        }
    }
}

pub(crate) fn with_default_parent_styles<E, F, R>(element: E, f: F) -> R
where
    E: TElement,
    F: FnOnce(Option<&ComputedValues>, Option<&ComputedValues>) -> R,
{
    let parent_el = element.inheritance_parent();
    let parent_data = parent_el.as_ref().and_then(|e| e.borrow_data());
    let parent_style = parent_data.as_ref().map(|d| d.styles.primary());

    let mut layout_parent_el = parent_el;
    let layout_parent_data;
    let mut layout_parent_style = parent_style;
    if parent_style.is_some_and(|s| s.is_display_contents()) {
        layout_parent_el = Some(layout_parent_el.unwrap().layout_parent());
        layout_parent_data = layout_parent_el.as_ref().unwrap().borrow_data().unwrap();
        layout_parent_style = Some(layout_parent_data.styles.primary());
    }

    f(
        parent_style.map(|x| &**x),
        layout_parent_style.map(|s| &**s),
    )
}

fn layout_parent_style_for_pseudo<'a>(
    primary_style: &'a PrimaryStyle,
    layout_parent_style: Option<&'a ComputedValues>,
) -> Option<&'a ComputedValues> {
    if primary_style.style().is_display_contents() {
        layout_parent_style
    } else {
        Some(primary_style.style())
    }
}

/// VIPER-PATCH(eager-pseudo-skip): whether the rules of a `::before` or
/// `::after` can only compute its `content` to `none` or `normal`, so that it
/// generates no box and its style would be dropped after its cascade
/// ([`eager_pseudo_is_definitely_not_generated`]): no declaration of `content`
/// at any origin, importance or layer is anything but those two keywords,
/// written out. Which one wins does not matter then. A value only the cascade
/// can tell (`var()`, `attr()`, `inherit`, `revert`, any CSS-wide keyword)
/// answers no.
fn content_generates_nothing(rules: &StrongRuleNode, guards: &StylesheetGuards) -> bool {
    use crate::values::generics::counters::Content;
    let content = PropertyDeclarationId::Longhand(LonghandId::Content);
    rules.self_and_ancestors().all(|node| {
        let Some(source) = node.style_source() else {
            return true;
        };
        let block = source.read(node.cascade_level().origin().guard(guards));
        !block.contains(content)
            || block.declarations().iter().all(|declaration| match declaration {
                PropertyDeclaration::Content(value) => {
                    matches!(*value, Content::Normal | Content::None)
                },
                other => other.id() != content,
            })
    })
}

fn eager_pseudo_is_definitely_not_generated(
    pseudo: &PseudoElement,
    style: &ComputedValues,
) -> bool {
    if !pseudo.is_before_or_after() {
        return false;
    }

    if style
        .flags
        .intersects(ComputedValueFlags::DISPLAY_OR_CONTENT_DEPEND_ON_INHERITED_STYLE)
    {
        return false;
    }

    // VIPER-PATCH(keyframes-display): a `display: none` its animations may give
    // keeps the style, since dropping it cancels them (CSS Animations 2,
    // "Owning element": only `none` without them ends them), and so does one
    // that names animations, which may start one that displays it. The embedder
    // ends them (`ElementAnimationSet::underlying_display_none`).
    let hidden = style.get_box().clone_display() == Display::None
        && !style.get_ui().specifies_animations()
        && !style.rules().has_animation_or_transition_rules();
    hidden || style.ineffective_content_property()
}

impl<'a, 'ctx, 'le, E> StyleResolverForElement<'a, 'ctx, 'le, E>
where
    'ctx: 'a,
    'le: 'ctx,
    E: TElement + MatchMethods + 'le,
{
    /// Trivially construct a new StyleResolverForElement.
    pub fn new(
        element: E,
        context: &'a mut StyleContext<'ctx, E>,
        rule_inclusion: RuleInclusion,
        pseudo_resolution: PseudoElementResolution,
    ) -> Self {
        debug_assert_eq!(
            element.as_node().depth(),
            context.thread_local.current_dom_depth
        );
        Self {
            element,
            context,
            rule_inclusion,
            pseudo_resolution,
            #[cfg(feature = "servo")]
            keep: None, // VIPER-PATCH(keep-old-style)
            pseudo_flags: ComputedValueFlags::empty(), // VIPER-PATCH(container-query-dependencies)
            _marker: ::std::marker::PhantomData,
        }
    }

    /// VIPER-PATCH(keep-old-style): gives the resolver the element's old
    /// styles, which stay when the rematch gives their rules again
    /// (`crate::keep_old_style`).
    #[cfg(feature = "servo")]
    pub fn keep_old_styles(&mut self, old: Option<crate::keep_old_style::OldStyles>) {
        self.keep = old;
    }

    /// VIPER-PATCH(keep-old-style): the old primary style, when it stays for
    /// `inputs`; with no old style kept, no pseudo-element's stays either.
    #[cfg(feature = "servo")]
    fn kept_primary(&mut self, inputs: &CascadeInputs) -> Option<Arc<ComputedValues>> {
        use crate::keep_old_style::{keeps, Outcome};
        let old = self.keep.as_ref()?.primary.clone();
        if !keeps(&old, inputs, Outcome::Kept) {
            self.keep = None;
            return None;
        }
        #[cfg(all(feature = "servo", any(debug_assertions, feature = "keep-old-style-checked")))]
        {
            use crate::keep_old_style::checked;
            let parents = checked::default_parents(self.element);
            let cascaded = self.cascade_style_and_visited(
                inputs.clone(),
                parents.0.as_deref(),
                parents.1.as_deref(),
                None,
            );
            checked::check(self.element, None, &old, &cascaded.0, &parents);
        }
        Some(old)
    }

    /// VIPER-PATCH(keep-old-style): the old style of `pseudo`, when the
    /// element kept its primary style and the pseudo-element's stays for
    /// `inputs`.
    #[cfg(feature = "servo")]
    fn kept_pseudo(
        &mut self,
        pseudo: &PseudoElement,
        primary: &Arc<ComputedValues>,
        inputs: &CascadeInputs,
        layout_parent_style: Option<&ComputedValues>,
    ) -> Option<Arc<ComputedValues>> {
        let old = self.keep.as_ref()?.pseudo(pseudo, primary, inputs)?;
        #[cfg(all(feature = "servo", any(debug_assertions, feature = "keep-old-style-checked")))]
        {
            let cascaded = self.cascade_style_and_visited(
                inputs.clone(),
                Some(primary),
                layout_parent_style,
                Some(pseudo),
            );
            let parents = (Some(primary.clone()), None);
            crate::keep_old_style::checked::check(self.element, Some(pseudo), &old, &cascaded.0, &parents);
        }
        #[cfg(all(feature = "servo", not(any(debug_assertions, feature = "keep-old-style-checked"))))]
        let _ = layout_parent_style;
        Some(old)
    }

    /// Resolve just the style of a given element.
    pub fn resolve_primary_style(
        &mut self,
        parent_style: Option<&ComputedValues>,
        layout_parent_style: Option<&ComputedValues>,
    ) -> PrimaryStyle {
        let primary_results = self.match_primary(VisitedHandlingMode::AllLinksUnvisited);

        let inside_link = parent_style.is_some_and(|s| s.visited_style().is_some());

        let visited_rules = if self.context.shared.visited_styles_enabled
            && (inside_link || self.element.is_link())
        {
            if self.needs_visited_matching() {
                let visited_matching_results =
                    self.match_primary(VisitedHandlingMode::RelevantLinkVisited);
                Some(visited_matching_results.rule_node)
            } else {
                // Not `None`: the style sharing cache compares these against
                // the candidate's visited rules, which are the same node.
                Some(primary_results.rule_node.clone())
            }
        } else {
            None
        };

        self.cascade_primary_style(
            CascadeInputs {
                rules: Some(primary_results.rule_node),
                visited_rules,
                flags: primary_results.flags,
                included_cascade_flags: RuleCascadeFlags::empty(),
            },
            parent_style,
            layout_parent_style,
        )
    }

    /// Whether matching again with the relevant link treated as visited can give a different rule
    /// node than the pass we already did.
    ///
    /// `:link` and `:visited` only match links, so for anything else other than them (and their
    /// pseudo-elements), this needs a selector testing link state from a position that reaches a
    /// non-link, like `a:visited span`.
    fn needs_visited_matching(&self) -> bool {
        if self.element.is_link() {
            return true;
        }
        if self.element.implemented_pseudo_element().is_some()
            && self
                .element
                .pseudo_element_originating_element()
                .is_some_and(|e| e.is_link())
        {
            return true;
        }
        self.context
            .shared
            .stylist
            .any_applicable_rule_data(self.element, |data| data.has_non_link_visited_dependency())
    }

    fn cascade_primary_style(
        &mut self,
        inputs: CascadeInputs,
        parent_style: Option<&ComputedValues>,
        layout_parent_style: Option<&ComputedValues>,
    ) -> PrimaryStyle {
        // VIPER-PATCH(keep-old-style): the element's own old style first,
        // reused through a rule node if it was: the flag guards cousin
        // sharing (`crate::keep_old_style::OldStyles::reused_via_rule_node`).
        #[cfg(feature = "servo")]
        if let Some(old) = self.kept_primary(&inputs) {
            let reused_via_rule_node = self.keep.as_ref().is_some_and(|k| k.reused_via_rule_node);
            return PrimaryStyle {
                style: ResolvedStyle(old),
                reused_via_rule_node,
            };
        }

        // Before doing the cascade, check the sharing cache and see if we can
        // reuse the style via rule node identity.
        let may_reuse = self.element.matches_user_and_content_rules()
            && parent_style.is_some()
            && inputs.rules.is_some()
            && inputs.included_cascade_flags.is_empty();

        if may_reuse {
            let cached = self.context.thread_local.sharing_cache.lookup_by_rules(
                self.context.shared,
                parent_style.unwrap(),
                &inputs,
                self.element,
                self.context.thread_local.current_dom_depth,
            );
            if let Some(mut primary_style) = cached {
                self.context.thread_local.statistics.styles_reused += 1;
                primary_style.reused_via_rule_node |= true;
                return primary_style;
            }
        }

        // No style to reuse. Cascade the style, starting with visited style
        // if necessary.
        PrimaryStyle {
            style: self.cascade_style_and_visited(
                inputs,
                parent_style,
                layout_parent_style,
                /* pseudo = */ None,
            ),
            reused_via_rule_node: false,
        }
    }

    /// Resolve the style of a given element, and all its eager pseudo-elements.
    pub fn resolve_style(
        &mut self,
        parent_style: Option<&ComputedValues>,
        layout_parent_style: Option<&ComputedValues>,
    ) -> ResolvedElementStyles {
        let primary_style = self.resolve_primary_style(parent_style, layout_parent_style);

        let mut pseudo_styles = EagerPseudoStyles::default();

        if self
            .element
            .implemented_pseudo_element()
            .is_none_or(|p| p.is_element_backed())
        {
            let layout_parent_style_for_pseudo =
                layout_parent_style_for_pseudo(&primary_style, layout_parent_style);
            // VIPER-PATCH(eager-pseudo-skip): no rule names the others, so only
            // their own animations could give them a style.
            let named = self
                .context
                .shared
                .stylist
                .eager_pseudos_with_rules(self.element);
            SelectorImpl::each_eagerly_cascaded_pseudo_element(|pseudo| {
                if named & (1 << pseudo.eager_index()) == 0
                    && self
                        .element
                        .pseudo_animation_rule(self.context.shared, &pseudo)
                        .is_none()
                {
                    return;
                }
                let pseudo_style = self.resolve_pseudo_style(
                    &pseudo,
                    &primary_style,
                    layout_parent_style_for_pseudo,
                );

                if let Some(style) = pseudo_style {
                    if !matches!(self.pseudo_resolution, PseudoElementResolution::Force)
                        && eager_pseudo_is_definitely_not_generated(&pseudo, &style.0)
                    {
                        return;
                    }
                    pseudo_styles.set(&pseudo, style.0);
                }
            })
        }

        ResolvedElementStyles {
            primary: primary_style,
            pseudos: pseudo_styles,
            pseudo_flags: Some(self.pseudo_flags), // VIPER-PATCH(container-query-dependencies)
        }
    }

    /// Resolve an element's styles with the default inheritance parent/layout
    /// parents.
    pub fn resolve_style_with_default_parents(&mut self) -> ResolvedElementStyles {
        with_default_parent_styles(self.element, |parent_style, layout_parent_style| {
            self.resolve_style(parent_style, layout_parent_style)
        })
    }

    /// Cascade a set of rules, using the default parent for inheritance.
    pub fn cascade_style_and_visited_with_default_parents(
        &mut self,
        inputs: CascadeInputs,
    ) -> ResolvedStyle {
        with_default_parent_styles(self.element, |parent_style, layout_parent_style| {
            self.cascade_style_and_visited(
                inputs,
                parent_style,
                layout_parent_style,
                /* pseudo = */ None,
            )
        })
    }

    /// Cascade a set of rules for pseudo element, using the default parent for inheritance.
    pub fn cascade_style_and_visited_for_pseudo_with_default_parents(
        &mut self,
        inputs: CascadeInputs,
        pseudo: &PseudoElement,
        primary_style: &PrimaryStyle,
    ) -> ResolvedStyle {
        with_default_parent_styles(self.element, |_, layout_parent_style| {
            let layout_parent_style_for_pseudo =
                layout_parent_style_for_pseudo(primary_style, layout_parent_style);

            self.cascade_style_and_visited(
                inputs,
                Some(primary_style.style()),
                layout_parent_style_for_pseudo,
                Some(pseudo),
            )
        })
    }

    fn cascade_style_and_visited(
        &mut self,
        inputs: CascadeInputs,
        parent_style: Option<&ComputedValues>,
        layout_parent_style: Option<&ComputedValues>,
        pseudo: Option<&PseudoElement>,
    ) -> ResolvedStyle {
        debug_assert!(pseudo.is_none_or(|p| p.is_eager()));

        let mut conditions = Default::default();
        let values = self.context.shared.stylist.cascade_style_and_visited(
            Some(self.element),
            pseudo,
            &inputs,
            &self.context.shared.guards,
            parent_style,
            layout_parent_style,
            FirstLineReparenting::No,
            /* try_tactic = */ &Default::default(),
            Some(&self.context.thread_local.rule_cache),
            &mut conditions,
            &mut self.context.thread_local.tree_counting_caches,
        );

        self.context.thread_local.rule_cache.insert_if_possible(
            &self.context.shared.guards,
            &values,
            pseudo,
            &inputs,
            &conditions,
        );

        ResolvedStyle(values)
    }

    /// Cascade the element and pseudo-element styles with the default parents.
    pub fn cascade_styles_with_default_parents(
        &mut self,
        inputs: ElementCascadeInputs,
    ) -> ResolvedElementStyles {
        with_default_parent_styles(self.element, move |parent_style, layout_parent_style| {
            let primary_style =
                self.cascade_primary_style(inputs.primary, parent_style, layout_parent_style);

            let mut pseudo_styles = EagerPseudoStyles::default();
            if let Some(mut pseudo_array) = inputs.pseudos.into_array() {
                let layout_parent_style_for_pseudo = if primary_style.style().is_display_contents()
                {
                    layout_parent_style
                } else {
                    Some(primary_style.style())
                };

                for (i, inputs) in pseudo_array.iter_mut().enumerate() {
                    if let Some(inputs) = inputs.take() {
                        let pseudo = PseudoElement::from_eager_index(i);

                        let style = self.cascade_style_and_visited(
                            inputs,
                            Some(primary_style.style()),
                            layout_parent_style_for_pseudo,
                            Some(&pseudo),
                        );

                        if !matches!(self.pseudo_resolution, PseudoElementResolution::Force)
                            && eager_pseudo_is_definitely_not_generated(&pseudo, &style.0)
                        {
                            continue;
                        }

                        pseudo_styles.set(&pseudo, style.0);
                    }
                }
            }

            ResolvedElementStyles {
                primary: primary_style,
                pseudos: pseudo_styles,
                pseudo_flags: None, // VIPER-PATCH(container-query-dependencies)
            }
        })
    }

    fn resolve_pseudo_style(
        &mut self,
        pseudo: &PseudoElement,
        originating_element_style: &PrimaryStyle,
        layout_parent_style: Option<&ComputedValues>,
    ) -> Option<ResolvedStyle> {
        let MatchingResults {
            rule_node,
            mut flags,
        } = self.match_pseudo(
            &originating_element_style.style.0,
            pseudo,
            VisitedHandlingMode::AllLinksUnvisited,
        )?;

        // VIPER-PATCH(eager-pseudo-skip): it generates no box whatever else its
        // rules say, so its style is not computed only to be dropped. A caller
        // that asks for it all the same (`Force`) gets it.
        if pseudo.is_before_or_after()
            && !matches!(self.pseudo_resolution, PseudoElementResolution::Force)
            && content_generates_nothing(&rule_node, &self.context.shared.guards)
        {
            #[cfg(all(feature = "servo", any(debug_assertions, feature = "keep-old-style-checked")))]
            self.check_generates_nothing(
                pseudo,
                rule_node,
                flags,
                originating_element_style,
                layout_parent_style,
            );
            return None;
        }

        let mut visited_rules = None;
        if originating_element_style.style().visited_style().is_some() {
            visited_rules = self
                .match_pseudo(
                    &originating_element_style.style.0,
                    pseudo,
                    VisitedHandlingMode::RelevantLinkVisited,
                )
                .map(|results| {
                    flags |= results.flags;
                    results.rule_node
                });
        }

        let inputs = CascadeInputs {
            rules: Some(rule_node),
            visited_rules,
            flags,
            included_cascade_flags: RuleCascadeFlags::empty(),
        };
        // VIPER-PATCH(keep-old-style): the old pseudo-element style first.
        #[cfg(feature = "servo")]
        if let Some(old) = self.kept_pseudo(
            pseudo,
            &originating_element_style.style.0,
            &inputs,
            layout_parent_style,
        ) {
            return Some(ResolvedStyle(old));
        }
        Some(self.cascade_style_and_visited(
            inputs, // VIPER-PATCH(keep-old-style)
            Some(originating_element_style.style()),
            layout_parent_style,
            Some(pseudo),
        ))
    }

    /// VIPER-PATCH(eager-pseudo-skip): the checked mode cascades a skipped
    /// pseudo-element and requires a `content` that generates nothing.
    #[cfg(all(feature = "servo", any(debug_assertions, feature = "keep-old-style-checked")))]
    fn check_generates_nothing(
        &mut self,
        pseudo: &PseudoElement,
        rules: StrongRuleNode,
        flags: ComputedValueFlags,
        originating_element_style: &PrimaryStyle,
        layout_parent_style: Option<&ComputedValues>,
    ) {
        let inputs = CascadeInputs {
            rules: Some(rules),
            visited_rules: None,
            flags,
            included_cascade_flags: RuleCascadeFlags::empty(),
        };
        let style = self.cascade_style_and_visited(
            inputs,
            Some(originating_element_style.style()),
            layout_parent_style,
            Some(pseudo),
        );
        if !style.0.ineffective_content_property() {
            crate::keep_old_style::checked::mismatch(format!(
                "a skipped {pseudo:?} of {:?} has content",
                self.element
            ));
        }
    }

    fn match_primary(&mut self, visited_handling: VisitedHandlingMode) -> MatchingResults {
        debug!(
            "Match primary for {:?}, visited: {:?}",
            self.element, visited_handling
        );
        let mut applicable_declarations = ApplicableDeclarationList::new();

        let bloom_filter = self.context.thread_local.bloom_filter.filter();
        let selector_caches = &mut self.context.thread_local.selector_caches;
        let mut matching_context = MatchingContext::new_for_visited(
            MatchingMode::Normal,
            Some(bloom_filter),
            selector_caches,
            visited_handling,
            self.context.shared.quirks_mode(),
            NeedsSelectorFlags::Yes,
            MatchingForInvalidation::No,
        );

        let stylist = &self.context.shared.stylist;
        // Compute the primary rule node.
        stylist.push_applicable_declarations(
            self.element,
            None,
            self.element.style_attribute(),
            self.element.smil_override(),
            self.element.animation_declarations(self.context.shared),
            self.rule_inclusion,
            &mut applicable_declarations,
            &mut matching_context,
        );

        let rule_node = stylist
            .rule_tree()
            .compute_rule_node(&mut applicable_declarations, &self.context.shared.guards);

        if log_enabled!(Trace) {
            trace!("Matched rules for {:?}:", self.element);
            for rn in rule_node.self_and_ancestors() {
                let source = rn.style_source();
                if source.is_some() {
                    trace!(" > {:?}", source);
                }
            }
        }

        MatchingResults {
            rule_node,
            flags: matching_context.extra_data.cascade_input_flags,
        }
    }

    fn match_pseudo(
        &mut self,
        originating_element_style: &ComputedValues,
        pseudo_element: &PseudoElement,
        visited_handling: VisitedHandlingMode,
    ) -> Option<MatchingResults> {
        debug!(
            "Match pseudo {:?} for {:?}, visited: {:?}",
            self.element, pseudo_element, visited_handling
        );
        debug_assert!(pseudo_element.is_eager());

        let mut applicable_declarations = ApplicableDeclarationList::new();

        let stylist = &self.context.shared.stylist;

        if !self
            .element
            .may_generate_pseudo(pseudo_element, originating_element_style)
        {
            return None;
        }

        let bloom_filter = self.context.thread_local.bloom_filter.filter();
        let selector_caches = &mut self.context.thread_local.selector_caches;

        let mut matching_context = MatchingContext::<'_, E::Impl>::new_for_visited(
            MatchingMode::ForStatelessPseudoElement,
            Some(bloom_filter),
            selector_caches,
            visited_handling,
            self.context.shared.quirks_mode(),
            NeedsSelectorFlags::Yes,
            MatchingForInvalidation::No,
        );
        matching_context.extra_data.originating_element_style = Some(originating_element_style);

        // NB: We handle animation rules for ::before and ::after when
        // traversing them.
        //
        // VIPER-PATCH(pseudo-animation-rule): an element that keeps its
        // pseudo-elements' animations gives them here, so that the
        // pseudo-element's after-change style includes its running
        // animations (CSS Transitions 1 section 3); upstream passed none.
        let animation_declarations = crate::properties::AnimationDeclarations {
            animations: self
                .element
                .pseudo_animation_rule(self.context.shared, pseudo_element),
            transitions: None,
        };
        stylist.push_applicable_declarations(
            self.element,
            Some(pseudo_element),
            None,
            None,
            animation_declarations, // VIPER-PATCH(pseudo-animation-rule)
            self.rule_inclusion,
            &mut applicable_declarations,
            &mut matching_context,
        );

        // VIPER-PATCH(container-query-dependencies): kept with no matching rule too.
        self.pseudo_flags
            .insert(matching_context.extra_data.cascade_input_flags);

        if applicable_declarations.is_empty() {
            return None;
        }

        let rule_node = stylist
            .rule_tree()
            .compute_rule_node(&mut applicable_declarations, &self.context.shared.guards);

        Some(MatchingResults {
            rule_node,
            flags: matching_context.extra_data.cascade_input_flags,
        })
    }

    /// Resolve the starting style by recascading with @starting-style rules included, similar to
    /// how after_change_style works.
    pub fn resolve_starting_style(
        &mut self,
        primary_style: &Arc<ComputedValues>,
    ) -> Option<ResolvedStyle> {
        if !RuleTree::has_starting_style(primary_style.rules()) {
            return None;
        }
        let inputs = CascadeInputs {
            rules: Some(primary_style.rules().clone()),
            visited_rules: primary_style.visited_rules().cloned(),
            flags: primary_style.flags.for_cascade_inputs(),
            included_cascade_flags: RuleCascadeFlags::STARTING_STYLE,
        };
        Some(self.cascade_style_and_visited_with_default_parents(inputs))
    }

    /// If there is no transition rule in the ComputedValues, it returns None.
    pub fn after_change_style(
        &mut self,
        primary_style: &Arc<ComputedValues>,
    ) -> Option<Arc<ComputedValues>> {
        let rule_node = primary_style.rules();
        let without_transition_rules = RuleTree::remove_transition_rule_if_applicable(rule_node);
        if without_transition_rules == *rule_node {
            // We don't have transition rule in this case, so return None to let
            // the caller use the original ComputedValues.
            return None;
        }

        // FIXME(bug 868975): We probably need to transition visited style as well.
        let inputs = CascadeInputs {
            rules: Some(without_transition_rules),
            visited_rules: primary_style.visited_rules().cloned(),
            flags: primary_style.flags.for_cascade_inputs(),
            included_cascade_flags: RuleCascadeFlags::empty(),
        };

        let style = self.cascade_style_and_visited_with_default_parents(inputs);
        Some(style.0)
    }
}

// VIPER-PATCH(eager-pseudo-skip): which rules leave a `::before` without a box
// whatever the cascade does with them.
#[cfg(all(test, feature = "servo"))]
mod eager_pseudo_skip_tests {
    use super::content_generates_nothing;
    use crate::applicable_declarations::CascadePriority;
    use crate::context::QuirksMode;
    use crate::properties::declaration_block::parse_style_attribute;
    use crate::rule_tree::{CascadeLevel, CascadeOrigin, RuleCascadeFlags, RuleTree, StyleSource};
    use crate::shared_lock::{SharedRwLock, StylesheetGuards};
    use crate::stylesheets::{layer_rule::LayerOrder, CssRuleType, UrlExtraData};
    use servo_arc::Arc;

    /// Whether user-agent rules `ua` and author rules `author`, each in
    /// order, generate nothing.
    fn nothing(ua: &[&str], author: &[&str]) -> bool {
        let lock = SharedRwLock::new();
        let url = UrlExtraData::from(url::Url::parse("https://a.test/").expect("a URL"));
        let rules: Vec<_> = [(CascadeOrigin::UA, ua), (CascadeOrigin::Author, author)]
            .into_iter()
            .flat_map(|(origin, blocks)| blocks.iter().map(move |css| (origin, *css)))
            .map(|(origin, css)| {
                let quirks = QuirksMode::NoQuirks;
                let block = parse_style_attribute(css, &url, None, quirks, CssRuleType::Style);
                let level = CascadeLevel::new(origin);
                let flags = RuleCascadeFlags::empty();
                (
                    StyleSource::from_declarations(Arc::new(lock.wrap(block))),
                    CascadePriority::new(level, LayerOrder::root(), flags),
                )
            })
            .collect();
        let guard = lock.read();
        let guards = StylesheetGuards::same(&guard);
        let tree = RuleTree::new();
        let node = tree.insert_ordered_rules_with_important(rules.into_iter(), &guards);
        content_generates_nothing(&node, &guards)
    }

    #[test]
    fn no_content_none_and_normal_generate_nothing() {
        assert!(nothing(&[], &[]));
        assert!(nothing(&["color: red"], &["box-sizing: border-box", "--c: ''"]));
        assert!(nothing(&["content: normal"], &["content: none !important; color: red"]));
        assert!(nothing(&[], &["content: none", "content: normal"]));
    }

    #[test]
    fn any_other_content_at_any_level_is_left_to_the_cascade() {
        for value in [
            "'x'", "''", "counter(a)", "open-quote", "attr(title)", "url(a.png)", "var(--c)",
            "inherit", "initial", "unset", "revert", "revert-layer",
        ] {
            let css = format!("content: {value}");
            assert!(!nothing(&[], &[&css]), "{value}");
            // Overridden or not, by order or by importance.
            assert!(!nothing(&[], &[&css, "content: none"]), "{value}");
            assert!(!nothing(&[&css], &["content: none !important"]), "{value}");
            let important = format!("{css} !important");
            assert!(!nothing(&[&important], &["content: none"]), "{value}");
        }
        assert!(!nothing(&[], &["all: unset"]), "a shorthand sets it too");
    }
}
