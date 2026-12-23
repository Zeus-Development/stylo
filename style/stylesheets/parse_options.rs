/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! VIPER-PATCH(stylesheet-parse-options): the options an embedder passes
//! when it parses a style sheet or a declaration block. Upstream has no
//! such carrier: what the parser accepts is fixed at build time or by
//! global preferences, so one process cannot parse two documents at two
//! CSS levels. `ParseOptions::default()` is upstream's behaviour.

use crate::derives::*;
// VIPER-PATCH(vertical-align-longhand): the longhands `declared_id` maps.
use crate::properties::LonghandId;
// VIPER-PATCH(selector-names-hook): the types the hook answers with.
use crate::selector_parser::{NonTSPseudoClass, PseudoElement, SelectorImpl, SelectorParser};
use cssparser::{Parser, Token};
use selectors::parser::Component;
use style_traits::ParseError;

/// Options for parsing a style sheet or a declaration block, carried by
/// [`ParserContext`](crate::parser::ParserContext) and read by the
/// parsers that need them (the selector parser for selectors).
///
/// The default is upstream's behaviour. New fields may be added, each
/// defaulting to upstream's behaviour, so construct a value with
/// `ParseOptions::default()` and set the fields to change.
// VIPER-PATCH(selector-names-hook): `Debug` and `PartialEq` by hand, as
// the hook is a trait object.
#[derive(Clone, Copy, MallocSizeOf)]
#[non_exhaustive]
pub struct ParseOptions {
    /// Whether an attribute selector accepts the `s` flag, which compares
    /// the attribute's value case-sensitively ([Selectors 4 section 6.3]).
    /// Default `true`, as the specification defines it. When `false`, a
    /// selector using the flag is invalid: a style rule whose selector
    /// list holds it is dropped, and a forgiving list (`:is()`, `:where()`)
    /// drops just that selector.
    ///
    /// [Selectors 4 section 6.3]: https://drafts.csswg.org/selectors-4/#attribute-case
    pub attribute_s_flag: bool,
    /// VIPER-PATCH(value-grammar-options): spellings outside the grammars
    /// that parse as a keyword the grammar accepts, in every origin:
    /// `(property, spelling, keyword)`. Before a declaration of `property`
    /// (its declared name, shorthand or longhand, compared ASCII
    /// case-insensitively; no expansion to sub-properties) is parsed, every
    /// whole identifier token of its value, at any nesting depth, that
    /// equals `spelling` ASCII case-insensitively is replaced by `keyword`.
    /// Default: none.
    #[ignore_malloc_size_of = "static data"]
    pub value_aliases: &'static [(&'static str, &'static str, &'static str)],
    /// VIPER-PATCH(value-grammar-options): values the grammars accept that
    /// are refused, in every origin: `(property, keyword or function)`. A
    /// declaration of `property` (as for `value_aliases`) whose value holds
    /// an identifier or a function name equal to the second item, ASCII
    /// case-insensitively, at any nesting depth, is invalid. Refusals are
    /// matched before aliases are applied. Default: none.
    #[ignore_malloc_size_of = "static data"]
    pub refused_values: &'static [(&'static str, &'static str)],
    /// VIPER-PATCH(value-grammar-options): values refused only where a
    /// supports condition is evaluated (`@supports` and `CSS.supports`, CSS
    /// Conditional 3 section 6.1: values without a usable level of support),
    /// matched as `refused_values` are; declarations still parse them.
    /// Default: none.
    #[ignore_malloc_size_of = "static data"]
    pub unsupported_values: &'static [(&'static str, &'static str)],
    /// VIPER-PATCH(selector-names-hook): the embedder's answers about the
    /// pseudo-class and pseudo-element names beyond servo's own, the names
    /// it refuses and what may follow a pseudo-element ([`SelectorNames`]).
    /// Default `None`: servo's parser keeps its built-in answers.
    #[ignore_malloc_size_of = "static data"]
    pub selector_names: Option<&'static dyn SelectorNames>,
    /// VIPER-PATCH(vertical-align-longhand): whether `vertical-align` is
    /// CSS 2.1's one property ([CSS 2.1 section 10.8.1]) instead of CSS
    /// Inline 3's shorthand of `alignment-baseline`, `baseline-shift` and
    /// `baseline-source` ([CSS Inline 3 section 4.2]). Default `false`, the
    /// shorthand. When `true`:
    /// - `vertical-align` takes CSS 2.1's grammar, one keyword or one
    ///   length or percentage, and still declares the box's
    ///   `alignment_baseline`, `baseline_shift` and `baseline_source`,
    ///   which then hold `vertical-align`'s value alone;
    /// - declarations of `alignment-baseline`, `baseline-shift` and
    ///   `baseline-source` declare the internal longhands
    ///   `-x-alignment-baseline`, `-x-baseline-shift` and
    ///   `-x-baseline-source` instead, so they cascade on their own; the
    ///   first takes SVG 1.1's initial value `auto` ([SVG 1.1 section
    ///   10.9.2]) with servo's alignment keywords (`baseline`,
    ///   `text-bottom`, `middle`, `text-top`). The box's `baseline_source`
    ///   is then always `auto`, so a layout reads `-x-baseline-source`
    ///   where it is `auto` (exact in both models: without the option
    ///   nothing declares the internal longhand).
    ///
    /// Sheets parsed without the option, the user-agent sheets for one,
    /// keep the shorthand. A value substituted from `var()` parses as
    /// without the option, as for `value_aliases`, and `all` does not
    /// reset the internal longhands, which are not enabled in content (nor
    /// `baseline-source` for layout, then). A declaration block serializes
    /// them by their internal names, and its `getPropertyValue`,
    /// `setProperty` and `removeProperty` of the public names miss them.
    ///
    /// [CSS 2.1 section 10.8.1]: https://www.w3.org/TR/CSS21/visudet.html#propdef-vertical-align
    /// [CSS Inline 3 section 4.2]: https://drafts.csswg.org/css-inline-3/#transverse-alignment
    /// [SVG 1.1 section 10.9.2]: https://www.w3.org/TR/SVG11/text.html#AlignmentBaselineProperty
    pub vertical_align_longhand: bool,
    /// VIPER-PATCH(servo-remaining-media-features): the media features the
    /// parser leaves unknown, each named without a `min-`, `max-` or
    /// `-webkit-` prefix and compared ASCII case-insensitively: a media
    /// query naming one parses as if the feature did not exist, so its
    /// condition is a `<general-enclosed>`, which evaluates to unknown
    /// ([Media Queries 4 section 3]). Container features are not affected,
    /// nor queries parsed before the options change. Default: the
    /// features servo builds evaluate that upstream's list lacks
    /// (`REMAINING_MEDIA_FEATURES`), so the default options parse media
    /// queries as upstream does; an embedder that evaluates them sets the
    /// features it leaves unknown, often none.
    ///
    /// [Media Queries 4 section 3]: https://drafts.csswg.org/mediaqueries-4/#mq-syntax
    #[ignore_malloc_size_of = "static data"]
    pub unknown_media_features: &'static [&'static str],
    /// VIPER-PATCH(unknown-properties): the property names the parser
    /// leaves unknown, compared ASCII case-insensitively: a declaration
    /// naming one is dropped as an unknown property's is ([CSS Syntax 3
    /// section 5.4.6]), in a style rule, a `style` attribute or any other
    /// block, and a supports condition naming one is false. The name is the
    /// one declared: another alias, or a shorthand that sets the property,
    /// is not affected, nor are blocks parsed before the options change.
    /// Default: none, so every property servo builds parses as upstream's.
    ///
    /// [CSS Syntax 3 section 5.4.6]: https://drafts.csswg.org/css-syntax-3/#consume-declaration
    #[ignore_malloc_size_of = "static data"]
    pub unknown_properties: &'static [&'static str],
    /// VIPER-PATCH(lazy-declaration-blocks): whether a sheet's parse keeps a
    /// style rule's declarations as text, parsed at the block's first read
    /// (`properties::declaration_block::deferred`). Only a block of
    /// declarations alone is kept, and only when the parse has no error
    /// reporter; a read gets the block an eager parse builds. The sheet's use
    /// counters miss a deferred block's properties. Default `false`,
    /// upstream's eager parse.
    pub defer_declaration_blocks: bool,
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            attribute_s_flag: true,
            value_aliases: &[],
            refused_values: &[],
            unsupported_values: &[],
            selector_names: None,           // VIPER-PATCH(selector-names-hook)
            vertical_align_longhand: false, // VIPER-PATCH(vertical-align-longhand)
            // VIPER-PATCH(servo-remaining-media-features): upstream's list.
            #[cfg(feature = "servo")]
            unknown_media_features: crate::servo::remaining_media_features::REMAINING_MEDIA_FEATURES,
            #[cfg(not(feature = "servo"))]
            unknown_media_features: &[],
            unknown_properties: &[], // VIPER-PATCH(unknown-properties)
            defer_declaration_blocks: false, // VIPER-PATCH(lazy-declaration-blocks)
        }
    }
}

