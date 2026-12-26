/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! A property declaration block.

#![deny(missing_docs)]

use super::{
    property_counts, AllShorthand, ComputedValues, LogicalGroupSet, LonghandIdSet,
    LonghandIdSetIterator, NonCustomPropertyId, NonCustomPropertyIdSet, PropertyDeclaration,
    PropertyDeclarationId, PropertyId, ShorthandId, SourcePropertyDeclaration,
    SourcePropertyDeclarationDrain, SubpropertiesVec,
};

use crate::context::{QuirksMode, TreeCountingCaches};
use crate::custom_properties;
use crate::derives::*;
use crate::dom::{AttributeTracker, DummyElementContext};
use crate::error_reporting::{ContextualParseError, ParseErrorReporter};
use crate::parser::ParserContext;
use crate::properties::{
    animated_properties::{AnimationValue, AnimationValueMap},
    StyleBuilder,
};
use crate::rule_cache::RuleCacheConditions;
use crate::rule_tree::RuleCascadeFlags;
use crate::selector_map::PrecomputedHashSet;
use crate::selector_parser::SelectorImpl;
use crate::shared_lock::Locked;
use crate::stylesheets::container_rule::ContainerSizeQuery;
use crate::stylesheets::{CssRuleType, Origin, UrlExtraData};
// VIPER-PATCH(stylesheet-parse-options): the parse options.
use crate::stylesheets::ParseOptions;
use crate::stylist::Stylist;
use crate::typed_om::TypedValueList;
use crate::values::computed::Context;
use cssparser::{
    parse_important, AtRuleParser, CowRcStr, DeclarationParser, Delimiter, ParseErrorKind, Parser,
    ParserState, QualifiedRuleParser, RuleBodyItemParser, RuleBodyParser, SourceLocation,
};
use itertools::Itertools;
use selectors::SelectorList;
use servo_arc::Arc;
use smallbitvec::SmallBitVec;
use smallvec::SmallVec;
use std::borrow::Cow;
use std::fmt::{self, Write};
use std::iter::Zip;
use std::slice::Iter;
use std::sync::atomic::AtomicBool;
// VIPER-PATCH(lazy-declaration-blocks): a block's declarations, set at
// its first read when its parse was deferred.
use std::sync::OnceLock;
use style_traits::{
    CssString, CssStringWriter, CssWriter, ParseError, ParsingMode, StyleParseErrorKind, ToCss,
};
use thin_vec::ThinVec;

// VIPER-PATCH(lazy-declaration-blocks): deferred declaration parsing.
pub mod deferred;
use self::deferred::PendingBlock;
#[cfg(feature = "gecko")]
use malloc_size_of::{MallocSizeOf, MallocSizeOfOps};

/// A set of property declarations including animations and transitions.
#[derive(Default)]
pub struct AnimationDeclarations {
    /// Declarations for animations.
    pub animations: Option<Arc<Locked<PropertyDeclarationBlock>>>,
    /// Declarations for transitions.
    pub transitions: Option<Arc<Locked<PropertyDeclarationBlock>>>,
}

impl AnimationDeclarations {
    /// Whether or not this `AnimationDeclarations` is empty.
    pub fn is_empty(&self) -> bool {
        self.animations.is_none() && self.transitions.is_none()
    }
}

/// An enum describes how a declaration should update
/// the declaration block.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DeclarationUpdate {
    /// The given declaration doesn't update anything.
    None,
    /// The given declaration is new, and should be append directly.
    Append,
    /// The given declaration can be updated in-place at the given position.
    UpdateInPlace { pos: usize },
    /// The given declaration cannot be updated in-place, and an existing
    /// one needs to be removed at the given position.
    AppendAndRemove { pos: usize },
}

/// A struct describes how a declaration block should be updated by
/// a `SourcePropertyDeclaration`.
#[derive(Default)]
pub struct SourcePropertyDeclarationUpdate {
    updates: SubpropertiesVec<DeclarationUpdate>,
    new_count: usize,
    any_removal: bool,
}

/// A declaration [importance][importance].
///
/// [importance]: https://drafts.csswg.org/css-cascade/#importance
#[derive(Clone, Copy, Debug, Eq, Hash, MallocSizeOf, PartialEq)]
pub enum Importance {
    /// Indicates a declaration without `!important`.
    Normal,

    /// Indicates a declaration with `!important`.
    Important,
}

impl Default for Importance {
    fn default() -> Self {
        Self::Normal
    }
}

impl Importance {
    /// Return whether this is an important declaration.
    pub fn important(self) -> bool {
        match self {
            Self::Normal => false,
            Self::Important => true,
        }
    }
}

/// A set of properties.
#[derive(Clone, Debug, ToShmem, Default, MallocSizeOf)]
pub struct PropertyDeclarationIdSet {
    longhands: LonghandIdSet,
    custom: PrecomputedHashSet<custom_properties::Name>,
}

impl PropertyDeclarationIdSet {
    /// Add the given property to the set.
    pub fn insert(&mut self, id: PropertyDeclarationId) -> bool {
        match id {
            PropertyDeclarationId::Longhand(id) => {
                if self.longhands.contains(id) {
                    return false;
                }
                self.longhands.insert(id);
                true
            },
            PropertyDeclarationId::Custom(name) => self.custom.insert((*name).clone()),
        }
    }

    /// Return whether the given property is in the set.
    pub fn contains(&self, id: PropertyDeclarationId) -> bool {
        match id {
            PropertyDeclarationId::Longhand(id) => self.longhands.contains(id),
            PropertyDeclarationId::Custom(name) => self.custom.contains(name),
        }
    }

    /// Remove the given property from the set.
    pub fn remove(&mut self, id: PropertyDeclarationId) {
        match id {
            PropertyDeclarationId::Longhand(id) => self.longhands.remove(id),
            PropertyDeclarationId::Custom(name) => {
                self.custom.remove(name);
            },
        }
    }

    /// Remove all properties from the set.
    pub fn clear(&mut self) {
        self.longhands.clear();
        self.custom.clear();
    }

    /// Returns whether the set is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.longhands.is_empty() && self.custom.is_empty()
    }
    /// Returns whether this set contains any reset longhand.
    #[inline]
    pub fn contains_any_reset(&self) -> bool {
        self.longhands.contains_any_reset()
    }

    /// Returns whether this set contains all longhands in the specified set.
    #[inline]
    pub fn contains_all_longhands(&self, longhands: &LonghandIdSet) -> bool {
        self.longhands.contains_all(longhands)
    }

    /// Returns whether this set contains all properties in the specified set.
    #[inline]
    pub fn contains_all(&self, properties: &PropertyDeclarationIdSet) -> bool {
        if !self.longhands.contains_all(&properties.longhands) {
            return false;
        }
        if properties.custom.len() > self.custom.len() {
            return false;
        }
        properties
            .custom
            .iter()
            .all(|item| self.custom.contains(item))
    }

    /// Iterate over the current property declaration id set.
    pub fn iter(&self) -> PropertyDeclarationIdSetIterator<'_> {
        PropertyDeclarationIdSetIterator {
            longhands: self.longhands.iter(),
            custom: self.custom.iter(),
        }
    }
}

/// An iterator over a set of longhand ids.
pub struct PropertyDeclarationIdSetIterator<'a> {
    longhands: LonghandIdSetIterator<'a>,
    custom: std::collections::hash_set::Iter<'a, custom_properties::Name>,
}

impl<'a> Iterator for PropertyDeclarationIdSetIterator<'a> {
    type Item = PropertyDeclarationId<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        // LonghandIdSetIterator's implementation always returns None
        // after it did it once, so the code below will then continue
        // to iterate over the custom properties.
        match self.longhands.next() {
            Some(id) => Some(PropertyDeclarationId::Longhand(id)),
            None => self.custom.next().map(PropertyDeclarationId::Custom),
        }
    }
}

/// Overridden declarations are skipped.
///
/// VIPER-PATCH(lazy-declaration-blocks): a block a sheet's parse deferred
/// holds its declarations as text until its first read, which parses them
/// (`deferred`); every read and write of the declarations goes through
/// `parsed()` or `parsed_mut()`.
pub struct PropertyDeclarationBlock {
    /// The declarations, set at construction or at the first read of a
    /// deferred block.
    parsed: OnceLock<ParsedDeclarations>,

    /// A deferred block's text, taken by its first read.
    pending: parking_lot::Mutex<Option<Box<PendingBlock>>>,

    /// Whether this declaration block may be mutated by CSSOM without copying.
    /// Set when a declaration is shared across elements and needs to be copied, even when not in
    /// the rule tree, e.g. via the style attribute or the XUL prototype caches.
    pub immutable: AtomicBool,
}

/// VIPER-PATCH(lazy-declaration-blocks): a block's declarations, the fields
/// upstream's `PropertyDeclarationBlock` holds itself.
#[cfg_attr(feature = "gecko", derive(MallocSizeOf))]
#[derive(Default)]
pub struct ParsedDeclarations {
    /// The group of declarations, along with their importance.
    ///
    /// Only deduplicated declarations appear here.
    declarations: ThinVec<PropertyDeclaration>,

    /// The "important" flag for each declaration in `declarations`.
    declarations_importance: SmallBitVec,

    /// The set of properties that are present in the block.
    property_ids: PropertyDeclarationIdSet,
}

impl Default for PropertyDeclarationBlock {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "gecko")]
impl MallocSizeOf for PropertyDeclarationBlock {
    fn size_of(&self, ops: &mut MallocSizeOfOps) -> usize {
        self.parsed.get().map_or(0, |parsed| parsed.size_of(ops))
    }
}

impl PropertyDeclarationBlock {
    /// A block holding `parsed`.
    fn from_parsed(parsed: ParsedDeclarations) -> Self {
        Self {
            parsed: OnceLock::from(parsed),
            pending: parking_lot::Mutex::new(None),
            immutable: AtomicBool::new(false),
        }
    }

    /// A block whose declarations parse from `pending` at its first read.
    pub fn deferred(pending: Box<PendingBlock>) -> Self {
        Self {
            parsed: OnceLock::new(),
            pending: parking_lot::Mutex::new(Some(pending)),
            immutable: AtomicBool::new(false),
        }
    }

    /// Whether the block's declarations are still unparsed text.
    pub fn is_deferred(&self) -> bool {
        self.parsed.get().is_none()
    }

    /// The number of declarations, without parsing a deferred block: for one
    /// still deferred, the declarations its text names, before shorthands
    /// expand.
    pub fn declaration_count_hint(&self) -> usize {
        if let Some(parsed) = self.parsed.get() {
            return parsed.declarations.len();
        }
        let pending = self.pending.lock().as_ref().map(|pending| pending.count());
        pending.unwrap_or_else(|| self.len())
    }

    /// Whether the block may declare one of `longhands`, without parsing a
    /// deferred block: exact for a parsed one, and for one still deferred
    /// never wrongly `false` ([`PendingBlock::may_declare`]).
    pub fn may_declare(&self, longhands: &LonghandIdSet) -> bool {
        if self.is_deferred() {
            if let Some(pending) = self.pending.lock().as_ref() {
                return pending.may_declare(longhands);
            }
        }
        (longhands.iter()).any(|id| self.contains(PropertyDeclarationId::Longhand(id)))
    }

    /// The declarations, parsing a deferred block's text first.
    #[inline]
    fn parsed(&self) -> &ParsedDeclarations {
        self.parsed.get_or_init(|| {
            let pending = self.pending.lock().take();
            pending.map_or_else(ParsedDeclarations::default, |pending| pending.parse())
        })
    }

    /// The declarations to change, parsing a deferred block's text first.
    #[inline]
    fn parsed_mut(&mut self) -> &mut ParsedDeclarations {
        if self.parsed.get().is_none() {
            let pending = self.pending.get_mut().take();
            let parsed =
                pending.map_or_else(ParsedDeclarations::default, |pending| pending.parse());
            self.parsed = OnceLock::from(parsed);
        }
        match self.parsed.get_mut() {
            Some(parsed) => parsed,
            // Set just above.
            None => unreachable!("a block's declarations are set before they change"),
        }
    }

    /// The declarations, taken out of the block.
    fn into_parsed(mut self) -> ParsedDeclarations {
        std::mem::take(self.parsed_mut())
    }
}

impl to_shmem::ToShmem for PropertyDeclarationBlock {
    fn to_shmem(&self, builder: &mut to_shmem::SharedMemoryBuilder) -> to_shmem::Result<Self> {
        use std::mem::ManuallyDrop;
        let parsed = self.parsed();
        let declarations = parsed.declarations.to_shmem(builder)?;
        let declarations_importance = parsed.declarations_importance.to_shmem(builder)?;
        let property_ids = parsed.property_ids.to_shmem(builder)?;
        let block = Self::from_parsed(ParsedDeclarations {
            declarations: ManuallyDrop::into_inner(declarations),
            declarations_importance: ManuallyDrop::into_inner(declarations_importance),
            property_ids: ManuallyDrop::into_inner(property_ids),
        });
        block.immutable.store(true, std::sync::atomic::Ordering::Relaxed);
        Ok(ManuallyDrop::new(block))
    }
}

impl Clone for PropertyDeclarationBlock {
    fn clone(&self) -> Self {
        // VIPER-PATCH(lazy-declaration-blocks): a deferred block's copy
        // stays deferred, on the same shared text.
        let pending = self.pending.lock().clone();
        if let Some(pending) = pending {
            return Self::deferred(pending);
        }
        let parsed = self.parsed();
        Self::from_parsed(ParsedDeclarations {
            declarations: parsed.declarations.clone(),
            declarations_importance: parsed.declarations_importance.clone(),
            property_ids: parsed.property_ids.clone(),
        })
    }
}

impl PartialEq for PropertyDeclarationBlock {
    fn eq(&self, other: &Self) -> bool {
        // property_ids must be equal if declarations are equal, so we don't
        // need to compare them explicitly.
        // immutable doesn't matter for equality either.
        let (this, other) = (self.parsed(), other.parsed());
        this.declarations == other.declarations
            && this.declarations_importance == other.declarations_importance
    }
}

