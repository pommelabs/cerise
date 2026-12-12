//! UIInputView, the bar above the keyboard, as a Swift subclass makes one.

use cerise_abi::{Machine, Result, Trap};
use cerise_runtime::{mem, objc};

/// A machine that can only call host functions, with a stack for
/// arguments past the eighth.
struct HostOnly {
    x: [u64; 31],
    d: [f64; 32],
    sp: u64,
    tail: Option<u64>,
}

impl Default for HostOnly {
    fn default() -> Self {
        HostOnly {
            x: [0; 31],
            d: [0.0; 32],
            sp: mem::alloc(256),
            tail: None,
        }
    }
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
        self.sp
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
fn input_views_keep_their_style_and_frame() {
    cerise_runtime::setup();
    let mut m = HostOnly::default();
    let cls = objc::class_named("UIInputView").expect("UIInputView");
    let v = objc::send(&mut m, cls, "alloc", &[]).unwrap();
    // UIInputViewStyleKeyboard.
    let v = objc::send_f(
        &mut m,
        v,
        "initWithFrame:inputViewStyle:",
        &[1],
        &[0.0, 0.0, 320.0, 44.0],
    )
    .unwrap();
    assert_ne!(v, 0);
    assert_eq!(objc::send(&mut m, v, "inputViewStyle", &[]).unwrap(), 1);
    objc::send(&mut m, v, "frame", &[]).unwrap();
    assert_eq!((m.d(2), m.d(3)), (320.0, 44.0));
    assert_eq!(objc::send(&mut m, v, "allowsSelfSizing", &[]).unwrap(), 0);
    objc::send(&mut m, v, "setAllowsSelfSizing:", &[1]).unwrap();
    assert_eq!(objc::send(&mut m, v, "allowsSelfSizing", &[]).unwrap(), 1);
}
