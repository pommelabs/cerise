//! Host-side locks behind the app's pthread mutexes, condition variables,
//! unfair locks and `__ulock` waits.
//!
//! The app's lock structures live in its memory; the runtime keeps a host
//! lock for each by address. Waiting blocks the calling host thread, as
//! waiting blocks an iOS thread.

use crate::sched::Condvar;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A host thread's identity, for lock ownership.
pub(crate) fn thread_id() -> u64 {
    thread_local! {
        static ID: u64 = {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        };
    }
    ID.with(|i| *i)
}

/// A mutex that may be held across host calls: owned by a thread id rather
/// than a guard. Recursive locks count re-entries.
///
/// Apps take and drop locks constantly, nearly always uncontended, so the
/// owner is an atomic: taking a free lock or dropping one nobody waits for
/// is a single atomic operation. Only waiting goes through `state` and
/// `free`.
#[derive(Default)]
pub(crate) struct Lock {
    /// The owning thread's id, or 0.
    owner: AtomicU64,
    /// Levels held; only the owner touches it.
    depth: AtomicU64,
    /// Threads waiting (or about to wait) on `free`.
    waiters: AtomicU64,
    state: Mutex<()>,
    free: Condvar,
}

impl Lock {
    fn try_take(&self, me: u64) -> bool {
        self.owner
            .compare_exchange(0, me, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }

    /// Waits until this thread takes the lock.
    fn take_slow(&self, me: u64) {
        let mut g = self.state.lock().unwrap();
        self.waiters.fetch_add(1, Ordering::SeqCst);
        // An unlock between the increment and this check is seen here; one
        // after it sees the waiter and notifies under `state`.
        while !self.try_take(me) {
            g = self.free.wait(&self.state, g);
        }
        self.waiters.fetch_sub(1, Ordering::SeqCst);
    }

    /// Lets the lock go, waking a waiter if there is one.
    fn release(&self) {
        self.owner.store(0, Ordering::SeqCst);
        if self.waiters.load(Ordering::SeqCst) > 0 {
            let _g = self.state.lock().unwrap();
            self.free.notify_one();
        }
    }

    /// Takes the lock, waiting for it. Returns false (without waiting) if
    /// this thread holds it already and it isn't recursive.
    pub(crate) fn lock(&self, recursive: bool) -> bool {
        let me = thread_id();
        if self.owner.load(Ordering::SeqCst) == me {
            if !recursive {
                return false;
            }
            self.depth.fetch_add(1, Ordering::Relaxed);
            return true;
        }
        if !self.try_take(me) {
            self.take_slow(me);
        }
        self.depth.store(1, Ordering::Relaxed);
        true
    }

    pub(crate) fn try_lock(&self, recursive: bool) -> bool {
        let me = thread_id();
        if self.try_take(me) {
            self.depth.store(1, Ordering::Relaxed);
            return true;
        }
        if recursive && self.owner.load(Ordering::SeqCst) == me {
            self.depth.fetch_add(1, Ordering::Relaxed);
            return true;
        }
        false
    }

    /// Releases one level. Returns false if this thread doesn't hold it.
    pub(crate) fn unlock(&self) -> bool {
        if self.owner.load(Ordering::SeqCst) != thread_id() {
            return false;
        }
        if self.depth.fetch_sub(1, Ordering::Relaxed) <= 1 {
            self.depth.store(0, Ordering::Relaxed);
            self.release();
        }
        true
    }

    /// Releases every level, for a condition wait. Returns the depth.
    fn unlock_all(&self) -> u64 {
        let depth = self.depth.swap(0, Ordering::Relaxed);
        self.release();
        depth
    }

    fn relock(&self, depth: u64) {
        let me = thread_id();
        if !self.try_take(me) {
            self.take_slow(me);
        }
        self.depth.store(depth.max(1), Ordering::Relaxed);
    }

    pub(crate) fn owned_by_me(&self) -> bool {
        self.owner.load(Ordering::SeqCst) == thread_id()
    }
}

/// A reader-writer lock: many readers or one writer, owned by thread ids.
#[derive(Default)]
pub(crate) struct RwLock {
    state: Mutex<RwState>,
    free: Condvar,
}

#[derive(Default)]
struct RwState {
    writer: u64,
    depth: u64,
    /// Read holds by thread.
    readers: HashMap<u64, u64>,
}

impl RwLock {
    /// Takes the lock for reading (`write` false) or writing, waiting
    /// unless `wait` is false. Errors: `EDEADLK` (11) when this thread's
    /// own hold would block it forever, `EBUSY` (16) when it can't wait.
    pub(crate) fn lock(&self, write: bool, wait: bool) -> Result<(), u64> {
        let me = thread_id();
        let mut s = self.state.lock().unwrap();
        loop {
            if s.writer == me {
                if write {
                    return Err(11);
                }
                // Reading under one's own write lock: counted as a write.
                s.depth += 1;
                return Ok(());
            }
            let others_read = s.readers.iter().any(|(&t, _)| t != me);
            if write && s.readers.contains_key(&me) {
                return Err(11);
            }
            let free = s.writer == 0 && !(write && others_read);
            if free {
                if write {
                    s.writer = me;
                    s.depth = 1;
                } else {
                    *s.readers.entry(me).or_default() += 1;
                }
                return Ok(());
            }
            if !wait {
                return Err(16);
            }
            s = self.free.wait(&self.state, s);
        }
    }

