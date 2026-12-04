/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! The context within which CSS code is parsed.

use crate::context::QuirksMode;
use crate::custom_properties::{AttrTaint, AttrTaintedRange};
use crate::error_reporting::{ContextualParseError, ParseErrorReporter};
use crate::stylesheets::{CssRuleType, CssRuleTypes, Namespaces, Origin, UrlExtraData};
// VIPER-PATCH(stylesheet-parse-options): the parse options.
use crate::stylesheets::ParseOptions;
use crate::use_counters::UseCounters;
// VIPER-PATCH(general-enclosed-closed): `Token`, for `closed_source_text`.
use cssparser::{Parser, SourceLocation, Token, UnicodeRange};
use selectors::parser::ParseRelative;
use std::borrow::Cow;
use style_traits::{OneOrMoreSeparated, ParseError, ParsingMode, Separator};

/// Nesting context for parsing rules.
#[derive(Clone, Copy)]
pub struct NestingContext {
    /// All rule types we've nested into, if any.
    pub rule_types: CssRuleTypes,
    /// Whether or not parsing relative selector syntax should be allowed.
    pub parse_relative: ParseRelative,
}

impl NestingContext {
    fn parse_relative_for(rule_type: CssRuleType) -> ParseRelative {
        match rule_type {
            CssRuleType::Scope => ParseRelative::ForScope,
            CssRuleType::Style => ParseRelative::ForNesting,
            _ => ParseRelative::No,
        }
    }

    /// Create a new nesting context.
    pub fn new(rule_types: CssRuleTypes, parse_nested_rule_type: Option<CssRuleType>) -> Self {
        Self {
            rule_types,
            parse_relative: parse_nested_rule_type
                .map_or(ParseRelative::No, Self::parse_relative_for),
        }
    }

    /// Create a new nesting context based on the given rule.
    pub fn new_from_rule(rule_type: Option<CssRuleType>) -> Self {
        Self {
            rule_types: rule_type.map(CssRuleTypes::from).unwrap_or_default(),
            parse_relative: rule_type
                .map(Self::parse_relative_for)
                .unwrap_or(ParseRelative::No),
        }
    }

    /// Save the current nesting context.
    pub fn save(&mut self, rule_type: CssRuleType) -> Self {
        let old = *self;
        self.rule_types.insert(rule_type);
        let new_parse_relative = Self::parse_relative_for(rule_type);
        if new_parse_relative != ParseRelative::No {
            self.parse_relative = new_parse_relative;
        }
        old
    }

    /// Load the saved nesting context.
    pub fn restore(&mut self, saved: Self) {
        *self = saved;
    }
}

/// The data that the parser needs from outside in order to parse a stylesheet.
pub struct ParserContext<'a> {
    /// The `Origin` of the stylesheet, whether it's a user, author or
    /// user-agent stylesheet.
    pub stylesheet_origin: Origin,
    /// The extra data we need for resolving url values.
    pub url_data: &'a UrlExtraData,
    /// The mode to use when parsing.
    pub parsing_mode: ParsingMode,
    /// The quirks mode of this stylesheet.
    pub quirks_mode: QuirksMode,
    /// The active error reporter, or none if error reporting is disabled.
    error_reporter: Option<&'a dyn ParseErrorReporter>,
    /// The currently active namespaces.
    pub namespaces: Cow<'a, Namespaces>,
    /// The use counters we want to record while parsing style rules, if any.
    pub use_counters: Option<&'a UseCounters>,
    /// Current nesting context.
    pub nesting_context: NestingContext,
    /// The relevant regions in the input that have been tainted by attr() if relevant.
    pub attr_tainted_regions: AttrTaint,
    /// VIPER-PATCH(stylesheet-parse-options): the embedder's options for
    /// this parse; `new` sets the default, upstream's behaviour.
    pub parse_options: ParseOptions,
}

