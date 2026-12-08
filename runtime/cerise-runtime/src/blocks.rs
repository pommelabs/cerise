//! The blocks runtime: `_Block_copy`, `_Block_release` and the helpers the
//! compiler's copy and dispose functions call, after Clang's Block ABI
//! specification (clang/docs/Block-ABI-Apple.rst) and the open-source
//! libclosure.
//!
//! A block is `{ isa, flags, reserved, invoke, descriptor, captures... }`;
//! its descriptor is `{ reserved, size, [copy, dispose], ... }`. A
//! `__block` variable is `{ isa, forwarding, flags, size, [keep, destroy],
//! ... }`. Heap copies count references in bits 1-15 of their flags.

use std::sync::atomic::{AtomicI32, Ordering};

use cerise_abi::{HostFn, Machine, Result};

use crate::mem;
use crate::objc::{self, Class, Id};

const REFCOUNT_MASK: i32 = 0xfffe;
const DEALLOCATING: i32 = 0x1;
const NEEDS_FREE: i32 = 1 << 24;
const HAS_COPY_DISPOSE: i32 = 1 << 25;
const IS_GLOBAL: i32 = 1 << 28;
const BYREF_LAYOUT_EXTENDED: i32 = 1 << 28;

const FIELD_IS_OBJECT: u64 = 3;
const FIELD_IS_BLOCK: u64 = 7;
const FIELD_IS_BYREF: u64 = 8;
const FIELD_IS_WEAK: u64 = 16;
const BYREF_CALLER: u64 = 128;

/// The byte size of `{ isa, forwarding, flags, size }`.
const BYREF_HEADER: u64 = 24;

fn flags<'a>(block: u64, offset: u64) -> &'a AtomicI32 {
    // SAFETY: callers pass a block or byref, whose flags word is at
    // `offset` and lives as long as the object.
    unsafe { &*((block + offset) as *const AtomicI32) }
}

/// The classes block objects belong to: (stack, malloc, global).
pub(crate) fn classes() -> (Class, Class, Class) {
    CLASSES
        .with(|c| c.get())
        .expect("block classes are defined")
}

crate::process_local! {
    static CLASSES: crate::process::Cell<Option<(Class, Class, Class)>> = const { crate::process::Cell::new(None) };
}

/// Another reference to a block, as `objc_retain` takes one: heap blocks
/// count it; stack and global blocks live as long as they would anyway.
pub(crate) fn retain(block: u64) -> u64 {
    let f = flags(block, 8);
    if f.load(Ordering::SeqCst) & NEEDS_FREE != 0 {
        latching_increment(f);
    }
    block
}

/// Whether `obj` is a block, which counts its own references.
pub(crate) fn is_block(obj: Id) -> bool {
    if obj == 0 {
        return false;
    }
    let Some((s, m, g)) = CLASSES.with(|c| c.get()) else {
        return false;
    };
    let isa = objc::isa(obj);
    isa == s || isa == m || isa == g
}

/// Adds a reference, without overflowing into the deallocating bit.
fn latching_increment(f: &AtomicI32) {
    let _ = f.try_update(Ordering::SeqCst, Ordering::SeqCst, |v| {
        if v & REFCOUNT_MASK == REFCOUNT_MASK {
            None
        } else {
            Some(v + 2)
        }
    });
}

/// Drops a reference. True when it was the last.
fn latching_decrement(f: &AtomicI32) -> bool {
    let mut last = false;
    let _ = f.try_update(Ordering::SeqCst, Ordering::SeqCst, |v| {
        let count = v & REFCOUNT_MASK;
        if count == REFCOUNT_MASK || count == 0 {
            last = false;
            return None;
        }
        last = count == 2;
        Some(if last { (v - 2) | DEALLOCATING } else { v - 2 })
    });
    last
}

/// `_Block_copy`: a heap copy of a stack block, or another reference to a
/// heap or global one.
pub fn copy(m: &mut dyn Machine, block: u64) -> Result<u64> {
    if block == 0 {
        return Ok(0);
    }
    let f = flags(block, 8);
    let v = f.load(Ordering::SeqCst);
    if v & NEEDS_FREE != 0 {
        latching_increment(f);
        return Ok(block);
    }
    if v & IS_GLOBAL != 0 {
        return Ok(block);
    }
    // SAFETY: a stack block's descriptor gives its size.
    let descriptor: u64 = unsafe { mem::read(block + 24) };
    let size: u64 = unsafe { mem::read(descriptor + 8) };
    let copy = mem::alloc(size as usize);
    // SAFETY: both are `size` bytes.
    unsafe { std::ptr::copy_nonoverlapping(block as *const u8, copy as *mut u8, size as usize) };
    flags(copy, 8).store(
        (v & !(REFCOUNT_MASK | DEALLOCATING)) | NEEDS_FREE | 2,
        Ordering::SeqCst,
    );
    // SAFETY: the copy is a block.
    unsafe { mem::write(copy, classes().1) };
    if v & HAS_COPY_DISPOSE != 0 {
        // SAFETY: the descriptor has copy and dispose helpers.
        let helper: u64 = unsafe { mem::read(descriptor + 16) };
        m.call(helper, &[copy, block], &[])?;
    }
    Ok(copy)
}

