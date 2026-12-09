//! Touches: `UITouch`, `UIEvent`, hit-testing and delivery.
//!
//! Each run-loop turn the front end's touches are turned into `UITouch`es.
//! A touch that begins is hit-tested against the visible windows, front to
//! back, and keeps its view until it ends. Each change goes out as its own
//! `UIEvent` through `-[UIApplication sendEvent:]` and
//! `-[UIWindow sendEvent:]` to the view's `touchesBegan:withEvent:` and
//! friends, which `UIResponder` passes up the responder chain. A tap
//! gesture recognizer on the view or one of its superviews recognises when
//! the touch ends, and `UIControl` sends its touch-down and touch-up
//! actions, as on iOS.

use std::collections::HashMap;

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, point_arg, ret, ret_bool, ret_f, ret_point, view};
use crate::env::{Touch, TouchPhase};
use crate::foundation::{self, props};
use crate::graphics::Point;
use crate::objc::{self, Class, Id, Payload};

const PHASE_BEGAN: u64 = 0;
const PHASE_MOVED: u64 = 1;
const PHASE_ENDED: u64 = 3;
const PHASE_CANCELLED: u64 = 4;

const GESTURE_ENDED: u64 = 3;

// UIControlEvents.
const TOUCH_DOWN: u64 = 1 << 0;
const TOUCH_DRAG_INSIDE: u64 = 1 << 2;
const TOUCH_UP_INSIDE: u64 = 1 << 6;
const TOUCH_UP_OUTSIDE: u64 = 1 << 7;
const TOUCH_CANCEL: u64 = 1 << 8;
const VALUE_CHANGED: u64 = 1 << 12;

/// How far outside its bounds a touch can go and still count as inside a
/// control.
const CONTROL_SLOP: f64 = 70.0;

#[derive(Default)]
struct TouchData {
    phase: u64,
    /// Screen points.
    point: Point,
    previous: Point,
    timestamp: f64,
    /// Retained.
    view: Id,
    /// Retained.
    window: Id,
}

impl Payload for TouchData {
    fn references(&self) -> Vec<Id> {
        [self.view, self.window]
            .into_iter()
            .filter(|&o| o != 0)
            .collect()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default)]
struct EventData {
    /// Retained.
    touches: Vec<Id>,
    timestamp: f64,
}

impl Payload for EventData {
    fn references(&self) -> Vec<Id> {
        self.touches.clone()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Clone, Copy)]
struct Classes {
    touch: Class,
    event: Class,
}

crate::process_local! {
    static CLASSES: crate::process::Cell<Option<Classes>> = const { crate::process::Cell::new(None) };
    /// Touches that have begun and not ended, by the front end's id. Retained.
    static LIVE: std::sync::Mutex<HashMap<u64, Id>> = std::sync::Mutex::new(HashMap::new());
}

fn classes() -> Classes {
    CLASSES.with(|c| c.get()).expect("touch::setup")
}

fn touch<R>(obj: Id, f: impl FnOnce(&mut TouchData) -> R) -> R {
    objc::payload(obj, f)
}

fn event_touches(event: Id) -> Vec<Id> {
    objc::try_payload(event, |e: &mut EventData| e.touches.clone()).unwrap_or_default()
}

/// `p`, in screen points, in `view`'s bounds coordinates; nil means the
/// screen's.
fn in_view(p: Point, view: Id) -> Point {
    let p = view::screen_point_untransformed(view, p);
    let o = view::bounds_origin_on_screen(view);
    Point {
        x: p.x - o.x,
        y: p.y - o.y,
    }
}

/// Where touch `t` is, in `view`'s bounds coordinates.
pub(crate) fn location_in(t: Id, view: Id) -> Point {
    in_view(touch(t, |d| d.point), view)
}

// ---- Delivery ----------------------------------------------------------------

/// Sends the front end's touches into the app. Runs on the main thread
/// between run-loop turns.
pub(crate) fn deliver(m: &mut dyn Machine, touches: Vec<Touch>) -> Result<()> {
    for t in touches {
        let token = objc::pool_push();
        deliver_one(m, t)?;
        objc::pool_pop(m, token)?;
    }
    Ok(())
}

