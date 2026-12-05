//! Modal presentation: `presentViewController:animated:completion:` and
//! `dismissViewControllerAnimated:completion:`.
//!
//! The presentation hangs off the root of the presenter's containment
//! hierarchy, as UIKit's default presentation context does. The presented
//! controller's view goes into the presenter's window, above everything
//! there: full screen for the full-screen styles, and as a sheet below the
//! status bar, over a dimming view, for the others (iOS 13's automatic style
//! is a page sheet on iPhone). Changes take effect at once, without
//! transitions, and the completion block runs before the call returns.
//!
//! Behaviour follows Apple's documentation for `UIViewController`
//! ("Presenting a view controller") and `UIModalPresentationStyle`.

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use super::view::{self, vc};
use crate::foundation::props;
use crate::objc::{self, Id};

/// How far a sheet's top sits below the safe area's top.
const SHEET_GAP: f64 = 10.0;

/// The root of a controller's containment hierarchy.
fn root(mut obj: Id) -> Id {
    while obj != 0 {
        let p = vc(obj, |c| c.parent);
        if p == 0 {
            return obj;
        }
        obj = p;
    }
    0
}

/// The controller presented by `obj` or one of its ancestors.
fn presented(mut obj: Id) -> Id {
    while obj != 0 {
        let p = props::get(obj, "_presented");
        if p != 0 {
            return p;
        }
        obj = vc(obj, |c| c.parent);
    }
    0
}

/// The controller that presented `obj` or one of its ancestors.
fn presenting(mut obj: Id) -> Id {
    while obj != 0 {
        let p = props::get(obj, "_presenting");
        if p != 0 {
            return p;
        }
        obj = vc(obj, |c| c.parent);
    }
    0
}

/// The window to present in: the presenter's view's, else the key window.
fn window_for(m: &mut dyn Machine, presenter: Id) -> Result<Id> {
    let v = objc::send(m, presenter, "view", &[])?;
    let mut w = if v != 0 {
        objc::send(m, v, "window", &[])?
    } else {
        0
    };
    if w == 0 {
        let cls = objc::class_named("UIApplication").unwrap_or(0);
        let app = objc::send(m, cls, "sharedApplication", &[])?;
        if app != 0 {
            w = objc::send(m, app, "keyWindow", &[])?;
        }
    }
    Ok(w)
}

fn is_full_screen(style: i64) -> bool {
    // fullScreen, currentContext, custom, overFullScreen,
    // overCurrentContext, and none.
    matches!(style, 0 | 3 | 4 | 5 | 6 | -1)
}

fn present(m: &mut dyn Machine) -> Result<()> {
    let (obj, target, completion) = (m.x(0), m.x(2), m.x(4));
    if target == 0 {
        return Ok(());
    }
    // Present from the end of any chain of presentations, as the
    // presentation context would (UIKit logs and refuses otherwise).
    let mut presenter = root(obj);
    loop {
        let next = props::get(presenter, "_presented");
        if next == 0 {
            break;
        }
        presenter = next;
    }
    if presenter == target || props::get(target, "_presenting") != 0 {
        return Ok(());
    }
    let window = window_for(m, presenter)?;
    if window == 0 {
        crate::env::log("UIKit: presentViewController: with no window to present in");
        return Ok(());
    }
    props::set_object(m, presenter, "_presented", target)?;
    props::set_raw(target, "_presenting", presenter);

    let frame = view::view(window, |v| v.frame);
    let (w, h) = (frame.width, frame.height);
    let style = props::get(target, "modalPresentationStyle") as i64;
    let content = objc::send(m, target, "view", &[])?;
    if is_full_screen(style) {
        objc::send_f(m, content, "setFrame:", &[], &[0.0, 0.0, w, h])?;
    } else {
        let dim_cls = objc::class_named("UIView").unwrap_or(0);
        let dim = objc::send(m, dim_cls, "alloc", &[])?;
        let dim = objc::send_f(m, dim, "initWithFrame:", &[], &[0.0, 0.0, w, h])?;
        let color_cls = objc::class_named("UIColor").unwrap_or(0);
        let color = objc::send_f(m, color_cls, "colorWithWhite:alpha:", &[], &[0.0, 0.4])?;
        objc::send(m, dim, "setBackgroundColor:", &[color])?;
        objc::send(m, window, "addSubview:", &[dim])?;
        props::set_object(m, target, "_dimmingView", dim)?;
        objc::release(m, dim)?;
        let top = crate::env::device().safe_area[0] + SHEET_GAP;
        objc::send_f(m, content, "setFrame:", &[], &[0.0, top, w, h - top])?;
        let layer = objc::send(m, content, "layer", &[])?;
        if layer != 0 {
            objc::send_f(m, layer, "setCornerRadius:", &[], &[10.0])?;
            objc::send(m, layer, "setMasksToBounds:", &[1])?;
        }
    }
    objc::send(m, window, "addSubview:", &[content])?;
    objc::send(m, content, "setNeedsLayout", &[])?;
    objc::send(m, content, "layoutIfNeeded", &[])?;
    view::will_appear(m, target)?;
    view::did_appear(m, target)?;
    if completion != 0 {
        crate::blocks::invoke(m, completion, &[])?;
    }
    Ok(())
}

/// Takes `target` (and anything it presents) off screen.
fn dismiss_presented(m: &mut dyn Machine, presenter: Id, target: Id) -> Result<()> {
    let next = props::get(target, "_presented");
    if next != 0 {
        dismiss_presented(m, target, next)?;
    }
    objc::send(m, target, "viewWillDisappear:", &[0])?;
    let content = vc(target, |c| c.view);
    if content != 0 {
        objc::send(m, content, "removeFromSuperview", &[])?;
    }
    let dim = props::get(target, "_dimmingView");
    if dim != 0 {
        objc::send(m, dim, "removeFromSuperview", &[])?;
        props::set_object(m, target, "_dimmingView", 0)?;
    }
    objc::send(m, target, "viewDidDisappear:", &[0])?;
    // Presenting it again sends the appearance messages again.
    vc(target, |c| {
        c.will_appear_sent = false;
        c.did_appear_sent = false;
    });
    props::set_raw(target, "_presenting", 0);
    // Releases the presentation's reference last: it may be the only one.
    props::set_object(m, presenter, "_presented", 0)
}

fn dismiss(m: &mut dyn Machine) -> Result<()> {
    let (obj, completion) = (m.x(0), m.x(3));
    // Sent to a presenter, it dismisses what that presents; sent to a
    // presented controller with nothing of its own on screen, it asks its
    // presenter to dismiss it.
    let mut target = presented(obj);
    let mut presenter = if target != 0 { presenting(target) } else { 0 };
    if target == 0 {
        presenter = presenting(obj);
        if presenter != 0 {
            target = props::get(presenter, "_presented");
        }
    }
    if target != 0 && presenter != 0 {
        objc::retain(target);
        let r = dismiss_presented(m, presenter, target);
        objc::release(m, target)?;
        r?;
    }
    if completion != 0 {
        crate::blocks::invoke(m, completion, &[])?;
    }
    Ok(())
}

pub fn setup() {
    let Some(cls) = objc::class_named("UIViewController") else {
        return;
    };
    for (sel, f) in [
        (
            "presentViewController:animated:completion:",
            present as HostFn,
        ),
        ("dismissViewControllerAnimated:completion:", dismiss),
        ("presentedViewController", |m| {
            let p = presented(m.x(0));
            ret(m, p)
        }),
        ("presentingViewController", |m| {
            let p = presenting(m.x(0));
            ret(m, p)
        }),
    ] {
        objc::add_method(cls, sel, f);
    }
}