/// Iterator over `(PropertyDeclaration, Importance)` pairs.
pub struct DeclarationImportanceIterator<'a> {
    iter: Zip<Iter<'a, PropertyDeclaration>, smallbitvec::Iter<'a>>,
}

impl<'a> Default for DeclarationImportanceIterator<'a> {
    fn default() -> Self {
        Self {
            iter: [].iter().zip(smallbitvec::Iter::default()),
        }
    }
}

impl<'a> DeclarationImportanceIterator<'a> {
    /// Constructor.
    fn new(declarations: &'a [PropertyDeclaration], important: &'a SmallBitVec) -> Self {
        DeclarationImportanceIterator {
            iter: declarations.iter().zip(important.iter()),
        }
    }
}

impl<'a> Iterator for DeclarationImportanceIterator<'a> {
    type Item = (&'a PropertyDeclaration, Importance);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next().map(|(decl, important)| {
            (
                decl,
                if important {
                    Importance::Important
                } else {
                    Importance::Normal
                },
            )
        })
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl<'a> DoubleEndedIterator for DeclarationImportanceIterator<'a> {
    #[inline(always)]
    fn next_back(&mut self) -> Option<Self::Item> {
        self.iter.next_back().map(|(decl, important)| {
            (
                decl,
                if important {
                    Importance::Important
                } else {
                    Importance::Normal
                },
            )
        })
    }
}

/// Iterator for AnimationValue to be generated from PropertyDeclarationBlock.
pub struct AnimationValueIterator<'a, 'cx, 'cx_a: 'cx> {
    iter: DeclarationImportanceIterator<'a>,
    context: &'cx mut Context<'cx_a>,
    style: &'a ComputedValues,
    default_values: &'a ComputedValues,
}

impl<'a, 'cx, 'cx_a: 'cx> AnimationValueIterator<'a, 'cx, 'cx_a> {
    fn new(
        declarations: &'a PropertyDeclarationBlock,
        context: &'cx mut Context<'cx_a>,
        style: &'a ComputedValues,
        default_values: &'a ComputedValues,
    ) -> AnimationValueIterator<'a, 'cx, 'cx_a> {
        AnimationValueIterator {
            iter: declarations.declaration_importance_iter(),
            context,
            style,
            default_values,
        }
    }
}

impl<'a, 'cx, 'cx_a: 'cx> Iterator for AnimationValueIterator<'a, 'cx, 'cx_a> {
    type Item = AnimationValue;
    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let (decl, importance) = self.iter.next()?;

            if importance.important() {
                continue;
            }

            let animation = AnimationValue::from_declaration(
                decl,
                self.context,
                self.style,
                self.default_values,
                // TODO (descalante): should be able to get an attr from an animated element
                &mut AttributeTracker::new_dummy(),
            );

            if let Some(anim) = animation {
                return Some(anim);
            }
        }
    }
}

impl fmt::Debug for PropertyDeclarationBlock {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.parsed().declarations.fmt(f)
    }
}

impl PropertyDeclarationBlock {
    /// Returns the number of declarations in the block.
    #[inline]
    pub fn len(&self) -> usize {
        self.parsed().declarations.len()
    }

