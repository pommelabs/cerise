//! NSThread: each one runs on a host thread of its own, with its own run
//! loop. The thread object for a thread that NSThread didn't start (the
//! main thread, pthreads, dispatch workers) is made when first asked for.

use std::sync::{Arc, Mutex};

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::{date, ret, ret_bool, runloop};
use crate::objc::{self, Class, Id, Payload, Sel};
use crate::process::{self, ThreadStart, ThreadWork};
use crate::{blocks, libsystem};

#[derive(Default)]
struct ThreadState {
    target: Id,
    selector: Sel,
    argument: Id,
    block: u64,
    name: Id,
    dictionary: Id,
    run_loop: Id,
    stack_size: u64,
    quality: u64,
    priority: f64,
    started: bool,
    executing: bool,
    finished: bool,
    cancelled: bool,
    main: bool,
}

#[derive(Default)]
struct ThreadData(Arc<Mutex<ThreadState>>);

impl Payload for ThreadData {
    fn references(&self) -> Vec<Id> {
        let s = self.0.lock().unwrap();
        [s.target, s.argument, s.block, s.name, s.dictionary]
            .into_iter()
            .filter(|&o| o != 0)
            .collect()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

crate::process_local! {
    static CLASS: crate::process::Cell<Class> = const { crate::process::Cell::new(0) };
    static MAIN: Mutex<Id> = Mutex::new(0);
}

thread_local! {
    static CURRENT: std::cell::Cell<Id> = const { std::cell::Cell::new(0) };
}

fn state(thread: Id) -> Result<Arc<Mutex<ThreadState>>> {
    objc::try_payload(thread, |t: &mut ThreadData| t.0.clone())
        .ok_or_else(|| Trap::Crash(format!("{thread:#x} is not an NSThread")))
}

/// Gives a new thread object its state.
fn init_state(obj: Id, s: ThreadState) {
    objc::payload(obj, |t: &mut ThreadData| {
        t.0 = Arc::new(Mutex::new(ThreadState {
            priority: 0.5,
            quality: 0xff,
            stack_size: 512 * 1024,
            ..s
        }))
    });
}

fn adopt_current(main: bool) -> Id {
    let obj = objc::create_instance(CLASS.with(|c| c.get()));
    init_state(
        obj,
        ThreadState {
            run_loop: runloop::current_loop(),
            started: true,
            executing: true,
            main,
            ..ThreadState::default()
        },
    );
    obj
}

/// The main thread's NSThread.
pub fn main_thread() -> Id {
    if libsystem::thread::is_main() {
        return current_thread();
    }
    MAIN.with(|m| *m.lock().unwrap())
}

/// This thread's NSThread.
pub fn current_thread() -> Id {
    CURRENT.with(|c| {
        if c.get() == 0 {
            let main = libsystem::thread::is_main();
            let obj = if main {
                MAIN.with(|m| {
                    let mut m = m.lock().unwrap();
                    if *m == 0 {
                        *m = adopt_current(true);
                    }
                    *m
                })
            } else {
                adopt_current(false)
            };
            c.set(obj);
        }
        c.get()
    })
}

/// The run loop of `thread`, for `performSelector:onThread:`.
pub(crate) fn run_loop_of(thread: Id) -> Result<Id> {
    Ok(state(thread)?.lock().unwrap().run_loop)
}

fn init_with_target(m: &mut dyn Machine) -> Result<()> {
    let (obj, target, sel, arg) = (m.x(0), m.x(2), m.x(3), m.x(4));
    init_state(
        obj,
        ThreadState {
            target: objc::retain(target),
            selector: sel,
            argument: objc::retain(arg),
            run_loop: runloop::new_thread_loop(),
            ..ThreadState::default()
        },
    );
    ret(m, obj)
}

fn init_with_block(m: &mut dyn Machine) -> Result<()> {
    let (obj, block) = (m.x(0), m.x(2));
    let b = blocks::copy(m, block)?;
    init_state(
        obj,
        ThreadState {
            block: b,
            run_loop: runloop::new_thread_loop(),
            ..ThreadState::default()
        },
    );
    ret(m, obj)
}

fn init(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    init_state(
        obj,
        ThreadState {
            run_loop: runloop::new_thread_loop(),
            ..ThreadState::default()
        },
    );
    ret(m, obj)
}

fn start(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let s = state(obj)?;
    let rl = {
        let mut s = s.lock().unwrap();
        if s.started {
            return Err(Trap::Crash(
                "-[NSThread start]: attempt to start the thread again".into(),
            ));
        }
        s.started = true;
        s.executing = true;
        s.run_loop
    };
    objc::retain(obj);
    let started = process::spawn(ThreadStart {
        started: Box::new(libsystem::thread::mark_secondary),
        work: ThreadWork::Host(Box::new(move |m| {
            CURRENT.with(|c| c.set(obj));
            runloop::adopt(rl);
            let token = objc::pool_push();
            let result = objc::send(m, obj, "main", &[]).map(|_| ());
            let popped = objc::pool_pop(m, token);
            if let Ok(s) = state(obj) {
                let mut s = s.lock().unwrap();
                s.executing = false;
                s.finished = true;
            }
            let released = objc::release(m, obj);
            result.and(popped).and(released)
        })),
    });
    if !started {
        return Err(Trap::MissingFunction(
            "-[NSThread start] (the front end can't start threads)".into(),
        ));
    }
    Ok(())
}

fn thread_main(m: &mut dyn Machine) -> Result<()> {
    let s = state(m.x(0))?;
    let (block, target, sel, arg) = {
        let s = s.lock().unwrap();
        (s.block, s.target, s.selector, s.argument)
    };
    if block != 0 {
        blocks::invoke(m, block, &[])
    } else if target != 0 {
        let imp = objc::resolve(target, sel)?;
        m.call(imp, &[target, sel, arg], &[])
    } else {
        Ok(())
    }
}

fn detach_selector(m: &mut dyn Machine) -> Result<()> {
    // +detachNewThreadSelector:toTarget:withObject:
    let (sel, target, arg) = (m.x(2), m.x(3), m.x(4));
    let obj = objc::create_instance(CLASS.with(|c| c.get()));
    init_state(
        obj,
        ThreadState {
            target: objc::retain(target),
            selector: sel,
            argument: objc::retain(arg),
            run_loop: runloop::new_thread_loop(),
            ..ThreadState::default()
        },
    );
    m.set_x(0, obj);
    start(m)?;
    objc::release(m, obj)
}

fn detach_block(m: &mut dyn Machine) -> Result<()> {
    let block = m.x(2);
    let b = blocks::copy(m, block)?;
    let obj = objc::create_instance(CLASS.with(|c| c.get()));
    init_state(
        obj,
        ThreadState {
            block: b,
            run_loop: runloop::new_thread_loop(),
            ..ThreadState::default()
        },
    );
    m.set_x(0, obj);
    start(m)?;
    objc::release(m, obj)
}

fn sleep_for(seconds: f64) -> Result<()> {
    let Some(until) = date::deadline_in(seconds) else {
        loop {
            if process::ending() {
                return Err(Trap::Exit(0));
            }
            crate::sched::sleep(std::time::Duration::from_millis(50));
        }
    };
    loop {
        if process::ending() {
            return Err(Trap::Exit(0));
        }
        let now = crate::sched::now();
        if now >= until {
            return Ok(());
        }
        crate::sched::sleep((until - now).min(std::time::Duration::from_millis(50)));
    }
}

fn field(m: &mut dyn Machine, f: fn(&ThreadState) -> u64) -> Result<()> {
    let v = f(&state(m.x(0))?.lock().unwrap());
    ret(m, v)
}

fn set_field(m: &mut dyn Machine, f: fn(&mut ThreadState, u64)) -> Result<()> {
    let v = m.x(2);
    f(&mut state(m.x(0))?.lock().unwrap(), v);
    Ok(())
}

fn set_name(m: &mut dyn Machine) -> Result<()> {
    let (obj, name) = (m.x(0), m.x(2));
    let copy = objc::send(m, name, "copy", &[])?;
    let old = std::mem::replace(&mut state(obj)?.lock().unwrap().name, copy);
    objc::release(m, old)
}

fn thread_dictionary(m: &mut dyn Machine) -> Result<()> {
    let s = state(m.x(0))?;
    let mut s = s.lock().unwrap();
    if s.dictionary == 0 {
        let cls = objc::class_named("NSMutableDictionary").expect("NSMutableDictionary is defined");
        s.dictionary = objc::create_instance(cls);
    }
    let d = s.dictionary;
    drop(s);
    ret(m, d)
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSThread", Some(nsobject), true);
    CLASS.with(|c| c.set(cls));
    for (sel, f) in [
        ("currentThread", (|m| ret(m, current_thread())) as HostFn),
        ("mainThread", |m| ret(m, main_thread())),
        ("isMainThread", |m| {
            ret_bool(m, libsystem::thread::is_main())
        }),
        ("isMultiThreaded", |m| ret_bool(m, true)),
        (
            "detachNewThreadSelector:toTarget:withObject:",
            detach_selector,
        ),
        ("detachNewThreadWithBlock:", detach_block),
        ("sleepForTimeInterval:", |m| sleep_for(m.d(0))),
        ("sleepUntilDate:", |m| {
            let t = date::time_of(m.x(2)).unwrap_or(0.0) - date::now();
            sleep_for(t)
        }),
        ("threadPriority", |m| {
            m.set_d(0, 0.5);
            Ok(())
        }),
        ("setThreadPriority:", |m| ret_bool(m, true)),
        ("callStackSymbols", |m| ret(m, super::array(&[]))),
        ("callStackReturnAddresses", |m| ret(m, super::array(&[]))),
        ("exit", |_| Err(Trap::Exit(0))),
    ] {
        cm(cls, sel, f);
    }
    for (sel, f) in [
        ("init", init as HostFn),
        ("initWithTarget:selector:object:", init_with_target),
        ("initWithBlock:", init_with_block),
        ("start", start),
        ("main", thread_main),
        ("cancel", |m| set_field(m, |s, _| s.cancelled = true)),
        ("isCancelled", |m| field(m, |s| s.cancelled as u64)),
        ("isExecuting", |m| field(m, |s| s.executing as u64)),
        ("isFinished", |m| field(m, |s| s.finished as u64)),
        ("isMainThread", |m| field(m, |s| s.main as u64)),
        // An unnamed thread's name is empty, not nil, as on iOS.
        ("name", |m| {
            let name = state(m.x(0))?.lock().unwrap().name;
            let name = if name == 0 { super::string("") } else { name };
            ret(m, name)
        }),
        ("setName:", set_name),
        ("stackSize", |m| field(m, |s| s.stack_size)),
        ("setStackSize:", |m| set_field(m, |s, v| s.stack_size = v)),
        ("qualityOfService", |m| field(m, |s| s.quality)),
        ("setQualityOfService:", |m| {
            set_field(m, |s, v| s.quality = v)
        }),
        ("threadPriority", |m| {
            let p = state(m.x(0))?.lock().unwrap().priority;
            m.set_d(0, p);
            Ok(())
        }),
        ("setThreadPriority:", |m| {
            let p = m.d(0);
            state(m.x(0))?.lock().unwrap().priority = p;
            Ok(())
        }),
        ("threadDictionary", thread_dictionary),
    ] {
        im(cls, sel, f);
    }
}
