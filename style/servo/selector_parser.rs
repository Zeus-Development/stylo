/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

#![deny(missing_docs)]

//! Servo's selector parser.

use crate::attr::{AttrIdentifier, AttrValue};
use crate::computed_value_flags::ComputedValueFlags;
use crate::derives::*;
use crate::dom::{OpaqueNode, TElement, TNode};
use crate::invalidation::element::document_state::InvalidationMatchingData;
use crate::invalidation::element::element_wrapper::ElementSnapshot;
use crate::properties::longhands::display::computed_value::T as Display;
use crate::properties::{ComputedValues, PropertyFlags};
use crate::selector_parser::AttrValue as SelectorAttrValue;
use crate::selector_parser::{PseudoElementCascadeType, SelectorParser};
// VIPER-PATCH(selector-names-hook): the embedder's names.
use crate::stylesheets::SelectorNames;
use crate::values::{AtomIdent, AtomString};
use crate::{Atom, CaseSensitivityExt, LocalName, Namespace, Prefix};
use cssparser::{
    match_ignore_ascii_case, serialize_identifier, CowRcStr, Parser as CssParser, ToCss,
};
use dom::{DocumentState, ElementState};
use rustc_hash::FxHashMap;
use selectors::attr::{AttrSelectorOperation, CaseSensitivity, NamespaceConstraint};
use selectors::parser::SelectorParseErrorKind;
use std::fmt;
// VIPER-PATCH(selector-names-hook): no transmute, no `std::mem`.
use std::ops::{Deref, DerefMut};
use style_traits::{ParseError, StyleParseErrorKind};

/// A pseudo-element, both public and private.
///
/// NB: If you add to this list, be sure to update `each_simple_pseudo_element` too.
// VIPER-PATCH(selector-names-hook): not `Copy`, as `Unmatched` holds its
// name.
#[derive(Clone, Debug, Deserialize, Eq, Hash, MallocSizeOf, PartialEq, Serialize, ToShmem)]
#[allow(missing_docs)]
#[repr(u8)]
pub enum PseudoElement {
    // Eager pseudos. Keep these first so that eager_index() works.
    After = 0,
    Before,
    // If/when :first-letter is added, update is_first_letter accordingly.

    // If/when :first-line is added, update is_first_line accordingly.

    // If/when ::first-letter or ::first-line are added, adjust our
    // property_restriction implementation to do property filtering for them.
    // Also, make sure the UA sheet has the !important rules some of the
    // APPLIES_TO_PLACEHOLDER properties expect!
    FirstLetter,
    // VIPER-PATCH(servo-first-line): Chrome match. Chrome 154 styles
    // `::first-line` (`getComputedStyle(element, '::first-line')` and the
    // first formatted line); servo mode had no such pseudo-element because
    // Servo lays out no first line. Eager, as in Gecko, and the last eager
    // one so that `eager_index()` keeps working.
    // https://drafts.csswg.org/css-pseudo-4/#first-line-pseudo
    FirstLine,

    // Non-eager pseudos.
    // VIPER-PATCH(lazy-selection): on demand, as the other highlight
    // pseudo-elements: no box or paint reads its style.
    Selection,
    Backdrop,
    DetailsContent,
    Marker,

    // Implemented pseudos. These pseudo elements are representing the
    // elements within an UA shadow DOM, and matching the elements with
    // their appropriate styles.
    ColorSwatch,
    FileSelectorButton,
    Placeholder,
    SliderFill,
    SliderThumb,
    SliderTrack,
    MozProgressBar,

    // Private, Servo-specific implemented pseudos. Only matchable in UA sheet.
    ServoTextControlInnerContainer,
    ServoTextControlInnerEditor,

    // Other Servo-specific pseudos.
    ServoAnonymousBox,
    ServoAnonymousTable,
    ServoAnonymousTableCell,
    ServoAnonymousTableRow,
    ServoTableGrid,
    ServoTableWrapper,

    // VIPER-PATCH(servo-standard-pseudo-elements): standard pseudo-elements
    // that servo builds had no variant for, so an embedder could only build
    // them as `Unmatched`, where every name shares one rule bucket. Each has
    // its own variant and index, so its rules are in a bucket of their own,
    // and cascades lazily; a functional one holds its argument, serialized,
    // and its bucket holds the rules of every argument. Servo's own parser
    // does not build them; an embedder's `SelectorNames` may.
    // https://drafts.csswg.org/css-pseudo-4/#highlight-pseudos
    TargetText,
    SpellingError,
    GrammarError,
    SearchText,
    // https://drafts.csswg.org/css-highlight-api-1/#custom-highlight-pseudo
    Highlight(Box<str>),
    // https://drafts.csswg.org/css-overflow-5/
    ScrollMarker,
    ScrollMarkerGroup,
    ScrollButton(Box<str>),
    Column,
    // https://drafts.csswg.org/css-view-transitions-1/#view-transition
    ViewTransition,
    // https://html.spec.whatwg.org/multipage/form-elements.html#the-select-element-2
    Picker(Box<str>),
    PickerIcon,
    Checkmark,

    // VIPER-PATCH(registered-pseudo-elements): a pseudo-element name an
    // embedder registers, which its `SelectorNames` builds: upstream has no
    // way to add one, and `Unmatched` puts every name in one rule bucket. It
    // holds its name in ASCII lowercase without `::`, followed, when it is
    // functional, by its arguments in parentheses as the embedder
    // serializes them (`-x-part`, `-x-part(a)`). Each name has its rule
    // bucket of its own (`registered_name`; a functional one's holds the
    // rules of every argument, as `Highlight`'s does, which the embedder's
    // matching function tells apart), cascades lazily, takes the user-action
    // pseudo-classes after it (Selectors 4 section 3.6.3) and serializes as
    // held.
    Registered(Box<str>),

    // VIPER-PATCH(chrome-dom-api-pseudos): see PATCHES.md.
    // VIPER-PATCH(selector-names-hook): a pseudo-element an embedder's
    // `SelectorNames` admits beyond servo's names; upstream Servo, and
    // servo's parser without a hook, refuse those names. It holds its name
    // in ASCII lowercase, followed by `()` when it is functional
    // (`made-up`, `cue()`), which decides what may follow it in its
    // compound; it cascades lazily, and every name has the one index. Keep
    // it last.
    // https://drafts.csswg.org/css-pseudo-4/
    Unmatched(Box<str>),
}

/// The count of all pseudo-elements.
// VIPER-PATCH(chrome-dom-api-pseudos): `Unmatched` is the last variant.
// VIPER-PATCH(selector-names-hook): its index, as no constant holds a name.
// VIPER-PATCH(servo-standard-pseudo-elements): 13 more before it.
// VIPER-PATCH(registered-pseudo-elements): and `Registered`.
pub const PSEUDO_COUNT: usize = 38;

impl ToCss for PseudoElement {
    fn to_css<W>(&self, dest: &mut W) -> fmt::Result
    where
        W: fmt::Write,
    {
        use self::PseudoElement::*;
        // VIPER-PATCH(registered-pseudo-elements): its name as held.
        if let Registered(ref name) = *self {
            dest.write_str("::")?;
            return dest.write_str(name);
        }
        dest.write_str(match *self {
            After => "::after",
            Before => "::before",
            Selection => "::selection",
            FirstLetter => "::first-letter",
            // VIPER-PATCH(servo-first-line): its serialization.
            FirstLine => "::first-line",
            Backdrop => "::backdrop",
            DetailsContent => "::details-content",
            Marker => "::marker",
            ColorSwatch => "::color-swatch",
            FileSelectorButton => "::file-selector-button",
            Placeholder => "::placeholder",
            SliderFill => "::slider-fill",
            SliderTrack => "::slider-track",
            SliderThumb => "::slider-thumb",
            MozProgressBar => "::-moz-progress-bar",
            ServoTextControlInnerContainer => "::-servo-text-control-inner-container",
            ServoTextControlInnerEditor => "::-servo-text-control-inner-editor",
            ServoAnonymousBox => "::-servo-anonymous-box",
            ServoAnonymousTable => "::-servo-anonymous-table",
            ServoAnonymousTableCell => "::-servo-anonymous-table-cell",
            ServoAnonymousTableRow => "::-servo-anonymous-table-row",
            ServoTableGrid => "::-servo-table-grid",
            ServoTableWrapper => "::-servo-table-wrapper",
            // VIPER-PATCH(servo-standard-pseudo-elements): the standard names.
            TargetText => "::target-text",
            SpellingError => "::spelling-error",
            GrammarError => "::grammar-error",
            SearchText => "::search-text",
            Highlight(_) => "::highlight",
            ScrollMarker => "::scroll-marker",
            ScrollMarkerGroup => "::scroll-marker-group",
            ScrollButton(_) => "::scroll-button",
            Column => "::column",
            ViewTransition => "::view-transition",
            Picker(_) => "::picker",
            PickerIcon => "::picker-icon",
            Checkmark => "::checkmark",
            // VIPER-PATCH(chrome-dom-api-pseudos): a name no stylesheet uses.
            // VIPER-PATCH(selector-names-hook): every name.
            Unmatched(_) => "::-internal-unmatched",
            // VIPER-PATCH(registered-pseudo-elements): written above.
            Registered(_) => unreachable!(),
        })?;
        // VIPER-PATCH(servo-standard-pseudo-elements): a functional one's
        // argument, as serialized.
        match *self {
            Highlight(ref argument) | ScrollButton(ref argument) | Picker(ref argument) => {
                dest.write_char('(')?;
                dest.write_str(argument)?;
                dest.write_char(')')
            },
            _ => Ok(()),
        }
    }
}

