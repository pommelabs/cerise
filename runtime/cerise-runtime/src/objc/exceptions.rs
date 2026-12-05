//! Objective-C exceptions, which ride on the C++ exception ABI as on iOS.
//!
//! `objc_exception_throw` throws the object with libc++abi's `__cxa_throw`
//! (libc++abi and libunwind run as app code from the system root), so
//! `@try`/`@catch`, `@finally` and C++ handlers all see it. Objective-C type
//! infos (`OBJC_EHTYPE_$_Class`) are `{ vtable, name, class }`; their vtable,
//! `objc_ehtype_vtable`, has the `can_catch` that libc++abi's handler search
//! calls, which matches by class.
//!
//! An exception nobody catches ends in `std::terminate`: the handler
//! installed here calls the app's uncaught-exception handler and ends the
//! run with the exception's name and reason.

use std::cell::RefCell;

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::*;

/// The functions in `objc_ehtype_vtable`, after its offset-to-top and RTTI
/// words: two destructors, two no-ops, then `can_catch`.
const VTABLE_WORDS: usize = 2 + 8;

thread_local! {
    /// The description of the exception this thread is throwing, until
    /// something catches it.
    static THROWING: RefCell<Option<(Id, String)>> = const { RefCell::new(None) };
    /// What the innermost `@catch` caught, for a rethrow.
    static CAUGHT: RefCell<Vec<(Id, String)>> = const { RefCell::new(Vec::new()) };
}

crate::process_local! {
    static STATE: crate::process::Cell<ExState> = const { crate::process::Cell::new(ExState { vtable: 0, id_type: 0, destructor: 0, handler: 0, old_terminate: 0, installed: false }) };
}

#[derive(Clone, Copy)]
struct ExState {
    vtable: u64,
    id_type: u64,
    /// Releases a thrown object when libc++abi frees the exception.
    destructor: u64,
    /// `NSSetUncaughtExceptionHandler`'s handler.
    handler: u64,
    /// The terminate handler libc++abi had before ours.
    old_terminate: u64,
    installed: bool,
}

fn state() -> ExState {
    let s = STATE.with(|s| s.get());
    if s.vtable != 0 {
        return s;
    }
    let vtable = mem::leak(8 * VTABLE_WORDS);
    let noop = cerise_abi::register("objc_ehtype_vtable noop", |_| Ok(()));
    let can_catch = cerise_abi::register("objc_ehtype_vtable can_catch", can_catch);
    let unused = cerise_abi::register("objc_ehtype_vtable (unused)", |m| {
        m.set_x(0, 0);
        Ok(())
    });
    for (i, f) in [
        0, 0, noop, noop, noop, noop, can_catch, unused, unused, unused,
    ]
    .into_iter()
    .enumerate()
    {
        // SAFETY: inside the fresh allocation.
        unsafe { mem::write(vtable + 8 * i as u64, f) };
    }
    let destructor = cerise_abi::register("objc exception destructor", |m| {
        // SAFETY: libc++abi passes the thrown object's storage.
        let obj: u64 = unsafe { mem::read(m.x(0)) };
        release(m, obj)
    });
    let mut s = ExState {
        vtable,
        id_type: 0,
        destructor,
        handler: 0,
        old_terminate: 0,
        installed: false,
    };
    s.id_type = new_ehtype(&s, "id", 0);
    STATE.with(|c| c.set(s));
    s
}

fn new_ehtype(s: &ExState, name: &str, cls: Class) -> u64 {
    let p = mem::leak(24);
    // SAFETY: a fresh 24-byte allocation.
    unsafe {
        mem::write(p, s.vtable + 16);
        mem::write(p + 8, mem::leak_cstr(name));
        mem::write(p + 16, cls);
    }
    p
}

/// `OBJC_EHTYPE_$_<name>` for a runtime class.
pub(crate) fn ehtype(cls: Class) -> u64 {
    new_ehtype(&state(), &class_name(cls), cls)
}

/// `bool can_catch(const type_info *this, const type_info *thrown, void *&adjusted)`.
fn can_catch(m: &mut dyn Machine) -> Result<()> {
    let (this, thrown, adjusted) = (m.x(0), m.x(1), m.x(2));
    let s = state();
    // SAFETY: type infos start with their vtable; ours are { vtable, name, class }.
    let caught = unsafe {
        if mem::read::<u64>(thrown) != s.vtable + 16 {
            false
        } else {
            let obj: u64 = mem::read(mem::read::<u64>(adjusted));
            let cls: u64 = mem::read(this + 16);
            let matches = cls == 0 || obj != 0 && is_subclass(isa(obj), cls);
            if matches {
                // The handler gets the object itself.
                mem::write(adjusted, obj);
            }
            matches
        }
    };
    m.set_x(0, caught as u64);
    Ok(())
}

fn guest(name: &str) -> Result<u64> {
    crate::libsystem::dyld::image_symbol(name).ok_or_else(|| {
        Trap::MissingFunction(format!(
            "{name} (libc++abi from the system root is needed for exceptions)"
        ))
    })
}

