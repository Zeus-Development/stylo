/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! A collection of invalidations due to changes in which stylesheets affect a
//! document.

#![deny(unsafe_code)]

use crate::context::QuirksMode;
use crate::data::ElementData;
use crate::derives::*;
use crate::device::Device;
use crate::dom::{TDocument, TElement, TNode};
use crate::invalidation::element::element_wrapper::{ElementSnapshot, ElementWrapper};
use crate::invalidation::element::restyle_hints::RestyleHint;
use crate::selector_map::PrecomputedHashSet;
use crate::selector_parser::{SelectorImpl, Snapshot, SnapshotMap};
use crate::shared_lock::SharedRwLockReadGuard;
use crate::simple_buckets_map::SimpleBucketsMap;
use crate::stylesheets::{
    CssRule, CssRuleRef, CustomMediaMap, EffectiveRules, EffectiveRulesIterator,
    StylesheetInDocument,
};
use crate::stylist::CascadeDataDifference;
use crate::values::specified::position::PositionTryFallbacksItem;
use crate::values::AtomIdent;
use crate::Atom;
use crate::LocalName as SelectorLocalName;
use selectors::parser::{Combinator, Component, LocalName, Selector};

/// The kind of change that happened for a given rule.
#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, Hash, MallocSizeOf, PartialEq)]
pub enum RuleChangeKind {
    /// Some change in the rule which we don't know about, and could have made
    /// the rule change in any way.
    Generic = 0,
    /// The rule was inserted.
    Insertion,
    /// The rule was removed.
    Removal,
    /// A change in the declarations of a style rule.
    StyleRuleDeclarations,
    /// A change in the declarations of an @position-try rule.
    PositionTryDeclarations,
}

/// A style sheet invalidation represents a kind of element or subtree that may
/// need to be restyled. Whether it represents a whole subtree or just a single
/// element is determined by the given InvalidationKind in
/// StylesheetInvalidationSet's maps.
// VIPER-PATCH(sheet-ancestor-subject): `Clone`, for the pairs' subject keys.
#[derive(Clone, Debug, Eq, Hash, MallocSizeOf, PartialEq)]
enum Invalidation {
    /// An element with a given id.
    ID(AtomIdent),
    /// An element with a given class name.
    Class(AtomIdent),
    /// An element with a given local name.
    LocalName {
        name: SelectorLocalName,
        lower_name: SelectorLocalName,
    },
    /// SCRATCH #6888: an element with a given attribute.
    Attribute {
        name: SelectorLocalName,
        lower_name: SelectorLocalName,
    },
}

impl Invalidation {
    fn is_id(&self) -> bool {
        matches!(*self, Invalidation::ID(..))
    }

    fn is_id_or_class(&self) -> bool {
        matches!(*self, Invalidation::ID(..) | Invalidation::Class(..))
    }
}

/// SCRATCH #6888 step 0: the switches (`VIPER_M6888`: `skip`, `key`, `both`), the attribute names
/// present, and what made a set name the whole document.
#[allow(missing_docs)]
pub mod probe6888 {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::sync::OnceLock;
    thread_local! {
        static PRESENT: RefCell<Option<PrecomputedHashSet<SelectorLocalName>>> = const { RefCell::new(None) };
        static DECIDED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        static LOG: Cell<bool> = const { Cell::new(false) };
    }
    pub fn mode() -> u8 {
        static MODE: OnceLock<u8> = OnceLock::new();
        *MODE.get_or_init(|| match std::env::var("VIPER_M6888").as_deref() {
            Ok("skip") => 1,
            Ok("key") => 2,
            Ok("both") => 3,
            _ => 0,
        })
    }
    pub fn set_log(on: bool) {
        LOG.set(on);
    }
    pub fn set_present(names: Option<PrecomputedHashSet<SelectorLocalName>>) {
        PRESENT.with_borrow_mut(|p| *p = names);
    }
    pub(super) fn decided(what: impl FnOnce() -> String) {
        if LOG.get() {
            DECIDED.with_borrow_mut(|d| if d.len() < 40 { d.push(what()) });
        }
    }
    pub fn take_decided() -> Vec<String> {
        DECIDED.with_borrow_mut(std::mem::take)
    }
    /// The attribute `component` needs, as written and in lower case.
    pub(super) fn attribute(component: &Component<SelectorImpl>) -> Option<(&SelectorLocalName, &SelectorLocalName)> {
        match component {
            Component::AttributeInNoNamespaceExists { local_name, local_name_lower } => Some((local_name, local_name_lower)),
            Component::AttributeInNoNamespace { local_name, .. } => Some((local_name, local_name)),
            Component::AttributeOther(other) => Some((&other.local_name, &other.local_name_lower)),
            _ => None,
        }
    }
    /// Whether `selector` needs an attribute no element has; false while the names aren't known.
    pub fn absent(selector: &Selector<SelectorImpl>) -> bool {
        PRESENT.with_borrow(|present| {
            present.as_ref().is_some_and(|present| {
                selector.iter_raw_match_order().filter_map(attribute).any(|(name, lower)| !present.contains(name) && !present.contains(lower))
            })
        })
    }
    /// How today's keys file `selector`, and how they would with attribute keys: `pair`, `scope`, `element` or `all`.
    pub fn class(selector: &Selector<SelectorImpl>) -> (&'static str, &'static str) {
        let of = |attributes| {
            let (subtree, element, paired) = StylesheetInvalidationSet::keys(selector, attributes);
            match (subtree, element) {
                (Some(_), Some(_)) if paired => "pair",
                (Some(_), _) => "scope",
                (None, Some(_)) => "element",
                (None, None) => "all",
            }
        };
        (of(false), of(true))
    }
}

