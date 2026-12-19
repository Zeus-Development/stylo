/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! VIPER-PATCH(reset-struct-share): equal reset style structs shared by
//! value across the styles of one `Stylist`.
//!
//! A cascade gives a style its own copy of a reset struct as soon as it sets
//! one of the struct's longhands (`StyleStructRef::mutate`), with no check of
//! whether the value differs. A universal reset rule (`*, ::before, ::after
//! { box-sizing: border-box; border: 0 solid; margin: 0; padding: 0 }`) so
//! gives every distinct style its own position, border, margin and padding
//! structs, although a page holds only tens of distinct values of each
//! (Viper #5940: weather 1,069 copies of `border` against 20 values). The
//! rule cache can't share them: it is keyed by the whole rule node, lives for
//! one traversal and refuses any style whose reset property takes `var()`.
//!
//! At the cascade's end, after the adjuster, the rule cache bookkeeping and
//! the flags, each shared reset struct the style owns is swapped for an equal
//! `Arc`: the default style's, the parent's, or one this table found. The
//! table's key, the identity of the declarations that set the struct's
//! longhands, only finds candidates: a declaration block changed in place or
//! a freed one's address reused may make a key miss or hold an extra value,
//! never share an unequal one, since `PartialEq` decides every share.

use crate::properties::{ComputedValues, LonghandId, PropertyDeclaration, ResetStructTables};
use rustc_hash::FxHashMap;
use servo_arc::Arc;
use smallvec::SmallVec;
use std::sync::Mutex;

/// The most values one key holds. A key whose values differ (a `var()` or
/// an `em` length set by the same declaration) keeps the latest ones, so a
/// lookup never turns into a long scan.
pub const CANDIDATES: usize = 4;

/// One reset struct's table: candidate values by declaration key.
pub struct ShareTable<T> {
    map: FxHashMap<u64, SmallVec<[Arc<T>; 1]>>,
}

impl<T> Default for ShareTable<T> {
    fn default() -> Self {
        Self {
            map: FxHashMap::default(),
        }
    }
}

/// How a struct was shared.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shared {
    /// It is the default style's or the parent's already.
    Already,
    /// Swapped for the default style's.
    Default,
    /// Swapped for the parent's.
    Parent,
    /// Swapped for an equal value the table held.
    Table,
    /// Kept, and the table holds it for the next equal one.
    Kept,
}

impl<T: PartialEq> ShareTable<T> {
    /// Swaps `slot` for an equal `Arc`: `default`'s, `parent`'s, or one the
    /// table holds under `key`. Otherwise the table keeps `slot`'s value.
    pub fn share(&mut self, slot: &mut Arc<T>, default: &Arc<T>, parent: &Arc<T>, key: u64) -> Shared {
        if Arc::ptr_eq(slot, default) || Arc::ptr_eq(slot, parent) {
            return Shared::Already;
        }
        if **slot == **default {
            *slot = default.clone();
            return Shared::Default;
        }
        if **slot == **parent {
            *slot = parent.clone();
            return Shared::Parent;
        }
        let values = self.map.entry(key).or_default();
        if let Some(found) = values.iter().find(|value| ***value == **slot) {
            *slot = found.clone();
            return Shared::Table;
        }
        if values.len() == CANDIDATES {
            values.remove(0);
        }
        values.push(slot.clone());
        Shared::Kept
    }

    /// Drops the values only the table still holds.
    pub fn prune(&mut self) {
        self.map.retain(|_, values| {
            values.retain(|value| !value.is_unique());
            !values.is_empty()
        });
    }

    /// The keys and values held, and the bytes the table's own storage takes
    /// (the map's buckets and the spilled candidate lists; the values belong
    /// to the styles that hold them too).
    pub fn stats(&self) -> ShareStats {
        let spilled: usize = self
            .map
            .values()
            .filter(|values| values.spilled())
            .map(|values| values.capacity() * std::mem::size_of::<Arc<T>>())
            .sum();
        ShareStats {
            keys: self.map.len(),
            values: self.map.values().map(|values| values.len()).sum(),
            bytes: self.map.capacity()
                * (std::mem::size_of::<(u64, SmallVec<[Arc<T>; 1]>)>() + 1)
                + spilled,
        }
    }
}

/// A table's size.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ShareStats {
    /// Declaration keys.
    pub keys: usize,
    /// Values held.
    pub values: usize,
    /// The table's own bytes, approximately.
    pub bytes: usize,
}

impl std::ops::AddAssign for ShareStats {
    fn add_assign(&mut self, other: Self) {
        self.keys += other.keys;
        self.values += other.values;
        self.bytes += other.bytes;
    }
}

