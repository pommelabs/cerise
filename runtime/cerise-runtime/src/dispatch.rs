//! Grand Central Dispatch on real threads.
//!
//! Queues hold work items (blocks or function and context pairs). The main
//! queue is drained by the main thread's run loop ([`drain_main`]). Other
//! queues are drained by a pool of worker threads, which are app threads
//! the front end starts: a serial queue runs one item at a time, in order;
//! a concurrent queue runs as many at once as there are workers, and a
//! barrier item runs alone. `dispatch_after` uses a timer thread, groups
//! and semaphores are host counters with condition variables.
//!
//! Dispatch objects are Objective-C objects (`OS_dispatch_queue` and so
//! on), as on iOS, so ARC can retain and release them.

use crate::sched::Condvar;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cerise_abi::{HostFn, Machine, Result, Trap};

use crate::libsystem::process::{nanos_to_ticks, ticks_to_nanos, uptime_ticks};
use crate::objc::{self, Class, Id};
use crate::process::{self, ThreadStart, ThreadWork};
use crate::{blocks, mem};

const TIME_NOW: u64 = 0;
const TIME_FOREVER: u64 = !0;
/// `dispatch_time_t` has three clocks. Uptime is `mach_absolute_time`
/// ticks. With the top bit set it's the continuous clock (which counts
/// while the device sleeps; here, the same as uptime). With the top two
/// bits set it's the wall clock: nanoseconds since 1970, negated.
const TIME_MONOTONIC: u64 = 1 << 63;

fn is_wall(t: u64) -> bool {
    t >> 62 == 3
}

/// Runtime code to run on a queue.
pub(crate) type HostJob = Box<dyn FnOnce(&mut dyn Machine) -> Result<()> + Send>;

/// One unit of work.
enum Work {
    /// A heap block, released after it runs.
    Block(u64),
    /// `f(context)`.
    Function(u64, u64),
    /// Runtime code (taken when it runs).
    Host(Mutex<Option<HostJob>>),
    /// A Swift concurrency job (`dispatch_async_swift_job`).
    SwiftJob(u64),
}

impl Work {
    fn run(&self, m: &mut dyn Machine) -> Result<()> {
        match *self {
            Work::Block(b) => {
                if !cancelled(b) {
                    // SAFETY: a block's invoke pointer is its third word.
                    let invoke: u64 = unsafe { mem::read(b + 16) };
                    m.call(invoke, &[b], &[])?;
                }
                Ok(())
            }
            Work::Function(f, ctx) => m.call(f, &[ctx], &[]),
            Work::SwiftJob(job) => {
                // A job's metadata is dispatch-compatible class metadata:
                // after the kind word, an opaque word and three Objective-C
                // words come the vtable's type (+40) and invoke (+48).
                // SAFETY: the concurrency runtime passes a live job.
                let invoke: u64 = unsafe { mem::read(mem::read::<u64>(job) + 48) };
                m.call(invoke, &[job, 0, 0], &[])
            }
            Work::Host(ref job) => match job.lock().unwrap().take() {
                Some(job) => job(m),
                None => Ok(()),
            },
        }
    }

    fn finish(self, m: &mut dyn Machine) -> Result<()> {
        if let Work::Block(b) = self {
            blocks::release(m, b)?;
        }
        Ok(())
    }
}

/// A queued item: the work, whether it's a barrier, and what to tell when
/// it's done.
struct Item {
    work: Work,
    barrier: bool,
    group: Option<Arc<Group>>,
    done: Option<Arc<Done>>,
}

#[derive(Default)]
struct Done {
    flag: Mutex<bool>,
    cv: Condvar,
}

impl Done {
    fn signal(&self) {
        *self.flag.lock().unwrap() = true;
        self.cv.notify_all();
    }

