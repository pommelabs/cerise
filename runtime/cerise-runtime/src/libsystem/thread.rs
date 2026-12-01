//! Threads, locks and once-only initialisation. The app has one thread, so
//! locks always succeed at once and condition waits return straight away.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use crate::mem;

const ESRCH: u64 = 3;

thread_local! {
    /// Values of keys beyond the thread's data slots.
    static KEYS: RefCell<HashMap<u64, u64>> = RefCell::new(HashMap::new());
    /// The thread's data slots (what `TPIDRRO_EL0` points at), and how many.
    static SLOTS: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    static NEXT_KEY: Cell<u64> = const { Cell::new(FIRST_KEY) };
    static SELF: u64 = mem::leak(8192);
    static STACK: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
}

/// Keys below this are Apple's reserved keys, which `pthread_key_init_np`
/// claims by number.
const FIRST_KEY: u64 = 256;

/// Tells the runtime where the app thread's data slots are: the array of
/// `count` words `TPIDRRO_EL0` points at. Apple's libraries read their
/// reserved keys there directly (`_pthread_getspecific_direct`), so
/// `pthread_getspecific` must use the same slots.
pub fn set_thread_data(base: u64, count: u64) {
    SLOTS.with(|s| s.set((base, count)));
}

/// The slot holding `key`'s value, if the key has one.
fn slot(key: u64) -> Option<u64> {
    let (base, count) = SLOTS.with(|s| s.get());
    (base != 0 && key < count).then(|| base + 8 * key)
}

/// Tells the runtime where the app's main thread stack is: its highest
/// address and its size.
pub fn set_stack(top: u64, size: u64) {
    STACK.with(|s| s.set((top, size)));
}

pub(super) fn reset() {
    KEYS.with(|k| k.borrow_mut().clear());
    NEXT_KEY.with(|k| k.set(FIRST_KEY));
}

fn ok(m: &mut dyn Machine) -> Result<()> {
    ret(m, 0)
}

fn nothing(_: &mut dyn Machine) -> Result<()> {
    Ok(())
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_pthread_self", |m| ret(m, SELF.with(|s| *s))),
        ("_pthread_main_np", |m| ret(m, 1)),
        ("_pthread_equal", |m| {
            let eq = m.x(0) == m.x(1);
            ret(m, eq as u64)
        }),
        ("_pthread_mach_thread_np", |m| ret(m, 0x103)),
        ("_pthread_threadid_np", |m| {
            let out = m.x(1);
            if out != 0 {
                // SAFETY: the caller passes a `uint64_t` to fill in.
                unsafe { mem::write(out, 1u64) };
            }
            ret(m, 0)
        }),
        ("_pthread_get_stackaddr_np", |m| ret(m, stack().0)),
        ("_pthread_get_stacksize_np", |m| ret(m, stack().1)),
        ("_pthread_detach", ok),
        ("_pthread_join", |m| ret(m, ESRCH)),
        ("_pthread_key_create", key_create),
        ("_pthread_key_delete", ok),
        ("_pthread_key_init_np", ok),
        ("_pthread_getspecific", getspecific),
        ("_pthread_setspecific", setspecific),
        ("_pthread_mutex_init", ok),
        ("_pthread_mutex_destroy", ok),
        ("_pthread_mutex_lock", ok),
        ("_pthread_mutex_trylock", ok),
        ("_pthread_mutex_unlock", ok),
        ("_pthread_mutexattr_init", ok),
        ("_pthread_mutexattr_destroy", ok),
        ("_pthread_mutexattr_settype", ok),
        ("_pthread_rwlock_init", ok),
        ("_pthread_rwlock_destroy", ok),
        ("_pthread_rwlock_rdlock", ok),
        ("_pthread_rwlock_wrlock", ok),
        ("_pthread_rwlock_unlock", ok),
        ("_pthread_cond_init", ok),
        ("_pthread_cond_destroy", ok),
        ("_pthread_cond_signal", ok),
        ("_pthread_cond_broadcast", ok),
        // No other thread could signal: a spurious wake-up, which callers
        // must already handle.
        ("_pthread_cond_wait", ok),
        ("_pthread_cond_timedwait", ok),
        ("_pthread_once", pthread_once),
        ("_os_unfair_lock_lock", nothing),
        ("_os_unfair_lock_lock_with_options", nothing),
        ("_os_unfair_lock_unlock", nothing),
        ("_os_unfair_lock_trylock", |m| ret(m, 1)),
        ("_os_unfair_lock_assert_owner", nothing),
        ("_os_unfair_lock_assert_not_owner", nothing),
        ("_os_unfair_recursive_lock_lock_with_options", nothing),
        ("_os_unfair_recursive_lock_unlock", nothing),
        ("___ulock_wait", ok),
        ("___ulock_wait2", ok),
        ("___ulock_wake", ok),
        ("_dispatch_once_f", dispatch_once_f),
        ("_sched_yield", ok),
    ]
}

/// The main thread's stack: its top and size, or zeros if the loader
/// didn't say.
fn stack() -> (u64, u64) {
    STACK.with(|s| s.get())
}

fn key_create(m: &mut dyn Machine) -> Result<()> {
    let out = m.x(0);
    let key = NEXT_KEY.with(|k| {
        let v = k.get();
        k.set(v + 1);
        v
    });
    // SAFETY: the caller passes a `pthread_key_t` to fill in.
    unsafe { mem::write(out, key) };
    ret(m, 0)
}

fn getspecific(m: &mut dyn Machine) -> Result<()> {
    let key = m.x(0);
    let v = match slot(key) {
        // SAFETY: the slot is inside the thread's data array.
        Some(p) => unsafe { mem::read(p) },
        None => KEYS.with(|k| k.borrow().get(&key).copied().unwrap_or(0)),
    };
    ret(m, v)
}

fn setspecific(m: &mut dyn Machine) -> Result<()> {
    let (key, v) = (m.x(0), m.x(1));
    match slot(key) {
        // SAFETY: as above.
        Some(p) => unsafe { mem::write(p, v) },
        None => {
            KEYS.with(|k| k.borrow_mut().insert(key, v));
        }
    }
    ret(m, 0)
}

/// Runs `f(context)` once per predicate. The predicate holds 0 before, 1
/// while running and `!0` (as Apple's does) after.
fn once(m: &mut dyn Machine, predicate: u64, f: u64, args: &[u64]) -> Result<()> {
    // SAFETY: the caller passes a predicate word.
    let state: u64 = unsafe { mem::read(predicate) };
    if state != 0 {
        return Ok(());
    }
    // SAFETY: as above.
    unsafe { mem::write(predicate, 1u64) };
    m.call(f, args, &[])?;
    // SAFETY: as above.
    unsafe { mem::write(predicate, !0u64) };
    Ok(())
}

fn dispatch_once_f(m: &mut dyn Machine) -> Result<()> {
    // void dispatch_once_f(dispatch_once_t *predicate, void *context, void (*f)(void *))
    let (predicate, context, f) = (m.x(0), m.x(1), m.x(2));
    once(m, predicate, f, &[context])
}

fn pthread_once(m: &mut dyn Machine) -> Result<()> {
    // int pthread_once(pthread_once_t *once, void (*init)(void));
    // pthread_once_t is { long sig; char opaque[8]; }: use the opaque word.
    let (control, f) = (m.x(0), m.x(1));
    once(m, control + 8, f, &[])?;
    ret(m, 0)
}
