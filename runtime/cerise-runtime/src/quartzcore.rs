//! QuartzCore (Core Animation): media time and display links.
//!
//! A display link fires once per frame of the 60 Hz display on the run
//! loop it was added to, calling its target with itself.

use cerise_abi::{HostFn, Machine, Result};

pub mod animation;
pub mod gradient;
pub mod layer;
pub mod transform;

use crate::foundation::runloop;
use crate::objc::{self, Class, Id, Payload, Sel};

const FRAME: f64 = 1.0 / 60.0;

/// `CACurrentMediaTime()`: seconds on the same clock as
/// `mach_absolute_time`.
fn current_media_time(m: &mut dyn Machine) -> Result<()> {
    m.set_d(0, crate::libsystem::uptime_seconds());
    Ok(())
}

/// `CAFrameRateRangeMake(minimum, maximum, preferred)`. The range is three
/// floats, passed in s0-s2 and returned in s0-s2, so the result is already
/// in place.
fn frame_rate_range_make(_m: &mut dyn Machine) -> Result<()> {
    Ok(())
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    let mut v: Vec<(&'static str, HostFn)> = vec![
        ("_CACurrentMediaTime", current_media_time),
        ("_CAFrameRateRangeMake", frame_rate_range_make),
    ];
    v.extend(transform::functions());
    v
}

#[derive(Default)]
struct LinkData {
    target: Id,
    selector: Sel,
    /// The NSTimer driving the link once it is on a run loop.
    timer: Id,
    paused: bool,
    timestamp: f64,
    preferred_fps: i64,
}

impl Payload for LinkData {
    fn references(&self) -> Vec<Id> {
        vec![self.target]
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn link<R>(obj: Id, f: impl FnOnce(&mut LinkData) -> R) -> R {
    objc::payload(obj, f)
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn ret_f(m: &mut dyn Machine, v: f64) -> Result<()> {
    m.set_d(0, v);
    Ok(())
}

fn with_target(m: &mut dyn Machine) -> Result<()> {
    let (cls, target, sel) = (m.x(0), m.x(2), m.x(3));
    let obj = objc::create_instance(cls);
    link(obj, |l| {
        l.target = objc::retain(target);
        l.selector = sel;
    });
    ret(m, objc::autorelease(obj))
}

fn add_to_run_loop(m: &mut dyn Machine) -> Result<()> {
    let (obj, rl, mode) = (m.x(0), m.x(2), runloop::mode_of(m.x(3)));
    let timer = link(obj, |l| l.timer);
    if timer != 0 {
        return runloop::add_timer_mode(rl, timer, &mode);
    }
    let fire = objc::sel("_cerise_displayLinkFire:");
    let timer = runloop::repeating_timer(rl, &mode, FRAME, obj, fire)?;
    link(obj, |l| l.timer = timer);
    Ok(())
}

fn fire(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let now = crate::libsystem::uptime_seconds();
    let (target, sel, paused) = link(obj, |l| {
        if !l.paused {
            l.timestamp = now;
        }
        (l.target, l.selector, l.paused)
    });
    if paused || target == 0 {
        return Ok(());
    }
    let imp = objc::resolve(target, sel)?;
    m.call(imp, &[target, sel, obj], &[])
}

fn invalidate(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let (timer, target) = link(obj, |l| {
        (std::mem::take(&mut l.timer), std::mem::take(&mut l.target))
    });
    if timer != 0 {
        runloop::stop_timer(m, timer)?;
    }
    objc::release(m, target)
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    layer::setup(nsobject);
    animation::setup(nsobject);
    let cls = define_class("CADisplayLink", Some(nsobject), true);
    cm(cls, "displayLinkWithTarget:selector:", with_target);
    for (sel, f) in [
        ("addToRunLoop:forMode:", add_to_run_loop as HostFn),
        // Leaving one mode keeps the link in the others; leaving the last
        // is rare enough to treat as invalidation.
        ("removeFromRunLoop:forMode:", invalidate),
        ("invalidate", invalidate),
        ("_cerise_displayLinkFire:", fire),
        ("isPaused", |m| {
            let v = link(m.x(0), |l| l.paused);
            ret(m, v as u64)
        }),
        ("setPaused:", |m| {
            let v = m.x(2) & 0xff != 0;
            link(m.x(0), |l| l.paused = v);
            Ok(())
        }),
        ("timestamp", |m| {
            let v = link(m.x(0), |l| l.timestamp);
            ret_f(m, v)
        }),
        ("targetTimestamp", |m| {
            let v = link(m.x(0), |l| l.timestamp) + FRAME;
            ret_f(m, v)
        }),
        ("duration", |m| ret_f(m, FRAME)),
        ("preferredFramesPerSecond", |m| {
            let v = link(m.x(0), |l| l.preferred_fps);
            ret(m, v as u64)
        }),
        ("setPreferredFramesPerSecond:", |m| {
            let v = m.x(2) as i64;
            link(m.x(0), |l| l.preferred_fps = v);
            Ok(())
        }),
        ("setPreferredFrameRateRange:", |_| Ok(())),
        ("frameInterval", |m| ret(m, 1)),
        ("setFrameInterval:", |_| Ok(())),
    ] {
        im(cls, sel, f);
    }
}
