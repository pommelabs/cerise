//! NSLock, NSRecursiveLock, NSCondition and NSConditionLock, on the same
//! host locks as pthread mutexes: waiting blocks the calling thread.

use std::sync::Arc;
use std::time::{Duration, Instant};

use cerise_abi::{HostFn, Machine, Result};

use super::{date, ret, ret_bool, string_value};
use crate::libsystem::sync::{Cond, HostLock};
use crate::objc::{self, Class, Id, Payload};

#[derive(Default)]
struct LockData {
    lock: Arc<HostLock>,
    cond: Arc<Cond>,
    name: Id,
    /// NSConditionLock's condition.
    condition: i64,
    recursive: bool,
}

impl Payload for LockData {
    fn references(&self) -> Vec<Id> {
        if self.name == 0 {
            Vec::new()
        } else {
            vec![self.name]
        }
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn parts(obj: Id) -> (Arc<HostLock>, Arc<Cond>, bool) {
    objc::payload(obj, |d: &mut LockData| {
        (d.lock.clone(), d.cond.clone(), d.recursive)
    })
}

fn init(m: &mut dyn Machine, recursive: bool) -> Result<()> {
    let obj = m.x(0);
    objc::payload(obj, |d: &mut LockData| d.recursive = recursive);
    ret(m, obj)
}

fn lock(m: &mut dyn Machine) -> Result<()> {
    let (l, _, recursive) = parts(m.x(0));
    if !l.get(recursive).lock() {
        // Locking an NSLock twice on one thread deadlocks on iOS.
        crate::env::log("*** -[NSLock lock]: deadlock (the lock is already held by this thread)");
        loop {
            if crate::process::ending() {
                return Err(cerise_abi::Trap::Exit(0));
            }
            crate::sched::sleep(Duration::from_millis(50));
        }
    }
    Ok(())
}

fn unlock(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let (l, _, recursive) = parts(obj);
    if !l.get(recursive).unlock() {
        let name = objc::class_name(objc::isa(obj));
        crate::env::log(&format!(
            "*** -[{name} unlock]: lock ({obj:#x}) unlocked from thread which did not lock it"
        ));
    }
    Ok(())
}

fn try_lock(m: &mut dyn Machine) -> Result<()> {
    let (l, _, recursive) = parts(m.x(0));
    ret_bool(m, l.get(recursive).try_lock())
}

/// Takes the lock by `deadline`, polling, as `lockBeforeDate:` does.
fn lock_until(l: &HostLock, recursive: bool, deadline: Option<Instant>) -> bool {
    loop {
        if l.get(recursive).try_lock() {
            return true;
        }
        if deadline.is_some_and(|d| crate::sched::now() >= d) || crate::process::ending() {
            return false;
        }
        crate::sched::sleep(Duration::from_millis(1));
    }
}

fn lock_before_date(m: &mut dyn Machine) -> Result<()> {
    let (obj, limit) = (m.x(0), m.x(2));
    let (l, _, recursive) = parts(obj);
    let deadline = date::time_of(limit).and_then(date::deadline_at);
    ret_bool(m, lock_until(&l, recursive, deadline))
}

fn wait(m: &mut dyn Machine) -> Result<()> {
    let (l, c, recursive) = parts(m.x(0));
    c.wait(&l.get(recursive), None);
    Ok(())
}

fn wait_until(m: &mut dyn Machine) -> Result<()> {
    let (obj, limit) = (m.x(0), m.x(2));
    let (l, c, recursive) = parts(obj);
    let deadline = date::time_of(limit).and_then(date::deadline_at);
    ret_bool(m, c.wait(&l.get(recursive), deadline))
}

fn condition(obj: Id) -> i64 {
    objc::payload(obj, |d: &mut LockData| d.condition)
}

/// Waits until the condition lock's condition is `want`, holding its lock.
fn lock_when(obj: Id, want: i64, deadline: Option<Instant>) -> bool {
    let (l, c, _) = parts(obj);
    if !lock_until(&l, false, deadline) {
        return false;
    }
    while condition(obj) != want {
        if !c.wait(&l.get(false), deadline) && condition(obj) != want {
            l.get(false).unlock();
            return false;
        }
    }
    true
}

fn name(m: &mut dyn Machine) -> Result<()> {
    let v = objc::payload(m.x(0), |d: &mut LockData| d.name);
    ret(m, v)
}

fn set_name(m: &mut dyn Machine) -> Result<()> {
    let (obj, n) = (m.x(0), m.x(2));
    let copy = objc::send(m, n, "copy", &[])?;
    let old = objc::payload(obj, |d: &mut LockData| std::mem::replace(&mut d.name, copy));
    objc::release(m, old)
}

fn description(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let n = objc::payload(obj, |d: &mut LockData| d.name);
    let cls = objc::class_name(objc::isa(obj));
    let s = format!(
        "<{cls}: {obj:#x}>{{name = {}}}",
        string_value(n).unwrap_or_else(|| "(null)".into())
    );
    ret(m, super::string(&s))
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_method as im, define_class};
    let common: [(&str, HostFn); 6] = [
        ("lock", lock),
        ("unlock", unlock),
        ("name", name),
        ("setName:", set_name),
        ("description", description),
        ("lockBeforeDate:", lock_before_date),
    ];
    let lock_cls = define_class("NSLock", Some(nsobject), true);
    let recursive = define_class("NSRecursiveLock", Some(nsobject), true);
    let condition_cls = define_class("NSCondition", Some(nsobject), true);
    let condition_lock = define_class("NSConditionLock", Some(nsobject), true);
    for cls in [lock_cls, recursive, condition_cls, condition_lock] {
        for &(sel, f) in &common {
            im(cls, sel, f);
        }
        im(cls, "tryLock", try_lock);
    }
    im(lock_cls, "init", |m| init(m, false));
    im(recursive, "init", |m| init(m, true));
    im(condition_cls, "init", |m| init(m, false));
    im(condition_cls, "wait", wait);
    im(condition_cls, "waitUntilDate:", wait_until);
    im(condition_cls, "signal", |m| {
        parts(m.x(0)).1.signal(false);
        Ok(())
    });
    im(condition_cls, "broadcast", |m| {
        parts(m.x(0)).1.signal(true);
        Ok(())
    });
    im(condition_lock, "init", |m| init(m, false));
    im(condition_lock, "initWithCondition:", |m| {
        let (obj, c) = (m.x(0), m.x(2) as i64);
        objc::payload(obj, |d: &mut LockData| d.condition = c);
        ret(m, obj)
    });
    im(condition_lock, "condition", |m| {
        let c = condition(m.x(0));
        ret(m, c as u64)
    });
    im(condition_lock, "lockWhenCondition:", |m| {
        let (obj, c) = (m.x(0), m.x(2) as i64);
        lock_when(obj, c, None);
        Ok(())
    });
    im(condition_lock, "tryLockWhenCondition:", |m| {
        let (obj, c) = (m.x(0), m.x(2) as i64);
        let (l, _, _) = parts(obj);
        let v = if l.get(false).try_lock() {
            if condition(obj) == c {
                true
            } else {
                l.get(false).unlock();
                false
            }
        } else {
            false
        };
        ret_bool(m, v)
    });
    im(condition_lock, "lockWhenCondition:beforeDate:", |m| {
        let (obj, c, limit) = (m.x(0), m.x(2) as i64, m.x(3));
        let deadline = date::time_of(limit).and_then(date::deadline_at);
        let v = lock_when(obj, c, deadline);
        ret_bool(m, v)
    });
    im(condition_lock, "unlockWithCondition:", |m| {
        let (obj, c) = (m.x(0), m.x(2) as i64);
        let (l, cond, _) = parts(obj);
        objc::payload(obj, |d: &mut LockData| d.condition = c);
        cond.signal(true);
        l.get(false).unlock();
        Ok(())
    });
}