impl ::selectors::parser::PseudoElement for PseudoElement {
    fn parses_as_element_backed(&self) -> bool {
        matches!(self, Self::DetailsContent)
    }

    // VIPER-PATCH(chrome-dom-api-pseudos): Chrome accepts a user-action
    // pseudo-class after these names, as in `::-webkit-scrollbar:hover`.
    fn accepts_state_pseudo_classes(&self) -> bool {
        // VIPER-PATCH(selector-names-hook): every name.
        // VIPER-PATCH(servo-standard-pseudo-elements): and the standard ones,
        // as Selectors 4 section 3.6.3 allows unless a pseudo-element's
        // specification says otherwise.
        // VIPER-PATCH(registered-pseudo-elements): and the registered ones.
        matches!(self, Self::Unmatched(_) | Self::Registered(_)) || self.is_servo_standard()
    }

    // VIPER-PATCH(slotted-pseudo-elements): CSS Shadow 1 section 3.2.4: "can
    // be followed by a tree-abiding pseudo-element". Those are the ones CSS
    // Pseudo-Elements 4 section 4 names, the element-backed ones (section 5)
    // and the fully styleable ones, a subset (`::backdrop`, CSS Overflow 5's
    // scroll parts and CSS Forms 1's); `::picker()`, of which CSS Forms 1
    // says neither, follows as WPT css-shadow/slotted-parsing.html has it.
    // Upstream's servo half has the default, none, which drops every such
    // rule.
    fn valid_after_slotted(&self) -> bool {
        matches!(
            self,
            Self::Before
                | Self::After
                | Self::Marker
                | Self::Placeholder
                | Self::Backdrop
                | Self::FileSelectorButton
                | Self::DetailsContent
                | Self::SliderFill
                | Self::SliderThumb
                | Self::SliderTrack
                | Self::ScrollMarker
                | Self::ScrollMarkerGroup
                | Self::ScrollButton(_)
                | Self::ViewTransition
                | Self::Picker(_)
                | Self::PickerIcon
                | Self::Checkmark
        )
    }
}

/// The number of eager pseudo-elements. Keep this in sync with cascade_type.
// VIPER-PATCH(servo-first-line): `FirstLine` is the last eager one.
pub const EAGER_PSEUDO_COUNT: usize = 4;

impl PseudoElement {
    /// Gets the canonical index of this eagerly-cascaded pseudo-element.
    #[inline]
    pub fn eager_index(&self) -> usize {
        debug_assert!(self.is_eager());
        self.index()
    }

    /// An index for this pseudo-element to be indexed in an enumerated array.
    // VIPER-PATCH(selector-names-hook): `as usize` needs an enum without
    // fields; the indices are the variants' order, as before.
    #[inline]
    pub const fn index(&self) -> usize {
        use self::PseudoElement::*;
        match *self {
            After => 0,
            Before => 1,
            FirstLetter => 2,
            FirstLine => 3,
            // VIPER-PATCH(lazy-selection): after the eager ones.
            Selection => 4,
            Backdrop => 5,
            DetailsContent => 6,
            Marker => 7,
            ColorSwatch => 8,
            FileSelectorButton => 9,
            Placeholder => 10,
            SliderFill => 11,
            SliderThumb => 12,
            SliderTrack => 13,
            MozProgressBar => 14,
            ServoTextControlInnerContainer => 15,
            ServoTextControlInnerEditor => 16,
            ServoAnonymousBox => 17,
            ServoAnonymousTable => 18,
            ServoAnonymousTableCell => 19,
            ServoAnonymousTableRow => 20,
            ServoTableGrid => 21,
            ServoTableWrapper => 22,
            // VIPER-PATCH(servo-standard-pseudo-elements): their indices.
            TargetText => 23,
            SpellingError => 24,
            GrammarError => 25,
            SearchText => 26,
            Highlight(_) => 27,
            ScrollMarker => 28,
            ScrollMarkerGroup => 29,
            ScrollButton(_) => 30,
            Column => 31,
            ViewTransition => 32,
            Picker(_) => 33,
            PickerIcon => 34,
            Checkmark => 35,
            // VIPER-PATCH(registered-pseudo-elements): one index for every
            // name, which maps key by name too (`registered_name`).
            Registered(_) => 36,
            Unmatched(_) => 37,
        }
    }

    /// An array of `None`, one per pseudo-element.
    pub fn pseudo_none_array<T>() -> [Option<T>; PSEUDO_COUNT] {
        // VIPER-PATCH(servo-standard-pseudo-elements): arrays of more than
        // 32 items have no `Default`.
        std::array::from_fn(|_| None)
    }

    /// Creates a pseudo-element from an eager index.
    #[inline]
    pub fn from_eager_index(i: usize) -> Self {
        // VIPER-PATCH(selector-names-hook): a transmute needs an enum
        // without fields.
        let result = match i {
            0 => PseudoElement::After,
            1 => PseudoElement::Before,
            2 => PseudoElement::FirstLetter,
            3 => PseudoElement::FirstLine,
            _ => panic!("not an eager pseudo-element index: {i}"),
        };
        debug_assert!(result.is_eager());
        result
    }

    /// Whether the current pseudo element is ::before or ::after.
    #[inline]
    pub fn is_before_or_after(&self) -> bool {
        self.is_before() || self.is_after()
    }

    /// Whether this is an unknown ::-webkit- pseudo-element.
    #[inline]
    pub fn is_unknown_webkit_pseudo_element(&self) -> bool {
        false
    }

    /// Whether this pseudo-element is the ::marker pseudo.
    #[inline]
    pub fn is_marker(&self) -> bool {
        *self == PseudoElement::Marker
    }

    /// Whether this pseudo-element is the ::selection pseudo.
    #[inline]
    pub fn is_selection(&self) -> bool {
        *self == PseudoElement::Selection
    }

    /// Whether this pseudo-element is the ::before pseudo.
    #[inline]
    pub fn is_before(&self) -> bool {
        *self == PseudoElement::Before
    }

    /// Whether this pseudo-element is the ::after pseudo.
    #[inline]
    pub fn is_after(&self) -> bool {
        *self == PseudoElement::After
    }

    /// Whether the current pseudo element is :first-letter
    #[inline]
    pub fn is_first_letter(&self) -> bool {
        *self == PseudoElement::FirstLetter
    }

    /// Whether the current pseudo element is :first-line
    #[inline]
    pub fn is_first_line(&self) -> bool {
        // VIPER-PATCH(servo-first-line): the cascade's adjuster marks the
        // first line's subtree through this.
        *self == PseudoElement::FirstLine
    }

    /// Whether this pseudo-element is representing the color swatch
    /// inside an `<input>` element.
    #[inline]
    pub fn is_color_swatch(&self) -> bool {
        *self == PseudoElement::ColorSwatch
    }

    /// Whether this pseudo-element is eagerly-cascaded.
    #[inline]
    pub fn is_eager(&self) -> bool {
        self.cascade_type() == PseudoElementCascadeType::Eager
    }

    /// Whether this pseudo-element is lazily-cascaded.
    #[inline]
    pub fn is_lazy(&self) -> bool {
        self.cascade_type() == PseudoElementCascadeType::Lazy
    }

    /// Whether this pseudo-element is for an anonymous box.
    pub fn is_anon_box(&self) -> bool {
        self.is_precomputed()
    }

    /// Whether this pseudo-element skips flex/grid container display-based
    /// fixup.
    #[inline]
    pub fn skip_item_display_fixup(&self) -> bool {
        !self.is_before_or_after()
    }

    /// Whether this pseudo-element is precomputed.
    #[inline]
    pub fn is_precomputed(&self) -> bool {
        self.cascade_type() == PseudoElementCascadeType::Precomputed
    }

    /// Returns which kind of cascade type has this pseudo.
    ///
    /// See the documentation for `PseudoElementCascadeType` for how we choose
    /// which cascade type to use.
    ///
    /// Note: Keep eager pseudos in sync with `EAGER_PSEUDO_COUNT` and
    /// `EMPTY_PSEUDO_ARRAY` in `style/data.rs`
    #[inline]
    pub fn cascade_type(&self) -> PseudoElementCascadeType {
        match *self {
            PseudoElement::After
            | PseudoElement::Before
            | PseudoElement::FirstLetter => PseudoElementCascadeType::Eager,
            // VIPER-PATCH(lazy-selection): computed only on request.
            PseudoElement::Selection => PseudoElementCascadeType::Lazy,
            // VIPER-PATCH(servo-first-line): eager, as in Gecko.
            PseudoElement::FirstLine => PseudoElementCascadeType::Eager,
            PseudoElement::Backdrop
            | PseudoElement::ColorSwatch
            | PseudoElement::FileSelectorButton
            | PseudoElement::Marker
            | PseudoElement::Placeholder
            | PseudoElement::DetailsContent
            | PseudoElement::SliderFill
            | PseudoElement::SliderThumb
            | PseudoElement::SliderTrack
            | PseudoElement::MozProgressBar
            | PseudoElement::ServoTextControlInnerContainer
            | PseudoElement::ServoTextControlInnerEditor => PseudoElementCascadeType::Lazy,
            // VIPER-PATCH(chrome-dom-api-pseudos): computed only on request.
            // VIPER-PATCH(selector-names-hook): every name.
            PseudoElement::Unmatched(_) => PseudoElementCascadeType::Lazy,
            // VIPER-PATCH(registered-pseudo-elements): on request too.
            PseudoElement::Registered(_) => PseudoElementCascadeType::Lazy,
            // VIPER-PATCH(servo-standard-pseudo-elements): on request too.
            PseudoElement::TargetText
            | PseudoElement::SpellingError
            | PseudoElement::GrammarError
            | PseudoElement::SearchText
            | PseudoElement::Highlight(_)
            | PseudoElement::ScrollMarker
            | PseudoElement::ScrollMarkerGroup
            | PseudoElement::ScrollButton(_)
            | PseudoElement::Column
            | PseudoElement::ViewTransition
            | PseudoElement::Picker(_)
            | PseudoElement::PickerIcon
            | PseudoElement::Checkmark => PseudoElementCascadeType::Lazy,
            PseudoElement::ServoAnonymousBox
            | PseudoElement::ServoAnonymousTable
            | PseudoElement::ServoAnonymousTableCell
            | PseudoElement::ServoAnonymousTableRow
            | PseudoElement::ServoTableGrid
            | PseudoElement::ServoTableWrapper => PseudoElementCascadeType::Precomputed,
        }
    }

