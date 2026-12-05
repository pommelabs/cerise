//! `<libkern/OSAtomic.h>`: the deprecated atomic operations and spin locks
//! that older code (and code written for old iOS versions) still calls.
//!
//! The app's integers live in its memory, which is host memory, so each
//! operation is the host's atomic instruction on that address. Every
//! operation here is sequentially consistent, which covers both the plain
//! and the `Barrier` variants. Semantics follow the OSAtomic(3) manual
//! page: arithmetic and logic operations return the new value, compare and
//! swap returns whether it swapped, and test-and-set numbers bits from the
//! most significant bit of the first byte.

use std::sync::atomic::{fence, AtomicI32, AtomicI64, AtomicU8, Ordering::SeqCst};

use cerise_abi::{HostFn, Machine, Result, Trap};

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn check(addr: u64, align: u64) -> Result<()> {
    if addr == 0 || !addr.is_multiple_of(align) {
        return Err(Trap::Crash(format!(
            "OSAtomic operation on a bad address {addr:#x}"
        )));
    }
    Ok(())
}

/// The 32-bit integer at `addr`.
fn i32_at(addr: u64) -> Result<&'static AtomicI32> {
    check(addr, 4)?;
    // SAFETY: the app passes a pointer to an aligned, live int32_t; app
    // memory is host memory.
    Ok(unsafe { AtomicI32::from_ptr(addr as *mut i32) })
}

/// The 64-bit integer at `addr`.
fn i64_at(addr: u64) -> Result<&'static AtomicI64> {
    check(addr, 8)?;
    // SAFETY: as for `i32_at`, for an int64_t.
    Ok(unsafe { AtomicI64::from_ptr(addr as *mut i64) })
}

/// A 32-bit result, sign-extended as an `int32_t` return value is read.
fn ret32(m: &mut dyn Machine, v: i32) -> Result<()> {
    ret(m, v as i64 as u64)
}

/// `OSAtomicTestAndSet` and `OSAtomicTestAndClear`: bit `n` of the bytes at
/// `addr`, where bit 0 is the top bit of the first byte. Returns the bit's
/// previous value.
fn test_and(m: &mut dyn Machine, set: bool) -> Result<()> {
    let (n, addr) = (m.x(0) as u32, m.x(1));
    let byte = addr.wrapping_add(u64::from(n >> 3));
    check(byte, 1)?;
    let mask = 0x80u8 >> (n & 7);
    // SAFETY: the app passes a pointer to at least `n / 8 + 1` live bytes.
    let cell = unsafe { AtomicU8::from_ptr(byte as *mut u8) };
    let old = if set {
        cell.fetch_or(mask, SeqCst)
    } else {
        cell.fetch_and(!mask, SeqCst)
    };
    ret(m, u64::from(old & mask != 0))
}

fn cas32(m: &mut dyn Machine) -> Result<()> {
    let (old, new, addr) = (m.x(0) as i32, m.x(1) as i32, m.x(2));
    let swapped = i32_at(addr)?
        .compare_exchange(old, new, SeqCst, SeqCst)
        .is_ok();
    ret(m, u64::from(swapped))
}

fn cas64(m: &mut dyn Machine) -> Result<()> {
    let (old, new, addr) = (m.x(0) as i64, m.x(1) as i64, m.x(2));
    let swapped = i64_at(addr)?
        .compare_exchange(old, new, SeqCst, SeqCst)
        .is_ok();
    ret(m, u64::from(swapped))
}

fn add32(m: &mut dyn Machine, amount: i32, addr: u64) -> Result<()> {
    let v = i32_at(addr)?.fetch_add(amount, SeqCst).wrapping_add(amount);
    ret32(m, v)
}

fn add64(m: &mut dyn Machine, amount: i64, addr: u64) -> Result<()> {
    let v = i64_at(addr)?.fetch_add(amount, SeqCst).wrapping_add(amount);
    ret(m, v as u64)
}

