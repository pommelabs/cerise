//! Mach clocks, CFUUID and IOKit, called the way app code calls them.

use cerise_abi::{Machine, Result, Trap};
use cerise_runtime::exports;

/// A machine that can only call host functions, with a stack for
/// arguments that don't fit in registers.
#[derive(Default)]
struct HostOnly {
    x: [u64; 31],
    d: [f64; 32],
    sp: u64,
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
    fn call(&mut self, addr: u64, x: &[u64], d: &[f64]) -> Result<()> {
        self.x[..x.len()].copy_from_slice(x);
        self.d[..d.len()].copy_from_slice(d);
        let (f, _) = cerise_abi::lookup(addr)
            .ok_or(Trap::Crash(format!("not a host function: {addr:#x}")))?;
        f(self)
    }
    fn tail_call(&mut self, _: u64) {}
}

fn call(m: &mut HostOnly, symbol: &str, x: &[u64]) -> u64 {
    let addr = exports::lookup(symbol).unwrap().address();
    m.call(addr, x, &[]).unwrap();
    m.x(0)
}

#[test]
fn mach_clocks_tell_uptime_and_calendar_time() {
    let m = &mut HostOnly::default();
    let port = Box::leak(Box::new(0u32)) as *mut u32 as u64;
    let ts = Box::leak(Box::new([0u32; 2])) as *mut [u32; 2];
    assert_eq!(call(m, "_host_get_clock_service", &[0x103, 1, port]), 0);
    assert_eq!(
        call(
            m,
            "_clock_get_time",
            &[unsafe { *(port as *const u32) } as u64, ts as u64]
        ),
        0
    );
    let [sec, nsec] = unsafe { *ts };
    assert!(sec > 1_700_000_000, "calendar seconds {sec}");
    assert!(nsec < 1_000_000_000);
    assert_eq!(call(m, "_host_get_clock_service", &[0x103, 0, port]), 0);
    assert_eq!(
        call(
            m,
            "_clock_get_time",
            &[unsafe { *(port as *const u32) } as u64, ts as u64]
        ),
        0
    );
    assert!(unsafe { (*ts)[0] } < 1_000_000, "uptime is small");
    assert_eq!(call(m, "_clock_get_time", &[0x9999, ts as u64]), 4);
}

#[test]
fn constant_uuids_are_shared_and_give_back_their_bytes() {
    cerise_runtime::setup();
    let bytes: [u8; 16] = std::array::from_fn(|i| 0x10 + i as u8);
    // Bytes 7..15 go on the stack, a byte each.
    let stack = Box::leak(Box::new([0u8; 16]));
    stack[..9].copy_from_slice(&bytes[7..]);
    let m = &mut HostOnly {
        sp: stack.as_ptr() as u64,
        ..Default::default()
    };
    let mut args = vec![0u64];
    args.extend(bytes[..7].iter().map(|&b| b as u64));
    let a = call(m, "_CFUUIDGetConstantUUIDWithBytes", &args);
    let b = call(m, "_CFUUIDGetConstantUUIDWithBytes", &args);
    assert_ne!(a, 0);
    assert_eq!(a, b);
    let lo = call(m, "_CFUUIDGetUUIDBytes", &[a]);
    let hi = m.x(1);
    assert_eq!(lo.to_le_bytes(), bytes[..8]);
    assert_eq!(hi.to_le_bytes(), bytes[8..]);
    let c = call(m, "_CFUUIDCreateFromUUIDBytes", &[0, lo, hi]);
    assert_ne!(c, a);
    assert_eq!(call(m, "_CFUUIDGetUUIDBytes", &[c]), lo);
}

#[test]
fn iokit_matching_succeeds_and_finds_nothing() {
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    let iter = Box::leak(Box::new(0xffff_ffffu32)) as *mut u32;
    let dict = call(m, "_IOServiceMatching", &[0]);
    assert_ne!(dict, 0, "a dictionary the app can add keys to");
    assert_eq!(
        call(m, "_IOServiceGetMatchingServices", &[0, dict, iter as u64]),
        0
    );
    assert_eq!(unsafe { *iter }, 0);
    assert_eq!(call(m, "_IOIteratorNext", &[0]), 0);
}
