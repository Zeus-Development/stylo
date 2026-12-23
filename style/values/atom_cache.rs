/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! VIPER-PATCH(atom-cache): the atoms a sheet's parse builds from text,
//! looked up first in a small per-thread cache.
//!
//! `string_cache`'s `Atom::from(&str)` hashes the whole string (phf's
//! SipHash) to probe the static set and, for any other string, takes the
//! process-wide dynamic set's lock. A sheet names the same classes, ids,
//! tags and custom properties many times, so while a sheet is parsed
//! ([`Scope`]) each thread keeps the atoms it built in 512 direct-mapped
//! slots, keyed by a cheap hash of the text and checked against the atom's
//! own text. A hit is the atom `string_cache` would return (one atom per
//! string), so nothing a sheet holds changes.
//!
//! The cache lives only inside a sheet's parse: when the outermost scope
//! ends, every slot it filled is cleared and its atoms dropped, so no name
//! of one page's sheets outlives that parse in the cache, and nothing
//! crosses from one session to the next. Outside a scope (style
//! attributes, CSSOM edits) atoms are built as upstream builds them.

use std::cell::{Cell, RefCell};
use std::thread::LocalKey;

use string_cache::{Atom, StaticAtomSet};

/// The slots per cache: a power of two.
const SLOTS: usize = 512;

/// A filled slot: the name's hash and its atom.
type Entry<Set> = Option<(u64, Atom<Set>)>;

/// One atom set's slots and the ones a scope filled.
pub struct Cache<Set: StaticAtomSet> {
    slots: Box<[Entry<Set>]>,
    used: Vec<u16>,
}

impl<Set: StaticAtomSet> Cache<Set> {
    fn new() -> Self {
        Self {
            slots: (0..SLOTS).map(|_| None).collect(),
            used: Vec::new(),
        }
    }

    fn atom(&mut self, text: &str) -> Atom<Set> {
        let hash = hash(text);
        let at = (hash as usize) & (SLOTS - 1);
        if let Some((kept, atom)) = &self.slots[at]
            && *kept == hash
            && &**atom == text
        {
            return atom.clone();
        }
        let atom = Atom::from(text);
        if self.slots[at].is_none() {
            self.used.push(at as u16);
        }
        self.slots[at] = Some((hash, atom.clone()));
        atom
    }

    fn clear(&mut self) {
        for at in self.used.drain(..) {
            self.slots[at as usize] = None;
        }
    }

    #[cfg(test)]
    fn held(&self) -> usize {
        self.slots.iter().filter(|slot| slot.is_some()).count()
    }
}

/// FxHash's multiply-rotate over the bytes: enough to spread names over the
/// slots, as every hit is checked against the atom's text.
fn hash(text: &str) -> u64 {
    let mut hash: u64 = 0;
    for byte in text.bytes() {
        hash = (hash.rotate_left(5) ^ u64::from(byte)).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    hash
}

/// A thread's cache of one set, made at its first use inside a scope.
pub type Slot<Set> = RefCell<Option<Cache<Set>>>;

thread_local! {
    /// How many scopes this thread is inside.
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    static IDENTS: Slot<stylo_atoms::AtomStaticSet> = const { RefCell::new(None) };
    static LOCAL_NAMES: Slot<web_atoms::LocalNameStaticSet> = const { RefCell::new(None) };
}

/// An atom set with a cache: classes, ids, custom property names (the
/// default set) and local names. Namespaces and prefixes go straight to
/// `string_cache`: a sheet names few of them.
pub trait CachedAtomSet: StaticAtomSet + Sized + 'static {
    /// The thread's cache of this set, if it has one.
    fn cache() -> Option<&'static LocalKey<Slot<Self>>>;
}

impl CachedAtomSet for stylo_atoms::AtomStaticSet {
    fn cache() -> Option<&'static LocalKey<Slot<Self>>> {
        Some(&IDENTS)
    }
}

impl CachedAtomSet for web_atoms::LocalNameStaticSet {
    fn cache() -> Option<&'static LocalKey<Slot<Self>>> {
        Some(&LOCAL_NAMES)
    }
}