    /// Returns whether the block is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.parsed().declarations.is_empty()
    }

    /// Create an empty block
    #[inline]
    pub fn new() -> Self {
        Self::from_parsed(ParsedDeclarations {
            declarations: ThinVec::new(),
            declarations_importance: SmallBitVec::new(),
            property_ids: PropertyDeclarationIdSet::default(),
        })
    }

    /// Create a block with a single declaration
    pub fn with_one(declaration: PropertyDeclaration, importance: Importance) -> Self {
        let mut property_ids = PropertyDeclarationIdSet::default();
        property_ids.insert(declaration.id());
        let mut declarations = ThinVec::with_capacity(1);
        declarations.push(declaration);
        Self::from_parsed(ParsedDeclarations {
            declarations,
            declarations_importance: SmallBitVec::from_elem(1, importance.important()),
            property_ids,
        })
    }

    /// The declarations in this block
    #[inline]
    pub fn declarations(&self) -> &[PropertyDeclaration] {
        &self.parsed().declarations
    }

    /// The `important` flags for declarations in this block
    #[inline]
    pub fn declarations_importance(&self) -> &SmallBitVec {
        &self.parsed().declarations_importance
    }

    /// Iterate over `(PropertyDeclaration, Importance)` pairs
    #[inline]
    pub fn declaration_importance_iter(&self) -> DeclarationImportanceIterator<'_> {
        let parsed = self.parsed();
        DeclarationImportanceIterator::new(&parsed.declarations, &parsed.declarations_importance)
    }

    /// Iterate over `PropertyDeclaration` for Importance::Normal
    #[inline]
    pub fn normal_declaration_iter(&self) -> impl DoubleEndedIterator<Item = &PropertyDeclaration> {
        self.declaration_importance_iter()
            .filter(|(_, importance)| !importance.important())
            .map(|(declaration, _)| declaration)
    }

    /// Return an iterator of (AnimatableLonghand, AnimationValue).
    #[inline]
    pub fn to_animation_value_iter<'a, 'cx, 'cx_a: 'cx>(
        &'a self,
        context: &'cx mut Context<'cx_a>,
        style: &'a ComputedValues,
        default_values: &'a ComputedValues,
    ) -> AnimationValueIterator<'a, 'cx, 'cx_a> {
        AnimationValueIterator::new(self, context, style, default_values)
    }

    /// Returns whether this block contains any declaration with `!important`.
    ///
    /// This is based on the `declarations_importance` bit-vector,
    /// which should be maintained whenever `declarations` is changed.
    #[inline]
    pub fn any_important(&self) -> bool {
        !self.parsed().declarations_importance.all_false()
    }

    /// Returns whether this block contains any declaration without `!important`.
    ///
    /// This is based on the `declarations_importance` bit-vector,
    /// which should be maintained whenever `declarations` is changed.
    #[inline]
    pub fn any_normal(&self) -> bool {
        !self.parsed().declarations_importance.all_true()
    }

    /// Returns a `PropertyDeclarationIdSet` representing the properties that are changed in
    /// this block.
    #[inline]
    pub fn property_ids(&self) -> &PropertyDeclarationIdSet {
        &self.parsed().property_ids
    }

    /// Returns whether this block contains a declaration of a given property id.
    #[inline]
    pub fn contains(&self, id: PropertyDeclarationId) -> bool {
        self.parsed().property_ids.contains(id)
    }

    /// Returns whether this block contains any reset longhand.
    #[inline]
    pub fn contains_any_reset(&self) -> bool {
        self.parsed().property_ids.contains_any_reset()
    }

    /// Get a declaration for a given property.
    ///
    /// NOTE: This is linear time in the case of custom properties or in the
    /// case the longhand is actually in the declaration block.
    #[inline]
    pub fn get(
        &self,
        property: PropertyDeclarationId,
    ) -> Option<(&PropertyDeclaration, Importance)> {
        if !self.contains(property) {
            return None;
        }
        self.declaration_importance_iter()
            .find(|(declaration, _)| declaration.id() == property)
    }

    /// Tries to serialize a given shorthand from the declarations in this
    /// block.
    pub fn shorthand_to_css(
        &self,
        shorthand: ShorthandId,
        dest: &mut CssStringWriter,
    ) -> fmt::Result {
        // Step 1.2.1 of
        // https://drafts.csswg.org/cssom/#dom-cssstyledeclaration-getpropertyvalue
        let mut list = SmallVec::<[&_; 10]>::new();
        let mut important_count = 0;

        // Step 1.2.2
        for longhand in shorthand.longhands() {
            // Step 1.2.2.1
            let declaration = self.get(PropertyDeclarationId::Longhand(longhand));

            // Step 1.2.2.2 & 1.2.2.3
            match declaration {
                Some((declaration, importance)) => {
                    list.push(declaration);
                    if importance.important() {
                        important_count += 1;
                    }
                },
                None => return Ok(()),
            }
        }

        // If there is one or more longhand with important, and one or more
        // without important, we don't serialize it as a shorthand.
        if important_count > 0 && important_count != list.len() {
            return Ok(());
        }

        // Step 1.2.3
        // We don't print !important when serializing individual properties,
        // so we treat this as a normal-importance property
        match shorthand.get_shorthand_appendable_value(&list) {
            Some(appendable_value) => append_declaration_value(dest, appendable_value),
            None => Ok(()),
        }
    }

    /// Find the value of the given property in this block and serialize it
    ///
    /// <https://drafts.csswg.org/cssom/#dom-cssstyledeclaration-getpropertyvalue>
    pub fn property_value_to_css(
        &self,
        property: &PropertyId,
        dest: &mut CssStringWriter,
    ) -> fmt::Result {
        // Step 1.1: done when parsing a string to PropertyId

        // Step 1.2
        let longhand_or_custom = match property.as_shorthand() {
            Ok(shorthand) => return self.shorthand_to_css(shorthand, dest),
            Err(longhand_or_custom) => longhand_or_custom,
        };

        if let Some((value, _importance)) = self.get(longhand_or_custom) {
            // Step 2
            value.to_css(dest)
        } else {
            // Step 3
            Ok(())
        }
    }

    /// <https://drafts.csswg.org/cssom/#dom-cssstyledeclaration-getpropertypriority>
    pub fn property_priority(&self, property: &PropertyId) -> Importance {
        // Step 1: done when parsing a string to PropertyId

        // Step 2
        match property.as_shorthand() {
            Ok(shorthand) => {
                // Step 2.1 & 2.2 & 2.3
                if shorthand.longhands().all(|l| {
                    self.get(PropertyDeclarationId::Longhand(l))
                        .is_some_and(|(_, importance)| importance.important())
                }) {
                    Importance::Important
                } else {
                    Importance::Normal
                }
            },
            Err(longhand_or_custom) => {
                // Step 3
                self.get(longhand_or_custom)
                    .map_or(Importance::Normal, |(_, importance)| importance)
            },
        }
    }

    /// Find the value of the given property in this block and reify it.
    /// Returns `Err(())` if the property is not present in this declaration
    /// block.
    pub fn property_value_to_typed_value_list(
        &self,
        property: &PropertyId,
    ) -> Result<Option<TypedValueList>, ()> {
        match property.as_shorthand() {
            Ok(shorthand) => {
                if shorthand
                    .longhands()
                    .all(|longhand| self.contains(PropertyDeclarationId::Longhand(longhand)))
                {
                    Ok(None)
                } else {
                    Err(())
                }
            },
            Err(longhand_or_custom) => match self.get(longhand_or_custom) {
                Some((value, _importance)) => Ok(value.to_typed_value_list()),
                None => Err(()),
            },
        }
    }

    /// Adds or overrides the declaration for a given property in this block.
    ///
    /// See the documentation of `push` to see what impact `source` has when the
    /// property is already there.
    pub fn extend(
        &mut self,
        mut drain: SourcePropertyDeclarationDrain,
        importance: Importance,
    ) -> bool {
        let all_shorthand_len = match drain.all_shorthand {
            AllShorthand::NotSet => 0,
            AllShorthand::CSSWideKeyword(_) | AllShorthand::WithVariables(_) => {
                property_counts::ALL_SHORTHAND_EXPANDED
            },
        };
        let push_calls_count = drain.declarations.len() + all_shorthand_len;

        // With deduplication the actual length increase may be less than this.
        self.parsed_mut().declarations.reserve(push_calls_count);

        let mut changed = false;
        for decl in &mut drain.declarations {
            changed |= self.push(decl, importance);
        }
        drain
            .all_shorthand
            .declarations()
            .fold(changed, |changed, decl| {
                changed | self.push(decl, importance)
            })
    }

    /// Adds or overrides the declaration for a given property in this block.
    ///
    /// Returns whether the declaration has changed.
    ///
    /// This is only used for parsing and internal use.
    pub fn push(&mut self, declaration: PropertyDeclaration, importance: Importance) -> bool {
        let this = self.parsed_mut();
        let id = declaration.id();
        if !this.property_ids.insert(id) {
            let mut index_to_remove = None;
            for (i, slot) in this.declarations.iter_mut().enumerate() {
                if slot.id() != id {
                    continue;
                }

                let important = this.declarations_importance[i];

                // For declarations from parsing, non-important declarations
                // shouldn't override existing important one.
                if important && !importance.important() {
                    return false;
                }

                index_to_remove = Some(i);
                break;
            }

            if let Some(index) = index_to_remove {
                this.declarations.remove(index);
                this.declarations_importance.remove(index);
                this.declarations.push(declaration);
                this.declarations_importance.push(importance.important());
                return true;
            }
        }

        this.declarations.push(declaration);
        this.declarations_importance.push(importance.important());
        true
    }

    /// Prepares updating this declaration block with the given
    /// `SourcePropertyDeclaration` and importance, and returns whether
    /// there is something to update.
    pub fn prepare_for_update(
        &self,
        source_declarations: &SourcePropertyDeclaration,
        importance: Importance,
        updates: &mut SourcePropertyDeclarationUpdate,
    ) -> bool {
        debug_assert!(updates.updates.is_empty());
        // Check whether we are updating for an all shorthand change.
        if !matches!(source_declarations.all_shorthand, AllShorthand::NotSet) {
            debug_assert!(source_declarations.declarations.is_empty());
            return source_declarations
                .all_shorthand
                .declarations()
                .any(|decl| {
                    !self.contains(decl.id())
                        || self
                            .parsed()
                            .declarations
                            .iter()
                            .enumerate()
                            .find(|&(_, d)| d.id() == decl.id())
                            .is_none_or(|(i, d)| {
                                let important = self.parsed().declarations_importance[i];
                                *d != decl || important != importance.important()
                            })
                });
        }
        // Fill `updates` with update information.
        let mut any_update = false;
        let new_count = &mut updates.new_count;
        let any_removal = &mut updates.any_removal;
        let updates = &mut updates.updates;
        updates.extend(
            source_declarations
                .declarations
                .iter()
                .map(|declaration| {
                    if !self.contains(declaration.id()) {
                        return DeclarationUpdate::Append;
                    }
                    let longhand_id = declaration.id().as_longhand();
                    if let Some(longhand_id) = longhand_id {
                        if let Some(logical_group) = longhand_id.logical_group() {
                            let mut needs_append = false;
                            for (pos, decl) in self.parsed().declarations.iter().enumerate().rev() {
                                let id = match decl.id().as_longhand() {
                                    Some(id) => id,
                                    None => continue,
                                };
                                if id == longhand_id {
                                    if needs_append {
                                        return DeclarationUpdate::AppendAndRemove { pos };
                                    }
                                    let important = self.parsed().declarations_importance[pos];
                                    if decl == declaration && important == importance.important() {
                                        return DeclarationUpdate::None;
                                    }
                                    return DeclarationUpdate::UpdateInPlace { pos };
                                }
                                if !needs_append
                                    && id.logical_group() == Some(logical_group)
                                    && id.is_logical() != longhand_id.is_logical()
                                {
                                    needs_append = true;
                                }
                            }
                            unreachable!("Longhand should be found in loop above");
                        }
                    }
                    self.parsed().declarations
                        .iter()
                        .enumerate()
                        .find(|&(_, decl)| decl.id() == declaration.id())
                        .map_or(DeclarationUpdate::Append, |(pos, decl)| {
                            let important = self.parsed().declarations_importance[pos];
                            if decl == declaration && important == importance.important() {
                                DeclarationUpdate::None
                            } else {
                                DeclarationUpdate::UpdateInPlace { pos }
                            }
                        })
                })
                .inspect(|update| {
                    if matches!(update, DeclarationUpdate::None) {
                        return;
                    }
                    any_update = true;
                    match update {
                        DeclarationUpdate::Append => {
                            *new_count += 1;
                        },
                        DeclarationUpdate::AppendAndRemove { .. } => {
                            *any_removal = true;
                        },
                        _ => {},
                    }
                }),
        );
        any_update
    }

    /// Update this declaration block with the given data.
    pub fn update(
        &mut self,
        drain: SourcePropertyDeclarationDrain,
        importance: Importance,
        updates: &mut SourcePropertyDeclarationUpdate,
    ) {
        let this = self.parsed_mut();
        let important = importance.important();
        if !matches!(drain.all_shorthand, AllShorthand::NotSet) {
            debug_assert!(updates.updates.is_empty());
            for decl in drain.all_shorthand.declarations() {
                let id = decl.id();
                if this.property_ids.insert(id) {
                    this.declarations.push(decl);
                    this.declarations_importance.push(important);
                } else {
                    let (idx, slot) = this
                        .declarations
                        .iter_mut()
                        .enumerate()
                        .find(|(_, d)| d.id() == decl.id())
                        .unwrap();
                    *slot = decl;
                    this.declarations_importance.set(idx, important);
                }
            }
            return;
        }

        this.declarations.reserve(updates.new_count);
        if updates.any_removal {
            // Prepare for removal and fixing update positions.
            struct UpdateOrRemoval<'a> {
                item: &'a mut DeclarationUpdate,
                pos: usize,
                remove: bool,
            }
            let mut updates_and_removals: SubpropertiesVec<UpdateOrRemoval> = updates
                .updates
                .iter_mut()
                .filter_map(|item| {
                    let (pos, remove) = match *item {
                        DeclarationUpdate::UpdateInPlace { pos } => (pos, false),
                        DeclarationUpdate::AppendAndRemove { pos } => (pos, true),
                        _ => return None,
                    };
                    Some(UpdateOrRemoval { item, pos, remove })
                })
                .collect();
            // Execute removals. It's important to do it in reverse index order,
            // so that removing doesn't invalidate following positions.
            updates_and_removals.sort_unstable_by_key(|update| update.pos);
            updates_and_removals
                .iter()
                .rev()
                .filter(|update| update.remove)
                .for_each(|update| {
                    this.declarations.remove(update.pos);
                    this.declarations_importance.remove(update.pos);
                });
            // Fixup pos field for updates.
            let mut removed_count = 0;
            for update in updates_and_removals.iter_mut() {
                if update.remove {
                    removed_count += 1;
                    continue;
                }
                debug_assert_eq!(
                    *update.item,
                    DeclarationUpdate::UpdateInPlace { pos: update.pos }
                );
                *update.item = DeclarationUpdate::UpdateInPlace {
                    pos: update.pos - removed_count,
                };
            }
        }
        // Execute updates and appends.
        for (decl, update) in drain.declarations.zip_eq(updates.updates.iter()) {
            match *update {
                DeclarationUpdate::None => {},
                DeclarationUpdate::Append | DeclarationUpdate::AppendAndRemove { .. } => {
                    this.property_ids.insert(decl.id());
                    this.declarations.push(decl);
                    this.declarations_importance.push(important);
                },
                DeclarationUpdate::UpdateInPlace { pos } => {
                    this.declarations[pos] = decl;
                    this.declarations_importance.set(pos, important);
                },
            }
        }
        updates.updates.clear();
    }

    /// Returns the first declaration that would be removed by removing
    /// `property`.
    #[inline]
    pub fn first_declaration_to_remove(&self, property: &PropertyId) -> Option<usize> {
        if let Err(longhand_or_custom) = property.as_shorthand() {
            if !self.contains(longhand_or_custom) {
                return None;
            }
        }

        self.parsed().declarations
            .iter()
            .position(|declaration| declaration.id().is_or_is_longhand_of(property))
    }

    /// Removes a given declaration at a given index.
    #[inline]
    fn remove_declaration_at(&mut self, i: usize) {
        let this = self.parsed_mut();
        this.property_ids.remove(this.declarations[i].id());
        this.declarations_importance.remove(i);
        this.declarations.remove(i);
    }

    /// Clears all the declarations from this block.
    #[inline]
    pub fn clear(&mut self) {
        // VIPER-PATCH(lazy-declaration-blocks): a deferred block clears
        // without parsing its text.
        *self.pending.get_mut() = None;
        self.parsed = OnceLock::from(ParsedDeclarations::default());
    }

    /// <https://drafts.csswg.org/cssom/#dom-cssstyledeclaration-removeproperty>
    ///
    /// `first_declaration` needs to be the result of
    /// `first_declaration_to_remove`.
    #[inline]
    pub fn remove_property(&mut self, property: &PropertyId, first_declaration: usize) {
        debug_assert_eq!(
            Some(first_declaration),
            self.first_declaration_to_remove(property)
        );
        debug_assert!(self.parsed().declarations[first_declaration]
            .id()
            .is_or_is_longhand_of(property));

        self.remove_declaration_at(first_declaration);

        let shorthand = match property.as_shorthand() {
            Ok(s) => s,
            Err(_longhand_or_custom) => return,
        };

        let mut i = first_declaration;
        let mut len = self.len();
        while i < len {
            if !self.parsed().declarations[i].id().is_longhand_of(shorthand) {
                i += 1;
                continue;
            }

            self.remove_declaration_at(i);
            len -= 1;
        }
    }

    /// Take a declaration block known to contain a single property and serialize it.
    pub fn single_value_to_css(
        &self,
        property: &PropertyId,
        dest: &mut CssStringWriter,
        computed_values: Option<&ComputedValues>,
        stylist: &Stylist,
    ) -> fmt::Result {
        if let Ok(shorthand) = property.as_shorthand() {
            return self.shorthand_to_css(shorthand, dest);
        }

        // FIXME(emilio): Should this assert, or assert that the declaration is
        // the property we expect?
        let declaration = match self.parsed().declarations.first() {
            Some(d) => d,
            None => return Err(fmt::Error),
        };

        let mut rule_cache_conditions = RuleCacheConditions::default();
        let mut tree_counting_caches = TreeCountingCaches::default();
        let mut context = Context::new(
            StyleBuilder::new(
                stylist.device(),
                Some(stylist),
                computed_values,
                None,
                None,
                false,
            ),
            stylist.quirks_mode(),
            &mut rule_cache_conditions,
            ContainerSizeQuery::none(),
            RuleCascadeFlags::empty(),
            &DummyElementContext {},
            &mut tree_counting_caches,
        );

        if let Some(cv) = computed_values {
            context.builder.substitution_functions.custom_properties =
                cv.custom_properties().clone();
        };

        match (declaration, computed_values) {
            // If we have a longhand declaration with variables, those variables
            // will be stored as unparsed values.
            //
            // As a temporary measure to produce sensible results in Gecko's
            // getKeyframes() implementation for CSS animations, if
            // |computed_values| is supplied, we use it to expand such variable
            // declarations. This will be fixed properly in Gecko bug 1391537.
            (PropertyDeclaration::WithVariables(declaration), Some(_)) => declaration
                .value
                .substitute_variables(
                    declaration.id,
                    &context.builder.substitution_functions,
                    stylist,
                    &context,
                    &mut Default::default(),
                    &mut AttributeTracker::new_dummy(),
                )
                .to_css(dest),
            (d, _) => d.to_css(dest),
        }
    }

    /// Convert AnimationValueMap to PropertyDeclarationBlock.
    pub fn from_animation_value_map(animation_value_map: &AnimationValueMap) -> Self {
        let len = animation_value_map.len();
        let mut declarations = ThinVec::with_capacity(len);
        let mut property_ids = PropertyDeclarationIdSet::default();

        for (property, animation_value) in animation_value_map.iter() {
            property_ids.insert(property.as_borrowed());
            declarations.push(animation_value.uncompute());
        }

        Self::from_parsed(ParsedDeclarations {
            declarations,
            property_ids,
            declarations_importance: SmallBitVec::from_elem(len, false),
        })
    }

    /// Returns true if the declaration block has a CSSWideKeyword for the given
    /// property.
    pub fn has_css_wide_keyword(&self, property: &PropertyId) -> bool {
        if let Err(longhand_or_custom) = property.as_shorthand() {
            if !self.parsed().property_ids.contains(longhand_or_custom) {
                return false;
            }
        }
        self.parsed().declarations.iter().any(|decl| {
            decl.id().is_or_is_longhand_of(property) && decl.get_css_wide_keyword().is_some()
        })
    }

    /// The longhands of `shorthand`, if this block declares every one of them.
    ///
    /// VIPER-PATCH(shorthand-early-out): it stops at the first longhand the
    /// block does not declare. Almost every longhand maps to `all`, whose
    /// hundreds of longhands few blocks hold.
    fn all_longhands_of(&self, shorthand: ShorthandId) -> Option<LonghandIdSet> {
        // TODO(emilio): This could just index in an array if we remove
        // pref-controlled longhands.
        let mut longhands = LonghandIdSet::new();
        for longhand in shorthand.longhands() {
            if !self.contains(PropertyDeclarationId::Longhand(longhand)) {
                return None;
            }
            longhands.insert(longhand);
        }
        Some(longhands)
    }

    /// Like the method on ToCss, but without the type parameter to avoid
    /// accidentally monomorphizing this large function multiple times for
    /// different writers.
    ///
    /// https://drafts.csswg.org/cssom/#serialize-a-css-declaration-block
    pub fn to_css(&self, dest: &mut CssStringWriter) -> fmt::Result {
        let mut is_first_serialization = true; // trailing serializations should have a prepended space

        // Step 1 -> dest = result list

        // Step 2
        //
        // NOTE(emilio): We reuse this set for both longhands and shorthands
        // with subtly different meaning. For longhands, only longhands that
        // have actually been serialized (either by themselves, or as part of a
        // shorthand) appear here. For shorthands, all the shorthands that we've
        // attempted to serialize appear here.
        let mut already_serialized = NonCustomPropertyIdSet::new();

        // Step 3
        'declaration_loop: for (declaration, importance) in self.declaration_importance_iter() {
            // Step 3.1
            let property = declaration.id();
            let longhand_id = match property {
                PropertyDeclarationId::Longhand(id) => id,
                PropertyDeclarationId::Custom(..) => {
                    // Given the invariants that there are no duplicate
                    // properties in a declaration block, and that custom
                    // properties can't be part of a shorthand, we can just care
                    // about them here.
                    append_serialization(
                        dest,
                        &property,
                        AppendableValue::Declaration(declaration),
                        importance,
                        &mut is_first_serialization,
                    )?;
                    continue;
                },
            };

            // Step 3.2
            if already_serialized.contains(longhand_id.into()) {
                continue;
            }

            // Steps 3.3 & 3.4
            for shorthand in longhand_id.shorthands() {
                // We already attempted to serialize this shorthand before.
                if already_serialized.contains(shorthand.into()) {
                    continue;
                }
                already_serialized.insert(shorthand.into());

                if shorthand.is_legacy_shorthand()
                    && !(shorthand.allows_disabled_subproperties()
                        && !NonCustomPropertyId::from(longhand_id).enabled_for_all_content())
                {
                    // TODO(Bug 1540681): Remove when shipping line-clamp.
                    continue;
                }

                // Step 3.3.1:
                //     Let longhands be an array consisting of all CSS
                //     declarations in declaration block’s declarations that
                //     that are not in already serialized and have a property
                //     name that maps to one of the shorthand properties in
                //     shorthands.
                //
                // Step 3.4.2
                //     If all properties that map to shorthand are not present
                //     in longhands, continue with the steps labeled shorthand
                //     loop.
                //
                // VIPER-PATCH(shorthand-early-out): both steps stop at the
                // first longhand this block does not declare.
                let Some(longhands) = self.all_longhands_of(shorthand) else {
                    continue;
                };

                // Step 3.4.3:
                //     Let current longhands be an empty array.
                let mut current_longhands = SmallVec::<[&_; 10]>::new();
                let mut logical_groups = LogicalGroupSet::new();
                let mut saw_one = false;
                let mut logical_mismatch = false;
                let mut seen = LonghandIdSet::new();
                let mut important_count = 0;

                // Step 3.4.4:
                //    Append all CSS declarations in longhands that have a
                //    property name that maps to shorthand to current longhands.
                for (declaration, importance) in self.declaration_importance_iter() {
                    let longhand = match declaration.id() {
                        PropertyDeclarationId::Longhand(id) => id,
                        PropertyDeclarationId::Custom(..) => continue,
                    };

                    if longhands.contains(longhand) {
                        saw_one = true;
                        if importance.important() {
                            important_count += 1;
                        }
                        current_longhands.push(declaration);
                        if shorthand != ShorthandId::All {
                            // All is special because it contains both physical
                            // and logical longhands.
                            if let Some(g) = longhand.logical_group() {
                                logical_groups.insert(g);
                            }
                            seen.insert(longhand);
                            if seen == longhands {
                                break;
                            }
                        }
                    } else if saw_one {
                        if let Some(g) = longhand.logical_group() {
                            if logical_groups.contains(g) {
                                logical_mismatch = true;
                                break;
                            }
                        }
                    }
                }

                // 3.4.5:
                //     If there is one or more CSS declarations in current
                //     longhands have their important flag set and one or more
                //     with it unset, continue with the steps labeled shorthand
                //     loop.
                let is_important = important_count > 0;
                if is_important && important_count != current_longhands.len() {
                    continue;
                }

                // 3.4.6:
                //    If there’s any declaration in declaration block in between
                //    the first and the last longhand in current longhands which
                //    belongs to the same logical property group, but has a
                //    different mapping logic as any of the longhands in current
                //    longhands, and is not in current longhands, continue with
                //    the steps labeled shorthand loop.
                if logical_mismatch {
                    continue;
                }

                let importance = if is_important {
                    Importance::Important
                } else {
                    Importance::Normal
                };

                // 3.4.7:
                //    Let value be the result of invoking serialize a CSS value
                //    of current longhands.
                let appendable_value =
                    match shorthand.get_shorthand_appendable_value(&current_longhands) {
                        None => continue,
                        Some(appendable_value) => appendable_value,
                    };

                // We avoid re-serializing if we're already an
                // AppendableValue::Css.
                let mut v = CssString::new();
                let value = match appendable_value {
                    AppendableValue::Css(css) => {
                        debug_assert!(!css.is_empty());
                        appendable_value
                    },
                    other => {
                        append_declaration_value(&mut v, other)?;

                        // 3.4.8:
                        //     If value is the empty string, continue with the
                        //     steps labeled shorthand loop.
                        if v.is_empty() {
                            continue;
                        }

                        AppendableValue::Css({
                            // Safety: serialization only generates valid utf-8.
                            #[cfg(feature = "gecko")]
                            unsafe {
                                v.as_str_unchecked()
                            }
                            #[cfg(feature = "servo")]
                            &v
                        })
                    },
                };

                // 3.4.9:
                //     Let serialized declaration be the result of invoking
                //     serialize a CSS declaration with property name shorthand,
                //     value value, and the important flag set if the CSS
                //     declarations in current longhands have their important
                //     flag set.
                //
                // 3.4.10:
                //     Append serialized declaration to list.
                append_serialization(
                    dest,
                    &shorthand,
                    value,
                    importance,
                    &mut is_first_serialization,
                )?;

                // 3.4.11:
                //     Append the property names of all items of current
                //     longhands to already serialized.
                for current_longhand in &current_longhands {
                    let longhand_id = match current_longhand.id() {
                        PropertyDeclarationId::Longhand(id) => id,
                        PropertyDeclarationId::Custom(..) => unreachable!(),
                    };

                    // Substep 9
                    already_serialized.insert(longhand_id.into());
                }

                // 3.4.12:
                //     Continue with the steps labeled declaration loop.
                continue 'declaration_loop;
            }

            // Steps 3.5, 3.6 & 3.7:
            //     Let value be the result of invoking serialize a CSS value of
            //     declaration.
            //
            //     Let serialized declaration be the result of invoking
            //     serialize a CSS declaration with property name property,
            //     value value, and the important flag set if declaration has
            //     its important flag set.
            //
            //     Append serialized declaration to list.
            append_serialization(
                dest,
                &property,
                AppendableValue::Declaration(declaration),
                importance,
                &mut is_first_serialization,
            )?;

            // Step 3.8:
            //     Append property to already serialized.
            already_serialized.insert(longhand_id.into());
        }

        // Step 4
        Ok(())
    }
}

