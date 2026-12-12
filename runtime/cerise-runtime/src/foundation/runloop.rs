//! Run loops: CFRunLoop, NSRunLoop, NSTimer and the `performSelector`
//! family, after the public CFRunLoop and NSRunLoop documentation.
//!
//! Every thread has one run loop, made when first asked for. A run loop
//! holds sources, timers, observers and queued blocks, each in a mode.
//! Running it in a mode services what that mode holds and sleeps on a
//! condition variable until a timer is due, a source is signalled or
//! someone wakes it. `kCFRunLoopCommonModes` stands for every mode marked
//! common, which starts with the default mode.
//!
//! The main thread's run loop is the one UIKit runs: the front end calls
//! [`service_main`] each turn, which also drains the main dispatch queue.
//! One object is both a thread's `NSRunLoop` and its `CFRunLoopRef`.

use crate::sched::Condvar;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::date;
use super::{items, ret, ret_bool, static_string, string_value};
use crate::objc::{self, Class, Id, Payload, Sel};
use crate::{blocks, mem, process};

pub const DEFAULT_MODE: &str = "kCFRunLoopDefaultMode";
pub const COMMON_MODES: &str = "kCFRunLoopCommonModes";
pub const TRACKING_MODE: &str = "UITrackingRunLoopMode";

const ENTRY: u64 = 1;
const BEFORE_TIMERS: u64 = 2;
const BEFORE_SOURCES: u64 = 4;
const BEFORE_WAITING: u64 = 32;
const AFTER_WAITING: u64 = 64;
const EXIT: u64 = 128;

const RUN_FINISHED: u64 = 1;
const RUN_STOPPED: u64 = 2;
const RUN_TIMED_OUT: u64 = 3;
const RUN_HANDLED_SOURCE: u64 = 4;

/// Signals a waiter once.
#[derive(Default)]
pub(crate) struct Done {
    flag: Mutex<bool>,
    cv: Condvar,
}

impl Done {
    pub(crate) fn signal(&self) {
        *self.flag.lock().unwrap() = true;
        self.cv.notify_all();
    }

    /// Waits until signalled. Fails if the app ends meanwhile.
    pub(crate) fn wait(&self) -> Result<()> {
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

/// Work queued on a run loop.
enum Job {
    /// A heap block, released after it runs.
    Block(u64),
    /// `[target sel:arg]`, telling `done` afterwards.
    Perform {
        target: Id,
        sel: Sel,
        arg: Id,
        done: Option<Arc<Done>>,
    },
    /// Runtime code (taken when it runs).
    Host(crate::dispatch::HostJob),
}

#[derive(Default)]
struct State {
    jobs: VecDeque<(Vec<String>, Job)>,
    sources: Vec<(String, Id)>,
    timers: Vec<(String, Id)>,
    observers: Vec<(String, Id)>,
    common: Vec<String>,
    /// The modes the loop is running in, innermost last.
    running: Vec<String>,
    stopped: bool,
    woken: bool,
    waiting: bool,
}

pub(crate) struct Loop {
    state: Mutex<State>,
    wake: Condvar,
    main: bool,
}

impl Loop {
    fn new(main: bool) -> Loop {
        Loop {
            state: Mutex::new(State {
                common: vec![DEFAULT_MODE.to_owned()],
                ..State::default()
            }),
            wake: Condvar::new(),
            main,
        }
    }

    fn wake_up(&self) {
        self.state.lock().unwrap().woken = true;
        self.wake.notify_all();
    }
}

impl State {
    /// Whether an item added in `item_mode` runs in `mode`.
    fn matches(&self, item_mode: &str, mode: &str) -> bool {
        item_mode == mode || item_mode == COMMON_MODES && self.common.iter().any(|c| c == mode)
    }

    fn holds(&self, list: &[(String, Id)], mode: &str) -> Vec<Id> {
        list.iter()
            .filter(|(m, _)| self.matches(m, mode))
            .map(|&(_, id)| id)
            .collect()
    }

    /// Whether the loop has anything to wait for in `mode`.
    fn empty(&self, mode: &str) -> bool {
        self.holds(&self.sources, mode).is_empty()
            && self.holds(&self.timers, mode).is_empty()
            && !self
                .jobs
                .iter()
                .any(|(modes, _)| modes.iter().any(|m| self.matches(m, mode)))
    }
}

#[derive(Default)]
struct LoopRef(Option<Arc<Loop>>);

impl Payload for LoopRef {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Clone, Copy, Default)]
struct Classes {
    run_loop: Class,
    source: Class,
    observer: Class,
    timer: Class,
}

crate::process_local! {
    static CLASSES: crate::process::Cell<Classes> = const { crate::process::Cell::new(Classes { run_loop: 0, source: 0, observer: 0, timer: 0 }) };
    static MAIN: Mutex<Id> = Mutex::new(0);
}

thread_local! {
    static CURRENT: std::cell::Cell<Id> = const { std::cell::Cell::new(0) };
}

fn classes() -> Classes {
    CLASSES.with(|c| c.get())
}

fn new_loop(main: bool) -> Id {
    let obj = objc::create_instance(classes().run_loop);
    objc::payload(obj, |r: &mut LoopRef| r.0 = Some(Arc::new(Loop::new(main))));
    ALL.with(|a| a.lock().unwrap().push(obj));
    obj
}

/// The main thread's run loop.
pub fn main_loop() -> Id {
    MAIN.with(|m| {
        let mut m = m.lock().unwrap();
        if *m == 0 {
            *m = new_loop(true);
        }
        *m
    })
}

/// This thread's run loop.
pub fn current_loop() -> Id {
    CURRENT.with(|c| {
        if c.get() == 0 {
            c.set(if crate::libsystem::thread::is_main() {
                main_loop()
            } else {
                new_loop(false)
            });
        }
        c.get()
    })
}

fn get(rl: Id) -> Result<Arc<Loop>> {
    objc::try_payload(rl, |r: &mut LoopRef| r.0.clone())
        .flatten()
        .ok_or_else(|| Trap::Crash(format!("{rl:#x} is not a run loop")))
}

/// Wakes the main run loop, if it is waiting in a nested run.
pub(crate) fn wake_main() {
    if let Ok(l) = get(main_loop()) {
        l.wake_up();
    }
}

fn mode_names(obj: Id) -> Vec<String> {
    if obj == 0 {
        return vec![DEFAULT_MODE.to_owned()];
    }
    match string_value(obj) {
        Some(s) => vec![s],
        None => items(obj).into_iter().filter_map(string_value).collect(),
    }
}

fn mode_name(obj: Id) -> String {
    string_value(obj).unwrap_or_else(|| DEFAULT_MODE.to_owned())
}

// ---- Sources, observers and timers ------------------------------------------

/// A version 0 source: `perform(info)` runs when it has been signalled.
#[derive(Default)]
struct SourceData {
    /// `CFRunLoopSourceContext`: version, info, retain, release,
    /// copyDescription, equal, hash, schedule, cancel, perform.
    context: [u64; 10],
    signalled: bool,
    valid: bool,
    order: i64,
}

impl Payload for SourceData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default)]
struct ObserverData {
    activities: u64,
    repeats: bool,
    order: i64,
    /// A handler block, or a callout with its context's info.
    block: u64,
    callout: u64,
    info: u64,
    valid: bool,
}

