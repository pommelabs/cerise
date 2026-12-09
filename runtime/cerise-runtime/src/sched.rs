//! How an app's threads take turns, and the clock they read.
//!
//! By default an app's threads run in parallel on their host threads and
//! read the host's clock, as on a device. How far one thread gets while
//! another does something then depends on the host's load, so a scripted
//! run (a tap after frame N) can end differently each time.
//!
//! A front end can make a run deterministic instead ([`start`]). Then one
//! app thread runs at a time and holds the turn until it has run its
//! quantum of instructions ([`tick`]), waits ([`Condvar`], [`sleep`]) or
//! ends. Turns pass round-robin in the order the threads were made, and
//! the clock is virtual: it advances by a fixed time per instruction run,
//! and when every thread is waiting it jumps to the earliest deadline. The
//! same app with the same input then makes the same calls in the same
//! order every time, on any host. Dates start at a fixed time
//! ([`Config::epoch`]), `arc4random` at a fixed seed, and the software
//! rasteriser's GPU work costs virtual time ([`gpu`]).
//!
//! Work outside the app can't be made to wait its turn: network replies
//! and web pages arrive when they arrive. While such work is pending
//! ([`external`], or a web view is loading), the clock is kept from
//! running ahead of the host's, so timeouts mean what they say.
//!
//! The runtime's own blocking goes through this module: [`Condvar`] in
//! place of `std::sync::Condvar`, [`sleep`] in place of
//! `std::thread::sleep`, and [`now`] in place of `Instant::now`. In
//! parallel mode they are the standard library's. Never hold a lock
//! across a call into app code: the thread may lose its turn there.
//!
//! With `CERISE_SCHED_TRACE` set, each turn is logged to standard error,
//! to find where two runs part.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, UNIX_EPOCH};

/// How a deterministic run advances.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    /// Instructions a thread runs before the next runnable thread gets the
    /// turn.
    pub quantum: u64,
    /// Virtual time one instruction takes, in picoseconds.
    pub picos_per_instruction: u64,
    /// Virtual time the GPU takes to shade one fragment in the software
    /// rasteriser, in picoseconds.
    pub picos_per_fragment: u64,
    /// The wall-clock time the run starts at, since the Unix epoch. None:
    /// midnight UTC today on the host's clock, so runs on the same day see
    /// the same dates (and round them the same way).
    pub epoch: Option<Duration>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            quantum: 1 << 18,
            picos_per_instruction: 1000,
            picos_per_fragment: 50_000,
            epoch: None,
        }
    }
}

/// A thread's place in the rotation.
#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    /// Ready to run when its turn comes.
    Runnable,
    /// Waiting on the condition variable at `key` (0: none) until
    /// notified or `until` (virtual nanoseconds; none: forever).
    Waiting { key: usize, until: Option<u64> },
    /// Blocked outside the app ([`external`]); runnable once it returns.
    External,
    /// Ended.
    Done,
}

const NOBODY: usize = usize::MAX;

/// With `CERISE_SCHED_TRACE` set, logs each turn to standard error, to
/// find where two runs part.
fn trace(args: std::fmt::Arguments) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ON.get_or_init(|| std::env::var_os("CERISE_SCHED_TRACE").is_some()) {
        eprintln!("sched: {args}");
    }
}

struct Slot {
    state: State,
    /// Woken when this thread gets the turn.
    turn: Arc<std::sync::Condvar>,
}

struct Inner {
    slots: Vec<Slot>,
    /// Who holds the turn, or [`NOBODY`] while every thread waits.
    turn: usize,
    /// Instructions the thread holding the turn has run since it got it.
    used: u64,
}

/// One deterministic run's scheduler.
pub struct Scheduler {
    config: Config,
    inner: Mutex<Inner>,
    /// Signalled when work outside the app finishes, or a thread outside
    /// the rotation notifies one in it, while nobody holds the turn.
    idle: std::sync::Condvar,
    /// The virtual clock: nanoseconds since [`start`].
    nanos: AtomicU64,
    /// Sub-nanosecond remainder of instruction time, in picoseconds.
    picos: AtomicU64,
    /// The host instant the virtual clock starts at, and the wall-clock
    /// time then.
    base: Instant,
    wall_base: Duration,
    /// Set when the app ends: every wait returns and turns stop.
    over: AtomicBool,
    /// The state of [`random`]'s generator.
    seed: AtomicU64,
}

crate::process_local! {
    static SCHEDULER: crate::process::RefCell<Option<Arc<Scheduler>>> = crate::process::RefCell::new(None);
}

