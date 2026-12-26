/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! VIPER-PATCH(lazy-declaration-blocks): a style rule's declarations parsed
//! at their first read instead of with the sheet (PATCHES.md,
//! `lazy-declaration-blocks`).
//!
//! An embedder that holds a sheet's text in an `Arc<str>` parses it as
//! [`SourceText::Shared`]. While that sheet parses, a style rule whose block
//! holds only declarations (no nested rule, no at-rule) is skimmed to its end
//! and kept as a range of that text, which is never copied. The first read of
//! the block parses that range with the context the sheet's parse would have
//! used, so the result is the block an eager parse builds. Deferring needs no
//! error reporter and no sanitization, which see the declarations as the
//! sheet parses; the sheet's use counters do not count a deferred block's
//! properties, so an embedder that reads them parses plain text.
//!
//! The later parse starts at block depth 0 where the eager one ran inside
//! the rule's blocks, so it gets the nesting allowance the eager parse had
//! left: cssparser refuses a block nested `NESTED_BLOCK_LIMIT` deep.
//!
//! A reader that asks every rule of a sheet for one property would parse them
//! all. [`PendingBlock::may_declare`] answers most of them from the text.

use super::{ParsedDeclarations, parse_property_declaration_list};
use crate::context::QuirksMode;
use crate::parser::{NestingContext, ParserContext};
use crate::properties::{LonghandId, LonghandIdSet, PropertyId};
use crate::stylesheets::{Namespaces, Origin, ParseOptions, UrlExtraData};
use cssparser::{Parser, Token};
use servo_arc::Arc;
use std::borrow::Cow;
use style_traits::ParsingMode;

/// cssparser's limit on nested blocks (`Parser::REASONABLE_NESTED_BLOCK_LIMIT`,
/// cssparser 0.38), which an eager parse runs under.
const NESTED_BLOCK_LIMIT: u8 = 75;

/// A sheet's text, as its parse gets it.
#[derive(Clone, Copy)]
pub enum SourceText<'a> {
    /// Text the embedder does not share: every rule parses with the sheet, as
    /// upstream.
    Plain(&'a str),
    /// Text the embedder shares: a style rule's declarations may parse at
    /// their first read, from a share of it.
    Shared(&'a std::sync::Arc<str>),
}

impl<'a> SourceText<'a> {
    /// The text.
    pub fn as_str(self) -> &'a str {
        match self {
            Self::Plain(css) => css,
            Self::Shared(css) => css,
        }
    }
}

impl<'a> From<&'a str> for SourceText<'a> {
    fn from(css: &'a str) -> Self {
        Self::Plain(css)
    }
}

/// A sheet's text and the parts of its parser context that a block's
/// declarations read: shared, immutable, by every block the sheet deferred.
///
/// It shares the embedder's text and copies none; the share ends once every
/// deferred block has parsed or been dropped.
pub struct DeferredSource {
    css: std::sync::Arc<str>,
    origin: Origin,
    url_data: UrlExtraData,
    parsing_mode: ParsingMode,
    quirks_mode: QuirksMode,
    namespaces: Namespaces,
    parse_options: ParseOptions,
}

/// A deferred block: its range of the sheet's text and the nesting context
/// it was found in.
#[derive(Clone)]
pub struct PendingBlock {
    source: Arc<DeferredSource>,
    start: u32,
    end: u32,
    count: u32,
    nesting_context: NestingContext,
    /// The nested blocks the eager parse had left: the limit less the
    /// block's own depth, at least 1 (0 would lift the limit).
    nested_block_limit: u8,
}

impl PendingBlock {
    /// The number of declarations the skim counted (one per top-level `:`),
    /// before shorthands expand.
    pub fn count(&self) -> usize {
        self.count as usize
    }

    /// The block's range of the sheet's text.
    fn css(&self) -> &str {
        let range = self.start as usize..self.end as usize;
        self.source.css.get(range).unwrap_or_default()
    }

