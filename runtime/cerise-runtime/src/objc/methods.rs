//! Changing classes at run time (`class_addMethod`, method swizzling,
//! block implementations) and `@synchronized`.

use std::collections::HashMap;
use std::sync::Mutex;

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::api::{method_owner, method_struct};
use super::*;
use crate::libsystem::sync::{HostLock, Table};

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_class_addMethod", class_add_method),
        ("_class_replaceMethod", class_replace_method),
        ("_class_copyMethodList", class_copy_method_list),
        ("_method_getTypeEncoding", method_get_type_encoding),
        ("_method_setImplementation", method_set_implementation),
        (
            "_method_exchangeImplementations",
            method_exchange_implementations,
        ),
        (
            "_method_getNumberOfArguments",
            method_get_number_of_arguments,
        ),
        (
            "_imp_implementationWithBlock",
            imp_implementation_with_block,
        ),
        ("_imp_getBlock", imp_get_block),
        ("_imp_removeBlock", imp_remove_block),
        ("_objc_sync_enter", objc_sync_enter),
        ("_objc_sync_exit", objc_sync_exit),
    ]
}

/// `BOOL class_addMethod(Class cls, SEL name, IMP imp, const char *types)`:
/// adds the method unless the class itself already has one.
fn class_add_method(m: &mut dyn Machine) -> Result<()> {
    let (cls, sel, imp, types) = (m.x(0), m.x(1), m.x(2), m.x(3));
    if cls == 0 || has_own_method(cls, sel) {
        return ret(m, 0);
    }
    set_imp(cls, sel, imp, types);
    ret(m, 1)
}

/// `IMP class_replaceMethod(Class cls, SEL name, IMP imp, const char *types)`.
fn class_replace_method(m: &mut dyn Machine) -> Result<()> {
    let (cls, sel, imp, types) = (m.x(0), m.x(1), m.x(2), m.x(3));
    if cls == 0 {
        return ret(m, 0);
    }
    let old = set_imp(cls, sel, imp, types).unwrap_or(0);
    refresh_method(cls, sel);
    ret(m, old)
}

/// Keeps a handed-out `Method` in step with its class.
fn refresh_method(cls: Class, sel: Sel) {
    let known = read(|s| s.method_structs.contains_key(&(cls, sel)));
    if known {
        method_struct(cls, sel);
    }
}

/// `Method *class_copyMethodList(Class cls, unsigned int *outCount)`.
fn class_copy_method_list(m: &mut dyn Machine) -> Result<()> {
    let (cls, out_count) = (m.x(0), m.x(1));
    let methods: Vec<u64> = if cls == 0 {
        Vec::new()
    } else {
        own_selectors(cls)
            .into_iter()
            .map(|sel| method_struct(cls, sel))
            .collect()
    };
    if out_count != 0 {
        // SAFETY: the caller passes a count to fill in.
        unsafe { mem::write(out_count, methods.len() as u32) };
    }
    if methods.is_empty() {
        return ret(m, 0);
    }
    let list = mem::alloc(8 * (methods.len() + 1));
    for (i, &method) in methods.iter().enumerate() {
        // SAFETY: inside the fresh allocation.
        unsafe { mem::write(list + 8 * i as u64, method) };
    }
    ret(m, list)
}

fn method_get_type_encoding(m: &mut dyn Machine) -> Result<()> {
    let method = m.x(0);
    // SAFETY: a Method: { SEL, types, IMP }.
    let types = if method == 0 {
        0
    } else {
        unsafe { mem::read::<u64>(method + 8) }
    };
    ret(m, types)
}

fn method_get_number_of_arguments(m: &mut dyn Machine) -> Result<()> {
    let method = m.x(0);
    // SAFETY: as above.
    let types = if method == 0 {
        0
    } else {
        unsafe { mem::read::<u64>(method + 8) }
    };
    let n = if types == 0 {
        0
    } else {
        // SAFETY: a type encoding is a C string.
        let t = unsafe { mem::cstr(types) };
        crate::foundation::invocation::Signature::parse(&t)
            .map(|s| s.args.len() as u64)
            .unwrap_or(0)
    };
    ret(m, n)
}