/// Whether we should invalidate just the element, or the whole subtree within
/// it.
#[derive(Clone, Copy, Debug, Eq, MallocSizeOf, Ord, PartialEq, PartialOrd)]
enum InvalidationKind {
    None = 0,
    Element,
    Scope,
}

impl std::ops::BitOrAssign for InvalidationKind {
    #[inline]
    fn bitor_assign(&mut self, other: Self) {
        *self = std::cmp::max(*self, other);
    }
}

impl InvalidationKind {
    #[inline]
    fn is_scope(self) -> bool {
        matches!(self, Self::Scope)
    }

    #[inline]
    fn add(&mut self, other: Option<&InvalidationKind>) {
        if let Some(other) = other {
            *self |= *other;
        }
    }
}

/// A set of invalidations due to stylesheet changes.
///
/// TODO(emilio): We might be able to do the same analysis for media query changes too (or even
/// selector changes?) specially now that we take the cascade data difference into account.
#[derive(Debug, Default, MallocSizeOf)]
pub struct StylesheetInvalidationSet {
    buckets: SimpleBucketsMap<InvalidationKind>,
    /// VIPER-PATCH(sheet-ancestor-subject): the subject keys of selectors
    /// with an ancestor key too, by that ancestor key. An element carrying a
    /// subject key restyles only below one carrying its ancestor key, where
    /// upstream restyled the ancestor key's whole subtree.
    pairs: SimpleBucketsMap<Vec<Invalidation>>,
    style_fully_invalid: bool,
    /// The difference between the old and new cascade data, incrementally collected until flush()
    /// returns it.
    pub cascade_data_difference: CascadeDataDifference,
}

impl StylesheetInvalidationSet {
    /// Create an empty `StylesheetInvalidationSet`.
    pub fn new() -> Self {
        Default::default()
    }

    /// Mark the DOM tree styles' as fully invalid.
    #[track_caller]
    pub fn invalidate_fully(&mut self) {
        debug!("StylesheetInvalidationSet::invalidate_fully");
        let at = std::panic::Location::caller();
        probe6888::decided(|| format!("line {}", at.line()));
        self.buckets.clear();
        self.pairs.clear(); // VIPER-PATCH(sheet-ancestor-subject)
        self.style_fully_invalid = true;
    }

    /// Analyze the given stylesheet, and collect invalidations from their rules, in order to avoid
    /// doing a full restyle when we style the document next time.
    pub fn collect_invalidations_for<S>(
        &mut self,
        device: &Device,
        custom_media: &CustomMediaMap,
        stylesheet: &S,
        guard: &SharedRwLockReadGuard,
    ) where
        S: StylesheetInDocument,
    {
        debug!("StylesheetInvalidationSet::collect_invalidations_for");
        if self.style_fully_invalid {
            debug!(" > Fully invalid already");
            return;
        }

        if !stylesheet.enabled() || !stylesheet.is_effective_for_device(device, custom_media, guard)
        {
            debug!(" > Stylesheet was not effective");
            return; // Nothing to do here.
        }

        let quirks_mode = device.quirks_mode();
        for rule in stylesheet
            .contents(guard)
            .effective_rules(device, custom_media, guard)
        {
            self.collect_invalidations_for_rule(
                rule,
                guard,
                device,
                quirks_mode,
                /* is_generic_change = */ false,
                // Note(dshin): Technically, the iterator should provide the ancestor chain as it
                // traverses down, but it shouldn't make a difference.
                &[],
            );
            if self.style_fully_invalid {
                break;
            }
        }

        debug!(
            " > resulting class invalidations: {:?}",
            self.buckets.classes
        );
        debug!(" > resulting id invalidations: {:?}", self.buckets.ids);
        debug!(
            " > resulting local name invalidations: {:?}",
            self.buckets.local_names
        );
        debug!(" > style_fully_invalid: {}", self.style_fully_invalid);
    }

