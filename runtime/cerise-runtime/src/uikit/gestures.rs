//! UIGestureRecognizer and its concrete subclasses, and the views they are
//! attached to.
//!
//! A recognizer keeps its targets without retaining them and sends their
//! actions as its state moves to began, changed or ended, as on iOS. Tap
//! recognizers recognise when a touch lifts (see [`super::touch`]); the
//! others only change state when the app (or a subclass) sets it.

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, ret, ret_bool, ret_f, ret_point, view};
use crate::foundation::{self, props};
use crate::graphics::Point;
use crate::objc::{self, Id, Sel};

const STATE_BEGAN: u64 = 1;
const STATE_CHANGED: u64 = 2;
const STATE_ENDED: u64 = 3;

crate::process_local! {
    /// Where each recognizer last saw its touch, in screen points.
    static LOCATIONS: std::sync::Mutex<std::collections::HashMap<Id, Point>> =
        std::sync::Mutex::new(std::collections::HashMap::new());
    /// Target-action pairs by recognizer. Targets are not retained.
    static TARGETS: std::sync::Mutex<std::collections::HashMap<Id, Vec<(Id, Sel)>>> =
        std::sync::Mutex::new(std::collections::HashMap::new());
}

/// Forgets a deallocated recognizer's targets and last touch, so that one
/// later made at the same address doesn't inherit them.
pub(crate) fn forget(obj: Id) {
    TARGETS.with(|t| t.lock().unwrap().remove(&obj));
    LOCATIONS.with(|l| l.lock().unwrap().remove(&obj));
}

fn add_pair(obj: Id, target: Id, action: Sel) {
    if target == 0 || action == 0 {
        return;
    }
    TARGETS.with(|t| {
        let mut t = t.lock().unwrap();
        let list = t.entry(obj).or_default();
        if !list.contains(&(target, action)) {
            list.push((target, action));
        }
    });
}

/// Records where a recognizer's touch is, in screen points.
pub(crate) fn set_location(obj: Id, p: Point) {
    LOCATIONS.with(|l| l.lock().unwrap().insert(obj, p));
}

/// Forgets a recognizer's touch once it has been handled.
pub(crate) fn clear_location(obj: Id) {
    LOCATIONS.with(|l| l.lock().unwrap().remove(&obj));
}

/// `locationInView:`: where the touch is in `view`; nil means the window's
/// coordinates.
fn location_in_view(m: &mut dyn Machine, view_arg: usize) -> Result<()> {
    let obj = m.x(0);
    let Some(p) = LOCATIONS.with(|l| l.lock().unwrap().get(&obj).copied()) else {
        return ret_point(m, Point::default());
    };
    let mut target = m.x(view_arg);
    if target == 0 {
        target = view::window_of(props::get(obj, "view"));
    }
    let o = view::bounds_origin_on_screen(target);
    ret_point(
        m,
        Point {
            x: p.x - o.x,
            y: p.y - o.y,
        },
    )
}

fn init_with_target(m: &mut dyn Machine) -> Result<()> {
    let (obj, target, action) = (m.x(0), m.x(2), m.x(3));
    add_pair(obj, target, action);
    ret(m, obj)
}

fn add_target(m: &mut dyn Machine) -> Result<()> {
    add_pair(m.x(0), m.x(2), m.x(3));
    Ok(())
}

fn remove_target(m: &mut dyn Machine) -> Result<()> {
    let (obj, target, action) = (m.x(0), m.x(2), m.x(3));
    TARGETS.with(|t| {
        if let Some(list) = t.lock().unwrap().get_mut(&obj) {
            list.retain(|&(tg, a)| {
                !((target == 0 || tg == target) && (action == 0 || a == action))
            });
        }
    });
    Ok(())
}

fn send_actions(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let list = TARGETS.with(|t| t.lock().unwrap().get(&obj).cloned().unwrap_or_default());
    for (target, action) in list {
        let imp = objc::resolve(target, action)?;
        m.call(imp, &[target, action, obj], &[])?;
    }
    Ok(())
}

