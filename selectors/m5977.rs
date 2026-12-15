/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! SCRATCH #5977 step 0 probe, never for a release: the bloom filter's
//! fast-reject rate for short (inline-atom) and long names, against an exact
//! ancestor set and against a filter fed mixed hashes.

use crate::bloom::{BloomFilter, BLOOM_HASH_MASK};
use rustc_hash::FxHashMap;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// Whether the probe runs (set by the style crate).
pub static ON: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy)]
struct Name {
    full: u32,
    short: bool,
    ambiguous: bool,
}

static NAMES: Mutex<Option<FxHashMap<u32, Name>>> = Mutex::new(None);

/// Remembers the name with the 32-bit hash `full`, short when an inline atom.
pub fn name(full: u32, short: bool) {
    let mut names = NAMES.lock().unwrap();
    let names = names.get_or_insert_with(Default::default);
    let masked = full & BLOOM_HASH_MASK;
    let entry = names.entry(masked).or_insert(Name {
        full,
        short,
        ambiguous: false,
    });
    if entry.full != full {
        entry.ambiguous = true;
        entry.short |= short;
    }
}

/// A bijective 64-bit finalizer (murmur3's fmix64).
pub fn mix64(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ceb9fe1a85ec53);
    x ^ (x >> 33)
}

fn mix(full: u32) -> u32 {
    let x = mix64(full as u64);
    ((x >> 32) as u32 ^ x as u32) & BLOOM_HASH_MASK
}

/// Checks by name class: [short, long, unknown] × [absent, current
/// detected, mixed detected]; then checks, rejectable, rejected now,
/// rejected mixed, names not found.
#[derive(Default, Clone, Copy)]
struct Stats {
    by: [[u64; 3]; 3],
    checks: u64,
    rejectable: u64,
    rejected: u64,
    rejected_mixed: u64,
    ambiguous: u64,
}

impl Stats {
    fn add(&mut self, o: &Stats) {
        for i in 0..3 {
            for j in 0..3 {
                self.by[i][j] += o.by[i][j];
            }
        }
        self.checks += o.checks;
        self.rejectable += o.rejectable;
        self.rejected += o.rejected;
        self.rejected_mixed += o.rejected_mixed;
        self.ambiguous += o.ambiguous;
    }
}

static TOTAL: Mutex<Stats> = Mutex::new(Stats {
    by: [[0; 3]; 3],
    checks: 0,
    rejectable: 0,
    rejected: 0,
    rejected_mixed: 0,
    ambiguous: 0,
});

struct Shadow {
    exact: FxHashMap<u32, u32>,
    exact_masked: FxHashMap<u32, u32>,
    mixed: Box<BloomFilter>,
    stats: Stats,
}

thread_local! {
    static SHADOW: RefCell<Shadow> = RefCell::new(Shadow {
        exact: Default::default(),
        exact_masked: Default::default(),
        mixed: Box::new(BloomFilter::new()),
        stats: Default::default(),
    });
}

/// An ancestor's hash enters the filter.
pub fn push(full: u32) {
    SHADOW.with(|s| {
        let mut s = s.borrow_mut();
        *s.exact.entry(full).or_insert(0) += 1;
        *s.exact_masked.entry(full & BLOOM_HASH_MASK).or_insert(0) += 1;
        s.mixed.insert_hash(mix(full));
    })
}

fn dec(map: &mut FxHashMap<u32, u32>, key: u32) {
    if let Some(n) = map.get_mut(&key) {
        *n -= 1;
        if *n == 0 {
            map.remove(&key);
        }
    }
}

/// An ancestor's hash leaves the filter.
pub fn pop(full: u32) {
    SHADOW.with(|s| {
        let mut s = s.borrow_mut();
        dec(&mut s.exact, full);
        dec(&mut s.exact_masked, full & BLOOM_HASH_MASK);
        s.mixed.remove_hash(mix(full));
    })
}

/// The filter is emptied.
pub fn clear() {
    SHADOW.with(|s| {
        let mut s = s.borrow_mut();
        s.exact.clear();
        s.exact_masked.clear();
        s.mixed.clear();
    })
}

/// A selector's hashes are checked against `bf`; `result` is the check's.
pub fn check(hashes: &[u32], bf: &BloomFilter, result: bool) {
    let names = NAMES.lock().unwrap();
    let Some(names) = names.as_ref() else { return };
    SHADOW.with(|s| {
        let mut s = s.borrow_mut();
        let s = &mut *s;
        let mut rejectable = false;
        let mut rejected_mixed = false;
        for &masked in hashes {
            let now = bf.might_contain_hash(masked);
            let known = names.get(&masked).copied();
            let (class, present, mixed_says) = match known {
                Some(n) if !n.ambiguous => (
                    if n.short { 0 } else { 1 },
                    s.exact.contains_key(&n.full),
                    s.mixed.might_contain_hash(mix(n.full)),
                ),
                Some(n) => {
                    s.stats.ambiguous += 1;
                    (if n.short { 0 } else { 1 }, s.exact_masked.contains_key(&masked), now)
                },
                None => (2, s.exact_masked.contains_key(&masked), now),
            };
            if !present {
                rejectable = true;
                s.stats.by[class][0] += 1;
                if !now {
                    s.stats.by[class][1] += 1;
                }
                if !mixed_says {
                    s.stats.by[class][2] += 1;
                }
            }
            if !mixed_says {
                rejected_mixed = true;
            }
        }
        s.stats.checks += 1;
        s.stats.rejectable += rejectable as u64;
        s.stats.rejected += !result as u64;
        s.stats.rejected_mixed += rejected_mixed as u64;
        if s.stats.checks % 4096 == 0 {
            TOTAL.lock().unwrap().add(&s.stats);
            s.stats = Stats::default();
        }
    })
}

/// Hook for `selector_may_match`.
#[inline(never)]
pub fn check_ancestor_hashes(hashes: &crate::parser::AncestorHashes, bf: &BloomFilter, result: bool) {
    let mut list = [0u32; 4];
    let mut n = 0;
    for i in 0..3 {
        let packed = hashes.packed_hashes[i];
        if packed == 0 {
            break;
        }
        list[n] = packed & BLOOM_HASH_MASK;
        n += 1;
    }
    if n == 3 {
        let fourth = hashes.fourth_hash();
        if fourth != 0 {
            list[n] = fourth;
            n += 1;
        }
    }
    check(&list[..n], bf, result)
}

/// This thread's counts join the total; the total as text.
pub fn report() -> String {
    SHADOW.with(|s| {
        let mut s = s.borrow_mut();
        TOTAL.lock().unwrap().add(&s.stats);
        s.stats = Stats::default();
    });
    let t = *TOTAL.lock().unwrap();
    let (names, short) = NAMES.lock().unwrap().as_ref().map_or((0, 0), |n| {
        (n.len(), n.values().filter(|n| n.short).count())
    });
    let mut out = format!(
        "BLOOM checks={} rejectable={} rejected={} rejected_mixed={} ambiguous={} names={} short_names={}\n",
        t.checks, t.rejectable, t.rejected, t.rejected_mixed, t.ambiguous, names, short
    );
    for (i, class) in ["short", "long", "unknown"].iter().enumerate() {
        out += &format!(
            "BLOOMNAME {class} absent={} detected={} detected_mixed={}\n",
            t.by[i][0], t.by[i][1], t.by[i][2]
        );
    }
    out
}
