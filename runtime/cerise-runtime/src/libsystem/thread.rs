//! Threads, locks and once-only initialisation, on real host threads.
//!
//! Each app thread runs on its own host thread (the front end starts them;
//! see [`crate::process::set_spawner`]). Locks and condition variables are
//! host locks found by the address of the app's structure, and waiting
//! blocks the host thread.

use crate::sched::Condvar;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::ret;
use super::sync::{thread_id, word_at, AppLock, Cond, HostLock, Lock, RwLock, Table, WaitQueue};
use crate::mem;
use crate::process::{ThreadStart, ThreadWork};

thread_local! {
    /// Values of keys beyond the thread's data slots.
    static KEYS: RefCell<HashMap<u64, u64>> = RefCell::new(HashMap::new());
    /// The thread's data slots (what `TPIDRRO_EL0` points at), and how many.
    static SLOTS: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    /// This thread's `pthread_t`: an opaque block, as on iOS.
    static SELF: Cell<u64> = const { Cell::new(0) };
    static IS_MAIN: Cell<bool> = const { Cell::new(true) };
    /// The thread's cancelability state and type.
    static CANCEL: Cell<(i32, i32)> = const { Cell::new((1, 2)) };
    static STACK: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
}

/// What a joiner waits for: the thread's result, once it ends.
#[derive(Default)]
struct Exit {
    value: Mutex<Option<u64>>,
    done: Condvar,
}

crate::process_local! {
    static NEXT_KEY: crate::process::Cell<u64> = const { crate::process::Cell::new(FIRST_KEY) };
    static MUTEXES: Table<Lock> = Table::default();
    static ONCES: Table<HostLock> = Table::default();
    static RWLOCKS: Table<RwLock> = Table::default();
    static CONDS: Table<Cond> = Table::default();
    static WAITS: Table<WaitQueue> = Table::default();
    static EXITS: Table<Exit> = Table::default();
}

/// Size of the block a `pthread_t` points at.
const PTHREAD_SIZE: u64 = 8192;

fn self_handle() -> u64 {
    SELF.with(|s| {
        if s.get() == 0 {
            s.set(mem::leak(PTHREAD_SIZE as usize));
        }
        s.get()
    })
}

/// Keys below 256 are Apple's reserved keys, which `pthread_key_init_np`
/// claims by number; the runtime keeps the next for lock ids.
const FIRST_KEY: u64 = super::fast::LOCK_ID_KEY + 1;

/// Tells the runtime where the app thread's data slots are: the array of
/// `count` words `TPIDRRO_EL0` points at. Apple's libraries read their
/// reserved keys there directly (`_pthread_getspecific_direct`), so
/// `pthread_getspecific` must use the same slots.
pub fn set_thread_data(base: u64, count: u64) {
    SLOTS.with(|s| s.set((base, count)));
    if let Some(p) = slot(super::fast::LOCK_ID_KEY) {
        // SAFETY: the slot is inside the thread's data array.
        unsafe { mem::write(p, super::sync::lock_id() as u64) };
    }
}

/// This thread's data slot for `key`, if it has one.
pub(super) fn thread_slot(key: u64) -> Option<u64> {
    slot(key)
}

/// A new thread data key.
pub(super) fn new_key() -> u64 {
    NEXT_KEY.with(|k| {
        let v = k.get();
        k.set(v + 1);
        v
    })
}

/// The slot holding `key`'s value, if the key has one.
fn slot(key: u64) -> Option<u64> {
    let (base, count) = SLOTS.with(|s| s.get());
    (base != 0 && key < count).then(|| base + 8 * key)
}

/// Tells the runtime where the app's main thread stack is: its highest
/// address and its size.
/// Marks this host thread as one of the app's secondary threads.
/// Whether this is the app's main thread.
pub(crate) fn is_main() -> bool {
    IS_MAIN.with(|i| i.get())
}

pub(crate) fn mark_secondary() {
    IS_MAIN.with(|i| i.set(false));
}