/// `OSSpinLockLock`: an `int32_t` that is 0 when free. Waiting yields the
/// host thread rather than spinning hard.
fn spin_lock(m: &mut dyn Machine) -> Result<()> {
    let lock = i32_at(m.x(0))?;
    while lock.compare_exchange(0, 1, SeqCst, SeqCst).is_err() {
        std::thread::yield_now();
    }
    Ok(())
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    let mut v: Vec<(&'static str, HostFn)> = Vec::new();
    // Each operation and its Barrier variant behave the same here.
    let pairs: [(&'static str, &'static str, HostFn); 16] = [
        ("_OSAtomicAdd32", "_OSAtomicAdd32Barrier", |m| {
            let (amount, addr) = (m.x(0) as i32, m.x(1));
            add32(m, amount, addr)
        }),
        ("_OSAtomicAdd64", "_OSAtomicAdd64Barrier", |m| {
            let (amount, addr) = (m.x(0) as i64, m.x(1));
            add64(m, amount, addr)
        }),
        ("_OSAtomicIncrement32", "_OSAtomicIncrement32Barrier", |m| {
            let addr = m.x(0);
            add32(m, 1, addr)
        }),
        ("_OSAtomicIncrement64", "_OSAtomicIncrement64Barrier", |m| {
            let addr = m.x(0);
            add64(m, 1, addr)
        }),
        ("_OSAtomicDecrement32", "_OSAtomicDecrement32Barrier", |m| {
            let addr = m.x(0);
            add32(m, -1, addr)
        }),
        ("_OSAtomicDecrement64", "_OSAtomicDecrement64Barrier", |m| {
            let addr = m.x(0);
            add64(m, -1, addr)
        }),
        ("_OSAtomicOr32", "_OSAtomicOr32Barrier", |m| {
            let (mask, addr) = (m.x(0) as i32, m.x(1));
            let v = i32_at(addr)?.fetch_or(mask, SeqCst) | mask;
            ret32(m, v)
        }),
        ("_OSAtomicAnd32", "_OSAtomicAnd32Barrier", |m| {
            let (mask, addr) = (m.x(0) as i32, m.x(1));
            let v = i32_at(addr)?.fetch_and(mask, SeqCst) & mask;
            ret32(m, v)
        }),
        ("_OSAtomicXor32", "_OSAtomicXor32Barrier", |m| {
            let (mask, addr) = (m.x(0) as i32, m.x(1));
            let v = i32_at(addr)?.fetch_xor(mask, SeqCst) ^ mask;
            ret32(m, v)
        }),
        (
            "_OSAtomicCompareAndSwap32",
            "_OSAtomicCompareAndSwap32Barrier",
            cas32,
        ),
        (
            "_OSAtomicCompareAndSwapInt",
            "_OSAtomicCompareAndSwapIntBarrier",
            cas32,
        ),
        (
            "_OSAtomicCompareAndSwap64",
            "_OSAtomicCompareAndSwap64Barrier",
            cas64,
        ),
        // long and pointers are 64 bits on arm64.
        (
            "_OSAtomicCompareAndSwapLong",
            "_OSAtomicCompareAndSwapLongBarrier",
            cas64,
        ),
        (
            "_OSAtomicCompareAndSwapPtr",
            "_OSAtomicCompareAndSwapPtrBarrier",
            cas64,
        ),
        ("_OSAtomicTestAndSet", "_OSAtomicTestAndSetBarrier", |m| {
            test_and(m, true)
        }),
        (
            "_OSAtomicTestAndClear",
            "_OSAtomicTestAndClearBarrier",
            |m| test_and(m, false),
        ),
    ];
    for (plain, barrier, f) in pairs {
        v.push((plain, f));
        v.push((barrier, f));
    }
    v.extend([
        (
            "_OSMemoryBarrier",
            (|_: &mut dyn Machine| {
                fence(SeqCst);
                Ok(())
            }) as HostFn,
        ),
        ("_OSSpinLockLock", spin_lock),
        ("_OSSpinLockTry", |m| {
            let lock = i32_at(m.x(0))?;
            let took = lock.compare_exchange(0, 1, SeqCst, SeqCst).is_ok();
            ret(m, u64::from(took))
        }),
        ("_OSSpinLockUnlock", |m| {
            i32_at(m.x(0))?.store(0, SeqCst);
            Ok(())
        }),
    ]);
    v
}
