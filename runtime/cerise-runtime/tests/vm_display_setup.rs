//! The setup a VM display view controller does as its view loads: game
//! controllers, pencil and pointer interactions.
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
fn there_are_no_game_controllers() {
    cerise_runtime::setup();
    let mut m = HostOnly::default();
    let cls = objc::class_named("GCController").unwrap();
    let list = objc::send(&mut m, cls, "controllers", &[]).unwrap();
    assert_eq!(objc::send(&mut m, list, "count", &[]).unwrap(), 0);
    assert_eq!(objc::send(&mut m, cls, "current", &[]).unwrap(), 0);
}

#[test]
fn pencil_and_pointer_interactions_join_a_view() {
    cerise_runtime::setup();
    let mut m = HostOnly::default();
    let view = objc::class_named("UIView").unwrap();
    let view = objc::send(&mut m, view, "new", &[]).unwrap();
    let delegate = objc::send(&mut m, view, "self", &[]).unwrap();

    let cls = objc::class_named("UIPencilInteraction").unwrap();
    let pencil = objc::send(&mut m, cls, "new", &[]).unwrap();
    objc::send(&mut m, pencil, "setDelegate:", &[delegate]).unwrap();
    objc::send(&mut m, view, "addInteraction:", &[pencil]).unwrap();
    assert_eq!(objc::send(&mut m, pencil, "view", &[]).unwrap(), view);
    assert_eq!(
        objc::send(&mut m, pencil, "delegate", &[]).unwrap(),
        delegate
    );

    let cls = objc::class_named("UIPointerInteraction").unwrap();
    let pointer = objc::send(&mut m, cls, "alloc", &[]).unwrap();
    let pointer = objc::send(&mut m, pointer, "initWithDelegate:", &[delegate]).unwrap();
    objc::send(&mut m, view, "addInteraction:", &[pointer]).unwrap();
    let all = objc::send(&mut m, view, "interactions", &[]).unwrap();
    assert_eq!(objc::send(&mut m, all, "count", &[]).unwrap(), 2);

    let cls = objc::class_named("UIPointerRegion").unwrap();
    let region = objc::send_f(
        &mut m,
        cls,
        "regionWithRect:identifier:",
        &[0],
        &[1.0, 2.0, 3.0, 4.0],
    )
    .unwrap();
    objc::send(&mut m, region, "rect", &[]).unwrap();
    assert_eq!((m.d(0), m.d(1), m.d(2), m.d(3)), (1.0, 2.0, 3.0, 4.0));
    let cls = objc::class_named("UIPointerStyle").unwrap();
    assert_ne!(
        objc::send(&mut m, cls, "hiddenPointerStyle", &[]).unwrap(),
        0
    );
}