    /// SCRATCH #6888: what the set names.
    pub fn probe_summary(&self) -> String {
        let b = |m: (usize, usize, usize, usize)| format!("{}/{}/{}/{}", m.0, m.1, m.2, m.3);
        format!("all={} buckets={} pairs={}", self.style_fully_invalid,
            b((self.buckets.ids.iter().count(), self.buckets.classes.iter().count(), self.buckets.local_names.len(), self.buckets.attributes.len())),
            b((self.pairs.ids.iter().count(), self.pairs.classes.iter().count(), self.pairs.local_names.len(), self.pairs.attributes.len())))
    }

    /// Returns whether there's no invalidation to process.
    pub fn is_empty(&self) -> bool {
        !self.style_fully_invalid
            && self.buckets.is_empty()
            && self.pairs.is_empty() // VIPER-PATCH(sheet-ancestor-subject)
            && self.cascade_data_difference.is_empty()
    }

    fn invalidation_kind_for<E>(
        &self,
        element: E,
        snapshot: Option<&Snapshot>,
        quirks_mode: QuirksMode,
    ) -> InvalidationKind
    where
        E: TElement,
    {
        debug_assert!(!self.style_fully_invalid);

        let mut kind = InvalidationKind::None;

        if !self.buckets.classes.is_empty() {
            element.each_class(|c| {
                kind.add(self.buckets.classes.get(c, quirks_mode));
            });

            if kind.is_scope() {
                return kind;
            }

            if let Some(snapshot) = snapshot {
                snapshot.each_class(|c| {
                    kind.add(self.buckets.classes.get(c, quirks_mode));
                });

                if kind.is_scope() {
                    return kind;
                }
            }
        }

        if !self.buckets.ids.is_empty() {
            if let Some(id) = element.id() {
                kind.add(self.buckets.ids.get(id, quirks_mode));
                if kind.is_scope() {
                    return kind;
                }
            }

            if let Some(old_id) = snapshot.and_then(|s| s.id_attr()) {
                kind.add(self.buckets.ids.get(old_id, quirks_mode));
                if kind.is_scope() {
                    return kind;
                }
            }
        }

        if !self.buckets.attributes.is_empty() {
            element.each_attr_name(|n| kind.add(self.buckets.attributes.get(n)));
            if let Some(snapshot) = snapshot {
                snapshot.each_attr_changed(|n| kind.add(self.buckets.attributes.get(n)));
            }
        }

        if !self.buckets.local_names.is_empty() {
            kind.add(self.buckets.local_names.get(element.local_name()));
        }

        kind
    }

    /// Processes the style invalidation set, invalidating elements as needed.
    /// Returns true if any style invalidations occurred.
    pub fn process_style<E>(&self, root: E, snapshots: Option<&SnapshotMap>) -> bool
    where
        E: TElement,
    {
        debug!(
            "StylesheetInvalidationSet::process_style({root:?}, snapshots: {})",
            snapshots.is_some()
        );

        {
            let mut data = match root.mutate_data() {
                Some(data) => data,
                None => return false,
            };

            if self.style_fully_invalid {
                debug!("process_invalidations: fully_invalid({:?})", root);
                data.hint.insert(RestyleHint::restyle_subtree());
                return true;
            }
        }

        // VIPER-PATCH(sheet-ancestor-subject): the pairs too, and the
        // subject keys active below the elements carrying their ancestor keys.
        if self.buckets.is_empty() && self.pairs.is_empty() {
            debug!("process_invalidations: empty invalidation set");
            return false;
        }

        let quirks_mode = root.as_node().owner_doc().quirks_mode();
        let mut active = SimpleBucketsMap::default();
        self.process_invalidations_in_subtree(root, snapshots, quirks_mode, &mut active)
    }