    /// Covert non-canonical pseudo-element to canonical one, and keep a
    /// canonical one as it is.
    pub fn canonical(&self) -> PseudoElement {
        self.clone()
    }

    /// Stub, only Gecko needs this
    pub fn pseudo_info(&self) {
        ()
    }

    /// Property flag that properties must have to apply to this pseudo-element.
    #[inline]
    pub fn property_restriction(&self) -> Option<PropertyFlags> {
        Some(match self {
            PseudoElement::FirstLetter => PropertyFlags::APPLIES_TO_FIRST_LETTER,
            // VIPER-PATCH(servo-first-line): only the properties that apply
            // to the first line, as for Gecko's.
            PseudoElement::FirstLine => PropertyFlags::APPLIES_TO_FIRST_LINE,
            PseudoElement::Marker if crate::pref!("layout.css.marker.restricted") => {
                PropertyFlags::APPLIES_TO_MARKER
            },
            PseudoElement::Placeholder => PropertyFlags::APPLIES_TO_PLACEHOLDER,
            _ => return None,
        })
    }

    /// Whether this pseudo-element should actually exist if it has
    /// the given styles.
    pub fn should_exist(&self, style: &ComputedValues) -> bool {
        let display = style.get_box().clone_display();
        if display == Display::None {
            return false;
        }
        if self.is_before_or_after() && style.ineffective_content_property() {
            return false;
        }

        true
    }

    /// Whether this pseudo-element is the ::highlight pseudo.
    pub fn is_highlight(&self) -> bool {
        // VIPER-PATCH(servo-standard-pseudo-elements): its variant.
        matches!(self, Self::Highlight(_))
    }

    /// Whether this pseudo-element takes an argument.
    #[inline]
    pub fn has_argument(&self) -> bool {
        // VIPER-PATCH(servo-standard-pseudo-elements): the functional ones,
        // whose bucket holds the rules of every argument.
        // VIPER-PATCH(registered-pseudo-elements): a functional registered
        // one too.
        match self {
            Self::Highlight(_) | Self::ScrollButton(_) | Self::Picker(_) => true,
            Self::Registered(name) => name.contains('('),
            _ => false,
        }
    }

    // VIPER-PATCH(registered-pseudo-elements): the constructor and the key.
    /// The registered pseudo-element `name` (compared ASCII
    /// case-insensitively, without `::`), with the arguments `arguments` as
    /// serialized when it is functional.
    pub fn registered(name: &str, arguments: Option<&str>) -> Self {
        let name = name.to_ascii_lowercase();
        Self::Registered(match arguments {
            Some(arguments) => format!("{name}({arguments})").into(),
            None => name.into(),
        })
    }

    /// A registered pseudo-element's name, without its arguments: the key
    /// of its rule bucket and of its embedder's restriction. `None` for any
    /// other pseudo-element.
    #[inline]
    pub fn registered_name(&self) -> Option<&str> {
        match self {
            Self::Registered(name) => Some(name.split_once('(').map_or(&**name, |(key, _)| key)),
            _ => None,
        }
    }

    /// Whether this pseudo-element is the ::target-text pseudo.
    #[inline]
    pub fn is_target_text(&self) -> bool {
        // VIPER-PATCH(servo-standard-pseudo-elements): its variant.
        matches!(self, Self::TargetText)
    }

    // VIPER-PATCH(servo-standard-pseudo-elements): the standard variants.
    /// Whether this is one of the standard pseudo-elements that servo's own
    /// parser does not build: `::target-text`, `::spelling-error`,
    /// `::grammar-error`, `::search-text`, `::highlight()`,
    /// `::scroll-marker`, `::scroll-marker-group`, `::scroll-button()`,
    /// `::column`, `::view-transition`, `::picker()`, `::picker-icon` and
    /// `::checkmark`.
    #[inline]
    pub fn is_servo_standard(&self) -> bool {
        matches!(
            self,
            Self::TargetText
                | Self::SpellingError
                | Self::GrammarError
                | Self::SearchText
                | Self::Highlight(_)
                | Self::ScrollMarker
                | Self::ScrollMarkerGroup
                | Self::ScrollButton(_)
                | Self::Column
                | Self::ViewTransition
                | Self::Picker(_)
                | Self::PickerIcon
                | Self::Checkmark
        )
    }

    /// Whether this is a highlight pseudo-element that is styled lazily during
    /// painting rather than during the restyle traversal. These pseudos need
    /// explicit repaint triggering when their styles change.
    #[inline]
    pub fn is_lazy_painted_highlight_pseudo(&self) -> bool {
        self.is_selection() || self.is_highlight() || self.is_target_text()
    }

    /// Whether this pseudo-element is "element-backed", which means that it inherits from its regular
    /// flat tree parent, which might not be the originating element.
    #[inline]
    pub fn is_element_backed(&self) -> bool {
        use selectors::parser::PseudoElement;
        self.parses_as_element_backed()
            || matches!(
                self,
                Self::Placeholder
                    | Self::ColorSwatch
                    | Self::FileSelectorButton
                    | Self::SliderFill
                    | Self::SliderThumb
                    | Self::SliderTrack
                    | Self::MozProgressBar
                    | Self::ServoTextControlInnerContainer
                    | Self::ServoTextControlInnerEditor,
            )
    }
}

/// The type used for storing `:lang` arguments.
pub type Lang = Box<str>;

/// The type used to store the state argument to the `:state` pseudo-class.
#[derive(Clone, Debug, Eq, Hash, MallocSizeOf, PartialEq, ToCss, ToShmem)]
pub struct CustomState(pub AtomIdent);

/// A non tree-structural pseudo-class.
/// See https://drafts.csswg.org/selectors-4/#structural-pseudos
#[derive(Clone, Debug, Eq, Hash, MallocSizeOf, PartialEq, ToShmem)]
#[allow(missing_docs)]
pub enum NonTSPseudoClass {
    Active,
    AnyLink,
    Autofill,
    Checked,
    /// The :state` pseudo-class.
    CustomState(CustomState),
    Default,
    Defined,
    Disabled,
    Enabled,
    Focus,
    FocusWithin,
    FocusVisible,
    Fullscreen,
    Hover,
    InRange,
    Indeterminate,
    Invalid,
    Lang(Lang),
    Link,
    Modal,
    MozMeterOptimum,
    MozMeterSubOptimum,
    MozMeterSubSubOptimum,
    Open,
    Optional,
    OutOfRange,
    PlaceholderShown,
    PopoverOpen,
    ReadOnly,
    ReadWrite,
    Required,
    ServoNonZeroBorder,
    Target,
    UserInvalid,
    UserValid,
    Valid,
    Visited,
    // VIPER-PATCH(servo-media-pseudos): Selectors 4 section 10's media
    // state pseudo-classes, which upstream parses in Gecko builds only.
    // `:playing` and `:paused` read one bit, `PAUSED`, as Gecko's do.
    // https://drafts.csswg.org/selectors-4/#resource-pseudos
    Buffering,
    Muted,
    Paused,
    Playing,
    Seeking,
    Stalled,
    VolumeLocked,
    // VIPER-PATCH(chrome-dom-api-pseudos): see PATCHES.md.
    // VIPER-PATCH(selector-names-hook): a pseudo-class an embedder's
    // `SelectorNames` admits beyond servo's names; upstream Servo, and
    // servo's parser without a hook, refuse those names. `Dir` holds the
    // `:dir()` identifier as written, `Unmatched` its serialization;
    // neither has element state, and they match only what the embedder
    // matches.
    // https://drafts.csswg.org/selectors-4/#the-dir-pseudo
    Dir(Box<str>),
    Unmatched(Box<str>),
}

impl ::selectors::parser::NonTSPseudoClass for NonTSPseudoClass {
    #[inline]
    fn is_active_or_hover(&self) -> bool {
        matches!(*self, NonTSPseudoClass::Active | NonTSPseudoClass::Hover)
    }

    #[inline]
    fn is_user_action_state(&self) -> bool {
        matches!(
            *self,
            NonTSPseudoClass::Active | NonTSPseudoClass::Hover | NonTSPseudoClass::Focus
        )
    }

    fn visit<V>(&self, _: &mut V) -> bool {
        true
    }
}

