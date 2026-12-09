//! NSString and NSMutableString convenience constructors, sent the way app
//! code sends them.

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

#[test]
fn mutable_string_constructors_make_mutable_strings() {
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    let mutable = objc::class_named("NSMutableString").unwrap();
    let plain = objc::class_named("NSString").unwrap();
    let hello = foundation::string("hello");
    let made = [
        objc::send(m, mutable, "string", &[]).unwrap(),
        objc::send(m, mutable, "stringWithString:", &[hello]).unwrap(),
        objc::send(
            m,
            mutable,
            "stringWithUTF8String:",
            &[c"hi".as_ptr() as u64],
        )
        .unwrap(),
    ];
    for s in made {
        assert!(objc::is_kind_of(s, "NSMutableString"));
        objc::send(m, s, "appendString:", &[hello]).unwrap();
    }
    assert_eq!(foundation::string_value(made[0]).unwrap(), "hello");
    assert_eq!(foundation::string_value(made[2]).unwrap(), "hihello");
    // NSString's stay immutable.
    let s = objc::send(m, plain, "string", &[]).unwrap();
    assert!(!objc::is_kind_of(s, "NSMutableString"));
}
