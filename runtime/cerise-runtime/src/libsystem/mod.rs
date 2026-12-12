//! libSystem: the C library, threads, dyld's queries and the other system
//! calls that arm64 libraries such as the Swift runtime and libc++ make.
//!
//! An app's own code rarely calls these directly, but the open-source
//! dylibs pomme runs next to it do: `malloc` and `memcpy`, `pthread` keys,
//! `dladdr` and `getsectiondata`, `snprintf` and `fwrite(stdout)`. Each app
//! thread runs on its own host thread, so locks and waits are real.

mod commoncrypto;
mod commonhmac;
pub(crate) mod cwd;
pub mod dyld;
mod extra;
mod fast;
mod format;
mod fs;
mod iconv;
mod iokit;
mod jump;
mod kqueue;
mod math;
mod memory;
mod osatomic;
pub(crate) mod pipe;
pub(crate) mod posix;
pub(crate) mod process;
pub mod socket;
mod stdio;
mod string;
pub(crate) mod sync;
pub(crate) mod thread;
mod unix;
mod unixsock;
mod uuid;
mod zlib;

use cerise_abi::{HostFn, Machine, Result};

pub(crate) use format::{c_bytes, printf};
pub use process::{backtrace, set_args};

/// Seconds since the app started, on `mach_absolute_time`'s clock.
pub(crate) fn uptime_seconds() -> f64 {
    process::uptime_nanos() as f64 / 1e9
}
pub use thread::{set_stack, set_thread_data};

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn ret_i(m: &mut dyn Machine, v: i64) -> Result<()> {
    ret(m, v as u64)
}

/// Reads variadic arguments. Apple's arm64 ABI passes every variadic
/// argument in its own 8-byte stack slot, and a `va_list` is a pointer to
/// the next slot, so both cases read the same way.
pub(crate) struct VaList(pub u64);

impl VaList {
    pub(crate) fn next(&mut self) -> u64 {
        // SAFETY: the caller passed (at least) as many slots as the format
        // asks for, as C requires.
        let v = unsafe { crate::mem::read(self.0) };
        self.0 += 8;
        v
    }
}

/// The libSystem functions, by import name.
pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    let mut v = Vec::new();
    v.extend(memory::functions());
    v.extend(string::functions());
    v.extend(math::functions());
    v.extend(stdio::functions());
    v.extend(thread::functions());
    v.extend(osatomic::functions());
    v.extend(process::functions());
    v.extend(dyld::functions());
    v.extend(posix::functions());
    v.extend(fs::functions());
    v.extend(extra::functions());
    v.extend(iconv::functions());
    v.extend(kqueue::functions());
    v.extend(uuid::functions());
    v.extend(commoncrypto::functions());
    v.extend(commonhmac::functions());
    v.extend(pipe::functions());
    v.extend(socket::functions());
    v.extend(unixsock::functions());
    v.extend(zlib::functions());
    v.extend(unix::functions());
    v.extend(iokit::functions());
    v
}

/// The libSystem data symbols, by import name.
pub(crate) fn data() -> Vec<(&'static str, u64)> {
    let mut v = Vec::new();
    v.extend(stdio::data());
    v.extend(process::data());
    v.extend(string::data());
    v.extend(posix::data());
    v.extend(jump::data());
    v.extend(fast::data());
    v.extend(iokit::data());
    v
}

/// Forgets the previous app's state: open files, thread keys, images.
pub(crate) fn reset() {
    stdio::reset();
    thread::reset();
    dyld::reset();
}