/// A convenient enum to represent different kinds of stuff that can represent a
/// _value_ in the serialization of a property declaration.
pub enum AppendableValue<'a, 'b: 'a> {
    /// A given declaration, of which we'll serialize just the value.
    Declaration(&'a PropertyDeclaration),
    /// A set of declarations for a given shorthand.
    ///
    /// FIXME: This needs more docs, where are the shorthands expanded? We print
    /// the property name before-hand, don't we?
    DeclarationsForShorthand(ShorthandId, &'a [&'b PropertyDeclaration]),
    /// A raw CSS string, coming for example from a property with CSS variables,
    /// or when storing a serialized shorthand value before appending directly.
    Css(&'a str),
}

/// Potentially appends whitespace after the first (property: value;) pair.
fn handle_first_serialization<W>(dest: &mut W, is_first_serialization: &mut bool) -> fmt::Result
where
    W: Write,
{
    if !*is_first_serialization {
        dest.write_char(' ')
    } else {
        *is_first_serialization = false;
        Ok(())
    }
}

/// Append a given kind of appendable value to a serialization.
pub fn append_declaration_value<'a, 'b: 'a>(
    dest: &mut CssStringWriter,
    appendable_value: AppendableValue<'a, 'b>,
) -> fmt::Result {
    match appendable_value {
        AppendableValue::Css(css) => dest.write_str(css),
        AppendableValue::Declaration(decl) => decl.to_css(dest),
        AppendableValue::DeclarationsForShorthand(shorthand, decls) => {
            shorthand.longhands_to_css(decls, dest)
        },
    }
}

/// Append a given property and value pair to a serialization.
pub fn append_serialization<'a, 'b: 'a, N>(
    dest: &mut CssStringWriter,
    property_name: &N,
    appendable_value: AppendableValue<'a, 'b>,
    importance: Importance,
    is_first_serialization: &mut bool,
) -> fmt::Result
where
    N: ToCss,
{
    handle_first_serialization(dest, is_first_serialization)?;

    property_name.to_css(&mut CssWriter::new(dest))?;
    dest.write_str(": ")?;

    append_declaration_value(dest, appendable_value)?;

    if importance.important() {
        dest.write_str(" !important")?;
    }

    dest.write_char(';')
}

/// A helper to parse the style attribute of an element, in order for this to be
/// shared between Servo and Gecko.
///
/// Inline because we call this cross-crate.
#[inline]
pub fn parse_style_attribute(
    input: &str,
    url_data: &UrlExtraData,
    error_reporter: Option<&dyn ParseErrorReporter>,
    quirks_mode: QuirksMode,
    rule_type: CssRuleType,
) -> PropertyDeclarationBlock {
    // VIPER-PATCH(stylesheet-parse-options): upstream's behaviour.
    parse_style_attribute_with_options(
        input,
        url_data,
        error_reporter,
        quirks_mode,
        rule_type,
        ParseOptions::default(),
    )
}

/// VIPER-PATCH(stylesheet-parse-options): `parse_style_attribute`, parsing
/// with the embedder's `parse_options` (`parse_style_attribute` passes the
/// default).
#[inline]
pub fn parse_style_attribute_with_options(
    input: &str,
    url_data: &UrlExtraData,
    error_reporter: Option<&dyn ParseErrorReporter>,
    quirks_mode: QuirksMode,
    rule_type: CssRuleType,
    parse_options: ParseOptions,
) -> PropertyDeclarationBlock {
    let mut context = ParserContext::new(
        Origin::Author,
        url_data,
        Some(rule_type),
        ParsingMode::DEFAULT,
        quirks_mode,
        /* namespaces = */ Default::default(),
        error_reporter,
        None,
        /* attr_taint */ Default::default(),
    );
    context.parse_options = parse_options;

    parse_property_declaration_list(&context, &mut Parser::new(input), &[])
}

/// Parse a given property declaration. Can result in multiple
/// `PropertyDeclaration`s when expanding a shorthand, for example.
///
/// This does not attempt to parse !important at all.
#[inline]
pub fn parse_one_declaration_into(
    declarations: &mut SourcePropertyDeclaration,
    id: PropertyId,
    input: &str,
    origin: Origin,
    url_data: &UrlExtraData,
    error_reporter: Option<&dyn ParseErrorReporter>,
    parsing_mode: ParsingMode,
    quirks_mode: QuirksMode,
    rule_type: CssRuleType,
) -> Result<(), ()> {
    let context = ParserContext::new(
        origin,
        url_data,
        Some(rule_type),
        parsing_mode,
        quirks_mode,
        /* namespaces = */ Default::default(),
        error_reporter,
        None,
        /* attr_taint */ Default::default(),
    );

    let property_id_for_error_reporting = if context.error_reporting_enabled() {
        Some(id.clone())
    } else {
        None
    };

    let mut parser = Parser::new(input);
    let start_position = parser.position();
    let start_location = parser.current_source_location();
    parser
        .parse_entirely(|parser| {
            PropertyDeclaration::parse_into(declarations, id, &context, parser)
        })
        .map_err(|err| {
            if context.error_reporting_enabled() {
                report_one_css_error(
                    &context,
                    None,
                    &[],
                    err,
                    parser.slice_from(start_position),
                    start_location,
                    property_id_for_error_reporting,
                )
            }
        })
}

/// A struct to parse property declarations.
struct PropertyDeclarationParser<'a, 'b: 'a, 'i> {
    context: &'a ParserContext<'b>,
    state: &'a mut DeclarationParserState<'i>,
}

/// The state needed to parse a declaration block.
///
/// It stores declarations in output_block.
#[derive(Default)]
pub struct DeclarationParserState<'i> {
    /// The output block where results are stored.
    output_block: PropertyDeclarationBlock,
    /// Declarations from the last declaration parsed. (note that a shorthand might expand to
    /// multiple declarations).
    declarations: SourcePropertyDeclaration,
    /// The importance from the last declaration parsed.
    importance: Importance,
    /// A list of errors that have happened so far. Not all of them might be reported.
    errors: SmallParseErrorVec<'i>,
    /// The start of the first declaration
    first_declaration_start: SourceLocation,
    /// The last parsed property id, if any.
    last_parsed_property_id: Option<PropertyId>,
}

impl<'i> DeclarationParserState<'i> {
    /// Getter for first_declaration_start.
    pub fn first_declaration_start(&self) -> SourceLocation {
        self.first_declaration_start
    }

    /// Returns whether any parsed declarations have been parsed so far.
    pub fn has_parsed_declarations(&self) -> bool {
        !self.output_block.is_empty()
    }

    /// Takes the parsed declarations.
    pub fn take_declarations(&mut self) -> PropertyDeclarationBlock {
        std::mem::take(&mut self.output_block)
    }

    /// Parse a single declaration value.
    pub fn parse_value(
        &mut self,
        context: &ParserContext,
        name: CowRcStr<'i>,
        input: &mut Parser<'i>,
        declaration_start: &ParserState,
    ) -> Result<(), ParseError> {
        let id = match PropertyId::parse(&name, context) {
            Ok(id) => id,
            Err(..) => {
                return Err(ParseError::custom(StyleParseErrorKind::UnknownProperty));
            },
        };
        if context.error_reporting_enabled() {
            self.last_parsed_property_id = Some(id.clone());
        }
        input.parse_until_before(Delimiter::Bang, |input| {
            PropertyDeclaration::parse_into(&mut self.declarations, id, context, input)
        })?;
        self.importance = match input.try_parse(parse_important) {
            Ok(()) => {
                if !context.allows_important_declarations() {
                    return Err(ParseError::custom(
                        StyleParseErrorKind::UnexpectedImportantDeclaration,
                    ));
                }
                Importance::Important
            },
            Err(_) => Importance::Normal,
        };
        // In case there is still unparsed text in the declaration, we should roll back.
        input.expect_exhausted()?;
        let has_parsed_declarations = self.has_parsed_declarations();
        self.output_block
            .extend(self.declarations.drain(), self.importance);
        // We've successfully parsed a declaration, so forget about
        // `last_parsed_property_id`. It'd be wrong to associate any
        // following error with this property.
        self.last_parsed_property_id = None;

        if !has_parsed_declarations {
            self.first_declaration_start = declaration_start.source_location();
        }

        Ok(())
    }

    /// Reports any CSS errors that have ocurred if needed.
    #[inline]
    pub fn report_errors_if_needed(
        &mut self,
        context: &ParserContext,
        selectors: &[SelectorList<SelectorImpl>],
    ) {
        if self.errors.is_empty() {
            return;
        }
        self.do_report_css_errors(context, selectors);
    }

    #[cold]
    fn do_report_css_errors(
        &mut self,
        context: &ParserContext,
        selectors: &[SelectorList<SelectorImpl>],
    ) {
        for (error, slice, location, property) in self.errors.drain(..) {
            report_one_css_error(
                context,
                Some(&self.output_block),
                selectors,
                error,
                slice,
                location,
                property,
            )
        }
    }

    /// Resets the declaration parser state, and reports the error if needed.
    #[inline]
    pub fn did_error(
        &mut self,
        context: &ParserContext,
        error: ParseError,
        slice: &'i str,
        location: SourceLocation,
    ) {
        self.declarations.clear();
        if !context.error_reporting_enabled() {
            return;
        }
        let property = self.last_parsed_property_id.take();
        self.errors.push((error, slice, location, property));
    }
}

/// Default methods reject all at rules.
impl<'a, 'b, 'i> AtRuleParser<'i> for PropertyDeclarationParser<'a, 'b, 'i> {
    type Prelude = ();
    type AtRule = ();
    type Error = StyleParseErrorKind;
}

/// Default methods reject all rules.
impl<'a, 'b, 'i> QualifiedRuleParser<'i> for PropertyDeclarationParser<'a, 'b, 'i> {
    type Prelude = ();
    type QualifiedRule = ();
    type Error = StyleParseErrorKind;
}

/// Based on NonMozillaVendorIdentifier from Gecko's CSS parser.
fn is_non_mozilla_vendor_identifier(name: &str) -> bool {
    (name.starts_with("-") && !name.starts_with("-moz-")) || name.starts_with("_")
}