// VIPER-PATCH(selector-names-hook): two options are equal when their hooks
// are the same object: hooks compare by identity, data and vtable pointers
// both, since distinct zero-sized hooks may share an address. The same type
// seen through two vtables compares unequal, the safe direction here.
impl PartialEq for ParseOptions {
    fn eq(&self, other: &Self) -> bool {
        let same_hook = match (self.selector_names, other.selector_names) {
            (Some(a), Some(b)) => std::ptr::eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        self.attribute_s_flag == other.attribute_s_flag
            && self.value_aliases == other.value_aliases
            && self.refused_values == other.refused_values
            && self.unsupported_values == other.unsupported_values
            && same_hook
            // VIPER-PATCH(vertical-align-longhand)
            && self.vertical_align_longhand == other.vertical_align_longhand
            // VIPER-PATCH(servo-remaining-media-features)
            && self.unknown_media_features == other.unknown_media_features
            // VIPER-PATCH(unknown-properties)
            && self.unknown_properties == other.unknown_properties
            // VIPER-PATCH(lazy-declaration-blocks)
            && self.defer_declaration_blocks == other.defer_declaration_blocks
    }
}

impl Eq for ParseOptions {}

impl std::fmt::Debug for ParseOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ParseOptions")
            .field("attribute_s_flag", &self.attribute_s_flag)
            .field("value_aliases", &self.value_aliases)
            .field("refused_values", &self.refused_values)
            .field("unsupported_values", &self.unsupported_values)
            .field("selector_names", &self.selector_names.is_some())
            // VIPER-PATCH(vertical-align-longhand)
            .field("vertical_align_longhand", &self.vertical_align_longhand)
            // VIPER-PATCH(servo-remaining-media-features)
            .field("unknown_media_features", &self.unknown_media_features)
            // VIPER-PATCH(unknown-properties)
            .field("unknown_properties", &self.unknown_properties)
            // VIPER-PATCH(lazy-declaration-blocks)
            .field("defer_declaration_blocks", &self.defer_declaration_blocks)
            .finish()
    }
}