fn deliver_one(m: &mut dyn Machine, t: Touch) -> Result<()> {
    if super::keyboard::take_touch(m, &t)? {
        return Ok(());
    }
    let p = Point { x: t.x, y: t.y };
    let now = crate::libsystem::uptime_seconds();
    let obj = match t.phase {
        TouchPhase::Began => {
            let obj = objc::create_instance(classes().touch);
            let (window, hit) = hit_test_screen(m, p)?;
            touch(obj, |d| {
                d.point = p;
                d.previous = p;
                d.view = objc::retain(hit);
                d.window = objc::retain(window);
            });
            if let Some(old) = LIVE.with(|l| l.lock().unwrap().insert(t.id, obj)) {
                objc::release(m, old)?;
            }
            super::presentation::touch_began(m, &t, hit)?;
            obj
        }
        _ => match super::presentation::touch_moved(m, &t)? {
            super::presentation::DragStep::Taken => return Ok(()),
            super::presentation::DragStep::TakeAndCancel => {
                // The sheet has the touch now: the view under it loses it.
                return deliver_one(
                    m,
                    Touch {
                        phase: TouchPhase::Cancelled,
                        ..t
                    },
                );
            }
            super::presentation::DragStep::Pass => {
                match LIVE.with(|l| l.lock().unwrap().get(&t.id).copied()) {
                    Some(obj) => obj,
                    None => return Ok(()),
                }
            }
        },
    };
    let phase = match t.phase {
        TouchPhase::Began => PHASE_BEGAN,
        TouchPhase::Moved => PHASE_MOVED,
        TouchPhase::Ended => PHASE_ENDED,
        TouchPhase::Cancelled => PHASE_CANCELLED,
    };
    touch(obj, |d| {
        d.previous = d.point;
        d.point = p;
        d.phase = phase;
        d.timestamp = now;
    });
    let event = objc::create_instance(classes().event);
    objc::payload(event, |e: &mut EventData| {
        e.touches = vec![objc::retain(obj)];
        e.timestamp = now;
    });
    let app = super::app::shared_application();
    let result = if app != 0 {
        objc::send(m, app, "sendEvent:", &[event]).map(drop)
    } else {
        Ok(())
    };
    objc::release(m, event)?;
    if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
        LIVE.with(|l| l.lock().unwrap().remove(&t.id));
        objc::release(m, obj)?;
    }
    result
}

/// The frontmost window that a screen point hits, and the view it hits.
fn hit_test_screen(m: &mut dyn Machine, p: Point) -> Result<(Id, Id)> {
    for w in super::app::visible_windows().into_iter().rev() {
        let q = in_view(p, w);
        let hit = objc::send_f(m, w, "hitTest:withEvent:", &[0], &[q.x, q.y])?;
        if hit != 0 {
            return Ok((w, hit));
        }
    }
    Ok((0, 0))
}

/// `-[UIApplication sendEvent:]`: hands the event to the windows of its
/// touches.
fn app_send_event(m: &mut dyn Machine) -> Result<()> {
    let event = m.x(2);
    let mut windows: Vec<Id> = Vec::new();
    for t in event_touches(event) {
        let w = touch(t, |d| d.window);
        if w != 0 && !windows.contains(&w) {
            windows.push(w);
        }
    }
    for w in windows {
        objc::send(m, w, "sendEvent:", &[event])?;
    }
    Ok(())
}

/// `-[UIWindow sendEvent:]`: runs tap recognizers, then sends each touch to
/// its view.
fn window_send_event(m: &mut dyn Machine) -> Result<()> {
    let (window, event) = (m.x(0), m.x(2));
    for t in event_touches(event) {
        let (w, v, phase) = touch(t, |d| (d.window, d.view, d.phase));
        if w != window || v == 0 {
            continue;
        }
        let mut phase = phase;
        if phase == PHASE_ENDED && recognize_taps(m, t, v)? {
            phase = PHASE_CANCELLED;
        }
        let sel = match phase {
            PHASE_BEGAN => "touchesBegan:withEvent:",
            PHASE_MOVED => "touchesMoved:withEvent:",
            PHASE_ENDED => "touchesEnded:withEvent:",
            _ => "touchesCancelled:withEvent:",
        };
        let set = foundation::set(&[t]);
        send_to_recognizers(m, v, sel, set, event)?;
        objc::send(m, v, sel, &[set, event])?;
    }
    Ok(())
}

