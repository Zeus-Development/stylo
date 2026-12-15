/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! SCRATCH #5977 step 0 probe, never for a release.
//!
//! `VIPER_M5977=<dir>` turns it on. Mode `model` (the default) keeps, for
//! each precomputed-hash map the hooks see, a model of hashbrown's table (its
//! bucket count, 7-bit tags from the hash's top bits, buckets from its low
//! bits, 16-wide groups, triangular probing, rebuilt in the map's iteration
//! order whenever the map's size or bucket count differs) and counts, per
//! operation, the groups probed and the tag matches (key compares). Mode
//! `time` (`VIPER_M5977_MODE=time`) times each hooked operation instead.
//! Both write `<dir>/m5977-<pid>.txt` after each traversal (cumulative), with
//! the bloom filter's counts from `selectors::m5977`.

use rustc_hash::FxHashMap;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hash};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// What the probe does.
#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    /// Nothing.
    Off,
    /// Table models.
    Model,
    /// Operation times.
    Time,
}

/// The probe's mode, from the environment.
pub fn mode() -> Mode {
    static M: OnceLock<Mode> = OnceLock::new();
    *M.get_or_init(|| {
        let mode = match std::env::var("VIPER_M5977") {
            Ok(d) if !d.is_empty() => {
                if std::env::var("VIPER_M5977_MODE").as_deref() == Ok("time") {
                    Mode::Time
                } else {
                    Mode::Model
                }
            },
            _ => Mode::Off,
        };
        if mode == Mode::Model {
            selectors::m5977::ON.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        mode
    })
}

/// Whether the bloom part runs (model mode).
#[inline]
pub fn bloom_on() -> bool {
    mode() == Mode::Model
}

/// Remembers a name's 32-bit hash for the bloom counts.
#[inline]
pub fn bloom_name(hash32: u32, len: usize) {
    if bloom_on() {
        // After bloom-hash-mix: the filter's keys are mixed.
        selectors::m5977::name(selectors::bloom::mix_bloom_hash(hash32), len <= 7);
    }
}

/// Remembers the class, id and local names of `selector` (and of the
/// selectors in its `:is()`, `:where()` and `:not()` lists).
pub fn selector_names(selector: &selectors::parser::Selector<crate::selector_parser::SelectorImpl>) {
    use crate::bloom::AtomExt;
    use selectors::parser::Component;
    if !bloom_on() {
        return;
    }
    for component in selector.iter_raw_match_order() {
        match component {
            Component::Class(c) | Component::ID(c) => bloom_name(c.get_hash32(), c.len()),
            Component::LocalName(l) => {
                bloom_name(l.name.get_hash32(), l.name.len());
                bloom_name(l.lower_name.get_hash32(), l.lower_name.len());
            },
            Component::Is(list) | Component::Where(list) | Component::Negation(list) => {
                for s in list.slice().iter() {
                    selector_names(s);
                }
            },
            _ => {},
        }
    }
}

const WIDTH: usize = 16;
const EMPTY: u8 = 0xff;

struct Shadow {
    ctrl: Vec<u8>,
    hashes: Vec<u64>,
    len: usize,
}

impl Shadow {
    fn new(buckets: usize) -> Self {
        Shadow {
            ctrl: vec![EMPTY; buckets],
            hashes: vec![0; buckets],
            len: 0,
        }
    }

    /// (groups probed, tag matches, found).
    fn find(&self, hash: u64) -> (u64, u64, bool) {
        let n = self.ctrl.len();
        if n == 0 {
            return (1, 0, false);
        }
        let mask = n - 1;
        let tag = (hash >> 57) as u8;
        let mut pos = hash as usize & mask;
        let mut stride = 0;
        let (mut groups, mut tags) = (0u64, 0u64);
        loop {
            groups += 1;
            let mut empty = false;
            for i in 0..WIDTH.min(n) {
                let slot = (pos + i) & mask;
                let c = self.ctrl[slot];
                if c == EMPTY {
                    empty = true;
                } else if c == tag {
                    tags += 1;
                    if self.hashes[slot] == hash {
                        return (groups, tags, true);
                    }
                }
            }
            if empty || groups as usize > n {
                return (groups, tags, false);
            }
            stride += WIDTH;
            pos = (pos + stride) & mask;
        }
    }

    /// Inserts `hash`; the groups probed for its slot.
    fn insert(&mut self, hash: u64) -> u64 {
        let n = self.ctrl.len();
        let mask = n - 1;
        let mut pos = hash as usize & mask;
        let mut stride = 0;
        let mut groups = 0;
        loop {
            groups += 1;
            for i in 0..WIDTH.min(n) {
                let slot = (pos + i) & mask;
                if self.ctrl[slot] == EMPTY {
                    self.ctrl[slot] = (hash >> 57) as u8;
                    self.hashes[slot] = hash;
                    self.len += 1;
                    return groups;
                }
            }
            stride += WIDTH;
            pos = (pos + stride) & mask;
        }
    }
}

fn buckets(capacity: usize) -> usize {
    match capacity {
        0 => 0,
        c if c < 8 => (c + 1).next_power_of_two(),
        c => (c * 8 / 7).next_power_of_two(),
    }
}

#[derive(Default, Clone, Copy)]
struct Stat {
    ops: u64,
    hits: u64,
    groups: u64,
    max_groups: u64,
    tags: u64,
    max_tags: u64,
    inserts: u64,
    insert_groups: u64,
    max_insert_groups: u64,
    max_len: u64,
    rebuilds: u64,
    ns: u64,
    timed: u64,
}

type Label = (&'static str, &'static str);

#[derive(Default)]
struct State {
    shadows: FxHashMap<usize, Shadow>,
    stats: FxHashMap<Label, Stat>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// Models an operation on `map` (a lookup, or an insert when `insert`) for
/// `key`, before it runs.
#[inline(never)]
pub fn model<K, Q, V, S>(role: &'static str, map: &HashMap<K, V, S>, key: &Q, insert: bool)
where
    K: Hash,
    Q: Hash + ?Sized,
    S: BuildHasher,
{
    if mode() != Mode::Model {
        return;
    }
    let hash = map.hasher().hash_one(key);
    let n = buckets(map.capacity());
    let addr = map as *const _ as usize;
    let mut guard = STATE.lock().unwrap();
    let state = guard.get_or_insert_with(Default::default);
    let stat = state
        .stats
        .entry((role, std::any::type_name::<V>()))
        .or_default();
    let shadow = state.shadows.entry(addr).or_insert_with(|| Shadow::new(0));
    if shadow.ctrl.len() != n || shadow.len != map.len() {
        *shadow = Shadow::new(n);
        for k in map.keys() {
            shadow.insert(map.hasher().hash_one(k));
        }
        stat.rebuilds += 1;
    }
    let (groups, tags, found) = shadow.find(hash);
    stat.ops += 1;
    stat.hits += found as u64;
    stat.groups += groups;
    stat.max_groups = stat.max_groups.max(groups);
    stat.tags += tags;
    stat.max_tags = stat.max_tags.max(tags);
    stat.max_len = stat.max_len.max(map.len() as u64);
    if insert && !found {
        stat.inserts += 1;
        if n > 0 && map.len() < map.capacity() {
            let g = shadow.insert(hash);
            stat.insert_groups += g;
            stat.max_insert_groups = stat.max_insert_groups.max(g);
        }
    }
}

thread_local! {
    static TIMES: RefCell<(FxHashMap<Label, (u64, u64)>, u64)> = RefCell::new(Default::default());
}

fn flush_times() {
    TIMES.with(|t| {
        let mut t = t.borrow_mut();
        if t.0.is_empty() {
            return;
        }
        let mut guard = STATE.lock().unwrap();
        let state = guard.get_or_insert_with(Default::default);
        for (label, (ns, ops)) in t.0.drain() {
            let stat = state.stats.entry(label).or_default();
            stat.ns += ns;
            stat.timed += ops;
        }
        t.1 = 0;
    })
}

/// Runs `f`, timed under `role` and `V`'s type in time mode.
#[inline(always)]
pub fn timed<V, R>(role: &'static str, f: impl FnOnce() -> R) -> R {
    if mode() != Mode::Time {
        return f();
    }
    let start = Instant::now();
    let r = f();
    let ns = start.elapsed().as_nanos() as u64;
    TIMES.with(|t| {
        let mut t = t.borrow_mut();
        let e = t.0.entry((role, std::any::type_name::<V>())).or_default();
        e.0 += ns;
        e.1 += 1;
        t.1 += ns + 1;
        if t.1 > 1_000_000 {
            drop(t);
            flush_times();
        }
    });
    r
}

/// Models, then times, a lookup.
#[inline(always)]
pub fn get<'a, K, Q, V, S>(role: &'static str, map: &'a HashMap<K, V, S>, key: &Q) -> Option<&'a V>
where
    K: Hash + Eq + std::borrow::Borrow<Q>,
    Q: Hash + Eq + ?Sized,
    S: BuildHasher,
{
    model(role, map, key, false);
    timed::<V, _>(role, || map.get(key))
}

/// Writes the counts after a traversal.
pub fn dump() {
    let m = mode();
    if m == Mode::Off {
        return;
    }
    let Some(dir) = std::env::var_os("VIPER_M5977") else { return };
    if m == Mode::Time {
        flush_times();
    }
    // The timer's own cost, to subtract.
    let start = Instant::now();
    let mut sink = 0u64;
    for _ in 0..10_000 {
        let s = Instant::now();
        sink = sink.wrapping_add(s.elapsed().as_nanos() as u64);
    }
    let overhead = start.elapsed().as_nanos() as f64 / 10_000.0;
    let mut out = format!(
        "MODE {} overhead_ns={overhead:.1} sink={}\n",
        if m == Mode::Time { "time" } else { "model" },
        sink % 2
    );
    {
        let guard = STATE.lock().unwrap();
        if let Some(state) = guard.as_ref() {
            let mut labels: Vec<_> = state.stats.iter().collect();
            labels.sort_by_key(|(l, _)| **l);
            for ((role, ty), s) in labels {
                out += &format!(
                    "MAP {role} {ty} ops={} hits={} groups={} max_groups={} tags={} max_tags={} inserts={} insert_groups={} max_insert_groups={} max_len={} rebuilds={} ns={} timed={}\n",
                    s.ops, s.hits, s.groups, s.max_groups, s.tags, s.max_tags, s.inserts,
                    s.insert_groups, s.max_insert_groups, s.max_len, s.rebuilds, s.ns, s.timed
                );
            }
        }
    }
    if m == Mode::Model {
        out += &selectors::m5977::report();
    }
    let dir = std::path::PathBuf::from(dir);
    let path = dir.join(format!("m5977-{}.txt", std::process::id()));
    let tmp = dir.join(format!(".m5977-{}.tmp", std::process::id()));
    if std::fs::write(&tmp, out).is_ok() {
        let _ = std::fs::rename(tmp, path);
    }
}