pub fn set_stack(top: u64, size: u64) {
    STACK.with(|s| s.set((top, size)));
}

pub(super) fn reset() {
    KEYS.with(|k| k.borrow_mut().clear());
}

fn ok(m: &mut dyn Machine) -> Result<()> {
    ret(m, 0)
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_pthread_self", |m| ret(m, self_handle())),
        ("_pthread_main_np", |m| {
            ret(m, IS_MAIN.with(|i| i.get()) as u64)
        }),
        // The main thread runs at user-interactive QoS, others at default.
        ("_qos_class_self", |m| {
            let main = IS_MAIN.with(|i| i.get());
            ret(m, if main { 0x21 } else { 0x15 })
        }),
        // Vouchers carry QoS and activity across queues; cerise has none.
        ("_voucher_copy", |m| ret(m, 0)),
        ("_voucher_adopt", |m| ret(m, 0)),
        ("_pthread_equal", |m| {
            let eq = m.x(0) == m.x(1);
            ret(m, eq as u64)
        }),
        ("_pthread_mach_thread_np", |m| ret(m, 0x100 + thread_id())),
        ("_mach_thread_self", |m| ret(m, 0x100 + thread_id())),
        ("_pthread_threadid_np", |m| {
            let out = m.x(1);
            if out != 0 {
                // SAFETY: the caller passes a `uint64_t` to fill in.
                unsafe { mem::write(out, thread_id()) };
            }
            ret(m, 0)
        }),
        ("_pthread_get_stackaddr_np", |m| ret(m, stack().0)),
        ("_pthread_get_stacksize_np", |m| ret(m, stack().1)),
        ("_pthread_create", pthread_create),
        ("_pthread_detach", ok),
        ("_pthread_join", pthread_join),
        ("_pthread_attr_init", ok),
        ("_pthread_attr_destroy", ok),
        ("_pthread_attr_setstacksize", ok),
        ("_pthread_attr_setdetachstate", ok),
        ("_pthread_attr_setinheritsched", ok),
        ("_pthread_attr_set_qos_class_np", ok),
        ("_pthread_setname_np", ok),
        // Threads are never cancelled here, but each keeps the state and
        // type it asks for: libVLC checks that cancellation was off before
        // it turns it back on. They start enabled (Darwin's
        // PTHREAD_CANCEL_ENABLE, 1) and deferred (PTHREAD_CANCEL_DEFERRED, 2).
        ("_pthread_setcancelstate", |m| {
            let (new, old) = (m.x(0) as i32, m.x(1));
            let prev = CANCEL.with(|c| c.replace((new, c.get().1)).0);
            if old != 0 {
                // SAFETY: the caller passes an int to fill in.
                unsafe { mem::write(old, prev) };
            }
            ret(m, 0)
        }),
        ("_pthread_setcanceltype", |m| {
            let (new, old) = (m.x(0) as i32, m.x(1));
            let prev = CANCEL.with(|c| c.replace((c.get().0, new)).1);
            if old != 0 {
                // SAFETY: as above.
                unsafe { mem::write(old, prev) };
            }
            ret(m, 0)
        }),
        ("_pthread_testcancel", ok),
        ("_pthread_set_qos_class_self_np", ok),
        ("_pthread_getschedparam", |m| {
            // SCHED_OTHER at the default priority.
            let (policy, param) = (m.x(1), m.x(2));
            // SAFETY: the app passes an int and a sched_param to fill.
            unsafe {
                if policy != 0 {
                    crate::mem::write(policy, 1i32);
                }
                if param != 0 {
                    crate::mem::write(param, 31i32);
                }
            }
            ret(m, 0)
        }),
        ("_pthread_setschedparam", ok),
        ("_pthread_key_create", key_create),
        ("_pthread_key_delete", ok),
        ("_pthread_key_init_np", ok),
        ("_pthread_getspecific", getspecific),
        ("_pthread_setspecific", setspecific),
        ("_pthread_mutex_init", mutex_init),
        ("_pthread_mutex_destroy", |m| {
            MUTEXES.with(|t| t.remove(m.x(0)));
            ret(m, 0)
        }),
        ("_pthread_mutex_trylock", mutex_trylock),
        ("_pthread_mutexattr_init", |m| {
            // SAFETY: the caller passes a pthread_mutexattr_t.
            unsafe { mem::write(m.x(0) + 8, 0u64) };
            ret(m, 0)
        }),
        ("_pthread_mutexattr_destroy", ok),
        ("_pthread_mutexattr_settype", |m| {
            // SAFETY: as above; the opaque word holds the type.
            unsafe { mem::write(m.x(0) + 8, m.x(1)) };
            ret(m, 0)
        }),
        ("_pthread_rwlock_init", ok),
        ("_pthread_rwlock_destroy", |m| {
            RWLOCKS.with(|t| t.remove(m.x(0)));
            ret(m, 0)
        }),
        ("_pthread_rwlock_rdlock", |m| rwlock_lock(m, false, true)),
        ("_pthread_rwlock_wrlock", |m| rwlock_lock(m, true, true)),
        ("_pthread_rwlock_tryrdlock", |m| {
            rwlock_lock(m, false, false)
        }),
        ("_pthread_rwlock_trywrlock", |m| rwlock_lock(m, true, false)),
        ("_pthread_rwlock_unlock", |m| {
            let ok = RWLOCKS.with(|t| t.get(m.x(0))).unlock();
            ret(m, if ok { 0 } else { EPERM })
        }),
        ("_pthread_cond_init", ok),
        ("_pthread_cond_destroy", |m| {
            CONDS.with(|t| t.remove(m.x(0)));
            ret(m, 0)
        }),
        ("_pthread_cond_signal", |m| {
            CONDS.with(|t| t.get(m.x(0))).signal(false);
            ret(m, 0)
        }),
        ("_pthread_cond_broadcast", |m| {
            CONDS.with(|t| t.get(m.x(0))).signal(true);
            ret(m, 0)
        }),
        ("_pthread_cond_wait", |m| cond_wait(m, None)),
        ("_pthread_cond_timedwait", |m| {
            let deadline = timespec_deadline(m.x(2));
            cond_wait(m, Some(deadline))
        }),
        ("_pthread_cond_timedwait_relative_np", |m| {
            let deadline = crate::sched::now() + timespec(m.x(2));
            cond_wait(m, Some(deadline))
        }),
        ("_pthread_once", pthread_once),
        ("_os_unfair_lock_trylock", |m| {
            let ok = with_unfair(m.x(0), false, |l| l.try_lock());
            ret(m, ok as u64)
        }),
        ("_os_unfair_lock_assert_owner", |_| Ok(())),
        ("_os_unfair_lock_assert_not_owner", |_| Ok(())),
        ("_os_unfair_recursive_lock_lock_with_options", |m| {
            with_unfair(m.x(0), true, |l| l.lock());
            Ok(())
        }),
        ("_os_unfair_recursive_lock_unlock", |m| {
            let addr = m.x(0);
            if with_unfair(addr, true, |l| l.unlock()) {
                return Ok(());
            }
            Err(Trap::Crash(format!(
                "os_unfair_recursive_lock at {addr:#x} unlocked by a thread that doesn't own it"
            )))
        }),
        ("___ulock_wait", |m| {
            let t = m.x(3);
            ulock_wait(m, t)
        }),
        ("___ulock_wait2", |m| {
            let t = m.x(3) / 1000;
            ulock_wait(m, t)
        }),
        ("___ulock_wake", |m| {
            // ULF_WAKE_ALL is 0x100.
            let all = m.x(0) & 0x100 != 0;
            WAITS.with(|t| t.get(m.x(1))).wake(all);
            ret(m, 0)
        }),
        ("_dispatch_once_f", dispatch_once_f),
        ("_sched_yield", |m| {
            std::thread::yield_now();
            ret(m, 0)
        }),
        ("_usleep", |m| {
            crate::sched::sleep(Duration::from_micros(m.x(0)));
            ret(m, 0)
        }),
        ("_nanosleep", |m| {
            crate::sched::sleep(timespec(m.x(0)));
            ret(m, 0)
        }),
        ("_sleep", |m| {
            crate::sched::sleep(Duration::from_secs(m.x(0) & 0xffff_ffff));
            ret(m, 0)
        }),
    ]
}