    /// VIPER-PATCH(sheet-ancestor-subject): the subject keys whose ancestor
    /// key `element` carries, now or in its `snapshot`.
    fn subjects_below<E: TElement>(
        &self,
        element: E,
        snapshot: Option<&Snapshot>,
        quirks_mode: QuirksMode,
    ) -> Vec<Invalidation> {
        let mut found = Vec::new();
        let mut add =
            |keys: Option<&Vec<Invalidation>>| found.extend(keys.into_iter().flatten().cloned());
        let pairs = &self.pairs;
        element.each_class(|c| add(pairs.classes.get(c, quirks_mode)));
        if let Some(snapshot) = snapshot.filter(|s| s.has_attrs()) {
            snapshot.each_class(|c| add(pairs.classes.get(c, quirks_mode)));
            if let Some(id) = snapshot.id_attr() {
                add(pairs.ids.get(id, quirks_mode));
            }
        }
        if let Some(id) = element.id() {
            add(pairs.ids.get(id, quirks_mode));
        }
        add(pairs.local_names.get(element.local_name()));
        if !pairs.attributes.is_empty() {
            element.each_attr_name(|n| add(pairs.attributes.get(n)));
            if let Some(snapshot) = snapshot {
                snapshot.each_attr_changed(|n| add(pairs.attributes.get(n)));
            }
        }
        found
    }

    /// VIPER-PATCH(sheet-ancestor-subject): whether `element` carries, now
    /// or in its `snapshot`, a subject key active above it.
    fn carries_active<E: TElement>(
        active: &SimpleBucketsMap<u32>,
        element: E,
        snapshot: Option<&Snapshot>,
        quirks_mode: QuirksMode,
    ) -> bool {
        let on = |n: Option<&u32>| n.is_some_and(|n| *n > 0);
        let mut hit = on(active.local_names.get(element.local_name()));
        element.each_class(|c| hit |= on(active.classes.get(c, quirks_mode)));
        hit |= element
            .id()
            .is_some_and(|id| on(active.ids.get(id, quirks_mode)));
        if !active.attributes.is_empty() {
            element.each_attr_name(|n| hit |= on(active.attributes.get(n)));
            if let Some(snapshot) = snapshot {
                snapshot.each_attr_changed(|n| hit |= on(active.attributes.get(n)));
            }
        }
        if let Some(snapshot) = snapshot.filter(|s| s.has_attrs()) {
            snapshot.each_class(|c| hit |= on(active.classes.get(c, quirks_mode)));
            hit |= snapshot
                .id_attr()
                .is_some_and(|id| on(active.ids.get(id, quirks_mode)));
        }
        hit
    }

    /// VIPER-PATCH(sheet-ancestor-subject): counts the subject key `key` in
    /// or out of `active`; false when it could not be counted in.
    fn count(
        active: &mut SimpleBucketsMap<u32>,
        key: &Invalidation,
        quirks_mode: QuirksMode,
        add: bool,
    ) -> bool {
        let step = |n: &mut u32| {
            if add {
                *n += 1
            } else {
                *n = n.saturating_sub(1)
            }
        };
        match key {
            Invalidation::ID(i) => match active.ids.try_entry(i.0.clone(), quirks_mode) {
                Ok(entry) => step(entry.or_insert(0)),
                Err(..) => return false,
            },
            Invalidation::Class(c) => match active.classes.try_entry(c.0.clone(), quirks_mode) {
                Ok(entry) => step(entry.or_insert(0)),
                Err(..) => return false,
            },
            Invalidation::LocalName { name, lower_name } => {
                if active.local_names.try_reserve(2).is_err() {
                    return false;
                }
                step(active.local_names.entry(name.clone()).or_insert(0));
                if name != lower_name {
                    step(active.local_names.entry(lower_name.clone()).or_insert(0));
                }
            },
            Invalidation::Attribute { name, lower_name } => {
                step(active.attributes.entry(name.clone()).or_insert(0));
                if name != lower_name {
                    step(active.attributes.entry(lower_name.clone()).or_insert(0));
                }
            },
        }
        true
    }