/// Sends a touch to the gesture recognizers of `view` and its superviews
/// that track touches themselves (subclasses that override `touches...`,
/// such as React Native's `RCTSurfaceTouchHandler`), before the view gets
/// it, as on iOS. Tap recognizers are run by [`recognize_taps`].
fn send_to_recognizers(m: &mut dyn Machine, view: Id, sel: &str, set: Id, event: Id) -> Result<()> {
    let held = hold_chain(view);
    let result = (|| {
        for (_, recognizers) in &held {
            for &r in recognizers {
                if objc::is_kind_of(r, "UITapGestureRecognizer") || props::get(r, "isEnabled") == 0
                {
                    continue;
                }
                // Only subclasses from the app: UIKit's own recognizers in
                // cerise don't follow touches.
                if objc::class_name(objc::isa(r)).starts_with("UI") {
                    continue;
                }
                objc::send(m, r, sel, &[set, event])?;
            }
        }
        Ok(())
    })();
    release_chain(m, held)?;
    result
}

/// Ends the tap recognizers on `view` and its superviews for a touch that
/// lifted. Returns whether one of them cancels the touch in its view.
pub fn recognize_taps(m: &mut dyn Machine, t: Id, view: Id) -> Result<bool> {
    let point = touch(t, |d| d.point);
    let mut cancels = false;
    let held = hold_chain(view);
    let result = (|| {
        for (_, recognizers) in &held {
            for &r in recognizers {
                if !objc::is_kind_of(r, "UITapGestureRecognizer") || props::get(r, "isEnabled") == 0
                {
                    continue;
                }
                let delegate = props::get(r, "delegate");
                if let Some(v) =
                    objc::send_if_responds(m, delegate, "gestureRecognizerShouldBegin:", &[r])?
                {
                    if v & 0xff == 0 {
                        continue;
                    }
                }
                super::gestures::set_location(r, point);
                objc::send(m, r, "setState:", &[GESTURE_ENDED])?;
                props::set_raw(r, "state", 0);
                super::gestures::clear_location(r);
                cancels |= props::get(r, "cancelsTouchesInView") != 0;
            }
        }
        Ok(cancels)
    })();
    release_chain(m, held)?;
    result
}

/// `view`, its superviews and their gesture recognizers, retained, as
/// UIKit holds them while it delivers a touch: an action that runs on the
/// way (a tap that closes the menu the view is in) can't free them before
/// delivery is done.
fn hold_chain(view: Id) -> Vec<(Id, Vec<Id>)> {
    let mut held = Vec::new();
    let mut cur = view;
    while cur != 0 {
        let recognizers: Vec<Id> = super::gestures::recognizers(cur)
            .into_iter()
            .map(objc::retain)
            .collect();
        held.push((objc::retain(cur), recognizers));
        cur = view::view(cur, |v| v.superview);
    }
    held
}

fn release_chain(m: &mut dyn Machine, held: Vec<(Id, Vec<Id>)>) -> Result<()> {
    for (v, recognizers) in held {
        for r in recognizers {
            objc::release(m, r)?;
        }
        objc::release(m, v)?;
    }
    Ok(())
}

// ---- Hit-testing ---------------------------------------------------------------

fn interaction_enabled(obj: Id) -> bool {
    props::get(obj, "isUserInteractionEnabled") != 0
}