const EDEADLK: u64 = 11;
const EBUSY: u64 = 16;
const EPERM: u64 = 1;
const ETIMEDOUT: u64 = 60;
const MUTEX_RECURSIVE: u64 = 2;
const MUTEX_SIG: u64 = 0x32aa_aba7;
const RECURSIVE_MUTEX_SIG: u64 = 0x32aa_aba2;
const ERRORCHECK_MUTEX_SIG: u64 = 0x32aa_aba1;

/// The kind of mutex at `addr`, from its signature word. `mutex_init`
/// writes the static initialisers' signatures, so both kinds read alike.
fn mutex_kind(addr: u64) -> (bool, bool) {
    // SAFETY: the caller passes a pthread_mutex_t.
    let sig: u64 = unsafe { mem::read::<u64>(addr) } & 0xffff_ffff;
    (sig == RECURSIVE_MUTEX_SIG, sig == ERRORCHECK_MUTEX_SIG)
}

/// Where a `pthread_mutex_t` keeps its state, in the opaque bytes after
/// its signature: the lock word, and the levels a recursive mutex holds
/// beyond the first. The static initialisers leave both zero: free.
pub(super) const MUTEX_WORD: u64 = 8;
pub(super) const MUTEX_DEPTH: u64 = 12;

/// Runs `f` on the mutex at `addr`, telling it whether the mutex checks
/// errors.
fn with_mutex<R>(addr: u64, f: impl FnOnce(&AppLock, bool) -> R) -> R {
    let (recursive, errorcheck) = mutex_kind(addr);
    let host = MUTEXES.with(|t| t.get(addr));
    // SAFETY: a pthread_mutex_t is 8-byte aligned, and these words are
    // its own, only used atomically.
    let lock = unsafe {
        AppLock {
            word: word_at(addr + MUTEX_WORD),
            depth: recursive.then(|| word_at(addr + MUTEX_DEPTH)),
            host: &host,
        }
    };
    f(&lock, errorcheck)
}

