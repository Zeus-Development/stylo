/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! VIPER-PATCH(sharing-parent-index): the style-sharing cache's candidates of
//! one DOM depth, least recently used out first, with each candidate's parent
//! style beside them.
//!
//! Two elements can share a style only when their parents' styles are the
//! same `Arc`, and most candidates fail that test (Viper #6784: 126,608 of
//! 156,573 on a page of 16,142 elements). Upstream's list linked the
//! candidates themselves, 120 bytes each, so every miss loaded one. Here a
//! lookup walks two small arrays and loads only the candidates whose parent
//! style is the target's. The order of the tests, the hit moved to the front
//! and the candidate evicted are upstream's.

use super::SHARING_CACHE_SIZE;
use smallvec::SmallVec;

/// At most [`SHARING_CACHE_SIZE`] candidates.
#[repr(C)]
pub(super) struct ByParent<C> {
    /// The address of each candidate's parent style, by slot.
    parents: [usize; SHARING_CACHE_SIZE],
    /// The candidates' slots, the most recently used first; only the first
    /// `entries.len()` are meaningful.
    order: [u8; SHARING_CACHE_SIZE],
    /// The candidates, by slot; never more than fit inline.
    entries: SmallVec<[C; SHARING_CACHE_SIZE]>,
}

impl<C> Default for ByParent<C> {
    fn default() -> Self {
        Self {
            parents: [0; SHARING_CACHE_SIZE],
            order: [0; SHARING_CACHE_SIZE],
            entries: SmallVec::new(),
        }
    }
}

impl<C> ByParent<C> {
    pub(super) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub(super) fn clear(&mut self) {
        self.entries.clear();
    }

    /// Adds `candidate`, whose parent style is at `parent`, as the most
    /// recently used, in the place of the least recently used when full.
    pub(super) fn insert(&mut self, parent: usize, candidate: C) {
        let len = self.entries.len();
        let (slot, used) = if len < SHARING_CACHE_SIZE {
            self.entries.push(candidate);
            (len, len + 1)
        } else {
            let slot = self.order[SHARING_CACHE_SIZE - 1] as usize;
            self.entries[slot] = candidate;
            (slot, len)
        };
        self.parents[slot] = parent;
        self.order[..used].rotate_right(1);
        self.order[0] = slot as u8;
    }

    /// The first answer `test` gives for a candidate whose parent style is
    /// at `parent`, the most recently used first; that candidate becomes the
    /// most recently used.
    pub(super) fn lookup<R>(
        &mut self,
        parent: usize,
        mut test: impl FnMut(&mut C) -> Option<R>,
    ) -> Option<R> {
        for at in 0..self.entries.len() {
            let slot = self.order[at] as usize;
            if self.parents[slot] != parent {
                continue;
            }
            if let Some(answer) = test(&mut self.entries[slot]) {
                self.order[..=at].rotate_right(1);
                return Some(answer);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same operations on the list upstream uses, each candidate tested
    /// for its parent first, as upstream's `test_candidate` does.
    #[test]
    fn it_tests_hits_and_evicts_as_upstream_s_list_does() {
        let mut ours = ByParent::<(usize, u32)>::default();
        let mut upstream = uluru::LRUCache::<(usize, u32), SHARING_CACHE_SIZE>::default();
        let mut state = 0x9e37_79b9_u32;
        let mut next = |below: u32| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state % below
        };
        let (mut hits, mut misses) = (0, 0);
        for step in 0..20_000 {
            if step % 5_000 == 4_999 {
                ours.clear();
                upstream.clear();
                assert!(ours.is_empty());
            }
            let (parent, value) = (next(6) as usize + 1, next(12));
            let (mut a, mut b) = (Vec::new(), Vec::new());
            let found = ours.lookup(parent, |c| {
                a.push(*c);
                (c.1 == value).then_some(*c)
            });
            let expected = upstream.lookup(|c| {
                if c.0 != parent {
                    return None;
                }
                b.push(*c);
                (c.1 == value).then_some(*c)
            });
            assert_eq!((found, a), (expected, b), "step {step}");
            if found.is_some() {
                hits += 1;
            } else {
                misses += 1;
                ours.insert(parent, (parent, value));
                upstream.insert((parent, value));
            }
        }
        assert!(hits > 1_000 && misses > 1_000);
    }

    /// What one thread keeps for its next traversal, for an embedder that
    /// styles on many threads: at most 34 KiB (30,920 bytes with upstream's
    /// list).
    #[test]
    fn a_thread_s_cache_takes_at_most_34_kib() {
        let bytes = std::mem::size_of::<
            [super::super::TypelessSharingCache; super::super::SHARING_MAX_LEVELS],
        >();
        println!("the style-sharing cache of a thread: {bytes} bytes");
        assert!(bytes <= 34 * 1024, "{bytes}");
    }

    /// The candidates stay in the cache's own allocation, so a release of
    /// the cache (`crate::thread_cache`) frees them all, and a clear drops
    /// each one.
    #[test]
    fn a_full_cache_owns_no_other_allocation_and_clear_drops_the_candidates() {
        let shared = std::rc::Rc::new(());
        let mut cache = ByParent::default();
        for parent in 0..3 * SHARING_CACHE_SIZE {
            cache.insert(parent + 1, std::rc::Rc::clone(&shared));
        }
        assert!(!cache.entries.spilled());
        assert_eq!(std::rc::Rc::strong_count(&shared), 1 + SHARING_CACHE_SIZE);
        cache.clear();
        assert_eq!(std::rc::Rc::strong_count(&shared), 1);
    }
}