/// One cascade's declaration keys, one per shared reset struct: the
/// addresses of the declarations that set the struct's longhands, in the
/// order applied. Built while the cascade applies them; no extra pass.
#[derive(Clone, Copy, Default)]
pub struct ResetStructKeys([u64; crate::properties::SHARED_RESET_STRUCTS]);

impl ResetStructKeys {
    /// Notes that `declaration` set `longhand`.
    #[inline]
    pub fn note(&mut self, longhand: LonghandId, declaration: &PropertyDeclaration) {
        if let Some(index) = longhand.shared_reset_struct() {
            let key = &mut self.0[index];
            let at = std::ptr::from_ref(declaration) as u64;
            *key = (key.rotate_left(5) ^ at).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
        }
    }

    /// The key of the shared reset struct `index`.
    #[inline]
    pub fn get(&self, index: usize) -> u64 {
        self.0[index]
    }
}

/// The share tables of one `Stylist`'s styles.
///
/// The lock is uncontended when the traversal runs on one thread, as Viper's
/// does. A pooled traversal would contend on it for every cascade that owns
/// a shared struct; it should give each thread its own tables and merge them
/// after the traversal instead.
#[derive(Default)]
pub struct ResetStructShare {
    tables: Mutex<ResetStructTables>,
}

impl ResetStructShare {
    /// Swaps each shared reset struct `values` owns (bit `i` of `owned` for
    /// shared struct `i`) for an equal `Arc` where one is known.
    pub fn share(
        &self,
        values: &mut ComputedValues,
        owned: u32,
        keys: &ResetStructKeys,
        default: &ComputedValues,
        parent: &ComputedValues,
    ) {
        let mut tables = self.tables.lock().unwrap_or_else(|e| e.into_inner());
        values.share_reset_structs(&mut tables, owned, keys, default, parent);
    }

    /// Drops the values no style holds any more. Called after a traversal.
    pub fn prune(&self) {
        self.tables.lock().unwrap_or_else(|e| e.into_inner()).prune();
    }

    /// The tables' sizes, all structs together.
    pub fn stats(&self) -> ShareStats {
        self.tables.lock().unwrap_or_else(|e| e.into_inner()).stats()
    }
}

#[cfg(test)]
mod tests {
    use super::{ShareTable, Shared, CANDIDATES};
    use servo_arc::Arc;

    #[test]
    fn equal_values_share_and_unequal_never_do() {
        let default = Arc::new(0u32);
        let parent = Arc::new(1u32);
        let mut table = ShareTable::default();
        let mut a = Arc::new(7u32);
        assert_eq!(table.share(&mut a, &default, &parent, 9), Shared::Kept);
        // An equal value under the same key takes the kept one's Arc.
        let mut b = Arc::new(7u32);
        assert_eq!(table.share(&mut b, &default, &parent, 9), Shared::Table);
        assert!(Arc::ptr_eq(&a, &b));
        // The same key with an unequal value (a stale key) is kept apart.
        let mut c = Arc::new(8u32);
        assert_eq!(table.share(&mut c, &default, &parent, 9), Shared::Kept);
        assert_eq!(*c, 8);
        // The default's and the parent's come first.
        let mut d = Arc::new(0u32);
        assert_eq!(table.share(&mut d, &default, &parent, 9), Shared::Default);
        assert!(Arc::ptr_eq(&d, &default));
        let mut e = Arc::new(1u32);
        assert_eq!(table.share(&mut e, &default, &parent, 9), Shared::Parent);
        assert!(Arc::ptr_eq(&e, &parent));
        assert_eq!(table.share(&mut e, &default, &parent, 9), Shared::Already);
    }

    #[test]
    fn a_key_holds_at_most_the_latest_candidates() {
        let default = Arc::new(0u32);
        let mut table = ShareTable::default();
        for value in 10..10 + CANDIDATES as u32 + 1 {
            let mut v = Arc::new(value);
            assert_eq!(table.share(&mut v, &default, &default, 1), Shared::Kept);
        }
        assert_eq!(table.stats().values, CANDIDATES);
        // The oldest, 10, left: an equal value is kept anew.
        let mut v = Arc::new(10u32);
        assert_eq!(table.share(&mut v, &default, &default, 1), Shared::Kept);
    }

    #[test]
    fn a_value_no_style_holds_is_dropped_by_the_prune() {
        let default = Arc::new(0u32);
        let mut table = ShareTable::default();
        let mut held = Arc::new(5u32);
        table.share(&mut held, &default, &default, 1);
        let mut gone = Arc::new(6u32);
        table.share(&mut gone, &default, &default, 2);
        drop(gone);
        table.prune();
        let stats = table.stats();
        assert_eq!((stats.keys, stats.values), (1, 1));
        drop(held);
        table.prune();
        assert_eq!(table.stats().values, 0);
    }
}