impl<'a, 'b, 'i> DeclarationParser<'i> for PropertyDeclarationParser<'a, 'b, 'i> {
    type Declaration = ();
    type Error = StyleParseErrorKind;

    fn parse_value(
        &mut self,
        name: CowRcStr<'i>,
        input: &mut Parser<'i>,
        declaration_start: &ParserState,
    ) -> Result<(), ParseError> {
        self.state
            .parse_value(self.context, name, input, declaration_start)
    }
}

impl<'a, 'b, 'i> RuleBodyItemParser<'i, (), StyleParseErrorKind>
    for PropertyDeclarationParser<'a, 'b, 'i>
{
    fn parse_declarations(&self) -> bool {
        true
    }
    // TODO(emilio): Nesting.
    fn parse_qualified(&self) -> bool {
        false
    }
}

type SmallParseErrorVec<'i> =
    SmallVec<[(ParseError, &'i str, SourceLocation, Option<PropertyId>); 2]>;

fn alias_of_known_property(name: &str) -> Option<PropertyId> {
    let mut prefixed = String::with_capacity(name.len() + 5);
    prefixed.push_str("-moz-");
    prefixed.push_str(name);
    PropertyId::parse_enabled_for_all_content(&prefixed).ok()
}

#[cold]
fn report_one_css_error(
    context: &ParserContext,
    block: Option<&PropertyDeclarationBlock>,
    selectors: &[SelectorList<SelectorImpl>],
    mut error: ParseError,
    slice: &str,
    location: SourceLocation,
    property: Option<PropertyId>,
) {
    debug_assert!(context.error_reporting_enabled());

    fn all_properties_in_block(block: &PropertyDeclarationBlock, property: &PropertyId) -> bool {
        match property.as_shorthand() {
            Ok(id) => id
                .longhands()
                .all(|longhand| block.contains(PropertyDeclarationId::Longhand(longhand))),
            Err(longhand_or_custom) => block.contains(longhand_or_custom),
        }
    }

    let mut error_string = Cow::Borrowed(slice);
    if let ParseErrorKind::Custom(StyleParseErrorKind::UnknownProperty) = error.kind {
        // The error no longer carries the property name, but `slice` is the
        // declaration text, i.e. `<name>: <value>`.
        let name = slice.split(':').next().unwrap_or("").trim();
        if is_non_mozilla_vendor_identifier(name) {
            // If the unrecognized property looks like a vendor-specific property,
            // silently ignore it instead of polluting the error output.
            return;
        }
        if let Some(alias) = alias_of_known_property(name) {
            // This is an unknown property, but its -moz-* version is known.
            // We don't want to report error if the -moz-* version is already
            // specified.
            if let Some(block) = block {
                if all_properties_in_block(block, &alias) {
                    return;
                }
            }
        }
        if !name.is_empty() {
            // We don't care about the whole declaration, just the property name
            error_string = Cow::Borrowed(name);
        }
    }

    if let Some(ref property) = property {
        if let Some(block) = block {
            if all_properties_in_block(block, property) {
                return;
            }
        }
        // Was able to parse property ID - Either an invalid value, or is constrained
        // by the rule block it's in to be invalid. In the former case, we need to unwrap
        // the error to be more specific.
        if !matches!(
            error.kind,
            ParseErrorKind::Custom(StyleParseErrorKind::UnexpectedImportantDeclaration)
        ) {
            error = ParseError::custom(StyleParseErrorKind::OtherInvalidValue);
        }
        if !slice.contains(':') {
            // For CSSOM we only have the value. If there's no `:`, prepend the property name.
            error_string = Cow::Owned(format!("{}: {slice}", property.to_css_string()));
        }
    }

    let error =
        ContextualParseError::UnsupportedPropertyDeclaration(&error_string, error, selectors);
    context.log_css_error(location, error);
}

/// Parse a list of property declarations and return a property declaration
/// block.
pub fn parse_property_declaration_list(
    context: &ParserContext,
    input: &mut Parser,
    selectors: &[SelectorList<SelectorImpl>],
) -> PropertyDeclarationBlock {
    let mut state = DeclarationParserState::default();
    let mut parser = PropertyDeclarationParser {
        context,
        state: &mut state,
    };
    let mut iter = RuleBodyParser::new(input, &mut parser);
    while let Some(declaration) = iter.next() {
        match declaration {
            Ok(()) => {},
            Err((error, slice, location)) => {
                iter.parser.state.did_error(context, error, slice, location)
            },
        }
    }
    parser.state.report_errors_if_needed(context, selectors);
    state.output_block
}

// VIPER-PATCH(engine-gates): a fork test of the standard longhands and
// shorthands servo builds now parse (PATCHES.md, `engine-gates`).
#[cfg(test)]
mod engine_gates_tests {
    use super::parse_style_attribute;
    use crate::context::QuirksMode;
    use crate::properties::PropertyId;
    use crate::stylesheets::{CssRuleType, UrlExtraData};

    /// The value `block` declares for `name`, serialized.
    fn declared(block: &super::PropertyDeclarationBlock, name: &str) -> String {
        let id = PropertyId::parse_enabled_for_all_content(name).unwrap();
        let mut text = String::new();
        block.property_value_to_css(&id, &mut text).unwrap();
        text
    }

    #[test]
    fn engine_gates_parse_the_standard_longhands() {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        let cases = [
            ("anchor-name", "--a, --b"),
            ("anchor-scope", "all"),
            ("break-after", "left"),
            ("break-before", "page"),
            ("break-inside", "avoid"),
            ("column-fill", "auto"),
            ("column-rule-color", "red"),
            ("column-rule-style", "dashed"),
            ("column-rule-width", "2px"),
            ("contain-intrinsic-block-size", "auto 30px"),
            ("contain-intrinsic-inline-size", "none"),
            ("offset-anchor", "left top"),
            ("offset-distance", "10%"),
            ("offset-position", "normal"),
            ("offset-rotate", "auto 30deg"),
            ("overflow-anchor", "none"),
            ("position-anchor", "--a"),
            ("position-try-order", "most-height"),
            ("position-visibility", "no-overflow"),
            ("resize", "both"),
            ("scroll-snap-align", "center start"),
            ("scroll-snap-stop", "always"),
            ("scroll-snap-type", "x mandatory"),
            ("scrollbar-gutter", "stable both-edges"),
            ("shape-image-threshold", "0.5"),
            ("shape-margin", "2px"),
            ("shape-outside", "circle(50%)"),
        ];
        let css: String = cases.iter().map(|(n, v)| format!("{n}: {v}; ")).collect();
        let block =
            parse_style_attribute(&css, &url, None, QuirksMode::NoQuirks, CssRuleType::Style);
        assert_eq!(block.len(), cases.len());
        for (name, value) in cases {
            assert_eq!(declared(&block, name), value, "{name}");
        }
    }

    #[test]
    fn engine_gates_parse_the_shorthands() {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        let block = parse_style_attribute(
            "scroll-margin: 1px 2px 3px 4px; scroll-margin-block: 5px 6px; \
             scroll-margin-inline: 7px 8px; scroll-padding: 1% 2px 3px auto; \
             scroll-padding-block: 5px 6px; scroll-padding-inline: 7px 8px; \
             contain-intrinsic-size: 10px auto 20px; -webkit-line-clamp: 3; \
             column-rule: 2px dashed red; offset: left top path('M 0 0 H 9') 4px; \
             page-break-before: always; page-break-after: left; page-break-inside: avoid",
            &url,
            None,
            QuirksMode::NoQuirks,
            CssRuleType::Style,
        );
        // Eight and eight scroll longhands, two intrinsic sizes, line-clamp,
        // three column rule parts, five offset parts and three breaks.
        assert_eq!(block.len(), 30);
        assert_eq!(declared(&block, "scroll-margin-left"), "4px");
        assert_eq!(declared(&block, "scroll-margin-inline-end"), "8px");
        assert_eq!(declared(&block, "scroll-padding-top"), "1%");
        assert_eq!(declared(&block, "scroll-padding-left"), "auto");
        assert_eq!(declared(&block, "scroll-padding-block-start"), "5px");
        assert_eq!(declared(&block, "contain-intrinsic-width"), "10px");
        assert_eq!(declared(&block, "contain-intrinsic-height"), "auto 20px");
        assert_eq!(declared(&block, "contain-intrinsic-size"), "10px auto 20px");
        assert_eq!(declared(&block, "-webkit-line-clamp"), "3");
        assert_eq!(declared(&block, "line-clamp"), "3");
        assert_eq!(declared(&block, "column-rule"), "2px dashed red");
        assert_eq!(declared(&block, "offset-position"), "left top");
        assert_eq!(declared(&block, "offset-distance"), "4px");
        // CSS Fragmentation 3 section 3.4: `always` is `page`.
        assert_eq!(declared(&block, "break-before"), "page");
        assert_eq!(declared(&block, "page-break-before"), "always");
        assert_eq!(declared(&block, "break-inside"), "avoid");
    }

    /// The second group: standard longhands of paint, text, fonts, SVG,
    /// ruby and scroll-driven timelines (PATCHES.md, `engine-gates`).
    #[test]
    fn engine_gates_parse_the_paint_and_text_longhands() {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        let cases = [
            ("-webkit-text-fill-color", "red"),
            ("-webkit-text-stroke-color", "blue"),
            ("-webkit-text-stroke-width", "2px"),
            ("accent-color", "red"),
            ("clip-rule", "evenodd"),
            ("color-interpolation", "linearrgb"),
            ("color-interpolation-filters", "srgb"),
            ("dominant-baseline", "middle"),
            ("field-sizing", "content"),
            ("flood-color", "blue"),
            ("flood-opacity", "0.5"),
            ("font-palette", "dark"),
            ("font-synthesis-small-caps", "none"),
            ("font-synthesis-style", "none"),
            ("font-variant-emoji", "emoji"),
            ("hyphenate-character", "\"-\""),
            ("hyphenate-limit-chars", "6 2 3"),
            ("hyphens", "auto"),
            ("image-orientation", "none"),
            ("initial-letter", "3 2"),
            ("lighting-color", "green"),
            ("marker-end", "url(\"#m\")"),
            ("marker-mid", "none"),
            ("marker-start", "url(\"#m\")"),
            ("math-shift", "compact"),
            ("paint-order", "stroke"),
            ("print-color-adjust", "exact"),
            ("ruby-align", "center"),
            ("ruby-position", "under"),
            ("scroll-timeline-axis", "inline"),
            ("scroll-timeline-name", "--t"),
            ("shape-rendering", "crispedges"),
            ("stop-color", "red"),
            ("stop-opacity", "0.25"),
            ("text-anchor", "middle"),
            ("text-autospace", "normal"),
            ("text-box-edge", "cap alphabetic"),
            ("text-box-trim", "trim-both"),
            ("text-combine-upright", "all"),
            ("text-decoration-skip-ink", "none"),
            ("text-emphasis-color", "red"),
            ("text-emphasis-position", "under left"),
            ("text-emphasis-style", "open dot"),
            ("timeline-scope", "--t"),
            ("vector-effect", "non-scaling-stroke"),
            ("view-timeline-axis", "x"),
            ("view-timeline-inset", "10px auto"),
            ("view-timeline-name", "--v"),
        ];
        let css: String = cases.iter().map(|(n, v)| format!("{n}: {v}; ")).collect();
        let block =
            parse_style_attribute(&css, &url, None, QuirksMode::NoQuirks, CssRuleType::Style);
        assert_eq!(block.len(), cases.len());
        for (name, value) in cases {
            assert_eq!(declared(&block, name), value, "{name}");
        }
    }

    /// The third group: `word-break`'s `break-word` keyword, which CSS Text
    /// 3 section 5.2 keeps for compatibility (PATCHES.md, `engine-gates`).
    #[test]
    fn engine_gates_parse_word_break_break_word() {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        for value in ["normal", "break-all", "keep-all", "break-word"] {
            let css = format!("word-break: {value}");
            let block =
                parse_style_attribute(&css, &url, None, QuirksMode::NoQuirks, CssRuleType::Style);
            assert_eq!(declared(&block, "word-break"), value);
        }
        let block = parse_style_attribute(
            "word-break: BREAK-WORD",
            &url,
            None,
            QuirksMode::NoQuirks,
            CssRuleType::Style,
        );
        assert_eq!(declared(&block, "word-break"), "break-word");
    }
}

// VIPER-PATCH(text-autospace-initial): a fork test of the initial value.
#[cfg(test)]
mod text_autospace_initial_tests {
    use crate::properties::longhands::text_autospace;
    use crate::values::computed::text::TextAutospace;
    use style_traits::ToCss;

    #[test]
    fn text_autospace_initial_is_normal() {
        let initial = text_autospace::get_initial_value();
        assert_eq!(initial, TextAutospace::NORMAL);
        assert_eq!(initial.to_css_string(), "normal");
    }
}

// VIPER-PATCH(servo-scrollbars-margin-trim): a fork test of the three
// longhands servo builds now parse (PATCHES.md).
#[cfg(test)]
mod servo_scrollbars_margin_trim_tests {
    use super::parse_style_attribute;
    use crate::context::QuirksMode;
    use crate::properties::longhands::{margin_trim, scrollbar_color, scrollbar_width};
    use crate::properties::PropertyId;
    use crate::stylesheets::{CssRuleType, UrlExtraData};
    use style_traits::ToCss;

    /// The value `css` declares for `name`, serialized, or `None` when the
    /// declaration is dropped.
    // VIPER-PATCH(servo-math-fonts): shared with STYLO-PIN-E's tests.
    pub(super) fn declared(name: &str, css: &str) -> Option<String> {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        let css = format!("{name}: {css}");
        let block =
            parse_style_attribute(&css, &url, None, QuirksMode::NoQuirks, CssRuleType::Style);
        let id = PropertyId::parse_enabled_for_all_content(name).unwrap();
        let mut text = String::new();
        block.property_value_to_css(&id, &mut text).unwrap();
        (block.len() > 0).then_some(text)
    }

    #[test]
    fn servo_scrollbars_margin_trim_parse() {
        for (name, css, serialized) in [
            ("scrollbar-color", "auto", "auto"),
            (
                "scrollbar-color",
                "red rgb(0, 0, 255)",
                "red rgb(0, 0, 255)",
            ),
            ("scrollbar-width", "auto", "auto"),
            ("scrollbar-width", "thin", "thin"),
            ("scrollbar-width", "NONE", "none"),
            ("margin-trim", "none", "none"),
            ("margin-trim", "block", "block"),
            ("margin-trim", "block-start", "block-start"),
            ("margin-trim", "block-end", "block-end"),
            ("margin-trim", "block-end block-start", "block"),
        ] {
            assert_eq!(
                declared(name, css).as_deref(),
                Some(serialized),
                "{name}: {css}"
            );
        }
        for (name, css) in [
            ("scrollbar-color", "red"),
            ("scrollbar-width", "10px"),
            ("margin-trim", "block none"),
            ("margin-trim", "block-start block-start"),
        ] {
            assert_eq!(declared(name, css), None, "{name}: {css}");
        }
    }

    #[test]
    fn servo_scrollbars_margin_trim_initial_values() {
        let color = scrollbar_color::get_initial_value();
        assert_eq!(color.to_css_string(), "auto");
        assert_eq!(scrollbar_width::get_initial_value().to_css_string(), "auto");
        assert_eq!(margin_trim::get_initial_value().to_css_string(), "none");
    }
}

// VIPER-PATCH(servo-math-fonts): the patch's fork tests; the cascade's
// `font-size: math` is tested in Viper, since these tests build no element.
#[cfg(test)]
mod servo_math_fonts_tests {
    use super::parse_style_attribute;
    use super::servo_scrollbars_margin_trim_tests::declared;
    use crate::context::QuirksMode;
    use crate::properties::longhands::{math_depth, math_style};
    use crate::properties::{LonghandId, PropertyDeclaration};
    use crate::stylesheets::{CssRuleType, UrlExtraData};
    use crate::values::computed::font::{GenericFontFamily, SingleFontFamily};
    use crate::values::specified::FontFamily;
    use style_traits::ToCss;

    #[test]
    fn servo_math_fonts_parse() {
        for (name, css, serialized) in [
            ("math-depth", "auto-add", "auto-add"),
            ("math-depth", "add(-2)", "add(-2)"),
            ("math-depth", "3", "3"),
            ("math-style", "compact", "compact"),
            ("math-style", "normal", "normal"),
            ("font-size", "math", "math"),
            ("font-family", "math, serif", "math, serif"),
        ] {
            assert_eq!(
                declared(name, css).as_deref(),
                Some(serialized),
                "{name}: {css}"
            );
        }
        for (name, css) in [
            ("math-depth", "auto"),
            ("math-depth", "add(1.5)"),
            ("math-style", "script"),
            ("font-size", "math 1px"),
        ] {
            assert_eq!(declared(name, css), None, "{name}: {css}");
        }
        assert_eq!(math_depth::get_initial_value(), 0);
        assert_eq!(math_style::get_initial_value().to_css_string(), "normal");
        assert!(LonghandId::MathDepth.inherited() && LonghandId::MathStyle.inherited());
    }

    #[test]
    fn servo_math_fonts_math_is_the_generic_family() {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        let block = parse_style_attribute(
            "font-family: math, \"math\"",
            &url,
            None,
            QuirksMode::NoQuirks,
            CssRuleType::Style,
        );
        let PropertyDeclaration::FontFamily(FontFamily::Values(ref list)) = block.declarations()[0]
        else {
            panic!("font-family: {:?}", block.declarations());
        };
        let families: Vec<_> = list.iter().collect();
        assert!(matches!(
            families[0],
            SingleFontFamily::Generic(GenericFontFamily::Math)
        ));
        assert!(matches!(families[1], SingleFontFamily::FamilyName(_)));
    }
}

// VIPER-PATCH(servo-preserve-spaces): the patch's fork test.
#[cfg(test)]
mod servo_preserve_spaces_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;

    #[test]
    fn servo_preserve_spaces_parse() {
        assert_eq!(
            declared("white-space-collapse", "preserve-spaces").as_deref(),
            Some("preserve-spaces")
        );
        assert_eq!(
            declared("white-space-collapse", "PRESERVE-SPACES").as_deref(),
            Some("preserve-spaces")
        );
        assert_eq!(declared("white-space-collapse", "-moz-pre-space"), None);
    }
}

// VIPER-PATCH(servo-filter-url): the patch's fork test.
#[cfg(test)]
mod servo_filter_url_tests {
    use super::parse_style_attribute;
    use super::servo_scrollbars_margin_trim_tests::declared;
    use crate::context::QuirksMode;
    use crate::properties::PropertyDeclaration;
    use crate::stylesheets::{CssRuleType, UrlExtraData};
    use crate::values::computed::url::ComputedUrl;
    use crate::values::computed::Filter as ComputedFilter;
    use style_traits::ToCss;

    #[test]
    fn servo_filter_url_parses_and_computes() {
        assert_eq!(
            declared("filter", "url(#f) blur(2px)").as_deref(),
            Some("url(\"#f\") blur(2px)")
        );
        assert_eq!(
            declared("filter", "blur(2px) url(\"a.svg#f\")").as_deref(),
            Some("blur(2px) url(\"a.svg#f\")")
        );
        let url = UrlExtraData::from(::url::Url::parse("https://a.test/p").unwrap());
        let block = parse_style_attribute(
            "filter: url(#f) blur(2px)",
            &url,
            None,
            QuirksMode::NoQuirks,
            CssRuleType::Style,
        );
        let PropertyDeclaration::Filter(ref filters) = block.declarations()[0] else {
            panic!("filter: {:?}", block.declarations());
        };
        let computed: Vec<_> = filters
            .0
            .iter()
            .map(|filter| filter.to_computed_value_without_context().unwrap())
            .collect();
        // VIPER-PATCH(servo-fragment-urls): a fragment-only URL computes as
        // written.
        let [ComputedFilter::Url(ComputedUrl::Fragment(ref target)), ComputedFilter::Blur(ref blur)] =
            computed[..]
        else {
            panic!("computed: {computed:?}");
        };
        assert_eq!(target.as_str(), "#f");
        assert_eq!(blur.0.to_css_string(), "2px");
    }
}

// VIPER-PATCH(servo-fragment-urls): the patch's fork test.
#[cfg(test)]
mod servo_fragment_urls_tests {
    use super::parse_style_attribute;
    use crate::context::QuirksMode;
    use crate::properties::PropertyDeclaration;
    use crate::stylesheets::{CssRuleType, UrlExtraData};
    use crate::values::computed::url::ComputedUrl;
    use crate::values::computed::Filter as ComputedFilter;
    use crate::values::specified::Filter;
    use servo_arc::Arc;
    use style_traits::ToCss;

    /// The specified and computed `url()` of `filter: <css>` in a block
    /// whose base is `base`.
    fn filter_url(css: &str, base: &str) -> (bool, ComputedUrl) {
        let url = UrlExtraData::from(::url::Url::parse(base).unwrap());
        let css = format!("filter: {css}");
        let block =
            parse_style_attribute(&css, &url, None, QuirksMode::NoQuirks, CssRuleType::Style);
        let PropertyDeclaration::Filter(ref filters) = block.declarations()[0] else {
            panic!("{css}: {:?}", block.declarations());
        };
        let Filter::Url(ref specified) = filters.0[0] else {
            panic!("{css}: {filters:?}");
        };
        let ComputedFilter::Url(computed) =
            filters.0[0].to_computed_value_without_context().unwrap()
        else {
            panic!("{css}: {filters:?}");
        };
        (specified.is_fragment(), computed)
    }

    #[test]
    fn servo_fragment_urls_keep_their_form() {
        let (fragment, local) = filter_url("url(#f)", "https://a.test/s.css");
        assert!(fragment);
        assert_eq!(local, ComputedUrl::Fragment(Arc::new("#f".to_owned())));
        assert_eq!(local.to_css_string(), "url(\"#f\")");
        assert_eq!(local.url(), None);
        // Whatever the sheets' bases.
        assert_eq!(filter_url("url('#f')", "about:blank").1, local);
        assert_ne!(filter_url("url(#g)", "https://a.test/s.css").1, local);
        // Other URLs resolve as before.
        for (css, base, serialized) in [
            (
                "url(a.svg#f)",
                "https://a.test/s.css",
                "url(\"https://a.test/a.svg#f\")",
            ),
            (
                "url(' #f')",
                "https://a.test/s.css",
                "url(\"https://a.test/s.css#f\")",
            ),
            (
                "url(https://b.test/#f)",
                "about:blank",
                "url(\"https://b.test/#f\")",
            ),
            ("url(a.svg)", "about:blank", "url(\"a.svg\")"),
        ] {
            let (fragment, computed) = filter_url(css, base);
            assert!(!fragment, "{css}");
            assert!(!matches!(computed, ComputedUrl::Fragment(_)), "{css}");
            assert_eq!(computed.to_css_string(), serialized, "{css}");
        }
    }
}

// VIPER-PATCH(text-spacing-trim-longhand): the longhand's fork test; its
// grammar's is in `values/specified/spacing_trim.rs`.
#[cfg(test)]
mod text_spacing_trim_longhand_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;
    use crate::properties::longhands::text_spacing_trim;
    use crate::properties::LonghandId;
    use crate::values::computed::TextSpacingTrim;
    use style_traits::ToCss;

    #[test]
    fn text_spacing_trim_longhand_parses_inherits_and_starts_normal() {
        for (css, serialized) in [
            ("normal", "normal"),
            ("auto", "auto"),
            ("space-all", "space-all"),
            ("trim-both", "trim-both"),
            ("trim-all", "trim-all"),
            ("trim-start", "trim-start"),
            ("space-first", "space-first"),
            ("space-first trim-end", "space-first trim-end"),
            ("inherit", "inherit"),
        ] {
            assert_eq!(
                declared("text-spacing-trim", css).as_deref(),
                Some(serialized),
                "{css}"
            );
        }
        assert_eq!(declared("text-spacing-trim", "none"), None);
        assert_eq!(
            text_spacing_trim::get_initial_value(),
            TextSpacingTrim::NORMAL
        );
        assert_eq!(
            text_spacing_trim::get_initial_value().to_css_string(),
            "normal"
        );
        assert!(LonghandId::TextSpacingTrim.inherited());
    }
}

