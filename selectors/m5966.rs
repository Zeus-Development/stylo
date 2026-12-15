//! SCRATCH #5966 (never merged): attribute hashes in the ancestor bloom filter.
//! `VIPER_M5966_ATTR=1` makes servo's `should_collect_attr_hash` collect every
//! attribute name but class, id and style; counters for the probe.
#![allow(missing_docs)]
use std::cell::Cell;
use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

thread_local! { static FORCE: Cell<Option<bool>> = const { Cell::new(None) }; }

pub fn attr_on() -> bool {
    if let Some(f) = FORCE.with(Cell::get) {
        return f;
    }
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("VIPER_M5966_ATTR").is_ok_and(|v| v == "1"))
}

pub fn with_force<T>(on: bool, f: impl FnOnce() -> T) -> T {
    let old = FORCE.with(|c| c.replace(Some(on)));
    let r = f();
    FORCE.with(|c| c.set(old));
    r
}

pub static SELECTORS: AtomicU64 = AtomicU64::new(0);
pub static ATTR_ANCESTOR: AtomicU64 = AtomicU64::new(0);
pub static CHANGED: AtomicU64 = AtomicU64::new(0);
pub static LOST: AtomicU64 = AtomicU64::new(0);
pub static LOST_IDCLASS: AtomicU64 = AtomicU64::new(0);
pub static CALLS: AtomicU64 = AtomicU64::new(0);
pub static REJECTS: AtomicU64 = AtomicU64::new(0);
pub static A_CALLS: AtomicU64 = AtomicU64::new(0);
pub static A_REJECTS: AtomicU64 = AtomicU64::new(0);

fn flagged() -> &'static Mutex<HashSet<usize>> {
    static S: OnceLock<Mutex<HashSet<usize>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(HashSet::new()))
}

pub fn flag(key: usize) {
    if let Ok(mut s) = flagged().lock() {
        s.insert(key);
    }
}

pub fn is_flagged(key: usize) -> bool {
    flagged().lock().map_or(false, |s| s.contains(&key))
}

pub fn add(c: &AtomicU64, n: u64) {
    c.fetch_add(n, Relaxed);
}

/// The counters, read and reset: selectors, attr-ancestor, changed, lost,
/// lost-id/class, calls, rejects, attr-anc calls, attr-anc rejects.
pub fn take() -> [u64; 9] {
    [&SELECTORS, &ATTR_ANCESTOR, &CHANGED, &LOST, &LOST_IDCLASS, &CALLS, &REJECTS, &A_CALLS, &A_REJECTS]
        .map(|c| c.swap(0, Relaxed))
}