impl<'a> ParserContext<'a> {
    /// Create a parser context.
    #[inline]
    pub fn new(
        stylesheet_origin: Origin,
        url_data: &'a UrlExtraData,
        rule_type: Option<CssRuleType>,
        parsing_mode: ParsingMode,
        quirks_mode: QuirksMode,
        namespaces: Cow<'a, Namespaces>,
        error_reporter: Option<&'a dyn ParseErrorReporter>,
        use_counters: Option<&'a UseCounters>,
        attr_tainted_regions: AttrTaint,
    ) -> Self {
        Self {
            stylesheet_origin,
            url_data,
            parsing_mode,
            quirks_mode,
            error_reporter,
            namespaces,
            use_counters,
            nesting_context: NestingContext::new_from_rule(rule_type),
            attr_tainted_regions,
            // VIPER-PATCH(stylesheet-parse-options): upstream's behaviour.
            parse_options: ParseOptions::default(),
        }
    }

    /// Temporarily sets the rule_type and executes the callback function, returning its result.
    pub fn nest_for_rule<R>(
        &mut self,
        rule_type: CssRuleType,
        cb: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let old = self.nesting_context.save(rule_type);
        let r = cb(self);
        self.nesting_context.restore(old);
        r
    }

    /// Temporarily adds a parsing mode flag and executes the callback, returning its result.
    pub fn with_parsing_mode<R>(&mut self, mode: ParsingMode, cb: impl FnOnce(&Self) -> R) -> R {
        let old = self.parsing_mode;
        self.parsing_mode |= mode;
        let r = cb(self);
        self.parsing_mode = old;
        r
    }

    /// Whether we're in a @page rule.
    #[inline]
    pub fn in_page_rule(&self) -> bool {
        self.nesting_context.rule_types.contains(CssRuleType::Page)
    }

    /// Returns whether !important declarations are forbidden.
    #[inline]
    pub fn allows_important_declarations(&self) -> bool {
        !self
            .nesting_context
            .rule_types
            .intersects(CssRuleTypes::IMPORTANT_FORBIDDEN)
    }

    /// Returns whether we can parse element-dependent values.
    #[inline]
    pub fn has_element_context(&self) -> bool {
        if self
            .nesting_context
            .rule_types
            .intersects(CssRuleTypes::WITHOUT_ELEMENT_CONTEXT)
        {
            return false;
        }

        if self
            .parsing_mode
            .intersects(ParsingMode::MEDIA_QUERY_CONDITION)
        {
            return false;
        }

        true
    }

    /// Get the rule type, which assumes that one is available.
    pub fn rule_types(&self) -> CssRuleTypes {
        self.nesting_context.rule_types
    }

    /// Returns whether CSS error reporting is enabled.
    #[inline]
    pub fn error_reporting_enabled(&self) -> bool {
        self.error_reporter.is_some()
    }

    /// Record a CSS parse error with this context’s error reporting.
    pub fn log_css_error(&self, location: SourceLocation, error: ContextualParseError) {
        let error_reporter = match self.error_reporter {
            Some(r) => r,
            None => return,
        };

        error_reporter.report_error(self.url_data, location, error)
    }

    /// Whether we're in a user-agent stylesheet.
    #[inline]
    pub fn in_ua_sheet(&self) -> bool {
        self.stylesheet_origin == Origin::UserAgent
    }

    /// Returns whether chrome-only rules should be parsed.
    #[inline]
    pub fn chrome_rules_enabled(&self) -> bool {
        self.url_data.chrome_rules_enabled() || self.stylesheet_origin != Origin::Author
    }

    /// Whether the parsing mode allows units or functions that are not computationally independent.
    #[inline]
    pub fn allows_computational_dependence(&self) -> bool {
        self.parsing_mode.allows_computational_dependence()
    }

    /// Whether any `<url>` over this `range` is disallowed due to attr()-tainting.
    pub fn disallow_urls_in_range(&self, range: &AttrTaintedRange) -> bool {
        self.attr_tainted_regions
            .should_disallow_urls_in_range(range)
    }
}

/// A trait to abstract parsing of a specified value given a `ParserContext` and
/// CSS input.
///
/// This can be derived on keywords with `#[derive(Parse)]`.
///
/// The derive code understands the following attributes on each of the variants:
///
///  * `#[parse(aliases = "foo,bar")]` can be used to alias a value with another
///    at parse-time.
///
///  * `#[parse(condition = "function")]` can be used to make the parsing of the
///    value conditional on `function`, which needs to fulfill
///    `fn(&ParserContext) -> bool`.
///
///  * `#[parse(parse_fn = "function")]` can be used to specify a function other than Parser::parse
///    for a particular variant.
pub trait Parse: Sized {
    /// Parse a value of this type.
    ///
    /// Returns an error on failure.
    fn parse(context: &ParserContext, input: &mut Parser) -> Result<Self, ParseError>;
}