// VIPER-PATCH(orphans-widows-longhands): the patch's fork test.
#[cfg(test)]
mod orphans_widows_longhands_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;
    use crate::properties::longhands::{orphans, widows};
    use crate::properties::LonghandId;
    use style_traits::ToCss;

    #[test]
    fn orphans_and_widows_parse_inherit_and_start_at_two() {
        for name in ["orphans", "widows"] {
            assert_eq!(declared(name, "3").as_deref(), Some("3"), "{name}");
            assert_eq!(declared(name, "1").as_deref(), Some("1"), "{name}");
            assert_eq!(declared(name, "inherit").as_deref(), Some("inherit"));
            for refused in ["0", "-1", "1.5", "auto"] {
                assert_eq!(declared(name, refused), None, "{name}: {refused}");
            }
        }
        assert_eq!(orphans::get_initial_value().to_css_string(), "2");
        assert_eq!(widows::get_initial_value().to_css_string(), "2");
        assert!(LonghandId::Orphans.inherited());
        assert!(LonghandId::Widows.inherited());
    }
}

// VIPER-PATCH(servo-standard-keywords): the patch's fork test.
#[cfg(test)]
mod servo_standard_keywords_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;

    #[test]
    fn servo_standard_keywords_parse() {
        for (name, value) in [
            ("background-attachment", "local"),
            ("background-attachment", "fixed, local"),
            ("font-variant-caps", "all-small-caps"),
            ("font-variant-caps", "petite-caps"),
            ("font-variant-caps", "all-petite-caps"),
            ("font-variant-caps", "unicase"),
            ("font-variant-caps", "titling-caps"),
            ("writing-mode", "sideways-rl"),
            ("writing-mode", "sideways-lr"),
        ] {
            assert_eq!(declared(name, value).as_deref(), Some(value), "{name}");
        }
        assert_eq!(declared("background-attachment", "locale"), None);
        assert_eq!(declared("font-variant-caps", "titling"), None);
    }
}

// VIPER-PATCH(servo-justify-items-legacy): the patch's fork test; the
// fork's tests build no element, so the adjuster is tested in Viper.
#[cfg(test)]
mod servo_justify_items_legacy_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;
    use crate::values::computed::JustifyItems;
    use crate::values::specified::align::AlignFlags;

    #[test]
    fn justify_items_legacy_parses_and_starts_normal() {
        for value in ["legacy", "legacy center", "legacy left", "legacy right"] {
            assert_eq!(declared("justify-items", value).as_deref(), Some(value));
        }
        let initial = JustifyItems::legacy();
        assert!(initial.specified.contains(AlignFlags::LEGACY));
        assert!(!initial.computed.contains(AlignFlags::LEGACY));
    }
}

// VIPER-PATCH(servo-appearance): the patch's fork test.
#[cfg(test)]
mod servo_appearance_tests {
    use super::parse_style_attribute;
    use super::servo_scrollbars_margin_trim_tests::declared;
    use crate::context::QuirksMode;
    use crate::properties::longhands::appearance;
    use crate::properties::{LonghandId, PropertyDeclarationId};
    use crate::stylesheets::{CssRuleType, UrlExtraData};
    use style_traits::ToCss;

    #[test]
    fn servo_appearance_parses_its_standard_values() {
        for value in [
            "none",
            "auto",
            "textfield",
            "menulist-button",
            "searchfield",
            "textarea",
            "checkbox",
            "radio",
            "menulist",
            "listbox",
            "meter",
            "progress-bar",
            "button",
        ] {
            assert_eq!(declared("appearance", value).as_deref(), Some(value));
        }
        assert_eq!(declared("appearance", "NONE").as_deref(), Some("none"));
        for value in ["base", "base-select", "menupopup", "-moz-menulist-arrow-button", "10px"] {
            assert_eq!(declared("appearance", value), None, "{value}");
        }
        assert_eq!(appearance::get_initial_value().to_css_string(), "none");
    }

