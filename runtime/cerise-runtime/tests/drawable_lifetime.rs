//! A drawable and everything it owns is freed once a frame is done with it.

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

fn s(m: &mut HostOnly, obj: u64, sel: &str, args: &[u64]) -> u64 {
    objc::send(m, obj, sel, args).unwrap()
}

/// One frame the way a renderer draws one: a drawable, a pass that clears
/// its texture, then present and commit, all inside an autorelease pool.
fn frame(m: &mut HostOnly, layer: u64, queue: u64) {
    let token = objc::pool_push();
    let d = s(m, layer, "nextDrawable", &[]);
    assert_ne!(d, 0);
    let tex = s(m, d, "texture", &[]);
    let cls = objc::class_named("MTLRenderPassDescriptor").unwrap();
    let pass = s(m, cls, "renderPassDescriptor", &[]);
    let attachments = s(m, pass, "colorAttachments", &[]);
    let color = s(m, attachments, "objectAtIndexedSubscript:", &[0]);
    s(m, color, "setTexture:", &[tex]);
    s(m, color, "setLoadAction:", &[2]);
    let cb = s(m, queue, "commandBuffer", &[]);
    let enc = s(m, cb, "renderCommandEncoderWithDescriptor:", &[pass]);
    s(m, enc, "endEncoding", &[]);
    s(m, cb, "presentDrawable:", &[d]);
    s(m, cb, "commit", &[]);
    s(m, cb, "waitUntilCompleted", &[]);
    objc::pool_pop(m, token).unwrap();
}

#[test]
fn presented_drawables_are_freed() {
    cerise_runtime::setup();
    let mut m = HostOnly::default();
    let create = cerise_runtime::exports::lookup("_MTLCreateSystemDefaultDevice").unwrap();
    m.call(create.address(), &[], &[]).unwrap();
    let device = m.x(0);
    let queue = s(&mut m, device, "newCommandQueue", &[]);
    let cls = objc::class_named("CAMetalLayer").unwrap();
    let layer = s(&mut m, cls, "new", &[]);
    s(&mut m, layer, "setDevice:", &[device]);
    s(&mut m, layer, "setPixelFormat:", &[80]);
    objc::send_f(&mut m, layer, "setDrawableSize:", &[], &[64.0, 32.0]).unwrap();
    frame(&mut m, layer, queue);
    let after_one = cerise_runtime::metal::live_texture_blocks();
    for _ in 0..10 {
        frame(&mut m, layer, queue);
    }
    // The layer keeps showing the last frame's surface, and nothing more.
    assert_eq!(cerise_runtime::metal::live_texture_blocks(), after_one);
}