    /// Whether the block may declare one of `longhands`, itself, through a
    /// shorthand (`all` included) or by an alias, read from its text. A
    /// declaration's name ends at a `:`, so the names before each are looked
    /// up. Never wrongly `false`: an escape anywhere, which may spell a name
    /// or a `:`'s neighbor, and a comment between a name and its `:` say
    /// `true`, as does a name whose value turns out invalid, or one in a
    /// string, a comment or a URL.
    pub fn may_declare(&self, longhands: &LonghandIdSet) -> bool {
        let css = self.css();
        if css.contains('\\') {
            return true;
        }
        // By bytes: a sheet of custom properties holds thousands of names.
        let bytes = css.as_bytes();
        css.match_indices(':').any(|(colon, _)| {
            let space = |byte: &u8| !matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | b'\x0c');
            let Some(last) = bytes[..colon].iter().rposition(space) else {
                return false;
            };
            if bytes[last] == b'/' {
                return true;
            }
            // The name code points (CSS Syntax 3 section 4.2), every byte of
            // a character beyond ASCII among them, so the name starts at a
            // character; a NUL reads as U+FFFD, which is one.
            let outside = |byte: &u8| {
                !(byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | 0 | 0x80..))
            };
            let start = bytes[..=last].iter().rposition(outside).map_or(0, |at| at + 1);
            let name = css.get(start..=last).unwrap_or_default();
            // A custom property declares no longhand.
            !name.starts_with("--") && self.name_declares(name, longhands)
        })
    }

    /// Whether the property `name` declares one of `longhands`.
    fn name_declares(&self, name: &str, longhands: &LonghandIdSet) -> bool {
        let Ok(id) = PropertyId::parse_unchecked(name, None) else {
            return false;
        };
        let options = &self.source.parse_options;
        let asked = |id: LonghandId| {
            longhands.contains(id) || longhands.contains(options.declared_id(id))
        };
        match id.as_shorthand() {
            Ok(shorthand) => shorthand.longhands().any(asked),
            Err(_) => id.longhand_id().is_some_and(asked),
        }
    }

    /// Parses the range as the sheet's parse would have.
    pub fn parse(&self) -> ParsedDeclarations {
        let source = &*self.source;
        let mut context = ParserContext::new(
            source.origin,
            &source.url_data,
            None,
            source.parsing_mode,
            source.quirks_mode,
            Cow::Borrowed(&source.namespaces),
            /* error_reporter = */ None,
            /* use_counters = */ None,
            /* attr_taint */ Default::default(),
        );
        context.nesting_context = self.nesting_context;
        context.parse_options = source.parse_options;
        let mut input = Parser::new(self.css());
        input.set_nested_block_limit(self.nested_block_limit);
        parse_property_declaration_list(&context, &mut input, &[]).into_parsed()
    }
}

/// The deferral state of one sheet's parse.
pub struct DeferredSheet<'a> {
    css: &'a std::sync::Arc<str>,
    source: Option<Arc<DeferredSource>>,
    /// The block depth of a style rule's contents found now: 1 for a
    /// top-level rule, one more for each enclosing rule.
    depth: u8,
}

/// What [`DeferredSheet::skim`] found in a style rule's block.
pub enum Skimmed {
    /// A block with no declaration: an empty block.
    Empty,
    /// A block of declarations only, kept for a later parse.
    Pending(Box<PendingBlock>),
    /// A block with a nested rule or an at-rule: parse it now. The input is
    /// back at the block's start.
    Eager,
}

impl<'a> DeferredSheet<'a> {
    /// The deferral state of a parse of `text`, when it is shared and
    /// `context` allows it: `text` must be the text the sheet's parser reads.
    pub fn new(text: SourceText<'a>, context: &ParserContext) -> Option<Self> {
        let SourceText::Shared(css) = text else {
            return None;
        };
        let allowed = !context.error_reporting_enabled() && u32::try_from(css.len()).is_ok();
        allowed.then_some(Self {
            css,
            source: None,
            depth: 1,
        })
    }

    /// Notes that the parse entered a rule's block.
    pub fn enter(&mut self) {
        self.depth = self.depth.saturating_add(1);
    }

