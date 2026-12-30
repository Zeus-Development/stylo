/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! VIPER-PATCH(keep-old-style): an element restyled with the same rule node,
//! whose other cascade inputs cannot have changed, keeps its old style
//! without a cascade.
//!
//! An incremental restyle keeps every stored style equal to what a cascade
//! from the current inputs would give, except where an input changed since
//! the last traversal; each such change either drops the styles or hints
//! the elements it reaches. So a hinted element whose matching gives its old
//! rule node again needs only proof that nothing else it read changed:
//!
//! - its parent, its layout parent and the elements between them kept their
//!   primary `Arc` in this traversal (`ElementDataFlags::PRIMARY_REPLACED`,
//!   which every visit rewrites and a parent's visit precedes its
//!   children's);
//! - its hint asks for no cascade without a rematch (a recascade-only bit,
//!   or a rule replacement): such a hint means an input outside matching
//!   changed, the root's font for `rem` included;
//! - its old style read no input that no hint follows: font metrics,
//!   container sizes, the tree-counting functions or `attr()`;
//! - the same visited rules and matching flags, and no `@starting-style`;
//! - the embedder's switch (`StyleSystemOptions::keep_old_styles`), off in
//!   a traversal after a declaration block changed in place under a rule
//!   node.
//!
//! An eager pseudo-element keeps its old style under the same rules once its
//! element kept its primary style. Only the traversal's rematching restyle
//! asks; every other style (`@starting-style`, after-change, position-try,
//! lazy pseudo-elements, styles computed on demand) cascades.
//!
//! In every build with debug assertions, and with the feature
//! `keep-old-style-checked` in any build, each kept style is cascaded
//! anyway and compared ([`checked`]): release builds never compile it.

use crate::computed_value_flags::ComputedValueFlags;
use crate::context::{CascadeInputs, SharedStyleContext};
use crate::data::{needs_to_recascade_self, EagerPseudoStyles, ElementData, ElementDataFlags};
use crate::dom::TElement;
use crate::matching::MatchMethods;
use crate::properties::ComputedValues;
use crate::selector_parser::PseudoElement;
use crate::style_resolver::ResolvedElementStyles;
use servo_arc::Arc;

/// Why an element's old styles were kept or not ([`counts`]).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(usize)]
pub enum Outcome {
    /// The primary style was kept.
    Kept,
    /// An eager pseudo-element style was kept.
    KeptPseudo,
    /// The embedder's switch was off.
    Switch,
    /// The hint asked for a cascade without a rematch, or a replacement.
    Recascade,
    /// The parent, the layout parent or an element between them has a new
    /// primary style.
    Parent,
    /// Matching gave other rules (or other visited rules).
    Rules,
    /// Matching gave other cascade input flags.
    MatchingFlags,
    /// The old style read font metrics.
    FontMetrics,
    /// The old style read a container's size.
    ContainerUnits,
    /// The old style used a tree-counting function.
    TreeCounting,
    /// The old style read an attribute through `attr()`.
    Attr,
}

impl Outcome {
    /// Every outcome, in order.
    pub const ALL: [Outcome; 11] = [
        Outcome::Kept,
        Outcome::KeptPseudo,
        Outcome::Switch,
        Outcome::Recascade,
        Outcome::Parent,
        Outcome::Rules,
        Outcome::MatchingFlags,
        Outcome::FontMetrics,
        Outcome::ContainerUnits,
        Outcome::TreeCounting,
        Outcome::Attr,
    ];
}

/// The old styles of an element that may keep them, given to its resolver.
pub struct OldStyles {
    pub(crate) primary: Arc<ComputedValues>,
    pub(crate) pseudos: EagerPseudoStyles,
    /// Whether `primary` is another element's style, reused through its rule
    /// node (`ElementDataFlags::PRIMARY_STYLE_REUSED_VIA_RULE_NODE`): a kept
    /// style stays so. The flag keeps the sharing cache from sharing across
    /// cousins whose parents hold one style `Arc` but other classes or ids
    /// (`sharing::checks::parents_allow_sharing`); a kept style without it
    /// would let two such parents' children share each other's matches.
    pub(crate) reused_via_rule_node: bool,
}