    /// Process style invalidations in a given subtree. This traverses the
    /// subtree looking for elements that match the invalidations in our hash
    /// map members.
    ///
    /// Returns whether it invalidated at least one element's style.
    #[allow(unsafe_code)]
    fn process_invalidations_in_subtree<E>(
        &self,
        element: E,
        snapshots: Option<&SnapshotMap>,
        quirks_mode: QuirksMode,
        active: &mut SimpleBucketsMap<u32>, // VIPER-PATCH(sheet-ancestor-subject)
    ) -> bool
    where
        E: TElement,
    {
        debug!("process_invalidations_in_subtree({:?})", element);
        let mut data = match element.mutate_data() {
            Some(data) => data,
            None => return false,
        };

        if !data.has_styles() {
            return false;
        }

        if data.hint.contains_subtree() {
            debug!(
                "process_invalidations_in_subtree: {:?} was already invalid",
                element
            );
            return false;
        }

        let element_wrapper = snapshots.map(|s| ElementWrapper::new(element, s));
        let snapshot = element_wrapper.as_ref().and_then(|e| e.snapshot());

        match self.invalidation_kind_for(element, snapshot, quirks_mode) {
            InvalidationKind::None => {},
            InvalidationKind::Element => {
                debug!(
                    "process_invalidations_in_subtree: {:?} matched self",
                    element
                );
                data.hint.insert(RestyleHint::RESTYLE_SELF);
            },
            InvalidationKind::Scope => {
                debug!(
                    "process_invalidations_in_subtree: {:?} matched subtree",
                    element
                );
                data.hint.insert(RestyleHint::restyle_subtree());
                return true;
            },
        }

        // VIPER-PATCH(sheet-ancestor-subject): an element carrying a subject
        // key active above it restyles; its own ancestor keys activate their
        // subject keys for its descendants. A key it cannot count in restyles
        // its subtree, as upstream did.
        if Self::carries_active(active, element, snapshot, quirks_mode) {
            data.hint.insert(RestyleHint::RESTYLE_SELF);
        }
        let subjects = if self.pairs.is_empty() {
            Vec::new()
        } else {
            self.subjects_below(element, snapshot, quirks_mode)
        };
        for (counted, key) in subjects.iter().enumerate() {
            if !Self::count(active, key, quirks_mode, true) {
                for key in &subjects[..counted] {
                    Self::count(active, key, quirks_mode, false);
                }
                data.hint.insert(RestyleHint::restyle_subtree());
                return true;
            }
        }

        let mut any_children_invalid = false;

        for child in element.traversal_children() {
            let child = match child.as_element() {
                Some(e) => e,
                None => continue,
            };

            any_children_invalid |=
                self.process_invalidations_in_subtree(child, snapshots, quirks_mode, active);
        }
        // VIPER-PATCH(sheet-ancestor-subject): out of scope again.
        for key in &subjects {
            Self::count(active, key, quirks_mode, false);
        }

        if any_children_invalid {
            debug!(
                "Children of {:?} changed, setting dirty descendants",
                element
            );
            unsafe { element.set_dirty_descendants() }
        }

        data.hint.contains(RestyleHint::RESTYLE_SELF) || any_children_invalid
    }

    /// TODO(emilio): Reuse the bucket stuff from selectormap? That handles :is() / :where() etc.
    fn scan_component(
        component: &Component<SelectorImpl>,
        invalidation: &mut Option<Invalidation>,
        attributes: bool,
    ) {
        if attributes && invalidation.is_none() {
            if let Some((name, lower_name)) = probe6888::attribute(component) {
                *invalidation = Some(Invalidation::Attribute { name: name.clone(), lower_name: lower_name.clone() });
                return;
            }
        }
        match *component {
            Component::LocalName(LocalName {
                ref name,
                ref lower_name,
            }) => {
                if invalidation.is_none() {
                    *invalidation = Some(Invalidation::LocalName {
                        name: name.clone(),
                        lower_name: lower_name.clone(),
                    });
                }
            },
            Component::Class(ref class) => {
                if invalidation.as_ref().is_none_or(|s| !s.is_id_or_class()) {
                    *invalidation = Some(Invalidation::Class(class.clone()));
                }
            },
            Component::ID(ref id) => {
                if invalidation.as_ref().is_none_or(|s| !s.is_id()) {
                    *invalidation = Some(Invalidation::ID(id.clone()));
                }
            },
            _ => {
                // Ignore everything else, at least for now.
            },
        }
    }

    /// SCRATCH #6888: the subtree key and the element key of `selector`, and whether they pair.
    fn keys(selector: &Selector<SelectorImpl>, attributes: bool) -> (Option<Invalidation>, Option<Invalidation>, bool) {
        let mut element_invalidation: Option<Invalidation> = None;
        let mut subtree_invalidation: Option<Invalidation> = None;

        let mut scan_for_element_invalidation = true;
        let mut scan_for_subtree_invalidation = false;
        let mut paired = true; // VIPER-PATCH(sheet-ancestor-subject)

        let mut iter = selector.iter();

        loop {
            for component in &mut iter {
                if scan_for_element_invalidation {
                    Self::scan_component(component, &mut element_invalidation, attributes);
                } else if scan_for_subtree_invalidation {
                    Self::scan_component(component, &mut subtree_invalidation, attributes);
                }
            }
            match iter.next_sequence() {
                None => break,
                Some(combinator) => {
                    // VIPER-PATCH(sheet-ancestor-subject): only descendant,
                    // child and sibling combinators may pair the keys.
                    paired &= matches!(
                        combinator,
                        Combinator::Descendant
                            | Combinator::Child
                            | Combinator::NextSibling
                            | Combinator::LaterSibling
                    );
                    scan_for_subtree_invalidation = combinator.is_ancestor();
                },
            }
            scan_for_element_invalidation = false;
        }
        (subtree_invalidation, element_invalidation, paired)
    }

