//! Memory the runtime hands to app code. App pointers are host pointers, so
//! this is ordinary heap memory that the runtime keeps track of by size.

use std::alloc::{alloc_zeroed, dealloc, Layout};

pub use cerise_abi::mem::{cstr, read, write};

const HEADER: usize = 16;

/// Allocates `size` zeroed bytes, 16-byte aligned, like `calloc`.
pub fn alloc(size: usize) -> u64 {
    let layout = Layout::from_size_align(size + HEADER, 16).unwrap();
    // SAFETY: the layout has a non-zero size.
    let base = unsafe { alloc_zeroed(layout) };
    assert!(!base.is_null(), "out of memory");
    // SAFETY: the header is inside the allocation.
    unsafe { (base as *mut usize).write(size) };
    base as u64 + HEADER as u64
}

/// Frees memory from [`alloc`].
pub fn free(ptr: u64) {
    if ptr == 0 {
        return;
    }
    let base = (ptr - HEADER as u64) as *mut u8;
    // SAFETY: `ptr` came from `alloc`, which stored the size in the header.
    unsafe {
        let size = (base as *const usize).read();
        dealloc(base, Layout::from_size_align(size + HEADER, 16).unwrap());
    }
}

/// Allocates memory that is never freed, for runtime metadata such as class
/// structures.
pub fn leak(size: usize) -> u64 {
    alloc(size)
}

/// Copies `s` into never-freed memory as a NUL-terminated C string.
pub fn leak_cstr(s: &str) -> u64 {
    let p = leak(s.len() + 1);
    // SAFETY: `p` has room for the string and its terminator (already zero).
    unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p as *mut u8, s.len()) };
    p
}

/// Reads `len` bytes from `addr`.
///
/// # Safety
/// The range must be mapped.
pub unsafe fn bytes(addr: u64, len: usize) -> Vec<u8> {
    if len == 0 {
        return Vec::new();
    }
    std::slice::from_raw_parts(addr as *const u8, len).to_vec()
}