    /// Notes that the parse left a rule's block.
    pub fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    /// Skims a style rule's block, `input` at its start, with `context` the
    /// rule's context, its nesting context already holding the style rule.
    pub fn skim(&mut self, input: &mut Parser, context: &ParserContext) -> Skimmed {
        if self.depth >= NESTED_BLOCK_LIMIT {
            return Skimmed::Eager;
        }
        let state = input.state();
        let start = input.position().byte_index();
        let mut count = 0u32;
        loop {
            match input.next() {
                Ok(&Token::Colon) => count += 1,
                Ok(&Token::CurlyBracketBlock) | Ok(&Token::AtKeyword(_)) => {
                    input.reset(&state);
                    return Skimmed::Eager;
                },
                Ok(_) => {},
                Err(_) => break,
            }
        }
        if count == 0 {
            return Skimmed::Empty;
        }
        let end = input.position().byte_index();
        let (Ok(start), Ok(end)) = (u32::try_from(start), u32::try_from(end)) else {
            input.reset(&state);
            return Skimmed::Eager;
        };
        let css = self.css;
        let source = self
            .source
            .get_or_insert_with(|| {
                Arc::new(DeferredSource {
                    css: css.clone(),
                    origin: context.stylesheet_origin,
                    url_data: context.url_data.clone(),
                    parsing_mode: context.parsing_mode,
                    quirks_mode: context.quirks_mode,
                    namespaces: context.namespaces.clone().into_owned(),
                    parse_options: context.parse_options,
                })
            })
            .clone();
        Skimmed::Pending(Box::new(PendingBlock {
            source,
            start,
            end,
            count,
            nesting_context: context.nesting_context,
            nested_block_limit: NESTED_BLOCK_LIMIT - self.depth,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::SourceText;
    use crate::context::QuirksMode;
    use crate::error_reporting::ParseErrorReporter;
    use crate::properties::{
        LonghandId, LonghandIdSet, NonCustomPropertyId, PropertyDeclarationBlock,
        PropertyDeclarationId,
    };
    use crate::shared_lock::{Locked, SharedRwLock, SharedRwLockReadGuard};
    use crate::stylesheets::{
        AllowImportRules, CssRule, Origin, ParseOptions, StylesheetContents, UrlExtraData,
    };
    use cssparser::ToCss;
    use servo_arc::Arc;

    type Block = Arc<Locked<PropertyDeclarationBlock>>;

    /// Rules covering what a block may hold: shorthands, `!important`,
    /// overrides, custom properties and `var()`, URLs, invalid declarations,
    /// empty and comment-only blocks, group rules, and a nested rule, whose
    /// block parses eagerly while its own nested rule's defers.
    const CORPUS: &str = r#"
        .a { color: red; margin: 1px 2px; color: blue }
        .b { color: red !important; color: blue; --x: { a }; }
        .c { background: url(img.png) no-repeat; --y: 3px; width: calc(var(--y) * 2) }
        .d { *zoom: 1; color: red blue; display: ; float: left; }
        .e {}
        .f { /* only a comment */ }
        .g { junk without colon }
        @media (min-width: 1px) { .h { padding: 0 !important } }
        @supports (display: grid) { @layer l { .i { grid-template-columns: repeat(2, 1fr) } } }
        .j { color: red; &:hover { color: blue } font-size: 2px }
        @container (width > 1px) { .k { inset: 0 } }
        @scope (.s) { .l { border: 1px solid } }
        @starting-style { .m { opacity: 0 } }
    "#;

    fn sheet(css: &str, defer: bool, lock: &SharedRwLock) -> Arc<StylesheetContents> {
        if defer {
            return parse(SourceText::Shared(&css.into()), None, lock);
        }
        parse(css.into(), None, lock)
    }

    fn parse(
        text: SourceText,
        reporter: Option<&dyn ParseErrorReporter>,
        lock: &SharedRwLock,
    ) -> Arc<StylesheetContents> {
        StylesheetContents::from_str_with_options(
            text,
            UrlExtraData::from(::url::Url::parse("about:blank").unwrap()),
            Origin::Author,
            lock,
            None,
            reporter,
            QuirksMode::NoQuirks,
            AllowImportRules::Yes,
            None,
            ParseOptions::default(),
        )
    }

    /// A block, keyed by its rule's selectors (`nested` for nested
    /// declarations), and, for an eager parse's block, whether the deferral
    /// rule takes it: a style rule with no nested rule whose block declares
    /// something.
    type Entry = (String, Block, bool);

    /// Every block of `rules` and their descendants, in source order; `eager`
    /// when the parse was eager, as judging a block reads it.
    fn collect(
        rules: &[CssRule],
        guard: &SharedRwLockReadGuard,
        eager: bool,
        out: &mut Vec<Entry>,
    ) {
        for rule in rules {
            match rule {
                CssRule::Style(rule) => {
                    let rule = rule.read_with(guard);
                    let deferrable =
                        eager && rule.rules.is_none() && !rule.block.read_with(guard).is_empty();
                    out.push((
                        rule.selectors.to_css_string(),
                        rule.block.clone(),
                        deferrable,
                    ));
                },
                CssRule::NestedDeclarations(rule) => {
                    out.push(("nested".into(), rule.read_with(guard).block.clone(), false));
                },
                _ => {},
            }
            collect(rule.children(guard), guard, eager, out);
        }
    }

    /// Every block of `contents`, none of them read.
    fn blocks(contents: &StylesheetContents, guard: &SharedRwLockReadGuard) -> Vec<Entry> {
        let mut out = Vec::new();
        collect(&contents.rules.read_with(guard).0, guard, false, &mut out);
        out
    }

    fn css(block: &PropertyDeclarationBlock) -> String {
        let mut text = String::new();
        block.to_css(&mut text).unwrap();
        text
    }

    /// Each block of `css` read from a deferring parse equals the eager
    /// parse's, by value and serialization; returns the keys of the blocks
    /// the deferral rule takes in the eager parse, and of those the deferring
    /// parse deferred.
    fn compare(css_text: &str) -> (Vec<String>, Vec<String>) {
        let lock = SharedRwLock::new();
        let (eager, lazy) = (sheet(css_text, false, &lock), sheet(css_text, true, &lock));
        let guard = lock.read();
        let mut eager_blocks = Vec::new();
        collect(
            &eager.rules.read_with(&guard).0,
            &guard,
            true,
            &mut eager_blocks,
        );
        let (eager, lazy) = (eager_blocks, blocks(&lazy, &guard));
        assert_eq!(eager.len(), lazy.len());
        let deferrable = eager
            .iter()
            .filter(|(_, _, deferrable)| *deferrable)
            .map(|(key, _, _)| key.clone())
            .collect();
        let mut deferred = Vec::new();
        for ((eager_key, eager, _), (lazy_key, lazy, _)) in eager.iter().zip(&lazy) {
            assert_eq!(eager_key, lazy_key);
            let (eager, lazy) = (eager.read_with(&guard), lazy.read_with(&guard));
            assert!(!eager.is_deferred(), "{eager_key}");
            if lazy.is_deferred() {
                deferred.push(lazy_key.clone());
            }
            assert_eq!(css(eager), css(lazy), "{eager_key}");
            assert!(*eager == *lazy, "{eager_key}");
            assert!(!lazy.is_deferred() && lazy.pending.lock().is_none());
        }
        (deferrable, deferred)
    }

    #[test]
    fn a_deferred_block_reads_as_the_eager_block() {
        // The eager parse's style rules with no nested rule and a non-empty
        // block defer, but for `.b`, whose custom property holds braces,
        // which the parsed block does not show. A group rule the build
        // leaves disabled drops its rules from both parses alike.
        let (deferrable, deferred) = compare(CORPUS);
        let expected: Vec<_> = deferrable.into_iter().filter(|key| key != ".b").collect();
        assert!(expected.len() >= 7, "{expected:?}");
        assert_eq!(deferred, expected);
    }

    #[test]
    fn a_deferred_block_keeps_the_nesting_allowance_of_the_eager_parse() {
        let mut lengths = Vec::new();
        for depth in 60..80 {
            let value = format!("{}1px{}", "calc(".repeat(depth), ")".repeat(depth));
            let text =
                format!("@media all {{ @supports (color: red) {{ .x {{ width: {value} }} }} }}");
            assert_eq!(compare(&text).1, [".x"]);
            let lock = SharedRwLock::new();
            let contents = sheet(&text, true, &lock);
            let guard = lock.read();
            lengths.push(blocks(&contents, &guard)[0].1.read_with(&guard).len());
        }
        // The range crosses the limit: some values parse, the deeper do not.
        assert!(lengths.contains(&1) && lengths.contains(&0), "{lengths:?}");
    }

    #[test]
    fn counting_and_clearing_a_deferred_block_parse_nothing() {
        let lock = SharedRwLock::new();
        let contents = sheet(
            ".a { color: red; margin: 1px 2px; color: blue }",
            true,
            &lock,
        );
        let block = {
            let guard = lock.read();
            blocks(&contents, &guard).remove(0).1
        };
        {
            let guard = lock.read();
            let block = block.read_with(&guard);
            assert_eq!(block.declaration_count_hint(), 3);
            assert!(block.is_deferred());
        }
        let mut guard = lock.write();
        let block = block.write_with(&mut guard);
        block.clear();
        assert!(block.is_empty() && block.pending.lock().is_none());
    }

    #[test]
    fn a_deferred_blocks_copy_stays_deferred_and_apart() {
        let lock = SharedRwLock::new();
        let contents = sheet(".a { color: red; margin: 1px 2px }", true, &lock);
        let guard = lock.read();
        let copied = contents.deep_clone(&lock, None, &guard);
        let block = blocks(&contents, &guard).remove(0).1;
        let copy = blocks(&copied, &guard).remove(0).1;
        let (block, copy) = (block.read_with(&guard), copy.read_with(&guard));
        assert!(block.is_deferred() && copy.is_deferred());
        // Reading one parses that one only, and both read the same.
        assert_eq!(copy.len(), 5);
        assert!(block.is_deferred());
        assert!(*block == *copy);
        // A parsed block's copy is parsed.
        assert!(!block.clone().is_deferred());
    }

    #[test]
    fn threads_reading_a_deferred_block_at_once_see_one_parse() {
        fn send_sync<T: Send + Sync>() {}
        send_sync::<PropertyDeclarationBlock>();
        let lock = SharedRwLock::new();
        let contents = sheet(".a { color: red; margin: 1px 2px }", true, &lock);
        let guard = lock.read();
        let block = blocks(&contents, &guard).remove(0).1;
        let block = block.read_with(&guard);
        let lengths: Vec<usize> = std::thread::scope(|scope| {
            let readers: Vec<_> = (0..4).map(|_| scope.spawn(|| block.len())).collect();
            readers
                .into_iter()
                .map(|reader| reader.join().unwrap())
                .collect()
        });
        assert_eq!(lengths, [5; 4]);
    }

    #[test]
    fn a_deferring_sheet_shares_its_text_until_its_last_block_parses() {
        let text: std::sync::Arc<str> = ".a { color: red } .b { margin: 0 } .c { top: 0 }".into();
        let lock = SharedRwLock::new();
        let contents = parse(SourceText::Shared(&text), None, &lock);
        // One share for the whole sheet, and no copy.
        assert_eq!(std::sync::Arc::strong_count(&text), 2);
        let guard = lock.read();
        let copied = contents.deep_clone(&lock, None, &guard);
        let mut blocks = blocks(&contents, &guard);
        blocks.extend(self::blocks(&copied, &guard));
        assert_eq!(blocks.len(), 6);
        for (at, (_, block, _)) in blocks.iter().enumerate() {
            assert_eq!(std::sync::Arc::strong_count(&text), 2, "{at}");
            assert!(!block.read_with(&guard).is_empty());
        }
        assert_eq!(std::sync::Arc::strong_count(&text), 1);
    }

    fn set(longhands: &[LonghandId]) -> LonghandIdSet {
        let mut set = LonghandIdSet::new();
        longhands.iter().for_each(|id| set.insert(*id));
        set
    }

    /// Which of the blocks of `css` may declare one of `longhands`, none
    /// parsed by the question.
    fn asked(css: &str, longhands: &[LonghandId]) -> Vec<bool> {
        let lock = SharedRwLock::new();
        let contents = sheet(css, true, &lock);
        let guard = lock.read();
        let set = set(longhands);
        let blocks = blocks(&contents, &guard);
        let mut answers = Vec::new();
        for (key, block, _) in &blocks {
            let block = block.read_with(&guard);
            let answer = block.may_declare(&set);
            assert!(block.is_deferred(), "{key}");
            // Never a wrong no, and exact once parsed.
            let declares = (longhands.iter()).any(|&id| block.contains(PropertyDeclarationId::Longhand(id)));
            assert!(answer || !declares, "{key}");
            assert_eq!(block.may_declare(&set), declares, "{key}");
            answers.push(answer);
        }
        answers
    }

    #[test]
    fn a_deferred_block_tells_from_its_text_what_it_may_declare() {
        let transition = [LonghandId::TransitionDuration, LonghandId::TransitionDelay];
        for (declarations, expected) in [
            ("transition-duration: 1s", true),
            ("color: red; TRANSITION\t: all 1s", true),
            ("transition:all 1s!important", true),
            ("-webkit-transition: color 1s", true),
            ("-webkit-transition-delay\n: 1s", true),
            ("color:red;all:unset", true),
            // An escape, a comment before the colon.
            ("t\\72 ansition: all 1s", true),
            ("color: red; \\61ll: unset", true),
            ("transition/* : */: all 1s", true),
            ("transition /* a */ : all 1s", true),
            ("/* a */transition: all 1s", true),
            // An invalid value, and text that only looks like it: a parse.
            ("transition: 1s 1s 1s", true),
            ("--a: 'x;transition: b'", true),
            // Other names, and values that name it.
            ("word-break: break-all; user-select: all", false),
            ("will-change: transition; color: red", false),
            ("transition-property: color", false),
            ("--transition: 1s", false),
            ("xall: unset; transitions: 1s; tr\u{e4}nsition: 1s", false),
            ("content: 'transition'; color: red /* transition */", false),
            ("background: url(a:transition)", false),
        ] {
            let css = format!(".a {{ {declarations} }}");
            assert_eq!(asked(&css, &transition), [expected], "{declarations}");
        }
        let css = "@media all { .a { transition: all 1s } .b { color: red } } .c { top: 0 }";
        assert_eq!(asked(css, &transition), [true, false, false]);
    }

    /// Every property's own name, shorthands and aliases included, says yes
    /// for each longhand it declares.
    #[test]
    fn every_property_name_says_what_it_declares() {
        let mut names = 0;
        for id in NonCustomPropertyId::iter() {
            let property = id.to_property_id();
            if !property.enabled_for_all_content() {
                continue;
            }
            let css = format!(".a {{ {}: inherit }}", id.name());
            let lock = SharedRwLock::new();
            let contents = sheet(&css, true, &lock);
            let guard = lock.read();
            let block = blocks(&contents, &guard).remove(0).1;
            let copy = block.read_with(&guard).clone();
            let parsed = block.read_with(&guard);
            for declaration in parsed.declarations() {
                let longhand = declaration.id().as_longhand().unwrap();
                assert!(copy.may_declare(&set(&[longhand])), "{css} {longhand:?}");
                names += 1;
            }
            assert!(copy.is_deferred());
        }
        assert!(names > 400, "{names}");
    }

    #[test]
    fn a_parse_with_an_error_reporter_or_of_plain_text_defers_nothing() {
        struct Reporter;
        impl ParseErrorReporter for Reporter {
            fn report_error(
                &self,
                _: &UrlExtraData,
                _: cssparser::SourceLocation,
                _: crate::error_reporting::ContextualParseError,
            ) {
            }
        }
        let lock = SharedRwLock::new();
        let text = ".a { color: red }".into();
        let reported = parse(SourceText::Shared(&text), Some(&Reporter), &lock);
        let plain = sheet(".a { color: red }", false, &lock);
        let guard = lock.read();
        for contents in [&reported, &plain] {
            assert!(
                !blocks(contents, &guard)[0]
                    .1
                    .read_with(&guard)
                    .is_deferred()
            );
        }
    }
}