impl ToCss for NonTSPseudoClass {
    fn to_css<W>(&self, dest: &mut W) -> fmt::Result
    where
        W: fmt::Write,
    {
        use self::NonTSPseudoClass::*;
        if let Lang(ref lang) = *self {
            dest.write_str(":lang(")?;
            serialize_identifier(lang, dest)?;
            return dest.write_char(')');
        }
        // VIPER-PATCH(chrome-dom-api-pseudos): the two DOM-API variants.
        match *self {
            Dir(ref dir) => {
                dest.write_str(":dir(")?;
                serialize_identifier(dir, dest)?;
                return dest.write_char(')');
            },
            Unmatched(ref css) => return dest.write_str(css),
            _ => {},
        }

        dest.write_str(match *self {
            Self::Active => ":active",
            Self::AnyLink => ":any-link",
            Self::Autofill => ":autofill",
            Self::Checked => ":checked",
            Self::CustomState(ref state) => {
                dest.write_str(":state(")?;
                state.0.to_css(dest)?;
                return dest.write_char(')');
            },
            Self::Default => ":default",
            Self::Defined => ":defined",
            Self::Disabled => ":disabled",
            Self::Enabled => ":enabled",
            Self::Focus => ":focus",
            Self::FocusVisible => ":focus-visible",
            Self::FocusWithin => ":focus-within",
            Self::Fullscreen => ":fullscreen",
            Self::Hover => ":hover",
            Self::InRange => ":in-range",
            Self::Indeterminate => ":indeterminate",
            Self::Invalid => ":invalid",
            Self::Link => ":link",
            Self::Modal => ":modal",
            Self::MozMeterOptimum => ":-moz-meter-optimum",
            Self::MozMeterSubOptimum => ":-moz-meter-sub-optimum",
            Self::MozMeterSubSubOptimum => ":-moz-meter-sub-sub-optimum",
            Self::Open => ":open",
            Self::Optional => ":optional",
            Self::OutOfRange => ":out-of-range",
            Self::PlaceholderShown => ":placeholder-shown",
            Self::PopoverOpen => ":popover-open",
            Self::ReadOnly => ":read-only",
            Self::ReadWrite => ":read-write",
            Self::Required => ":required",
            Self::ServoNonZeroBorder => ":-servo-nonzero-border",
            Self::Target => ":target",
            Self::UserInvalid => ":user-invalid",
            Self::UserValid => ":user-valid",
            Self::Valid => ":valid",
            Self::Visited => ":visited",
            // VIPER-PATCH(servo-media-pseudos): the media state names.
            Self::Buffering => ":buffering",
            Self::Muted => ":muted",
            Self::Paused => ":paused",
            Self::Playing => ":playing",
            Self::Seeking => ":seeking",
            Self::Stalled => ":stalled",
            Self::VolumeLocked => ":volume-locked",
            // VIPER-PATCH(chrome-dom-api-pseudos): written above.
            Self::Lang(_) | Self::Dir(_) | Self::Unmatched(_) => unreachable!(),
        })
    }
}

impl NonTSPseudoClass {
    /// Gets a given state flag for this pseudo-class. This is used to do
    /// selector matching, and it's set from the DOM.
    pub fn state_flag(&self) -> ElementState {
        match *self {
            Self::Active => ElementState::ACTIVE,
            Self::AnyLink => ElementState::VISITED_OR_UNVISITED,
            Self::Autofill => ElementState::AUTOFILL,
            Self::Checked => ElementState::CHECKED,
            Self::Default => ElementState::DEFAULT,
            Self::Defined => ElementState::DEFINED,
            Self::Disabled => ElementState::DISABLED,
            Self::Enabled => ElementState::ENABLED,
            Self::Focus => ElementState::FOCUS,
            Self::FocusVisible => ElementState::FOCUSRING,
            Self::FocusWithin => ElementState::FOCUS_WITHIN,
            Self::Fullscreen => ElementState::FULLSCREEN,
            Self::Hover => ElementState::HOVER,
            Self::InRange => ElementState::INRANGE,
            Self::Indeterminate => ElementState::INDETERMINATE,
            Self::Invalid => ElementState::INVALID,
            Self::Link => ElementState::UNVISITED,
            Self::Modal => ElementState::MODAL,
            Self::MozMeterOptimum => ElementState::OPTIMUM,
            Self::MozMeterSubOptimum => ElementState::SUB_OPTIMUM,
            Self::MozMeterSubSubOptimum => ElementState::SUB_SUB_OPTIMUM,
            Self::Open => ElementState::OPEN,
            Self::Optional => ElementState::OPTIONAL_,
            Self::OutOfRange => ElementState::OUTOFRANGE,
            Self::PlaceholderShown => ElementState::PLACEHOLDER_SHOWN,
            Self::PopoverOpen => ElementState::POPOVER_OPEN,
            Self::ReadOnly => ElementState::READONLY,
            Self::ReadWrite => ElementState::READWRITE,
            Self::Required => ElementState::REQUIRED,
            Self::Target => ElementState::URLTARGET,
            Self::UserInvalid => ElementState::USER_INVALID,
            Self::UserValid => ElementState::USER_VALID,
            Self::Valid => ElementState::VALID,
            Self::Visited => ElementState::VISITED,
            // VIPER-PATCH(servo-media-pseudos): Gecko's bits; `:playing`
            // matches without `PAUSED` (`element_wrapper.rs`), and
            // `:volume-locked` has none.
            Self::Buffering => ElementState::BUFFERING,
            Self::Muted => ElementState::MUTED,
            Self::Paused | Self::Playing => ElementState::PAUSED,
            Self::Seeking => ElementState::SEEKING,
            Self::Stalled => ElementState::STALLED,
            Self::VolumeLocked => ElementState::empty(),
            Self::CustomState(_) | Self::Lang(_) | Self::ServoNonZeroBorder => {
                ElementState::empty()
            },
            // VIPER-PATCH(chrome-dom-api-pseudos): no element state.
            Self::Dir(_) | Self::Unmatched(_) => ElementState::empty(),
        }
    }

    /// Get the document state flag associated with a pseudo-class, if any.
    pub fn document_state_flag(&self) -> DocumentState {
        DocumentState::empty()
    }

    /// Returns true if the given pseudoclass should trigger style sharing cache revalidation.
    pub fn needs_cache_revalidation(&self) -> bool {
        self.state_flag().is_empty()
    }
}

/// The abstract struct we implement the selector parser implementation on top
/// of.
#[derive(Clone, Debug, MallocSizeOf, PartialEq)]
pub struct SelectorImpl;

/// A set of extra data to carry along with the matching context, either for
/// selector-matching or invalidation.
#[derive(Debug, Default)]
pub struct ExtraMatchingData<'a> {
    /// The invalidation data to invalidate doc-state pseudo-classes correctly.
    pub invalidation_data: InvalidationMatchingData,

    /// The invalidation bits from matching container queries. These are here
    /// just for convenience mostly.
    pub cascade_input_flags: ComputedValueFlags,

    /// The style of the originating element in order to evaluate @container
    /// size queries affecting pseudo-elements.
    pub originating_element_style: Option<&'a ComputedValues>,
}

impl ::selectors::SelectorImpl for SelectorImpl {
    type PseudoElement = PseudoElement;
    type NonTSPseudoClass = NonTSPseudoClass;

    type ExtraMatchingData<'a> = ExtraMatchingData<'a>;
    type AttrValue = AtomString;
    type Identifier = AtomIdent;
    type LocalName = LocalName;
    type NamespacePrefix = Prefix;
    type NamespaceUrl = Namespace;
    type BorrowedLocalName = web_atoms::LocalName;
    type BorrowedNamespaceUrl = web_atoms::Namespace;

    // VIPER-PATCH(bloom-attr-hashes-last): the style bloom filter holds every
    // ancestor's attribute names but `class`, `id` and `style`
    // (`bloom::each_relevant_element_hash`), so a selector with an
    // attribute in an ancestor compound can fast-reject on its name, as the
    // other build's selectors do; the names take only the slots the other
    // kinds leave (`AncestorHashes::new`).
    fn should_collect_attr_hash(name: &LocalName) -> bool {
        !crate::bloom::is_attr_name_excluded_from_filter(name)
    }
}

// VIPER-PATCH(selector-names-hook): an embedder's answer about a name.
impl<'a> SelectorParser<'a> {
    /// What `ask` answers about the pseudo-class or pseudo-element `name`,
    /// unless `names` refuses it in this sheet, which is not a user-agent
    /// sheet: then the error of an unknown name.
    fn embedder_name<T>(
        &self,
        names: &'static dyn SelectorNames,
        name: &str,
        ask: impl FnOnce(&'static dyn SelectorNames) -> Option<Result<T, ParseError>>,
    ) -> Option<Result<T, ParseError>> {
        if !self.in_user_agent_stylesheet() && names.refuses(name) {
            return Some(Err(ParseError::custom(
                SelectorParseErrorKind::UnexpectedIdent,
            )));
        }
        ask(names)
    }
}

impl<'a, 'i> ::selectors::Parser<'i> for SelectorParser<'a> {
    type Impl = SelectorImpl;
    type Error = StyleParseErrorKind;

    #[inline]
    fn parse_nth_child_of(&self) -> bool {
        crate::pref!("layout.css.nth-child-of.enabled")
    }

    #[inline]
    fn parse_is_and_where(&self) -> bool {
        true
    }

    #[inline]
    fn parse_has(&self) -> bool {
        crate::pref!("layout.css.has-selector.enabled")
    }

    #[inline]
    fn parse_parent_selector(&self) -> bool {
        true
    }

    #[inline]
    fn parse_part(&self) -> bool {
        true
    }

    /// VIPER-PATCH(stylesheet-parse-options): the parse options decide
    /// whether the `s` attribute flag parses (Selectors 4 section 6.3;
    /// default yes, as upstream). The hook is `selectors-attr-flag-hook`'s.
    /// <https://drafts.csswg.org/selectors-4/#attribute-case>
    #[inline]
    fn parse_case_sensitive_attribute_flag(&self) -> bool {
        self.parse_options.attribute_s_flag
    }

