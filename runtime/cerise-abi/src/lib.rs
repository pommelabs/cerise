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

/// Host functions by slot. App code calls them all the time from every
/// thread, so finding one takes no lock: each slot is set once.
struct Registry {
    base: u64,
    slots: Box<[OnceLock<Entry>]>,
    /// How many slots are given out; held while giving one out.
    used: Mutex<usize>,
}

const SLOTS: usize = 1 << 16;

/// Bytes between neighbouring host function addresses. Sixteen leaves room
/// for a CPU that runs app code natively to put a short stub at each one.
pub const HOST_SLOT_SIZE: u64 = 16;

/// Bytes after the host function addresses that the registry keeps free for
/// a CPU's own stubs ([`host_stub_space`]).
const STUB_SPACE: u64 = 64 << 10;

/// The largest page size of any host pomme runs on (64 KiB, on some arm64
/// Linux kernels). The host function block starts and ends on such a page
/// boundary, so a CPU can change its protection without touching anything
/// else's memory.
const MAX_PAGE: u64 = 64 << 10;

fn registry() -> &'static Registry {
    static REGISTRY: OnceLock<Registry> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        // Reserve real memory so no other allocation can ever land on a host
        // function address. The interpreter never reads or executes it; a
        // native CPU fills it with stubs ([`host_block`]). It is padded by a
        // page on each side so the aligned block inside owns whole pages.
        let size = SLOTS as u64 * HOST_SLOT_SIZE + STUB_SPACE;
        let block: &'static mut [u8] =
            Box::leak(vec![0u8; (size + 2 * MAX_PAGE) as usize].into_boxed_slice());
        let base = (block.as_ptr() as u64 + MAX_PAGE - 1) & !(MAX_PAGE - 1);
        Registry {
            base,
            slots: (0..SLOTS).map(|_| OnceLock::new()).collect(),
            used: Mutex::new(0),
        }
    })
}

/// Gives `func` an address that app code can branch to. `name` is used in
/// traces and error messages.
pub fn register(name: &'static str, func: HostFn) -> u64 {
    let reg = registry();
    let mut used = reg.used.lock().unwrap_or_else(|e| e.into_inner());
    assert!(*used < SLOTS, "too many host functions");
    let slot = *used;
    *used += 1;
    // Set before the address is handed out, so a lookup of it never misses.
    let _ = reg.slots[slot].set(Entry { func, name });
    reg.base + HOST_SLOT_SIZE * slot as u64
}

/// The range of addresses host functions can have, for CPUs that want a
/// cheap check before calling [`lookup`].
pub fn host_range() -> std::ops::Range<u64> {
    let base = registry().base;
    base..base + HOST_SLOT_SIZE * SLOTS as u64
}

/// The whole block of memory reserved for host functions: [`host_range`],
/// then [`host_stub_space`]. It starts and ends on a page boundary (for any
/// page size up to 64 KiB) and nothing else lives in its pages, so a CPU that
/// runs app code natively may write stubs into it and make it executable.
pub fn host_block() -> std::ops::Range<u64> {
    let range = host_range();
    range.start..range.end + STUB_SPACE
}

/// 64 KiB right after [`host_range`] that cerise never uses, for a native
/// CPU's shared stub code: it is in reach of a direct branch from every host
/// function address.
pub fn host_stub_space() -> std::ops::Range<u64> {
    let end = host_range().end;
    end..end + STUB_SPACE
}

/// The slot number of host function address `addr` (0 for the first
/// address [`register`] gave out), whether or not one is registered there.
pub fn host_slot(addr: u64) -> Option<usize> {
    let range = host_range();
    (range.contains(&addr) && (addr - range.start).is_multiple_of(HOST_SLOT_SIZE))
        .then(|| ((addr - range.start) / HOST_SLOT_SIZE) as usize)
}

/// The host function at `addr`, if `addr` is a host function address.
pub fn lookup(addr: u64) -> Option<(HostFn, &'static str)> {
    let reg = registry();
    let offset = addr.checked_sub(reg.base)?;
    if !offset.is_multiple_of(HOST_SLOT_SIZE) {
        return None;
    }
    reg.slots
        .get((offset / HOST_SLOT_SIZE) as usize)?
        .get()
        .map(|e| (e.func, e.name))
}