/// Runs `f` on the `os_unfair_lock` at `addr` (its word), or on the
/// `os_unfair_recursive_lock` (the word, then the extra levels held).
fn with_unfair<R>(addr: u64, recursive: bool, f: impl FnOnce(&AppLock) -> R) -> R {
    let host = MUTEXES.with(|t| t.get(addr));
    // SAFETY: the lock is a 4-byte-aligned word (two for the recursive
    // kind), only used atomically.
    let lock = unsafe {
        AppLock {
            word: word_at(addr),
            depth: recursive.then(|| word_at(addr + 4)),
            host: &host,
        }
    };
    f(&lock)
}

fn mutex_init(m: &mut dyn Machine) -> Result<()> {
    let (mutex, attr) = (m.x(0), m.x(1));
    // SAFETY: the caller passes a pthread_mutex_t and maybe an attr.
    let kind = if attr == 0 {
        0
    } else {
        unsafe { mem::read::<u64>(attr + 8) }
    };
    let sig = match kind {
        MUTEX_RECURSIVE => RECURSIVE_MUTEX_SIG,
        1 => ERRORCHECK_MUTEX_SIG,
        _ => MUTEX_SIG,
    };
    // SAFETY: as above.
    unsafe {
        mem::write(mutex, sig);
        mem::write(mutex + MUTEX_WORD, 0u64);
    }
    MUTEXES.with(|t| t.remove(mutex));
    ret(m, 0)
}