/// VIPER-PATCH(selector-names-hook): an embedder's selector names. Servo's
/// `SelectorParser` asks it, when [`ParseOptions::selector_names`] holds
/// it, before its own names: which pseudo-classes and pseudo-elements exist
/// beyond servo's (Selectors 4 section 3.9 makes a selector with any other
/// name invalid), which names servo parses that author and user sheets
/// refuse, and what may follow a pseudo-element in its compound (Selectors
/// 4 section 3.6.3, and each pseudo-element's own specification). Names
/// compare ASCII case-insensitively (Selectors 4 sections 3.5 and 3.6.1).
///
/// A name the embedder admits and has no state for parses as one of the
/// generic variants [`NonTSPseudoClass::Unmatched`] (holding its
/// serialization), [`NonTSPseudoClass::Dir`] or
/// [`PseudoElement::Unmatched`] (holding its name), which match nothing
/// unless the embedder matches them.
/// <https://drafts.csswg.org/selectors-4/#pseudo-element-states>
pub trait SelectorNames: Sync {
    /// The pseudo-class `name`, with `args` the arguments of a functional
    /// one: `Some` when the embedder owns `name` (an `Err` when the
    /// arguments are invalid), `None` to leave it to servo's names; with
    /// `None`, `args` is left unread. `parser` is the enclosing selector's
    /// parser: selectors nested in `args` parse with it, so they keep its
    /// declared namespaces, origin, supports-condition mode and options
    /// (this hook included), as the enclosing selector does.
    fn pseudo_class<'i>(
        &self,
        // VIPER-PATCH(selector-names-hook): the enclosing parser.
        parser: &SelectorParser<'_>,
        name: &str,
        args: Option<&mut Parser<'i>>,
    ) -> Option<Result<NonTSPseudoClass, ParseError>>;

    /// The same for the pseudo-element `name`.
    fn pseudo_element<'i>(
        &self,
        // VIPER-PATCH(selector-names-hook): the enclosing parser.
        parser: &SelectorParser<'_>,
        name: &str,
        args: Option<&mut Parser<'i>>,
    ) -> Option<Result<PseudoElement, ParseError>>;

    /// Whether a sheet other than a user-agent sheet refuses the
    /// pseudo-class or pseudo-element `name`, plain or functional, which
    /// servo parses.
    fn refuses(&self, name: &str) -> bool;

    // VIPER-PATCH(selectors-element-backed-after): asked after an
    // element-backed pseudo-element too.
    /// Whether the simple selector `simple` (a pseudo-class, or a
    /// tree-structural one such as `:only-child`) may follow `element` in
    /// its compound; `:is()`, `:where()` and `:not()` are asked about what
    /// they hold instead. `None`: upstream's rule, a user-action
    /// pseudo-class after a pseudo-element that accepts state
    /// pseudo-classes, and after an element-backed one (`::details-content`)
    /// CSS's rule, any pseudo-class that is not tree-structural
    /// (`selectors::parser::valid_after_element_backed`).
    fn valid_after(
        &self,
        element: &PseudoElement,
        simple: &Component<SelectorImpl>,
    ) -> Option<bool>;

    /// Whether the functional pseudo-class `name()` is an alias of `:is()`
    /// over compound selectors, none forgiven (`selectors-compound-is-alias`).
    /// Default: none is.
    fn compound_is_alias(&self, _name: &str) -> bool {
        false
    }
}

/// VIPER-PATCH(value-grammar-options): what the options make of one
/// declared value.
pub(crate) enum ValueRewrite {
    /// Neither list applies: the value parses as written.
    Unchanged,
    /// The value holds a refused keyword or function name.
    Refused,
    /// The value's text with the aliases replaced.
    Rewritten(String),
}

impl ParseOptions {
    /// VIPER-PATCH(unknown-properties): whether the parser leaves the
    /// property `name` unknown (`unknown_properties`).
    pub fn leaves_property_unknown(&self, name: &str) -> bool {
        self.unknown_properties
            .iter()
            .any(|unknown| unknown.eq_ignore_ascii_case(name))
    }

    /// VIPER-PATCH(vertical-align-longhand): the longhand a declaration of
    /// `id` declares: under `vertical_align_longhand`, the internal
    /// longhand of `alignment-baseline`, `baseline-shift` or
    /// `baseline-source`; else `id`. An embedder reads a computed value
    /// of one of the three from the longhand this names.
    pub fn declared_id(&self, id: LonghandId) -> LonghandId {
        if !self.vertical_align_longhand {
            return id;
        }
        // The internal longhands are servo's (`longhands.toml`).
        match id {
            #[cfg(feature = "servo")]
            LonghandId::AlignmentBaseline => LonghandId::XAlignmentBaseline,
            #[cfg(feature = "servo")]
            LonghandId::BaselineShift => LonghandId::XBaselineShift,
            #[cfg(feature = "servo")]
            LonghandId::BaselineSource => LonghandId::XBaselineSource,
            other => other,
        }
    }

    /// VIPER-PATCH(value-grammar-options): reads the value of a declaration
    /// of `property` from `input`, which is left at its start unless the
    /// value is refused or rewritten.
    pub(crate) fn rewrite_value(&self, property: &str, input: &mut Parser) -> ValueRewrite {
        let applies = |name: &str| name.eq_ignore_ascii_case(property);
        if !self.value_aliases.iter().any(|a| applies(a.0))
            && !self.refused_values.iter().any(|r| applies(r.0))
        {
            return ValueRewrite::Unchanged;
        }
        let start = input.state();
        let mut edits = Vec::new();
        let refused = self.scan(self.refused_values, property, input, &mut edits);
        if refused {
            return ValueRewrite::Refused;
        }
        if edits.is_empty() {
            input.reset(&start);
            return ValueRewrite::Unchanged;
        }
        let text = input.slice_from(start.position());
        let base = start.position().byte_index();
        let mut rewritten = String::with_capacity(text.len());
        let mut copied = 0;
        for (from, to, keyword) in edits {
            rewritten.push_str(&text[copied..from - base]);
            rewritten.push_str(keyword);
            copied = to - base;
        }
        rewritten.push_str(&text[copied..]);
        ValueRewrite::Rewritten(rewritten)
    }

    /// VIPER-PATCH(value-grammar-options): whether the value in `input`, a
    /// supports condition's declaration of `property`, holds one of
    /// `unsupported_values`; `input` is left at its start.
    pub(crate) fn unsupported(&self, property: &str, input: &mut Parser) -> bool {
        if !self.unsupported_values.iter().any(|u| u.0.eq_ignore_ascii_case(property)) {
            return false;
        }
        let start = input.state();
        let found = self.scan(self.unsupported_values, property, input, &mut Vec::new());
        input.reset(&start);
        found
    }