/// Puts arm64 code the runtime itself provides (such as `setjmp`) in memory
/// the CPU can run.
pub type CodeAllocator = fn(&[u32]) -> u64;

static CODE_ALLOCATOR: OnceLock<CodeAllocator> = OnceLock::new();

/// Lets a CPU decide where runtime-provided arm64 code goes: a CPU that runs
/// app code natively needs it in executable memory. Call it before any app
/// code is loaded; only the first call counts. Returns false if an
/// allocator was already set.
pub fn set_code_allocator(allocator: CodeAllocator) -> bool {
    CODE_ALLOCATOR.set(allocator).is_ok()
}

/// Copies `words` (arm64 instructions) somewhere app code can branch to and
/// returns their address. They are never freed. Without a
/// [`set_code_allocator`] they go on the heap, which suits an interpreter.
pub fn code(words: &[u32]) -> u64 {
    if let Some(allocator) = CODE_ALLOCATOR.get() {
        return allocator(words);
    }
    let block: &'static mut [u32] = Box::leak(words.to_vec().into_boxed_slice());
    block.as_ptr() as u64
}

/// What a CPU that runs app code natively provides so that code an app
/// generates at run time (a JIT, such as QEMU's) can run. An interpreter
/// reads instructions from any memory and needs none of it.
#[derive(Clone, Copy, Debug)]
pub struct JitHooks {
    /// A second view of the `len` bytes (whole pages) of app memory at
    /// `addr`, at another address, sharing the same memory: `vm_remap`
    /// without copying. `None` gives the same address back.
    pub alias: fn(addr: u64, len: u64) -> Option<u64>,
    /// Removes a view `alias` made.
    pub unalias: fn(addr: u64, len: u64),
    /// Makes whole pages executable (`mprotect` with `PROT_EXEC`), with the
    /// other `PROT_*` bits asked for. False if the host refuses.
    pub protect: fn(addr: u64, len: u64, prot: i32) -> bool,
    /// Makes instructions just written at `addr` the ones that run.
    pub flush: fn(addr: u64, len: u64),
}

static JIT_HOOKS: OnceLock<JitHooks> = OnceLock::new();

/// Lets a CPU that runs app code natively make app memory executable.
/// Only the first call counts; returns false if hooks were already set.
pub fn set_jit_hooks(hooks: JitHooks) -> bool {
    JIT_HOOKS.set(hooks).is_ok()
}

/// The CPU's [`JitHooks`], if it needs them.
pub fn jit_hooks() -> Option<&'static JitHooks> {
    JIT_HOOKS.get()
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

    /// Tests run in parallel, and a registration from one test could land
    /// between two in another; these tests take turns.
    static REGISTERING: Mutex<()> = Mutex::new(());

    #[test]
    fn registered_functions_have_distinct_addresses() {
        let _turn = REGISTERING.lock().unwrap_or_else(|e| e.into_inner());
        let a = register("a", nothing);
        let b = register("b", nothing);
        assert_ne!(a, b);
        assert_eq!(lookup(a).unwrap().1, "a");
        assert_eq!(lookup(b).unwrap().1, "b");
        assert!(lookup(a + 1).is_none());
        assert!(lookup(0).is_none());
    }

    #[test]
    fn host_addresses_are_slots_in_a_page_aligned_block() {
        let _turn = REGISTERING.lock().unwrap_or_else(|e| e.into_inner());
        let a = register("slot a", nothing);
        let b = register("slot b", nothing);
        assert_eq!(b - a, HOST_SLOT_SIZE);
        assert_eq!(host_slot(b), Some(host_slot(a).unwrap() + 1));
        assert_eq!(host_slot(a + 4), None);
        let block = host_block();
        assert_eq!(block.start % MAX_PAGE, 0);
        assert_eq!(block.end % MAX_PAGE, 0);
        assert!(block.contains(&a) && !host_range().contains(&host_stub_space().start));
        assert_eq!(host_stub_space().end, block.end);
    }

    #[test]
    fn runtime_code_lands_in_readable_memory() {
        let words = [0xd2800540, 0xd65f03c0];
        let at = code(&words);
        // SAFETY: `code` returns a never-freed copy of `words`.
        assert_eq!(unsafe { mem::read::<u32>(at + 4) }, 0xd65f03c0);
    }
}