impl CachedAtomSet for web_atoms::NamespaceStaticSet {
    fn cache() -> Option<&'static LocalKey<Slot<Self>>> {
        None
    }
}

impl CachedAtomSet for web_atoms::PrefixStaticSet {
    fn cache() -> Option<&'static LocalKey<Slot<Self>>> {
        None
    }
}

/// The atom of `text`: from the thread's cache inside a sheet's parse,
/// else as `string_cache` builds it.
pub fn atom<Set: CachedAtomSet>(text: &str) -> Atom<Set> {
    match Set::cache() {
        Some(cache) if DEPTH.with(Cell::get) > 0 => {
            cache.with(|slot| slot.borrow_mut().get_or_insert_with(Cache::new).atom(text))
        },
        _ => Atom::from(text),
    }
}

/// A sheet's parse: while one is alive on a thread, that thread's atoms
/// come through its caches; when the outermost ends, they are cleared.
pub struct Scope(());

impl Scope {
    /// Enters a scope on this thread.
    pub fn enter() -> Self {
        DEPTH.with(|depth| depth.set(depth.get() + 1));
        Scope(())
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        let left = DEPTH.with(|depth| {
            let left = depth.get().saturating_sub(1);
            depth.set(left);
            left
        });
        if left == 0 {
            clear(&IDENTS);
            clear(&LOCAL_NAMES);
        }
    }
}

fn clear<Set: StaticAtomSet>(cache: &'static LocalKey<Slot<Set>>) {
    cache.with(|slot| {
        if let Some(cache) = slot.borrow_mut().as_mut() {
            cache.clear();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{IDENTS, LOCAL_NAMES, Scope, atom};
    use string_cache::Atom;

    type Ident = Atom<stylo_atoms::AtomStaticSet>;
    type Local = Atom<web_atoms::LocalNameStaticSet>;

    fn held() -> usize {
        IDENTS.with(|slot| slot.borrow().as_ref().map_or(0, |cache| cache.held()))
            + LOCAL_NAMES.with(|slot| slot.borrow().as_ref().map_or(0, |cache| cache.held()))
    }

    #[test]
    fn a_cached_atom_is_the_atom_string_cache_builds() {
        let names = [
            "div",
            "a",
            "k5771-only-here",
            "Foo",
            "foo",
            "é-ñ",
            "ÉCOLE",
            "x".repeat(40).leak(),
        ];
        let _scope = Scope::enter();
        for name in names {
            let plain: Ident = Atom::from(name);
            let first: Ident = atom(name);
            let second: Ident = atom(name);
            assert_eq!(first, plain, "{name}");
            assert_eq!(second, plain, "{name}");
            assert_eq!(&*second, name);
            let local: Local = atom(name);
            assert_eq!(local, Local::from(name), "{name}");
        }
        assert_ne!(
            atom::<stylo_atoms::AtomStaticSet>("Foo"),
            atom::<stylo_atoms::AtomStaticSet>("foo")
        );
    }

    #[test]
    fn names_that_share_a_slot_keep_their_own_atoms() {
        let _scope = Scope::enter();
        let names: Vec<String> = (0..2000).map(|i| format!("n{i}")).collect();
        for name in &names {
            let _: Ident = atom(name);
        }
        for name in &names {
            assert_eq!(&*atom::<stylo_atoms::AtomStaticSet>(name), name.as_str());
        }
    }

    #[test]
    fn the_end_of_the_outermost_scope_drops_every_cached_atom() {
        {
            let outer = Scope::enter();
            {
                let _inner = Scope::enter();
                let _: Ident = atom("k5771-dropped-after-the-sheet");
                let _: Local = atom("k5771-local-dropped");
            }
            assert!(held() >= 2, "an inner scope's end keeps the outer's atoms");
            drop(outer);
        }
        assert_eq!(held(), 0);
    }

    #[test]
    fn outside_a_scope_nothing_is_cached() {
        let _: Ident = atom("k5771-outside");
        assert_eq!(held(), 0);
    }
}