    /// Walks every token of `input` and its nested blocks, recording the
    /// aliased identifiers' byte ranges; returns whether a refused name
    /// occurs.
    fn scan(
        &self,
        refusals: &[(&str, &str)],
        property: &str,
        input: &mut Parser,
        edits: &mut Vec<(usize, usize, &'static str)>,
    ) -> bool {
        let mut refused = false;
        loop {
            let before = input.position().byte_index();
            let token = match input.next() {
                Ok(token) => token.clone(),
                Err(_) => return refused,
            };
            // VIPER-PATCH(value-grammar-options): a name as `&str`, so that a
            // token other than a name can still give one.
            let name: Option<&str> = match token {
                Token::Ident(ref name) | Token::Function(ref name) => Some(name),
                // VIPER-PATCH(value-grammar-options): an unquoted `url(…)` is
                // one token (CSS Syntax 3 section 4.3.6), the quoted spelling
                // the function `url`; both name `url`.
                Token::UnquotedUrl(_) => Some("url"),
                _ => None,
            };
            if let Some(name) = name {
                let is = |listed: &str, value: &str| {
                    listed.eq_ignore_ascii_case(property) && value.eq_ignore_ascii_case(name)
                };
                refused |= refusals.iter().any(|r| is(r.0, r.1));
                let alias = self.value_aliases.iter().find(|a| is(a.0, a.1));
                if let (Token::Ident(_), Some(alias)) = (&token, alias) {
                    edits.push((before, input.position().byte_index(), alias.2));
                }
            }
            if matches!(
                token,
                Token::Function(_)
                    | Token::ParenthesisBlock
                    | Token::SquareBracketBlock
                    | Token::CurlyBracketBlock
            ) {
                let nested = input.parse_nested_block(|input| {
                    Ok::<_, cssparser::ParseError<()>>(self.scan(refusals, property, input, edits))
                });
                refused |= nested.unwrap_or(false);
            }
        }
    }
}

// VIPER-PATCH(stylesheet-parse-options): the options reach the parsers.
#[cfg(test)]
mod tests {
    use super::ParseOptions;
    use crate::context::QuirksMode;
    use crate::properties::parse_style_attribute_with_options;
    use crate::selector_parser::SelectorParser;
    use crate::shared_lock::SharedRwLock;
    use crate::stylesheets::{AllowImportRules, CssRule, CssRuleType, Origin};
    use crate::stylesheets::{StylesheetContents, UrlExtraData};

    fn url() -> UrlExtraData {
        UrlExtraData::from(::url::Url::parse("about:blank").unwrap())
    }

    /// The top-level rules of `css` parsed with `options`, and whether
    /// each `@supports` rule among them is enabled.
    fn parsed(css: &str, options: ParseOptions) -> (usize, Vec<bool>) {
        let lock = SharedRwLock::new();
        let contents = StylesheetContents::from_str_with_options(
            css,
            url(),
            Origin::Author,
            &lock,
            None,
            None,
            QuirksMode::NoQuirks,
            AllowImportRules::Yes,
            None,
            options,
        );
        let guard = lock.read();
        let rules = &contents.rules.read_with(&guard).0;
        let supports = rules.iter().filter_map(|rule| match rule {
            CssRule::Supports(rule) => Some(rule.enabled),
            _ => None,
        });
        (rules.len(), supports.collect())
    }

    fn rules(css: &str, options: ParseOptions) -> usize {
        parsed(css, options).0
    }

    fn without_s_flag() -> ParseOptions {
        let mut options = ParseOptions::default();
        options.attribute_s_flag = false;
        options
    }

    #[test]
    fn stylesheet_parse_options_default_accepts_the_s_flag() {
        assert!(ParseOptions::default().attribute_s_flag);
        assert_eq!(
            rules("[a=b s] {} [a=b S] {} [a=b i] {}", ParseOptions::default()),
            3
        );
        assert!(SelectorParser::parse_author_origin_no_namespace("[a=b s]", &url()).is_ok());
    }

    #[test]
    fn stylesheet_parse_options_refuse_the_s_flag() {
        let options = without_s_flag();
        assert_eq!(rules("[a=b s] {} [a=b S] {}", options), 0);
        assert_eq!(rules("[a=b i] {} [a=b] {}", options), 2);
        // A forgiving list drops just the refused selector; a plain list
        // drops the whole rule.
        assert_eq!(rules(":is([a=b s], p) {}", options), 1);
        assert_eq!(rules(":where([a=b s]) {}", options), 1);
        assert_eq!(rules("[a=b s], p {}", options), 0);
        // `@supports selector()` reads the same options.
        let supports = "@supports selector([a=b s]) {} @supports selector([a=b i]) {}";
        assert_eq!(parsed(supports, options).1, [false, true]);
        assert_eq!(parsed(supports, ParseOptions::default()).1, [true, true]);
    }

    #[test]
    fn stylesheet_parse_options_style_attribute() {
        let url = url();
        let parse = |options| {
            parse_style_attribute_with_options(
                "color: red; margin: 0",
                &url,
                None,
                QuirksMode::NoQuirks,
                CssRuleType::Style,
                options,
            )
            .len()
        };
        assert_eq!(parse(ParseOptions::default()), 5);
        assert_eq!(parse(without_s_flag()), 5);
    }
}

// VIPER-PATCH(value-grammar-options): the grammars and the value options.
#[cfg(all(test, feature = "servo"))]
pub(crate) mod value_grammar_tests {
    use super::ParseOptions;
    use crate::context::QuirksMode;
    use crate::parser::ParserContext;
    use crate::properties::parse_style_attribute_with_options;
    use crate::stylesheets::supports_rule::Declaration;
    use crate::stylesheets::{CssRuleType, Origin, UrlExtraData};
    use style_traits::ParsingMode;

    fn url() -> UrlExtraData {
        UrlExtraData::from(::url::Url::parse("about:blank").unwrap())
    }

    /// `CSS.supports(property, value)` under `options`.
    // VIPER-PATCH(unknown-properties): shared with its tests.
    pub(crate) fn supports(options: ParseOptions, property: &str, value: &str) -> bool {
        let url = url();
        let mut context = ParserContext::new(
            Origin::Author,
            &url,
            Some(CssRuleType::Style),
            ParsingMode::DEFAULT,
            QuirksMode::NoQuirks,
            Default::default(),
            None,
            None,
            Default::default(),
        );
        context.parse_options = options;
        Declaration(format!("{property}:{value}")).eval(&context)
    }

    /// `CSS.supports(property, value)` under the default options (also
    /// the test of `chrome-layout-properties`).
    pub(crate) fn supports_by_default(property: &str, value: &str) -> bool {
        supports(ParseOptions::default(), property, value)
    }

    /// A `style` attribute parsed under `options`, serialized.
    // VIPER-PATCH(unknown-properties): shared with its tests.
    pub(crate) fn declared(options: ParseOptions, css: &str) -> String {
        let block = parse_style_attribute_with_options(
            css,
            &url(),
            None,
            QuirksMode::NoQuirks,
            CssRuleType::Style,
            options,
        );
        let mut text = String::new();
        block.to_css(&mut text).unwrap();
        text
    }

