//! Zeroing weak references (`__weak`).
//!
//! The runtime records every weak location by the object it points at.
//! When an object's last reference goes, its weak locations are set to nil
//! before `-dealloc` runs, and a weak load of an object being deallocated
//! gives nil, as on iOS.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use cerise_abi::{HostFn, Machine, Result};

use super::{autorelease, is_live, retain_if_live, Id};
use crate::mem;

#[derive(Default)]
struct Table {
    by_object: HashMap<Id, HashSet<u64>>,
    by_location: HashMap<u64, Id>,
}

crate::process_local! {
    static TABLE: Mutex<Table> = Mutex::new(Table::default());
}

fn with<R>(f: impl FnOnce(&mut Table) -> R) -> R {
    TABLE.with(|t| f(&mut t.lock().unwrap()))
}

fn unregister(t: &mut Table, loc: u64) {
    if let Some(old) = t.by_location.remove(&loc) {
        if let Some(set) = t.by_object.get_mut(&old) {
            set.remove(&loc);
            if set.is_empty() {
                t.by_object.remove(&old);
            }
        }
    }
}

/// Points the weak location `loc` at `obj` (or nil). Returns what it
/// stored: nil if `obj` is being deallocated.
pub(crate) fn store(loc: u64, obj: Id) -> Id {
    with(|t| {
        unregister(t, loc);
        let live = if obj == 0 {
            0
        } else {
            // Checked under the table lock, so a release can't clear the
            // object's locations between this check and the registration.
            if is_live(obj) {
                obj
            } else {
                0
            }
        };
        if live != 0 {
            t.by_location.insert(loc, live);
            t.by_object.entry(live).or_default().insert(loc);
        }
        // SAFETY: the caller passes the address of a weak pointer.
        unsafe { mem::write(loc, live) };
        live
    })
}

/// The object at `loc`, retained, or nil if it is gone or going.
pub(crate) fn load_retained(loc: u64) -> Id {
    with(|_| {
        // SAFETY: the caller passes the address of a weak pointer.
        let obj: u64 = unsafe { mem::read(loc) };
        retain_if_live(obj)
    })
}

/// Sets every weak reference to `obj` to nil.
pub(crate) fn clear(obj: Id) {
    with(|t| {
        if let Some(locs) = t.by_object.remove(&obj) {
            for loc in locs {
                t.by_location.remove(&loc);
                // SAFETY: a registered weak location.
                unsafe { mem::write(loc, 0u64) };
            }
        }
    })
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_objc_initWeak", |m| {
            let (loc, obj) = (m.x(0), m.x(1));
            with(|t| unregister(t, loc));
            ret(m, store(loc, obj))
        }),
        ("_objc_initWeakOrNil", |m| {
            let (loc, obj) = (m.x(0), m.x(1));
            with(|t| unregister(t, loc));
            ret(m, store(loc, obj))
        }),
        ("_objc_storeWeak", |m| {
            let (loc, obj) = (m.x(0), m.x(1));
            ret(m, store(loc, obj))
        }),
        ("_objc_storeWeakOrNil", |m| {
            let (loc, obj) = (m.x(0), m.x(1));
            ret(m, store(loc, obj))
        }),
        ("_objc_loadWeakRetained", |m| {
            let loc = m.x(0);
            ret(m, load_retained(loc))
        }),
        ("_objc_loadWeak", |m| {
            let loc = m.x(0);
            ret(m, autorelease(load_retained(loc)))
        }),
        ("_objc_destroyWeak", |m| {
            let loc = m.x(0);
            store(loc, 0);
            Ok(())
        }),
        ("_objc_copyWeak", |m| {
            let (to, from) = (m.x(0), m.x(1));
            let obj = load_retained(from);
            store(to, obj);
            super::release(m, obj)
        }),
        ("_objc_moveWeak", |m| {
            let (to, from) = (m.x(0), m.x(1));
            let obj = load_retained(from);
            store(to, obj);
            store(from, 0);
            super::release(m, obj)
        }),
    ]
}
