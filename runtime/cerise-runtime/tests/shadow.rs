//! NSShadow, the value of NSShadowAttributeName, made and read the way React
//! Native's text attributes make it.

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

#[test]
fn shadow_keeps_its_offset_blur_and_colour() {
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    let cls = objc::class_named("NSShadow").unwrap();
    let shadow = objc::send(m, cls, "new", &[]).unwrap();
    // UIKit's default offset is (0, -3).
    objc::send(m, shadow, "shadowOffset", &[]).unwrap();
    assert_eq!((m.d(0), m.d(1)), (0.0, -3.0));
    objc::send_f(m, shadow, "setShadowOffset:", &[], &[2.0, 4.0]).unwrap();
    objc::send_f(m, shadow, "setShadowBlurRadius:", &[], &[5.0]).unwrap();
    let copy = objc::send(m, shadow, "copy", &[]).unwrap();
    objc::send(m, copy, "shadowOffset", &[]).unwrap();
    assert_eq!((m.d(0), m.d(1)), (2.0, 4.0));
    objc::send(m, copy, "shadowBlurRadius", &[]).unwrap();
    assert_eq!(m.d(0), 5.0);
    assert_eq!(objc::send(m, copy, "shadowColor", &[]).unwrap(), 0);
}
