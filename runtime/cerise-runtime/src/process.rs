//! State shared by every thread of one app.
//!
//! An app's threads run on separate host threads, so the runtime's state
//! (classes, objects, the environment) can't live in host thread-locals.
//! It lives in a [`Process`] instead, which every thread of the app shares.
//! A host thread finds its process through [`current`]: the front end
//! calls [`enter`] on each thread it starts for the app. A thread that never
//! entered one gets a fresh process of its own the first time it asks, so
//! apps run side by side on separate host threads (as tests do) stay apart.
//!
//! [`process_local!`] declares state the way `thread_local!` does, and the
//! [`Cell`] and [`RefCell`] here are thread-safe stand-ins for the std types
//! with the same methods. Never hold a borrow across a call into app code:
//! another thread may need the same state meanwhile, and the same thread
//! may come back in.

use std::any::Any;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock, RwLockReadGuard, RwLockWriteGuard};

type Value = Arc<dyn Any + Send + Sync>;

/// The state of one running app.
#[derive(Default)]
pub struct Process {
    values: RwLock<Vec<Option<Value>>>,
}

thread_local! {
    static CURRENT: std::cell::RefCell<Option<Arc<Process>>> = const { std::cell::RefCell::new(None) };
    /// This thread's copies of the process's values, by index, so lookups
    /// don't take the process's lock.
    static CACHE: std::cell::RefCell<Vec<Option<Value>>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The process this host thread belongs to, made on first use.
pub fn current() -> Arc<Process> {
    CURRENT.with(|c| {
        c.borrow_mut()
            .get_or_insert_with(|| Arc::new(Process::default()))
            .clone()
    })
}

/// Makes this host thread one of `process`'s threads.
pub fn enter(process: Arc<Process>) {
    CURRENT.with(|c| *c.borrow_mut() = Some(process));
    CACHE.with(|c| c.borrow_mut().clear());
}

/// Starts this host thread on a new, empty process, for a new app.
pub fn enter_new() -> Arc<Process> {
    let p = Arc::new(Process::default());
    enter(p.clone());
    p
}

/// Runtime code given a thread's CPU.
pub type HostWork = Box<dyn FnOnce(&mut dyn cerise_abi::Machine) -> cerise_abi::Result<()> + Send>;

/// What a new app thread runs.
pub enum ThreadWork {
    /// A start routine in the app, called with `arg` in `x0`; its result
    /// goes to `finished`.
    Guest {
        entry: u64,
        arg: u64,
        finished: Box<dyn FnOnce(u64) + Send>,
    },
    /// Runtime code that runs app code itself, such as a dispatch worker.
    Host(HostWork),
}

/// A new app thread.
pub struct ThreadStart {
    /// Runs on the new host thread first.
    pub started: Box<dyn FnOnce() + Send>,
    pub work: ThreadWork,
}

/// Starts an app thread on a new host thread that has entered this process,
/// with its own CPU, stack and thread data.
pub type Spawner = dyn Fn(ThreadStart) + Send + Sync;

crate::process_local! {
    static SPAWNER: RefCell<Option<Arc<Spawner>>> = RefCell::new(None);
}

/// Lets the app start threads: the front end says how.
pub fn set_spawner(spawner: Arc<Spawner>) {
    SPAWNER.with(|s| *s.borrow_mut() = Some(spawner));
}

/// Starts an app thread. False if the front end can't.
pub(crate) fn spawn(start: ThreadStart) -> bool {
    let Some(spawner) = SPAWNER.with(|s| s.borrow().clone()) else {
        return false;
    };
    spawner(start);
    true
}

crate::process_local! {
    static ENDING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
}

/// Tells the runtime the app is ending: its worker threads stop waiting
/// for work and exit.
pub fn end() {
    ENDING.with(|e| e.store(true, std::sync::atomic::Ordering::SeqCst));
}

/// Whether [`end`] was called.
pub fn ending() -> bool {
    ENDING.with(|e| e.load(std::sync::atomic::Ordering::SeqCst))
}

crate::process_local! {
    static CRASH: RefCell<Option<cerise_abi::Trap>> = RefCell::new(None);
}

/// Records that an app thread other than the main one crashed. The main
/// thread ends the run with it at its next run-loop turn.
pub fn report_crash(trap: cerise_abi::Trap) {
    CRASH.with(|c| {
        c.borrow_mut().get_or_insert(trap);
    });
}

/// The first crash [`report_crash`] recorded, if any.
pub fn take_crash() -> Option<cerise_abi::Trap> {
    CRASH.with(|c| c.borrow_mut().take())
}

static NEXT_INDEX: AtomicUsize = AtomicUsize::new(0);

/// A value each process has its own copy of. Declare with
/// [`process_local!`].
pub struct ProcessLocal<T: 'static> {
    index: OnceLock<usize>,
    init: fn() -> T,
}