/// `hitTest:withEvent:`: the deepest visible, interactive subview that
/// contains the point, front to back.
fn hit_test(m: &mut dyn Machine) -> Result<()> {
    let (obj, event, p) = (m.x(0), m.x(2), point_arg(m, 0));
    let (hidden, alpha, subviews) = view::view(obj, |v| (v.hidden, v.alpha, v.subviews.clone()));
    if hidden || alpha < 0.01 || !interaction_enabled(obj) {
        return ret(m, 0);
    }
    if objc::send_f(m, obj, "pointInside:withEvent:", &[event], &[p.x, p.y])? & 0xff == 0 {
        return ret(m, 0);
    }
    for sub in subviews.into_iter().rev() {
        // `p` is in this view's bounds coordinates, as subview frames are.
        let (frame, sub_origin) = view::view(sub, |v| (v.frame, v.bounds_origin));
        // A transformed subview (a sheet scaled to float) takes the point
        // where it falls before the transform.
        let p = view::untransform(sub, p);
        let q = Point {
            x: p.x - frame.x + sub_origin.x,
            y: p.y - frame.y + sub_origin.y,
        };
        let hit = objc::send_f(m, sub, "hitTest:withEvent:", &[event], &[q.x, q.y])?;
        if hit != 0 {
            return ret(m, hit);
        }
    }
    ret(m, obj)
}

fn point_inside(m: &mut dyn Machine) -> Result<()> {
    let (obj, p) = (m.x(0), point_arg(m, 0));
    let b = view::view(obj, |v| (v.bounds_origin, v.frame.width, v.frame.height));
    let (o, w, h) = b;
    let inside = p.x >= o.x && p.y >= o.y && p.x < o.x + w && p.y < o.y + h;
    ret_bool(m, inside)
}

// ---- UIResponder ---------------------------------------------------------------

/// The default `touches…:withEvent:`: pass them to the next responder.
fn forward(m: &mut dyn Machine, sel: &str) -> Result<()> {
    let (obj, touches, event) = (m.x(0), m.x(2), m.x(3));
    let next = objc::send(m, obj, "nextResponder", &[])?;
    if next != 0 {
        objc::send(m, next, sel, &[touches, event])?;
    }
    Ok(())
}

// ---- UIControl -----------------------------------------------------------------

fn first_touch(touches: Id) -> Id {
    foundation::collections::items(touches)
        .into_iter()
        .next()
        .unwrap_or(0)
}

fn control_inside(obj: Id, t: Id) -> bool {
    let p = in_view(touch(t, |d| d.point), obj);
    let (o, w, h) = view::view(obj, |v| (v.bounds_origin, v.frame.width, v.frame.height));
    p.x >= o.x - CONTROL_SLOP
        && p.y >= o.y - CONTROL_SLOP
        && p.x < o.x + w + CONTROL_SLOP
        && p.y < o.y + h + CONTROL_SLOP
}

fn send_control_events(m: &mut dyn Machine, obj: Id, events: u64) -> Result<()> {
    objc::send(m, obj, "sendActionsForControlEvents:", &[events]).map(drop)
}

fn control_touches_began(m: &mut dyn Machine) -> Result<()> {
    let (obj, touches) = (m.x(0), m.x(2));
    if props::get(obj, "isEnabled") == 0 {
        return Ok(());
    }
    props::set_raw(obj, "isTracking", 1);
    objc::send(m, obj, "setHighlighted:", &[1])?;
    send_control_events(m, obj, TOUCH_DOWN)?;
    slider_follows(m, obj, touches)
}

/// A slider's value follows the touch along its track.
fn slider_follows(m: &mut dyn Machine, obj: Id, touches: Id) -> Result<()> {
    if !objc::is_kind_of(obj, "UISlider") {
        return Ok(());
    }
    let p = in_view(touch(first_touch(touches), |d| d.point), obj);
    let x = p.x - view::view(obj, |v| v.bounds_origin.x);
    super::slider::track_touch(m, obj, x)
}

fn control_touches_moved(m: &mut dyn Machine) -> Result<()> {
    let (obj, touches) = (m.x(0), m.x(2));
    if props::get(obj, "isTracking") == 0 {
        return Ok(());
    }
    slider_follows(m, obj, touches)?;
    let inside = control_inside(obj, first_touch(touches));
    objc::send(m, obj, "setHighlighted:", &[inside as u64])?;
    if inside {
        send_control_events(m, obj, TOUCH_DRAG_INSIDE)?;
    }
    Ok(())
}