/// `IMP method_setImplementation(Method m, IMP imp)`.
fn method_set_implementation(m: &mut dyn Machine) -> Result<()> {
    let (method, imp) = (m.x(0), m.x(1));
    let Some((cls, sel)) = method_owner(method) else {
        return ret(m, 0);
    };
    let old = set_imp(cls, sel, imp, 0).unwrap_or(0);
    method_struct(cls, sel);
    ret(m, old)
}

/// `void method_exchangeImplementations(Method m1, Method m2)`.
fn method_exchange_implementations(m: &mut dyn Machine) -> Result<()> {
    let (a, b) = (m.x(0), m.x(1));
    let (Some((ca, sa)), Some((cb, sb))) = (method_owner(a), method_owner(b)) else {
        return Ok(());
    };
    // SAFETY: Methods the runtime made: { SEL, types, IMP }.
    let (ia, ib) = unsafe { (mem::read::<u64>(a + 16), mem::read::<u64>(b + 16)) };
    set_imp(ca, sa, ib, 0);
    set_imp(cb, sb, ia, 0);
    method_struct(ca, sa);
    method_struct(cb, sb);
    Ok(())
}

crate::process_local! {
    /// Block implementations, by IMP, with their blocks.
    static BLOCK_IMPS: Mutex<HashMap<u64, u64>> = Mutex::new(HashMap::new());
}

/// `IMP imp_implementationWithBlock(id block)`: a small arm64 stub that
/// calls the block with the receiver in place of `_cmd`:
///
/// ```text
/// mov x1, x0          ; the receiver becomes the block's first argument
/// ldr x0, block       ; the block itself goes first
/// ldr x16, [x0, #16]  ; its invoke function
/// br  x16
/// block: .quad <block>
/// ```
fn imp_implementation_with_block(m: &mut dyn Machine) -> Result<()> {
    let b = m.x(0);
    let block = crate::blocks::copy(m, b)?;
    let stub = mem::leak(24);
    // SAFETY: a fresh 24-byte allocation.
    unsafe {
        mem::write(stub, 0xaa00_03e1u32);
        mem::write(stub + 4, 0x5800_0060u32);
        mem::write(stub + 8, 0xf940_0810u32);
        mem::write(stub + 12, 0xd61f_0200u32);
        mem::write(stub + 16, block);
    }
    BLOCK_IMPS.with(|b| b.lock().unwrap().insert(stub, block));
    ret(m, stub)
}

fn imp_get_block(m: &mut dyn Machine) -> Result<()> {
    let b = BLOCK_IMPS.with(|b| b.lock().unwrap().get(&m.x(0)).copied());
    ret(m, b.unwrap_or(0))
}

fn imp_remove_block(m: &mut dyn Machine) -> Result<()> {
    let imp = m.x(0);
    let Some(block) = BLOCK_IMPS.with(|b| b.lock().unwrap().remove(&imp)) else {
        return ret(m, 0);
    };
    // The stub stays: a caller may still be running it.
    crate::blocks::release(m, block)?;
    ret(m, 1)
}

crate::process_local! {
    /// `@synchronized` locks, by object.
    static SYNC: Table<HostLock> = Table::default();
}

/// `int objc_sync_enter(id obj)`: takes the recursive lock for `obj`.
fn objc_sync_enter(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if obj != 0 {
        let lock = SYNC.with(|t| t.get(obj));
        if !lock.get(true).lock() {
            return Err(Trap::Crash("objc_sync_enter: lock failed".into()));
        }
    }
    ret(m, 0)
}

/// `int objc_sync_exit(id obj)`: -1 (`OBJC_SYNC_NOT_OWNING_THREAD_ERROR`)
/// if this thread doesn't hold the lock.
fn objc_sync_exit(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if obj == 0 {
        return ret(m, 0);
    }
    let lock = SYNC.with(|t| t.get(obj));
    ret(
        m,
        if lock.get(true).unlock() {
            0
        } else {
            -1i64 as u64
        },
    )
}
