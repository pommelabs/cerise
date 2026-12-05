//! The OSAtomic functions, called the way app code calls them, on host
//! memory.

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

#[test]
fn arithmetic_returns_the_new_value() {
    let m = &mut HostOnly::default();
    let v = Box::leak(Box::new(5i32));
    let p = v as *mut i32 as u64;
    assert_eq!(call(m, "_OSAtomicAdd32", &[3, p]) as i32, 8);
    assert_eq!(call(m, "_OSAtomicIncrement32Barrier", &[p]) as i32, 9);
    assert_eq!(call(m, "_OSAtomicDecrement32", &[p]) as i32, 8);
    assert_eq!(call(m, "_OSAtomicAdd32", &[(-10i64) as u64, p]) as i64, -2);
    assert_eq!(call(m, "_OSAtomicOr32", &[0x10, p]) as i32, -2 | 0x10);
    let w = Box::leak(Box::new(1i64 << 40));
    let q = w as *mut i64 as u64;
    assert_eq!(call(m, "_OSAtomicIncrement64", &[q]), (1 << 40) + 1);
}

#[test]
fn compare_and_swap_reports_whether_it_swapped() {
    let m = &mut HostOnly::default();
    let v = Box::leak(Box::new(7i32));
    let p = v as *mut i32 as u64;
    assert_eq!(call(m, "_OSAtomicCompareAndSwap32Barrier", &[6, 1, p]), 0);
    assert_eq!(call(m, "_OSAtomicCompareAndSwap32Barrier", &[7, 1, p]), 1);
    assert_eq!(*v, 1);
    let ptr = Box::leak(Box::new(0u64));
    let q = ptr as *mut u64 as u64;
    assert_eq!(call(m, "_OSAtomicCompareAndSwapPtr", &[0, q, q]), 1);
    assert_eq!(*ptr, q);
}

#[test]
fn test_and_set_numbers_bits_from_the_top_of_the_first_byte() {
    let m = &mut HostOnly::default();
    let bytes = Box::leak(Box::new([0u8; 2]));
    let p = bytes.as_mut_ptr() as u64;
    assert_eq!(call(m, "_OSAtomicTestAndSet", &[0, p]), 0);
    assert_eq!(call(m, "_OSAtomicTestAndSet", &[9, p]), 0);
    assert_eq!(*bytes, [0x80, 0x40]);
    assert_eq!(call(m, "_OSAtomicTestAndClear", &[9, p]), 1);
    assert_eq!(*bytes, [0x80, 0x00]);
}

#[test]
fn spin_locks() {
    let m = &mut HostOnly::default();
    let lock = Box::leak(Box::new(0i32));
    let p = lock as *mut i32 as u64;
    call(m, "_OSSpinLockLock", &[p]);
    assert_eq!(call(m, "_OSSpinLockTry", &[p]), 0);
    call(m, "_OSSpinLockUnlock", &[p]);
    assert_eq!(call(m, "_OSSpinLockTry", &[p]), 1);
}
