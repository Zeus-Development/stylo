/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! VIPER-PATCH(var-parse-memo): the parse of a `var()`-substituted value,
//! remembered for the next element that substitutes the same text.
//!
//! A declaration that references custom properties is substituted and parsed
//! again for every element it applies to (`UnparsedValue::substitute_variables`).
//! The substitution gives a CSS text; parsing that text is a pure function of
//! the text, the longhand (or the shorthand it came from), the declaration's
//! URL data and the quirks mode, the only inputs of the `ParserContext` it is
//! parsed in (origin, rule type and parsing mode are fixed there). So
//! elements that substitute the same text, such as siblings under one parent's
//! custom properties or every sample of a Tailwind rule, can take the first
//! parse's outcome. Since the text is the substitution's result, every input
//! the substitution read (the referenced custom properties' computed values,
//! `env()`, fallbacks) is in the key.
//!
//! The memo is per thread, holds at most [`LIMIT`] entries (it is emptied when
//! full) and is emptied at the start of every traversal
//! ([`start_traversal`]), so no outcome outlives the traversal that parsed it
//! by more than the styles computed on demand before the next one. A text with
//! `attr()`-tainted ranges is never remembered: its taint is a parser input.
//! The URL data is kept in the key (its `Arc`, compared by address), so an
//! address cannot be reused while an entry names it.
//!
//! Builds with debug assertions, and the feature `keep-old-style-checked`,
//! parse a remembered text again and require the same outcome.

use crate::properties::{CSSWideKeyword, LonghandId, PropertyDeclaration, ShorthandId};
#[cfg(feature = "servo")]
use crate::context::QuirksMode;
#[cfg(feature = "servo")]
use crate::stylesheets::UrlExtraData;
#[cfg(feature = "servo")]
use rustc_hash::FxHashMap;
#[cfg(feature = "servo")]
use std::cell::RefCell;

/// The most outcomes a thread keeps.
#[cfg(feature = "servo")]
const LIMIT: usize = 4096;

/// What parsing a substituted text gave.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Outcome {
    /// A CSS-wide keyword.
    Keyword(CSSWideKeyword),
    /// The longhand's declaration, or `None` when the text did not parse.
    Longhand(Option<PropertyDeclaration>),
    /// The shorthand's declarations, or `None` when the text did not parse.
    Shorthand(Option<Vec<PropertyDeclaration>>),
}

#[cfg(feature = "servo")]
#[derive(Eq, PartialEq, Hash)]
struct Key {
    text: Box<str>,
    longhand: LonghandId,
    shorthand: Option<ShorthandId>,
    url: usize,
    quirks: QuirksMode,
}

#[cfg(feature = "servo")]
#[derive(Default)]
struct Memo {
    outcomes: FxHashMap<Key, (Outcome, UrlExtraData)>,
}

#[cfg(feature = "servo")]
thread_local! {
    static MEMO: RefCell<Memo> = RefCell::new(Memo::default());
}

#[cfg(feature = "servo")]
/// Empties this thread's memo: a traversal starts.
pub fn start_traversal() {
    MEMO.with(|m| m.borrow_mut().outcomes.clear());
}

#[cfg(feature = "servo")]
/// The outcome of parsing `text` for `longhand` (from `shorthand`, if any)
/// with `url` and `quirks`: remembered, or `parse`'s, then remembered.
pub(crate) fn outcome(
    text: &str,
    longhand: LonghandId,
    shorthand: Option<ShorthandId>,
    url: &UrlExtraData,
    quirks: QuirksMode,
    parse: impl FnOnce() -> Outcome,
) -> Outcome {
    let key = Key {
        text: text.into(),
        // A shorthand's declarations do not depend on the longhand asked for.
        longhand: if shorthand.is_some() { LonghandId::Display } else { longhand },
        shorthand,
        url: url.0.heap_ptr() as usize,
        quirks,
    };
    let known = MEMO.with(|m| m.borrow().outcomes.get(&key).map(|(o, _)| o.clone()));
    if let Some(known) = known {
        #[cfg(any(debug_assertions, feature = "keep-old-style-checked"))]
        {
            let fresh = parse();
            if fresh != known {
                crate::keep_old_style::checked::mismatch(format!(
                    "remembered parse of {text:?} for {longhand:?} differs: {known:?} against {fresh:?}"
                ));
            }
        }
        return known;
    }
    let parsed = parse();
    MEMO.with(|m| {
        let mut m = m.borrow_mut();
        if m.outcomes.len() >= LIMIT {
            m.outcomes.clear();
        }
        m.outcomes.insert(key, (parsed.clone(), url.clone()));
    });
    parsed
}