impl<T: Send + Sync + 'static> ProcessLocal<T> {
    #[doc(hidden)]
    pub const fn new(init: fn() -> T) -> Self {
        ProcessLocal {
            index: OnceLock::new(),
            init,
        }
    }

    fn value(&'static self) -> Value {
        let i = *self
            .index
            .get_or_init(|| NEXT_INDEX.fetch_add(1, Ordering::Relaxed));
        if let Some(v) = CACHE.with(|c| c.borrow().get(i).cloned().flatten()) {
            return v;
        }
        let process = current();
        let existing = process.values.read().unwrap().get(i).cloned().flatten();
        let v = match existing {
            Some(v) => v,
            None => {
                // Made outside the lock: an initialiser may use other
                // process-locals.
                let made: Value = Arc::new((self.init)());
                let mut values = process.values.write().unwrap();
                if values.len() <= i {
                    values.resize(i + 1, None);
                }
                values[i].get_or_insert(made).clone()
            }
        };
        CACHE.with(|c| {
            let mut c = c.borrow_mut();
            if c.len() <= i {
                c.resize(i + 1, None);
            }
            c[i] = Some(v.clone());
        });
        v
    }

    /// Runs `f` with this process's value.
    pub fn with<R>(&'static self, f: impl FnOnce(&T) -> R) -> R {
        let v = self.value();
        f(v.downcast_ref::<T>().expect("process-local type"))
    }
}

/// Declares process-local statics, like `thread_local!`.
#[macro_export]
macro_rules! process_local {
    () => {};
    ($(#[$attr:meta])* $vis:vis static $name:ident: $t:ty = const { $init:expr }; $($rest:tt)*) => {
        $(#[$attr])* $vis static $name: $crate::process::ProcessLocal<$t> =
            $crate::process::ProcessLocal::new(|| $init);
        $crate::process_local!($($rest)*);
    };
    ($(#[$attr:meta])* $vis:vis static $name:ident: $t:ty = $init:expr; $($rest:tt)*) => {
        $(#[$attr])* $vis static $name: $crate::process::ProcessLocal<$t> =
            $crate::process::ProcessLocal::new(|| $init);
        $crate::process_local!($($rest)*);
    };
}

/// A thread-safe `std::cell::Cell`.
#[derive(Default)]
pub struct Cell<T>(Mutex<T>);

impl<T: Copy> Cell<T> {
    pub const fn new(v: T) -> Self {
        Cell(Mutex::new(v))
    }
    pub fn get(&self) -> T {
        *self.0.lock().unwrap()
    }
    pub fn set(&self, v: T) {
        *self.0.lock().unwrap() = v;
    }
    pub fn replace(&self, v: T) -> T {
        std::mem::replace(&mut *self.0.lock().unwrap(), v)
    }
}

impl<T: Copy + Default> Cell<T> {
    pub fn take(&self) -> T {
        self.replace(T::default())
    }
}

/// A thread-safe `std::cell::RefCell`: `borrow` and `borrow_mut` take a
/// read or write lock.
#[derive(Default)]
pub struct RefCell<T>(RwLock<T>);

impl<T> RefCell<T> {
    pub const fn new(v: T) -> Self {
        RefCell(RwLock::new(v))
    }
    pub fn borrow(&self) -> RwLockReadGuard<'_, T> {
        self.0.read().unwrap()
    }
    pub fn borrow_mut(&self) -> RwLockWriteGuard<'_, T> {
        self.0.write().unwrap()
    }
    pub fn replace(&self, v: T) -> T {
        std::mem::replace(&mut *self.borrow_mut(), v)
    }
    pub fn take(&self) -> T
    where
        T: Default,
    {
        self.replace(T::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::process_local! {
        static COUNT: Cell<u32> = const { Cell::new(0) };
    }

    #[test]
    fn threads_share_their_process() {
        let p = enter_new();
        COUNT.with(|c| c.set(5));
        std::thread::spawn(move || {
            enter(p);
            COUNT.with(|c| c.set(c.get() + 1));
        })
        .join()
        .unwrap();
        assert_eq!(COUNT.with(|c| c.get()), 6);
        // Another app starts from scratch.
        std::thread::spawn(|| assert_eq!(COUNT.with(|c| c.get()), 0))
            .join()
            .unwrap();
    }
}