    #[test]
    fn value_grammar_options_default_parses_the_grammars() {
        let options = ParseOptions::default();
        assert!(options.value_aliases.is_empty() && options.refused_values.is_empty());
        for (property, value) in [
            ("text-align", "match-parent"),
            ("text-align", "-moz-center"),
            ("text-transform", "uppercase full-width full-size-kana"),
            ("text-decoration-line", "grammar-error"),
            ("text-indent", "1px hanging each-line"),
            ("text-wrap", "nowrap pretty"),
            ("text-wrap-style", "pretty"),
            ("counter-reset", "reversed(list-item) 3"),
            ("counter-increment", "a 2 b"),
            ("counter-set", "list-item 3"),
            ("list-style-type", "symbols(cyclic \"*\")"),
            ("cursor", "-moz-grab"),
        ] {
            assert!(supports(options, property, value), "{property}: {value}");
        }
        for (property, value) in [
            ("text-align", "-webkit-auto"),
            ("text-align", "-webkit-match-parent"),
            ("cursor", "-webkit-grab"),
            ("unicode-bidi", "-webkit-isolate"),
            ("font-size", "-webkit-xxx-large"),
            ("text-wrap-style", "avoid-orphans"),
        ] {
            assert!(!supports(options, property, value), "{property}: {value}");
        }
    }

    #[test]
    fn value_grammar_options_alias_whole_identifiers() {
        let mut options = ParseOptions::default();
        options.value_aliases = &[
            ("text-align", "-webkit-auto", "start"),
            ("cursor", "-webkit-grab", "grab"),
            ("Unicode-Bidi", "-webkit-isolate", "isolate"),
        ];
        assert!(supports(options, "text-align", "-WEBKIT-AUTO"));
        assert!(supports(options, "cursor", "url(x.png) 1 2, -webkit-grab"));
        assert!(supports(options, "unicode-bidi", "-webkit-isolate"));
        // Only whole identifiers of the listed property.
        assert!(!supports(options, "text-align-last", "-webkit-auto"));
        assert!(!supports(options, "text-align", "\"-webkit-auto\""));
        assert!(!supports(options, "text-align", "-webkit-autox"));
        assert_eq!(
            declared(options, "text-align: -webkit-auto; cursor: -webkit-grab"),
            "text-align: start; cursor: grab;"
        );
    }

    #[test]
    fn value_grammar_options_refuse_names_at_any_depth() {
        let mut options = ParseOptions::default();
        options.refused_values = &[
            ("text-transform", "full-width"),
            ("counter-reset", "reversed"),
            ("list-style", "symbols"),
            ("content", "SYMBOLS"),
            ("text-align", "-moz-center"),
        ];
        for (property, value) in [
            ("text-transform", "full-width"),
            ("text-transform", "uppercase Full-Width"),
            ("counter-reset", "a 1 reversed(b)"),
            ("list-style", "inside symbols(cyclic \"*\")"),
            ("content", "counter(a, symbols(cyclic \"*\"))"),
            ("text-align", "-moz-center"),
        ] {
            assert!(!supports(options, property, value), "{property}: {value}");
        }
        for (property, value) in [
            ("text-transform", "uppercase full-size-kana"),
            ("list-style-type", "symbols(cyclic \"*\")"),
            ("text-align", "-moz-center-or-inherit"),
            ("text-align", "-webkit-center"),
        ] {
            let expected = property != "text-align" || value == "-webkit-center";
            assert_eq!(
                supports(options, property, value),
                expected,
                "{property}: {value}"
            );
        }
        assert_eq!(
            declared(options, "text-transform: full-width; text-align: center"),
            "text-align: center;"
        );
    }

    // VIPER-PATCH(value-grammar-options): a refused `url` refuses the
    // unquoted spelling too.
    #[test]
    fn value_grammar_options_refuse_url_in_both_spellings() {
        let value = |quoted: bool| {
            if quoted {
                "url(\"x.png\")"
            } else {
                "url(x.png)"
            }
        };
        let mut options = ParseOptions::default();
        for quoted in [true, false] {
            assert!(supports(options, "shape-outside", value(quoted)));
        }
        options.refused_values = &[("shape-outside", "URL")];
        for quoted in [true, false] {
            assert!(
                !supports(options, "shape-outside", value(quoted)),
                "{quoted}"
            );
        }
        assert!(supports(options, "shape-outside", "circle(50%)"));
        assert!(supports(options, "background-image", value(false)));
        options.refused_values = &[];
        options.unsupported_values = &[("shape-outside", "url")];
        assert!(!supports(options, "shape-outside", value(false)));
    }

    #[test]
    fn value_grammar_options_refuse_unsupported_values_in_supports_only() {
        let mut options = ParseOptions::default();
        options.unsupported_values = &[("text-indent", "hanging")];
        assert!(!supports(options, "text-indent", "1px Hanging"));
        assert!(supports(options, "text-indent", "1px each-line"));
        assert!(supports(options, "text-transform", "uppercase"));
        assert_eq!(
            declared(options, "text-indent: 1px hanging"),
            "text-indent: 1px hanging;"
        );
    }
}

// VIPER-PATCH(selector-names-hook): the hook decides through a test
// implementation, in sheets and in servo's parser.
#[cfg(all(test, feature = "servo"))]
mod selector_names_tests {
    use super::{ParseOptions, SelectorNames};
    use crate::context::QuirksMode;
    use crate::selector_parser::{NonTSPseudoClass, PseudoElement, SelectorImpl, SelectorParser};
    use crate::shared_lock::SharedRwLock;
    use crate::stylesheets::UrlExtraData;
    use crate::stylesheets::{AllowImportRules, Namespaces, Origin, StylesheetContents};
    use cssparser::{Parser, ToCss};
    use selectors::parser::{Component, NthSelectorData, ParseRelative, SelectorList};
    use style_traits::ParseError;

    /// Names no specification has: `:made-up`, `:made-up-fn(<ident>)`,
    /// `::made-up`, `::made-up-fn(<ident>)` and the alias `:made-up-any()`;
    // VIPER-PATCH(selectors-host-context): and `:made-up-context()`, which
    // took the place of `:host-context()` once servo's parser had its own.
    /// `:made-up-context(<compound-selector>)`;
    /// refuses `:focus` and `::slider-thumb`; `:focus` may follow
    /// `::made-up` and `:only-child` `::made-up-fn()`.
    struct TestNames;