thread_local! {
    /// This host thread's scheduler and slot, if it is in a rotation.
    static SLOT: std::cell::RefCell<Option<(Arc<Scheduler>, usize)>> = const { std::cell::RefCell::new(None) };
}

/// Makes the current process deterministic, with the calling thread (the
/// app's main thread) holding the first turn. Call it before the app runs
/// anything, right after entering the process.
pub fn start(config: Config) -> Arc<Scheduler> {
    let s = Arc::new(Scheduler {
        config,
        inner: Mutex::new(Inner {
            slots: vec![Slot {
                state: State::Runnable,
                turn: Arc::new(std::sync::Condvar::new()),
            }],
            turn: 0,
            used: 0,
        }),
        idle: std::sync::Condvar::new(),
        nanos: AtomicU64::new(0),
        picos: AtomicU64::new(0),
        base: Instant::now(),
        wall_base: config.epoch.unwrap_or_else(|| {
            let host = crate::host::current()
                .platform()
                .now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default();
            Duration::from_secs(host.as_secs() / 86_400 * 86_400)
        }),
        over: AtomicBool::new(false),
        seed: AtomicU64::new(0x9e37_79b9_7f4a_7c15),
    });
    SCHEDULER.with(|c| *c.borrow_mut() = Some(s.clone()));
    SLOT.with(|c| *c.borrow_mut() = Some((s.clone(), 0)));
    s
}

/// The current process's scheduler, if it is deterministic and running.
fn scheduler() -> Option<Arc<Scheduler>> {
    SCHEDULER
        .with(|c| c.borrow().clone())
        .filter(|s| !s.over.load(Ordering::Relaxed))
}

/// The calling thread's scheduler and slot, if it takes turns.
fn mine() -> Option<(Arc<Scheduler>, usize)> {
    SLOT.with(|c| c.borrow().clone())
        .filter(|(s, _)| !s.over.load(Ordering::Relaxed))
}

/// Whether the current process runs deterministically.
pub fn deterministic() -> bool {
    scheduler().is_some()
}

/// Ends turn-taking for the current process, as the app ends: waiting
/// threads wake and every later wait is the standard library's.
pub fn stop() {
    let Some(s) = SCHEDULER.with(|c| c.borrow().clone()) else {
        return;
    };
    s.over.store(true, Ordering::SeqCst);
    let inner = s.inner.lock().unwrap();
    for slot in &inner.slots {
        slot.turn.notify_all();
    }
    s.idle.notify_all();
}

/// The monotonic clock: the host's, or the virtual one.
pub fn now() -> Instant {
    match SCHEDULER.with(|c| c.borrow().clone()) {
        Some(s) => s.base + Duration::from_nanos(s.nanos.load(Ordering::SeqCst)),
        None => Instant::now(),
    }
}

/// In a deterministic run, the virtual time since it started.
pub fn elapsed() -> Option<Duration> {
    SCHEDULER
        .with(|c| c.borrow().clone())
        .map(|s| Duration::from_nanos(s.nanos.load(Ordering::SeqCst)))
}

/// In a deterministic run, the wall clock since the Unix epoch: the
/// host's time when the run started, plus virtual time since.
pub(crate) fn virtual_since_epoch() -> Option<Duration> {
    SCHEDULER
        .with(|c| c.borrow().clone())
        .map(|s| s.wall_base + Duration::from_nanos(s.nanos.load(Ordering::SeqCst)))
}

/// In a deterministic run, the next value of a pseudo-random sequence
/// that starts the same every run (xorshift64*). Not cryptographic.
pub(crate) fn random() -> Option<u64> {
    let s = SCHEDULER.with(|c| c.borrow().clone())?;
    let mut x = s.seed.load(Ordering::Relaxed);
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    s.seed.store(x, Ordering::Relaxed);
    Some(x.wrapping_mul(0x2545_f491_4f6c_dd1d))
}

/// Counts `instructions` the calling thread has run. Once it has run its
/// quantum, the turn passes to the next runnable thread, and this returns
/// when the turn comes back. The front end calls it from its CPU loop.
pub fn tick(instructions: u64) {
    let Some((s, me)) = mine() else {
        return;
    };
    s.advance(instructions);
    let mut inner = s.inner.lock().unwrap();
    inner.used += instructions;
    if inner.used < s.config.quantum {
        return;
    }
    inner.used = 0;
    if inner.slots.len() == 1 {
        return;
    }
    s.pass(&mut inner, me);
    s.wait_turn(inner, me);
}