    /// Collect invalidations for a given selector.
    ///
    /// We look at the outermost local name, class, or ID selector to the left
    /// of an ancestor combinator, in order to restyle only a given subtree.
    ///
    /// If the selector has no ancestor combinator, then we do the same for
    /// the only sequence it has, but record it as an element invalidation
    /// instead of a subtree invalidation.
    ///
    /// We prefer IDs to classs, and classes to local names, on the basis
    /// that the former should be more specific than the latter. We also
    /// prefer to generate subtree invalidations for the outermost part
    /// of the selector, to reduce the amount of traversal we need to do
    /// when flushing invalidations.
    fn collect_invalidations(
        &mut self,
        selector: &Selector<SelectorImpl>,
        quirks_mode: QuirksMode,
    ) {
        debug!(
            "StylesheetInvalidationSet::collect_invalidations({:?})",
            selector
        );

        if probe6888::mode() & 1 != 0 && probe6888::absent(selector) {
            return;
        }
        let (subtree_invalidation, element_invalidation, paired) = Self::keys(selector, probe6888::mode() & 2 != 0);

        // VIPER-PATCH(sheet-ancestor-subject): a subject key with an ancestor
        // key restyles the elements carrying it below one carrying the
        // ancestor key, not the ancestor key's whole subtree: every element
        // the selector matches carries the subject key and has an ancestor
        // carrying the other.
        if let (true, Some(ancestor), Some(subject)) =
            (paired, &subtree_invalidation, &element_invalidation)
        {
            if self.insert_pair(ancestor, subject.clone(), quirks_mode) {
                return;
            }
        }

        if let Some(s) = subtree_invalidation {
            debug!(" > Found subtree invalidation: {:?}", s);
            if self.insert_invalidation(s, InvalidationKind::Scope, quirks_mode) {
                return;
            }
        }

        if let Some(s) = element_invalidation {
            debug!(" > Found element invalidation: {:?}", s);
            if self.insert_invalidation(s, InvalidationKind::Element, quirks_mode) {
                return;
            }
        }

        // The selector was of a form that we can't handle. Any element could
        // match it, so let's just bail out.
        debug!(" > Can't handle selector or OOMd, marking fully invalid");
        probe6888::decided(|| format!("{selector:?}"));
        self.invalidate_fully()
    }

    /// VIPER-PATCH(sheet-ancestor-subject): files `subject` under
    /// `ancestor`'s key in the pairs; false when out of memory.
    fn insert_pair(
        &mut self,
        ancestor: &Invalidation,
        subject: Invalidation,
        quirks_mode: QuirksMode,
    ) -> bool {
        let keys = match ancestor {
            Invalidation::Class(c) => {
                match self.pairs.classes.try_entry(c.0.clone(), quirks_mode) {
                    Ok(entry) => entry.or_default(),
                    Err(..) => return false,
                }
            },
            Invalidation::ID(i) => match self.pairs.ids.try_entry(i.0.clone(), quirks_mode) {
                Ok(entry) => entry.or_default(),
                Err(..) => return false,
            },
            Invalidation::LocalName { name, lower_name } => {
                if self.pairs.local_names.try_reserve(2).is_err() {
                    return false;
                }
                if name != lower_name {
                    let keys = self
                        .pairs
                        .local_names
                        .entry(lower_name.clone())
                        .or_default();
                    if !keys.contains(&subject) {
                        keys.push(subject.clone());
                    }
                }
                self.pairs.local_names.entry(name.clone()).or_default()
            },
            Invalidation::Attribute { name, lower_name } => {
                if name != lower_name {
                    let keys = self.pairs.attributes.entry(lower_name.clone()).or_default();
                    if !keys.contains(&subject) {
                        keys.push(subject.clone());
                    }
                }
                self.pairs.attributes.entry(name.clone()).or_default()
            },
        };
        if !keys.contains(&subject) {
            keys.push(subject);
        }
        true
    }