fn control_touches_ended(m: &mut dyn Machine) -> Result<()> {
    let (obj, touches) = (m.x(0), m.x(2));
    if props::get(obj, "isTracking") == 0 {
        return Ok(());
    }
    props::set_raw(obj, "isTracking", 0);
    objc::send(m, obj, "setHighlighted:", &[0])?;
    if !control_inside(obj, first_touch(touches)) {
        return send_control_events(m, obj, TOUCH_UP_OUTSIDE);
    }
    if objc::is_kind_of(obj, "UISwitch") {
        let on = props::get(obj, "isOn") == 0;
        objc::send(m, obj, "setOn:animated:", &[on as u64, 1])?;
        send_control_events(m, obj, VALUE_CHANGED)?;
    }
    if objc::is_kind_of(obj, "_CeriseBarItemView") {
        super::toolbar::tapped(m, obj)?;
    }
    if objc::is_kind_of(obj, "UISegmentedControl") {
        let p = in_view(touch(first_touch(touches), |d| d.point), obj);
        let x = p.x - view::view(obj, |v| v.bounds_origin.x);
        super::segmented::tapped(m, obj, x)?;
    }
    send_control_events(m, obj, TOUCH_UP_INSIDE)
}

fn control_touches_cancelled(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if props::get(obj, "isTracking") == 0 {
        return Ok(());
    }
    props::set_raw(obj, "isTracking", 0);
    objc::send(m, obj, "setHighlighted:", &[0])?;
    send_control_events(m, obj, TOUCH_CANCEL)
}

// ---- UITouch and UIEvent -------------------------------------------------------

fn touch_location(m: &mut dyn Machine, previous: bool) -> Result<()> {
    let (obj, v) = (m.x(0), m.x(2));
    let (p, window) = touch(obj, |d| {
        (if previous { d.previous } else { d.point }, d.window)
    });
    ret_point(m, in_view(p, if v != 0 { v } else { window }))
}

fn event_touches_for(m: &mut dyn Machine, window: bool) -> Result<()> {
    let (obj, target) = (m.x(0), m.x(2));
    let list: Vec<Id> = event_touches(obj)
        .into_iter()
        .filter(|&t| {
            let (w, mut v) = touch(t, |d| (d.window, d.view));
            if window {
                return w == target;
            }
            while v != 0 && v != target {
                v = view::view(v, |x| x.superview);
            }
            v != 0
        })
        .collect();
    ret(m, foundation::set(&list))
}

