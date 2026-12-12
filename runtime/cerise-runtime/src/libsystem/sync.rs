//! Host-side locks behind the app's pthread mutexes, condition variables,
//! unfair locks and `__ulock` waits.
//!
//! The app's lock structures live in its memory; the runtime keeps a host
//! lock for each by address. Waiting blocks the calling host thread, as
//! waiting blocks an iOS thread.

use crate::sched::Condvar;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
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

/// The host side of a lock whose state lives in a word of app memory: the
/// owning thread's id, with [`WAITERS`] set while threads wait for it.
/// Locking a free lock and unlocking one nobody waits for change only that
/// word, so app code can do it itself (see `fast.rs`) and the runtime is
/// called only to wait or to wake a waiter. Recursive locks keep a second
/// word, the levels held beyond the first.
#[derive(Default)]
pub(crate) struct Lock {
    /// Threads waiting (or about to wait) on `free`.
    waiting: Mutex<u32>,
    free: Condvar,
}

/// Set in a lock word while threads wait for the lock: its owner must call
/// the runtime to unlock, to wake one.
pub(crate) const WAITERS: u32 = 1 << 31;

/// This thread's id as lock words hold it.
pub(crate) fn lock_id() -> u32 {
    let id = thread_id();
    debug_assert!(id < WAITERS as u64);
    id as u32
}

/// A lock in app memory: its word, its depth word if it is recursive, and
/// its host side.
pub(crate) struct AppLock<'a> {
    pub(crate) word: &'a AtomicU32,
    pub(crate) depth: Option<&'a AtomicU32>,
    pub(crate) host: &'a Lock,
}

/// The 32-bit word of app memory at `addr`.
///
/// # Safety
/// `addr` must be a live, 4-byte-aligned word that is only accessed
/// atomically while the lock is in use.
pub(crate) unsafe fn word_at<'a>(addr: u64) -> &'a AtomicU32 {
    &*(addr as *const AtomicU32)
}

impl AppLock<'_> {
    fn owner(&self) -> u32 {
        self.word.load(Ordering::SeqCst) & !WAITERS
    }

    fn try_take(&self, me: u32) -> bool {
        self.word
            .compare_exchange(0, me, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }

    /// Waits until this thread takes the lock.
    fn take(&self, me: u32) {
        if self.try_take(me) {
            return;
        }
        let mut waiting = self.host.waiting.lock().unwrap();
        *waiting += 1;
        loop {
            let cur = self.word.load(Ordering::SeqCst);
            if cur == 0 {
                // Others still waiting keep the flag, so this thread's
                // unlock wakes one of them.
                let new = if *waiting > 1 { me | WAITERS } else { me };
                if self
                    .word
                    .compare_exchange(0, new, Ordering::SeqCst, Ordering::SeqCst)
                    .is_ok()
                {
                    break;
                }
                continue;
            }
            // The flag is only set under `waiting`, and an owner that sees
            // it takes `waiting` to wake a waiter, so the wake can't come
            // between here and the wait.
            if cur & WAITERS == 0
                && self
                    .word
                    .compare_exchange(cur, cur | WAITERS, Ordering::SeqCst, Ordering::SeqCst)
                    .is_err()
            {
                continue;
            }
            waiting = self.host.free.wait(&self.host.waiting, waiting);
        }
        *waiting -= 1;
    }

    /// Lets the lock go, waking a waiter if there is one.
    fn release(&self, me: u32) {
        if self
            .word
            .compare_exchange(me, 0, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            return;
        }
        let _g = self.host.waiting.lock().unwrap();
        self.word.store(0, Ordering::SeqCst);
        self.host.free.notify_one();
    }

    /// Takes the lock, waiting for it. Returns false (without waiting) if
    /// this thread holds it already and it isn't recursive.
    pub(crate) fn lock(&self) -> bool {
        let me = lock_id();
        if self.owner() == me {
            let Some(depth) = self.depth else {
                return false;
            };
            depth.fetch_add(1, Ordering::Relaxed);
            return true;
        }
        self.take(me);
        true
    }

    pub(crate) fn try_lock(&self) -> bool {
        let me = lock_id();
        if self.try_take(me) {
            return true;
        }
        match self.depth {
            Some(depth) if self.owner() == me => {
                depth.fetch_add(1, Ordering::Relaxed);
                true
            }
            _ => false,
        }
    }

    /// Releases one level. Returns false if this thread doesn't hold it.
    pub(crate) fn unlock(&self) -> bool {
        let me = lock_id();
        if self.owner() != me {
            return false;
        }
        if let Some(depth) = self.depth {
            if depth.load(Ordering::Relaxed) > 0 {
                depth.fetch_sub(1, Ordering::Relaxed);
                return true;
            }
        }
        self.release(me);
        true
    }

    /// Releases every level, for a condition wait. Returns the levels held.
    fn unlock_all(&self) -> u32 {
        let extra = self.depth.map_or(0, |d| d.swap(0, Ordering::Relaxed));
        self.release(lock_id());
        extra + 1
    }

    fn relock(&self, levels: u32) {
        self.take(lock_id());
        if let Some(depth) = self.depth {
            depth.store(levels.saturating_sub(1), Ordering::Relaxed);
        }
    }

    pub(crate) fn owned_by_me(&self) -> bool {
        self.owner() == lock_id()
    }
}