    /// The longhands `css`, a style attribute, declares.
    fn longhands(css: &str) -> Vec<Option<LonghandId>> {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        let block =
            parse_style_attribute(css, &url, None, QuirksMode::NoQuirks, CssRuleType::Style);
        let longhand = |id| match id {
            PropertyDeclarationId::Longhand(id) => Some(id),
            PropertyDeclarationId::Custom(_) => None,
        };
        block.declarations().iter().map(|d| longhand(d.id())).collect()
    }

    #[test]
    fn servo_appearance_takes_its_webkit_alias() {
        let appearance = Some(LonghandId::Appearance);
        assert_eq!(longhands("-webkit-appearance: none"), [appearance]);
        assert_eq!(longhands("-webkit-appearance: checkbox"), [appearance]);
        assert_eq!(longhands("-moz-appearance: none"), []);
    }
}

// VIPER-PATCH(overscroll-behavior-ungate): the patch's fork test.
#[cfg(test)]
mod overscroll_behavior_ungate_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;
    use crate::properties::longhands::overscroll_behavior_x;
    use style_traits::ToCss;

    #[test]
    fn overscroll_behavior_parses_in_servo_builds() {
        let longhands = [
            "overscroll-behavior-x",
            "overscroll-behavior-y",
            "overscroll-behavior-block",
            "overscroll-behavior-inline",
        ];
        for name in longhands {
            for value in ["auto", "contain", "none", "chain"] {
                assert_eq!(declared(name, value).as_deref(), Some(value), "{name}");
            }
            assert_eq!(declared(name, "CONTAIN").as_deref(), Some("contain"), "{name}");
            for value in ["scroll", "contain none", "10px"] {
                assert_eq!(declared(name, value), None, "{name}: {value}");
            }
        }
        let shorthand = "overscroll-behavior";
        assert_eq!(declared(shorthand, "contain").as_deref(), Some("contain"));
        assert_eq!(
            declared(shorthand, "contain none").as_deref(),
            Some("contain none")
        );
        assert_eq!(declared(shorthand, "none none").as_deref(), Some("none"));
        assert_eq!(
            declared(shorthand, "chain auto").as_deref(),
            Some("chain auto")
        );
        assert_eq!(declared(shorthand, "auto contain auto"), None);
        assert_eq!(
            overscroll_behavior_x::get_initial_value().to_css_string(),
            "auto"
        );
    }
}

// VIPER-PATCH(servo-css-masking): the patch's fork test.
#[cfg(test)]
mod servo_css_masking_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;
    use crate::properties::PropertyId;

    #[test]
    fn css_masking_parses_in_servo_builds() {
        let cases = [
            ("mask-mode", "alpha, luminance"),
            ("mask-repeat", "no-repeat"),
            ("mask-size", "contain"),
            ("mask-clip", "content-box"),
            ("mask-origin", "padding-box"),
            ("mask-composite", "subtract"),
            ("mask-type", "alpha"),
            ("mask-image", "none"),
        ];
        for (name, value) in cases {
            assert_eq!(declared(name, value).as_deref(), Some(value), "{name}");
        }
        for name in ["mask-image", "-webkit-mask-image"] {
            assert!(declared(name, "url(m.svg)").is_some(), "{name}");
        }
        let prefixed = [
            ("-webkit-mask-size", "contain"),
            ("-webkit-mask-repeat", "no-repeat"),
            ("-webkit-mask-composite", "add"),
            ("-webkit-mask-position-x", "10px"),
        ];
        for (name, value) in prefixed {
            assert_eq!(declared(name, value).as_deref(), Some(value), "{name}");
        }
        for name in ["mask", "-webkit-mask"] {
            let value = "url(m.svg) no-repeat center / contain";
            assert!(declared(name, value).is_some(), "{name}");
        }
        for name in ["mask-position", "-webkit-mask-position"] {
            assert!(declared(name, "center").is_some(), "{name}");
        }
        assert_eq!(declared("mask-composite", "source-over"), None);
        assert_eq!(declared("mask-type", "match-source"), None);
        // Neither has a prefixed alias.
        for name in ["-webkit-mask-mode", "-webkit-mask-type"] {
            assert!(PropertyId::parse_enabled_for_all_content(name).is_err(), "{name}");
        }
    }
}

// VIPER-PATCH(servo-zoom-property): the patch's fork test.
#[cfg(test)]
mod servo_zoom_property_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;
    use crate::properties::longhands::zoom;
    use crate::properties::PropertyId;
    use style_traits::ToCss;

    #[test]
    fn zoom_parses_in_servo_builds() {
        for (css, serialized) in [
            ("2", "2"),
            ("1.5", "1.5"),
            ("200%", "200%"),
            ("0", "0"),
            ("0%", "0%"),
            ("normal", "normal"),
            ("NORMAL", "normal"),
        ] {
            assert_eq!(declared("zoom", css).as_deref(), Some(serialized), "{css}");
        }
        assert!(declared("zoom", "calc(1 + 1)").is_some());
        // Negative values are invalid, `reset` is no value, and `document`
        // is a user agent sheet's alone.
        for css in ["-1", "-50%", "reset", "document", "2px", "auto"] {
            assert_eq!(declared("zoom", css), None, "{css}");
        }
        assert_eq!(zoom::get_initial_value().to_css_string(), "1");
        // The preference `zoom` left still gates its other properties.
        assert!(PropertyId::parse_enabled_for_all_content("animation-timeline").is_err());
    }
}

// VIPER-PATCH(flow-start-end): the patch's fork tests.
#[cfg(test)]
mod flow_start_end_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;
    use crate::values::computed::ToComputedValue;
    use crate::values::resolved::ToResolvedValue;
    use crate::values::specified::align::{
        AlignFlags, ContentDistribution, ItemPlacement, SelfAlignment,
    };

    const LONGHANDS: [&str; 6] = [
        "align-content",
        "justify-content",
        "align-items",
        "justify-items",
        "align-self",
        "justify-self",
    ];

    #[test]
    fn flow_start_end_parse_and_keep_their_spelling() {
        for name in LONGHANDS {
            for value in [
                "flow-start",
                "flow-end",
                "safe flow-start",
                "unsafe flow-end",
                "flex-start",
                "safe flex-end",
            ] {
                assert_eq!(
                    declared(name, value).as_deref(),
                    Some(value),
                    "{name}: {value}"
                );
            }
            assert_eq!(
                declared(name, "FLOW-START").as_deref(),
                Some("flow-start"),
                "{name}"
            );
            for value in [
                "flow-start safe",
                "flow",
                "flow-start flow-end",
                "legacy flow-start",
            ] {
                assert_eq!(declared(name, value), None, "{name}: {value}");
            }
        }
        let place = [
            ("place-content", "flow-start flow-end"),
            ("place-items", "flow-end flow-start"),
            ("place-self", "safe flow-start unsafe flex-end"),
            ("place-content", "flex-start flex-end"),
        ];
        for (name, value) in place {
            assert_eq!(
                declared(name, value).as_deref(),
                Some(value),
                "{name}: {value}"
            );
        }
    }

    #[test]
    fn flow_start_end_compute_as_flex_and_resolve_as_flow() {
        let pairs = [
            (AlignFlags::FLOW_START, AlignFlags::FLEX_START),
            (AlignFlags::FLOW_END, AlignFlags::FLEX_END),
        ];
        for (flow, flex) in pairs {
            for flags in [AlignFlags::empty(), AlignFlags::SAFE, AlignFlags::UNSAFE] {
                assert_eq!((flow | flags).to_flex_alias(), flex | flags);
                assert_eq!((flex | flags).to_flow_alias(), flow | flags);
                let content = ContentDistribution::new(flow | flags);
                assert_eq!(
                    ContentDistribution::from_resolved_value(content).primary(),
                    flow | flags
                );
                assert_eq!(
                    SelfAlignment::from_resolved_value(SelfAlignment(flow | flags)).0,
                    flow | flags
                );
                assert_eq!(
                    ItemPlacement::from_resolved_value(ItemPlacement(flow | flags)).0,
                    flow | flags
                );
                let computed = SelfAlignment(flex | flags);
                assert_eq!(SelfAlignment::from_computed_value(&computed), computed);
            }
        }
        for other in [
            AlignFlags::START,
            AlignFlags::END,
            AlignFlags::CENTER,
            AlignFlags::LEGACY | AlignFlags::LEFT,
            AlignFlags::NORMAL,
        ] {
            assert_eq!(other.to_flex_alias(), other);
            assert_eq!(other.to_flow_alias(), other);
        }
    }

    #[test]
    fn flow_start_end_flip_as_their_aliases() {
        let flip = |flags| SelfAlignment(flags).flip_position().0;
        assert_eq!(flip(AlignFlags::FLOW_START), AlignFlags::FLOW_END);
        assert_eq!(
            flip(AlignFlags::FLOW_END | AlignFlags::SAFE),
            AlignFlags::FLOW_START | AlignFlags::SAFE
        );
        assert_eq!(flip(AlignFlags::FLEX_START), AlignFlags::FLEX_END);
    }
}

// VIPER-PATCH(position-visibility-anchor-keywords): the patch's fork test.
#[cfg(test)]
mod position_visibility_anchor_keywords_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;
    use crate::properties::longhands::position_visibility;
    use style_traits::ToCss;

    #[test]
    fn position_visibility_parses_the_anchor_keywords() {
        let cases = [
            ("always", "always"),
            ("ALWAYS", "always"),
            ("anchor-valid", "anchor-valid"),
            ("Anchor-Visible", "anchor-visible"),
            ("no-overflow", "no-overflow"),
            ("anchor-visible anchor-valid", "anchor-valid anchor-visible"),
            ("no-overflow anchor-visible", "anchor-visible no-overflow"),
            (
                "no-overflow anchor-visible anchor-valid",
                "anchor-valid anchor-visible no-overflow",
            ),
            ("anchors-visible", "anchor-visible"),
            (
                "no-overflow anchors-visible anchor-valid",
                "anchor-valid anchor-visible no-overflow",
            ),
        ];
        for (css, serialized) in cases {
            assert_eq!(
                declared("position-visibility", css).as_deref(),
                Some(serialized),
                "{css}"
            );
        }
        let initial = position_visibility::get_initial_value();
        assert_eq!(initial.to_css_string(), "anchor-visible");
    }

    #[test]
    fn position_visibility_refuses_the_rest() {
        for css in [
            "anchors-valid",
            "anchors-valid no-overflow",
            "anchor-visible anchors-visible",
            "no-overflow no-overflow",
            "always anchor-valid",
            "anchor-valid always",
            "anchor-valid no-overflow anchor-valid anchor-visible",
            "anchor-valid, no-overflow",
            "no-overflow foobar",
            "auto",
            "none",
            "normal",
        ] {
            assert_eq!(declared("position-visibility", css), None, "{css}");
        }
    }
}

// VIPER-PATCH(background-clip-text-border-area): the patch's fork tests.
#[cfg(test)]
mod background_clip_text_border_area_tests {
    use super::parse_style_attribute;
    use super::servo_scrollbars_margin_trim_tests::declared;
    use crate::context::QuirksMode;
    use crate::properties::PropertyId;
    use crate::stylesheets::{CssRuleType, UrlExtraData};

    /// The `background` shorthand `css` expanded: its `background-origin`,
    /// its `background-clip` and the shorthand serialized again, or `None`
    /// when the declaration is dropped.
    fn background(css: &str) -> Option<[String; 3]> {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        let css = format!("background: {css}");
        let block =
            parse_style_attribute(&css, &url, None, QuirksMode::NoQuirks, CssRuleType::Style);
        let value = |name| {
            let id = PropertyId::parse_enabled_for_all_content(name).unwrap();
            let mut text = String::new();
            block.property_value_to_css(&id, &mut text).unwrap();
            text
        };
        (block.len() > 0).then(|| ["background-origin", "background-clip", "background"].map(value))
    }

    #[test]
    fn background_clip_text_border_area_parse() {
        for (css, serialized) in [
            ("text", "text"),
            ("TEXT", "text"),
            ("border-area", "border-area"),
            ("Border-Area", "border-area"),
            ("border-area text", "border-area text"),
            ("text border-area", "border-area text"),
            ("text, border-box", "text, border-box"),
            (
                "border-area text, content-box",
                "border-area text, content-box",
            ),
            (
                "border-box, padding-box, content-box, border-area",
                "border-box, padding-box, content-box, border-area",
            ),
        ] {
            for name in ["background-clip", "-webkit-background-clip"] {
                assert_eq!(
                    declared(name, css).as_deref(),
                    Some(serialized),
                    "{name}: {css}"
                );
            }
        }
    }

    #[test]
    fn background_clip_refuses_other_combinations() {
        for css in [
            "text text",
            "border-area border-area",
            "border-area text border-area",
            "text border-area text",
            "border-area padding-box",
            "padding-box text",
            "text padding-box",
            "border-area\\ text",
            "text,",
        ] {
            assert_eq!(declared("background-clip", css), None, "{css}");
        }
    }

    #[test]
    fn background_shorthand_takes_the_clip_only_values() {
        let expanded = |origin: &str, clip: &str, shorthand: &str| {
            Some([origin, clip, shorthand].map(String::from))
        };
        let cases = [
            ("text", expanded("border-box", "text", "border-box text")),
            (
                "red text",
                expanded("border-box", "text", "border-box text red"),
            ),
            (
                "border-area",
                expanded("border-box", "border-area", "border-box border-area"),
            ),
            (
                "text border-area",
                expanded(
                    "border-box",
                    "border-area text",
                    "border-box border-area text",
                ),
            ),
            (
                "padding-box text",
                expanded("padding-box", "text", "padding-box text"),
            ),
            (
                "text content-box",
                expanded("content-box", "text", "content-box text"),
            ),
            (
                "border-area padding-box",
                expanded("padding-box", "border-area", "padding-box border-area"),
            ),
            (
                "padding-box",
                expanded("padding-box", "padding-box", "padding-box"),
            ),
        ];
        for (css, want) in cases {
            assert_eq!(background(css), want, "{css}");
        }
        for css in ["red text text", "text padding-box content-box"] {
            assert_eq!(background(css), None, "{css}");
        }
    }
}