pub(crate) fn setup() {
    use objc::{add_method as im, define_class};
    let nsobject = foundation::nsobject();

    let touch_cls = define_class("UITouch", Some(nsobject), true);
    for (sel, f) in [
        ("locationInView:", (|m| touch_location(m, false)) as HostFn),
        ("previousLocationInView:", |m| touch_location(m, true)),
        ("preciseLocationInView:", |m| touch_location(m, false)),
        ("precisePreviousLocationInView:", |m| {
            touch_location(m, true)
        }),
        ("phase", |m| {
            let v = touch(m.x(0), |d| d.phase);
            ret(m, v)
        }),
        ("timestamp", |m| {
            let v = touch(m.x(0), |d| d.timestamp);
            ret_f(m, v)
        }),
        ("view", |m| {
            let v = touch(m.x(0), |d| d.view);
            ret(m, v)
        }),
        ("window", |m| {
            let v = touch(m.x(0), |d| d.window);
            ret(m, v)
        }),
        ("tapCount", |m| ret(m, 1)),
        // UITouchTypeDirect.
        ("type", |m| ret(m, 0)),
        ("force", |m| ret_f(m, 0.0)),
        ("maximumPossibleForce", |m| ret_f(m, 0.0)),
        ("majorRadius", |m| ret_f(m, 20.0)),
        ("majorRadiusTolerance", |m| ret_f(m, 5.0)),
        ("altitudeAngle", |m| ret_f(m, std::f64::consts::FRAC_PI_2)),
        ("azimuthAngleInView:", |m| ret_f(m, 0.0)),
        ("estimatedProperties", |m| ret(m, 0)),
        ("estimatedPropertiesExpectingUpdates", |m| ret(m, 0)),
        ("gestureRecognizers", |m| ret(m, foundation::array(&[]))),
    ] {
        im(touch_cls, sel, f);
    }

    let event_cls = define_class("UIEvent", Some(nsobject), true);
    for (sel, f) in [
        (
            "allTouches",
            (|m: &mut dyn Machine| {
                let list = event_touches(m.x(0));
                ret(m, foundation::set(&list))
            }) as HostFn,
        ),
        ("touchesForView:", |m| event_touches_for(m, false)),
        ("touchesForWindow:", |m| event_touches_for(m, true)),
        ("touchesForGestureRecognizer:", |m| {
            ret(m, foundation::set(&[]))
        }),
        ("coalescedTouchesForTouch:", |m| {
            let t = m.x(2);
            ret(m, foundation::array(&[t]))
        }),
        ("predictedTouchesForTouch:", |m| {
            ret(m, foundation::array(&[]))
        }),
        // UIEventTypeTouches.
        ("type", |m| ret(m, 0)),
        ("subtype", |m| ret(m, 0)),
        ("buttonMask", |m| ret(m, 0)),
        ("modifierFlags", |m| ret(m, 0)),
        ("timestamp", |m| {
            let v = objc::try_payload(m.x(0), |e: &mut EventData| e.timestamp).unwrap_or(0.0);
            ret_f(m, v)
        }),
    ] {
        im(event_cls, sel, f);
    }
    CLASSES.with(|c| {
        c.set(Some(Classes {
            touch: touch_cls,
            event: event_cls,
        }))
    });

    let responder = objc::class_named("UIResponder").expect("UIResponder");
    for (sel, f) in [
        (
            "touchesBegan:withEvent:",
            (|m| forward(m, "touchesBegan:withEvent:")) as HostFn,
        ),
        ("touchesMoved:withEvent:", |m| {
            forward(m, "touchesMoved:withEvent:")
        }),
        ("touchesEnded:withEvent:", |m| {
            forward(m, "touchesEnded:withEvent:")
        }),
        ("touchesCancelled:withEvent:", |m| {
            forward(m, "touchesCancelled:withEvent:")
        }),
        ("touchesEstimatedPropertiesUpdated:", |_| Ok(())),
    ] {
        im(responder, sel, f);
    }

    let view_cls = view::view_class();
    props::scalars(view_cls, &[("isUserInteractionEnabled", 1)]);
    for name in ["UILabel", "UIImageView"] {
        if let Some(cls) = objc::class_named(name) {
            props::scalars(cls, &[("isUserInteractionEnabled", 0)]);
        }
    }
    for (sel, f) in [
        ("hitTest:withEvent:", hit_test as HostFn),
        ("pointInside:withEvent:", point_inside),
        ("userInteractionEnabled", |m| {
            let v = interaction_enabled(m.x(0));
            ret_bool(m, v)
        }),
        ("setUserInteractionEnabled:", |m| {
            let v = bool_arg(m, 2) as u64;
            props::set_raw(m.x(0), "isUserInteractionEnabled", v);
            Ok(())
        }),
    ] {
        im(view_cls, sel, f);
    }
    if let Some(window) = objc::class_named("UIWindow") {
        im(window, "sendEvent:", window_send_event);
    }
    if let Some(app) = objc::class_named("UIApplication") {
        im(app, "sendEvent:", app_send_event);
    }
    if let Some(control) = objc::class_named("UIControl") {
        props::scalars(control, &[("isTracking", 0)]);
        for (sel, f) in [
            ("touchesBegan:withEvent:", control_touches_began as HostFn),
            ("touchesMoved:withEvent:", control_touches_moved),
            ("touchesEnded:withEvent:", control_touches_ended),
            ("touchesCancelled:withEvent:", control_touches_cancelled),
        ] {
            im(control, sel, f);
        }
    }
}