fn set_state(m: &mut dyn Machine) -> Result<()> {
    let (obj, state) = (m.x(0), m.x(2));
    props::set_raw(obj, "state", state);
    if props::get(obj, "isEnabled") != 0
        && matches!(state, STATE_BEGAN | STATE_CHANGED | STATE_ENDED)
    {
        send_actions(m, obj)?;
    }
    Ok(())
}

// ---- UIView ------------------------------------------------------------------

pub(crate) fn recognizers(obj: Id) -> Vec<Id> {
    match props::get(obj, "gestureRecognizers") {
        0 => Vec::new(),
        a => foundation::collections::items(a),
    }
}

fn store_recognizers(m: &mut dyn Machine, obj: Id, list: &[Id]) -> Result<()> {
    let value = if list.is_empty() {
        0
    } else {
        foundation::collections::array(list)
    };
    props::set_object(m, obj, "gestureRecognizers", value)
}

fn add_recognizer(m: &mut dyn Machine) -> Result<()> {
    let (obj, gr) = (m.x(0), m.x(2));
    if gr == 0 {
        return Ok(());
    }
    // A recognizer belongs to one view at a time.
    let old = props::get(gr, "view");
    if old == obj {
        return Ok(());
    }
    if old != 0 {
        objc::send(m, old, "removeGestureRecognizer:", &[gr])?;
    }
    let mut list = recognizers(obj);
    list.push(gr);
    store_recognizers(m, obj, &list)?;
    props::set_raw(gr, "view", obj);
    Ok(())
}

fn remove_recognizer(m: &mut dyn Machine) -> Result<()> {
    let (obj, gr) = (m.x(0), m.x(2));
    let mut list = recognizers(obj);
    let before = list.len();
    list.retain(|&g| g != gr);
    if list.len() != before {
        // Keep it alive while it is detached.
        objc::retain(gr);
        store_recognizers(m, obj, &list)?;
        props::set_raw(gr, "view", 0);
        objc::release(m, gr)?;
    }
    Ok(())
}

fn set_recognizers(m: &mut dyn Machine) -> Result<()> {
    let (obj, value) = (m.x(0), m.x(2));
    for gr in recognizers(obj) {
        objc::send(m, obj, "removeGestureRecognizer:", &[gr])?;
    }
    let new = if value == 0 {
        Vec::new()
    } else {
        foundation::collections::items(value)
    };
    for gr in new {
        objc::send(m, obj, "addGestureRecognizer:", &[gr])?;
    }
    Ok(())
}