    #[inline]
    fn allow_forgiving_selectors(&self) -> bool {
        !self.for_supports_rule
    }

    fn parse_non_ts_pseudo_class(
        &self,
        name: CowRcStr<'i>,
    ) -> Result<NonTSPseudoClass, ParseError> {
        // VIPER-PATCH(selector-names-hook): the embedder's names first.
        if let Some(names) = self.parse_options.selector_names {
            if let Some(owned) =
                self.embedder_name(names, &name, |n| n.pseudo_class(self, &name, None))
            {
                return owned;
            }
        }
        let pseudo_class = match_ignore_ascii_case! { &name,
            "active" => NonTSPseudoClass::Active,
            "any-link" => NonTSPseudoClass::AnyLink,
            "autofill" => NonTSPseudoClass::Autofill,
            "checked" => NonTSPseudoClass::Checked,
            "default" => NonTSPseudoClass::Default,
            "defined" => NonTSPseudoClass::Defined,
            "disabled" => NonTSPseudoClass::Disabled,
            "enabled" => NonTSPseudoClass::Enabled,
            "focus" => NonTSPseudoClass::Focus,
            "focus-visible" => NonTSPseudoClass::FocusVisible,
            "focus-within" => NonTSPseudoClass::FocusWithin,
            "fullscreen" => NonTSPseudoClass::Fullscreen,
            "hover" => NonTSPseudoClass::Hover,
            "indeterminate" => NonTSPseudoClass::Indeterminate,
            "invalid" => NonTSPseudoClass::Invalid,
            "link" => NonTSPseudoClass::Link,
            "modal" => NonTSPseudoClass::Modal,
            "open" => NonTSPseudoClass::Open,
            "optional" => NonTSPseudoClass::Optional,
            "out-of-range" => NonTSPseudoClass::OutOfRange,
            "placeholder-shown" => NonTSPseudoClass::PlaceholderShown,
            "popover-open" => NonTSPseudoClass::PopoverOpen,
            "read-only" => NonTSPseudoClass::ReadOnly,
            "read-write" => NonTSPseudoClass::ReadWrite,
            "required" => NonTSPseudoClass::Required,
            "target" => NonTSPseudoClass::Target,
            "user-invalid" => NonTSPseudoClass::UserInvalid,
            "user-valid" => NonTSPseudoClass::UserValid,
            "valid" => NonTSPseudoClass::Valid,
            "visited" => NonTSPseudoClass::Visited,
            // VIPER-PATCH(servo-media-pseudos): the media state names.
            "buffering" => NonTSPseudoClass::Buffering,
            "muted" => NonTSPseudoClass::Muted,
            "paused" => NonTSPseudoClass::Paused,
            "playing" => NonTSPseudoClass::Playing,
            "seeking" => NonTSPseudoClass::Seeking,
            "stalled" => NonTSPseudoClass::Stalled,
            "volume-locked" => NonTSPseudoClass::VolumeLocked,
            "-moz-meter-optimum" => NonTSPseudoClass::MozMeterOptimum,
            "-moz-meter-sub-optimum" => NonTSPseudoClass::MozMeterSubOptimum,
            "-moz-meter-sub-sub-optimum" => NonTSPseudoClass::MozMeterSubSubOptimum,
            "-servo-nonzero-border" => {
                if !self.in_user_agent_stylesheet() {
                    return Err(ParseError::custom(
                        SelectorParseErrorKind::UnexpectedIdent
                    ))
                }
                NonTSPseudoClass::ServoNonZeroBorder
            },
            _ => return Err(ParseError::custom(SelectorParseErrorKind::UnexpectedIdent)),
        };

        Ok(pseudo_class)
    }

    fn parse_non_ts_functional_pseudo_class(
        &self,
        name: CowRcStr<'i>,
        parser: &mut CssParser<'i>,
        after_part: bool,
    ) -> Result<NonTSPseudoClass, ParseError> {
        // VIPER-PATCH(selector-names-hook): the embedder's names first.
        if let Some(names) = self.parse_options.selector_names {
            let owned =
                self.embedder_name(names, &name, |n| n.pseudo_class(self, &name, Some(parser)));
            if let Some(owned) = owned {
                return owned;
            }
        }
        let pseudo_class = match_ignore_ascii_case! { &name,
            "lang" if !after_part => {
                NonTSPseudoClass::Lang(parser.expect_ident_or_string()?.as_ref().into())
            },
            "state" => {
                let result = AtomIdent::from(parser.expect_ident()?.as_ref());
                NonTSPseudoClass::CustomState(CustomState(result))
            },
            _ => return Err(ParseError::custom(SelectorParseErrorKind::UnexpectedIdent)),
        };

        Ok(pseudo_class)
    }

    fn parse_pseudo_element(&self, name: CowRcStr<'i>) -> Result<PseudoElement, ParseError> {
        use self::PseudoElement::*;
        // VIPER-PATCH(selector-names-hook): the embedder's names first.
        if let Some(names) = self.parse_options.selector_names {
            if let Some(owned) =
                self.embedder_name(names, &name, |n| n.pseudo_element(self, &name, None))
            {
                return owned;
            }
        }
        let pseudo_element = match_ignore_ascii_case! { &name,
            "before" => Before,
            "after" => After,
            "backdrop" => Backdrop,
            "selection" => Selection,
            "file-selector-button" => FileSelectorButton,
            "first-letter" => FirstLetter,
            // VIPER-PATCH(servo-first-line): Chrome parses `::first-line`
            // and the CSS 2 `:first-line`, which reaches here too.
            "first-line" => FirstLine,
            "marker" => Marker,
            "details-content" => DetailsContent,
            "color-swatch" => ColorSwatch,
            "placeholder" => Placeholder,
            "-servo-text-control-inner-container" => {
                if !self.in_user_agent_stylesheet() {
                    return Err(ParseError::custom(SelectorParseErrorKind::UnexpectedIdent))
                }
                ServoTextControlInnerContainer
            },
            "-servo-text-control-inner-editor" => {
                if !self.in_user_agent_stylesheet() {
                    return Err(ParseError::custom(SelectorParseErrorKind::UnexpectedIdent))
                }
                ServoTextControlInnerEditor
            },
            "slider-fill" => SliderFill,
            "slider-thumb" => SliderThumb,
            "slider-track" => SliderTrack,
            "-moz-progress-bar" => MozProgressBar,
            "-servo-anonymous-box" => {
                if !self.in_user_agent_stylesheet() {
                    return Err(ParseError::custom(SelectorParseErrorKind::UnexpectedIdent))
                }
                ServoAnonymousBox
            },
            "-servo-anonymous-table" => {
                if !self.in_user_agent_stylesheet() {
                    return Err(ParseError::custom(SelectorParseErrorKind::UnexpectedIdent))
                }
                ServoAnonymousTable
            },
            "-servo-anonymous-table-row" => {
                if !self.in_user_agent_stylesheet() {
                    return Err(ParseError::custom(SelectorParseErrorKind::UnexpectedIdent))
                }
                ServoAnonymousTableRow
            },
            "-servo-anonymous-table-cell" => {
                if !self.in_user_agent_stylesheet() {
                    return Err(ParseError::custom(SelectorParseErrorKind::UnexpectedIdent))
                }
                ServoAnonymousTableCell
            },
            "-servo-table-grid" => {
                if !self.in_user_agent_stylesheet() {
                    return Err(ParseError::custom(SelectorParseErrorKind::UnexpectedIdent))
                }
                ServoTableGrid
            },
            "-servo-table-wrapper" => {
                if !self.in_user_agent_stylesheet() {
                    return Err(ParseError::custom(SelectorParseErrorKind::UnexpectedIdent))
                }
                ServoTableWrapper
            },
            _ => return Err(ParseError::custom(SelectorParseErrorKind::UnexpectedIdent))

        };

        Ok(pseudo_element)
    }

    // VIPER-PATCH(selector-names-hook): an embedder's functional
    // pseudo-elements; servo has none, so without a hook upstream's error.
    fn parse_functional_pseudo_element(
        &self,
        name: CowRcStr<'i>,
        arguments: &mut CssParser<'i>,
    ) -> Result<PseudoElement, ParseError> {
        let owned = self.parse_options.selector_names.and_then(|names| {
            self.embedder_name(names, &name, |n| {
                n.pseudo_element(self, &name, Some(arguments))
            })
        });
        owned.unwrap_or_else(|| {
            Err(ParseError::custom(
                SelectorParseErrorKind::UnsupportedPseudoClassOrElement,
            ))
        })
    }

    // VIPER-PATCH(selector-names-hook): the embedder's aliases of `:is()`
    // over compound selectors; without a hook none, as upstream.
    fn parse_compound_is_alias(&self, name: &str) -> bool {
        self.parse_options
            .selector_names
            .is_some_and(|names| names.compound_is_alias(name))
    }

    // VIPER-PATCH(selector-names-hook): the embedder's answer, and without
    // a hook or an answer upstream's rule: a user-action pseudo-class after
    // a pseudo-element that accepts state pseudo-classes (servo's are in
    // no pseudo-element tree), and CSS's rule after an element-backed one.
    fn valid_after_pseudo_element(
        &self,
        pseudo_element: &PseudoElement,
        simple: &selectors::parser::Component<SelectorImpl>,
    ) -> bool {
        let answer = self
            .parse_options
            .selector_names
            .and_then(|names| names.valid_after(pseudo_element, simple));
        answer.unwrap_or_else(|| {
            use selectors::parser::{NonTSPseudoClass as _, PseudoElement as _};
            // VIPER-PATCH(selectors-element-backed-after): CSS's rule after an
            // element-backed pseudo-element when the names do not answer.
            if pseudo_element.parses_as_element_backed() {
                return selectors::parser::valid_after_element_backed(simple);
            }
            matches!(simple, selectors::parser::Component::NonTSPseudoClass(class)
            if pseudo_element.accepts_state_pseudo_classes() && class.is_user_action_state())
        })
    }