// VIPER-PATCH(text-decoration-inset-longhand): the patch's fork tests.
#[cfg(test)]
mod text_decoration_inset_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;
    use crate::properties::longhands::text_decoration_inset;
    use style_traits::ToCss;

    #[test]
    fn text_decoration_inset_parses_its_grammar() {
        for (css, serialized) in [
            ("0", "0px"),
            ("0 0", "0px"),
            ("1px", "1px"),
            ("1px 2px", "1px 2px"),
            ("2px 2px", "2px"),
            ("-3px", "-3px"),
            ("-1px 4px", "-1px 4px"),
            ("10%", "10%"),
            ("10% 5px", "10% 5px"),
            ("5px 10%", "5px 10%"),
            ("auto", "auto"),
            ("AUTO", "auto"),
            ("0.5em 2em", "0.5em 2em"),
            ("1.25px 2.75px", "1.25px 2.75px"),
            ("calc(10% + 1px)", "calc(10% + 1px)"),
            ("calc(1px + 1em)", "calc(1em + 1px)"),
        ] {
            let found = declared("text-decoration-inset", css);
            assert_eq!(found.as_deref(), Some(serialized), "{css}");
        }
        for css in [
            "1px 2px 3px",
            "auto auto",
            "auto 1px",
            "1px auto",
            "none",
            "normal",
            "1",
            "from-font",
            "1px, 2px",
            "1px/2px",
        ] {
            assert_eq!(declared("text-decoration-inset", css), None, "{css}");
        }
        let initial = text_decoration_inset::get_initial_value();
        assert_eq!(initial.to_css_string(), "0px");
    }

    #[test]
    fn text_decoration_inset_stays_out_of_the_shorthand() {
        assert_eq!(declared("text-decoration", "underline 1px").as_deref(), Some("underline 1px"));
        assert_eq!(declared("text-decoration", "underline 1px 2px"), None);
    }
}

// VIPER-PATCH(servo-pointer-events-svg-values): the patch's fork test.
#[cfg(test)]
mod servo_pointer_events_svg_values_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;
    use crate::properties::longhands::pointer_events;
    use style_traits::ToCss;

    #[test]
    fn pointer_events_parses_its_svg_values() {
        for (css, serialized) in [
            ("auto", "auto"),
            ("none", "none"),
            ("visiblePainted", "visiblepainted"),
            ("visibleFill", "visiblefill"),
            ("visibleStroke", "visiblestroke"),
            ("visible", "visible"),
            ("painted", "painted"),
            ("fill", "fill"),
            ("stroke", "stroke"),
            ("all", "all"),
            ("bounding-box", "bounding-box"),
            ("VISIBLEFILL", "visiblefill"),
            ("Bounding-Box", "bounding-box"),
        ] {
            let found = declared("pointer-events", css);
            assert_eq!(found.as_deref(), Some(serialized), "{css}");
        }
        for css in ["visible-painted", "boundingbox", "visible fill", "auto none", "1"] {
            assert_eq!(declared("pointer-events", css), None, "{css}");
        }
        let initial = pointer_events::get_initial_value();
        assert_eq!(initial.to_css_string(), "auto");
    }
}

// VIPER-PATCH(infinite-literal-calc): the patch's fork tests.
#[cfg(test)]
mod infinite_literal_calc_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;

    #[test]
    fn a_literal_past_f32s_range_serializes_inside_calc() {
        for (name, css, serialized) in [
            ("margin-left", "1e88px", "calc(infinity * 1px)"),
            ("margin-left", "-1e88px", "calc(-infinity * 1px)"),
            ("padding-top", "1e40em", "calc(infinity * 1em)"),
            (
                "width",
                "3100108000000000000000000000614891469099px",
                "calc(infinity * 1px)",
            ),
            ("width", "1e88%", "calc(infinity * 1%)"),
            ("font-size", "1e111px", "calc(infinity * 1px)"),
            ("column-gap", "1e39px", "calc(infinity * 1px)"),
            ("rotate", "1e88deg", "calc(infinity * 1deg)"),
            ("transition-duration", "1e88s", "calc(infinity * 1s)"),
            ("scale", "1e88", "calc(infinity)"),
        ] {
            let first = declared(name, css);
            assert_eq!(first.as_deref(), Some(serialized), "{name}: {css}");
            assert_eq!(declared(name, serialized), first, "{name}: {serialized}");
        }
    }

    #[test]
    fn calculations_and_finite_values_serialize_as_before() {
        for (name, css) in [
            ("width", "calc(infinity * 1px)"),
            ("margin-left", "calc(-infinity * 1px)"),
            ("width", "calc(NaN * 1px)"),
            ("width", "calc(10px + 5%)"),
            ("rotate", "calc(infinity * 1deg)"),
            ("width", "10px"),
            ("width", "3e38px"),
            ("rotate", "90deg"),
            ("scale", "2"),
        ] {
            let first = declared(name, css);
            assert!(first.is_some(), "{name}: {css} is dropped");
            assert_eq!(
                declared(name, first.as_deref().unwrap()),
                first,
                "{name}: {css}"
            );
            assert!(
                !first.as_deref().unwrap().contains("calc(calc("),
                "{name}: {first:?}"
            );
        }
        assert_eq!(declared("width", "10px").as_deref(), Some("10px"));
        assert_eq!(
            declared("width", "calc(infinity * 1px)").as_deref(),
            Some("calc(infinity * 1px)")
        );
    }
}

// VIPER-PATCH(cross-fade-serialize): the patch's fork tests.
#[cfg(test)]
mod cross_fade_serialize_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;

    #[test]
    fn cross_fade_writes_each_image_before_its_percentage() {
        for (css, serialized) in [
            (
                "cross-fade(30% red, white)",
                "cross-fade(red 30%, white)",
            ),
            (
                "cross-fade(red 30%, 70% url(\"a.png\"))",
                "cross-fade(red 30%, url(\"a.png\") 70%)",
            ),
            (
                "cross-fade(50% red, 50% green, 50% blue)",
                "cross-fade(red 50%, green 50%, blue 50%)",
            ),
            (
                "cross-fade(cross-fade(10% red, blue) 20%, linear-gradient(red, blue))",
                "cross-fade(cross-fade(red 10%, blue) 20%, linear-gradient(red, blue))",
            ),
        ] {
            let first = declared("background-image", css);
            assert_eq!(first.as_deref(), Some(serialized), "{css}");
            assert_eq!(
                declared("background-image", serialized),
                first,
                "{serialized}"
            );
        }
        for css in [
            "cross-fade()",
            "cross-fade(red 10% 20%)",
            "cross-fade(-10% red)",
            "cross-fade(10%)",
            "cross-fade(none)",
        ] {
            assert_eq!(declared("background-image", css), None, "{css}");
        }
    }
}

// VIPER-PATCH(font-family-css-wide): the patch's fork test.
#[cfg(test)]
mod font_family_css_wide_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;

    #[test]
    fn css_wide_keywords_and_default_are_no_unquoted_family_name() {
        let reserved = [
            "inherit",
            "initial",
            "unset",
            "revert",
            "revert-layer",
            "default",
        ];
        for keyword in reserved {
            for css in [format!("a, {keyword}"), format!("{keyword}, a")] {
                assert_eq!(declared("font-family", &css), None, "font-family: {css}");
            }
            let font = format!("medium {keyword}");
            assert_eq!(declared("font", &font), None, "font: {font}");
            let upper = format!("a, {}", keyword.to_ascii_uppercase());
            assert_eq!(
                declared("font-family", &upper),
                None,
                "font-family: {upper}"
            );
        }
    }

    #[test]
    fn css_wide_keywords_still_name_families_quoted_or_with_more_words() {
        for keyword in ["revert", "revert-layer", "default"] {
            let quoted = format!("a, \"{keyword}\"");
            let found = declared("font-family", &quoted);
            assert_eq!(found.as_deref(), Some(quoted.as_str()), "{quoted}");
            let words = format!("a, {keyword} b");
            let found = declared("font-family", &words);
            assert_eq!(found.as_deref(), Some(words.as_str()), "{words}");
        }
        assert_eq!(
            declared("font-family", "revert-layered").as_deref(),
            Some("revert-layered")
        );
    }
}

// VIPER-PATCH(cross-fade-percent-range): the patch's fork test.
#[cfg(test)]
mod cross_fade_percent_range_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;

    #[test]
    fn cross_fade_refuses_a_literal_percentage_over_100() {
        for css in [
            "cross-fade(101% red, green)",
            "cross-fade(red 100.5%, green)",
            "cross-fade(red, 200% green)",
        ] {
            assert_eq!(declared("background-image", css), None, "{css}");
        }
        for (css, serialized) in [
            ("cross-fade(100% red, green)", "cross-fade(red 100%, green)"),
            ("cross-fade(0% red, green)", "cross-fade(red 0%, green)"),
        ] {
            let found = declared("background-image", css);
            assert_eq!(found.as_deref(), Some(serialized), "{css}");
        }
        // A `calc()` over 100% still parses; it clamps at computed value.
        let css = "cross-fade(calc(150%) red, green)";
        assert!(declared("background-image", css).is_some(), "{css}");
    }
}

// VIPER-PATCH(unresolved-url-equality): the tests of `CssUrl`'s equality.
#[cfg(all(test, feature = "servo"))]
mod unresolved_url_equality_tests {
    use super::{PropertyDeclarationBlock, parse_style_attribute};
    use crate::context::QuirksMode;
    use crate::stylesheets::{CssRuleType, UrlExtraData};

    fn block(base: &str, css: &str) -> PropertyDeclarationBlock {
        let url = UrlExtraData::from(::url::Url::parse(base).unwrap());
        parse_style_attribute(css, &url, None, QuirksMode::NoQuirks, CssRuleType::Style)
    }

    #[test]
    fn unresolved_urls_are_equal_only_when_written_alike() {
        // `about:blank` joins no relative URL: each stays unresolved.
        let (a, b) = (
            "background-image: url(a.png)",
            "background-image: url(b.png)",
        );
        assert!(block("about:blank", a) != block("about:blank", b));
        assert!(block("about:blank", a) == block("about:blank", a));
        let mask = |css: &str| block("about:blank", &format!("mask-image: url({css})"));
        assert!(mask("/a.svg") != mask("/b.svg"));
        assert!(mask("/a.svg") == mask("/a.svg"));
        // Resolved URLs compare by their resolved value, as upstream's.
        let base = "https://a.test/dir/";
        assert!(block(base, a) != block(base, b));
        assert!(block(base, a) == block(base, "background-image: url(https://a.test/dir/a.png)"));
    }
}

// VIPER-PATCH(overflow-clip-margin-negative): the patch's fork test, WPT's
// css/css-overflow/parsing/overflow-clip-margin.html.
#[cfg(test)]
mod overflow_clip_margin_negative_tests {
    use super::servo_scrollbars_margin_trim_tests::declared;

    #[test]
    fn overflow_clip_margin_takes_a_length_of_either_sign() {
        for (css, serialized) in [
            ("10px", "10px"),
            ("-10px", "-10px"),
            ("-10px content-box", "content-box -10px"),
            ("content-box -1px", "content-box -1px"),
            ("-10px border-box", "border-box -10px"),
            ("padding-box -10px", "-10px"),
            ("0px content-box", "content-box"),
            ("calc(100px - 150px)", "calc(-50px)"),
            ("calc(0.5em - 100px)", "calc(0.5em - 100px)"),
            (
                "border-box calc(0.5em - 100px)",
                "border-box calc(0.5em - 100px)",
            ),
        ] {
            let found = declared("overflow-clip-margin", css);
            assert_eq!(found.as_deref(), Some(serialized), "{css}");
        }
        for css in ["calc(100% - 50px)", "margin-box", "-10px -10px", "10%"] {
            assert_eq!(declared("overflow-clip-margin", css), None, "{css}");
        }
    }
}

// VIPER-PATCH(shorthand-early-out): the patch's fork tests.
#[cfg(test)]
mod shorthand_early_out_tests {
    use super::{Importance, PropertyDeclarationBlock};
    use crate::properties::{
        property_counts, CSSWideKeyword, LonghandId, LonghandIdSet, NonCustomPropertyId,
        PropertyDeclaration, ShorthandId,
    };

    /// Every shorthand, `all` and the legacy ones included.
    fn shorthands() -> Vec<ShorthandId> {
        (property_counts::LONGHANDS..property_counts::LONGHANDS_AND_SHORTHANDS)
            .map(|id| NonCustomPropertyId(id as u16))
            .map(|id| id.longhand_or_shorthand().unwrap_err())
            .collect()
    }

    fn block(longhands: impl Iterator<Item = LonghandId>) -> PropertyDeclarationBlock {
        let mut block = PropertyDeclarationBlock::new();
        for id in longhands {
            let inherit = PropertyDeclaration::css_wide_keyword(id, CSSWideKeyword::Inherit);
            block.push(inherit, Importance::Normal);
        }
        block
    }

    #[test]
    fn a_shorthand_is_held_only_with_every_longhand() {
        let shorthands = shorthands();
        assert_eq!(shorthands.len(), property_counts::SHORTHANDS);
        for shorthand in shorthands {
            let longhands: Vec<_> = shorthand.longhands().collect();
            let mut set = LonghandIdSet::new();
            longhands.iter().for_each(|id| set.insert(*id));
            let whole = block(longhands.iter().copied());
            let held = whole.all_longhands_of(shorthand);
            assert!(held.is_some_and(|held| held == set), "{shorthand:?}");
            for missing in [0, longhands.len() / 2, longhands.len().saturating_sub(1)] {
                let Some(missing) = longhands.get(missing) else {
                    continue;
                };
                let part = block(longhands.iter().copied().filter(|id| id != missing));
                let full_check = part.property_ids().contains_all_longhands(&set);
                assert!(!full_check, "{shorthand:?} without {missing:?}");
                assert!(part.all_longhands_of(shorthand).is_none(), "{shorthand:?}");
            }
        }
    }
}
