/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! VIPER-PATCH(var-parse-memo): the parse of a `var()`-substituted value,
//! remembered for the next element that substitutes the same text in the
//! same traversal.
//!
//! A declaration that references custom properties is substituted and parsed
//! again for every element it applies to (`UnparsedValue::substitute_variables`).
//! The substitution gives a CSS text; parsing that text is a pure function of
//! the text, the longhand (or the shorthand it came from), the declaration's
//! URL data and the quirks mode, the only inputs of the `ParserContext` it is
//! parsed in (origin, rule type and parsing mode are fixed there). So
//! elements that substitute the same text, such as siblings under one parent's
//! custom properties, can take the first parse's outcome. Since the text is
//! the substitution's result, every input the substitution read (the
//! referenced custom properties' computed values, `env()`, fallbacks) is in
//! the key.
//!
//! The memo lives for one traversal ([`Traversal`]): its end, unwinding
//! included, frees the outcomes and their storage, so nothing of it stays
//! resident between traversals. Outside a traversal (styles computed on
//! demand) and on a thread pool's workers every text is parsed. During one it
//! holds at most [`MAX_OUTCOMES`] outcomes of texts of at most [`MAX_TEXT`]
//! bytes; the others are parsed each time. A text with `attr()`-tainted
//! ranges is never remembered: its taint is a parser input. The URL data is
//! kept beside the outcome, so its address cannot be reused while an entry
//! names it.
//!
//! An outcome is shared, never copied: the memo and each cascade that uses it
//! hold the one parse. A deep copy costs the allocations of a parse, and each
//! type of value has its own `clone`, in code that nothing else touches.
//!
//! Builds with debug assertions, and the feature `keep-old-style-checked`,
//! parse a remembered text again and require the same outcome.

use crate::context::QuirksMode;
use crate::properties::{CSSWideKeyword, LonghandId, PropertyDeclaration, ShorthandId};
use crate::stylesheets::UrlExtraData;
use rustc_hash::FxHashMap;
use smallvec::SmallVec;
use std::cell::RefCell;
use std::marker::PhantomData;
use std::rc::Rc;

/// The most outcomes a traversal remembers.
pub const MAX_OUTCOMES: usize = 1024;

/// The longest text remembered, in bytes.
pub const MAX_TEXT: usize = 512;

/// What parsing a substituted text gave.
#[derive(Debug, PartialEq)]
pub(crate) enum Outcome {
    /// A CSS-wide keyword.
    Keyword(CSSWideKeyword),
    /// The longhand's declaration, or `None` when the text did not parse.
    Longhand(Option<PropertyDeclaration>),
    /// The shorthand's declarations, or `None` when the text did not parse.
    Shorthand(Option<Vec<PropertyDeclaration>>),
}

impl Outcome {
    /// The shorthand's declaration at `index`, or the longhand's at 0.
    pub(crate) fn declaration(&self, index: usize) -> Option<&PropertyDeclaration> {
        match self {
            Self::Keyword(_) => None,
            Self::Longhand(declaration) => declaration.as_ref().filter(|_| index == 0),
            Self::Shorthand(declarations) => declarations.as_ref()?.get(index),
        }
    }
}

/// What a text was parsed as.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Property {
    Longhand(LonghandId),
    /// A shorthand's declarations do not depend on the longhand asked for.
    Shorthand(ShorthandId),
}

struct Entry {
    property: Property,
    quirks: QuirksMode,
    url: UrlExtraData,
    outcome: Rc<Outcome>,
}

#[derive(Default)]
struct Memo {
    by_text: FxHashMap<Box<str>, SmallVec<[Entry; 1]>>,
    outcomes: usize,
}

thread_local! {
    /// The running traversal's memo; `None` outside one.
    static MEMO: RefCell<Option<Memo>> = const { RefCell::new(None) };
}

/// The calling thread's traversal, for as long as this lives: the texts parsed
/// meanwhile are remembered, and forgotten when it drops. One inside another
/// uses the outer one's memo.
#[must_use]
pub struct Traversal {
    outermost: bool,
    /// The memo is the thread's, so this stays on it.
    thread: PhantomData<*const ()>,
}

impl Traversal {
    /// Starts one.
    pub fn enter() -> Self {
        let outermost = MEMO.with(|memo| {
            let mut memo = memo.borrow_mut();
            let outermost = memo.is_none();
            memo.get_or_insert_with(Memo::default);
            outermost
        });
        Self {
            outermost,
            thread: PhantomData,
        }
    }
}

impl Drop for Traversal {
    fn drop(&mut self) {
        if self.outermost {
            // Dropped outside the borrow, with its storage.
            let memo = MEMO.with(|memo| memo.borrow_mut().take());
            drop(memo);
        }
    }
}

/// How many outcomes the calling thread remembers: `None` outside a traversal,
/// where it holds no storage either. For an embedder's tests.
pub fn remembered() -> Option<usize> {
    MEMO.with(|memo| memo.borrow().as_ref().map(|memo| memo.outcomes))
}

