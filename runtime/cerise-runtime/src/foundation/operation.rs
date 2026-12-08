//! NSOperation, NSBlockOperation and NSOperationQueue, on dispatch queues.
//!
//! A queue runs its ready operations (those whose dependencies have
//! finished) on a dispatch queue: the main queue for `mainQueue`, a serial
//! queue when at most one operation may run at once, a concurrent one
//! otherwise. When an operation finishes, every queue looks again for
//! operations that have become ready.
//!
//! An asynchronous operation (one that overrides `isAsynchronous` and
//! finishes later, reporting it through key-value observing) counts as
//! finished when its `start` returns: key-value observing is not
//! implemented yet.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::{ret, ret_bool};
use crate::objc::{self, Class, Id, Payload};
use crate::{blocks, dispatch, process};

#[derive(Default)]
struct OpState {
    executing: bool,
    finished: bool,
    cancelled: bool,
    /// Retained.
    dependencies: Vec<Id>,
    completion: u64,
    /// NSBlockOperation's blocks (copied).
    blocks: Vec<u64>,
    name: Id,
    queue_priority: i64,
    quality: i64,
}

#[derive(Default)]
struct OpData(Arc<Mutex<OpState>>);

impl Payload for OpData {
    fn references(&self) -> Vec<Id> {
        let s = self.0.lock().unwrap();
        let mut v = s.dependencies.clone();
        v.extend(s.blocks.iter().copied());
        v.extend([s.completion, s.name].into_iter().filter(|&x| x != 0));
        v
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

struct QueueState {
    /// The dispatch queue operations run on (retained; not for the main
    /// queue).
    serial: Id,
    concurrent: Id,
    main: bool,
    /// Added operations not yet started (retained).
    pending: Vec<Id>,
    /// Operations running (retained).
    running: Vec<Id>,
    max: i64,
    suspended: bool,
    name: Id,
    quality: i64,
    /// The dispatch queue set as `underlyingQueue` (retained), which
    /// operations run on instead.
    underlying: Id,
}

#[derive(Default)]
struct QueueData(Option<Arc<Mutex<QueueState>>>);

impl Payload for QueueData {
    fn references(&self) -> Vec<Id> {
        let Some(q) = &self.0 else {
            return Vec::new();
        };
        let q = q.lock().unwrap();
        let mut v: Vec<Id> = q.pending.iter().chain(&q.running).copied().collect();
        v.extend(
            [q.serial, q.concurrent, q.name, q.underlying]
                .into_iter()
                .filter(|&x| x != 0),
        );
        v
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

crate::process_local! {
    static CLASSES: crate::process::Cell<(Class, Class)> = const { crate::process::Cell::new((0, 0)) };
    static MAIN: Mutex<Id> = Mutex::new(0);
    /// Every queue, to look for newly ready operations.
    static QUEUE_OBJECTS: Mutex<Vec<Id>> = Mutex::new(Vec::new());
}

thread_local! {
    /// The operation queues whose operations this thread is running.
    static CURRENT: std::cell::RefCell<Vec<Id>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn op(obj: Id) -> Arc<Mutex<OpState>> {
    objc::payload(obj, |d: &mut OpData| d.0.clone())
}

fn queue_state(obj: Id) -> Arc<Mutex<QueueState>> {
    if let Some(q) = objc::payload(obj, |d: &mut QueueData| d.0.clone()) {
        return q;
    }
    let q = Arc::new(Mutex::new(QueueState {
        serial: dispatch::create_queue(true, "NSOperationQueue"),
        concurrent: dispatch::create_queue(false, "NSOperationQueue"),
        main: false,
        pending: Vec::new(),
        running: Vec::new(),
        max: -1,
        suspended: false,
        name: 0,
        quality: -1,
        underlying: 0,
    }));
    objc::payload(obj, |d: &mut QueueData| d.0 = Some(q.clone()));
    q
}

fn is_finished(m: &mut dyn Machine, obj: Id) -> Result<bool> {
    Ok(objc::send(m, obj, "isFinished", &[])? & 0xff != 0)
}

fn is_ready(m: &mut dyn Machine, obj: Id) -> Result<bool> {
    let s = op(obj);
    let (cancelled, deps) = {
        let s = s.lock().unwrap();
        (s.cancelled, s.dependencies.clone())
    };
    if cancelled {
        return Ok(true);
    }
    for d in deps {
        if !is_finished(m, d)? {
            return Ok(false);
        }
    }
    Ok(true)
}

// ---- NSOperation --------------------------------------------------------------

fn start(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let s = op(obj);
    let cancelled = {
        let mut s = s.lock().unwrap();
        if s.executing || s.finished {
            return Ok(());
        }
        s.executing = !s.cancelled;
        s.cancelled
    };
    let result = if cancelled {
        Ok(0)
    } else {
        objc::send(m, obj, "main", &[])
    };
    let completion = {
        let mut s = s.lock().unwrap();
        s.executing = false;
        s.finished = true;
        s.completion
    };
    result?;
    if completion != 0 {
        blocks::invoke(m, completion, &[])?;
    }
    Ok(())
}

fn block_main(m: &mut dyn Machine) -> Result<()> {
    let blocks = op(m.x(0)).lock().unwrap().blocks.clone();
    for b in blocks {
        blocks::invoke(m, b, &[])?;
    }
    Ok(())
}

fn add_block(m: &mut dyn Machine, obj: Id, block: u64) -> Result<()> {
    let b = blocks::copy(m, block)?;
    op(obj).lock().unwrap().blocks.push(b);
    Ok(())
}

fn flag(m: &mut dyn Machine, f: fn(&OpState) -> bool) -> Result<()> {
    let v = f(&op(m.x(0)).lock().unwrap());
    ret_bool(m, v)
}

fn wait_until_finished(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    loop {
        if is_finished(m, obj)? {
            return Ok(());
        }
        if process::ending() {
            return Err(Trap::Exit(0));
        }
        crate::sched::sleep(Duration::from_millis(1));
    }
}

// ---- NSOperationQueue -----------------------------------------------------------

/// Starts the queue's operations that are ready, up to its limit.
fn pump(m: &mut dyn Machine, queue_obj: Id) -> Result<()> {
    let q = queue_state(queue_obj);
    loop {
        let (candidates, room, suspended) = {
            let s = q.lock().unwrap();
            let limit = if s.max < 0 { i64::MAX } else { s.max };
            let room = (limit - s.running.len() as i64).max(0) as usize;
            (s.pending.clone(), room, s.suspended)
        };
        if suspended || room == 0 {
            return Ok(());
        }
        let mut chosen = None;
        for c in candidates {
            if is_ready(m, c)? {
                chosen = Some(c);
                break;
            }
        }
        let Some(o) = chosen else {
            return Ok(());
        };
        let target = {
            let mut s = q.lock().unwrap();
            s.pending.retain(|&p| p != o);
            s.running.push(o);
            if s.main {
                dispatch::main_queue()
            } else if s.underlying != 0 {
                s.underlying
            } else if s.max == 1 {
                s.serial
            } else {
                s.concurrent
            }
        };
        let q2 = q.clone();
        dispatch::async_host(
            target,
            Box::new(move |m| {
                CURRENT.with(|c| c.borrow_mut().push(queue_obj));
                let result = objc::send(m, o, "start", &[]);
                CURRENT.with(|c| c.borrow_mut().pop());
                q2.lock().unwrap().running.retain(|&r| r != o);
                objc::release(m, o)?;
                result?;
                pump_all(m)
            }),
        )?;
    }
}

/// Looks for newly ready operations on every queue.
fn pump_all(m: &mut dyn Machine) -> Result<()> {
    let queues: Vec<Id> = all_queue_objects();
    for q in queues {
        pump(m, q)?;
    }
    Ok(())
}

fn all_queue_objects() -> Vec<Id> {
    QUEUE_OBJECTS.with(|q| q.lock().unwrap().clone())
}

fn add_operation(m: &mut dyn Machine, queue_obj: Id, o: Id) -> Result<()> {
    let s = op(o);
    {
        let s = s.lock().unwrap();
        if s.executing || s.finished {
            return Err(Trap::Crash(
                "-[NSOperationQueue addOperation:]: operation is executing or finished and cannot be enqueued".into(),
            ));
        }
    }
    objc::retain(o);
    queue_state(queue_obj).lock().unwrap().pending.push(o);
    pump(m, queue_obj)
}

fn new_block_operation(m: &mut dyn Machine, block: u64) -> Result<Id> {
    let cls = CLASSES.with(|c| c.get()).1;
    let o = objc::create_instance(cls);
    add_block(m, o, block)?;
    Ok(o)
}

fn wait_all(m: &mut dyn Machine, queue_obj: Id) -> Result<()> {
    let q = queue_state(queue_obj);
    loop {
        {
            let s = q.lock().unwrap();
            if s.pending.is_empty() && s.running.is_empty() {
                return Ok(());
            }
        }
        if process::ending() {
            return Err(Trap::Exit(0));
        }
        // The main queue's operations need this thread if it is the main one.
        if crate::libsystem::thread::is_main() {
            dispatch::drain_main(m)?;
        }
        crate::sched::sleep(Duration::from_millis(1));
    }
}

fn queue_init(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    queue_state(obj);
    QUEUE_OBJECTS.with(|q| q.lock().unwrap().push(obj));
    ret(m, obj)
}

fn queue_dealloc(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    QUEUE_OBJECTS.with(|q| q.lock().unwrap().retain(|&x| x != obj));
    objc::dispose(m, obj)
}

fn main_queue(m: &mut dyn Machine) -> Result<()> {
    let existing = MAIN.with(|q| *q.lock().unwrap());
    if existing != 0 {
        return ret(m, existing);
    }
    let cls = CLASSES.with(|c| c.get()).0;
    let obj = objc::make_immortal(objc::create_instance(cls));
    let q = queue_state(obj);
    {
        let mut s = q.lock().unwrap();
        s.main = true;
        s.max = 1;
    }
    QUEUE_OBJECTS.with(|q| q.lock().unwrap().push(obj));
    MAIN.with(|q| *q.lock().unwrap() = obj);
    ret(m, obj)
}

/// The NSOperationQueue running the current operation, or the main queue
/// on the main thread.
fn current_queue(m: &mut dyn Machine) -> Result<()> {
    if let Some(q) = CURRENT.with(|c| c.borrow().last().copied()) {
        return ret(m, q);
    }
    if crate::libsystem::thread::is_main() {
        return main_queue(m);
    }
    ret(m, 0)
}

/// Whether `queue` is the NSOperationQueue this thread is running, for
/// NSNotificationCenter's block observers.
pub(crate) fn is_current_queue(queue: Id) -> bool {
    CURRENT.with(|c| c.borrow().last() == Some(&queue))
        || crate::libsystem::thread::is_main()
            && CURRENT.with(|c| c.borrow().is_empty())
            && MAIN.with(|q| *q.lock().unwrap()) == queue
}

/// Adds a runtime job to `queue` as a block operation would run.
pub(crate) fn add_host_job(queue: Id, job: dispatch::HostJob) -> Result<()> {
    let q = queue_state(queue);
    let target = {
        let s = q.lock().unwrap();
        if s.main {
            dispatch::main_queue()
        } else if s.underlying != 0 {
            s.underlying
        } else if s.max == 1 {
            s.serial
        } else {
            s.concurrent
        }
    };
    dispatch::async_host(
        target,
        Box::new(move |m| {
            CURRENT.with(|c| c.borrow_mut().push(queue));
            let r = job(m);
            CURRENT.with(|c| c.borrow_mut().pop());
            r
        }),
    )
}

fn queue_field(m: &mut dyn Machine, f: fn(&QueueState) -> u64) -> Result<()> {
    let v = f(&queue_state(m.x(0)).lock().unwrap());
    ret(m, v)
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let operation = define_class("NSOperation", Some(nsobject), true);
    let block_operation = define_class("NSBlockOperation", Some(operation), true);
    let queue = define_class("NSOperationQueue", Some(nsobject), true);
    CLASSES.with(|c| c.set((queue, block_operation)));

    for (sel, f) in [
        ("start", start as HostFn),
        ("main", |_| Ok(())),
        ("cancel", |m| {
            op(m.x(0)).lock().unwrap().cancelled = true;
            pump_all(m)
        }),
        ("isCancelled", |m| flag(m, |s| s.cancelled)),
        ("isExecuting", |m| flag(m, |s| s.executing)),
        ("isFinished", |m| flag(m, |s| s.finished)),
        ("isConcurrent", |m| ret_bool(m, false)),
        ("isAsynchronous", |m| ret_bool(m, false)),
        ("isReady", |m| {
            let obj = m.x(0);
            let v = is_ready(m, obj)?;
            ret_bool(m, v)
        }),
        ("addDependency:", |m| {
            let (obj, d) = (m.x(0), m.x(2));
            objc::retain(d);
            op(obj).lock().unwrap().dependencies.push(d);
            Ok(())
        }),
        ("removeDependency:", |m| {
            let (obj, d) = (m.x(0), m.x(2));
            let removed = {
                let s = op(obj);
                let mut s = s.lock().unwrap();
                let before = s.dependencies.len();
                s.dependencies.retain(|&x| x != d);
                before != s.dependencies.len()
            };
            if removed {
                objc::release(m, d)?;
            }
            Ok(())
        }),
        ("dependencies", |m| {
            let deps = op(m.x(0)).lock().unwrap().dependencies.clone();
            ret(m, super::array(&deps))
        }),
        ("completionBlock", |m| {
            let v = op(m.x(0)).lock().unwrap().completion;
            ret(m, v)
        }),
        ("setCompletionBlock:", |m| {
            let (obj, b) = (m.x(0), m.x(2));
            let b = if b == 0 { 0 } else { blocks::copy(m, b)? };
            let old = std::mem::replace(&mut op(obj).lock().unwrap().completion, b);
            if old != 0 {
                blocks::release(m, old)?;
            }
            Ok(())
        }),
        ("waitUntilFinished", wait_until_finished),
        ("name", |m| {
            let v = op(m.x(0)).lock().unwrap().name;
            ret(m, v)
        }),
        ("setName:", |m| {
            let (obj, n) = (m.x(0), m.x(2));
            let n = objc::send(m, n, "copy", &[])?;
            let old = std::mem::replace(&mut op(obj).lock().unwrap().name, n);
            objc::release(m, old)
        }),
        ("queuePriority", |m| {
            let v = op(m.x(0)).lock().unwrap().queue_priority;
            ret(m, v as u64)
        }),
        ("setQueuePriority:", |m| {
            let (obj, v) = (m.x(0), m.x(2) as i64);
            op(obj).lock().unwrap().queue_priority = v;
            Ok(())
        }),
        ("qualityOfService", |m| {
            let v = op(m.x(0)).lock().unwrap().quality;
            ret(m, v as u64)
        }),
        ("setQualityOfService:", |m| {
            let (obj, v) = (m.x(0), m.x(2) as i64);
            op(obj).lock().unwrap().quality = v;
            Ok(())
        }),
    ] {
        im(operation, sel, f);
    }
    cm(block_operation, "blockOperationWithBlock:", |m| {
        let b = m.x(2);
        let o = new_block_operation(m, b)?;
        ret(m, objc::autorelease(o))
    });
    im(block_operation, "main", block_main);
    im(block_operation, "addExecutionBlock:", |m| {
        let (obj, b) = (m.x(0), m.x(2));
        add_block(m, obj, b)
    });
    im(block_operation, "executionBlocks", |m| {
        let b = op(m.x(0)).lock().unwrap().blocks.clone();
        ret(m, super::array(&b))
    });

    cm(queue, "mainQueue", main_queue);
    cm(queue, "currentQueue", current_queue);
    for (sel, f) in [
        ("init", queue_init as HostFn),
        ("dealloc", queue_dealloc),
        ("addOperation:", |m| {
            let (obj, o) = (m.x(0), m.x(2));
            add_operation(m, obj, o)
        }),
        ("addOperationWithBlock:", |m| {
            let (obj, b) = (m.x(0), m.x(2));
            let o = new_block_operation(m, b)?;
            add_operation(m, obj, o)?;
            objc::release(m, o)
        }),
        ("addBarrierBlock:", |m| {
            let (obj, b) = (m.x(0), m.x(2));
            wait_all(m, obj)?;
            let o = new_block_operation(m, b)?;
            add_operation(m, obj, o)?;
            objc::release(m, o)
        }),
        ("addOperations:waitUntilFinished:", |m| {
            let (obj, list, wait) = (m.x(0), m.x(2), m.x(3) & 0xff != 0);
            for o in super::items(list) {
                add_operation(m, obj, o)?;
            }
            if wait {
                wait_all(m, obj)?;
            }
            Ok(())
        }),
        ("waitUntilAllOperationsAreFinished", |m| {
            let obj = m.x(0);
            wait_all(m, obj)
        }),
        ("cancelAllOperations", |m| {
            let q = queue_state(m.x(0));
            let ops: Vec<Id> = {
                let s = q.lock().unwrap();
                s.pending.iter().chain(&s.running).copied().collect()
            };
            for o in ops {
                op(o).lock().unwrap().cancelled = true;
            }
            pump_all(m)
        }),
        ("operations", |m| {
            let q = queue_state(m.x(0));
            let ops: Vec<Id> = {
                let s = q.lock().unwrap();
                s.running.iter().chain(&s.pending).copied().collect()
            };
            ret(m, super::array(&ops))
        }),
        ("operationCount", |m| {
            queue_field(m, |s| (s.pending.len() + s.running.len()) as u64)
        }),
        ("maxConcurrentOperationCount", |m| {
            queue_field(m, |s| s.max as u64)
        }),
        ("setMaxConcurrentOperationCount:", |m| {
            let (obj, v) = (m.x(0), m.x(2) as i64);
            queue_state(obj).lock().unwrap().max = v;
            pump(m, obj)
        }),
        ("isSuspended", |m| queue_field(m, |s| s.suspended as u64)),
        ("setSuspended:", |m| {
            let (obj, v) = (m.x(0), m.x(2) & 0xff != 0);
            queue_state(obj).lock().unwrap().suspended = v;
            pump(m, obj)
        }),
        ("name", |m| queue_field(m, |s| s.name)),
        ("setName:", |m| {
            let (obj, n) = (m.x(0), m.x(2));
            let n = objc::send(m, n, "copy", &[])?;
            let old = std::mem::replace(&mut queue_state(obj).lock().unwrap().name, n);
            objc::release(m, old)
        }),
        ("qualityOfService", |m| queue_field(m, |s| s.quality as u64)),
        ("setQualityOfService:", |m| {
            let (obj, v) = (m.x(0), m.x(2) as i64);
            queue_state(obj).lock().unwrap().quality = v;
            Ok(())
        }),
        ("underlyingQueue", |m| queue_field(m, |s| s.underlying)),
        ("setUnderlyingQueue:", |m| {
            let (obj, q) = (m.x(0), m.x(2));
            let q = objc::retain(q);
            let old = std::mem::replace(&mut queue_state(obj).lock().unwrap().underlying, q);
            objc::release(m, old)
        }),
    ] {
        im(queue, sel, f);
    }
}