    /// Waits until signalled. Fails if the app ends meanwhile.
    fn wait(&self) -> Result<()> {
        let mut f = self.flag.lock().unwrap();
        while !*f {
            if process::ending() {
                return Err(Trap::Exit(0));
            }
            f = self
                .cv
                .wait_timeout(&self.flag, f, Duration::from_millis(50));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Main,
    Serial,
    Concurrent,
}

#[derive(Default)]
struct State {
    items: VecDeque<Item>,
    running: usize,
    /// A serial queue has a drain scheduled or running.
    scheduled: bool,
    barrier_running: bool,
}

struct Queue {
    id: Id,
    kind: Kind,
    label: u64,
    state: Mutex<State>,
    specific: Mutex<HashMap<u64, u64>>,
    target: Mutex<Option<Id>>,
}

struct Group {
    count: Mutex<i64>,
    zero: Condvar,
    notify: Mutex<Vec<(Id, Work)>>,
}

struct Semaphore {
    value: Mutex<i64>,
    cv: Condvar,
}

#[derive(Default)]
struct Pool {
    tasks: VecDeque<Arc<Queue>>,
    idle: usize,
    threads: usize,
}

#[derive(Default)]
struct Registry {
    queues: HashMap<Id, Arc<Queue>>,
    groups: HashMap<Id, Arc<Group>>,
    semaphores: HashMap<Id, Arc<Semaphore>>,
    sources: HashMap<Id, Arc<Mutex<Source>>>,
    globals: HashMap<u64, Id>,
    cancelled: std::collections::HashSet<u64>,
}

#[derive(Clone, Copy)]
struct Classes {
    queue: Class,
    group: Class,
    semaphore: Class,
    source: Class,
    main: Id,
    concurrent_attr: u64,
    /// `DISPATCH_SOURCE_TYPE_TIMER`.
    timer_type: u64,
}

crate::process_local! {
    static REGISTRY: crate::process::RefCell<Registry> = crate::process::RefCell::new(Registry::default());
    static POOL: (Mutex<Pool>, Condvar) = (Mutex::new(Pool::default()), Condvar::new());
    static TIMERS: (Mutex<BinaryHeap<Timer>>, Condvar, Mutex<bool>) = (Mutex::new(BinaryHeap::new()), Condvar::new(), Mutex::new(false));
    static CLASSES: crate::process::Cell<Option<Classes>> = const { crate::process::Cell::new(None) };
}

thread_local! {
    /// The queues whose items this thread is running, innermost last.
    static CURRENT: std::cell::RefCell<Vec<Id>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn classes() -> Classes {
    CLASSES.with(|c| c.get()).expect("dispatch is set up")
}

fn queue(id: Id) -> Result<Arc<Queue>> {
    REGISTRY
        .with(|r| r.borrow().queues.get(&id).cloned())
        .ok_or_else(|| Trap::Crash(format!("{id:#x} is not a dispatch queue")))
}

fn cancelled(block: u64) -> bool {
    REGISTRY.with(|r| r.borrow().cancelled.contains(&block))
}

fn new_queue(cls: Class, kind: Kind, label: u64) -> Id {
    let id = objc::create_instance(cls);
    register_queue(id, kind, label);
    id
}

fn register_queue(id: Id, kind: Kind, label: u64) {
    let q = Arc::new(Queue {
        id,
        kind,
        label,
        state: Mutex::new(State::default()),
        specific: Mutex::new(HashMap::new()),
        target: Mutex::new(None),
    });
    REGISTRY.with(|r| r.borrow_mut().queues.insert(id, q));
}

/// Runs one item on this thread, as `queue` would.
fn run_item(m: &mut dyn Machine, q: &Queue, item: Item) -> Result<()> {
    CURRENT.with(|c| c.borrow_mut().push(q.id));
    let token = objc::pool_push();
    let result = item.work.run(m);
    let popped = objc::pool_pop(m, token);
    CURRENT.with(|c| c.borrow_mut().pop());
    item.work.finish(m)?;
    if let Some(done) = item.done {
        done.signal();
    }
    if let Some(g) = item.group {
        group_leave(m, &g)?;
    }
    result.and(popped)
}

/// Runs `job` on queue `q` (asynchronously, as `dispatch_async`).
pub(crate) fn async_host(q: Id, job: HostJob) -> Result<()> {
    enqueue(&queue(q)?, item(Work::Host(Mutex::new(Some(job)))));
    Ok(())
}

/// A new dispatch queue for runtime use (retain count one).
pub(crate) fn create_queue(serial: bool, label: &str) -> Id {
    let kind = if serial {
        Kind::Serial
    } else {
        Kind::Concurrent
    };
    new_queue(classes().queue, kind, mem::leak_cstr(label))
}

/// The main queue.
pub(crate) fn main_queue() -> Id {
    classes().main
}

fn enqueue(q: &Arc<Queue>, item: Item) {
    let schedule = {
        let mut s = q.state.lock().unwrap();
        s.items.push_back(item);
        match q.kind {
            Kind::Main => false,
            Kind::Serial => !std::mem::replace(&mut s.scheduled, true),
            Kind::Concurrent => true,
        }
    };
    // Woken only once the queue's lock is released: the main run loop
    // checks this queue while holding its own lock, so waking it (which
    // takes that lock) with the queue's lock held could deadlock.
    if q.kind == Kind::Main {
        crate::foundation::runloop::wake_main();
    }
    if schedule {
        submit(q.clone());
    }
}

/// Runs the main queue's items that are waiting now. The main thread's
/// run loop calls this each turn.
pub fn drain_main(m: &mut dyn Machine) -> Result<()> {
    let Some(c) = CLASSES.with(|c| c.get()) else {
        return Ok(());
    };
    let q = queue(c.main)?;
    let pending: Vec<Item> = q.state.lock().unwrap().items.drain(..).collect();
    for item in pending {
        run_item(m, &q, item)?;
    }
    Ok(())
}

/// Whether the main queue has work waiting.
pub(crate) fn main_pending() -> bool {
    CLASSES
        .with(|c| c.get())
        .and_then(|c| queue(c.main).ok())
        .is_some_and(|q| !q.state.lock().unwrap().items.is_empty())
}

/// Drains a serial queue, or runs one item of a concurrent one.
fn drain(m: &mut dyn Machine, q: &Arc<Queue>) -> Result<()> {
    match q.kind {
        Kind::Main => Ok(()),
        Kind::Serial => loop {
            let item = {
                let mut s = q.state.lock().unwrap();
                match s.items.pop_front() {
                    Some(i) => i,
                    None => {
                        s.scheduled = false;
                        return Ok(());
                    }
                }
            };
            run_item(m, q, item)?;
        },
        Kind::Concurrent => {
            let item = {
                let mut s = q.state.lock().unwrap();
                if s.barrier_running {
                    return Ok(());
                }
                match s.items.front() {
                    None => return Ok(()),
                    Some(i) if i.barrier && s.running > 0 => return Ok(()),
                    Some(_) => {}
                }
                let item = s.items.pop_front().unwrap();
                s.running += 1;
                s.barrier_running = item.barrier;
                item
            };
            let barrier = item.barrier;
            let result = run_item(m, q, item);
            let more = {
                let mut s = q.state.lock().unwrap();
                s.running -= 1;
                if barrier {
                    s.barrier_running = false;
                }
                s.items.len()
            };
            // Items held back by the barrier (or this one) can start now.
            for _ in 0..more.min(if barrier { 64 } else { 1 }) {
                submit(q.clone());
            }
            result
        }
    }
}

/// Asks the worker pool to drain `q`, starting a worker if none is idle.
fn submit(q: Arc<Queue>) {
    let start = POOL.with(|(pool, cv)| {
        let mut p = pool.lock().unwrap();
        p.tasks.push_back(q);
        cv.notify_one();
        let start = p.idle == 0 && p.threads < 64;
        if start {
            p.threads += 1;
        }
        start
    });
    if start {
        let started = process::spawn(ThreadStart {
            started: Box::new(crate::libsystem::thread::mark_secondary),
            work: ThreadWork::Host(Box::new(worker)),
        });
        if !started {
            POOL.with(|(pool, _)| pool.lock().unwrap().threads -= 1);
        }
    }
}

/// A worker thread: drains queues until it has been idle for a while.
fn worker(m: &mut dyn Machine) -> Result<()> {
    loop {
        let task = POOL.with(|(pool, cv)| {
            let mut p = pool.lock().unwrap();
            let deadline = crate::sched::now() + Duration::from_secs(5);
            loop {
                if let Some(t) = p.tasks.pop_front() {
                    return Some(t);
                }
                let now = crate::sched::now();
                if process::ending() || now >= deadline {
                    p.threads -= 1;
                    return None;
                }
                p.idle += 1;
                p = cv.wait_timeout(pool, p, (deadline - now).min(Duration::from_millis(100)));
                p.idle -= 1;
            }
        });
        match task {
            Some(q) => drain(m, &q)?,
            None => return Ok(()),
        }
    }
}

// ---- Timers ----------------------------------------------------------------

struct Timer {
    at: Instant,
    queue: Id,
    work: Work,
}

impl PartialEq for Timer {
    fn eq(&self, other: &Self) -> bool {
        self.at == other.at
    }
}
impl Eq for Timer {}
impl PartialOrd for Timer {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Timer {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Earliest first in the max-heap.
        other.at.cmp(&self.at)
    }
}

// Work holds plain addresses; it moves between threads with the app.
unsafe impl Send for Work {}

fn add_timer(at: Instant, queue: Id, work: Work) {
    let start = TIMERS.with(|(heap, cv, running)| {
        heap.lock().unwrap().push(Timer { at, queue, work });
        cv.notify_one();
        !std::mem::replace(&mut *running.lock().unwrap(), true)
    });
    if start {
        // It takes turns with the app's threads, as it starts their work.
        let ticket = crate::sched::reserve();
        crate::host::platform::spawn_entering("dispatch timers", ticket, timer_thread);
    }
}

fn timer_thread() {
    loop {
        let due = TIMERS.with(|(heap, cv, _)| {
            let mut h = heap.lock().unwrap();
            loop {
                if process::ending() {
                    return None;
                }
                let now = crate::sched::now();
                match h.peek() {
                    Some(t) if t.at <= now => return h.pop(),
                    Some(t) => {
                        let wait = (t.at - now).min(Duration::from_millis(100));
                        h = cv.wait_timeout(heap, h, wait);
                    }
                    None => h = cv.wait_timeout(heap, h, Duration::from_millis(100)),
                }
            }
        });
        let Some(t) = due else { return };
        if let Ok(q) = queue(t.queue) {
            enqueue(
                &q,
                Item {
                    work: t.work,
                    barrier: false,
                    group: None,
                    done: None,
                },
            );
        }
    }
}

/// A `dispatch_time_t` as an `Instant`, or None for "forever".
fn deadline(when: u64) -> Option<Instant> {
    match when {
        TIME_FOREVER => None,
        TIME_NOW => Some(crate::sched::now()),
        // The wall clock, negated.
        w if is_wall(w) => {
            let at = Duration::from_nanos(w.wrapping_neg());
            let now = crate::host::platform::since_epoch();
            Some(crate::sched::now() + at.saturating_sub(now))
        }
        // Uptime, in `mach_absolute_time` ticks.
        w => {
            let ticks = (w & !TIME_MONOTONIC).saturating_sub(uptime_ticks());
            Some(crate::sched::now() + Duration::from_nanos(ticks_to_nanos(ticks)))
        }
    }
}

// ---- The C API -------------------------------------------------------------

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn item(work: Work) -> Item {
    Item {
        work,
        barrier: false,
        group: None,
        done: None,
    }
}

fn copied_block(m: &mut dyn Machine, block: u64) -> Result<Work> {
    Ok(Work::Block(blocks::copy(m, block)?))
}

fn dispatch_async(m: &mut dyn Machine) -> Result<()> {
    let (q, b) = (m.x(0), m.x(1));
    let q = queue(q)?;
    let w = copied_block(m, b)?;
    enqueue(&q, item(w));
    Ok(())
}

fn dispatch_async_f(m: &mut dyn Machine) -> Result<()> {
    let (q, ctx, f) = (m.x(0), m.x(1), m.x(2));
    enqueue(&queue(q)?, item(Work::Function(f, ctx)));
    Ok(())
}

/// `dispatch_async_swift_job(queue, job, qos)`, the SPI the concurrency
/// runtime enqueues jobs with: dispatch runs the job through its metadata.
fn dispatch_async_swift_job(m: &mut dyn Machine) -> Result<()> {
    let (q, job) = (m.x(0), m.x(1));
    enqueue(&queue(q)?, item(Work::SwiftJob(job)));
    Ok(())
}

/// `dispatch_assert_queue`: crashes unless the caller runs on `q`.
fn assert_queue(m: &mut dyn Machine) -> Result<()> {
    let q = m.x(0);
    let on_q = CURRENT.with(|c| c.borrow().contains(&q))
        || (q == classes().main && crate::libsystem::thread::is_main());
    if on_q {
        Ok(())
    } else {
        Err(Trap::Crash(format!(
            "BUG IN CLIENT OF LIBDISPATCH: not running on queue {q:#x}"
        )))
    }
}

/// `dispatch_main`: the main thread serves the main queue (and its run
/// loop) until the app exits.
fn dispatch_main(m: &mut dyn Machine) -> Result<()> {
    loop {
        if process::ending() {
            return Err(Trap::Exit(0));
        }
        let next = crate::sched::now() + Duration::from_millis(16);
        crate::foundation::runloop::service_main_until(m, next)?;
    }
}

// ---- Sources ---------------------------------------------------------------
//
// Timer sources, which the concurrency runtime uses for sleeps with a
// tolerance: each firing queues the event handler (a function with the
// source's context, or a block) on the source's queue. Other kinds of
// source are made but never fire.

struct Source {
    queue: Id,
    context: u64,
    handler: u64,
    /// The event handler block, copied, when set with a block.
    block: u64,
    /// The handle a non-timer source was made for.
    handle: u64,
    start: u64,
    interval: u64,
    cancelled: bool,
}

fn source_create(m: &mut dyn Machine) -> Result<()> {
    // Only timer sources fire. Others (file system, read, write, signal
    // and process sources, as VLC watches its Documents folder with) are
    // made but never fire: nothing changes the app's files behind its back
    // here, and there are no signals or other processes.
    let q = m.x(3);
    let q = if q == 0 { get_global_queue_id(0) } else { q };
    let id = objc::create_instance(classes().source);
    let s = Source {
        queue: q,
        context: 0,
        handler: 0,
        block: 0,
        handle: m.x(1),
        start: TIME_FOREVER,
        interval: TIME_FOREVER,
        cancelled: false,
    };
    REGISTRY.with(|r| r.borrow_mut().sources.insert(id, Arc::new(Mutex::new(s))));
    ret(m, id)
}

fn source(id: Id) -> Option<Arc<Mutex<Source>>> {
    REGISTRY.with(|r| r.borrow().sources.get(&id).cloned())
}

fn set_context(m: &mut dyn Machine) -> Result<()> {
    let (obj, ctx) = (m.x(0), m.x(1));
    if let Some(s) = source(obj) {
        s.lock().unwrap().context = ctx;
    }
    Ok(())
}

fn source_set_timer(m: &mut dyn Machine) -> Result<()> {
    let (obj, start, interval) = (m.x(0), m.x(1), m.x(2));
    if let Some(s) = source(obj) {
        let mut s = s.lock().unwrap();
        s.start = start;
        s.interval = interval;
    }
    Ok(())
}

fn source_set_event_handler_f(m: &mut dyn Machine) -> Result<()> {
    let (obj, f) = (m.x(0), m.x(1));
    if let Some(s) = source(obj) {
        s.lock().unwrap().handler = f;
    }
    Ok(())
}

fn source_set_event_handler(m: &mut dyn Machine) -> Result<()> {
    let (obj, b) = (m.x(0), m.x(1));
    let Some(s) = source(obj) else {
        return Ok(());
    };
    let copy = if b == 0 { 0 } else { blocks::copy(m, b)? };
    let old = {
        let mut s = s.lock().unwrap();
        s.handler = 0;
        std::mem::replace(&mut s.block, copy)
    };
    if old != 0 {
        blocks::release(m, old)?;
    }
    Ok(())
}

/// Arms a timer source to fire at `at`, and again every interval after.
fn arm(s: Arc<Mutex<Source>>, at: Instant) {
    let q = s.lock().unwrap().queue;
    let job: HostJob = Box::new(move |m| {
        let (handler, block, context, interval, cancelled) = {
            let s = s.lock().unwrap();
            (s.handler, s.block, s.context, s.interval, s.cancelled)
        };
        if cancelled {
            return Ok(());
        }
        if interval != TIME_FOREVER && interval != 0 {
            arm(
                s.clone(),
                crate::sched::now() + Duration::from_nanos(interval),
            );
        }
        if handler != 0 {
            m.call(handler, &[context], &[])?;
        } else if block != 0 {
            // SAFETY: a block's invoke function is at offset 16.
            let invoke = unsafe { crate::mem::read::<u64>(block + 16) };
            m.call(invoke, &[block], &[])?;
        }
        Ok(())
    });
    add_timer(at, q, Work::Host(Mutex::new(Some(job))));
}

fn activate(m: &mut dyn Machine) -> Result<()> {
    if let Some(s) = source(m.x(0)) {
        let start = s.lock().unwrap().start;
        if let Some(at) = deadline(start) {
            arm(s, at);
        }
    }
    Ok(())
}

fn source_cancel(m: &mut dyn Machine) -> Result<()> {
    if let Some(s) = source(m.x(0)) {
        s.lock().unwrap().cancelled = true;
    }
    Ok(())
}

fn dispatch_barrier_async(m: &mut dyn Machine) -> Result<()> {
    let (q, b) = (m.x(0), m.x(1));
    let q = queue(q)?;
    let w = copied_block(m, b)?;
    enqueue(
        &q,
        Item {
            barrier: true,
            ..item(w)
        },
    );
    Ok(())
}

/// Runs `work` on `q` and waits for it: inline for a concurrent queue, as
/// the queue's next item for a serial one or the main queue.
fn sync(m: &mut dyn Machine, q: Id, work: Work, barrier: bool) -> Result<()> {
    let q = queue(q)?;
    let on_q = CURRENT.with(|c| c.borrow().contains(&q.id));
    let main_thread_main_q = q.kind == Kind::Main
        && crate::libsystem::thread::is_main()
        && CURRENT.with(|c| c.borrow().is_empty());
    if q.kind == Kind::Main && crate::libsystem::thread::is_main() {
        // Already on the main thread: the main queue's items run here.
        if !main_thread_main_q && !on_q {
            return Err(Trap::Crash(
                "dispatch_sync to the main queue from the main thread deadlocks".into(),
            ));
        }
    }
    if (q.kind != Kind::Concurrent && on_q) || main_thread_main_q {
        return Err(Trap::Crash(format!(
            "dispatch_sync onto the queue it's running on ({:#x}) deadlocks",
            q.id
        )));
    }
    if q.kind == Kind::Concurrent && !barrier {
        return run_item(m, &q, item(work));
    }
    let done = Arc::new(Done::default());
    enqueue(
        &q,
        Item {
            work,
            barrier,
            group: None,
            done: Some(done.clone()),
        },
    );
    done.wait()
}

fn dispatch_sync(m: &mut dyn Machine) -> Result<()> {
    let (q, b) = (m.x(0), m.x(1));
    // The caller waits, so the block outlives the call without a copy;
    // copy anyway so finishing it releases nothing it doesn't own.
    let w = copied_block(m, b)?;
    sync(m, q, w, false)
}

fn dispatch_sync_f(m: &mut dyn Machine) -> Result<()> {
    let (q, ctx, f) = (m.x(0), m.x(1), m.x(2));
    sync(m, q, Work::Function(f, ctx), false)
}

fn dispatch_barrier_sync(m: &mut dyn Machine) -> Result<()> {
    let (q, b) = (m.x(0), m.x(1));
    let w = copied_block(m, b)?;
    sync(m, q, w, true)
}

fn dispatch_after(m: &mut dyn Machine) -> Result<()> {
    let (when, q, b) = (m.x(0), m.x(1), m.x(2));
    let w = copied_block(m, b)?;
    match deadline(when) {
        Some(at) => add_timer(at, q, w),
        // Never: the block never runs.
        None => w.finish(m)?,
    }
    Ok(())
}

fn dispatch_after_f(m: &mut dyn Machine) -> Result<()> {
    let (when, q, ctx, f) = (m.x(0), m.x(1), m.x(2), m.x(3));
    if let Some(at) = deadline(when) {
        add_timer(at, q, Work::Function(f, ctx));
    }
    Ok(())
}

/// `ticks` plus `delta` nanoseconds, as a nonzero uptime value.
fn add_ticks(ticks: u64, delta: i64) -> u64 {
    let d = nanos_to_ticks(delta.unsigned_abs()) as i64;
    let d = if delta < 0 { -d } else { d };
    (ticks as i64).saturating_add(d).clamp(1, (1 << 62) - 1) as u64
}

fn dispatch_time(m: &mut dyn Machine) -> Result<()> {
    let (when, delta) = (m.x(0), m.x(1) as i64);
    let v = match when {
        TIME_FOREVER => TIME_FOREVER,
        TIME_NOW => add_ticks(uptime_ticks(), delta),
        w if is_wall(w) => {
            // Wall clock: nanoseconds since 1970, stored negated.
            (w as i64).saturating_sub(delta).min(-1) as u64
        }
        // Uptime, in ticks, keeping the continuous-clock mark.
        w => (w & TIME_MONOTONIC) | add_ticks(w & !TIME_MONOTONIC, delta),
    };
    ret(m, v)
}

fn dispatch_walltime(m: &mut dyn Machine) -> Result<()> {
    let (spec, delta) = (m.x(0), m.x(1) as i64);
    let base = if spec == 0 {
        crate::host::platform::since_epoch().as_nanos() as i64
    } else {
        // SAFETY: the caller passes a struct timespec.
        let (s, ns): (i64, i64) = unsafe { (mem::read(spec), mem::read(spec + 8)) };
        s * 1_000_000_000 + ns
    };
    ret(m, (-(base.saturating_add(delta))).min(-1) as u64)
}

fn get_global_queue(m: &mut dyn Machine) -> Result<()> {
    let id = get_global_queue_id(m.x(0));
    ret(m, id)
}

fn get_global_queue_id(identifier: u64) -> Id {
    let existing = REGISTRY.with(|r| r.borrow().globals.get(&identifier).copied());
    let id = match existing {
        Some(id) => id,
        None => {
            let label = mem::leak_cstr(&format!("com.apple.root.qos-{identifier:#x}"));
            // Global queues live for the whole run, as on iOS.
            let id = objc::make_immortal(new_queue(classes().queue, Kind::Concurrent, label));
            REGISTRY.with(|r| *r.borrow_mut().globals.entry(identifier).or_insert(id))
        }
    };
    id
}

fn queue_create(m: &mut dyn Machine) -> Result<()> {
    let (label, attr) = (m.x(0), m.x(1));
    let kind = if attr != 0 && attr == classes().concurrent_attr {
        Kind::Concurrent
    } else {
        Kind::Serial
    };
    let label = if label == 0 {
        mem::leak_cstr("")
    } else {
        // SAFETY: the caller passes a C string, which iOS copies.
        mem::leak_cstr(&unsafe { mem::cstr(label) })
    };
    let id = new_queue(classes().queue, kind, label);
    ret(m, id)
}

fn queue_get_label(m: &mut dyn Machine) -> Result<()> {
    let id = match m.x(0) {
        // DISPATCH_CURRENT_QUEUE_LABEL
        0 => CURRENT
            .with(|c| c.borrow().last().copied())
            .unwrap_or(classes().main),
        q => q,
    };
    let label = queue(id).map(|q| q.label).unwrap_or(0);
    ret(m, label)
}

fn queue_set_specific(m: &mut dyn Machine) -> Result<()> {
    let (q, key, ctx) = (m.x(0), m.x(1), m.x(2));
    let q = queue(q)?;
    let mut s = q.specific.lock().unwrap();
    if ctx == 0 {
        s.remove(&key);
    } else {
        s.insert(key, ctx);
    }
    Ok(())
}

fn specific_of(q: Id, key: u64) -> u64 {
    let mut id = q;
    for _ in 0..16 {
        let Ok(q) = queue(id) else { return 0 };
        if let Some(&v) = q.specific.lock().unwrap().get(&key) {
            return v;
        }
        let target = *q.target.lock().unwrap();
        match target {
            Some(t) => id = t,
            None => return 0,
        }
    }
    0
}

fn queue_get_specific(m: &mut dyn Machine) -> Result<()> {
    let (q, key) = (m.x(0), m.x(1));
    ret(m, specific_of(q, key))
}

fn get_specific(m: &mut dyn Machine) -> Result<()> {
    let key = m.x(0);
    let current = CURRENT
        .with(|c| c.borrow().last().copied())
        .or_else(|| crate::libsystem::thread::is_main().then(|| classes().main));
    ret(m, current.map(|q| specific_of(q, key)).unwrap_or(0))
}

fn set_target_queue(m: &mut dyn Machine) -> Result<()> {
    let (obj, target) = (m.x(0), m.x(1));
    if let Ok(q) = queue(obj) {
        *q.target.lock().unwrap() = (target != 0).then_some(target);
    }
    Ok(())
}

fn group_create(m: &mut dyn Machine) -> Result<()> {
    let id = objc::create_instance(classes().group);
    REGISTRY.with(|r| {
        r.borrow_mut().groups.insert(
            id,
            Arc::new(Group {
                count: Mutex::new(0),
                zero: Condvar::new(),
                notify: Mutex::new(Vec::new()),
            }),
        )
    });
    ret(m, id)
}

fn group(id: Id) -> Result<Arc<Group>> {
    REGISTRY
        .with(|r| r.borrow().groups.get(&id).cloned())
        .ok_or_else(|| Trap::Crash(format!("{id:#x} is not a dispatch group")))
}

fn group_leave(_m: &mut dyn Machine, g: &Group) -> Result<()> {
    let notify = {
        let mut c = g.count.lock().unwrap();
        *c -= 1;
        if *c < 0 {
            return Err(Trap::Crash("unbalanced dispatch_group_leave".into()));
        }
        if *c > 0 {
            return Ok(());
        }
        g.zero.notify_all();
        std::mem::take(&mut *g.notify.lock().unwrap())
    };
    for (q, work) in notify {
        enqueue(&queue(q)?, item(work));
    }
    Ok(())
}

fn group_async(m: &mut dyn Machine) -> Result<()> {
    let (g, q, b) = (m.x(0), m.x(1), m.x(2));
    let g = group(g)?;
    *g.count.lock().unwrap() += 1;
    let w = copied_block(m, b)?;
    enqueue(
        &queue(q)?,
        Item {
            group: Some(g),
            ..item(w)
        },
    );
    Ok(())
}

fn group_notify(m: &mut dyn Machine) -> Result<()> {
    let (g, q, b) = (m.x(0), m.x(1), m.x(2));
    let g = group(g)?;
    let w = copied_block(m, b)?;
    let run_now = {
        let c = g.count.lock().unwrap();
        if *c == 0 {
            true
        } else {
            g.notify.lock().unwrap().push((q, Work::Block(0)));
            false
        }
    };
    if run_now {
        enqueue(&queue(q)?, item(w));
    } else {
        // Replace the placeholder pushed under the count's lock.
        let mut n = g.notify.lock().unwrap();
        if let Some(last) = n
            .iter_mut()
            .rev()
            .find(|(_, w)| matches!(w, Work::Block(0)))
        {
            last.1 = w;
        }
    }
    Ok(())
}

fn group_wait(m: &mut dyn Machine) -> Result<()> {
    let (g, when) = (m.x(0), m.x(1));
    let g = group(g)?;
    let deadline = deadline(when);
    let mut c = g.count.lock().unwrap();
    while *c > 0 {
        if process::ending() {
            return Err(Trap::Exit(0));
        }
        let wait = match deadline {
            Some(d) => {
                let now = crate::sched::now();
                if now >= d {
                    return ret(m, 1);
                }
                (d - now).min(Duration::from_millis(50))
            }
            None => Duration::from_millis(50),
        };
        c = g.zero.wait_timeout(&g.count, c, wait);
    }
    drop(c);
    ret(m, 0)
}

fn semaphore_create(m: &mut dyn Machine) -> Result<()> {
    let value = m.x(0) as i64;
    if value < 0 {
        return ret(m, 0);
    }
    let id = objc::create_instance(classes().semaphore);
    REGISTRY.with(|r| {
        r.borrow_mut().semaphores.insert(
            id,
            Arc::new(Semaphore {
                value: Mutex::new(value),
                cv: Condvar::new(),
            }),
        )
    });
    ret(m, id)
}

fn semaphore(id: Id) -> Result<Arc<Semaphore>> {
    REGISTRY
        .with(|r| r.borrow().semaphores.get(&id).cloned())
        .ok_or_else(|| Trap::Crash(format!("{id:#x} is not a dispatch semaphore")))
}

fn semaphore_wait(m: &mut dyn Machine) -> Result<()> {
    let (s, when) = (m.x(0), m.x(1));
    let s = semaphore(s)?;
    let deadline = deadline(when);
    let mut v = s.value.lock().unwrap();
    while *v <= 0 {
        if process::ending() {
            return Err(Trap::Exit(0));
        }
        let wait = match deadline {
            Some(d) => {
                let now = crate::sched::now();
                if now >= d {
                    return ret(m, 1);
                }
                (d - now).min(Duration::from_millis(50))
            }
            None => Duration::from_millis(50),
        };
        v = s.cv.wait_timeout(&s.value, v, wait);
    }
    *v -= 1;
    drop(v);
    ret(m, 0)
}

fn semaphore_signal(m: &mut dyn Machine) -> Result<()> {
    let s = semaphore(m.x(0))?;
    *s.value.lock().unwrap() += 1;
    s.cv.notify_one();
    ret(m, 0)
}

fn dispatch_once(m: &mut dyn Machine) -> Result<()> {
    // dispatch_once(predicate, block): dispatch_once_f with the block's
    // invoke function and the block as context.
    let (predicate, block) = (m.x(0), m.x(1));
    // SAFETY: a block's invoke pointer is its third word.
    let invoke: u64 = unsafe { mem::read(block + 16) };
    crate::libsystem::thread::once(m, predicate, invoke, &[block])
}

fn block_create(m: &mut dyn Machine) -> Result<()> {
    let b = m.x(1);
    let c = blocks::copy(m, b)?;
    ret(m, c)
}

fn block_cancel(m: &mut dyn Machine) -> Result<()> {
    let b = m.x(0);
    REGISTRY.with(|r| r.borrow_mut().cancelled.insert(b));
    Ok(())
}

fn retain(m: &mut dyn Machine) -> Result<()> {
    objc::retain(m.x(0));
    Ok(())
}

fn release(m: &mut dyn Machine) -> Result<()> {
    let o = m.x(0);
    objc::release(m, o)
}

/// `dispatch_data_create`: dispatch data is an NSData here, as it is
/// toll-free bridged on iOS. The bytes are copied, so the destructor isn't
/// needed later.
fn dispatch_data_create(m: &mut dyn Machine) -> Result<()> {
    let (buffer, size) = (m.x(0), m.x(1) as usize);
    // SAFETY: the app passes `size` readable bytes.
    let bytes = unsafe { mem::bytes(buffer, size) };
    let d = crate::foundation::data::new_data(&bytes);
    m.set_x(0, d);
    Ok(())
}

/// `dispatch_data_create_concat`: a new object with both objects' bytes.
fn dispatch_data_create_concat(m: &mut dyn Machine) -> Result<()> {
    let mut bytes = data_bytes(m.x(0));
    bytes.extend(data_bytes(m.x(1)));
    m.set_x(0, crate::foundation::data::new_data(&bytes));
    Ok(())
}

/// `dispatch_data_create_subrange`: the bytes from `offset`, at most
/// `length` of them.
fn dispatch_data_create_subrange(m: &mut dyn Machine) -> Result<()> {
    let (d, offset, length) = (m.x(0), m.x(1) as usize, m.x(2) as usize);
    let bytes = data_bytes(d);
    let start = offset.min(bytes.len());
    let end = start.saturating_add(length).min(bytes.len());
    m.set_x(0, crate::foundation::data::new_data(&bytes[start..end]));
    Ok(())
}

/// `dispatch_data_apply`: the data is one contiguous region, so the
/// applier is called once (not at all when it's empty) with the object
/// itself as the region. Returns what the applier returned.
fn dispatch_data_apply(m: &mut dyn Machine) -> Result<()> {
    let (d, applier) = (m.x(0), m.x(1));
    let size = data_bytes(d).len() as u64;
    if size == 0 {
        m.set_x(0, 1);
        return Ok(());
    }
    let buffer = objc::send(m, d, "bytes", &[])?;
    crate::blocks::invoke(m, applier, &[d, 0, buffer, size])?;
    let go_on = m.x(0) & 0xff != 0;
    m.set_x(0, go_on as u64);
    Ok(())
}

/// `dispatch_data_create_map`: the data is already contiguous, so the map
/// is the object itself (retained), and its bytes.
fn dispatch_data_create_map(m: &mut dyn Machine) -> Result<()> {
    let (d, buffer_out, size_out) = (m.x(0), m.x(1), m.x(2));
    let size = data_bytes(d).len() as u64;
    let buffer = objc::send(m, d, "bytes", &[])?;
    // SAFETY: the app passes room for a pointer and a size, or NULL.
    unsafe {
        if buffer_out != 0 {
            mem::write(buffer_out, buffer);
        }
        if size_out != 0 {
            mem::write(size_out, size);
        }
    }
    m.set_x(0, objc::retain(d));
    Ok(())
}

/// The bytes of dispatch data.
pub(crate) fn data_bytes(data: Id) -> Vec<u8> {
    crate::foundation::data::bytes_of(data)
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_dispatch_data_create", dispatch_data_create),
        ("_dispatch_data_create_concat", dispatch_data_create_concat),
        (
            "_dispatch_data_create_subrange",
            dispatch_data_create_subrange,
        ),
        ("_dispatch_data_create_map", dispatch_data_create_map),
        ("_dispatch_data_apply", dispatch_data_apply),
        ("_dispatch_data_get_size", |m| {
            let n = data_bytes(m.x(0)).len() as u64;
            m.set_x(0, n);
            Ok(())
        }),
        ("_dispatch_async", dispatch_async),
        ("_dispatch_async_f", dispatch_async_f),
        ("_dispatch_async_swift_job", dispatch_async_swift_job),
        ("_dispatch_assert_queue", assert_queue),
        ("_dispatch_assert_queue$V2", assert_queue),
        ("_dispatch_main", dispatch_main),
        ("_dispatch_set_context", set_context),
        ("_dispatch_source_create", source_create),
        ("_dispatch_source_set_timer", source_set_timer),
        (
            "_dispatch_source_set_event_handler_f",
            source_set_event_handler_f,
        ),
        ("_dispatch_source_cancel", source_cancel),
        (
            "_dispatch_source_set_event_handler",
            source_set_event_handler,
        ),
        // Cancel and registration handlers are kept by nobody: a source
        // that never fires is never registered, and cancelling it has
        // nothing to clean up here.
        ("_dispatch_source_set_cancel_handler", |_| Ok(())),
        ("_dispatch_source_set_cancel_handler_f", |_| Ok(())),
        ("_dispatch_source_set_registration_handler", |_| Ok(())),
        ("_dispatch_source_get_data", |m| ret(m, 0)),
        ("_dispatch_source_get_mask", |m| ret(m, 0)),
        ("_dispatch_source_get_handle", |m| {
            let h = source(m.x(0)).map_or(0, |s| s.lock().unwrap().handle);
            ret(m, h)
        }),
        ("_dispatch_source_testcancel", |m| {
            let c = source(m.x(0)).is_some_and(|s| s.lock().unwrap().cancelled);
            ret(m, c as u64)
        }),
        ("_dispatch_activate", activate),
        // A source starts suspended and runs once resumed; queues aren't
        // suspended here, so resuming or suspending one does nothing.
        ("_dispatch_resume", activate),
        ("_dispatch_suspend", |_| Ok(())),
        ("_dispatch_barrier_async", dispatch_barrier_async),
        ("_dispatch_sync", dispatch_sync),
        ("_dispatch_sync_f", dispatch_sync_f),
        ("_dispatch_barrier_sync", dispatch_barrier_sync),
        // `dispatch_async_and_wait` runs the block as `dispatch_sync` does
        // (the difference, which thread runs it, isn't visible here).
        ("_dispatch_async_and_wait", dispatch_sync),
        ("_dispatch_async_and_wait_f", dispatch_sync_f),
        ("_dispatch_barrier_async_and_wait", dispatch_barrier_sync),
        ("_dispatch_after", dispatch_after),
        ("_dispatch_after_f", dispatch_after_f),
        ("_dispatch_time", dispatch_time),
        ("_dispatch_walltime", dispatch_walltime),
        ("_dispatch_get_global_queue", get_global_queue),
        ("_dispatch_queue_create", queue_create),
        ("_dispatch_queue_create_with_target", queue_create),
        // The name newer SDKs link (same arguments).
        ("_dispatch_queue_create_with_target$V2", queue_create),
        ("_dispatch_queue_attr_make_with_qos_class", |m| {
            let a = m.x(0);
            ret(m, a)
        }),
        (
            "_dispatch_queue_attr_make_with_autorelease_frequency",
            |m| {
                let a = m.x(0);
                ret(m, a)
            },
        ),
        ("_dispatch_queue_get_label", queue_get_label),
        ("_dispatch_queue_set_specific", queue_set_specific),
        ("_dispatch_queue_get_specific", queue_get_specific),
        ("_dispatch_get_specific", get_specific),
        ("_dispatch_set_target_queue", set_target_queue),
        ("_dispatch_group_create", group_create),
        ("_dispatch_group_enter", |m| {
            *group(m.x(0))?.count.lock().unwrap() += 1;
            Ok(())
        }),
        ("_dispatch_group_leave", |m| {
            let g = group(m.x(0))?;
            group_leave(m, &g)
        }),
        ("_dispatch_group_async", group_async),
        ("_dispatch_group_notify", group_notify),
        ("_dispatch_group_wait", group_wait),
        ("_dispatch_semaphore_create", semaphore_create),
        ("_dispatch_semaphore_wait", semaphore_wait),
        ("_dispatch_semaphore_signal", semaphore_signal),
        ("_dispatch_once", dispatch_once),
        ("_dispatch_block_create", block_create),
        // QoS classes aren't modelled, so the block is made as without one.
        ("_dispatch_block_create_with_qos_class", |m| {
            let b = m.x(3);
            let c = blocks::copy(m, b)?;
            ret(m, c)
        }),
        ("_dispatch_block_cancel", block_cancel),
        ("_dispatch_retain", retain),
        ("_dispatch_release", release),
    ]
}

pub(crate) fn data() -> Vec<(&'static str, u64)> {
    let c = classes();
    vec![
        ("__dispatch_main_q", c.main),
        ("__dispatch_queue_attr_concurrent", c.concurrent_attr),
        ("__dispatch_source_type_timer", c.timer_type),
        // `dispatch_data_empty` is this object's address.
        (
            "__dispatch_data_empty",
            objc::make_immortal(crate::foundation::data::new_data(&[])),
        ),
    ]
}

/// Defines the dispatch classes and the main queue.
pub(crate) fn setup(nsobject: Class) {
    use objc::define_class;
    let object = define_class("OS_dispatch_object", Some(nsobject), false);
    let queue_cls = define_class("OS_dispatch_queue", Some(object), false);
    let main_cls = define_class("OS_dispatch_queue_main", Some(queue_cls), false);
    let group = define_class("OS_dispatch_group", Some(object), false);
    let semaphore = define_class("OS_dispatch_semaphore", Some(object), false);
    let source = define_class("OS_dispatch_source", Some(object), false);
    // The main queue lives as long as the app.
    let main = objc::make_immortal(objc::create_instance(main_cls));
    register_queue(main, Kind::Main, mem::leak_cstr("com.apple.main-thread"));
    CLASSES.with(|c| {
        c.set(Some(Classes {
            queue: queue_cls,
            group,
            semaphore,
            source,
            main,
            concurrent_attr: mem::leak(16),
            timer_type: mem::leak(16),
        }))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_use_the_device_clocks() {
        // 24 MHz ticks: a second is 24 million.
        assert_eq!(nanos_to_ticks(1_000_000_000), 24_000_000);
        assert_eq!(ticks_to_nanos(24_000_000), 1_000_000_000);
        // The concurrency runtime marks continuous-clock times with the top
        // bit; the wall clock is negated nanoseconds (top two bits set).
        assert!(!is_wall(TIME_MONOTONIC | 24_000_000));
        assert!(is_wall((-1_700_000_000_000_000_000i64) as u64));
        assert_eq!(
            add_ticks(1_000, 1_000_000_000),
            1_000 + 24_000_000,
            "dispatch_time adds nanoseconds to ticks"
        );
        assert_eq!(add_ticks(1_000, -1_000_000_000), 1, "never before boot");
    }
}
