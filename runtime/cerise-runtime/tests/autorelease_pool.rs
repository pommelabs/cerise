//! NSAutoreleasePool, as iPhone OS 3 apps' `main` uses it: autoreleased
//! objects live until the pool that holds them is drained or released,
//! and draining a pool drains the pools nested in it.

use cerise_abi::{Machine, Result, Trap};
use cerise_runtime::objc;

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

fn send(m: &mut dyn Machine, recv: u64, sel: &str, args: &[u64]) -> u64 {
    objc::send(m, recv, sel, args).unwrap()
}

#[test]
fn pools_release_what_was_autoreleased_in_them() {
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    let pool_class = objc::class_named("NSAutoreleasePool").unwrap();
    let object_class = objc::class_named("NSObject").unwrap();

    let outer = send(m, pool_class, "alloc", &[]);
    let outer = send(m, outer, "init", &[]);
    let a = send(m, object_class, "new", &[]);
    objc::retain(a);
    send(m, a, "autorelease", &[]);
    assert_eq!(objc::retain_count(a), 2);

    let inner = send(m, pool_class, "alloc", &[]);
    let inner = send(m, inner, "init", &[]);
    let b = send(m, object_class, "new", &[]);
    objc::retain(b);
    send(m, pool_class, "addObject:", &[b]);
    let c = send(m, object_class, "new", &[]);
    objc::retain(c);
    send(m, inner, "addObject:", &[c]);
    send(m, inner, "drain", &[]);
    // The inner pool released b and c, not a.
    assert_eq!(objc::retain_count(b), 1);
    assert_eq!(objc::retain_count(c), 1);
    assert_eq!(objc::retain_count(a), 2);

    // Releasing the outer pool drains it, as `[pool release]` does in main.
    let nested = send(m, pool_class, "alloc", &[]);
    let _nested = send(m, nested, "init", &[]);
    let d = send(m, object_class, "new", &[]);
    objc::retain(d);
    send(m, d, "autorelease", &[]);
    send(m, outer, "release", &[]);
    assert_eq!(objc::retain_count(a), 1);
    assert_eq!(objc::retain_count(d), 1);
}