impl<T> Parse for Vec<T>
where
    T: Parse + OneOrMoreSeparated,
    <T as OneOrMoreSeparated>::S: Separator,
{
    fn parse(context: &ParserContext, input: &mut Parser) -> Result<Self, ParseError> {
        <T as OneOrMoreSeparated>::S::parse(input, |i| T::parse(context, i))
    }
}

impl<T> Parse for Box<T>
where
    T: Parse,
{
    fn parse(context: &ParserContext, input: &mut Parser) -> Result<Self, ParseError> {
        T::parse(context, input).map(Box::new)
    }
}

impl Parse for crate::OwnedStr {
    fn parse(_: &ParserContext, input: &mut Parser) -> Result<Self, ParseError> {
        Ok(input.expect_string()?.as_ref().to_owned().into())
    }
}

impl Parse for UnicodeRange {
    fn parse(_: &ParserContext, input: &mut Parser) -> Result<Self, ParseError> {
        Ok(UnicodeRange::parse(input)?)
    }
}

// VIPER-PATCH(general-enclosed-closed): source text kept to serialize as
// written closes what the end of the input left open.
/// `text`, the source text a parser kept to serialize as written (a
/// `<general-enclosed>`, an `@supports` condition's unknown syntax, its
/// declaration or `selector()`), with the characters that close what the
/// end of the input left open. CSS Syntax 3 closes a block, function,
/// string, comment or URL that the input ends inside, but the source text
/// lacks the closers, so upstream serialized `((` as `(()`, which parsed
/// again as `(())`: the text never settled. With them it settles at once.
/// The rules are those of a custom property's value
/// (`custom_properties::parse_declaration_value_block`), with escaped
/// closing quotes, URL parentheses and backslashes told apart.
pub fn closed_source_text(text: &str) -> String {
    let mut missing = String::new();
    push_missing_closers(&mut Parser::new(text), &mut missing);
    let mut css = text.to_owned();
    // A backslash that escapes the end of a string is dropped (CSS Syntax 3
    // section 4.3.5), so it must not escape the closing quote.
    if missing.starts_with(['"', '\'']) && trailing_backslashes(&css) % 2 == 1 {
        css.pop();
    }
    css.push_str(&missing);
    css
}

/// The characters that close what `input` leaves open at its end, innermost
/// first, pushed onto `missing`.
fn push_missing_closers(input: &mut Parser, missing: &mut String) {
    loop {
        let start = input.position();
        let Ok(token) = input.next_including_whitespace_and_comments() else {
            return;
        };
        let closer = match *token {
            Token::Function(_) | Token::ParenthesisBlock => ")",
            Token::SquareBracketBlock => "]",
            Token::CurlyBracketBlock => "}",
            Token::Comment(_) => {
                let text = input.slice_from(start);
                if text.len() < 4 || !text.ends_with("*/") {
                    missing.push_str(if text.len() > 2 && text.ends_with('*') {
                        "/"
                    } else {
                        "*/"
                    });
                }
                continue;
            },
            Token::QuotedString(_) => {
                let text = input.slice_from(start);
                let quote = text.chars().next().unwrap_or('"');
                if text.len() < 2 || !ends_with_unescaped(text, quote) {
                    missing.push(quote);
                }
                continue;
            },
            Token::Ident(ref value)
            | Token::AtKeyword(ref value)
            | Token::Hash(ref value)
            | Token::IDHash(ref value)
            | Token::UnquotedUrl(ref value)
            | Token::Dimension {
                unit: ref value, ..
            } => {
                let url = matches!(*token, Token::UnquotedUrl(_));
                let escaped_end = value.ends_with('\u{FFFD}');
                let text = input.slice_from(start);
                // A backslash that escapes the end of the input is U+FFFD.
                if escaped_end && trailing_backslashes(text) % 2 == 1 {
                    missing.push('\u{FFFD}');
                }
                if url && !ends_with_unescaped(text, ')') {
                    missing.push(')');
                }
                continue;
            },
            _ => continue,
        };
        let mut inner_end = None;
        let _ = input.parse_nested_block(|input| -> Result<(), ParseError> {
            push_missing_closers(input, missing);
            inner_end = Some(input.position());
            Ok(())
        });
        if inner_end == Some(input.position()) {
            missing.push_str(closer);
        }
    }
}