/// Sleeps for `d`: on the host's clock, or as a wait in the rotation.
#[track_caller]
pub fn sleep(d: Duration) {
    match mine() {
        Some((s, me)) => {
            let until = s.nanos.load(Ordering::SeqCst) + d.as_nanos() as u64;
            s.block(
                me,
                State::Waiting {
                    key: 0,
                    until: Some(until),
                },
                |_| {},
            );
        }
        None => precise_sleep(d),
    }
}

/// Sleeps for `d` on the host's clock, woken on time even where the host
/// stretches short sleeps (see host::precise).
fn precise_sleep(d: Duration) {
    let until = Instant::now() + d;
    let me = std::thread::current();
    crate::host::precise::wake_at(until, Box::new(move || me.unpark()));
    loop {
        let now = Instant::now();
        if now >= until {
            return;
        }
        std::thread::park_timeout(until - now);
    }
}

/// In a deterministic run, waits the virtual time a GPU takes to shade
/// `fragments` fragments. In parallel mode the real time spent shading is
/// the wait.
pub fn gpu(fragments: u64) {
    if let Some((s, _)) = mine() {
        let picos = fragments.saturating_mul(s.config.picos_per_fragment);
        if picos > 0 {
            sleep(Duration::from_nanos(picos / 1000));
        }
    }
}

/// Runs `work`, which blocks on something outside the app (the network, a
/// host thread), without holding the turn. The thread rejoins the rotation
/// when `work` returns.
pub fn external<R>(work: impl FnOnce() -> R) -> R {
    let Some((s, me)) = mine() else {
        return work();
    };
    {
        let mut inner = s.inner.lock().unwrap();
        inner.slots[me].state = State::External;
        s.pass(&mut inner, me);
    }
    let r = work();
    let mut inner = s.inner.lock().unwrap();
    if inner.slots[me].state == State::External {
        inner.slots[me].state = State::Runnable;
    }
    s.idle.notify_all();
    s.wait_turn(inner, me);
    r
}

/// A place in the rotation for a thread about to start, taken by the
/// thread starting it so the order is the program's, not the host's.
pub struct Ticket {
    slot: Option<(Arc<Scheduler>, usize)>,
}

/// Reserves a place for a new thread. Its host thread must call
/// [`Ticket::enter`] first thing (or drop the ticket if it never starts).
pub fn reserve() -> Ticket {
    let slot = scheduler().map(|s| {
        let mut inner = s.inner.lock().unwrap();
        inner.slots.push(Slot {
            state: State::Runnable,
            turn: Arc::new(std::sync::Condvar::new()),
        });
        let i = inner.slots.len() - 1;
        trace(format_args!("new {i} by {:?}", mine().map(|m| m.1)));
        drop(inner);
        (s, i)
    });
    Ticket { slot }
}

impl Ticket {
    /// A ticket for a thread that doesn't take turns.
    pub fn none() -> Ticket {
        Ticket { slot: None }
    }

    /// Joins the rotation on the calling host thread and waits for its
    /// first turn. The thread leaves when the returned guard drops.
    pub fn enter(mut self) -> Running {
        let slot = self.slot.take();
        if let Some((s, me)) = &slot {
            // Wait first: touching a thread-local can allocate, and the
            // host's allocator should see the threads in turn order too.
            let inner = s.inner.lock().unwrap();
            s.wait_turn(inner, *me);
            SLOT.with(|c| *c.borrow_mut() = Some((s.clone(), *me)));
        }
        Running { slot }
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        if let Some((s, me)) = self.slot.take() {
            s.finish(me);
        }
    }
}

/// A thread's place in the rotation, given up when it drops.
pub struct Running {
    slot: Option<(Arc<Scheduler>, usize)>,
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some((s, me)) = self.slot.take() {
            SLOT.with(|c| c.borrow_mut().take());
            s.finish(me);
        }
    }
}

impl Scheduler {
    fn advance(&self, instructions: u64) {
        let picos =
            self.picos.load(Ordering::Relaxed) + instructions * self.config.picos_per_instruction;
        self.picos.store(picos % 1000, Ordering::Relaxed);
        self.nanos.fetch_add(picos / 1000, Ordering::SeqCst);
    }

    fn finish(&self, me: usize) {
        let mut inner = self.inner.lock().unwrap();
        trace(format_args!("done {me}"));
        inner.slots[me].state = State::Done;
        if inner.turn == me {
            self.pass(&mut inner, me);
        }
    }

