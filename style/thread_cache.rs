/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! VIPER-PATCH(thread-cache-release): the per-thread caches a traversal
//! reuses (the bloom filter and the style-sharing cache), kept so that an
//! embedder can give them back while its threads are idle, and so that a
//! thread's exit frees its own.
//!
//! Each thread that takes a cache owns a slot for it, which its
//! thread-local holds strongly and a process registry holds weakly. A take
//! moves the cache out of the slot (making it when the slot is empty) and
//! its guard puts it back when dropped. So a cache in use is never in its
//! slot, and [`release_idle`] (from any thread) frees only the caches no
//! traversal holds. The thread-local's destructor drops the thread's slots,
//! and with them their caches; the registry drops the entries of exited
//! threads at each registration and each walk, so it holds at most one
//! entry per live thread and cache.
//!
//! Upstream leaks both caches once per thread that styles, because a
//! thread pool's workers may not run thread-local destructors. Viper styles
//! on its own threads, which do; a thread that never runs them keeps its
//! caches until [`release_idle`] frees them, as before.

#![deny(missing_docs)]

use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

/// One thread's slot for a cache of type `T`: empty until the first take,
/// while a take holds the cache, and after a release.
pub(crate) struct Slot<T> {
    cache: Mutex<Option<Box<T>>>,
}

/// A slot the registry can empty, whatever its cache type.
trait Release: Send + Sync {
    /// Frees the slot's cache, if it holds one; whether it did.
    fn release(&self) -> bool;
}

impl<T: Send> Release for Slot<T> {
    fn release(&self) -> bool {
        // The cache is dropped here, on the releasing thread. That is sound
        // because `T: Send` (the style-sharing cache's candidates are plain
        // addresses and data, and the cache is emptied before it goes back
        // to its slot, so its element handles are never dereferenced on
        // drop).
        lock(&self.cache).take().is_some()
    }
}

/// Every live slot of the process, weakly.
static REGISTRY: Mutex<Vec<Weak<dyn Release>>> = Mutex::new(Vec::new());

std::thread_local! {
    /// The calling thread's own slots, weakly ([`this_thread`]).
    static OWN: std::cell::RefCell<Vec<Weak<dyn Release>>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // No user code runs under these locks: a poisoned one is as good.
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<T: Default + Send + 'static> Slot<T> {
    /// A new slot, registered weakly; the entries of exited threads leave
    /// the registry now.
    pub(crate) fn registered() -> Arc<Self> {
        let slot = Arc::new(Slot {
            cache: Mutex::new(None),
        });
        let weak: Weak<dyn Release> = Arc::downgrade(&slot) as Weak<dyn Release>;
        OWN.with(|own| own.borrow_mut().push(Weak::clone(&weak)));
        let mut registry = lock(&REGISTRY);
        registry.retain(|entry| entry.strong_count() > 0);
        registry.push(weak);
        slot
    }

    /// Takes the slot's cache, made now if the slot is empty, until the
    /// returned guard drops.
    pub(crate) fn take(self: &Arc<Self>) -> ThreadCache<T> {
        let cache = lock(&self.cache).take().unwrap_or_default();
        ThreadCache {
            cache: Some(cache),
            slot: Arc::clone(self),
        }
    }
}

/// A cache taken from its thread's slot; it goes back there when dropped.
pub struct ThreadCache<T: Send + 'static> {
    cache: Option<Box<T>>,
    slot: Arc<Slot<T>>,
}

impl<T: Send + 'static> Deref for ThreadCache<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.cache.as_deref().expect("taken until dropped")
    }
}

impl<T: Send + 'static> DerefMut for ThreadCache<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.cache.as_deref_mut().expect("taken until dropped")
    }
}

impl<T: Send + 'static> Drop for ThreadCache<T> {
    fn drop(&mut self) {
        // A second take on the same thread while one is held made its own
        // cache: the last one back stays, the other is freed.
        *lock(&self.slot.cache) = self.cache.take();
    }
}

/// Frees every thread's cache that no traversal holds now, and drops the
/// registry's entries of exited threads. Returns how many caches it freed.
///
/// A thread's next take makes its cache again. Call it where the threads
/// are idle (Viper: at its idle heap trim, before the trim).
pub fn release_idle() -> usize {
    let mut registry = lock(&REGISTRY);
    let mut freed = 0;
    registry.retain(|entry| match entry.upgrade() {
        Some(slot) => {
            freed += usize::from(slot.release());
            true
        },
        None => false,
    });
    freed
}

/// Weak handles to the calling thread's slots, made by its takes so far:
/// an embedder's test can see that the thread's exit freed them.
pub fn this_thread() -> ThreadSlots {
    ThreadSlots(OWN.with(|own| own.borrow().clone()))
}

/// A thread's slots, held weakly ([`this_thread`]).
pub struct ThreadSlots(Vec<Weak<dyn Release>>);

impl ThreadSlots {
    /// How many slots the thread had when this was taken.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether it had none.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// How many of them are still alive: none once the thread exited.
    pub fn alive(&self) -> usize {
        self.0.iter().filter(|slot| slot.strong_count() > 0).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Counter([u8; 64]);

    thread_local! {
        static SLOT: Arc<Slot<Counter>> = Slot::registered();
    }

    /// The registry is the process's: the tests that release run one at a
    /// time, so one never frees another's cache between its steps.
    static SERIAL: Mutex<()> = Mutex::new(());

    fn take() -> ThreadCache<Counter> {
        SLOT.with(Slot::take)
    }

    #[test]
    fn a_released_cache_is_made_again_and_a_held_one_is_kept() {
        let _serial = lock(&SERIAL);
        let mut held = take();
        held.0[0] = 7;
        // Held: not in its slot, so a release leaves it.
        let _ = release_idle();
        assert_eq!(held.0[0], 7);
        drop(held);
        // Back in its slot: kept across takes until a release.
        assert_eq!(take().0[0], 7);
        assert!(release_idle() >= 1);
        assert_eq!(take().0[0], 0, "made again after the release");
    }

    #[test]
    fn a_thread_s_exit_frees_its_slot_and_its_registry_entry() {
        let _serial = lock(&SERIAL);
        let before = std::thread::spawn(|| {
            let mut cache = take();
            cache.0[1] = 1;
            drop(cache);
            let own = this_thread();
            assert_eq!(own.alive(), own.len());
            (SLOT.with(|slot| Arc::downgrade(slot)), own)
        })
        .join()
        .expect("the thread ran");
        let (before, own) = before;
        assert_eq!(before.strong_count(), 0, "the exit dropped the slot");
        assert!(!own.is_empty());
        assert_eq!(own.alive(), 0);
        let _ = release_idle();
        assert!(
            lock(&REGISTRY)
                .iter()
                .all(|entry| !Weak::ptr_eq(entry, &(before.clone() as Weak<dyn Release>))),
            "the walk dropped the exited thread's entry"
        );
    }

    #[test]
    fn a_second_take_on_one_thread_makes_its_own_cache() {
        let _serial = lock(&SERIAL);
        let mut first = take();
        first.0[2] = 2;
        let second = take();
        assert_eq!(second.0[2], 0);
        drop(second);
        drop(first);
        assert_eq!(take().0[2], 2, "the last one back stays");
    }
}