    fn default_namespace(&self) -> Option<Namespace> {
        self.namespaces.default.as_ref().map(|ns| ns.clone())
    }

    fn namespace_for_prefix(&self, prefix: &Prefix) -> Option<Namespace> {
        self.namespaces.prefixes.get(prefix).cloned()
    }

    fn parse_host(&self) -> bool {
        true
    }

    // VIPER-PATCH(selectors-host-context): servo builds parse it.
    fn parse_host_context(&self) -> bool {
        true
    }

    fn parse_slotted(&self) -> bool {
        true
    }
}

impl SelectorImpl {
    /// A helper to traverse each eagerly cascaded pseudo-element, executing
    /// `fun` on it.
    #[inline]
    pub fn each_eagerly_cascaded_pseudo_element<F>(mut fun: F)
    where
        F: FnMut(PseudoElement),
    {
        for i in 0..EAGER_PSEUDO_COUNT {
            fun(PseudoElement::from_eager_index(i));
        }
    }
}

/// A map from elements to snapshots for the Servo style back-end.
#[derive(Debug)]
pub struct SnapshotMap(FxHashMap<OpaqueNode, ServoElementSnapshot>);

impl SnapshotMap {
    /// Create a new empty `SnapshotMap`.
    pub fn new() -> Self {
        SnapshotMap(FxHashMap::default())
    }

    /// Get a snapshot given an element.
    pub fn get<T: TElement>(&self, el: &T) -> Option<&ServoElementSnapshot> {
        self.0.get(&el.as_node().opaque())
    }
}

impl Deref for SnapshotMap {
    type Target = FxHashMap<OpaqueNode, ServoElementSnapshot>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for SnapshotMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// Servo's version of an element snapshot.
#[derive(Debug, Default, MallocSizeOf)]
pub struct ServoElementSnapshot {
    /// The stored state of the element.
    pub state: Option<ElementState>,
    /// The set of stored attributes and its values.
    pub attrs: Option<Vec<(AttrIdentifier, AttrValue)>>,
    /// The set of changed attributes and its values.
    pub changed_attrs: Vec<LocalName>,
    /// Whether the class attribute changed or not.
    pub class_changed: bool,
    /// Whether the id attribute changed or not.
    pub id_changed: bool,
    /// Whether other attributes other than id or class changed or not.
    pub other_attributes_changed: bool,
}

impl ServoElementSnapshot {
    /// Create an empty element snapshot.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns whether the id attribute changed or not.
    pub fn id_changed(&self) -> bool {
        self.id_changed
    }

    /// Returns whether the class attribute changed or not.
    pub fn class_changed(&self) -> bool {
        self.class_changed
    }

    /// Returns whether other attributes other than id or class changed or not.
    pub fn other_attr_changed(&self) -> bool {
        self.other_attributes_changed
    }

    fn get_attr(&self, namespace: &Namespace, name: &LocalName) -> Option<&AttrValue> {
        self.attrs
            .as_ref()
            .unwrap()
            .iter()
            .find(|&&(ref ident, _)| ident.local_name == *name && ident.namespace == *namespace)
            .map(|&(_, ref v)| v)
    }

    /// Executes the callback once for each attribute that changed.
    #[inline]
    pub fn each_attr_changed<F>(&self, mut callback: F)
    where
        F: FnMut(&LocalName),
    {
        for name in &self.changed_attrs {
            callback(name)
        }
    }

    fn any_attr_ignore_ns<F>(&self, name: &LocalName, mut f: F) -> bool
    where
        F: FnMut(&AttrValue) -> bool,
    {
        self.attrs
            .as_ref()
            .unwrap()
            .iter()
            .any(|&(ref ident, ref v)| ident.local_name == *name && f(v))
    }
}

impl ElementSnapshot for ServoElementSnapshot {
    fn state(&self) -> Option<ElementState> {
        self.state.clone()
    }

    fn has_attrs(&self) -> bool {
        self.attrs.is_some()
    }

    fn id_attr(&self) -> Option<&Atom> {
        self.get_attr(&ns!(), &local_name!("id"))
            .map(|v| v.as_atom())
    }

    fn is_part(&self, part_name: &AtomIdent) -> bool {
        self.get_attr(&ns!(), &local_name!("part"))
            .is_some_and(|v| {
                v.as_tokens()
                    .iter()
                    .any(|atom| CaseSensitivity::CaseSensitive.eq_atom(atom, part_name))
            })
    }

    fn imported_part(&self, _: &AtomIdent) -> Option<AtomIdent> {
        None
    }

    fn has_class(&self, name: &AtomIdent, case_sensitivity: CaseSensitivity) -> bool {
        self.get_attr(&ns!(), &local_name!("class"))
            .map_or(false, |v| {
                v.as_tokens()
                    .iter()
                    .any(|atom| case_sensitivity.eq_atom(atom, name))
            })
    }

    fn each_class<F>(&self, mut callback: F)
    where
        F: FnMut(&AtomIdent),
    {
        if let Some(v) = self.get_attr(&ns!(), &local_name!("class")) {
            for class in v.as_tokens() {
                callback(AtomIdent::cast(class));
            }
        }
    }

    fn lang_attr(&self) -> Option<SelectorAttrValue> {
        self.get_attr(&ns!(xml), &local_name!("lang"))
            .or_else(|| self.get_attr(&ns!(), &local_name!("lang")))
            .map(|v| SelectorAttrValue::from(v as &str))
    }

    /// Returns true if the snapshot has stored state for custom states
    #[inline]
    fn has_custom_states(&self) -> bool {
        false
    }

    /// Returns true if the snapshot has a given CustomState
    #[inline]
    fn has_custom_state(&self, _state: &AtomIdent) -> bool {
        false
    }

    #[inline]
    fn each_custom_state<F>(&self, mut _callback: F)
    where
        F: FnMut(&AtomIdent),
    {
    }
}

impl ServoElementSnapshot {
    /// selectors::Element::attr_matches
    pub fn attr_matches(
        &self,
        ns: &NamespaceConstraint<&Namespace>,
        local_name: &LocalName,
        operation: &AttrSelectorOperation<&AtomString>,
    ) -> bool {
        match *ns {
            NamespaceConstraint::Specific(ref ns) => self
                .get_attr(ns, local_name)
                .map_or(false, |value| value.eval_selector(operation)),
            NamespaceConstraint::Any => {
                self.any_attr_ignore_ns(local_name, |value| value.eval_selector(operation))
            },
        }
    }
}

/// Returns whether the language is matched, as defined by
/// [RFC 4647](https://tools.ietf.org/html/rfc4647#section-3.3.2).
pub fn extended_filtering(tag: &str, range: &str) -> bool {
    range.split(',').any(|lang_range| {
        // step 1
        let mut range_subtags = lang_range.split('\x2d');
        let mut tag_subtags = tag.split('\x2d');

        // step 2
        // Note: [Level-4 spec](https://drafts.csswg.org/selectors/#lang-pseudo) check for wild card
        if let (Some(range_subtag), Some(tag_subtag)) = (range_subtags.next(), tag_subtags.next()) {
            if !(range_subtag.eq_ignore_ascii_case(tag_subtag)
                || range_subtag.eq_ignore_ascii_case("*"))
            {
                return false;
            }
        }

        let mut current_tag_subtag = tag_subtags.next();

        // step 3
        for range_subtag in range_subtags {
            // step 3a
            if range_subtag == "*" {
                continue;
            }
            match current_tag_subtag.clone() {
                Some(tag_subtag) => {
                    // step 3c
                    if range_subtag.eq_ignore_ascii_case(tag_subtag) {
                        current_tag_subtag = tag_subtags.next();
                        continue;
                    }
                    // step 3d
                    if tag_subtag.len() == 1 {
                        return false;
                    }
                    // else step 3e - continue with loop
                    current_tag_subtag = tag_subtags.next();
                    if current_tag_subtag.is_none() {
                        return false;
                    }
                },
                // step 3b
                None => {
                    return false;
                },
            }
        }
        // step 4
        true
    })
}

// VIPER-PATCH(chrome-dom-api-pseudos): the DOM-API variants' tests.
#[cfg(test)]
mod chrome_dom_api_pseudos_tests {
    // VIPER-PATCH(selector-names-hook): no kinds.
    use super::{NonTSPseudoClass, PseudoElement, SelectorParser, PSEUDO_COUNT};
    use crate::stylesheets::UrlExtraData;
    use cssparser::ToCss;
    use selectors::parser::PseudoElement as _;

    fn parses(selectors: &str) -> bool {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        SelectorParser::parse_author_origin_no_namespace(selectors, &url).is_ok()
    }

