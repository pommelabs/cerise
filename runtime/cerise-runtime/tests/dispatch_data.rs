//! Dispatch data, made and taken apart the way app code does it.

use cerise_abi::{Machine, Result, Trap};
use cerise_runtime::exports;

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

fn call(m: &mut dyn Machine, symbol: &str, x: &[u64]) -> u64 {
    let addr = exports::lookup(symbol).unwrap().address();
    m.call(addr, x, &[]).unwrap();
    m.x(0)
}

fn bytes(m: &mut dyn Machine, d: u64) -> Vec<u8> {
    let (mut ptr, mut size) = (0u64, 0u64);
    call(
        m,
        "_dispatch_data_create_map",
        &[d, &mut ptr as *mut u64 as u64, &mut size as *mut u64 as u64],
    );
    // SAFETY: the map's bytes, `size` of them.
    unsafe { std::slice::from_raw_parts(ptr as *const u8, size as usize) }.to_vec()
}

#[test]
fn concat_and_subrange() {
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    let a = call(
        m,
        "_dispatch_data_create",
        &[b"hello ".as_ptr() as u64, 6, 0, 0],
    );
    let b = call(
        m,
        "_dispatch_data_create",
        &[b"world".as_ptr() as u64, 5, 0, 0],
    );
    let ab = call(m, "_dispatch_data_create_concat", &[a, b]);
    assert_eq!(call(m, "_dispatch_data_get_size", &[ab]), 11);
    assert_eq!(bytes(m, ab), b"hello world");
    let sub = call(m, "_dispatch_data_create_subrange", &[ab, 6, 100]);
    assert_eq!(bytes(m, sub), b"world");
    let empty = exports::lookup("__dispatch_data_empty").unwrap().address();
    assert_eq!(call(m, "_dispatch_data_get_size", &[empty]), 0);
    let same = call(m, "_dispatch_data_create_concat", &[empty, b]);
    assert_eq!(bytes(m, same), b"world");
}
