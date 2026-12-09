//! NSAutoreleasePool, the manual-retain-release way to make an autorelease
//! pool (`NSAutoreleasePool *pool = [[NSAutoreleasePool alloc] init];` in
//! every iPhone OS 2 and 3 `main`). A pool is a push of the same stack
//! `objc_autoreleasePoolPush` uses; draining or releasing it pops back to
//! it, releasing what was autoreleased since, the pools nested in it
//! included, and frees the pool.

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use crate::objc::{self, Class, Id, Payload};

#[derive(Default)]
struct PoolData {
    /// The `objc_autoreleasePoolPush` token; 0 once drained.
    token: u64,
}

impl Payload for PoolData {
    fn references(&self) -> Vec<Id> {
        Vec::new()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn init(m: &mut dyn Machine) -> Result<()> {
    let this = m.x(0);
    let token = objc::pool_push();
    objc::payload(this, |d: &mut PoolData| d.token = token);
    ret(m, this)
}

/// `drain` and `release`: a pool is never retained, so either ends it.
fn drain(m: &mut dyn Machine) -> Result<()> {
    let this = m.x(0);
    let token = objc::payload(this, |d: &mut PoolData| std::mem::take(&mut d.token));
    if token != 0 {
        objc::pool_pop(m, token)?;
    }
    objc::dispose(m, this)?;
    ret(m, 0)
}

fn add_object(m: &mut dyn Machine) -> Result<()> {
    objc::autorelease(m.x(2));
    ret(m, 0)
}

fn same(m: &mut dyn Machine) -> Result<()> {
    let this = m.x(0);
    ret(m, this)
}

pub(crate) fn setup(nsobject: Class) {
    let cls = objc::define_class("NSAutoreleasePool", Some(nsobject), true);
    for (sel, f) in [
        ("init", init as HostFn),
        ("drain", drain),
        ("release", drain),
        ("addObject:", add_object),
        // A pool can't be retained or autoreleased; it lives until drained.
        ("retain", same),
        ("autorelease", same),
    ] {
        objc::add_method(cls, sel, f);
    }
    objc::add_class_method(cls, "addObject:", add_object);
}