/// `pthread_mutex_lock` when app code couldn't take the lock itself
/// (`fast.rs`): it is held, maybe by this thread.
pub(super) fn mutex_lock(m: &mut dyn Machine) -> Result<()> {
    let mutex = m.x(0);
    let (took, errorcheck) = with_mutex(mutex, |l, e| (l.lock(), e));
    if took {
        return ret(m, 0);
    }
    if errorcheck {
        return ret(m, EDEADLK);
    }
    // A normal mutex locked twice by one thread waits forever on iOS.
    Err(Trap::Crash(format!(
        "deadlock: thread locked the mutex at {mutex:#x} it already holds"
    )))
}

fn mutex_trylock(m: &mut dyn Machine) -> Result<()> {
    let ok = with_mutex(m.x(0), |l, _| l.try_lock());
    ret(m, if ok { 0 } else { EBUSY })
}

/// `pthread_mutex_unlock` when app code couldn't drop the lock itself:
/// threads wait for it, it is held more than once, or not by this thread.
pub(super) fn mutex_unlock(m: &mut dyn Machine) -> Result<()> {
    let ok = with_mutex(m.x(0), |l, _| l.unlock());
    ret(m, if ok { 0 } else { EPERM })
}

fn rwlock_lock(m: &mut dyn Machine, write: bool, wait: bool) -> Result<()> {
    let r = RWLOCKS.with(|t| t.get(m.x(0))).lock(write, wait);
    ret(m, r.err().unwrap_or(0))
}

pub(super) fn unfair_lock(m: &mut dyn Machine) -> Result<()> {
    let addr = m.x(0);
    if with_unfair(addr, false, |l| l.lock()) {
        return Ok(());
    }
    Err(Trap::Crash(format!(
        "os_unfair_lock at {addr:#x} locked again by its owner"
    )))
}

pub(super) fn unfair_unlock(m: &mut dyn Machine) -> Result<()> {
    let addr = m.x(0);
    if with_unfair(addr, false, |l| l.unlock()) {
        return Ok(());
    }
    Err(Trap::Crash(format!(
        "os_unfair_lock at {addr:#x} unlocked by a thread that doesn't own it"
    )))
}

fn timespec(p: u64) -> Duration {
    // SAFETY: the caller passes a struct timespec.
    let (secs, nanos): (i64, i64) = unsafe { (mem::read(p), mem::read(p + 8)) };
    Duration::new(secs.max(0) as u64, nanos.clamp(0, 999_999_999) as u32)
}

/// An absolute `timespec` (since the epoch) as an `Instant`.
fn timespec_deadline(p: u64) -> Instant {
    let at = timespec(p);
    let now = crate::host::platform::since_epoch();
    crate::sched::now() + at.saturating_sub(now)
}

fn cond_wait(m: &mut dyn Machine, deadline: Option<Instant>) -> Result<()> {
    let (cond, mutex) = (m.x(0), m.x(1));
    with_mutex(mutex, |lock, _| {
        if !lock.owned_by_me() {
            return ret(m, EPERM);
        }
        cond_wait_on(m, cond, lock, deadline)
    })
}

fn cond_wait_on(
    m: &mut dyn Machine,
    cond: u64,
    lock: &AppLock,
    deadline: Option<Instant>,
) -> Result<()> {
    let cond = CONDS.with(|t| t.get(cond));
    // The main thread wakes now and then while it waits without a deadline,
    // so a crash on another thread (which may be what it waits for) ends
    // the run instead of hanging it.
    let main = IS_MAIN.with(|i| i.get());
    if deadline.is_none() && main {
        loop {
            if cond.wait(lock, Some(crate::sched::now() + Duration::from_millis(250))) {
                return ret(m, 0);
            }
            if let Some(trap) = crate::process::take_crash() {
                return Err(trap);
            }
        }
    }
    let signalled = cond.wait(lock, deadline);
    ret(m, if signalled { 0 } else { ETIMEDOUT })
}