impl Payload for ObserverData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default)]
enum Action {
    #[default]
    None,
    /// `[target sel:timer]`.
    Target { target: Id, sel: Sel },
    /// `block(timer)`.
    Block(u64),
    /// `[target sel:arg]`, from `performSelector:withObject:afterDelay:`.
    Perform { target: Id, sel: Sel, arg: Id },
    /// `callout(timer, info)`, from `CFRunLoopTimerCreate`.
    Callout { f: u64, info: u64 },
}

#[derive(Default)]
struct TimerState {
    /// When it next fires, in reference-date seconds.
    fire: f64,
    interval: f64,
    tolerance: f64,
    repeats: bool,
    valid: bool,
    user_info: Id,
    action: Action,
    /// Loops it is scheduled on.
    loops: Vec<Id>,
}

/// Timers are fired on one thread and invalidated from any, so their state
/// sits behind a lock.
#[derive(Default)]
struct TimerData(Arc<Mutex<TimerState>>);

impl Payload for TimerData {
    fn references(&self) -> Vec<Id> {
        let s = self.0.lock().unwrap();
        let mut v = vec![s.user_info];
        match s.action {
            Action::Target { target, .. } => v.push(target),
            Action::Perform { target, arg, .. } => v.extend([target, arg]),
            _ => {}
        }
        v.retain(|&o| o != 0);
        v
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn timer_state(timer: Id) -> Option<Arc<Mutex<TimerState>>> {
    objc::try_payload(timer, |t: &mut TimerData| t.0.clone())
}

fn new_timer(cls: Class, fire: f64, interval: f64, repeats: bool, action: Action, info: Id) -> Id {
    let obj = objc::create_instance(cls);
    let state = TimerState {
        fire,
        interval: if repeats && interval <= 0.0 {
            0.0001
        } else {
            interval
        },
        repeats,
        valid: true,
        user_info: objc::retain(info),
        action,
        ..TimerState::default()
    };
    objc::payload(obj, |t: &mut TimerData| {
        t.0 = Arc::new(Mutex::new(state));
    });
    obj
}

fn add_timer(rl: Id, timer: Id, mode: &str) -> Result<()> {
    let Some(state) = timer_state(timer) else {
        return Ok(());
    };
    {
        let mut s = state.lock().unwrap();
        if !s.valid {
            return Ok(());
        }
        if !s.loops.contains(&rl) {
            s.loops.push(rl);
        }
    }
    let l = get(rl)?;
    let mut st = l.state.lock().unwrap();
    if !st.timers.iter().any(|(m, t)| *t == timer && m == mode) {
        st.timers.push((mode.to_owned(), objc::retain(timer)));
    }
    drop(st);
    l.wake_up();
    Ok(())
}

/// Takes the timer off every loop and drops what it holds.
fn invalidate_timer(m: &mut dyn Machine, timer: Id) -> Result<()> {
    let Some(state) = timer_state(timer) else {
        return Ok(());
    };
    let (loops, release) = {
        let mut s = state.lock().unwrap();
        if !s.valid {
            return Ok(());
        }
        s.valid = false;
        let mut release = vec![std::mem::take(&mut s.user_info)];
        match std::mem::take(&mut s.action) {
            Action::Target { target, .. } => release.push(target),
            Action::Perform { target, arg, .. } => release.extend([target, arg]),
            Action::Block(b) => release.push(b),
            _ => {}
        }
        (std::mem::take(&mut s.loops), release)
    };
    for rl in loops {
        let Ok(l) = get(rl) else { continue };
        let removed: Vec<Id> = {
            let mut st = l.state.lock().unwrap();
            let (gone, keep) = std::mem::take(&mut st.timers)
                .into_iter()
                .partition(|&(_, t)| t == timer);
            st.timers = keep;
            gone.into_iter().map(|(_, t)| t).collect()
        };
        for t in removed {
            objc::release(m, t)?;
        }
    }
    for o in release.into_iter().filter(|&o| o != 0) {
        objc::release(m, o)?;
    }
    Ok(())
}

/// Fires `timer`'s action once and moves it on (or ends it).
fn fire_timer(m: &mut dyn Machine, timer: Id) -> Result<()> {
    let Some(state) = timer_state(timer) else {
        return Ok(());
    };
    let action = {
        let mut s = state.lock().unwrap();
        if !s.valid {
            return Ok(());
        }
        if s.repeats {
            let now = date::now();
            let mut next = s.fire + s.interval;
            if next <= now {
                // Skip the firings missed meanwhile, as CFRunLoop does.
                let missed = ((now - next) / s.interval).floor() + 1.0;
                next += missed * s.interval;
            }
            s.fire = next;
        }
        match s.action {
            Action::None => None,
            Action::Target { target, sel } => Some((0, target, sel, timer)),
            Action::Block(b) => Some((b, 0, 0, timer)),
            Action::Perform { target, sel, arg } => Some((0, target, sel, arg)),
            Action::Callout { f, info } => Some((f, 0, info, timer)),
        }
    };
    objc::retain(timer);
    let result = match action {
        Some((b, 0, 0, t)) if b != 0 => blocks::invoke(m, b, &[t]),
        Some((f, 0, info, t)) if f != 0 => m.call(f, &[t, info], &[]),
        Some((_, target, sel, arg)) => perform(m, target, sel, arg),
        None => Ok(()),
    };
    let repeats = state.lock().unwrap().repeats;
    let end = if repeats {
        Ok(())
    } else {
        invalidate_timer(m, timer)
    };
    let release = objc::release(m, timer);
    result.and(end).and(release)
}

fn perform(m: &mut dyn Machine, target: Id, sel: Sel, arg: Id) -> Result<()> {
    if target == 0 {
        return Ok(());
    }
    let imp = objc::resolve(target, sel)?;
    m.call(imp, &[target, sel, arg], &[])
}

fn notify(m: &mut dyn Machine, rl: Id, l: &Loop, mode: &str, activity: u64) -> Result<()> {
    let mut observers: Vec<(i64, Id)> = {
        let st = l.state.lock().unwrap();
        st.holds(&st.observers, mode)
            .into_iter()
            .map(|o| {
                (
                    objc::try_payload(o, |d: &mut ObserverData| d.order).unwrap_or(0),
                    o,
                )
            })
            .collect()
    };
    observers.sort_by_key(|&(order, _)| order);
    for (_, o) in observers {
        let call = objc::try_payload(o, |d: &mut ObserverData| {
            (d.valid && d.activities & activity != 0)
                .then_some((d.block, d.callout, d.info, d.repeats))
        })
        .flatten();
        let Some((block, callout, info, repeats)) = call else {
            continue;
        };
        objc::retain(o);
        if block != 0 {
            blocks::invoke(m, block, &[o, activity])?;
        } else if callout != 0 {
            m.call(callout, &[o, activity, info], &[])?;
        }
        if !repeats {
            invalidate_observer(m, o)?;
        }
        objc::release(m, o)?;
    }
    let _ = rl;
    Ok(())
}

fn run_jobs(m: &mut dyn Machine, l: &Loop, mode: &str) -> Result<bool> {
    let jobs: Vec<Job> = {
        let mut st = l.state.lock().unwrap();
        let (run, keep): (VecDeque<_>, VecDeque<_>) = std::mem::take(&mut st.jobs)
            .into_iter()
            .partition(|(modes, _)| modes.iter().any(|md| st.matches(md, mode)));
        st.jobs = keep;
        run.into_iter().map(|(_, j)| j).collect()
    };
    let any = !jobs.is_empty();
    for job in jobs {
        match job {
            Job::Block(b) => {
                let r = blocks::invoke(m, b, &[]);
                blocks::release(m, b)?;
                r?;
            }
            Job::Perform {
                target,
                sel,
                arg,
                done,
            } => {
                let r = perform(m, target, sel, arg);
                objc::release(m, target)?;
                objc::release(m, arg)?;
                if let Some(d) = done {
                    d.signal();
                }
                r?;
            }
            Job::Host(job) => job(m)?,
        }
    }
    Ok(any)
}

fn fire_due_timers(m: &mut dyn Machine, l: &Loop, mode: &str) -> Result<bool> {
    let now = date::now();
    let due: Vec<Id> = {
        let st = l.state.lock().unwrap();
        let mut due: Vec<(f64, Id)> = st
            .holds(&st.timers, mode)
            .into_iter()
            .filter_map(|t| {
                let s = timer_state(t)?;
                let s = s.lock().unwrap();
                (s.valid && s.fire <= now).then_some((s.fire, t))
            })
            .collect();
        due.sort_by(|a, b| a.0.total_cmp(&b.0));
        due.into_iter().map(|(_, t)| objc::retain(t)).collect()
    };
    let any = !due.is_empty();
    for t in due {
        let r = fire_timer(m, t);
        objc::release(m, t)?;
        r?;
    }
    Ok(any)
}

fn fire_sources(m: &mut dyn Machine, l: &Loop, mode: &str) -> Result<bool> {
    let mut ready: Vec<(i64, Id, u64, u64)> = {
        let st = l.state.lock().unwrap();
        st.holds(&st.sources, mode)
            .into_iter()
            .filter_map(|s| {
                objc::try_payload(s, |d: &mut SourceData| {
                    if d.valid && d.signalled {
                        d.signalled = false;
                        Some((d.order, s, d.context[9], d.context[1]))
                    } else {
                        None
                    }
                })
                .flatten()
            })
            .collect()
    };
    ready.sort_by_key(|r| r.0);
    let any = !ready.is_empty();
    for (_, s, perform, info) in ready {
        if perform != 0 {
            objc::retain(s);
            let r = m.call(perform, &[info], &[]);
            objc::release(m, s)?;
            r?;
        }
    }
    Ok(any)
}

/// The next time a timer in `mode` fires, as a host deadline.
fn next_timer(l: &Loop, mode: &str) -> Option<Instant> {
    let st = l.state.lock().unwrap();
    st.holds(&st.timers, mode)
        .into_iter()
        .filter_map(|t| {
            let s = timer_state(t)?;
            let s = s.lock().unwrap();
            s.valid.then_some(s.fire)
        })
        .min_by(|a, b| a.total_cmp(b))
        .map(|f| {
            date::deadline_at(f).unwrap_or_else(|| crate::sched::now() + Duration::from_secs(3600))
        })
}

/// One pass over everything due in `mode`. True if a source was handled.
fn pass(m: &mut dyn Machine, rl: Id, l: &Loop, mode: &str) -> Result<bool> {
    let common = {
        let st = l.state.lock().unwrap();
        st.common.iter().any(|c| c == mode)
    };
    if l.main && common && crate::libsystem::thread::is_main() {
        crate::dispatch::drain_main(m)?;
    }
    run_jobs(m, l, mode)?;
    notify(m, rl, l, mode, BEFORE_TIMERS)?;
    fire_due_timers(m, l, mode)?;
    notify(m, rl, l, mode, BEFORE_SOURCES)?;
    run_jobs(m, l, mode)?;
    let handled = fire_sources(m, l, mode)?;
    run_jobs(m, l, mode)?;
    Ok(handled)
}

/// `CFRunLoopRunInMode`: runs until stopped, out of things to do in
/// `mode`, past `timeout`, or (if asked) after handling a source.
pub fn run(
    m: &mut dyn Machine,
    rl: Id,
    mode: &str,
    timeout: Option<f64>,
    return_after_source: bool,
) -> Result<u64> {
    let l = get(rl)?;
    let deadline = timeout.and_then(date::deadline_in);
    let one_pass = timeout.is_some_and(|t| t <= 0.0);
    {
        let mut st = l.state.lock().unwrap();
        // The main loop always has UIKit's sources, so it never runs out.
        if st.empty(mode) && !l.main {
            return Ok(RUN_FINISHED);
        }
        st.running.push(mode.to_owned());
    }
    let result = run_inner(m, rl, &l, mode, deadline, one_pass, return_after_source);
    l.state.lock().unwrap().running.pop();
    result
}

fn run_inner(
    m: &mut dyn Machine,
    rl: Id,
    l: &Arc<Loop>,
    mode: &str,
    deadline: Option<Instant>,
    one_pass: bool,
    return_after_source: bool,
) -> Result<u64> {
    notify(m, rl, l, mode, ENTRY)?;
    let result = loop {
        let token = objc::pool_push();
        let handled = pass(m, rl, l, mode);
        objc::pool_pop(m, token)?;
        if handled? && return_after_source {
            break RUN_HANDLED_SOURCE;
        }
        {
            let mut st = l.state.lock().unwrap();
            if std::mem::take(&mut st.stopped) {
                break RUN_STOPPED;
            }
            if one_pass || deadline.is_some_and(|d| crate::sched::now() >= d) {
                break RUN_TIMED_OUT;
            }
            if st.empty(mode) && !l.main {
                break RUN_FINISHED;
            }
        }
        notify(m, rl, l, mode, BEFORE_WAITING)?;
        wait(l, mode, deadline)?;
        notify(m, rl, l, mode, AFTER_WAITING)?;
    };
    notify(m, rl, l, mode, EXIT)?;
    Ok(result)
}

/// Sleeps until woken, a source is signalled, a timer is due or
/// `deadline`.
fn wait(l: &Arc<Loop>, mode: &str, deadline: Option<Instant>) -> Result<()> {
    let until = match (next_timer(l, mode), deadline) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    // On the host's clock, have the loop woken on time: a timed wait
    // alone can come back tens of milliseconds late on macOS, which held
    // frames to about 20 a second (see host::precise).
    if let Some(u) = until.filter(|_| crate::sched::elapsed().is_none()) {
        let weak = Arc::downgrade(l);
        crate::host::precise::wake_at(
            u,
            Box::new(move || {
                if let Some(l) = weak.upgrade() {
                    l.wake_up();
                }
            }),
        );
    }
    let mut st = l.state.lock().unwrap();
    st.waiting = true;
    loop {
        if process::ending() {
            st.waiting = false;
            return Err(Trap::Exit(0));
        }
        let signalled = st.holds(&st.sources, mode).into_iter().any(|s| {
            objc::try_payload(s, |d: &mut SourceData| d.valid && d.signalled).unwrap_or(false)
        });
        let jobs = st
            .jobs
            .iter()
            .any(|(modes, _)| modes.iter().any(|md| st.matches(md, mode)));
        let main_work = l.main && crate::dispatch::main_pending();
        if std::mem::take(&mut st.woken) || st.stopped || signalled || jobs || main_work {
            break;
        }
        let now = crate::sched::now();
        if until.is_some_and(|u| now >= u) {
            break;
        }
        let step = until
            .map(|u| u - now)
            .unwrap_or(Duration::MAX)
            .min(Duration::from_millis(50));
        st = l.wake.wait_timeout(&l.state, st, step);
    }
    st.waiting = false;
    Ok(())
}

/// One turn of the main run loop, for the front end's frame loop: what is
/// due runs, and observers see the loop go to sleep until the next turn.
pub fn service_main(m: &mut dyn Machine) -> Result<()> {
    let rl = main_loop();
    let l = get(rl)?;
    let mode = l
        .state
        .lock()
        .unwrap()
        .running
        .last()
        .cloned()
        .unwrap_or_else(|| DEFAULT_MODE.to_owned());
    notify(m, rl, &l, &mode, AFTER_WAITING)?;
    // Each pass drains its own pool, as in `run_inner`: what the pass's
    // timers and sources autorelease, such as each frame's drawable, goes
    // at the end of the pass rather than piling up for the app's life.
    let token = objc::pool_push();
    let handled = pass(m, rl, &l, &mode);
    objc::pool_pop(m, token)?;
    handled?;
    notify(m, rl, &l, &mode, BEFORE_WAITING)
}

/// Runs the main run loop in its current mode until `deadline`, the next
/// display refresh: what is due runs as it comes due, and the loop sleeps
/// in between, as it does between frames on a device.
pub fn service_main_until(m: &mut dyn Machine, deadline: Instant) -> Result<()> {
    let rl = main_loop();
    loop {
        let left = deadline.saturating_duration_since(crate::sched::now());
        if left.is_zero() {
            return service_main(m);
        }
        let mode = get(rl)?
            .state
            .lock()
            .unwrap()
            .running
            .last()
            .cloned()
            .unwrap_or_else(|| DEFAULT_MODE.to_owned());
        // A CFRunLoopStop on the main loop ends this pass early; the frame
        // loop keeps it running until the refresh.
        run(m, rl, &mode, Some(left.as_secs_f64()), false)?;
    }
}

/// Runs runtime code on `rl`'s thread in its common modes, the way a
/// source such as NSURLConnection's delivers its callbacks.
pub(crate) fn perform_host(rl: Id, job: crate::dispatch::HostJob) -> Result<()> {
    enqueue(rl, vec![COMMON_MODES.to_owned()], Job::Host(job))
}

/// A handle on `rl` that other threads, even ones outside the app, can
/// post to with [`perform_host_on`].
pub(crate) fn handle(rl: Id) -> Result<Arc<Loop>> {
    get(rl)
}

/// [`perform_host`] on a loop from [`handle`].
pub(crate) fn perform_host_on(l: &Arc<Loop>, job: crate::dispatch::HostJob) {
    l.state
        .lock()
        .unwrap()
        .jobs
        .push_back((vec![COMMON_MODES.to_owned()], Job::Host(job)));
    l.wake_up();
}

fn enqueue(rl: Id, modes: Vec<String>, job: Job) -> Result<()> {
    let l = get(rl)?;
    l.state.lock().unwrap().jobs.push_back((modes, job));
    l.wake_up();
    Ok(())
}

// ---- CoreFoundation functions -------------------------------------------------

fn cf_get_current(m: &mut dyn Machine) -> Result<()> {
    ret(m, current_loop())
}

fn cf_get_main(m: &mut dyn Machine) -> Result<()> {
    ret(m, main_loop())
}

fn cf_run(m: &mut dyn Machine) -> Result<()> {
    let rl = current_loop();
    while !matches!(
        run(m, rl, DEFAULT_MODE, None, false)?,
        RUN_STOPPED | RUN_FINISHED
    ) {}
    Ok(())
}

fn cf_run_in_mode(m: &mut dyn Machine) -> Result<()> {
    let (mode, seconds, after) = (mode_name(m.x(0)), m.d(0), m.x(1) & 0xff != 0);
    let r = run(m, current_loop(), &mode, Some(seconds), after)?;
    ret(m, r)
}

fn cf_stop(m: &mut dyn Machine) -> Result<()> {
    let l = get(m.x(0))?;
    l.state.lock().unwrap().stopped = true;
    l.wake.notify_all();
    Ok(())
}

fn cf_wake_up(m: &mut dyn Machine) -> Result<()> {
    get(m.x(0))?.wake_up();
    Ok(())
}

fn cf_is_waiting(m: &mut dyn Machine) -> Result<()> {
    let w = get(m.x(0))?.state.lock().unwrap().waiting;
    ret_bool(m, w)
}

fn cf_perform_block(m: &mut dyn Machine) -> Result<()> {
    let (rl, modes, block) = (m.x(0), m.x(1), m.x(2));
    let b = blocks::copy(m, block)?;
    // CFRunLoopPerformBlock doesn't wake the loop; CFRunLoopWakeUp does.
    let l = get(rl)?;
    l.state
        .lock()
        .unwrap()
        .jobs
        .push_back((mode_names(modes), Job::Block(b)));
    Ok(())
}

fn cf_copy_current_mode(m: &mut dyn Machine) -> Result<()> {
    let mode = get(m.x(0))?.state.lock().unwrap().running.last().cloned();
    ret(
        m,
        mode.map(|s| objc::retain(super::string(&s))).unwrap_or(0),
    )
}

fn cf_add_common_mode(m: &mut dyn Machine) -> Result<()> {
    let (l, mode) = (get(m.x(0))?, mode_name(m.x(1)));
    let mut st = l.state.lock().unwrap();
    if !st.common.contains(&mode) {
        st.common.push(mode);
    }
    Ok(())
}

fn source_create(m: &mut dyn Machine) -> Result<()> {
    let (order, ctx) = (m.x(1) as i64, m.x(2));
    let mut context = [0u64; 10];
    for (i, c) in context.iter_mut().enumerate() {
        // SAFETY: the app passes a version 0 CFRunLoopSourceContext.
        *c = unsafe { mem::read(ctx + 8 * i as u64) };
    }
    let (info, retain) = (context[1], context[2]);
    if retain != 0 && info != 0 {
        m.call(retain, &[info], &[])?;
    }
    let obj = objc::create_instance(classes().source);
    objc::payload(obj, |s: &mut SourceData| {
        *s = SourceData {
            context,
            signalled: false,
            valid: true,
            order,
        }
    });
    ret(m, obj)
}

/// A source that never fires, for a notification port nothing posts to.
pub(crate) fn idle_source() -> Id {
    let obj = objc::create_instance(classes().source);
    objc::payload(obj, |s: &mut SourceData| {
        *s = SourceData {
            context: [0; 10],
            signalled: false,
            valid: true,
            order: 0,
        }
    });
    obj
}

fn source_signal(m: &mut dyn Machine) -> Result<()> {
    objc::payload(m.x(0), |s: &mut SourceData| s.signalled = true);
    Ok(())
}

fn source_is_valid(m: &mut dyn Machine) -> Result<()> {
    let v = objc::try_payload(m.x(0), |s: &mut SourceData| s.valid).unwrap_or(false);
    ret_bool(m, v)
}

/// Removes `item` from `list` on every loop (or the ones given), releasing
/// the loop's references.
fn remove_from(
    m: &mut dyn Machine,
    rl: Id,
    item: Id,
    mode: Option<&str>,
    which: fn(&mut State) -> &mut Vec<(String, Id)>,
) -> Result<Vec<String>> {
    let l = get(rl)?;
    let gone: Vec<(String, Id)> = {
        let mut st = l.state.lock().unwrap();
        let list = which(&mut st);
        let (gone, keep) = std::mem::take(list)
            .into_iter()
            .partition(|(md, i)| *i == item && mode.is_none_or(|x| x == md));
        *list = keep;
        gone
    };
    let modes = gone.iter().map(|(md, _)| md.clone()).collect();
    for (_, i) in gone {
        objc::release(m, i)?;
    }
    Ok(modes)
}

fn source_invalidate(m: &mut dyn Machine) -> Result<()> {
    let s = m.x(0);
    let ctx = objc::try_payload(s, |d: &mut SourceData| {
        std::mem::replace(&mut d.valid, false).then_some(d.context)
    })
    .flatten();
    let Some(ctx) = ctx else { return Ok(()) };
    for rl in loops_holding(s, |st| &st.sources) {
        for mode in remove_from(m, rl, s, None, |st| &mut st.sources)? {
            if ctx[8] != 0 {
                let mode = static_mode(&mode);
                m.call(ctx[8], &[ctx[1], rl, mode], &[])?;
            }
        }
    }
    Ok(())
}

crate::process_local! {
    /// Every loop made, for invalidation to find what holds an item.
    static ALL: Mutex<Vec<Id>> = Mutex::new(Vec::new());
}

fn loops_holding(item: Id, which: fn(&State) -> &Vec<(String, Id)>) -> Vec<Id> {
    ALL.with(|a| a.lock().unwrap().clone())
        .into_iter()
        .filter(|&rl| {
            get(rl).is_ok_and(|l| {
                which(&l.state.lock().unwrap())
                    .iter()
                    .any(|(_, i)| *i == item)
            })
        })
        .collect()
}

fn static_mode(mode: &str) -> Id {
    match mode {
        DEFAULT_MODE => mode_strings().0,
        COMMON_MODES => mode_strings().1,
        _ => super::string(mode),
    }
}

fn add_source(m: &mut dyn Machine) -> Result<()> {
    let (rl, s, mode) = (m.x(0), m.x(1), mode_name(m.x(2)));
    let Some(ctx) =
        objc::try_payload(s, |d: &mut SourceData| d.valid.then_some(d.context)).flatten()
    else {
        return Ok(());
    };
    let l = get(rl)?;
    {
        let mut st = l.state.lock().unwrap();
        if st.sources.iter().any(|(md, i)| *i == s && *md == mode) {
            return Ok(());
        }
        st.sources.push((mode.clone(), objc::retain(s)));
    }
    if ctx[7] != 0 {
        let md = static_mode(&mode);
        m.call(ctx[7], &[ctx[1], rl, md], &[])?;
    }
    l.wake_up();
    Ok(())
}

fn remove_source(m: &mut dyn Machine) -> Result<()> {
    let (rl, s, mode) = (m.x(0), m.x(1), mode_name(m.x(2)));
    let ctx = objc::try_payload(s, |d: &mut SourceData| d.context).unwrap_or_default();
    for md in remove_from(m, rl, s, Some(&mode), |st| &mut st.sources)? {
        if ctx[8] != 0 {
            let md = static_mode(&md);
            m.call(ctx[8], &[ctx[1], rl, md], &[])?;
        }
    }
    Ok(())
}

fn contains_source(m: &mut dyn Machine) -> Result<()> {
    let (rl, s, mode) = (m.x(0), m.x(1), mode_name(m.x(2)));
    let l = get(rl)?;
    let st = l.state.lock().unwrap();
    let has = st.holds(&st.sources, &mode).contains(&s);
    drop(st);
    ret_bool(m, has)
}

fn new_observer(
    activities: u64,
    repeats: bool,
    order: i64,
    block: u64,
    callout: u64,
    info: u64,
) -> Id {
    let obj = objc::create_instance(classes().observer);
    objc::payload(obj, |o: &mut ObserverData| {
        *o = ObserverData {
            activities,
            repeats,
            order,
            block,
            callout,
            info,
            valid: true,
        }
    });
    obj
}

fn observer_create(m: &mut dyn Machine) -> Result<()> {
    let (activities, repeats, order, callout, ctx) =
        (m.x(1), m.x(2) & 0xff != 0, m.x(3) as i64, m.x(4), m.x(5));
    let info = if ctx != 0 {
        // SAFETY: a CFRunLoopObserverContext: version, info, retain, ...
        let (info, retain): (u64, u64) = unsafe { (mem::read(ctx + 8), mem::read(ctx + 16)) };
        if retain != 0 && info != 0 {
            m.call(retain, &[info], &[])?;
        }
        info
    } else {
        0
    };
    let obj = new_observer(activities, repeats, order, 0, callout, info);
    ret(m, obj)
}

fn observer_create_with_handler(m: &mut dyn Machine) -> Result<()> {
    let (activities, repeats, order, block) = (m.x(1), m.x(2) & 0xff != 0, m.x(3) as i64, m.x(4));
    let b = blocks::copy(m, block)?;
    let obj = new_observer(activities, repeats, order, b, 0, 0);
    ret(m, obj)
}

fn invalidate_observer(m: &mut dyn Machine, o: Id) -> Result<()> {
    let block = objc::try_payload(o, |d: &mut ObserverData| {
        d.valid = false;
        std::mem::take(&mut d.block)
    })
    .unwrap_or(0);
    for rl in loops_holding(o, |st| &st.observers) {
        remove_from(m, rl, o, None, |st| &mut st.observers)?;
    }
    if block != 0 {
        blocks::release(m, block)?;
    }
    Ok(())
}

fn observer_invalidate(m: &mut dyn Machine) -> Result<()> {
    let o = m.x(0);
    invalidate_observer(m, o)
}

fn add_observer(m: &mut dyn Machine) -> Result<()> {
    let (rl, o, mode) = (m.x(0), m.x(1), mode_name(m.x(2)));
    let valid = objc::try_payload(o, |d: &mut ObserverData| d.valid).unwrap_or(false);
    let l = get(rl)?;
    let mut st = l.state.lock().unwrap();
    if valid && !st.observers.iter().any(|(md, i)| *i == o && *md == mode) {
        st.observers.push((mode, objc::retain(o)));
    }
    Ok(())
}

fn remove_observer(m: &mut dyn Machine) -> Result<()> {
    let (rl, o, mode) = (m.x(0), m.x(1), mode_name(m.x(2)));
    remove_from(m, rl, o, Some(&mode), |st| &mut st.observers).map(|_| ())
}

fn cf_timer_create(m: &mut dyn Machine) -> Result<()> {
    // (allocator, fireDate, interval, flags, order, callout, context)
    let (fire, interval, callout, ctx) = (m.d(0), m.d(1), m.x(3), m.x(4));
    let info = if ctx != 0 {
        // SAFETY: a CFRunLoopTimerContext: version, info, retain, ...
        unsafe { mem::read::<u64>(ctx + 8) }
    } else {
        0
    };
    let t = new_timer(
        classes().timer,
        fire,
        interval,
        interval > 0.0,
        Action::Callout { f: callout, info },
        0,
    );
    ret(m, t)
}

fn cf_add_timer(m: &mut dyn Machine) -> Result<()> {
    let (rl, t, mode) = (m.x(0), m.x(1), mode_name(m.x(2)));
    add_timer(rl, t, &mode)
}

/// `CFRunLoopContainsTimer(rl, timer, mode)`: whether the timer is in that
/// mode of the loop.
fn cf_contains_timer(m: &mut dyn Machine) -> Result<()> {
    let (rl, t, mode) = (m.x(0), m.x(1), mode_name(m.x(2)));
    let found = {
        let l = get(rl)?;
        let st = l.state.lock().unwrap();
        st.timers.iter().any(|(md, x)| *x == t && *md == mode)
    };
    m.set_x(0, found as u64);
    Ok(())
}

fn cf_remove_timer(m: &mut dyn Machine) -> Result<()> {
    let (rl, t, mode) = (m.x(0), m.x(1), mode_name(m.x(2)));
    remove_from(m, rl, t, Some(&mode), |st| &mut st.timers).map(|_| ())
}

fn cf_timer_invalidate(m: &mut dyn Machine) -> Result<()> {
    let t = m.x(0);
    invalidate_timer(m, t)
}

fn cf_timer_set_next(m: &mut dyn Machine) -> Result<()> {
    let (t, fire) = (m.x(0), m.d(0));
    if let Some(s) = timer_state(t) {
        let loops = {
            let mut s = s.lock().unwrap();
            s.fire = fire;
            s.loops.clone()
        };
        for rl in loops {
            get(rl)?.wake_up();
        }
    }
    Ok(())
}

fn cf_timer_get_next(m: &mut dyn Machine) -> Result<()> {
    let f = timer_state(m.x(0))
        .map(|s| s.lock().unwrap().fire)
        .unwrap_or(0.0);
    m.set_d(0, f);
    Ok(())
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CFRunLoopGetCurrent", cf_get_current),
        ("_CFRunLoopGetMain", cf_get_main),
        ("_CFRunLoopRun", cf_run),
        ("_CFRunLoopRunInMode", cf_run_in_mode),
        ("_CFRunLoopStop", cf_stop),
        ("_CFRunLoopWakeUp", cf_wake_up),
        ("_CFRunLoopIsWaiting", cf_is_waiting),
        ("_CFRunLoopPerformBlock", cf_perform_block),
        ("_CFRunLoopCopyCurrentMode", cf_copy_current_mode),
        ("_CFRunLoopAddCommonMode", cf_add_common_mode),
        ("_CFRunLoopSourceCreate", source_create),
        ("_CFRunLoopSourceSignal", source_signal),
        ("_CFRunLoopSourceInvalidate", source_invalidate),
        ("_CFRunLoopSourceIsValid", source_is_valid),
        ("_CFRunLoopAddSource", add_source),
        ("_CFRunLoopRemoveSource", remove_source),
        ("_CFRunLoopContainsSource", contains_source),
        ("_CFRunLoopObserverCreate", observer_create),
        (
            "_CFRunLoopObserverCreateWithHandler",
            observer_create_with_handler,
        ),
        ("_CFRunLoopObserverInvalidate", observer_invalidate),
        ("_CFRunLoopAddObserver", add_observer),
        ("_CFRunLoopRemoveObserver", remove_observer),
        ("_CFRunLoopTimerCreate", cf_timer_create),
        ("_CFRunLoopAddTimer", cf_add_timer),
        ("_CFRunLoopRemoveTimer", cf_remove_timer),
        ("_CFRunLoopContainsTimer", cf_contains_timer),
        ("_CFRunLoopTimerInvalidate", cf_timer_invalidate),
        ("_CFRunLoopTimerSetNextFireDate", cf_timer_set_next),
        ("_CFRunLoopTimerGetNextFireDate", cf_timer_get_next),
        ("_CFAbsoluteTimeGetCurrent", date::absolute_time_get_current),
    ]
}

crate::process_local! {
    static MODES: crate::process::Cell<(Id, Id, Id)> = const { crate::process::Cell::new((0, 0, 0)) };
}

fn mode_strings() -> (Id, Id, Id) {
    MODES.with(|c| {
        if c.get().0 == 0 {
            c.set((
                static_string(DEFAULT_MODE),
                static_string(COMMON_MODES),
                static_string(TRACKING_MODE),
            ));
        }
        c.get()
    })
}

fn word(v: u64) -> u64 {
    let p = mem::leak(8);
    // SAFETY: fresh 8-byte allocation.
    unsafe { mem::write(p, v) };
    p
}

pub(crate) fn data() -> Vec<(&'static str, u64)> {
    let (default, common, tracking) = mode_strings();
    vec![
        ("_kCFRunLoopDefaultMode", word(default)),
        ("_kCFRunLoopCommonModes", word(common)),
        ("_NSDefaultRunLoopMode", word(default)),
        ("_NSRunLoopCommonModes", word(common)),
        ("_UITrackingRunLoopMode", word(tracking)),
    ]
}

// ---- NSRunLoop ------------------------------------------------------------------

fn date_arg(m: &dyn Machine, i: usize) -> Option<f64> {
    date::time_of(m.x(i)).map(|t| t - date::now())
}

fn ns_run(m: &mut dyn Machine) -> Result<()> {
    let rl = m.x(0);
    while run(m, rl, DEFAULT_MODE, None, false)? != RUN_FINISHED {}
    Ok(())
}

fn ns_run_until(m: &mut dyn Machine) -> Result<()> {
    let rl = m.x(0);
    let limit = date_arg(m, 2).unwrap_or(0.0);
    let end = date::now() + limit;
    loop {
        let left = end - date::now();
        if left <= 0.0 || run(m, rl, DEFAULT_MODE, Some(left), false)? == RUN_FINISHED {
            return Ok(());
        }
    }
}

fn ns_run_mode_before(m: &mut dyn Machine) -> Result<()> {
    let (rl, mode) = (m.x(0), mode_name(m.x(2)));
    let limit = date_arg(m, 3).unwrap_or(0.0);
    let r = run(m, rl, &mode, Some(limit), true)?;
    ret_bool(m, r != RUN_FINISHED)
}

fn ns_accept_input(m: &mut dyn Machine) -> Result<()> {
    let (rl, mode) = (m.x(0), mode_name(m.x(2)));
    let limit = date_arg(m, 3).unwrap_or(0.0);
    run(m, rl, &mode, Some(limit), true)?;
    Ok(())
}

fn ns_add_timer(m: &mut dyn Machine) -> Result<()> {
    let (rl, t, mode) = (m.x(0), m.x(2), mode_name(m.x(3)));
    add_timer(rl, t, &mode)
}

fn ns_perform_block(m: &mut dyn Machine) -> Result<()> {
    let (rl, block) = (m.x(0), m.x(2));
    let b = blocks::copy(m, block)?;
    enqueue(rl, vec![COMMON_MODES.to_owned()], Job::Block(b))
}

fn ns_perform_block_modes(m: &mut dyn Machine) -> Result<()> {
    let (rl, modes, block) = (m.x(0), m.x(2), m.x(3));
    let b = blocks::copy(m, block)?;
    enqueue(rl, mode_names(modes), Job::Block(b))
}

fn ns_perform_selector(m: &mut dyn Machine) -> Result<()> {
    // performSelector:target:argument:order:modes:
    let (rl, sel, target, arg, modes) = (m.x(0), m.x(2), m.x(3), m.x(4), m.x(6));
    let job = Job::Perform {
        target: objc::retain(target),
        sel,
        arg: objc::retain(arg),
        done: None,
    };
    enqueue(rl, mode_names(modes), job)
}

fn ns_current_mode(m: &mut dyn Machine) -> Result<()> {
    let mode = get(m.x(0))?.state.lock().unwrap().running.last().cloned();
    ret(m, mode.map(|s| static_mode(&s)).unwrap_or(0))
}

// ---- NSTimer ---------------------------------------------------------------------

/// A repeating NSTimer sending `[target sel:timer]` every `interval`
/// seconds on `rl` in `mode`, for runtime classes driven by a run loop
/// (CADisplayLink). The caller owns the timer; [`stop_timer`] ends it.
pub(crate) fn repeating_timer(
    rl: Id,
    mode: &str,
    interval: f64,
    target: Id,
    sel: Sel,
) -> Result<Id> {
    let cls = objc::class_named("NSTimer").unwrap_or(0);
    let action = Action::Target {
        target: objc::retain(target),
        sel,
    };
    let t = new_timer(cls, date::now() + interval, interval, true, action, 0);
    add_timer(rl, t, mode)?;
    Ok(t)
}

/// Invalidates a timer from [`repeating_timer`] and releases it.
pub(crate) fn stop_timer(m: &mut dyn Machine, timer: Id) -> Result<()> {
    invalidate_timer(m, timer)?;
    objc::release(m, timer)
}

/// Adds an existing timer (made by [`repeating_timer`]) to another mode.
pub(crate) fn add_timer_mode(rl: Id, timer: Id, mode: &str) -> Result<()> {
    add_timer(rl, timer, mode)
}

/// A mode argument as its name.
pub(crate) fn mode_of(obj: Id) -> String {
    mode_name(obj)
}

fn timer_cls(m: &dyn Machine) -> Class {
    // The receiver is the class, or a subclass the app made.
    m.x(0)
}

fn timer_target(
    m: &mut dyn Machine,
    interval: f64,
    target: Id,
    sel: Sel,
    info: Id,
    repeats: bool,
) -> Id {
    let fire = date::now() + interval;
    let action = Action::Target {
        target: objc::retain(target),
        sel,
    };
    new_timer(timer_cls(m), fire, interval, repeats, action, info)
}

fn timer_block(m: &mut dyn Machine, interval: f64, repeats: bool, block: u64) -> Result<Id> {
    let cls = timer_cls(m);
    let b = blocks::copy(m, block)?;
    let fire = date::now() + interval;
    Ok(new_timer(cls, fire, interval, repeats, Action::Block(b), 0))
}

fn schedule(m: &mut dyn Machine, t: Id) -> Result<()> {
    add_timer(current_loop(), t, DEFAULT_MODE)?;
    let t = objc::autorelease(t);
    ret(m, t)
}

fn timer_scheduled_target(m: &mut dyn Machine) -> Result<()> {
    let args = (m.d(0), m.x(2), m.x(3), m.x(4), m.x(5) & 0xff != 0);
    let t = timer_target(m, args.0, args.1, args.2, args.3, args.4);
    schedule(m, t)
}

fn timer_with_target(m: &mut dyn Machine) -> Result<()> {
    let args = (m.d(0), m.x(2), m.x(3), m.x(4), m.x(5) & 0xff != 0);
    let t = timer_target(m, args.0, args.1, args.2, args.3, args.4);
    let t = objc::autorelease(t);
    ret(m, t)
}

fn timer_scheduled_block(m: &mut dyn Machine) -> Result<()> {
    let args = (m.d(0), m.x(2) & 0xff != 0, m.x(3));
    let t = timer_block(m, args.0, args.1, args.2)?;
    schedule(m, t)
}

fn timer_with_block(m: &mut dyn Machine) -> Result<()> {
    let args = (m.d(0), m.x(2) & 0xff != 0, m.x(3));
    let t = timer_block(m, args.0, args.1, args.2)?;
    let t = objc::autorelease(t);
    ret(m, t)
}

/// `-initWithFireDate:...` on an allocated timer: fills in its state.
fn init_timer(
    m: &mut dyn Machine,
    fire: f64,
    interval: f64,
    repeats: bool,
    action: Action,
    info: Id,
) -> Result<()> {
    let obj = m.x(0);
    let state = TimerState {
        fire,
        interval: if repeats && interval <= 0.0 {
            0.0001
        } else {
            interval
        },
        repeats,
        valid: true,
        user_info: objc::retain(info),
        action,
        ..TimerState::default()
    };
    objc::payload(obj, |t: &mut TimerData| t.0 = Arc::new(Mutex::new(state)));
    ret(m, obj)
}

fn timer_init_target(m: &mut dyn Machine) -> Result<()> {
    // initWithFireDate:interval:target:selector:userInfo:repeats:
    let fire = date::time_of(m.x(2)).unwrap_or_else(date::now);
    let action = Action::Target {
        target: objc::retain(m.x(3)),
        sel: m.x(4),
    };
    let (interval, info, repeats) = (m.d(0), m.x(5), m.x(6) & 0xff != 0);
    init_timer(m, fire, interval, repeats, action, info)
}

fn timer_init_block(m: &mut dyn Machine) -> Result<()> {
    // initWithFireDate:interval:repeats:block:
    let fire = date::time_of(m.x(2)).unwrap_or_else(date::now);
    let (interval, repeats, block) = (m.d(0), m.x(3) & 0xff != 0, m.x(4));
    let b = blocks::copy(m, block)?;
    init_timer(m, fire, interval, repeats, Action::Block(b), 0)
}

fn timer_invalidate(m: &mut dyn Machine) -> Result<()> {
    let t = m.x(0);
    invalidate_timer(m, t)
}

fn timer_fire(m: &mut dyn Machine) -> Result<()> {
    let t = m.x(0);
    let Some(state) = timer_state(t) else {
        return Ok(());
    };
    let (valid, repeats, fire) = {
        let s = state.lock().unwrap();
        (s.valid, s.repeats, s.fire)
    };
    if !valid {
        return Ok(());
    }
    // Firing by hand doesn't move a repeating timer's schedule.
    fire_timer(m, t)?;
    if repeats {
        state.lock().unwrap().fire = fire;
    }
    Ok(())
}

fn timer_field(m: &mut dyn Machine, f: fn(&TimerState) -> u64) -> Result<()> {
    let v = timer_state(m.x(0))
        .map(|s| f(&s.lock().unwrap()))
        .unwrap_or(0);
    ret(m, v)
}

fn timer_float(m: &mut dyn Machine, f: fn(&TimerState) -> f64) -> Result<()> {
    let v = timer_state(m.x(0))
        .map(|s| f(&s.lock().unwrap()))
        .unwrap_or(0.0);
    m.set_d(0, v);
    Ok(())
}

// ---- performSelector on NSObject --------------------------------------------------

fn perform_after_delay(m: &mut dyn Machine) -> Result<()> {
    // performSelector:withObject:afterDelay:(inModes:)
    let (target, sel, arg, delay) = (m.x(0), m.x(2), m.x(3), m.d(0));
    let modes = if m.x(1) == objc::sel("performSelector:withObject:afterDelay:inModes:") {
        mode_names(m.x(4))
    } else {
        vec![DEFAULT_MODE.to_owned()]
    };
    let action = Action::Perform {
        target: objc::retain(target),
        sel,
        arg: objc::retain(arg),
    };
    let t = new_timer(classes().timer, date::now() + delay, 0.0, false, action, 0);
    let rl = current_loop();
    for mode in modes {
        add_timer(rl, t, &mode)?;
    }
    objc::release(m, t)
}

fn cancel_performs(m: &mut dyn Machine) -> Result<()> {
    // +cancelPreviousPerformRequestsWithTarget:(selector:object:)
    let target = m.x(2);
    let filter =
        (m.x(1) != objc::sel("cancelPreviousPerformRequestsWithTarget:")).then(|| (m.x(3), m.x(4)));
    let l = get(current_loop())?;
    let timers: Vec<Id> = l
        .state
        .lock()
        .unwrap()
        .timers
        .iter()
        .map(|&(_, t)| t)
        .collect();
    for t in timers {
        let hit = timer_state(t).is_some_and(|s| match s.lock().unwrap().action {
            Action::Perform {
                target: tg,
                sel,
                arg,
            } => {
                tg == target
                    && filter.is_none_or(|(fs, fa)| fs == sel && (fa == arg || objc_equal(fa, arg)))
            }
            _ => false,
        });
        if hit {
            invalidate_timer(m, t)?;
        }
    }
    Ok(())
}

fn objc_equal(a: Id, b: Id) -> bool {
    a != 0 && b != 0 && super::objects_equal(a, b)
}

/// Runs `[target sel:arg]` on `rl`'s thread, now if that is this thread
/// and the caller waits, and waits for it if asked.
fn perform_on(
    m: &mut dyn Machine,
    rl: Id,
    target: Id,
    sel: Sel,
    arg: Id,
    wait: bool,
    modes: Vec<String>,
) -> Result<()> {
    if wait && rl == current_loop() {
        return perform(m, target, sel, arg);
    }
    let done = wait.then(|| Arc::new(Done::default()));
    let job = Job::Perform {
        target: objc::retain(target),
        sel,
        arg: objc::retain(arg),
        done: done.clone(),
    };
    enqueue(rl, modes, job)?;
    match done {
        Some(d) => d.wait(),
        None => Ok(()),
    }
}

fn perform_on_main(m: &mut dyn Machine) -> Result<()> {
    // performSelectorOnMainThread:withObject:waitUntilDone:(modes:)
    let (target, sel, arg, wait) = (m.x(0), m.x(2), m.x(3), m.x(4) & 0xff != 0);
    let modes =
        if m.x(1) == objc::sel("performSelectorOnMainThread:withObject:waitUntilDone:modes:") {
            mode_names(m.x(5))
        } else {
            vec![COMMON_MODES.to_owned()]
        };
    perform_on(m, main_loop(), target, sel, arg, wait, modes)
}

fn perform_on_thread(m: &mut dyn Machine) -> Result<()> {
    // performSelector:onThread:withObject:waitUntilDone:(modes:)
    let (target, sel, thread, arg, wait) = (m.x(0), m.x(2), m.x(3), m.x(4), m.x(5) & 0xff != 0);
    let modes = if m.x(1) == objc::sel("performSelector:onThread:withObject:waitUntilDone:modes:") {
        mode_names(m.x(6))
    } else {
        vec![COMMON_MODES.to_owned()]
    };
    let rl = super::thread::run_loop_of(thread)?;
    perform_on(m, rl, target, sel, arg, wait, modes)
}

/// Makes `rl` this thread's run loop (for NSThread, which makes its
/// thread's loop before the thread starts, so others can queue on it).
pub(crate) fn adopt(rl: Id) {
    CURRENT.with(|c| c.set(rl));
}

/// A run loop for a thread that hasn't started yet.
pub(crate) fn new_thread_loop() -> Id {
    new_loop(false)
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let run_loop = define_class("NSRunLoop", Some(nsobject), true);
    let source = define_class("__NSCFRunLoopSource", Some(nsobject), true);
    let observer = define_class("__NSCFRunLoopObserver", Some(nsobject), true);
    let timer = define_class("NSTimer", Some(nsobject), true);
    CLASSES.with(|c| {
        c.set(Classes {
            run_loop,
            source,
            observer,
            timer,
        })
    });
    for (sel, f) in [
        ("currentRunLoop", (|m| ret(m, current_loop())) as HostFn),
        ("mainRunLoop", |m| ret(m, main_loop())),
    ] {
        cm(run_loop, sel, f);
    }
    for (sel, f) in [
        ("getCFRunLoop", super::returns_self as HostFn),
        ("run", ns_run),
        ("runUntilDate:", ns_run_until),
        ("runMode:beforeDate:", ns_run_mode_before),
        ("acceptInputForMode:beforeDate:", ns_accept_input),
        ("addTimer:forMode:", ns_add_timer),
        ("performBlock:", ns_perform_block),
        ("performInModes:block:", ns_perform_block_modes),
        (
            "performSelector:target:argument:order:modes:",
            ns_perform_selector,
        ),
        ("currentMode", ns_current_mode),
        ("retain", super::returns_self),
        ("release", |_| Ok(())),
        ("autorelease", super::returns_self),
    ] {
        im(run_loop, sel, f);
    }

    for (sel, f) in [
        (
            "scheduledTimerWithTimeInterval:target:selector:userInfo:repeats:",
            timer_scheduled_target as HostFn,
        ),
        (
            "timerWithTimeInterval:target:selector:userInfo:repeats:",
            timer_with_target,
        ),
        (
            "scheduledTimerWithTimeInterval:repeats:block:",
            timer_scheduled_block,
        ),
        ("timerWithTimeInterval:repeats:block:", timer_with_block),
    ] {
        cm(timer, sel, f);
    }
    for (sel, f) in [
        (
            "initWithFireDate:interval:target:selector:userInfo:repeats:",
            timer_init_target as HostFn,
        ),
        ("initWithFireDate:interval:repeats:block:", timer_init_block),
        ("invalidate", timer_invalidate),
        ("fire", timer_fire),
        ("isValid", |m| timer_field(m, |s| s.valid as u64)),
        ("userInfo", |m| timer_field(m, |s| s.user_info)),
        ("timeInterval", |m| {
            timer_float(m, |s| if s.repeats { s.interval } else { 0.0 })
        }),
        ("tolerance", |m| timer_float(m, |s| s.tolerance)),
        ("setTolerance:", |m| {
            let v = m.d(0);
            if let Some(s) = timer_state(m.x(0)) {
                s.lock().unwrap().tolerance = v;
            }
            Ok(())
        }),
        ("fireDate", |m| {
            let f = timer_state(m.x(0))
                .map(|s| s.lock().unwrap().fire)
                .unwrap_or(0.0);
            ret(m, date::date(f))
        }),
        ("setFireDate:", |m| {
            let f = date::time_of(m.x(2)).unwrap_or_else(date::now);
            m.set_d(0, f);
            cf_timer_set_next(m)
        }),
    ] {
        im(timer, sel, f);
    }

    for sel in [
        "performSelector:withObject:afterDelay:",
        "performSelector:withObject:afterDelay:inModes:",
    ] {
        im(nsobject, sel, perform_after_delay);
    }
    for sel in [
        "performSelectorOnMainThread:withObject:waitUntilDone:",
        "performSelectorOnMainThread:withObject:waitUntilDone:modes:",
    ] {
        im(nsobject, sel, perform_on_main);
    }
    for sel in [
        "performSelector:onThread:withObject:waitUntilDone:",
        "performSelector:onThread:withObject:waitUntilDone:modes:",
    ] {
        im(nsobject, sel, perform_on_thread);
    }
    for sel in [
        "cancelPreviousPerformRequestsWithTarget:",
        "cancelPreviousPerformRequestsWithTarget:selector:object:",
    ] {
        cm(nsobject, sel, cancel_performs);
    }
}