/// A lock the runtime keeps for itself, words and all.
#[derive(Default)]
pub(crate) struct HostLock {
    word: AtomicU32,
    depth: AtomicU32,
    host: Lock,
}

impl HostLock {
    pub(crate) fn get(&self, recursive: bool) -> AppLock<'_> {
        AppLock {
            word: &self.word,
            depth: recursive.then_some(&self.depth),
            host: &self.host,
        }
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
    pub(crate) fn wait(&self, lock: &AppLock, deadline: Option<Instant>) -> bool {
        let mut g = self.generation.lock().unwrap();
        let start = *g;
        let levels = lock.unlock_all();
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
        lock.relock(levels);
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
        let w = Arc::new(HostLock::default());
        let count = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let threads: Vec<_> = (0..4)
            .map(|_| {
                let (w, count) = (w.clone(), count.clone());
                std::thread::spawn(move || {
                    let l = w.get(false);
                    for _ in 0..20_000 {
                        assert!(l.lock());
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
        // Nobody waits any more, and the lock is free.
        assert_eq!(w.word.load(Ordering::SeqCst), 0);
        let (r, l) = (w.get(true), w.get(false));
        assert!(r.lock() && r.lock());
        assert_eq!(w.depth.load(Ordering::SeqCst), 1);
        assert!(!l.lock());
        assert!(r.unlock() && r.owned_by_me() && r.unlock());
        assert!(!r.owned_by_me() && !r.unlock());
        assert!(l.try_lock() && !l.try_lock() && l.unlock());
    }

    #[test]
    fn a_waiter_is_flagged_in_the_word_and_woken() {
        let w = Arc::new(HostLock::default());
        assert!(w.get(false).lock());
        let me = lock_id();
        let other = w.clone();
        let t = std::thread::spawn(move || {
            let l = other.get(false);
            assert!(l.lock());
            assert!(l.unlock());
        });
        // The waiter marks the word; then unlocking must go the slow way.
        while w.word.load(Ordering::SeqCst) != me | WAITERS {
            std::thread::yield_now();
        }
        assert!(w.get(false).unlock());
        t.join().unwrap();
        assert_eq!(w.word.load(Ordering::SeqCst), 0);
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
        let words = Arc::new(HostLock::default());
        let cond = Arc::new(Cond::default());
        let counter = Arc::new(Mutex::new(0));
        let lock = words.get(false);
        assert!(lock.lock());
        assert!(!lock.lock());
        let (w, c, n) = (words.clone(), cond.clone(), counter.clone());
        let t = std::thread::spawn(move || {
            let l = w.get(false);
            assert!(l.lock());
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