    fn insert_invalidation(
        &mut self,
        invalidation: Invalidation,
        kind: InvalidationKind,
        quirks_mode: QuirksMode,
    ) -> bool {
        match invalidation {
            Invalidation::Class(c) => {
                let entry = match self.buckets.classes.try_entry(c.0, quirks_mode) {
                    Ok(e) => e,
                    Err(..) => return false,
                };
                *entry.or_insert(InvalidationKind::None) |= kind;
            },
            Invalidation::ID(i) => {
                let entry = match self.buckets.ids.try_entry(i.0, quirks_mode) {
                    Ok(e) => e,
                    Err(..) => return false,
                };
                *entry.or_insert(InvalidationKind::None) |= kind;
            },
            Invalidation::Attribute { name, lower_name } => {
                if name != lower_name {
                    *self.buckets.attributes.entry(lower_name).or_insert(InvalidationKind::None) |= kind;
                }
                *self.buckets.attributes.entry(name).or_insert(InvalidationKind::None) |= kind;
            },
            Invalidation::LocalName { name, lower_name } => {
                let insert_lower = name != lower_name;
                if self.buckets.local_names.try_reserve(1).is_err() {
                    return false;
                }
                let entry = self.buckets.local_names.entry(name);
                *entry.or_insert(InvalidationKind::None) |= kind;
                if insert_lower {
                    if self.buckets.local_names.try_reserve(1).is_err() {
                        return false;
                    }
                    let entry = self.buckets.local_names.entry(lower_name);
                    *entry.or_insert(InvalidationKind::None) |= kind;
                }
            },
        }

        true
    }

    /// Collects invalidations for a given CSS rule, if not fully invalid already.
    pub fn rule_changed<S>(
        &mut self,
        stylesheet: &S,
        rule: &CssRule,
        guard: &SharedRwLockReadGuard,
        device: &Device,
        quirks_mode: QuirksMode,
        custom_media: &CustomMediaMap,
        change_kind: RuleChangeKind,
        ancestors: &[CssRuleRef],
    ) where
        S: StylesheetInDocument,
    {
        debug!("StylesheetInvalidationSet::rule_changed");
        if !stylesheet.enabled() || !stylesheet.is_effective_for_device(device, custom_media, guard)
        {
            debug!(" > Stylesheet was not effective");
            return; // Nothing to do here.
        }

        if ancestors
            .iter()
            .any(|r| !EffectiveRules::is_effective(guard, device, quirks_mode, custom_media, r))
        {
            debug!(" > Ancestor rules not effective");
            return;
        }

        if change_kind == RuleChangeKind::PositionTryDeclarations {
            // @position-try declaration changes need to be dealt explicitly, since the
            // declarations are mutable and we can't otherwise detect changes to them.
            match *rule {
                CssRule::PositionTry(ref pt) => {
                    self.cascade_data_difference
                        .changed_position_try_names
                        .insert(pt.read_with(guard).name.0.clone());
                },
                _ => debug_assert!(false, "how did position-try decls change on anything else?"),
            }
            return;
        }

        if self.style_fully_invalid {
            return;
        }

        // If the change is generic, we don't have the old rule information to know e.g., the old
        // media condition, or the old selector text, so we might need to invalidate more
        // aggressively. That only applies to the changed rules, for other rules we can just
        // collect invalidations as normal.
        let is_generic_change = change_kind == RuleChangeKind::Generic;
        self.collect_invalidations_for_rule(
            rule,
            guard,
            device,
            quirks_mode,
            is_generic_change,
            ancestors,
        );
        if self.style_fully_invalid {
            return;
        }

        if !is_generic_change
            && !EffectiveRules::is_effective(guard, device, quirks_mode, custom_media, &rule.into())
        {
            return;
        }

        let rules = EffectiveRulesIterator::effective_children(
            device,
            quirks_mode,
            custom_media,
            guard,
            rule,
        );
        for rule in rules {
            self.collect_invalidations_for_rule(
                rule,
                guard,
                device,
                quirks_mode,
                /* is_generic_change = */ false,
                // Note(dshin): Technically, the iterator should provide the ancestor chain as it traverses down, which sould be appended to `ancestors`, but it shouldn't matter.
                &[],
            );
            if self.style_fully_invalid {
                break;
            }
        }
    }

