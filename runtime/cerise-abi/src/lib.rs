//! The boundary between an app's code and the cerise runtime.
//!
//! An app's arm64 code runs on a CPU that someone else provides (pomme's
//! interpreter or translator). The cerise runtime is ordinary host code. The
//! two meet here:
//!
//! - App code reaches runtime functions through **host function addresses**:
//!   every runtime function the app can call gets a unique address from
//!   [`register`]. When the CPU is about to execute one of those addresses it
//!   calls the host function instead ([`lookup`]) and then returns to the
//!   caller's link register.
//! - Host functions read their arguments from, and write their results to,
//!   the [`Machine`]'s registers using the AAPCS64 rules Apple uses on iOS.
//! - The runtime calls back into app code (an app's method implementation,
//!   for example) with [`Machine::call`].
//!
//! Guest and host share one address space: an app pointer is a host pointer.

use std::sync::{Mutex, OnceLock};

/// Why execution stopped before the code it was running returned.
#[derive(Debug, Clone, PartialEq)]
pub enum Trap {
    /// The app asked to exit, or the front end ended the run.
    Exit(i32),
    /// The app called a function the runtime does not implement yet.
    MissingFunction(String),
    /// The CPU met an instruction it cannot execute.
    UnsupportedInstruction { pc: u64, word: u32 },
    /// Anything else that made the app crash.
    Crash(String),
}

impl std::fmt::Display for Trap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Trap::Exit(code) => write!(f, "exited with status {code}"),
            Trap::MissingFunction(name) => write!(f, "called unimplemented function {name}"),
            Trap::UnsupportedInstruction { pc, word } => {
                write!(f, "unsupported arm64 instruction {word:#010x} at {pc:#x}")
            }
            Trap::Crash(why) => write!(f, "crashed: {why}"),
        }
    }
}

impl std::error::Error for Trap {}

pub type Result<T> = std::result::Result<T, Trap>;

/// A CPU running app code, as seen from a host function.
pub trait Machine {
    /// General-purpose register `x0`..`x30`.
    fn x(&self, i: usize) -> u64;
    fn set_x(&mut self, i: usize, value: u64);
    /// The low 64 bits of SIMD and floating-point register `v0`..`v31`, as a double.
    fn d(&self, i: usize) -> f64;
    fn set_d(&mut self, i: usize, value: f64);
    fn sp(&self) -> u64;
    /// Calls the code at `addr` (app code or a host function) with the given
    /// integer and floating-point arguments, and returns once it returns. The
    /// results are left in `x0`, `x1` and `d0`..`d3`.
    fn call(&mut self, addr: u64, x: &[u64], d: &[f64]) -> Result<()>;
    /// Like [`Machine::call`], with more arguments on the stack: `stack`
    /// is copied to the bottom of the caller's frame, where the callee finds
    /// its stack arguments.
    fn call_with_stack(&mut self, addr: u64, x: &[u64], d: &[f64], stack: &[u8]) -> Result<()> {
        if stack.is_empty() {
            self.call(addr, x, d)
        } else {
            Err(Trap::MissingFunction(
                "calls with stack arguments on this machine".into(),
            ))
        }
    }
    /// Makes the current host function end with a tail call to `addr`: the
    /// CPU continues there with the registers as they are, and that code
    /// returns straight to the host function's caller.
    fn tail_call(&mut self, addr: u64);
}

/// A runtime function callable from app code.
pub type HostFn = fn(&mut dyn Machine) -> Result<()>;

#[derive(Clone, Copy)]
struct Entry {
    func: HostFn,
    name: &'static str,
}

struct Registry {
    base: u64,
    entries: Vec<Entry>,
}

const SLOTS: usize = 1 << 16;

fn registry() -> &'static Mutex<Registry> {
    static REGISTRY: OnceLock<Mutex<Registry>> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        // Reserve real memory so no other allocation can ever land on a host
        // function address. It is never read or executed.
        let block: &'static mut [u32] = Box::leak(vec![0u32; SLOTS].into_boxed_slice());
        Mutex::new(Registry {
            base: block.as_ptr() as u64,
            entries: Vec::new(),
        })
    })
}

/// Gives `func` an address that app code can branch to. `name` is used in
/// traces and error messages.
pub fn register(name: &'static str, func: HostFn) -> u64 {
    let mut reg = registry().lock().unwrap();
    assert!(reg.entries.len() < SLOTS, "too many host functions");
    reg.entries.push(Entry { func, name });
    reg.base + 4 * (reg.entries.len() as u64 - 1)
}

/// The range of addresses host functions can have, for CPUs that want a
/// cheap check before calling [`lookup`].
pub fn host_range() -> std::ops::Range<u64> {
    let base = registry().lock().unwrap().base;
    base..base + 4 * SLOTS as u64
}

/// The host function at `addr`, if `addr` is a host function address.
pub fn lookup(addr: u64) -> Option<(HostFn, &'static str)> {
    let reg = registry().lock().unwrap();
    let offset = addr.checked_sub(reg.base)?;
    if offset % 4 != 0 {
        return None;
    }
    reg.entries
        .get((offset / 4) as usize)
        .map(|e| (e.func, e.name))
}

/// Memory access helpers. Guest pointers are host pointers, so these are thin
/// wrappers that keep the `unsafe` in one place.
pub mod mem {
    /// Reads a value of type `T` from guest address `addr`.
    ///
    /// # Safety
    /// `addr` must be mapped and readable.
    pub unsafe fn read<T: Copy>(addr: u64) -> T {
        std::ptr::read_unaligned(addr as *const T)
    }

    /// # Safety
    /// `addr` must be mapped and writable.
    pub unsafe fn write<T: Copy>(addr: u64, value: T) {
        std::ptr::write_unaligned(addr as *mut T, value)
    }

    /// Reads a NUL-terminated C string.
    ///
    /// # Safety
    /// `addr` must point to a NUL-terminated string.
    pub unsafe fn cstr(addr: u64) -> String {
        if addr == 0 {
            return String::new();
        }
        std::ffi::CStr::from_ptr(addr as *const std::ffi::c_char)
            .to_string_lossy()
            .into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nothing(_: &mut dyn Machine) -> Result<()> {
        Ok(())
    }

    #[test]
    fn registered_functions_have_distinct_addresses() {
        let a = register("a", nothing);
        let b = register("b", nothing);
        assert_ne!(a, b);
        assert_eq!(lookup(a).unwrap().1, "a");
        assert_eq!(lookup(b).unwrap().1, "b");
        assert!(lookup(a + 1).is_none());
        assert!(lookup(0).is_none());
    }
}