/// The outcome of parsing `text` for `longhand` (from `shorthand`, if any)
/// with `url` and `quirks`: the running traversal's, or `parse`'s, which it
/// then remembers.
pub(crate) fn outcome(
    text: &str,
    longhand: LonghandId,
    shorthand: Option<ShorthandId>,
    url: &UrlExtraData,
    quirks: QuirksMode,
    parse: impl Fn() -> Outcome,
) -> Rc<Outcome> {
    if text.len() > MAX_TEXT {
        return Rc::new(parse());
    }
    let property = shorthand.map_or(Property::Longhand(longhand), Property::Shorthand);
    let same = |entry: &&Entry| {
        entry.property == property && entry.quirks == quirks && same_url(&entry.url, url)
    };
    let known = MEMO.with(|memo| {
        let memo = memo.borrow();
        let entries = memo.as_ref()?.by_text.get(text)?;
        entries.iter().find(same).map(|entry| entry.outcome.clone())
    });
    if let Some(known) = known {
        #[cfg(all(
            feature = "servo",
            any(debug_assertions, feature = "keep-old-style-checked")
        ))]
        {
            let fresh = parse();
            if fresh != *known {
                crate::keep_old_style::checked::mismatch(format!(
                    "remembered parse of {text:?} for {longhand:?} differs: {known:?} against {fresh:?}"
                ));
            }
        }
        return known;
    }
    let parsed = Rc::new(parse());
    MEMO.with(|memo| {
        let mut memo = memo.borrow_mut();
        let Some(memo) = memo.as_mut().filter(|memo| memo.outcomes < MAX_OUTCOMES) else {
            return;
        };
        memo.outcomes += 1;
        memo.by_text.entry(text.into()).or_default().push(Entry {
            property,
            quirks,
            url: url.clone(),
            outcome: parsed.clone(),
        });
    });
    parsed
}

/// Whether `a` and `b` are one allocation: equal URLs in two are parsed twice.
fn same_url(a: &UrlExtraData, b: &UrlExtraData) -> bool {
    #[cfg(feature = "servo")]
    return servo_arc::Arc::ptr_eq(&a.0, &b.0);
    #[cfg(not(feature = "servo"))]
    return a == b;
}

#[cfg(all(test, feature = "servo"))]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn url(text: &str) -> UrlExtraData {
        UrlExtraData::from(url::Url::parse(text).expect("a URL"))
    }

    /// Parses `text` through the memo; whether `parse` ran for a new text.
    fn ask(text: &str, longhand: LonghandId, url: &UrlExtraData, quirks: QuirksMode) -> bool {
        let before = remembered();
        let ran = Cell::new(0);
        let answer = outcome(text, longhand, None, url, quirks, || {
            ran.set(ran.get() + 1);
            Outcome::Keyword(CSSWideKeyword::Inherit)
        });
        assert_eq!(*answer, Outcome::Keyword(CSSWideKeyword::Inherit));
        assert!(ran.get() <= 1, "parsed once at most");
        remembered() != before
    }

    #[test]
    fn a_traversal_s_end_forgets_every_outcome_and_its_storage() {
        let url = url("https://a.test/");
        assert_eq!(remembered(), None);
        assert!(!ask("1px", LonghandId::Width, &url, QuirksMode::NoQuirks));
        assert_eq!(remembered(), None, "nothing is remembered outside one");
        {
            let _outer = Traversal::enter();
            assert_eq!(remembered(), Some(0));
            assert!(ask("1px", LonghandId::Width, &url, QuirksMode::NoQuirks));
            drop(Traversal::enter());
            assert_eq!(remembered(), Some(1), "an inner one keeps the outer's");
        }
        // `None`: the map and its buckets are gone, not only emptied.
        assert_eq!(remembered(), None);
        let unwound = std::panic::catch_unwind(|| {
            let _traversal = Traversal::enter();
            panic!("a panic during a traversal");
        });
        assert!(unwound.is_err());
        assert_eq!(remembered(), None);
    }

    #[test]
    fn every_input_of_the_parse_is_in_the_key() {
        let (a, b) = (url("https://a.test/"), url("https://b.test/"));
        let _traversal = Traversal::enter();
        assert!(ask("red", LonghandId::Color, &a, QuirksMode::NoQuirks));
        assert!(!ask("red", LonghandId::Color, &a, QuirksMode::NoQuirks));
        assert!(ask("blue", LonghandId::Color, &a, QuirksMode::NoQuirks));
        assert!(ask("red", LonghandId::Width, &a, QuirksMode::NoQuirks));
        assert!(ask("red", LonghandId::Color, &b, QuirksMode::NoQuirks));
        assert!(ask("red", LonghandId::Color, &a, QuirksMode::Quirks));
        assert_eq!(remembered(), Some(5));
    }

    #[test]
    fn a_remembered_outcome_is_the_first_parse_itself() {
        let url = url("https://a.test/");
        let ask = || {
            outcome(
                "none",
                LonghandId::Width,
                None,
                &url,
                QuirksMode::NoQuirks,
                || Outcome::Longhand(None),
            )
        };
        let alone = ask();
        assert_eq!(Rc::strong_count(&alone), 1, "nothing else holds it");
        let _traversal = Traversal::enter();
        let first = ask();
        assert!(Rc::ptr_eq(&first, &ask()), "shared, not copied");
        assert_eq!(first.declaration(0), None);
    }

    #[test]
    fn it_holds_a_bounded_number_of_bounded_texts() {
        let url = url("https://a.test/");
        let _traversal = Traversal::enter();
        let long = "x".repeat(MAX_TEXT + 1);
        assert!(!ask(&long, LonghandId::Width, &url, QuirksMode::NoQuirks));
        for n in 0..MAX_OUTCOMES {
            assert!(ask(
                &n.to_string(),
                LonghandId::Width,
                &url,
                QuirksMode::NoQuirks
            ));
        }
        assert!(!ask(
            "one more",
            LonghandId::Width,
            &url,
            QuirksMode::NoQuirks
        ));
        assert_eq!(remembered(), Some(MAX_OUTCOMES));
    }
}
