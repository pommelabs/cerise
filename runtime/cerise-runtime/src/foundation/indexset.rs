//! `NSIndexSet` and `NSMutableIndexSet`: sorted sets of unsigned indexes.
//!
//! Written from Apple's Foundation documentation. A set keeps its indexes
//! in a `BTreeSet`; ranges are expanded, which suits the small sets apps
//! make (rows, sections, items).

use std::collections::BTreeSet;

use cerise_abi::{HostFn, Machine, Result};

use crate::objc::{self, Class, Id, Payload};

/// `NSNotFound`.
const NOT_FOUND: u64 = i64::MAX as u64;

#[derive(Default)]
pub struct IndexSetData(pub BTreeSet<u64>);

impl Payload for IndexSetData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// The indexes of `obj` (empty for nil or another kind of object).
pub fn indexes(obj: Id) -> BTreeSet<u64> {
    if obj == 0 {
        return BTreeSet::new();
    }
    objc::try_payload(obj, |d: &mut IndexSetData| d.0.clone()).unwrap_or_default()
}

fn with<R>(obj: Id, f: impl FnOnce(&mut BTreeSet<u64>) -> R) -> R {
    objc::payload(obj, |d: &mut IndexSetData| f(&mut d.0))
}

fn range(loc: u64, len: u64) -> std::ops::Range<u64> {
    loc..loc.saturating_add(len)
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn or_not_found(v: Option<&u64>) -> u64 {
    v.copied().unwrap_or(NOT_FOUND)
}

/// A new index set of class `cls` holding `set` (retained).
pub fn new_index_set(cls: Class, set: BTreeSet<u64>) -> Id {
    let obj = objc::create_instance(cls);
    with(obj, |s| *s = set);
    obj
}

/// A new immutable index set (autoreleased).
pub fn index_set(set: BTreeSet<u64>) -> Id {
    let cls = objc::class_named("NSIndexSet").expect("NSIndexSet");
    objc::autorelease(new_index_set(cls, set))
}

fn init_with(m: &mut dyn Machine, set: BTreeSet<u64>) -> Result<()> {
    let obj = m.x(0);
    with(obj, |s| *s = set);
    ret(m, obj)
}

fn make(m: &mut dyn Machine, set: BTreeSet<u64>) -> Result<()> {
    let obj = new_index_set(m.x(0), set);
    ret(m, objc::autorelease(obj))
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let set = define_class("NSIndexSet", Some(nsobject), true);
    let mutable = define_class("NSMutableIndexSet", Some(set), true);
    for (sel, f) in [
        (
            "indexSet",
            (|m: &mut dyn Machine| make(m, BTreeSet::new())) as HostFn,
        ),
        ("indexSetWithIndex:", |m| {
            let i = m.x(2);
            make(m, BTreeSet::from([i]))
        }),
        ("indexSetWithIndexesInRange:", |m| {
            let r = range(m.x(2), m.x(3));
            make(m, r.collect())
        }),
    ] {
        cm(set, sel, f);
    }
    for (sel, f) in [
        (
            "init",
            (|m: &mut dyn Machine| init_with(m, BTreeSet::new())) as HostFn,
        ),
        ("initWithIndex:", |m| {
            let i = m.x(2);
            init_with(m, BTreeSet::from([i]))
        }),
        ("initWithIndexesInRange:", |m| {
            let r = range(m.x(2), m.x(3));
            init_with(m, r.collect())
        }),
        ("initWithIndexSet:", |m| {
            let s = indexes(m.x(2));
            init_with(m, s)
        }),
        ("count", |m| {
            let n = with(m.x(0), |s| s.len() as u64);
            ret(m, n)
        }),
        ("firstIndex", |m| {
            let v = with(m.x(0), |s| or_not_found(s.first()));
            ret(m, v)
        }),
        ("lastIndex", |m| {
            let v = with(m.x(0), |s| or_not_found(s.last()));
            ret(m, v)
        }),
        ("containsIndex:", |m| {
            let i = m.x(2);
            let v = with(m.x(0), |s| s.contains(&i));
            ret(m, v as u64)
        }),
        ("containsIndexes:", |m| {
            let other = indexes(m.x(2));
            let v = with(m.x(0), |s| other.is_subset(s));
            ret(m, v as u64)
        }),
        ("containsIndexesInRange:", |m| {
            let mut r = range(m.x(2), m.x(3));
            let v = with(m.x(0), |s| r.all(|i| s.contains(&i)));
            ret(m, v as u64)
        }),
        ("intersectsIndexesInRange:", |m| {
            let r = range(m.x(2), m.x(3));
            let v = with(m.x(0), |s| s.range(r).next().is_some());
            ret(m, v as u64)
        }),
        ("countOfIndexesInRange:", |m| {
            let r = range(m.x(2), m.x(3));
            let v = with(m.x(0), |s| s.range(r).count() as u64);
            ret(m, v)
        }),
        ("indexGreaterThanIndex:", |m| {
            let i = m.x(2);
            let v = with(m.x(0), |s| {
                or_not_found(s.range(i.saturating_add(1)..).next())
            });
            ret(m, v)
        }),
        ("indexGreaterThanOrEqualToIndex:", |m| {
            let i = m.x(2);
            let v = with(m.x(0), |s| or_not_found(s.range(i..).next()));
            ret(m, v)
        }),
        ("indexLessThanIndex:", |m| {
            let i = m.x(2);
            let v = with(m.x(0), |s| or_not_found(s.range(..i).next_back()));
            ret(m, v)
        }),
        ("indexLessThanOrEqualToIndex:", |m| {
            let i = m.x(2);
            let v = with(m.x(0), |s| or_not_found(s.range(..=i).next_back()));
            ret(m, v)
        }),
        ("isEqualToIndexSet:", |m| {
            let other = indexes(m.x(2));
            let v = with(m.x(0), |s| *s == other);
            ret(m, v as u64)
        }),
        ("isEqual:", |m| {
            let other = m.x(2);
            let same = objc::is_kind_of(other, "NSIndexSet")
                && indexes(other) == with(m.x(0), |s| s.clone());
            ret(m, same as u64)
        }),
        ("hash", |m| {
            let v = with(m.x(0), |s| s.len() as u64);
            ret(m, v)
        }),
        ("enumerateIndexesUsingBlock:", |m| {
            let (obj, block) = (m.x(0), m.x(2));
            enumerate(m, obj, block, false)
        }),
        ("enumerateIndexesWithOptions:usingBlock:", |m| {
            // NSEnumerationReverse.
            let (obj, opts, block) = (m.x(0), m.x(2), m.x(3));
            enumerate(m, obj, block, opts & 2 != 0)
        }),
        ("copyWithZone:", |m| {
            let s = indexes(m.x(0));
            let cls = objc::class_named("NSIndexSet").unwrap_or(0);
            ret(m, new_index_set(cls, s))
        }),
        ("mutableCopyWithZone:", |m| {
            let s = indexes(m.x(0));
            let cls = objc::class_named("NSMutableIndexSet").unwrap_or(0);
            ret(m, new_index_set(cls, s))
        }),
        ("description", |m| {
            let s = with(m.x(0), |s| {
                let list: Vec<String> = s.iter().map(u64::to_string).collect();
                format!(
                    "<NSIndexSet>[number of indexes: {}] ({})",
                    s.len(),
                    list.join(" ")
                )
            });
            ret(m, crate::foundation::string(&s))
        }),
    ] {
        im(set, sel, f);
    }
    for (sel, f) in [
        (
            "addIndex:",
            (|m: &mut dyn Machine| {
                let i = m.x(2);
                with(m.x(0), |s| s.insert(i));
                Ok(())
            }) as HostFn,
        ),
        ("addIndexes:", |m| {
            let other = indexes(m.x(2));
            with(m.x(0), |s| s.extend(other));
            Ok(())
        }),
        ("addIndexesInRange:", |m| {
            let r = range(m.x(2), m.x(3));
            with(m.x(0), |s| s.extend(r));
            Ok(())
        }),
        ("removeIndex:", |m| {
            let i = m.x(2);
            with(m.x(0), |s| s.remove(&i));
            Ok(())
        }),
        ("removeIndexes:", |m| {
            let other = indexes(m.x(2));
            with(m.x(0), |s| s.retain(|i| !other.contains(i)));
            Ok(())
        }),
        ("removeIndexesInRange:", |m| {
            let r = range(m.x(2), m.x(3));
            with(m.x(0), |s| s.retain(|i| !r.contains(i)));
            Ok(())
        }),
        ("removeAllIndexes", |m| {
            with(m.x(0), |s| s.clear());
            Ok(())
        }),
        ("shiftIndexesStartingAtIndex:by:", |m| {
            let (start, by) = (m.x(2), m.x(3) as i64);
            with(m.x(0), |s| *s = shifted(s, start, by));
            Ok(())
        }),
    ] {
        im(mutable, sel, f);
    }
}

/// Moves the indexes at or after `start` by `by`. Moving down drops the
/// indexes in the gap it closes, as Foundation does.
fn shifted(s: &BTreeSet<u64>, start: u64, by: i64) -> BTreeSet<u64> {
    let gap_start = if by < 0 {
        start.saturating_sub(by.unsigned_abs())
    } else {
        start
    };
    s.iter()
        .filter_map(|&i| {
            if i >= start {
                let moved = i as i64 + by;
                (moved >= 0).then_some(moved as u64)
            } else if by < 0 && i >= gap_start {
                None
            } else {
                Some(i)
            }
        })
        .collect()
}

/// Calls `block(index, &stop)` for each index until it sets `stop`.
fn enumerate(m: &mut dyn Machine, obj: Id, block: Id, reverse: bool) -> Result<()> {
    let mut list: Vec<u64> = indexes(obj).into_iter().collect();
    if reverse {
        list.reverse();
    }
    let stop = crate::mem::alloc(8);
    // SAFETY: a fresh 8-byte allocation.
    unsafe { crate::mem::write(stop, 0u8) };
    for i in list {
        crate::blocks::invoke(m, block, &[i, stop])?;
        // SAFETY: as above.
        if unsafe { crate::mem::read::<u8>(stop) } != 0 {
            break;
        }
    }
    crate::mem::free(stop);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shifting_up_moves_later_indexes() {
        let s = BTreeSet::from([1, 3, 5]);
        assert_eq!(shifted(&s, 3, 2), BTreeSet::from([1, 5, 7]));
    }

    #[test]
    fn shifting_down_drops_the_closed_gap() {
        let s = BTreeSet::from([1, 2, 3, 5]);
        assert_eq!(shifted(&s, 3, -1), BTreeSet::from([1, 2, 4]));
    }
}
