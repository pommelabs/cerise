//! A view draws at the screen's scale, as on iOS, except an OpenGL ES view,
//! which draws at 1 until the app raises it.

use cerise_abi::{Machine, Result, Trap};
use cerise_runtime::env::{Control, Device, Environment, FrontEnd};
use cerise_runtime::graphics::Frame;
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

struct Never;

impl FrontEnd for Never {
    fn frame(&mut self, _frame: &Frame) -> Control {
        Control::Exit(0)
    }
}

fn scale_of(m: &mut HostOnly, view: u64) -> f64 {
    objc::send(m, view, "contentScaleFactor", &[]).unwrap();
    m.d(0)
}

fn view(m: &mut HostOnly, class: &str) -> u64 {
    let cls = objc::class_named(class).unwrap();
    let v = objc::send(m, cls, "alloc", &[]).unwrap();
    objc::send_f(m, v, "initWithFrame:", &[], &[0.0, 0.0, 120.0, 80.0]).unwrap()
}

#[test]
fn views_draw_at_the_screen_scale() {
    cerise_runtime::start(Environment::with_front_end(
        Device {
            name: "Test".into(),
            width: 393.0,
            height: 852.0,
            scale: 3.0,
            safe_area: [59.0, 0.0, 34.0, 0.0],
        },
        plist::Dictionary::new(),
        "/nonexistent".into(),
        Box::new(Never),
    ));
    let mut m = HostOnly::default();
    let mtk = view(&mut m, "MTKView");
    assert_eq!(scale_of(&mut m, mtk), 3.0);
    // Its drawable follows once it draws: the view's size in pixels.
    objc::send(&mut m, mtk, "draw", &[]).unwrap();
    objc::send(&mut m, mtk, "drawableSize", &[]).unwrap();
    assert_eq!((m.d(0), m.d(1)), (360.0, 240.0));
    let plain = view(&mut m, "UIView");
    objc::send(&mut m, plain, "layer", &[]).unwrap();
    assert_eq!(scale_of(&mut m, plain), 3.0);
    let gl = view(&mut m, "GLKView");
    assert_eq!(scale_of(&mut m, gl), 1.0);
    objc::send_f(&mut m, gl, "setContentScaleFactor:", &[], &[2.0]).unwrap();
    assert_eq!(scale_of(&mut m, gl), 2.0);
}