    fn ident<'i>(args: &mut Parser<'i>) -> Result<String, ParseError> {
        Ok(args.expect_ident()?.to_string())
    }

    impl SelectorNames for TestNames {
        fn pseudo_class<'i>(
            &self,
            // VIPER-PATCH(selector-names-hook): the enclosing parser.
            parser: &SelectorParser<'_>,
            name: &str,
            args: Option<&mut Parser<'i>>,
        ) -> Option<Result<NonTSPseudoClass, ParseError>> {
            let class = |css: String| NonTSPseudoClass::Unmatched(css.into());
            match (name.to_ascii_lowercase().as_str(), args) {
                ("made-up", None) => Some(Ok(class(":made-up".into()))),
                ("made-up-fn", Some(args)) => {
                    Some(ident(args).map(|a| class(format!(":made-up-fn({a})"))))
                },
                // VIPER-PATCH(selector-names-hook): also
                // `:made-up-context(<compound-selector>)`, parsed with the
                // enclosing parser.
                ("made-up-context", Some(args)) => {
                    use selectors::parser::SelectorParseErrorKind::UnexpectedIdent;
                    let list = SelectorList::parse(parser, args, ParseRelative::No);
                    // One selector, no combinator and no pseudo-element.
                    let compound = |l: &SelectorList<SelectorImpl>| match l.slice() {
                        [s] => {
                            let combinator = |c| matches!(c, &Component::Combinator(_));
                            !s.has_pseudo_element() && !s.iter_raw_match_order().any(combinator)
                        },
                        _ => false,
                    };
                    Some(match list {
                        Ok(l) if compound(&l) => {
                            Ok(class(format!(":made-up-context({})", l.to_css_string())))
                        },
                        Ok(_) => Err(ParseError::custom(UnexpectedIdent)),
                        Err(e) => Err(e),
                    })
                },
                ("dir", Some(args)) => Some(ident(args).map(|a| NonTSPseudoClass::Dir(a.into()))),
                _ => None,
            }
        }