pub(crate) fn setup() {
    use objc::{add_method as im, define_class};
    let nsobject = foundation::nsobject();
    let gr = define_class("UIGestureRecognizer", Some(nsobject), true);
    props::scalars(
        gr,
        &[
            ("state", 0),
            ("view", 0),
            ("delegate", 0),
            ("isEnabled", 1),
            ("cancelsTouchesInView", 1),
            ("delaysTouchesBegan", 0),
            ("delaysTouchesEnded", 1),
            ("requiresExclusiveTouchType", 1),
            ("buttonMask", 1),
            ("modifierFlags", 0),
        ],
    );
    props::copies(gr, &["name"]);
    props::objects(gr, &["allowedTouchTypes", "allowedPressTypes"]);
    for (sel, f) in [
        ("initWithTarget:action:", init_with_target as HostFn),
        ("addTarget:action:", add_target),
        ("removeTarget:action:", remove_target),
        ("setState:", set_state),
        ("setEnabled:", |m| {
            let v = bool_arg(m, 2) as u64;
            props::set_raw(m.x(0), "isEnabled", v);
            Ok(())
        }),
        ("enabled", |m| {
            let v = props::get(m.x(0), "isEnabled");
            ret(m, v)
        }),
        ("locationInView:", |m| location_in_view(m, 2)),
        ("locationOfTouch:inView:", |m| location_in_view(m, 3)),
        ("numberOfTouches", |m| {
            let n = LOCATIONS.with(|l| l.lock().unwrap().contains_key(&m.x(0)));
            ret(m, n as u64)
        }),
        ("requireGestureRecognizerToFail:", |_| Ok(())),
        ("reset", |_| Ok(())),
        ("ignoreTouch:forEvent:", |_| Ok(())),
        ("ignorePress:forEvent:", |_| Ok(())),
        ("touchesBegan:withEvent:", |_| Ok(())),
        ("touchesMoved:withEvent:", |_| Ok(())),
        ("touchesEnded:withEvent:", |_| Ok(())),
        ("touchesCancelled:withEvent:", |_| Ok(())),
        ("touchesEstimatedPropertiesUpdated:", |_| Ok(())),
        ("canPreventGestureRecognizer:", |m| ret_bool(m, true)),
        ("canBePreventedByGestureRecognizer:", |m| ret_bool(m, true)),
        ("shouldRequireFailureOfGestureRecognizer:", |m| {
            ret_bool(m, false)
        }),
        ("shouldBeRequiredToFailByGestureRecognizer:", |m| {
            ret_bool(m, false)
        }),
        ("shouldReceiveEvent:", |m| ret_bool(m, true)),
    ] {
        im(gr, sel, f);
    }

    let tap = define_class("UITapGestureRecognizer", Some(gr), true);
    props::scalars(
        tap,
        &[("numberOfTapsRequired", 1), ("numberOfTouchesRequired", 1)],
    );
    let long = define_class("UILongPressGestureRecognizer", Some(gr), true);
    props::scalars(
        long,
        &[("numberOfTapsRequired", 0), ("numberOfTouchesRequired", 1)],
    );
    props::doubles(
        long,
        &[("minimumPressDuration", 0.5), ("allowableMovement", 10.0)],
    );
    let pan = define_class("UIPanGestureRecognizer", Some(gr), true);
    props::scalars(
        pan,
        &[
            ("minimumNumberOfTouches", 1),
            ("maximumNumberOfTouches", u64::MAX),
            ("allowedScrollTypesMask", 0),
        ],
    );
    for (sel, f) in [
        (
            "translationInView:",
            (|m: &mut dyn Machine| ret_point(m, Point::default())) as HostFn,
        ),
        ("setTranslation:inView:", |_| Ok(())),
        ("velocityInView:", |m| ret_point(m, Point::default())),
    ] {
        im(pan, sel, f);
    }
    let edge = define_class("UIScreenEdgePanGestureRecognizer", Some(pan), true);
    props::scalars(edge, &[("edges", 0)]);
    let pinch = define_class("UIPinchGestureRecognizer", Some(gr), true);
    props::doubles(pinch, &[("scale", 1.0)]);
    im(pinch, "velocity", |m| ret_f(m, 0.0));
    let rotation = define_class("UIRotationGestureRecognizer", Some(gr), true);
    props::doubles(rotation, &[("rotation", 0.0)]);
    im(rotation, "velocity", |m| ret_f(m, 0.0));
    let swipe = define_class("UISwipeGestureRecognizer", Some(gr), true);
    props::scalars(swipe, &[("direction", 1), ("numberOfTouchesRequired", 1)]);
    define_class("UIHoverGestureRecognizer", Some(gr), true);

    let v = view::view_class();
    props::objects(v, &["gestureRecognizers"]);
    for (sel, f) in [
        ("addGestureRecognizer:", add_recognizer as HostFn),
        ("removeGestureRecognizer:", remove_recognizer),
        ("setGestureRecognizers:", set_recognizers),
        ("gestureRecognizerShouldBegin:", |m| ret_bool(m, true)),
    ] {
        im(v, sel, f);
    }
}