    /// Releases this thread's latest hold. False if it holds none.
    pub(crate) fn unlock(&self) -> bool {
        let me = thread_id();
        let mut s = self.state.lock().unwrap();
        if s.writer == me {
            s.depth -= 1;
            if s.depth == 0 {
                s.writer = 0;
            }
        } else {
            match s.readers.get_mut(&me) {
                Some(n) if *n > 1 => *n -= 1,
                Some(_) => {
                    s.readers.remove(&me);
                }
                None => return false,
            }
        }
        self.free.notify_all();
        true
    }
}

/// A condition variable: a counter of signals waiters watch.
#[derive(Default)]
pub(crate) struct Cond {
    generation: Mutex<u64>,
    changed: Condvar,
}

impl Cond {
    /// Releases `lock`, waits for a signal or `deadline`, and retakes the
    /// lock. Returns false on timeout.
    pub(crate) fn wait(&self, lock: &Lock, deadline: Option<Instant>) -> bool {
        let mut g = self.generation.lock().unwrap();
        let start = *g;
        let depth = lock.unlock_all();
        let mut signalled = true;
        while *g == start {
            match deadline {
                None => g = self.changed.wait(&self.generation, g),
                Some(d) => {
                    let now = crate::sched::now();
                    if now >= d {
                        signalled = false;
                        break;
                    }
                    g = self.changed.wait_timeout(&self.generation, g, d - now);
                }
            }
        }
        drop(g);
        lock.relock(depth);
        signalled
    }

    pub(crate) fn signal(&self, all: bool) {
        *self.generation.lock().unwrap() += 1;
        if all {
            self.changed.notify_all();
        } else {
            self.changed.notify_one();
        }
    }
}

/// Futex-style waits on a word of app memory (`__ulock_wait`).
#[derive(Default)]
pub(crate) struct WaitQueue {
    generation: Mutex<u64>,
    woken: Condvar,
}

impl WaitQueue {
    /// Waits while the 32-bit word at `addr` holds `value`, until woken or
    /// `timeout` passes.
    pub(crate) fn wait(&self, addr: u64, value: u32, timeout: Option<Duration>) {
        let deadline = timeout.map(|t| crate::sched::now() + t);
        let mut g = self.generation.lock().unwrap();
        let start = *g;
        // SAFETY: the app passes a live 32-bit word; read under our lock so
        // a waker between the check and the wait is seen.
        let current = unsafe { (addr as *const u32).read_volatile() };
        if current != value {
            return;
        }
        while *g == start {
            match deadline {
                None => g = self.woken.wait(&self.generation, g),
                Some(d) => {
                    let now = crate::sched::now();
                    if now >= d {
                        return;
                    }
                    g = self.woken.wait_timeout(&self.generation, g, d - now);
                }
            }
        }
    }

