//! Metal pipeline descriptors, set up the way renderers set them up.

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
fn pipeline_buffers_keep_their_mutability() {
    cerise_runtime::setup();
    let mut m = HostOnly::default();
    let cls = objc::class_named("MTLRenderPipelineDescriptor").unwrap();
    let d = objc::send(&mut m, cls, "new", &[]).unwrap();
    for (array, index) in [("vertexBuffers", 0), ("fragmentBuffers", 3)] {
        let a = objc::send(&mut m, d, array, &[]).unwrap();
        let b = objc::send(&mut m, a, "objectAtIndexedSubscript:", &[index]).unwrap();
        assert_ne!(b, 0);
        assert_eq!(objc::send(&mut m, b, "mutability", &[]).unwrap(), 0);
        // MTLMutabilityImmutable.
        objc::send(&mut m, b, "setMutability:", &[2]).unwrap();
        let again = objc::send(&mut m, a, "objectAtIndexedSubscript:", &[index]).unwrap();
        assert_eq!(again, b);
        assert_eq!(objc::send(&mut m, again, "mutability", &[]).unwrap(), 2);
    }
    let cls = objc::class_named("MTLComputePipelineDescriptor").unwrap();
    let d = objc::send(&mut m, cls, "new", &[]).unwrap();
    let a = objc::send(&mut m, d, "buffers", &[]).unwrap();
    assert_ne!(
        objc::send(&mut m, a, "objectAtIndexedSubscript:", &[1]).unwrap(),
        0
    );
}