    /// Gives the turn to the next runnable thread after `from`, `from`
    /// itself last. With none, nobody holds it, and whoever waits next
    /// moves the clock on ([`Scheduler::idle_step`]).
    fn pass(&self, inner: &mut Inner, from: usize) {
        let n = inner.slots.len();
        inner.used = 0;
        let now = self.nanos.load(Ordering::SeqCst);
        for s in inner.slots.iter_mut() {
            if let State::Waiting { until: Some(u), .. } = s.state {
                if u <= now {
                    s.state = State::Runnable;
                }
            }
        }
        let next = (1..=n)
            .map(|k| (from + k) % n)
            .find(|&i| inner.slots[i].state == State::Runnable);
        match next {
            Some(i) => {
                trace(format_args!("{} -> {} at {}", from, i, now));
                inner.turn = i;
                inner.slots[i].turn.notify_one();
            }
            None => {
                inner.turn = NOBODY;
                // Any waiting thread can move the clock on.
                for s in &inner.slots {
                    s.turn.notify_one();
                }
                self.idle.notify_all();
            }
        }
    }

    /// Waits until `me` holds the turn. While nobody does, moves the clock
    /// to the earliest deadline and wakes who it was for.
    fn wait_turn(&self, mut inner: MutexGuard<'_, Inner>, me: usize) {
        loop {
            if self.over.load(Ordering::SeqCst) {
                return;
            }
            if inner.turn == me {
                inner.slots[me].state = State::Runnable;
                return;
            }
            if inner.turn == NOBODY {
                if let Some(wait) = self.idle_step(&mut inner) {
                    inner = self.idle.wait_timeout(inner, wait).unwrap().0;
                }
                continue;
            }
            let cv = inner.slots[me].turn.clone();
            inner = cv.wait(inner).unwrap();
        }
    }

    /// With every thread waiting: moves the clock to the earliest
    /// deadline, makes the threads due runnable and gives the turn to the
    /// first of them. Returns how long to wait on the
    /// host instead when the clock has to keep pace with outside work, or
    /// nothing is due at all.
    fn idle_step(&self, inner: &mut Inner) -> Option<Duration> {
        let now = self.nanos.load(Ordering::SeqCst);
        let earliest = inner
            .slots
            .iter()
            .filter_map(|s| match s.state {
                State::Waiting { until, .. } => until,
                _ => None,
            })
            .min();
        let outside =
            inner.slots.iter().any(|s| s.state == State::External) || crate::webkit::busy();
        let Some(at) = earliest else {
            // Nothing will ever be due by itself: only outside work (or a
            // thread outside the rotation) can wake anyone.
            return Some(Duration::from_millis(10));
        };
        let at = at.max(now);
        if outside {
            // Keep the virtual clock from running ahead of the host's.
            let host = self.base.elapsed().as_nanos() as u64;
            if host < at {
                return Some(Duration::from_nanos(at - host).min(Duration::from_millis(10)));
            }
        }
        self.nanos.store(at, Ordering::SeqCst);
        self.picos.store(0, Ordering::Relaxed);
        // From the first slot, so the choice doesn't depend on which
        // waiter got here first.
        let last = inner.slots.len() - 1;
        self.pass(inner, last);
        None
    }

    /// Leaves the turn in `state`, runs `release` (dropping a lock the
    /// waiter held) and waits for the turn again.
    #[track_caller]
    fn block(&self, me: usize, state: State, release: impl FnOnce(&mut Inner)) {
        let mut inner = self.inner.lock().unwrap();
        trace(format_args!(
            "{me} waits {state:?} at {}",
            std::panic::Location::caller()
        ));
        inner.slots[me].state = state;
        release(&mut inner);
        self.pass(&mut inner, me);
        self.wait_turn(inner, me);
    }

    /// Makes the threads waiting on `key` runnable.
    fn notify(&self, key: usize) {
        let mut inner = self.inner.lock().unwrap();
        let mut any = false;
        for s in inner.slots.iter_mut() {
            if let State::Waiting { key: k, .. } = s.state {
                if k == key {
                    trace(format_args!("notify {key:#x}"));
                    s.state = State::Runnable;
                    any = true;
                }
            }
        }
        if any && inner.turn == NOBODY {
            self.idle.notify_all();
        }
    }
}

/// A condition variable whose waits take turns in a deterministic run. In
/// a deterministic run a wait may return before it is notified, as
/// condition variables may: callers check their condition in a loop.
#[derive(Default)]
pub struct Condvar(std::sync::Condvar);

impl Condvar {
    pub const fn new() -> Self {
        Condvar(std::sync::Condvar::new())
    }