/// A heap block made by the runtime, holding one reference: calling it
/// runs `invoke` (an address from `cerise_abi::register`) with the block in
/// x0, and [`captured`] reads `captures` back from it.
pub(crate) fn host_block(invoke: u64, captures: &[u64]) -> u64 {
    let size = 32 + 8 * captures.len() as u64;
    crate::process_local! {
        static DESCRIPTORS: std::sync::Mutex<std::collections::HashMap<u64, u64>> =
            std::sync::Mutex::new(std::collections::HashMap::new());
    }
    let descriptor = DESCRIPTORS.with(|d| {
        *d.lock().unwrap().entry(size).or_insert_with(|| {
            let d = mem::alloc(16);
            // SAFETY: a fresh 16-byte allocation: { reserved, size }.
            unsafe {
                mem::write(d, 0u64);
                mem::write(d + 8, size);
            }
            d
        })
    });
    let block = mem::alloc(size as usize);
    // SAFETY: a fresh allocation of `size` bytes, laid out as a block.
    unsafe {
        mem::write(block, classes().1);
        mem::write(block + 8, (NEEDS_FREE | 2) as u32 as u64);
        mem::write(block + 16, invoke);
        mem::write(block + 24, descriptor);
        for (i, &c) in captures.iter().enumerate() {
            mem::write(block + 32 + 8 * i as u64, c);
        }
    }
    block
}

/// The `i`th capture of a block made by [`host_block`].
pub(crate) fn captured(block: u64, i: usize) -> u64 {
    // SAFETY: `host_block` stored the captures after the header.
    unsafe { mem::read(block + 32 + 8 * i as u64) }
}

/// `_Block_release`.
pub fn release(m: &mut dyn Machine, block: u64) -> Result<()> {
    if block == 0 {
        return Ok(());
    }
    let f = flags(block, 8);
    let v = f.load(Ordering::SeqCst);
    if v & NEEDS_FREE == 0 || !latching_decrement(f) {
        return Ok(());
    }
    if v & HAS_COPY_DISPOSE != 0 {
        // SAFETY: as in copy.
        let descriptor: u64 = unsafe { mem::read(block + 24) };
        let helper: u64 = unsafe { mem::read(descriptor + 24) };
        m.call(helper, &[block], &[])?;
    }
    mem::free(block);
    Ok(())
}

/// Moves a `__block` variable to the heap the first time a block that
/// uses it is copied, and returns where it lives now.
fn byref_copy(m: &mut dyn Machine, src: u64) -> Result<u64> {
    // SAFETY: the compiler passes a byref; its forwarding pointer leads to
    // the live copy.
    let forwarding: u64 = unsafe { mem::read(src + 8) };
    let ff = flags(forwarding, 16);
    let v = ff.load(Ordering::SeqCst);
    if v & REFCOUNT_MASK == 0 {
        // SAFETY: as above.
        let size = unsafe { mem::read::<u32>(src + 20) } as u64;
        let copy = mem::alloc(size as usize);
        // SAFETY: fresh allocation of `size` bytes; the source is a byref
        // of that size.
        unsafe {
            mem::write(copy, 0u64);
            mem::write(copy + 8, copy);
            mem::write(copy + 20, size as u32);
            mem::write(src + 8, copy);
        }
        // One reference for the stack variable, one for the heap one.
        flags(copy, 16).store(v | NEEDS_FREE | 4, Ordering::SeqCst);
        if v & HAS_COPY_DISPOSE != 0 {
            let extra = if v & BYREF_LAYOUT_EXTENDED != 0 {
                24
            } else {
                16
            };
            // SAFETY: keep, destroy and maybe the layout follow the header.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    (src + BYREF_HEADER) as *const u8,
                    (copy + BYREF_HEADER) as *mut u8,
                    extra,
                );
            }
            let keep: u64 = unsafe { mem::read(src + BYREF_HEADER) };
            m.call(keep, &[copy, src], &[])?;
        } else {
            // SAFETY: the payload follows the header.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    (src + BYREF_HEADER) as *const u8,
                    (copy + BYREF_HEADER) as *mut u8,
                    (size - BYREF_HEADER) as usize,
                );
            }
        }
        return Ok(copy);
    }
    if v & NEEDS_FREE != 0 {
        latching_increment(ff);
    }
    Ok(forwarding)
}

