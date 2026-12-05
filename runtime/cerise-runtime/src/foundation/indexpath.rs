//! `NSIndexPath`: a list of indexes naming a node in a tree, used by table
//! and collection views as (section, row or item).
//!
//! Written from Apple's Foundation documentation and UIKit's
//! `NSIndexPath (UIKitAdditions)` category.

use cerise_abi::{mem, HostFn, Machine, Result};

use crate::objc::{self, Class, Id, Payload};

#[derive(Default)]
pub struct IndexPathData(pub Vec<u64>);

impl Payload for IndexPathData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// `NSNotFound`.
const NOT_FOUND: u64 = i64::MAX as u64;

/// The indexes of an index path (empty for nil).
pub fn indexes(obj: Id) -> Vec<u64> {
    if obj == 0 {
        return Vec::new();
    }
    objc::try_payload(obj, |d: &mut IndexPathData| d.0.clone()).unwrap_or_default()
}

/// (section, item) of a two-index path.
pub fn section_item(obj: Id) -> (i64, i64) {
    let v = indexes(obj);
    (
        v.first().copied().unwrap_or(0) as i64,
        v.get(1).copied().unwrap_or(0) as i64,
    )
}

/// A new autoreleased index path.
pub fn index_path(v: Vec<u64>) -> Id {
    let cls = objc::class_named("NSIndexPath").expect("NSIndexPath");
    objc::autorelease(make(cls, v))
}

fn make(cls: Class, v: Vec<u64>) -> Id {
    let obj = objc::create_instance(cls);
    objc::payload(obj, |d: &mut IndexPathData| d.0 = v);
    obj
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn init(m: &mut dyn Machine, v: Vec<u64>) -> Result<()> {
    let obj = m.x(0);
    objc::payload(obj, |d: &mut IndexPathData| d.0 = v);
    ret(m, obj)
}

fn new(m: &mut dyn Machine, v: Vec<u64>) -> Result<()> {
    let obj = make(m.x(0), v);
    ret(m, objc::autorelease(obj))
}

fn read_indexes(ptr: u64, len: u64) -> Vec<u64> {
    (0..len)
        // SAFETY: the caller passes `len` indexes at `ptr`.
        .map(|i| unsafe { mem::read::<u64>(ptr + 8 * i) })
        .collect()
}

/// Orders index paths as `compare:` does: index by index, then the
/// shorter first.
pub fn compare(a: &[u64], b: &[u64]) -> std::cmp::Ordering {
    a.cmp(b)
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSIndexPath", Some(nsobject), true);
    for (sel, f) in [
        (
            "indexPathWithIndex:",
            (|m: &mut dyn Machine| {
                let i = m.x(2);
                new(m, vec![i])
            }) as HostFn,
        ),
        ("indexPathWithIndexes:length:", |m| {
            let v = read_indexes(m.x(2), m.x(3));
            new(m, v)
        }),
        ("indexPathForRow:inSection:", |m| {
            let (row, section) = (m.x(2), m.x(3));
            new(m, vec![section, row])
        }),
        ("indexPathForItem:inSection:", |m| {
            let (item, section) = (m.x(2), m.x(3));
            new(m, vec![section, item])
        }),
    ] {
        cm(cls, sel, f);
    }
    for (sel, f) in [
        (
            "init",
            (|m: &mut dyn Machine| init(m, Vec::new())) as HostFn,
        ),
        ("initWithIndex:", |m| {
            let i = m.x(2);
            init(m, vec![i])
        }),
        ("initWithIndexes:length:", |m| {
            let v = read_indexes(m.x(2), m.x(3));
            init(m, v)
        }),
        ("length", |m| {
            let n = indexes(m.x(0)).len() as u64;
            ret(m, n)
        }),
        ("indexAtPosition:", |m| {
            let (obj, p) = (m.x(0), m.x(2));
            let v = indexes(obj).get(p as usize).copied().unwrap_or(NOT_FOUND);
            ret(m, v)
        }),
        ("getIndexes:range:", |m| {
            let (obj, buf, loc, len) = (m.x(0), m.x(2), m.x(3), m.x(4));
            for (i, v) in indexes(obj)
                .into_iter()
                .skip(loc as usize)
                .take(len as usize)
                .enumerate()
            {
                // SAFETY: the caller passes room for `len` indexes.
                unsafe { mem::write(buf + 8 * i as u64, v) };
            }
            Ok(())
        }),
        ("getIndexes:", |m| {
            let (obj, buf) = (m.x(0), m.x(2));
            for (i, v) in indexes(obj).into_iter().enumerate() {
                // SAFETY: the caller passes room for every index.
                unsafe { mem::write(buf + 8 * i as u64, v) };
            }
            Ok(())
        }),
        ("indexPathByAddingIndex:", |m| {
            let (obj, i) = (m.x(0), m.x(2));
            let mut v = indexes(obj);
            v.push(i);
            let cls = objc::isa(obj);
            ret(m, objc::autorelease(make(cls, v)))
        }),
        ("indexPathByRemovingLastIndex", |m| {
            let obj = m.x(0);
            let mut v = indexes(obj);
            v.pop();
            let cls = objc::isa(obj);
            ret(m, objc::autorelease(make(cls, v)))
        }),
        ("section", |m| {
            let v = indexes(m.x(0)).first().copied().unwrap_or(NOT_FOUND);
            ret(m, v)
        }),
        ("row", |m| {
            let v = indexes(m.x(0)).get(1).copied().unwrap_or(NOT_FOUND);
            ret(m, v)
        }),
        ("item", |m| {
            let v = indexes(m.x(0)).get(1).copied().unwrap_or(NOT_FOUND);
            ret(m, v)
        }),
        ("compare:", |m| {
            let (a, b) = (indexes(m.x(0)), indexes(m.x(2)));
            // NSOrderedAscending, NSOrderedSame, NSOrderedDescending.
            let r = match compare(&a, &b) {
                std::cmp::Ordering::Less => -1i64,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            };
            ret(m, r as u64)
        }),
        ("isEqual:", |m| {
            let (a, b) = (m.x(0), m.x(2));
            let same = b != 0 && objc::is_kind_of(b, "NSIndexPath") && indexes(a) == indexes(b);
            ret(m, same as u64)
        }),
        ("hash", |m| {
            let h = indexes(m.x(0))
                .iter()
                .fold(0u64, |h, &i| h.wrapping_mul(31).wrapping_add(i));
            ret(m, h)
        }),
        ("copyWithZone:", |m| {
            let obj = objc::retain(m.x(0));
            ret(m, obj)
        }),
        ("description", |m| {
            let v = indexes(m.x(0));
            let list: Vec<String> = v.iter().map(u64::to_string).collect();
            let s = format!(
                "<NSIndexPath: {:#x}> {{length = {}, path = {}}}",
                m.x(0),
                v.len(),
                list.join(" - ")
            );
            ret(m, crate::foundation::string(&s))
        }),
    ] {
        im(cls, sel, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_like_compare() {
        use std::cmp::Ordering::*;
        assert_eq!(compare(&[0, 1], &[0, 2]), Less);
        assert_eq!(compare(&[1, 0], &[0, 9]), Greater);
        assert_eq!(compare(&[0, 1], &[0, 1]), Equal);
        assert_eq!(compare(&[0], &[0, 1]), Less);
    }
}