impl OldStyles {
    /// The old styles of `element`, which the traversal restyles with
    /// `data`, when its rematch alone may decide its styles: the switch on,
    /// an old primary style, no recascade-only hint and no new parent style.
    pub fn to_keep<E: TElement>(
        shared: &SharedStyleContext,
        element: E,
        data: &ElementData,
    ) -> Option<Self> {
        let primary = data.styles.primary.as_ref()?;
        if !shared.options.keep_old_styles {
            return refuse(Outcome::Switch);
        }
        let hint = data.hint;
        if hint.has_replacements() || needs_to_recascade_self(hint, primary) {
            return refuse(Outcome::Recascade);
        }
        if parents_replaced(element) {
            return refuse(Outcome::Parent);
        }
        Some(Self {
            primary: primary.clone(),
            pseudos: data.styles.pseudos.clone(),
            reused_via_rule_node: data
                .flags
                .contains(ElementDataFlags::PRIMARY_STYLE_REUSED_VIA_RULE_NODE),
        })
    }

    /// The old style of the eager pseudo-element `pseudo`, when the element
    /// kept its primary style (`primary`) and `old` may stay for `inputs`.
    pub(crate) fn pseudo(
        &self,
        pseudo: &PseudoElement,
        primary: &Arc<ComputedValues>,
        inputs: &CascadeInputs,
    ) -> Option<Arc<ComputedValues>> {
        if !Arc::ptr_eq(primary, &self.primary) {
            return None;
        }
        let old = self.pseudos.get(pseudo)?;
        keeps(old, inputs, Outcome::KeptPseudo).then(|| old.clone())
    }
}

/// Whether the parent or the layout parent that the cascade of `element`
/// reads (`style_resolver::with_default_parent_styles`), or an element
/// between them, replaced its primary style in this traversal, or has none.
/// Those between are `display: contents`. When one of them moves (a slot, in
/// a component that passes its content on), it is styled as new, and another
/// element is the layout parent, whose own style may have stayed.
fn parents_replaced<E: TElement>(element: E) -> bool {
    let mut parent = element.inheritance_parent();
    while let Some(current) = parent {
        let Some(data) = current.borrow_data() else {
            return true;
        };
        if replaced(&data) {
            return true;
        }
        if !data.styles.primary().is_display_contents() {
            return false;
        }
        parent = current.traversal_parent();
    }
    false
}

fn replaced(data: &ElementData) -> bool {
    !data.has_styles() || data.flags.contains(ElementDataFlags::PRIMARY_REPLACED)
}

/// Whether the old style `old` may stay for `inputs`, the new matching's,
/// noting `kept` when it may.
pub(crate) fn keeps(old: &ComputedValues, inputs: &CascadeInputs, kept: Outcome) -> bool {
    let outcome = if old.rules.is_none()
        || old.rules != inputs.rules
        || old.visited_rules() != inputs.visited_rules.as_ref()
        || !inputs.included_cascade_flags.is_empty()
    {
        Outcome::Rules
    } else if old.flags.for_cascade_inputs() != inputs.flags.for_cascade_inputs() {
        Outcome::MatchingFlags
    } else if old.flags.intersects(
        ComputedValueFlags::DEPENDS_ON_SELF_FONT_METRICS
            | ComputedValueFlags::DEPENDS_ON_INHERITED_FONT_METRICS,
    ) {
        Outcome::FontMetrics
    } else if old.flags.intersects(ComputedValueFlags::USES_CONTAINER_UNITS) {
        Outcome::ContainerUnits
    } else if old
        .flags
        .intersects(ComputedValueFlags::tree_counting_function_flags())
    {
        Outcome::TreeCounting
    } else if old.attribute_references.is_some() {
        Outcome::Attr
    } else {
        kept
    };
    count(outcome);
    if outcome == Outcome::Kept {
        KEPT.with(|n| n.set(n.get() + 1));
    }
    outcome == kept
}