fn byref_release(m: &mut dyn Machine, byref: u64) -> Result<()> {
    // SAFETY: as in byref_copy.
    let byref: u64 = unsafe { mem::read(byref + 8) };
    let f = flags(byref, 16);
    let v = f.load(Ordering::SeqCst);
    if v & NEEDS_FREE == 0 || !latching_decrement(f) {
        return Ok(());
    }
    if v & HAS_COPY_DISPOSE != 0 {
        // SAFETY: as in byref_copy.
        let destroy: u64 = unsafe { mem::read(byref + BYREF_HEADER + 8) };
        m.call(destroy, &[byref], &[])?;
    }
    mem::free(byref);
    Ok(())
}

/// Calls `block` with `args` after the block itself, as its invoke
/// function expects.
pub(crate) fn invoke(m: &mut dyn Machine, block: u64, args: &[u64]) -> Result<()> {
    // SAFETY: a block's invoke pointer is its third word.
    let f: u64 = unsafe { mem::read(block + 16) };
    let mut x = vec![block];
    x.extend_from_slice(args);
    m.call(f, &x, &[])
}

/// Calls a block with integer and floating-point arguments.
pub(crate) fn invoke_f(m: &mut dyn Machine, block: u64, args: &[u64], fargs: &[f64]) -> Result<()> {
    // SAFETY: as in `invoke`.
    let f: u64 = unsafe { mem::read(block + 16) };
    let mut x = vec![block];
    x.extend_from_slice(args);
    m.call(f, &x, fargs)
}

fn block_copy(m: &mut dyn Machine) -> Result<()> {
    let b = m.x(0);
    let c = copy(m, b)?;
    m.set_x(0, c);
    Ok(())
}

fn block_release(m: &mut dyn Machine) -> Result<()> {
    let b = m.x(0);
    release(m, b)
}

/// `_Block_object_assign(void *dest, const void *object, int flags)`.
fn object_assign(m: &mut dyn Machine) -> Result<()> {
    let (dest, object, kind) = (m.x(0), m.x(1), m.x(2));
    let value = match kind & (BYREF_CALLER | FIELD_IS_WEAK | 0xf) {
        FIELD_IS_OBJECT => objc::retain(object),
        FIELD_IS_BLOCK => copy(m, object)?,
        k if k == FIELD_IS_BYREF || k == FIELD_IS_BYREF | FIELD_IS_WEAK => byref_copy(m, object)?,
        // The caller's byref copy helper copies its own fields as is.
        _ => object,
    };
    // SAFETY: the compiler passes the field to fill in.
    unsafe { mem::write(dest, value) };
    Ok(())
}

/// `_Block_object_dispose(const void *object, int flags)`.
fn object_dispose(m: &mut dyn Machine) -> Result<()> {
    let (object, kind) = (m.x(0), m.x(1));
    match kind & (BYREF_CALLER | FIELD_IS_WEAK | 0xf) {
        FIELD_IS_OBJECT => objc::release(m, object),
        FIELD_IS_BLOCK => release(m, object),
        k if k == FIELD_IS_BYREF || k == FIELD_IS_BYREF | FIELD_IS_WEAK => byref_release(m, object),
        _ => Ok(()),
    }
}

fn block_copy_method(m: &mut dyn Machine) -> Result<()> {
    block_copy(m)
}

fn block_release_method(m: &mut dyn Machine) -> Result<()> {
    block_release(m)
}

fn returns_self(m: &mut dyn Machine) -> Result<()> {
    let v = m.x(0);
    m.set_x(0, v);
    Ok(())
}

/// Defines the block classes. Blocks answer `copy`, `retain` and
/// `release` with their own reference counts.
pub(crate) fn setup(nsobject: Class) {
    use objc::{add_method as im, define_class};
    let block = define_class("NSBlock", Some(nsobject), false);
    for (sel, f) in [
        ("copy", block_copy_method as HostFn),
        ("copyWithZone:", block_copy_method),
        ("retain", block_copy_method),
        ("release", block_release_method),
        ("autorelease", returns_self),
    ] {
        im(block, sel, f);
    }
    let [s, m, g] = ["__NSStackBlock__", "__NSMallocBlock__", "__NSGlobalBlock__"]
        .map(|name| define_class(name, Some(block), false));
    CLASSES.with(|c| c.set(Some((s, m, g))));
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("__Block_copy", block_copy),
        ("__Block_release", block_release),
        ("__Block_object_assign", object_assign),
        ("__Block_object_dispose", object_dispose),
    ]
}

/// The data symbols: each `_NSConcrete*Block` is its class.
pub(crate) fn data() -> Vec<(&'static str, u64)> {
    let (s, m, g) = classes();
    vec![
        ("__NSConcreteStackBlock", s),
        ("__NSConcreteMallocBlock", m),
        ("__NSConcreteGlobalBlock", g),
    ]
}