    pub(crate) fn wake(&self, all: bool) {
        *self.generation.lock().unwrap() += 1;
        if all {
            self.woken.notify_all();
        } else {
            self.woken.notify_one();
        }
    }
}

#[derive(Default)]
pub(crate) struct Table<T> {
    /// Read far more than written: every lock and unlock looks its lock up.
    map: std::sync::RwLock<HashMap<u64, Arc<T>>>,
}

impl<T: Default> Table<T> {
    /// The host object for the app structure at `addr`, made on first use
    /// (statically initialised locks are never `init`ed).
    pub(crate) fn get(&self, addr: u64) -> Arc<T> {
        if let Some(t) = self.map.read().unwrap().get(&addr) {
            return t.clone();
        }
        self.map.write().unwrap().entry(addr).or_default().clone()
    }

    pub(crate) fn remove(&self, addr: u64) {
        self.map.write().unwrap().remove(&addr);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locks_exclude_other_threads_and_count_reentries() {
        let l = Arc::new(Lock::default());
        let count = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let threads: Vec<_> = (0..4)
            .map(|_| {
                let (l, count) = (l.clone(), count.clone());
                std::thread::spawn(move || {
                    for _ in 0..20_000 {
                        assert!(l.lock(false));
                        // A non-atomic read-modify-write, safe only under the lock.
                        let v = count.load(Ordering::Relaxed);
                        count.store(v + 1, Ordering::Relaxed);
                        assert!(l.unlock());
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        assert_eq!(count.load(Ordering::Relaxed), 80_000);
        assert!(l.lock(true) && l.lock(true));
        assert!(!l.lock(false));
        assert!(l.unlock() && l.owned_by_me() && l.unlock());
        assert!(!l.owned_by_me() && !l.unlock());
        assert!(l.try_lock(false) && !l.try_lock(false) && l.unlock());
    }

    #[test]
    fn rwlocks_share_reading_and_exclude_writing() {
        let l = std::sync::Arc::new(RwLock::default());
        l.lock(false, true).unwrap();
        let other = l.clone();
        // Another thread reads alongside, but can't write.
        std::thread::spawn(move || {
            other.lock(false, false).unwrap();
            assert_eq!(other.lock(true, false), Err(11));
            assert!(other.unlock());
            assert_eq!(other.lock(true, false), Err(16));
        })
        .join()
        .unwrap();
        assert!(l.unlock());
        l.lock(true, false).unwrap();
        l.lock(false, false).unwrap();
        assert!(l.unlock() && l.unlock());
        assert!(!l.unlock());
    }

    #[test]
    fn locks_exclude_other_threads() {
        let lock = Arc::new(Lock::default());
        let cond = Arc::new(Cond::default());
        let counter = Arc::new(Mutex::new(0));
        assert!(lock.lock(false));
        assert!(!lock.lock(false));
        assert!(lock.lock(true));
        assert!(lock.unlock());
        let (l, c, n) = (lock.clone(), cond.clone(), counter.clone());
        let t = std::thread::spawn(move || {
            assert!(l.lock(false));
            *n.lock().unwrap() += 1;
            c.signal(true);
            assert!(l.unlock());
        });
        // Still held: the other thread waits until the condition wait
        // releases it.
        while *counter.lock().unwrap() == 0 {
            cond.wait(&lock, Some(crate::sched::now() + Duration::from_millis(50)));
        }
        assert!(lock.owned_by_me());
        assert!(lock.unlock());
        t.join().unwrap();
    }
}