/// Whether `text` ends with `end` that no backslash escapes.
fn ends_with_unescaped(text: &str, end: char) -> bool {
    text.strip_suffix(end)
        .is_some_and(|before| trailing_backslashes(before) % 2 == 0)
}

/// The number of backslashes `text` ends with.
fn trailing_backslashes(text: &str) -> usize {
    text.len() - text.trim_end_matches('\\').len()
}

// VIPER-PATCH(general-enclosed-closed): the patch's fork tests.
#[cfg(test)]
mod closed_source_text_tests {
    use super::closed_source_text;

    #[test]
    fn source_text_closes_what_the_input_left_open() {
        for (text, closed) in [
            ("((", "(())"),
            ("(a [b {c", "(a [b {c}])"),
            ("f(x", "f(x)"),
            ("(url(a", "(url(a))"),
            ("(url(a\\)", "(url(a\\)))"),
            ("('a", "('a')"),
            ("(\"a\\\"", "(\"a\\\"\")"),
            ("('a\\", "('a')"),
            ("('a\\\\", "('a\\\\')"),
            ("(a /*", "(a /**/)"),
            ("(a /**", "(a /**/)"),
            ("(a /*/", "(a /*/*/)"),
            ("(a\\", "(a\\\u{FFFD})"),
            ("(a\\\\", "(a\\\\)"),
        ] {
            assert_eq!(closed_source_text(text), closed, "{text:?}");
            assert_eq!(closed_source_text(closed), closed, "{closed:?}");
        }
        for text in [
            "",
            "(a)",
            "f(x) [y] {z}",
            "('a') (\"b\")",
            "url(a)",
            "/**/",
            "(a\\))",
        ] {
            assert_eq!(closed_source_text(text), text, "{text:?}");
        }
    }

    #[test]
    fn a_media_list_left_open_settles_in_one_round() {
        use crate::context::QuirksMode;
        use crate::media_queries::MediaList;
        use crate::parser::ParserContext;
        use crate::stylesheets::{CssRuleType, Origin, UrlExtraData};
        use cssparser::Parser;
        use style_traits::{ParsingMode, ToCss};

        let url = UrlExtraData::from(::url::Url::parse("about:blank").unwrap());
        let serialized = |text: &str| {
            let mut context = ParserContext::new(
                Origin::Author,
                &url,
                Some(CssRuleType::Media),
                ParsingMode::DEFAULT,
                QuirksMode::NoQuirks,
                Default::default(),
                None,
                None,
                Default::default(),
            );
            MediaList::parse(&mut context, &mut Parser::new(text)).to_css_string()
        };
        assert_eq!(serialized("(("), "(())");
        for text in [
            "((",
            "(",
            "f(",
            "(a: (b",
            "not (x [",
            "screen and (((",
            "(a) or ('b",
            "(width",
        ] {
            let first = serialized(text);
            assert_eq!(serialized(&first), first, "{text:?}");
        }
    }

    #[test]
    fn a_supports_condition_left_open_settles_in_one_round() {
        use crate::stylesheets::supports_rule::SupportsCondition;
        use cssparser::Parser;
        use style_traits::ToCss;

        let serialized = |text: &str| {
            SupportsCondition::parse(&mut Parser::new(text))
                .map(|condition| condition.to_css_string())
                .ok()
        };
        for text in ["((", "(a: (b", "selector(a[b", "f(x", "(a) or (b: 'c"] {
            let first = serialized(text).unwrap_or_else(|| panic!("{text:?} does not parse"));
            assert_eq!(
                serialized(&first).as_deref(),
                Some(first.as_str()),
                "{text:?}"
            );
        }
    }
}