    #[test]
    fn chrome_dom_api_pseudos_serialize_with_no_state() {
        let dir = NonTSPseudoClass::Dir("RTL".into());
        assert_eq!(dir.to_css_string(), ":dir(RTL)");
        let unmatched = NonTSPseudoClass::Unmatched(":host-context(div)".into());
        assert_eq!(unmatched.to_css_string(), ":host-context(div)");
        assert!(dir.state_flag().is_empty() && unmatched.state_flag().is_empty());
        // VIPER-PATCH(selector-names-hook): one for every name.
        for name in ["-webkit-scrollbar", "cue", "cue()"] {
            let unmatched = PseudoElement::Unmatched(name.into());
            assert_eq!(unmatched.to_css_string(), "::-internal-unmatched");
            assert!(unmatched.is_lazy());
            assert!(unmatched.accepts_state_pseudo_classes());
            assert_eq!(unmatched.index(), PSEUDO_COUNT - 1);
        }
        assert!(!PseudoElement::Before.accepts_state_pseudo_classes());
    }

    // VIPER-PATCH(selector-names-hook): the indices without `as usize`
    // keep the eager ones first and every one distinct.
    #[test]
    fn selector_names_hook_indices_stay_distinct() {
        use super::EAGER_PSEUDO_COUNT;
        for i in 0..EAGER_PSEUDO_COUNT {
            assert_eq!(PseudoElement::from_eager_index(i).eager_index(), i);
        }
        use PseudoElement::*;
        let all = [
            After,
            Before,
            FirstLetter,
            FirstLine,
            Selection,
            Backdrop,
            DetailsContent,
            Marker,
            ColorSwatch,
            FileSelectorButton,
            Placeholder,
            SliderFill,
            SliderThumb,
            SliderTrack,
            MozProgressBar,
            ServoTextControlInnerContainer,
            ServoTextControlInnerEditor,
            ServoAnonymousBox,
            ServoAnonymousTable,
            ServoAnonymousTableCell,
            ServoAnonymousTableRow,
            ServoTableGrid,
            ServoTableWrapper,
            // VIPER-PATCH(servo-standard-pseudo-elements): the standard ones.
            TargetText,
            SpellingError,
            GrammarError,
            SearchText,
            Highlight("a".into()),
            ScrollMarker,
            ScrollMarkerGroup,
            ScrollButton("*".into()),
            Column,
            ViewTransition,
            Picker("select".into()),
            PickerIcon,
            Checkmark,
            // VIPER-PATCH(registered-pseudo-elements): a registered name.
            Registered("-x-part".into()),
            // VIPER-PATCH(selector-names-hook): a name.
            Unmatched("column".into()),
        ];
        let indices: Vec<usize> = all.iter().map(PseudoElement::index).collect();
        assert_eq!(indices, (0..PSEUDO_COUNT).collect::<Vec<_>>());
    }

    // VIPER-PATCH(selector-names-hook): only an embedder's names build the
    // variants (its tests are in `stylesheets/parse_options.rs`), so
    // without a hook servo's parser refuses them, as upstream does; the
    // pseudo-element's serialization stays a name no sheet can use.
    #[test]
    fn chrome_dom_api_pseudos_internal_name_stays_unparsed() {
        assert!(!parses("::-internal-unmatched"));
        assert!(!parses(":dir(ltr)") && !parses("::-webkit-scrollbar"));
        assert!(!parses(":-webkit-any(p)") && !parses("::cue(b)"));
        assert!(parses(":lang(\"en\")") && parses("::slider-thumb"));
    }
}

// VIPER-PATCH(servo-media-pseudos): the media state pseudo-classes' tests.
#[cfg(test)]
mod servo_media_pseudos_tests {
    use super::{NonTSPseudoClass, SelectorParser};
    use crate::stylesheets::UrlExtraData;
    use cssparser::ToCss;
    use dom::ElementState;

    #[test]
    fn servo_media_pseudos_parse_serialize_and_flag() {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        let parsed = SelectorParser::parse_author_origin_no_namespace(
            "video:PLAYING, :Paused, :seeking, :buffering, :stalled, :muted, :volume-locked",
            &url,
        )
        .unwrap();
        let written: Vec<String> = parsed.slice().iter().map(|s| s.to_css_string()).collect();
        let names = [
            "video:playing", ":paused", ":seeking", ":buffering", ":stalled", ":muted",
            ":volume-locked",
        ];
        assert_eq!(written, names);
        use NonTSPseudoClass::*;
        let flags = [
            (Playing, ElementState::PAUSED),
            (Paused, ElementState::PAUSED),
            (Seeking, ElementState::SEEKING),
            (Buffering, ElementState::BUFFERING),
            (Stalled, ElementState::STALLED),
            (Muted, ElementState::MUTED),
            (VolumeLocked, ElementState::empty()),
        ];
        for (class, flag) in flags {
            assert_eq!(class.state_flag(), flag, "{}", class.to_css_string());
        }
        assert!(VolumeLocked.needs_cache_revalidation() && !Playing.needs_cache_revalidation());
    }
}

// VIPER-PATCH(servo-first-line): the pseudo-element's tests.
#[cfg(test)]
mod servo_first_line_tests {
    use super::{PseudoElement, SelectorImpl, SelectorParser, EAGER_PSEUDO_COUNT};
    use crate::properties::{LonghandId, PropertyFlags};
    use crate::stylesheets::UrlExtraData;
    use cssparser::ToCss;

    fn parses(selectors: &str) -> bool {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        SelectorParser::parse_author_origin_no_namespace(selectors, &url).is_ok()
    }

    #[test]
    fn servo_first_line_parses_serializes_and_restricts() {
        for selectors in [
            "p::first-line",
            "p:first-line",
            "P::FIRST-LINE",
            "::first-line",
        ] {
            assert!(parses(selectors), "{selectors}");
        }
        assert!(!parses("p::first-line::before"));
        let line = PseudoElement::FirstLine;
        assert_eq!(line.to_css_string(), "::first-line");
        assert!(line.is_first_line() && line.is_eager());
        assert!(!PseudoElement::FirstLetter.is_first_line());
        assert_eq!(EAGER_PSEUDO_COUNT, 4);
        assert_eq!(PseudoElement::from_eager_index(line.eager_index()), line);
        let mut eager = Vec::new();
        SelectorImpl::each_eagerly_cascaded_pseudo_element(|p| eager.push(p));
        assert_eq!(eager.last(), Some(&line));
        let restriction = line.property_restriction().map(|f| f.bits());
        assert_eq!(
            restriction,
            Some(PropertyFlags::APPLIES_TO_FIRST_LINE.bits())
        );
        let applies = |id: LonghandId| id.flags().contains(PropertyFlags::APPLIES_TO_FIRST_LINE);
        assert!(applies(LonghandId::Color) && applies(LonghandId::Visibility));
        assert!(!applies(LonghandId::MarginTop) && !applies(LonghandId::Display));
    }
}

// VIPER-PATCH(lazy-selection): its tests.
#[cfg(test)]
mod lazy_selection_tests {
    use super::{PseudoElement, SelectorImpl, EAGER_PSEUDO_COUNT};

    #[test]
    fn lazy_selection_is_none_of_the_eager_ones() {
        let selection = PseudoElement::Selection;
        assert!(selection.is_lazy() && !selection.is_eager());
        assert_eq!(selection.index(), EAGER_PSEUDO_COUNT);
        let mut eager = Vec::new();
        SelectorImpl::each_eagerly_cascaded_pseudo_element(|p| eager.push(p));
        assert_eq!(
            eager,
            [
                PseudoElement::After,
                PseudoElement::Before,
                PseudoElement::FirstLetter,
                PseudoElement::FirstLine
            ]
        );
    }
}

// VIPER-PATCH(servo-standard-pseudo-elements): the variants' tests.
#[cfg(test)]
mod servo_standard_pseudo_elements_tests {
    use super::{PseudoElement, SelectorParser};
    use crate::selector_parser::PerPseudoElementMap;
    use crate::stylesheets::UrlExtraData;
    use cssparser::ToCss;
    use selectors::parser::PseudoElement as _;

    fn parses(selectors: &str) -> bool {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        SelectorParser::parse_author_origin_no_namespace(selectors, &url).is_ok()
    }

    fn standard() -> Vec<(PseudoElement, &'static str)> {
        use PseudoElement::*;
        vec![
            (TargetText, "::target-text"),
            (SpellingError, "::spelling-error"),
            (GrammarError, "::grammar-error"),
            (SearchText, "::search-text"),
            (Highlight("--h\\.1".into()), "::highlight(--h\\.1)"),
            (ScrollMarker, "::scroll-marker"),
            (ScrollMarkerGroup, "::scroll-marker-group"),
            (
                ScrollButton("inline-start".into()),
                "::scroll-button(inline-start)",
            ),
            (Column, "::column"),
            (ViewTransition, "::view-transition"),
            (Picker("select".into()), "::picker(select)"),
            (PickerIcon, "::picker-icon"),
            (Checkmark, "::checkmark"),
        ]
    }

    #[test]
    fn servo_standard_pseudo_elements_serialize_and_cascade_lazily() {
        for (pseudo, css) in standard() {
            assert_eq!(pseudo.to_css_string(), css);
            assert!(pseudo.is_servo_standard() && pseudo.is_lazy(), "{css}");
            assert!(pseudo.accepts_state_pseudo_classes(), "{css}");
            assert!(!pseudo.is_element_backed() && pseudo.property_restriction().is_none());
            assert_eq!(pseudo.has_argument(), css.ends_with(')'), "{css}");
            assert_eq!(pseudo.is_highlight(), css.starts_with("::highlight("));
            assert_eq!(pseudo.is_target_text(), css == "::target-text");
        }
        assert!(PseudoElement::Selection.is_lazy_painted_highlight_pseudo());
        assert!(PseudoElement::TargetText.is_lazy_painted_highlight_pseudo());
        assert!(PseudoElement::Highlight("h".into()).is_lazy_painted_highlight_pseudo());
        assert!(!PseudoElement::SpellingError.is_lazy_painted_highlight_pseudo());
        assert!(!PseudoElement::Unmatched("column".into()).is_servo_standard());
        assert!(!PseudoElement::Marker.is_servo_standard());
    }