thread_local! {
    static KEPT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The elements on this thread that kept their old primary style since the
/// last call, which starts the count again. A traversal runs on its
/// caller's thread unless it is given a thread pool.
pub fn take_kept() -> usize {
    KEPT.with(|n| n.replace(0))
}

/// Notes in `data`, before `new` is stored, whether its primary style is a
/// new `Arc` (`ElementDataFlags::PRIMARY_REPLACED`).
pub(crate) fn note_primary(data: &mut ElementData, new: &ResolvedElementStyles) {
    let kept = data
        .styles
        .primary
        .as_ref()
        .is_some_and(|old| Arc::ptr_eq(old, &new.primary.style.0));
    data.flags.set(ElementDataFlags::PRIMARY_REPLACED, !kept);
}

fn refuse<T>(outcome: Outcome) -> Option<T> {
    count(outcome);
    None
}

#[cfg(not(any(debug_assertions, feature = "keep-old-style-checked")))]
#[inline(always)]
fn count(_: Outcome) {}

#[cfg(any(debug_assertions, feature = "keep-old-style-checked"))]
use checked::count;

#[cfg(any(debug_assertions, feature = "keep-old-style-checked"))]
pub use checked::{counts, mismatches, reset};

/// The checked mode: each kept style is cascaded anyway and must have the
/// cascade's values (but for the flags a rule cache hit copies, which the
/// traversal's order decides). The parents its element's last restyle
/// stored it with (`record_element`) must be the ones the cascade reads, or
/// ones whose change sends no child a recascade: a parent, one whose children
/// need none (`children_follow_without_recascade`); a layout parent, which no
/// child inherits from, one equal in what a cascade reads of it
/// (`layout_parent_reads_equal`). A mismatch panics, or with
/// `STYLO_KEEP_OLD_STYLE_LOG` set is printed and counted.
#[cfg(any(debug_assertions, feature = "keep-old-style-checked"))]
pub mod checked {
    use super::Outcome;
    use crate::dom::TElement;
    use crate::matching::MatchMethods;
    use crate::properties::ComputedValues;
    use crate::data::ElementStyles;
    use crate::dom::TNode;
    use crate::selector_parser::PseudoElement;
    use rustc_hash::FxHashMap;
    use servo_arc::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Mutex;

    static COUNTS: [AtomicU64; Outcome::ALL.len()] = [const { AtomicU64::new(0) }; 11];
    static MISMATCHES: AtomicU64 = AtomicU64::new(0);
    static PARENTS_SAME: AtomicU64 = AtomicU64::new(0);
    static PARENTS_INHERIT_EQUAL: AtomicU64 = AtomicU64::new(0);
    static UNRECORDED: AtomicU64 = AtomicU64::new(0);
    static FLAGS_ONLY: AtomicU64 = AtomicU64::new(0);

    /// An element's stored style with the parents it holds for, the style
    /// held so that its address can't be reused while the entry lives.
    struct Entry {
        style: Arc<ComputedValues>,
        parents: Parents,
    }

    /// The key of an element's style: its node and the style's slot (0 for
    /// the primary style, 1 + the eager index for a pseudo-element's). Per
    /// element, not per style: elements share a style `Arc` through the
    /// sharing cache, each with its own parents.
    type Key = (usize, usize);

    fn key<E: TElement>(element: E, pseudo: Option<&PseudoElement>) -> Key {
        (element.as_node().opaque().id(), pseudo.map_or(0, |p| 1 + p.eager_index()))
    }

    /// The parent and layout-parent styles of a cascade.
    pub type Parents = (Option<Arc<ComputedValues>>, Option<Arc<ComputedValues>>);

    static RECORDS: Mutex<Option<(FxHashMap<Key, Entry>, usize)>> = Mutex::new(None);

    pub(crate) fn count(outcome: Outcome) {
        COUNTS[outcome as usize].fetch_add(1, Ordering::Relaxed);
    }

    /// Each outcome's count, the mismatches, then the kept styles whose
    /// recorded parent was the same `Arc`, an inherit-equal one, or none.
    pub fn counts() -> Vec<(String, u64)> {
        let mut all: Vec<_> = Outcome::ALL
            .iter()
            .map(|o| (format!("{o:?}"), COUNTS[*o as usize].load(Ordering::Relaxed)))
            .collect();
        for (name, n) in [
            ("Mismatches", &MISMATCHES),
            ("ParentSame", &PARENTS_SAME),
            ("ParentInheritEqual", &PARENTS_INHERIT_EQUAL),
            ("Unrecorded", &UNRECORDED),
            ("CopiedFlagsOnly", &FLAGS_ONLY),
        ] {
            all.push((name.to_owned(), n.load(Ordering::Relaxed)));
        }
        all
    }

    /// The mismatches since the last [`reset`].
    pub fn mismatches() -> u64 {
        MISMATCHES.load(Ordering::Relaxed)
    }

    /// Sets every count to zero and forgets the recorded cascades.
    pub fn reset() {
        let others = [&MISMATCHES, &PARENTS_SAME, &PARENTS_INHERIT_EQUAL, &UNRECORDED, &FLAGS_ONLY];
        for c in COUNTS.iter().chain(others) {
            c.store(0, Ordering::Relaxed);
        }
        *RECORDS.lock().unwrap() = None;
    }

    /// The parent and layout parent `element`'s cascade reads, as
    /// `style_resolver::with_default_parent_styles` finds them.
    pub(crate) fn default_parents<E: TElement>(element: E) -> Parents {
        let Some(parent) = element.inheritance_parent() else {
            return (None, None);
        };
        let Some(data) = parent.borrow_data() else {
            return (None, None);
        };
        let style = data.styles.primary().clone();
        if !style.is_display_contents() {
            return (Some(style.clone()), Some(style));
        }
        let layout = parent.layout_parent();
        let layout = layout.borrow_data().map(|d| d.styles.primary().clone());
        (Some(style), layout)
    }

    /// Records the styles `restyle` stored for `element` (`finish_restyle`,
    /// after `keep-equal-style`), with the parents they now hold for: each
    /// was cascaded against them, shown equal to such a cascade, kept by a
    /// passing check, or shared from an element of the same parent style.
    pub(crate) fn record_element<E: TElement>(element: E, styles: &ElementStyles) {
        let Some(primary) = styles.primary.as_ref() else {
            return;
        };
        insert(key(element, None), primary, default_parents(element));
        for i in 0..crate::selector_parser::EAGER_PSEUDO_COUNT {
            let pseudo = PseudoElement::from_eager_index(i);
            if let Some(style) = styles.pseudos.get(&pseudo) {
                insert(key(element, Some(&pseudo)), style, (Some(primary.clone()), None));
            }
        }
    }

    fn insert(key: Key, style: &Arc<ComputedValues>, parents: Parents) {
        let mut records = RECORDS.lock().unwrap();
        let (map, added) = records.get_or_insert_with(Default::default);
        *added += 1;
        if *added % 4096 == 0 {
            map.retain(|_, entry| !entry.style.is_unique());
        }
        let style = style.clone();
        map.insert(key, Entry { style, parents });
    }

    /// Checks `element`'s kept style `old` (its `pseudo`'s, if any) against
    /// `cascaded`, the cascade's, with the parents the cascade read.
    pub(crate) fn check<E: TElement>(
        element: E,
        pseudo: Option<&PseudoElement>,
        old: &Arc<ComputedValues>,
        cascaded: &Arc<ComputedValues>,
        parents: &Parents,
    ) {
        // VIPER-PATCH(animation-sample-values): the comparison is shared.
        if !compare_values("kept", old, cascaded) {
            return;
        }
        let records = RECORDS.lock().unwrap();
        let entry = records.as_ref().and_then(|(map, _)| map.get(&key(element, pseudo)));
        let Some(entry) = entry.filter(|entry| Arc::ptr_eq(&entry.style, old)) else {
            UNRECORDED.fetch_add(1, Ordering::Relaxed);
            return;
        };
        let same = |a: &Option<Arc<ComputedValues>>, b: &Option<Arc<ComputedValues>>| match (a, b) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        };
        let equal = |a: &Option<Arc<ComputedValues>>, b: &Option<Arc<ComputedValues>>| match (a, b) {
            (Some(a), Some(b)) => children_follow_without_recascade(a, b),
            _ => false,
        };
        let reads_equal = |a: &Option<Arc<ComputedValues>>, b: &Option<Arc<ComputedValues>>| match (a, b) {
            (Some(a), Some(b)) => layout_parent_reads_equal(a, b),
            _ => false,
        };
        if same(&entry.parents.0, &parents.0) && same(&entry.parents.1, &parents.1) {
            PARENTS_SAME.fetch_add(1, Ordering::Relaxed);
            return;
        } else if (same(&entry.parents.0, &parents.0) || equal(&entry.parents.0, &parents.0))
            && (same(&entry.parents.1, &parents.1) || reads_equal(&entry.parents.1, &parents.1))
        {
            PARENTS_INHERIT_EQUAL.fetch_add(1, Ordering::Relaxed);
        } else {
            drop(records);
            mismatch(format!("kept style's parent is not the cascade's: {old:?}"));
        }
    }

    /// Whether `style` (a `what` style built without a cascade) has the
    /// values of `cascaded`, but for the flags a rule cache hit copies;
    /// a mismatch otherwise.
    // VIPER-PATCH(animation-sample-values): shared with its checked mode.
    pub(crate) fn compare_values(
        what: &str,
        style: &ComputedValues,
        cascaded: &ComputedValues,
    ) -> bool {
        if style.same_values(cascaded) {
            return true;
        }
        if !same_but_copied_flags(style, cascaded) {
            let difference = first_difference(style, cascaded);
            mismatch(format!("{what} style differs from the cascade: {difference}"));
            return false;
        }
        FLAGS_ONLY.fetch_add(1, Ordering::Relaxed);
        true
    }

    /// Whether a parent's style going from `old` to `new` sends its
    /// children no recascade (`accumulate_damage_for`): the same flags a
    /// child may inherit and the same zoom, and a reset-only change
    /// (`servo-reset-only-difference`'s `inherits_equal`, with the same
    /// inherited custom properties) that needs no unconditional recascade.
    /// A style that inherits a reset property explicitly is accepted under
    /// it too: such a change hints that child
    /// (`RECASCADE_SELF_IF_INHERIT_RESET_STYLE`), yet a judged corpus shows
    /// kept styles whose recorded parent differs that way, all equal to a
    /// fresh cascade, and a child at `inherit` follows its parent's reset
    /// property on every restyle (Viper's tests on main). Both are safe:
    /// the values are checked fresh on every keep, and the parent check
    /// only guards the parent bit.
    fn children_follow_without_recascade(old: &ComputedValues, new: &ComputedValues) -> bool {
        old.flags.maybe_inherited() == new.flags.maybe_inherited()
            && old.effective_zoom == new.effective_zoom
            && old.inherits_equal(new)
            && old.custom_properties().inherited == new.custom_properties().inherited
            && !crate::matching::need_to_unconditionally_recascade_for_reset_change(old, new)
    }

    /// Whether a layout parent's style going from `old` to `new` leaves a
    /// child's cascade as it was. A child reads two things of its layout
    /// parent (`StyleAdjuster::blockify_if_necessary`,
    /// `adjust_for_writing_mode`): whether it blockifies its children, and
    /// its `writing-mode`. Where the parent is `display: contents`, the
    /// child inherits from that parent, so any other change of the layout
    /// parent sends it nothing.
    fn layout_parent_reads_equal(old: &ComputedValues, new: &ComputedValues) -> bool {
        old.clone_display().is_item_container() == new.clone_display().is_item_container()
            && old.get_inherited_box().clone_writing_mode()
                == new.get_inherited_box().clone_writing_mode()
    }

    /// Whether `old` and `new` differ only in flags that a rule cache hit
    /// copies from the style that filled the cache entry
    /// (`rule_cache_copied_flags`): bits a style may hold or not, as the
    /// elements that cascaded before it in its traversal decide, each only
    /// an over-approximation that makes a later invalidation restyle more.
    fn same_but_copied_flags(old: &ComputedValues, new: &ComputedValues) -> bool {
        let copied = crate::properties::cascade::rule_cache_copied_flags();
        let mut aligned = new.clone();
        aligned.flags = (new.flags & !copied) | (old.flags & copied);
        old.same_values(&aligned)
    }

    /// The two styles' `Debug` forms around their first difference.
    fn first_difference(old: &ComputedValues, new: &ComputedValues) -> String {
        let (old, new) = (format!("{old:?}"), format!("{new:?}"));
        let at = old
            .bytes()
            .zip(new.bytes())
            .position(|(a, b)| a != b)
            .unwrap_or(old.len().min(new.len()));
        let around = |s: &str| {
            let start = s.floor_char_boundary(at.saturating_sub(160));
            let end = s.ceil_char_boundary((at + 160).min(s.len()));
            s[start..end].to_owned()
        };
        format!("kept …{}… cascaded …{}…", around(&old), around(&new))
    }

    // VIPER-PATCH(animation-sample-values): its checked mode reports here.
    pub(crate) fn mismatch(message: String) {
        MISMATCHES.fetch_add(1, Ordering::Relaxed);
        if std::env::var_os("STYLO_KEEP_OLD_STYLE_LOG").is_some() {
            eprintln!("keep-old-style mismatch: {message}");
        } else {
            panic!("keep-old-style mismatch: {message}");
        }
    }
}
