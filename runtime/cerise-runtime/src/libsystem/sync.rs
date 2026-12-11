//! Host-side locks behind the app's pthread mutexes, condition variables,
//! unfair locks and `__ulock` waits.
//!
//! The app's lock structures live in its memory; the runtime keeps a host
//! lock for each by address. Waiting blocks the calling host thread, as
//! waiting blocks an iOS thread.

use crate::sched::Condvar;
use std::collections::HashMap;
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
#[derive(Default)]
pub(crate) struct Lock {
    state: Mutex<(u64, u64)>, // (owner, depth)
    free: Condvar,
}

impl Lock {
    /// Takes the lock, waiting for it. Returns false (without waiting) if
    /// this thread holds it already and it isn't recursive.
    pub(crate) fn lock(&self, recursive: bool) -> bool {
        let me = thread_id();
        let mut s = self.state.lock().unwrap();
        if s.0 == me {
            if !recursive {
                return false;
            }
            s.1 += 1;
            return true;
        }
        while s.0 != 0 {
            s = self.free.wait(&self.state, s);
        }
        *s = (me, 1);
        true
    }

    pub(crate) fn try_lock(&self, recursive: bool) -> bool {
        let me = thread_id();
        let mut s = self.state.lock().unwrap();
        match s.0 {
            0 => {
                *s = (me, 1);
                true
            }
            o if o == me && recursive => {
                s.1 += 1;
                true
            }
            _ => false,
        }
    }

    /// Releases one level. Returns false if this thread doesn't hold it.
    pub(crate) fn unlock(&self) -> bool {
        let mut s = self.state.lock().unwrap();
        if s.0 != thread_id() {
            return false;
        }
        s.1 -= 1;
        if s.1 == 0 {
            s.0 = 0;
            self.free.notify_one();
        }
        true
    }

    /// Releases every level, for a condition wait. Returns the depth.
    fn unlock_all(&self) -> u64 {
        let mut s = self.state.lock().unwrap();
        let depth = s.1;
        *s = (0, 0);
        self.free.notify_one();
        depth
    }

    fn relock(&self, depth: u64) {
        let me = thread_id();
        let mut s = self.state.lock().unwrap();
        while s.0 != 0 {
            s = self.free.wait(&self.state, s);
        }
        *s = (me, depth.max(1));
    }

    pub(crate) fn owned_by_me(&self) -> bool {
        self.state.lock().unwrap().0 == thread_id()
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
    map: Mutex<HashMap<u64, Arc<T>>>,
}

impl<T: Default> Table<T> {
    /// The host object for the app structure at `addr`, made on first use
    /// (statically initialised locks are never `init`ed).
    pub(crate) fn get(&self, addr: u64) -> Arc<T> {
        self.map.lock().unwrap().entry(addr).or_default().clone()
    }

    pub(crate) fn remove(&self, addr: u64) {
        self.map.lock().unwrap().remove(&addr);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