    /// Each has a rule bucket of its own, apart from `Unmatched`'s; a
    /// functional one's bucket is shared by its arguments.
    #[test]
    fn servo_standard_pseudo_elements_have_their_own_buckets() {
        let mut map = PerPseudoElementMap::<String>::default();
        map.set(
            &PseudoElement::Unmatched("target-text".into()),
            "unmatched".into(),
        );
        for (pseudo, css) in standard() {
            map.set(&pseudo, css.into());
        }
        for (pseudo, css) in standard() {
            assert_eq!(map.get(&pseudo).map(String::as_str), Some(css));
        }
        let unmatched = PseudoElement::Unmatched("column".into());
        assert_eq!(map.get(&unmatched).map(String::as_str), Some("unmatched"));
        let other = PseudoElement::Highlight("other".into());
        assert_eq!(
            map.get(&other).map(String::as_str),
            Some("::highlight(--h\\.1)")
        );
        assert_eq!(map.iter().count(), 14);
    }

    /// Servo's own parser does not build them: without an embedder's names
    /// it refuses them, as upstream does.
    #[test]
    fn servo_standard_pseudo_elements_stay_unparsed_without_names() {
        for (_, css) in standard() {
            assert!(!parses(&format!("p{css}")), "{css}");
        }
    }
}

// VIPER-PATCH(registered-pseudo-elements): the variant's tests.
#[cfg(test)]
mod registered_pseudo_elements_tests {
    use super::{NonTSPseudoClass, PseudoElement, SelectorImpl, SelectorParser, PSEUDO_COUNT};
    use crate::selector_parser::PerPseudoElementMap;
    use crate::stylesheets::{Namespaces, Origin, ParseOptions, SelectorNames, UrlExtraData};
    use cssparser::{Parser, ToCss};
    use selectors::parser::{Component, ParseRelative, PseudoElement as _, SelectorList};
    use style_traits::ParseError;

    /// Registers every pseudo-element name starting with `-x-`, a
    /// functional one with an identifier argument.
    struct Registers;

    impl SelectorNames for Registers {
        fn pseudo_class<'i>(
            &self,
            _: &SelectorParser<'_>,
            _: &str,
            _: Option<&mut Parser<'i>>,
        ) -> Option<Result<NonTSPseudoClass, ParseError>> {
            None
        }

        fn pseudo_element<'i>(
            &self,
            _: &SelectorParser<'_>,
            name: &str,
            args: Option<&mut Parser<'i>>,
        ) -> Option<Result<PseudoElement, ParseError>> {
            if !name.to_ascii_lowercase().starts_with("-x-") {
                return None;
            }
            Some(match args {
                None => Ok(PseudoElement::registered(name, None)),
                Some(args) => args
                    .expect_ident()
                    .map(|arg| PseudoElement::registered(name, Some(&**arg)))
                    .map_err(ParseError::from),
            })
        }

        fn refuses(&self, _: &str) -> bool {
            false
        }

        fn valid_after(&self, _: &PseudoElement, _: &Component<SelectorImpl>) -> Option<bool> {
            None
        }
    }

    static REGISTERS: Registers = Registers;

    /// The serialization of `selectors` in an author sheet whose hook is
    /// `Registers`.
    fn parse(selectors: &str) -> Option<String> {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        let mut parse_options = ParseOptions::default();
        parse_options.selector_names = Some(&REGISTERS);
        let parser = SelectorParser {
            stylesheet_origin: Origin::Author,
            namespaces: &Namespaces::default(),
            url_data: &url,
            for_supports_rule: false,
            parse_options,
        };
        let list = SelectorList::parse(&parser, &mut Parser::new(selectors), ParseRelative::No);
        list.ok().map(|list| list.to_css_string())
    }

    #[test]
    fn registered_pseudo_elements_parse_serialize_and_cascade_lazily() {
        assert_eq!(parse("p::-X-Part").as_deref(), Some("p::-x-part"));
        assert_eq!(parse("::-x-part:hover").as_deref(), Some("::-x-part:hover"));
        assert_eq!(parse("p::-x-fn(A)").as_deref(), Some("p::-x-fn(A)"));
        assert_eq!(parse("p::-y-part"), None);
        let part = PseudoElement::registered("-X-Part", None);
        let functional = PseudoElement::registered("-x-fn", Some("a"));
        assert_eq!(part, PseudoElement::Registered("-x-part".into()));
        assert_eq!(part.to_css_string(), "::-x-part");
        assert_eq!(functional.to_css_string(), "::-x-fn(a)");
        for (pseudo, has_argument) in [(&part, false), (&functional, true)] {
            assert!(pseudo.is_lazy() && pseudo.accepts_state_pseudo_classes());
            assert!(!pseudo.is_element_backed() && !pseudo.is_servo_standard());
            assert!(pseudo.property_restriction().is_none());
            assert_eq!(pseudo.has_argument(), has_argument);
            assert_eq!(pseudo.index(), PSEUDO_COUNT - 2);
        }
        assert_eq!(part.registered_name(), Some("-x-part"));
        assert_eq!(functional.registered_name(), Some("-x-fn"));
        let unmatched = PseudoElement::Unmatched("-x-part".into());
        assert_eq!(unmatched.registered_name(), None);
    }

    /// The entry of the registered `name` with `arguments` in `map`.
    fn entry<'m>(
        map: &'m PerPseudoElementMap<&'static str>,
        name: &str,
        arguments: Option<&str>,
    ) -> Option<&'m str> {
        map.get(&PseudoElement::registered(name, arguments)).copied()
    }

    /// Each name has an entry of its own, apart from `Unmatched`'s; a
    /// functional one's entry is shared by its arguments.
    #[test]
    fn registered_pseudo_elements_have_their_own_buckets() {
        let mut map = PerPseudoElementMap::<&'static str>::default();
        map.set(&PseudoElement::Unmatched("-x-a".into()), "unmatched");
        map.set(&PseudoElement::registered("-x-a", None), "a");
        let b = PseudoElement::registered("-x-b", None);
        *map.get_or_insert_with(&b, || "b0") = "b";
        assert_eq!(*map.get_or_insert_with(&b, || "b1"), "b");
        map.set(&PseudoElement::registered("-x-fn", Some("one")), "fn");
        assert_eq!(entry(&map, "-x-a", None), Some("a"));
        assert_eq!(entry(&map, "-X-B", None), Some("b"));
        assert_eq!(entry(&map, "-x-fn", Some("two")), Some("fn"));
        assert_eq!(entry(&map, "-x-c", None), None);
        let unmatched = PseudoElement::Unmatched("-x-b".into());
        assert_eq!(map.get(&unmatched).copied(), Some("unmatched"));
        map.set(&PseudoElement::registered("-x-a", None), "a2");
        let all: Vec<_> = map.iter().copied().collect();
        assert_eq!(all, ["unmatched", "a2", "b", "fn"]);
        map.iter_mut().for_each(|value| *value = "x");
        assert_eq!(entry(&map, "-x-fn", None), Some("x"));
        map.clear();
        assert_eq!(map.iter().count(), 0);
        assert_eq!(entry(&map, "-x-a", None), None);
    }
}

// VIPER-PATCH(slotted-pseudo-elements)
#[cfg(test)]
mod slotted_pseudo_elements_tests {
    use super::{PseudoElement, SelectorParser};
    use selectors::parser::PseudoElement as _;

    /// The serialization of `selectors` in an author sheet, or `None` when
    /// they are invalid.
    fn parse(selectors: &str) -> Option<String> {
        use cssparser::ToCss;
        let url = crate::stylesheets::UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        let list = SelectorParser::parse_author_origin_no_namespace(selectors, &url);
        list.ok().map(|list| list.to_css_string())
    }

    #[test]
    fn a_tree_abiding_pseudo_element_follows_slotted() {
        for name in [
            "before",
            "after",
            "marker",
            "placeholder",
            "backdrop",
            "file-selector-button",
            "details-content",
            "slider-fill",
            "slider-thumb",
            "slider-track",
        ] {
            let selector = format!("::slotted(p)::{name}");
            assert_eq!(parse(&selector).as_deref(), Some(&*selector));
        }
    }

    #[test]
    fn no_other_pseudo_element_follows_slotted() {
        for after in [
            "::first-line",
            "::first-letter",
            "::selection",
            "::color-swatch",
            "::-moz-progress-bar",
            "::slotted(p)",
            "::before::slotted(p)",
            "::before::after",
            "::marker::before",
            "::before p",
            ":hover",
        ] {
            assert_eq!(parse(&format!("::slotted(p){after}")), None, "{after}");
        }
    }

    /// The variants only an embedder's names build.
    #[test]
    fn the_standard_variants_follow_their_specifications() {
        use PseudoElement::*;
        let argument = || Box::<str>::from("a");
        for allowed in [
            ScrollMarker,
            ScrollMarkerGroup,
            ScrollButton(argument()),
            ViewTransition,
            Picker(argument()),
            PickerIcon,
            Checkmark,
        ] {
            assert!(allowed.valid_after_slotted(), "{allowed:?}");
        }
        for refused in [
            TargetText,
            SpellingError,
            GrammarError,
            SearchText,
            Highlight(argument()),
            Column,
            Registered(argument()),
            Unmatched(argument()),
        ] {
            assert!(!refused.valid_after_slotted(), "{refused:?}");
        }
    }
}