        fn pseudo_element<'i>(
            &self,
            // VIPER-PATCH(selector-names-hook): the enclosing parser.
            _: &SelectorParser<'_>,
            name: &str,
            args: Option<&mut Parser<'i>>,
        ) -> Option<Result<PseudoElement, ParseError>> {
            match (name.to_ascii_lowercase().as_str(), args) {
                ("made-up", None) => Some(Ok(PseudoElement::Unmatched("made-up".into()))),
                ("made-up-fn", Some(args)) => {
                    Some(ident(args).map(|_| PseudoElement::Unmatched("made-up-fn()".into())))
                },
                _ => None,
            }
        }

        fn refuses(&self, name: &str) -> bool {
            name.eq_ignore_ascii_case("focus") || name.eq_ignore_ascii_case("slider-thumb")
        }

        fn valid_after(
            &self,
            element: &PseudoElement,
            simple: &Component<SelectorImpl>,
        ) -> Option<bool> {
            // VIPER-PATCH(selectors-element-backed-after): `:hover` alone
            // after `::details-content`.
            if *element == PseudoElement::DetailsContent {
                let hover = Component::NonTSPseudoClass(NonTSPseudoClass::Hover);
                return Some(*simple == hover);
            }
            let PseudoElement::Unmatched(name) = element else {
                return None;
            };
            match (&**name, simple) {
                ("made-up", Component::NonTSPseudoClass(NonTSPseudoClass::Focus)) => Some(true),
                ("made-up-fn()", Component::Nth(nth)) => Some(*nth == NthSelectorData::only(false)),
                _ => None,
            }
        }

        fn compound_is_alias(&self, name: &str) -> bool {
            name.eq_ignore_ascii_case("made-up-any")
        }
    }

    static TEST_NAMES: TestNames = TestNames;

    /// Another zero-sized hook, which owns no name.
    struct NoTestNames;

    impl SelectorNames for NoTestNames {
        fn pseudo_class<'i>(
            &self,
            // VIPER-PATCH(selector-names-hook): the enclosing parser.
            _: &SelectorParser<'_>,
            _: &str,
            _: Option<&mut Parser<'i>>,
        ) -> Option<Result<NonTSPseudoClass, ParseError>> {
            None
        }

        fn pseudo_element<'i>(
            &self,
            // VIPER-PATCH(selector-names-hook): the enclosing parser.
            _: &SelectorParser<'_>,
            _: &str,
            _: Option<&mut Parser<'i>>,
        ) -> Option<Result<PseudoElement, ParseError>> {
            None
        }

        fn refuses(&self, _: &str) -> bool {
            false
        }

        fn valid_after(&self, _: &PseudoElement, _: &Component<SelectorImpl>) -> Option<bool> {
            None
        }
    }

    static NO_TEST_NAMES: NoTestNames = NoTestNames;

    fn with_names() -> ParseOptions {
        ParseOptions {
            selector_names: Some(&TEST_NAMES),
            ..Default::default()
        }
    }

    /// The serialization of `selectors` in a sheet of `origin` under
    /// `options`.
    fn parse(origin: Origin, options: ParseOptions, selectors: &str) -> Option<String> {
        parse_in(origin, options, &Namespaces::default(), false, selectors)
    }

    /// The same with the sheet's `namespaces`, in a supports condition when
    /// `for_supports_rule`.
    // VIPER-PATCH(selector-names-hook): what a nested selector inherits.
    fn parse_in(
        origin: Origin,
        options: ParseOptions,
        namespaces: &Namespaces,
        for_supports_rule: bool,
        selectors: &str,
    ) -> Option<String> {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        let parser = SelectorParser {
            stylesheet_origin: origin,
            // VIPER-PATCH(selector-names-hook): as given.
            namespaces,
            url_data: &url,
            for_supports_rule,
            parse_options: options,
        };
        let mut input = Parser::new(selectors);
        let list = SelectorList::parse(&parser, &mut input, ParseRelative::No);
        list.ok().map(|list| list.to_css_string())
    }

    fn author(selectors: &str) -> bool {
        parse(Origin::Author, with_names(), selectors).is_some()
    }

    // VIPER-PATCH(selectors-element-backed-after): the hook decides what
    // follows an element-backed pseudo-element, and without an answer CSS's
    // rule does.
    #[test]
    fn selector_names_hook_decides_after_element_backed() {
        let none = |selectors| parse(Origin::Author, Default::default(), selectors).is_some();
        let no_answer = ParseOptions {
            selector_names: Some(&NO_TEST_NAMES),
            ..Default::default()
        };
        for selectors in [
            "details::details-content:hover",
            "::details-content:open:focus",
        ] {
            assert!(none(selectors), "{selectors}");
            assert!(
                parse(Origin::Author, no_answer, selectors).is_some(),
                "{selectors}"
            );
        }
        assert!(!none("::details-content:first-child"));
        assert!(author("::details-content:hover"));
        assert!(author("::details-content:not(:hover)"));
        for selectors in ["::details-content:active", "::details-content:open"] {
            assert!(!author(selectors), "{selectors}");
        }
    }

    #[test]
    fn selector_names_hook_decides_the_names() {
        assert!(ParseOptions::default().selector_names.is_none());
        for (selectors, serialized) in [
            (":MADE-UP", ":made-up"),
            (":made-up-fn(A)", ":made-up-fn(A)"),
            (":dir(rtl)", ":dir(rtl)"),
            ("::made-up", "::-internal-unmatched"),
            ("::made-up-fn(a)", "::-internal-unmatched"),
            (":made-up-any(p, div.x)", ":is(p, div.x)"),
            ("p:hover", "p:hover"),
        ] {
            let parsed = parse(Origin::Author, with_names(), selectors);
            assert_eq!(parsed.as_deref(), Some(serialized), "{selectors}");
        }
        // Without the hook's answer, servo's names alone: the default
        // tables' names are refused.
        for selectors in [
            ":made-up-fn(\"a\")",
            ":made-up-fn",
            "::made-up-fn",
            ":horizontal",
            "::-webkit-scrollbar",
            ":-webkit-any(p)",
            // VIPER-PATCH(selector-names-hook): `:made-up-context()` is the
            // test hook's own.
        ] {
            assert!(!author(selectors), "{selectors}");
        }
        // Without a hook, upstream's answers: servo's names alone, in
        // every origin.
        let default = |s| parse(Origin::Author, ParseOptions::default(), s).is_some();
        assert!(!default(":horizontal") && !default(":-webkit-any(p)"));
        assert!(!default(":made-up") && !default("::made-up"));
        assert!(author(":lang(\"en\")") && default(":lang(\"en\")"));
    }

    // VIPER-PATCH(selector-names-hook): without a hook servo's parser
    // gives upstream's answers in every origin: none of the names beyond
    // servo's, every name servo parses, and after a pseudo-element only
    // upstream's rule (nothing after servo's own).
    #[test]
    fn selector_names_hook_absent_gives_upstream_answers() {
        let default = |origin, s| parse(origin, ParseOptions::default(), s).is_some();
        for origin in [Origin::Author, Origin::User, Origin::UserAgent] {
            for selectors in [
                ":-webkit-any(p, div)",
                ":-webkit-any-link",
                ":horizontal",
                ":dir(rtl)",
                ":-internal-text-field",
                "::-webkit-scrollbar",
                "::-webkit-made-up",
                "::cue",
                "::cue(b)",
                "::highlight(x)",
                "::view-transition-old(*)",
                "::selection:window-inactive",
                "::before:hover",
                "::before:not(:hover)",
            ] {
                assert!(!default(origin, selectors), "{selectors}");
            }
            for selectors in [
                ":-moz-meter-optimum",
                // VIPER-PATCH(selectors-host-context): servo's parser's own.
                ":host-context(div)",
                ":lang(\"en\")",
                ":lang(en)",
                "::color-swatch",
                "::slider-thumb",
                "::-moz-progress-bar",
                "::before:is(:hover)",
            ] {
                assert!(default(origin, selectors), "{selectors}");
            }
        }
    }

    // VIPER-PATCH(selector-names-hook): nested selectors parse with the
    // enclosing parser.
    #[test]
    fn selector_names_hook_nests_with_the_enclosing_parser() {
        let mut svg = Namespaces::default();
        let uri = "http://www.w3.org/2000/svg";
        svg.prefixes.insert("svg".into(), uri.into());
        let both = |namespaces: &Namespaces, supports, selectors| {
            let hook = parse_in(
                Origin::Author,
                with_names(),
                namespaces,
                supports,
                selectors,
            );
            let default = ParseOptions::default();
            (
                hook,
                parse_in(Origin::Author, default, namespaces, supports, selectors),
            )
        };
        // The sheet's namespaces carry into the argument. Without a hook,
        // servo's parser has no `:made-up-context()`.
        let (hook, default) = both(&svg, false, ":made-up-context(svg|a)");
        assert_eq!(hook.as_deref(), Some(":made-up-context(svg|a)"));
        assert_eq!(default, None);
        assert_eq!(
            both(&Namespaces::default(), false, ":made-up-context(svg|a)"),
            (None, None)
        );
        // So does a supports condition's non-forgiving mode: elsewhere the
        // unknown name is forgiven, kept as written and matching nothing.
        let unknown = ":made-up-context(:is(:not-a-name))";
        let (hook, default) = both(&Namespaces::default(), false, unknown);
        assert_eq!((hook.as_deref(), default), (Some(unknown), None));
        assert_eq!(both(&Namespaces::default(), true, unknown), (None, None));
        // And the hook itself: `:made-up` is its name, nested too.
        let made_up = ":made-up-context(:is(:made-up))";
        let (hook, default) = both(&Namespaces::default(), true, made_up);
        assert_eq!((hook.as_deref(), default), (Some(made_up), None));
    }

    #[test]
    fn selector_names_hook_refuses_outside_user_agent_sheets() {
        for selectors in [":focus", ":FOCUS", "::slider-thumb", ":is(:focus, p)"] {
            let user_agent = parse(Origin::UserAgent, with_names(), selectors);
            assert!(user_agent.is_some(), "{selectors}");
        }
        // A plain list drops the whole selector list; a forgiving one
        // keeps the refused item as written, matching nothing.
        assert!(!author(":focus") && !author("::slider-thumb") && !author(":focus, p"));
        assert!(author(":is(:focus, p)"));
        assert!(author(":focus-visible") && author("::slider-track"));
    }

    #[test]
    fn selector_names_hook_decides_what_follows_a_pseudo_element() {
        for selectors in [
            "::made-up:focus",
            "::made-up:hover",
            "::made-up-fn(a):only-child",
            "::made-up:not(:hover)",
        ] {
            assert!(
                parse(Origin::UserAgent, with_names(), selectors).is_some(),
                "{selectors}"
            );
        }
        for selectors in [
            "::made-up:only-child",
            "::made-up-fn(a):first-child",
            "::before:hover",
            "::made-up:made-up",
        ] {
            assert!(!author(selectors), "{selectors}");
        }
    }

    #[test]
    fn selector_names_hook_in_stylesheets() {
        let lock = SharedRwLock::new();
        let rules = |options| {
            let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
            let contents = StylesheetContents::from_str_with_options(
                ":made-up {} ::made-up {} :horizontal {} ::-webkit-scrollbar {} p {}",
                url,
                Origin::Author,
                &lock,
                None,
                None,
                QuirksMode::NoQuirks,
                AllowImportRules::Yes,
                None,
                options,
            );
            let guard = lock.read();
            let count = contents.rules.read_with(&guard).0.len();
            drop(guard);
            count
        };
        assert_eq!(rules(with_names()), 3);
        // Without a hook, upstream's answer: only `p {}`.
        assert_eq!(rules(ParseOptions::default()), 1);
        assert_eq!(with_names(), with_names());
        assert_ne!(with_names(), ParseOptions::default());
        // Distinct zero-sized hooks may share an address; they differ.
        let no_names = ParseOptions {
            selector_names: Some(&NO_TEST_NAMES),
            ..Default::default()
        };
        assert_ne!(with_names(), no_names);
        assert!(format!("{:?}", with_names()).contains("selector_names: true"));
    }
}

