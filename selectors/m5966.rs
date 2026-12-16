//! SCRATCH #5966 census (never merged): with `VIPER_M5966_CENSUS=1`, every
//! reject that only the attribute names make is checked by a full match.
#![allow(missing_docs)]
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::OnceLock;

pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("VIPER_M5966_CENSUS").is_ok_and(|v| v == "1"))
}

pub static SELECTORS: AtomicU64 = AtomicU64::new(0);
pub static CHANGED: AtomicU64 = AtomicU64::new(0);
pub static LOST: AtomicU64 = AtomicU64::new(0);
pub static CALLS: AtomicU64 = AtomicU64::new(0);
pub static REJECTS: AtomicU64 = AtomicU64::new(0);
pub static EXTRA: AtomicU64 = AtomicU64::new(0);
pub static WRONG: AtomicU64 = AtomicU64::new(0);
pub static S_EXTRA: AtomicU64 = AtomicU64::new(0);
pub static S_WRONG: AtomicU64 = AtomicU64::new(0);

pub fn add(c: &AtomicU64, n: u64) {
    c.fetch_add(n, Relaxed);
}

/// The counters, read and reset, in the step 0 probe's nine slots: selectors,
/// changed, lost (prefix broken), calls, rejects, extra rejects, wrong extra
/// rejects, stylist-site extra rejects, stylist-site wrong ones.
pub fn take() -> [u64; 9] {
    [&SELECTORS, &CHANGED, &LOST, &CALLS, &REJECTS, &EXTRA, &WRONG, &S_EXTRA, &S_WRONG]
        .map(|c| c.swap(0, Relaxed))
}