    /// Collects invalidations for a given CSS rule.
    fn collect_invalidations_for_rule(
        &mut self,
        rule: &CssRule,
        guard: &SharedRwLockReadGuard,
        device: &Device,
        quirks_mode: QuirksMode,
        is_generic_change: bool,
        ancestors: &[CssRuleRef],
    ) {
        use crate::stylesheets::CssRule::*;
        debug!("StylesheetInvalidationSet::collect_invalidations_for_rule");
        debug_assert!(!self.style_fully_invalid, "Not worth being here!");

        match *rule {
            Style(ref lock) => {
                if is_generic_change {
                    // TODO(emilio): We need to do this for selector / keyframe
                    // name / font-face changes, because we don't have the old
                    // selector / name.  If we distinguish those changes
                    // specially, then we can at least use this invalidation for
                    // style declaration changes.
                    return self.invalidate_fully();
                }

                let style_rule = lock.read_with(guard);
                for selector in style_rule.selectors.slice() {
                    self.collect_invalidations(selector, quirks_mode);
                    if self.style_fully_invalid {
                        return;
                    }
                }
            },
            NestedDeclarations(..) => {
                if ancestors.iter().any(|r| matches!(r, CssRuleRef::Scope(_))) {
                    self.invalidate_fully();
                }
            },
            Namespace(..) => {
                // It's not clear what handling changes for this correctly would
                // look like.
            },
            LayerStatement(..) => {
                // Layer statement insertions might alter styling order, so we need to always
                // invalidate fully.
                self.invalidate_fully()
            },
            Document(..) | Import(..) | Media(..) | Supports(..) | Container(..)
            | LayerBlock(..) | StartingStyle(..) | AppearanceBase(..) => {
                // Do nothing, relevant nested rules are visited as part of rule iteration.
            },
            FontFace(..) => {
                // Do nothing, @font-face doesn't affect computed style information on it's own.
                // We'll restyle when the font face loads, if needed.
            },
            Page(..) | Margin(..) => {
                // Do nothing, we don't support OM mutations on print documents, and page rules
                // can't affect anything else.
            },
            Keyframes(ref lock) => {
                if is_generic_change {
                    return self.invalidate_fully();
                }
                let keyframes_rule = lock.read_with(guard);
                if device.animation_name_may_be_referenced(&keyframes_rule.name) {
                    debug!(
                        " > Found @keyframes rule potentially referenced \
                         from the page, marking the whole tree invalid."
                    );
                    self.invalidate_fully();
                } else {
                    // Do nothing, this animation can't affect the style of existing elements.
                }
            },
            CounterStyle(..) | Property(..) | FontFeatureValues(..) | FontPaletteValues(..) => {
                debug!(" > Found unsupported rule, marking the whole subtree invalid.");
                self.invalidate_fully();
            },
            Scope(..) => {
                // Addition/removal of @scope requires re-evaluation of scope proximity to properly
                // figure out the styling order.
                self.invalidate_fully();
            },
            PositionTry(..) => {
                // @position-try changes doesn't change style-time information (only layout
                // information) and is handled by invalidate_position_try. So do nothing.
            },
            ViewTransition(..) => {
                // @view-transition doesn't affect element styles.
            },
            CustomMedia(..) => {
                // @custom-media might be referenced by other rules which we can't get a hand on in
                // here, so we don't know which elements are affected.
                //
                // TODO: Maybe track referenced custom-media rules like we do for @keyframe?
                self.invalidate_fully();
            },
        }
    }
}

/// Invalidates for any absolutely positioned element that references the given @position-try fallback names.
pub fn invalidate_position_try<E>(
    element: E,
    changed_names: &PrecomputedHashSet<Atom>,
    invalidate_self: &mut impl FnMut(E, &mut ElementData),
    invalidated_descendants: &mut impl FnMut(E),
) -> bool
where
    E: TElement,
{
    debug_assert!(
        !changed_names.is_empty(),
        "Don't call me if there's nothing to do"
    );
    let mut data = match element.mutate_data() {
        Some(data) => data,
        None => return false,
    };

    let mut self_invalid = false;
    let style = data.styles.primary();
    if style.clone_position().is_absolutely_positioned() {
        let fallbacks = style.clone_position_try_fallbacks();
        let referenced = fallbacks.value.0.iter().any(|f| match f {
            PositionTryFallbacksItem::IdentAndOrTactic(ident_or_tactic) => {
                changed_names.contains(&ident_or_tactic.ident.0)
            },
            PositionTryFallbacksItem::PositionArea(..) => false,
        });

        if referenced {
            self_invalid = true;
            invalidate_self(element, &mut data);
        }
    }
    let mut any_children_invalid = false;
    for child in element.traversal_children() {
        let Some(e) = child.as_element() else {
            continue;
        };
        any_children_invalid |=
            invalidate_position_try(e, changed_names, invalidate_self, invalidated_descendants);
    }
    if any_children_invalid {
        invalidated_descendants(element);
    }
    self_invalid || any_children_invalid
}
