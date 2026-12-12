//! What a main run loop pass autoreleases is released at the end of the
//! pass, even when the frame loop runs the pass because the frame is due.

use std::sync::atomic::{AtomicBool, Ordering};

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

static FREED: AtomicBool = AtomicBool::new(false);

#[test]
fn a_timer_s_autoreleased_objects_go_with_its_pass() {
    cerise_runtime::setup();
    let mut m = HostOnly::default();
    let nsobject = objc::class_named("NSObject").unwrap();
    let doomed = objc::define_class("PoolTestDoomed", Some(nsobject), false);
    objc::add_method(doomed, "dealloc", |m| {
        FREED.store(true, Ordering::SeqCst);
        let (obj, nsobject) = (m.x(0), objc::class_named("NSObject").unwrap());
        objc::send_super(m, obj, nsobject, "dealloc", &[], &[]).map(drop)
    });
    let target = objc::define_class("PoolTestTarget", Some(nsobject), false);
    objc::add_method(target, "fire:", |m| {
        let cls = objc::class_named("PoolTestDoomed").unwrap();
        let obj = objc::send(m, cls, "new", &[])?;
        objc::autorelease(obj);
        Ok(())
    });
    let t = objc::send(&mut m, target, "new", &[]).unwrap();
    let timer_cls = objc::class_named("NSTimer").unwrap();
    let sel = objc::sel("fire:");
    let timer = objc::send_f(
        &mut m,
        timer_cls,
        "timerWithTimeInterval:target:selector:userInfo:repeats:",
        &[t, sel, 0, 0],
        &[0.0],
    )
    .unwrap();
    let rl = foundation::runloop::main_loop();
    let mode = foundation::string("kCFRunLoopDefaultMode");
    objc::send(&mut m, rl, "addTimer:forMode:", &[timer, mode]).unwrap();
    foundation::runloop::service_main(&mut m).unwrap();
    assert!(FREED.load(Ordering::SeqCst));
}