// VIPER-PATCH(vertical-align-longhand): the option's declarations.
#[cfg(all(test, feature = "servo"))]
mod vertical_align_tests {
    use super::ParseOptions;
    use crate::context::QuirksMode;
    use crate::properties::parse_style_attribute_with_options;
    use crate::stylesheets::{CssRuleType, UrlExtraData};

    fn longhand() -> ParseOptions {
        ParseOptions {
            vertical_align_longhand: true,
            ..ParseOptions::default()
        }
    }

    /// A `style` attribute parsed under `options`, serialized.
    fn declared(options: ParseOptions, css: &str) -> String {
        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        let block = parse_style_attribute_with_options(
            css,
            &url,
            None,
            QuirksMode::NoQuirks,
            CssRuleType::Style,
            options,
        );
        let mut text = String::new();
        block.to_css(&mut text).unwrap();
        text
    }

    #[test]
    fn vertical_align_longhand_default_keeps_the_shorthand() {
        let options = ParseOptions::default();
        assert!(!options.vertical_align_longhand);
        let cases = [
            ("vertical-align: middle", "vertical-align: middle;"),
            (
                "vertical-align: first middle 2px",
                "vertical-align: first middle 2px;",
            ),
            ("alignment-baseline: middle", "alignment-baseline: middle;"),
            ("baseline-shift: 3px", "baseline-shift: 3px;"),
            ("alignment-baseline: auto", ""),
        ];
        for (css, expected) in cases {
            assert_eq!(declared(options, css), expected, "{css}");
        }
    }

    #[test]
    fn vertical_align_longhand_separates_the_parts() {
        let cases = [
            ("vertical-align: middle", "vertical-align: middle;"),
            ("vertical-align: sub", "vertical-align: sub;"),
            ("vertical-align: 25%", "vertical-align: 25%;"),
            ("vertical-align: -8px", "vertical-align: -8px;"),
            ("vertical-align: inherit", "vertical-align: inherit;"),
            // CSS 2.1's grammar: one value, and no `center` or `first`.
            ("vertical-align: middle 2px", ""),
            ("vertical-align: first", ""),
            ("vertical-align: center", ""),
            (
                "alignment-baseline: middle",
                "-x-alignment-baseline: middle;",
            ),
            ("alignment-baseline: auto", "-x-alignment-baseline: auto;"),
            (
                "alignment-baseline: inherit",
                "-x-alignment-baseline: inherit;",
            ),
            ("baseline-shift: 3px", "-x-baseline-shift: 3px;"),
            ("baseline-shift: var(--a)", "-x-baseline-shift: var(--a);"),
            ("baseline-source: first", "-x-baseline-source: first;"),
            (
                "alignment-baseline: text-top; vertical-align: bottom",
                "-x-alignment-baseline: text-top; vertical-align: bottom;",
            ),
        ];
        for (css, expected) in cases {
            assert_eq!(declared(longhand(), css), expected, "{css}");
        }
    }

    #[test]
    fn vertical_align_longhand_options_compare() {
        assert_ne!(longhand(), ParseOptions::default());
        assert!(format!("{:?}", longhand()).contains("vertical_align_longhand: true"));
    }
}

// VIPER-PATCH(unknown-properties): the patch's fork test.
#[cfg(test)]
mod unknown_properties_tests {
    use super::value_grammar_tests::{declared, supports};
    use super::ParseOptions;

    #[test]
    fn unknown_properties_are_dropped_by_their_declared_name() {
        let mut options = ParseOptions::default();
        assert!(options.unknown_properties.is_empty());
        let css = "math-depth: 2; math-style: compact; color: red; -webkit-filter: blur(1px)";
        assert_eq!(
            declared(options, css),
            "math-depth: 2; math-style: compact; color: red; filter: blur(1px);"
        );
        options.unknown_properties = &["MATH-DEPTH", "filter"];
        assert!(options.leaves_property_unknown("math-depth"));
        assert_eq!(
            declared(options, css),
            "math-style: compact; color: red; filter: blur(1px);"
        );
        assert!(!supports(options, "math-depth", "2"));
        assert!(!supports(options, "Math-Depth", "inherit"));
        assert!(!supports(options, "filter", "none"));
        assert!(supports(options, "-webkit-filter", "none"));
        assert!(supports(options, "math-style", "compact"));
        assert!(supports(ParseOptions::default(), "math-depth", "2"));
    }
}
