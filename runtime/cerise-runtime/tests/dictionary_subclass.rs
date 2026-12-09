//! An NSDictionary subclass that keeps its own storage, as React Native's
//! _RCTTypedModuleConstants does, read through NSDictionary's methods.

use cerise_abi::{Machine, Result, Trap};
use cerise_runtime::{foundation, objc};

/// A machine that can only call host functions.
#[derive(Default)]
struct HostOnly {
    x: [u64; 31],
    d: [f64; 32],
    tail: Option<u64>,
}

impl Machine for HostOnly {
    fn x(&self, i: usize) -> u64 {
        self.x[i]
    }
    fn set_x(&mut self, i: usize, v: u64) {
        self.x[i] = v;
    }
    fn d(&self, i: usize) -> f64 {
        self.d[i]
    }
    fn set_d(&mut self, i: usize, v: f64) {
        self.d[i] = v;
    }
    fn sp(&self) -> u64 {
        0
    }
    fn call(&mut self, mut addr: u64, x: &[u64], d: &[f64]) -> Result<()> {
        self.x[..x.len()].copy_from_slice(x);
        self.d[..d.len()].copy_from_slice(d);
        loop {
            let (f, _) = cerise_abi::lookup(addr)
                .ok_or(Trap::Crash(format!("not a host function: {addr:#x}")))?;
            let saved = self.tail.take();
            f(self)?;
            match std::mem::replace(&mut self.tail, saved) {
                Some(next) => addr = next,
                None => return Ok(()),
            }
        }
    }
    fn tail_call(&mut self, addr: u64) {
        self.tail = Some(addr);
    }
}

/// The dictionary the subclass forwards its primitives to.
static INNER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn inner() -> u64 {
    INNER.load(std::sync::atomic::Ordering::SeqCst)
}

#[test]
fn foundation_methods_use_a_subclass_s_primitives() {
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    let a = foundation::string("a");
    let one = foundation::string("one");
    let d = foundation::collections::dictionary(m, &[(a, one)]).unwrap();
    INNER.store(objc::retain(d), std::sync::atomic::Ordering::SeqCst);

    let sup = objc::class_named("NSDictionary");
    let cls = objc::define_class("TypedConstants", sup, false);
    objc::add_method(cls, "count", |m| {
        let n = objc::send(m, inner(), "count", &[])?;
        m.set_x(0, n);
        Ok(())
    });
    objc::add_method(cls, "objectForKey:", |m| {
        let key = m.x(2);
        let v = objc::send(m, inner(), "objectForKey:", &[key])?;
        m.set_x(0, v);
        Ok(())
    });
    objc::add_method(cls, "keyEnumerator", |m| {
        let e = objc::send(m, inner(), "keyEnumerator", &[])?;
        m.set_x(0, e);
        Ok(())
    });
    let obj = objc::send(m, cls, "new", &[]).unwrap();

    // Subscripting, as `value[key]` compiles.
    assert_eq!(
        objc::send(m, obj, "objectForKeyedSubscript:", &[a]).unwrap(),
        one
    );
    let keys = objc::send(m, obj, "allKeys", &[]).unwrap();
    assert_eq!(objc::send(m, keys, "count", &[]).unwrap(), 1);

    // Fast enumeration, as `for (id k in dict)` compiles.
    let state = vec![0u64; 8].leak();
    let buffer = vec![0u64; 4].leak();
    let n = objc::send(
        m,
        obj,
        "countByEnumeratingWithState:objects:count:",
        &[state.as_mut_ptr() as u64, buffer.as_mut_ptr() as u64, 4],
    )
    .unwrap();
    assert_eq!(n, 1);
    // SAFETY: the enumeration state's items pointer.
    let first = unsafe { *(state[1] as *const u64) };
    assert_eq!(foundation::string_value(first).unwrap(), "a");
}