    fn key(&self) -> usize {
        self as *const Self as usize
    }

    /// Releases `guard` (a guard of `lock`), waits until notified, and
    /// takes the lock again.
    #[track_caller]
    pub fn wait<'a, T>(&self, lock: &'a Mutex<T>, guard: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
        match mine() {
            Some((s, me)) => {
                let state = State::Waiting {
                    key: self.key(),
                    until: None,
                };
                // Registered before the lock is released, so a notify from
                // outside the rotation in between isn't lost.
                s.block(me, state, |_| drop(guard));
                lock.lock().unwrap_or_else(|e| e.into_inner())
            }
            None => self.0.wait(guard).unwrap_or_else(|e| e.into_inner()),
        }
    }

    /// [`Condvar::wait`], for at most `timeout`. Whether it timed out is
    /// for the caller to tell from its condition and the clock.
    #[track_caller]
    pub fn wait_timeout<'a, T>(
        &self,
        lock: &'a Mutex<T>,
        guard: MutexGuard<'a, T>,
        timeout: Duration,
    ) -> MutexGuard<'a, T> {
        match mine() {
            Some((s, me)) => {
                let until = s.nanos.load(Ordering::SeqCst)
                    + u64::try_from(timeout.as_nanos()).unwrap_or(u64::MAX / 2);
                let state = State::Waiting {
                    key: self.key(),
                    until: Some(until),
                };
                s.block(me, state, |_| drop(guard));
                lock.lock().unwrap_or_else(|e| e.into_inner())
            }
            None => {
                self.0
                    .wait_timeout(guard, timeout)
                    .unwrap_or_else(|e| e.into_inner())
                    .0
            }
        }
    }

    pub fn notify_one(&self) {
        // In a deterministic run every waiter rechecks; only one of them
        // finds what it waited for.
        match scheduler() {
            Some(s) => s.notify(self.key()),
            None => self.0.notify_one(),
        }
    }

    pub fn notify_all(&self) {
        match scheduler() {
            Some(s) => s.notify(self.key()),
            None => self.0.notify_all(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two threads appending to a shared log in a deterministic run make
    /// the same log every time.
    fn interleaving() -> Vec<u32> {
        let process = crate::process::enter_new();
        let s = start(Config {
            quantum: 10,
            ..Config::default()
        });
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut handles = Vec::new();
        for t in 1..=2u32 {
            let ticket = reserve();
            let (log, process) = (log.clone(), process.clone());
            handles.push(std::thread::spawn(move || {
                crate::process::enter(process);
                let _running = ticket.enter();
                for i in 0..20 {
                    log.lock().unwrap().push(t * 100 + i);
                    tick(3);
                }
            }));
        }
        for i in 0..20 {
            log.lock().unwrap().push(i);
            tick(4);
        }
        // Let the others finish: a wait with a deadline.
        while log.lock().unwrap().len() < 60 {
            sleep(Duration::from_millis(1));
        }
        assert!(now() >= s.base);
        stop();
        for h in handles {
            h.join().unwrap();
        }
        let v = log.lock().unwrap().clone();
        v
    }

    #[test]
    fn deterministic_runs_interleave_the_same_way() {
        let first = interleaving();
        for _ in 0..5 {
            assert_eq!(interleaving(), first);
        }
        // And they did interleave.
        assert_ne!(first[..20], (0..20).collect::<Vec<_>>()[..]);
    }

    #[test]
    fn waits_jump_the_clock() {
        crate::process::enter_new();
        start(Config::default());
        let t0 = now();
        let host = Instant::now();
        sleep(Duration::from_secs(10));
        assert_eq!(now() - t0, Duration::from_secs(10));
        assert!(host.elapsed() < Duration::from_secs(1));
        stop();
    }

    #[test]
    fn notified_waiters_run() {
        let process = crate::process::enter_new();
        start(Config::default());
        let pair = Arc::new((Mutex::new(false), Condvar::new()));
        let ticket = reserve();
        let (p, process2) = (pair.clone(), process.clone());
        let h = std::thread::spawn(move || {
            crate::process::enter(process2);
            let _r = ticket.enter();
            let (lock, cv) = &*p;
            let mut g = lock.lock().unwrap();
            while !*g {
                g = cv.wait(lock, g);
            }
        });
        // The other thread waits forever until this one notifies.
        tick(1 << 20);
        let (lock, cv) = &*pair;
        *lock.lock().unwrap() = true;
        cv.notify_all();
        tick(1 << 20);
        stop();
        h.join().unwrap();
    }
}