fn describe_exception(m: &mut dyn Machine, obj: Id) -> String {
    let text = |m: &mut dyn Machine, sel: &str| -> String {
        if responds_to(obj, super::sel(sel)) {
            send(m, obj, sel, &[])
                .ok()
                .and_then(crate::foundation::string_value)
                .unwrap_or_default()
        } else {
            String::new()
        }
    };
    let (name, reason) = (text(m, "name"), text(m, "reason"));
    if reason.contains("]: unrecognized selector sent to") {
        // Kept as the crash text, which reports it as a gap.
        reason
    } else if name.is_empty() {
        format!("uncaught exception {}", class_name(isa(obj)))
    } else {
        format!("uncaught exception '{name}', reason: '{reason}'")
    }
}

/// Installs the terminate handler that reports uncaught exceptions.
fn install_terminate(m: &mut dyn Machine) -> Result<()> {
    let mut s = state();
    if s.installed {
        return Ok(());
    }
    let set = guest("__ZSt13set_terminatePFvvE")?;
    let ours = cerise_abi::register("objc terminate handler", terminate);
    m.call(set, &[ours], &[])?;
    s.old_terminate = m.x(0);
    s.installed = true;
    STATE.with(|c| c.set(s));
    Ok(())
}

fn terminate(m: &mut dyn Machine) -> Result<()> {
    let throwing = THROWING.with(|t| t.borrow().clone());
    let Some((obj, text)) = throwing else {
        let old = state().old_terminate;
        if old != 0 {
            m.call(old, &[], &[])?;
        }
        return Err(Trap::Crash("terminating: uncaught C++ exception".into()));
    };
    let handler = state().handler;
    if handler != 0 {
        m.call(handler, &[obj], &[])?;
    }
    Err(Trap::Crash(text))
}

/// Throws `obj`. Must be the last thing a host function does, called from
/// app code: it ends with a tail call to `__cxa_throw`, so unwinding starts
/// in the app's frame.
pub(crate) fn raise(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let text = describe_exception(m, obj);
    if guest("___cxa_throw").is_err() {
        // No libc++abi loaded: the exception can't be caught, so it ends
        // the run here, as an uncaught one would.
        return Err(Trap::Crash(text));
    }
    install_terminate(m)?;
    if crate::host::switch("CERISE_BACKTRACE") {
        crate::env::log(&format!("throwing: {text}"));
    }
    THROWING.with(|t| *t.borrow_mut() = Some((obj, text)));
    let alloc = guest("___cxa_allocate_exception")?;
    let throw = guest("___cxa_throw")?;
    m.call(alloc, &[8], &[])?;
    let exc = m.x(0);
    // SAFETY: room for the thrown `id`.
    unsafe { mem::write(exc, retain(obj)) };
    let s = state();
    let cls = isa(obj);
    let tinfo = new_ehtype(&s, &class_name(cls), cls);
    m.set_x(0, exc);
    m.set_x(1, tinfo);
    m.set_x(2, s.destructor);
    m.tail_call(throw);
    Ok(())
}

/// The reason an uncaught exception ended this thread, for `abort`.
pub(crate) fn uncaught_exception() -> Option<String> {
    THROWING.with(|t| t.borrow().as_ref().map(|(_, s)| s.clone()))
}

fn objc_exception_throw(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    raise(m, obj)
}

fn objc_exception_rethrow(m: &mut dyn Machine) -> Result<()> {
    let caught = CAUGHT.with(|c| c.borrow().last().cloned());
    THROWING.with(|t| *t.borrow_mut() = caught);
    m.tail_call(guest("___cxa_rethrow")?);
    Ok(())
}

fn objc_begin_catch(m: &mut dyn Machine) -> Result<()> {
    if let Some(t) = THROWING.with(|t| t.borrow_mut().take()) {
        CAUGHT.with(|c| c.borrow_mut().push(t));
    }
    m.tail_call(guest("___cxa_begin_catch")?);
    Ok(())
}

fn objc_end_catch(m: &mut dyn Machine) -> Result<()> {
    CAUGHT.with(|c| c.borrow_mut().pop());
    m.tail_call(guest("___cxa_end_catch")?);
    Ok(())
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_objc_exception_throw", objc_exception_throw),
        ("_objc_exception_rethrow", objc_exception_rethrow),
        ("_objc_begin_catch", objc_begin_catch),
        ("_objc_end_catch", objc_end_catch),
        ("_objc_terminate", |m| {
            m.tail_call(guest("__ZSt9terminatev")?);
            Ok(())
        }),
        // Objective-C frames unwind like C++ ones.
        ("___objc_personality_v0", |m| {
            m.tail_call(guest("___gxx_personality_v0")?);
            Ok(())
        }),
        ("_objc_setUncaughtExceptionHandler", set_handler),
        ("_NSSetUncaughtExceptionHandler", set_handler),
        ("_NSGetUncaughtExceptionHandler", |m| {
            let h = state().handler;
            m.set_x(0, h);
            Ok(())
        }),
    ]
}

fn set_handler(m: &mut dyn Machine) -> Result<()> {
    let mut s = state();
    let old = std::mem::replace(&mut s.handler, m.x(0));
    STATE.with(|c| c.set(s));
    m.set_x(0, old);
    Ok(())
}

pub(crate) fn data() -> Vec<(&'static str, u64)> {
    let s = state();
    vec![
        ("_objc_ehtype_vtable", s.vtable),
        ("_OBJC_EHTYPE_id", s.id_type),
    ]
}
