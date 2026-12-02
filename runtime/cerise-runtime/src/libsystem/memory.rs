//! `malloc` and friends, on the runtime's allocator (see [`crate::mem`]).

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use crate::mem;

const ENOMEM: u64 = 12;
const EINVAL: u64 = 22;

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_malloc", malloc),
        ("_calloc", calloc),
        ("_valloc", valloc),
        ("_realloc", realloc),
        ("_reallocf", realloc),
        ("_free", free),
        ("_posix_memalign", posix_memalign),
        ("_aligned_alloc", aligned_alloc),
        ("_malloc_size", malloc_size),
        ("_malloc_good_size", malloc_good_size),
        ("_malloc_default_zone", malloc_default_zone),
        ("_malloc_zone_from_ptr", malloc_default_zone),
        ("_malloc_zone_malloc", zone_malloc),
        ("_malloc_zone_calloc", zone_calloc),
        ("_malloc_zone_realloc", zone_realloc),
        ("_malloc_zone_free", zone_free),
        ("_malloc_zone_memalign", zone_memalign),
    ]
}

fn malloc(m: &mut dyn Machine) -> Result<()> {
    let size = m.x(0) as usize;
    ret(m, mem::alloc(size))
}

fn calloc(m: &mut dyn Machine) -> Result<()> {
    match (m.x(0) as usize).checked_mul(m.x(1) as usize) {
        Some(size) => ret(m, mem::alloc(size)),
        None => {
            super::process::set_errno(ENOMEM);
            ret(m, 0)
        }
    }
}

fn valloc(m: &mut dyn Machine) -> Result<()> {
    let size = m.x(0) as usize;
    ret(
        m,
        mem::alloc_aligned(size, super::process::PAGE_SIZE as usize),
    )
}

fn resize(ptr: u64, size: usize) -> u64 {
    if ptr == 0 {
        return mem::alloc(size);
    }
    // SAFETY: `ptr` is a live allocation, as `realloc` requires.
    let old = unsafe { mem::size_of(ptr) };
    let new = mem::alloc(size);
    // SAFETY: both ranges are inside their allocations.
    unsafe { std::ptr::copy_nonoverlapping(ptr as *const u8, new as *mut u8, old.min(size)) };
    mem::free(ptr);
    new
}

fn realloc(m: &mut dyn Machine) -> Result<()> {
    let (ptr, size) = (m.x(0), m.x(1) as usize);
    ret(m, resize(ptr, size))
}

fn free(m: &mut dyn Machine) -> Result<()> {
    mem::free(m.x(0));
    Ok(())
}

fn aligned(align: u64, size: u64) -> Option<u64> {
    (align.is_power_of_two() && align >= 8)
        .then(|| mem::alloc_aligned(size as usize, align as usize))
}

fn posix_memalign(m: &mut dyn Machine) -> Result<()> {
    // int posix_memalign(void **memptr, size_t alignment, size_t size)
    let (out, align, size) = (m.x(0), m.x(1), m.x(2));
    match aligned(align, size) {
        Some(p) => {
            // SAFETY: the caller passes a pointer to write the result to.
            unsafe { mem::write(out, p) };
            ret(m, 0)
        }
        None => ret(m, EINVAL),
    }
}

fn aligned_alloc(m: &mut dyn Machine) -> Result<()> {
    let p = aligned(m.x(0), m.x(1)).unwrap_or(0);
    ret(m, p)
}

fn malloc_size(m: &mut dyn Machine) -> Result<()> {
    let ptr = m.x(0);
    // SAFETY: callers ask about pointers `malloc` returned.
    let size = if ptr == 0 {
        0
    } else {
        unsafe { mem::size_of(ptr) }
    };
    ret(m, size as u64)
}

fn malloc_good_size(m: &mut dyn Machine) -> Result<()> {
    let size = m.x(0).max(1);
    ret(m, size.next_multiple_of(16))
}

crate::process_local! {
    static ZONE: u64 = mem::leak(128);
}

fn malloc_default_zone(m: &mut dyn Machine) -> Result<()> {
    ret(m, ZONE.with(|z| *z))
}

fn zone_malloc(m: &mut dyn Machine) -> Result<()> {
    let size = m.x(1) as usize;
    ret(m, mem::alloc(size))
}

fn zone_calloc(m: &mut dyn Machine) -> Result<()> {
    let size = (m.x(1) as usize).saturating_mul(m.x(2) as usize);
    ret(m, mem::alloc(size))
}

fn zone_realloc(m: &mut dyn Machine) -> Result<()> {
    let (ptr, size) = (m.x(1), m.x(2) as usize);
    ret(m, resize(ptr, size))
}

fn zone_free(m: &mut dyn Machine) -> Result<()> {
    mem::free(m.x(1));
    Ok(())
}

fn zone_memalign(m: &mut dyn Machine) -> Result<()> {
    let p = aligned(m.x(1).max(16), m.x(2)).unwrap_or(0);
    ret(m, p)
}
