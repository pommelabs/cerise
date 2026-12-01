//! Memory the runtime hands to app code. App pointers are host pointers, so
//! this is ordinary heap memory that the runtime keeps track of by size.

use std::alloc::{alloc_zeroed, dealloc, Layout};

pub use cerise_abi::mem::{cstr, read, write};

/// Every allocation is preceded by its size and alignment, so `free` and
/// `malloc_size` work from the pointer alone.
const HEADER: usize = 16;

/// Allocates `size` zeroed bytes, 16-byte aligned, like `calloc`.
pub fn alloc(size: usize) -> u64 {
    alloc_aligned(size, 16)
}

/// Allocates `size` zeroed bytes aligned to `align` (a power of two).
pub fn alloc_aligned(size: usize, align: usize) -> u64 {
    let align = align.max(HEADER);
    let layout = Layout::from_size_align(size + align, align).unwrap();
    // SAFETY: the layout has a non-zero size.
    let base = unsafe { alloc_zeroed(layout) };
    assert!(!base.is_null(), "out of memory");
    let ptr = base as u64 + align as u64;
    // SAFETY: the header is inside the allocation, just before `ptr`.
    unsafe {
        write(ptr - 16, size as u64);
        write(ptr - 8, align as u64);
    }
    ptr
}

/// The size `ptr` was allocated with.
///
/// # Safety
/// `ptr` must come from [`alloc`] or [`alloc_aligned`] and not be freed.
pub unsafe fn size_of(ptr: u64) -> usize {
    read::<u64>(ptr - 16) as usize
}

/// Frees memory from [`alloc`] or [`alloc_aligned`].
pub fn free(ptr: u64) {
    if ptr == 0 {
        return;
    }
    // SAFETY: `ptr` came from `alloc_aligned`, which stored the size and
    // alignment in the header.
    unsafe {
        let size = read::<u64>(ptr - 16) as usize;
        let align = read::<u64>(ptr - 8) as usize;
        let base = (ptr - align as u64) as *mut u8;
        dealloc(base, Layout::from_size_align(size + align, align).unwrap());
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