fn ulock_wait(m: &mut dyn Machine, timeout_us: u64) -> Result<()> {
    let (addr, value) = (m.x(1), m.x(2) as u32);
    let timeout = (timeout_us != 0).then(|| Duration::from_micros(timeout_us));
    if timeout.is_none() && IS_MAIN.with(|i| i.get()) {
        // As in `cond_wait`: a spurious wake-up every so often, to notice
        // other threads' crashes.
        WAITS
            .with(|t| t.get(addr))
            .wait(addr, value, Some(Duration::from_millis(250)));
        if let Some(trap) = crate::process::take_crash() {
            return Err(trap);
        }
        return ret(m, 0);
    }
    WAITS.with(|t| t.get(addr)).wait(addr, value, timeout);
    ret(m, 0)
}

fn pthread_create(m: &mut dyn Machine) -> Result<()> {
    // int pthread_create(pthread_t *thread, const pthread_attr_t *attr,
    //                    void *(*start)(void *), void *arg);
    let (out, entry, arg) = (m.x(0), m.x(2), m.x(3));
    let handle = mem::leak(PTHREAD_SIZE as usize);
    let exit = EXITS.with(|t| t.get(handle));
    let started = ThreadStart {
        started: Box::new(move || {
            SELF.with(|s| s.set(handle));
            IS_MAIN.with(|i| i.set(false));
        }),
        work: ThreadWork::Guest {
            entry,
            arg,
            finished: Box::new(move |value| {
                *exit.value.lock().unwrap() = Some(value);
                exit.done.notify_all();
            }),
        },
    };
    if !crate::process::spawn(started) {
        return Err(Trap::MissingFunction(
            "_pthread_create (the front end runs one thread)".into(),
        ));
    }
    if out != 0 {
        // SAFETY: the caller passes a pthread_t to fill in.
        unsafe { mem::write(out, handle) };
    }
    ret(m, 0)
}

fn pthread_join(m: &mut dyn Machine) -> Result<()> {
    let (thread, out) = (m.x(0), m.x(1));
    let exit = EXITS.with(|t| t.get(thread));
    let mut v = exit.value.lock().unwrap();
    while v.is_none() {
        v = exit.done.wait(&exit.value, v);
    }
    if out != 0 {
        // SAFETY: the caller passes a void * to fill in.
        unsafe { mem::write(out, v.unwrap()) };
    }
    drop(v);
    EXITS.with(|t| t.remove(thread));
    ret(m, 0)
}

/// The main thread's stack: its top and size, or zeros if the loader
/// didn't say.
fn stack() -> (u64, u64) {
    STACK.with(|s| s.get())
}

fn key_create(m: &mut dyn Machine) -> Result<()> {
    let out = m.x(0);
    let key = new_key();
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
/// while running and `!0` (as Apple's does) after. Other threads arriving
/// meanwhile wait for the first to finish.
pub(crate) fn once(m: &mut dyn Machine, predicate: u64, f: u64, args: &[u64]) -> Result<()> {
    let done = || {
        // SAFETY: the caller passes a predicate word.
        let p = unsafe { &*(predicate as *const std::sync::atomic::AtomicU64) };
        p.load(std::sync::atomic::Ordering::Acquire) == !0
    };
    if done() {
        return Ok(());
    }
    // A lock per predicate, by address, serialises the first callers.
    let host = ONCES.with(|t| t.get(predicate));
    let lock = host.get(false);
    if !lock.lock() {
        return Err(Trap::Crash(format!(
            "once predicate at {predicate:#x} used again while it runs"
        )));
    }
    if !done() {
        // SAFETY: as above.
        unsafe { mem::write(predicate, 1u64) };
        let r = m.call(f, args, &[]);
        // SAFETY: as above.
        unsafe {
            (*(predicate as *const std::sync::atomic::AtomicU64))
                .store(!0, std::sync::atomic::Ordering::Release)
        };
        lock.unlock();
        r?;
    } else {
        lock.unlock();
    }
    ONCES.with(|t| t.remove(predicate));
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
