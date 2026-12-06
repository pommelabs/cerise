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
//! A sheet can be dragged down to dismiss it, as on iOS: a touch that
//! starts on the sheet and moves down (while the scroll view under it, if
//! any, is at its top) takes the sheet with it, and lifting a quarter of
//! the way down dismisses it, asking the presentation controller's
//! delegate first. `modalInPresentation` keeps it up.
//!
//! Behaviour follows Apple's documentation for `UIViewController`
//! ("Presenting a view controller"), `UIModalPresentationStyle`,
//! `UIPresentationController`, `UISheetPresentationController` and
//! `UIAdaptivePresentationControllerDelegate`.

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use super::view::{self, vc};
use crate::env::{Touch, TouchPhase};
use crate::foundation::{self, props};
use crate::objc::{self, Id};

/// How far a sheet's top sits below the safe area's top: a large sheet
/// starts right at it (measured from iOS 27.2 Simulator screenshots).
const SHEET_GAP: f64 = 0.0;
/// The radius of a sheet's corners (measured likewise).
const SHEET_CORNER_RADIUS: f64 = 38.0;
/// How dark the screen behind a sheet goes: the Simulator dims a page of
/// (247, 246, 251) to (198, 197, 201), black at about 0.2.
const SHEET_DIMMING: f64 = 0.2;
/// kCALayerMinXMinYCorner | kCALayerMaxXMinYCorner.
const SHEET_TOP_CORNERS: u64 = 1 | 2;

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
        let color = objc::send_f(
            m,
            color_cls,
            "colorWithWhite:alpha:",
            &[],
            &[0.0, SHEET_DIMMING],
        )?;
        objc::send(m, dim, "setBackgroundColor:", &[color])?;
        objc::send(m, window, "addSubview:", &[dim])?;
        props::set_object(m, target, "_dimmingView", dim)?;
        objc::release(m, dim)?;
        let top = crate::env::device().safe_area[0] + SHEET_GAP;
        objc::send_f(m, content, "setFrame:", &[], &[0.0, top, w, h - top])?;
        props::set_raw(content, "_sheetOf", target);
        let layer = objc::send(m, content, "layer", &[])?;
        if layer != 0 {
            objc::send_f(m, layer, "setCornerRadius:", &[], &[SHEET_CORNER_RADIUS])?;
            // Only the top corners round; the sheet runs off the bottom of
            // the screen.
            objc::send(m, layer, "setMaskedCorners:", &[SHEET_TOP_CORNERS])?;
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
        props::set_raw(content, "_sheetOf", 0);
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

// ---- Presentation controllers ---------------------------------------------------

fn is_sheet_style(style: i64) -> bool {
    // automatic, pageSheet, formSheet.
    matches!(style, -2 | 1 | 2)
}

/// The presentation controller for `obj`, made on first use.
fn presentation_controller(m: &mut dyn Machine, obj: Id) -> Result<Id> {
    let existing = props::get(obj, "_presentationController");
    if existing != 0 {
        return Ok(existing);
    }
    let style = props::get(obj, "modalPresentationStyle") as i64;
    let name = if is_sheet_style(style) {
        "UISheetPresentationController"
    } else {
        "UIPresentationController"
    };
    let cls = objc::class_named(name).unwrap_or(0);
    let pc = objc::send(m, cls, "alloc", &[])?;
    let pc = objc::send(m, pc, "init", &[])?;
    // The controller keeps it; it points back without keeping the controller.
    props::set_raw(pc, "_presented", obj);
    props::set_object(m, obj, "_presentationController", pc)?;
    objc::release(m, pc)?;
    Ok(pc)
}

fn delegate_of(vc: Id) -> (Id, Id) {
    let pc = props::get(vc, "_presentationController");
    let d = if pc != 0 {
        props::get(pc, "delegate")
    } else {
        0
    };
    (pc, d)
}

/// Asks the delegate whether a drag may dismiss `target`, and dismisses it
/// if so, with the will/did messages around it. Whether it went.
fn dismiss_by_drag(m: &mut dyn Machine, target: Id) -> Result<bool> {
    let (pc, delegate) = delegate_of(target);
    let attempt = |m: &mut dyn Machine| -> Result<bool> {
        if pc != 0 {
            objc::send_if_responds(
                m,
                delegate,
                "presentationControllerDidAttemptToDismiss:",
                &[pc],
            )?;
        }
        Ok(false)
    };
    if props::get(target, "isModalInPresentation") != 0 {
        return attempt(m);
    }
    if pc != 0 {
        if let Some(v) =
            objc::send_if_responds(m, delegate, "presentationControllerShouldDismiss:", &[pc])?
        {
            if v & 0xff == 0 {
                return attempt(m);
            }
        }
        objc::send_if_responds(m, delegate, "presentationControllerWillDismiss:", &[pc])?;
    }
    let presenter = props::get(target, "_presenting");
    if presenter == 0 {
        return Ok(false);
    }
    objc::retain(target);
    let r = dismiss_presented(m, presenter, target);
    if r.is_ok() && pc != 0 {
        objc::send_if_responds(m, delegate, "presentationControllerDidDismiss:", &[pc])?;
    }
    objc::release(m, target)?;
    r.map(|_| true)
}

// ---- Dragging a sheet down --------------------------------------------------------

/// A touch that started on a sheet.
struct Drag {
    touch: u64,
    target: Id,
    sheet: Id,
    start: (f64, f64),
    top: f64,
    /// Whether the sheet follows the finger (the touch was taken from the
    /// view under it).
    active: bool,
    /// Whether the touch's view may still scroll up instead.
    scrolls: bool,
    /// Whether the touch is being cancelled for its view, which the
    /// sheet lets through.
    cancelling: bool,
}

crate::process_local! {
    static DRAG: std::sync::Mutex<Option<Drag>> = const { std::sync::Mutex::new(None) };
}

/// How far a finger moves down before the sheet follows it.
const DRAG_SLOP: f64 = 10.0;

/// The sheet `view` is in, and the controller it shows.
fn sheet_of(mut v: Id) -> Option<(Id, Id)> {
    while v != 0 && objc::is_kind_of(v, "UIView") {
        let target = props::get(v, "_sheetOf");
        if target != 0 {
            return Some((v, target));
        }
        v = view::view(v, |d| d.superview);
    }
    None
}

/// Whether `v` is in a vertical scroll view that is scrolled down from its
/// top, so a downward drag scrolls it rather than the sheet.
fn in_scrolled_view(m: &mut dyn Machine, mut v: Id, sheet: Id) -> Result<bool> {
    while v != 0 && v != sheet && objc::is_kind_of(v, "UIView") {
        if objc::is_kind_of(v, "UIScrollView") {
            let offset = super::scroll::offset(v);
            let inset = super::scroll::adjusted_insets(m, v)?;
            if offset.y > -inset[0] + 0.5 {
                return Ok(true);
            }
        }
        v = view::view(v, |d| d.superview);
    }
    Ok(false)
}

/// What a touch does to a sheet being dragged.
pub(crate) enum DragStep {
    /// Deliver the touch as usual.
    Pass,
    /// The sheet took the touch: nothing else sees it.
    Taken,
    /// The sheet just took the touch: cancel it for its view.
    TakeAndCancel,
}

/// Notes a touch that began on `hit`.
pub(crate) fn touch_began(m: &mut dyn Machine, t: &Touch, hit: Id) -> Result<()> {
    let drag = match sheet_of(hit) {
        Some((sheet, target)) => {
            let frame = view::view(sheet, |d| d.frame);
            Some(Drag {
                touch: t.id,
                target,
                sheet,
                start: (t.x, t.y),
                top: frame.y,
                active: false,
                scrolls: in_scrolled_view(m, hit, sheet)?,
                cancelling: false,
            })
        }
        None => None,
    };
    DRAG.with(|d| *d.lock().unwrap() = drag);
    Ok(())
}

/// Moves, drops or lets go of the sheet for a touch that moved or ended.
pub(crate) fn touch_moved(m: &mut dyn Machine, t: &Touch) -> Result<DragStep> {
    let Some((sheet, target, start, top, active, scrolls)) = DRAG.with(|d| {
        let mut d = d.lock().unwrap();
        let d = d.as_mut().filter(|d| d.touch == t.id)?;
        if std::mem::take(&mut d.cancelling) {
            return None;
        }
        Some((d.sheet, d.target, d.start, d.top, d.active, d.scrolls))
    }) else {
        return Ok(DragStep::Pass);
    };
    let (dx, dy) = (t.x - start.0, t.y - start.1);
    let ended = matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled);
    if !active {
        let begins = !ended && !scrolls && dy > DRAG_SLOP && dx.abs() < dy;
        if !begins {
            if ended {
                DRAG.with(|d| *d.lock().unwrap() = None);
            }
            return Ok(DragStep::Pass);
        }
        DRAG.with(|d| {
            if let Some(d) = d.lock().unwrap().as_mut() {
                d.active = true;
                d.cancelling = true;
            }
        });
        place_sheet(m, sheet, top + dy)?;
        return Ok(DragStep::TakeAndCancel);
    }
    if !ended {
        place_sheet(m, sheet, top + dy.max(0.0))?;
        return Ok(DragStep::Taken);
    }
    DRAG.with(|d| *d.lock().unwrap() = None);
    let height = view::view(sheet, |d| d.frame.height);
    let gone = t.phase == TouchPhase::Ended && dy > height / 4.0 && dismiss_by_drag(m, target)?;
    if !gone {
        place_sheet(m, sheet, top)?;
    }
    Ok(DragStep::Taken)
}

fn place_sheet(m: &mut dyn Machine, sheet: Id, y: f64) -> Result<()> {
    let f = view::view(sheet, |d| d.frame);
    objc::send_f(m, sheet, "setFrame:", &[], &[f.x, y, f.width, f.height])?;
    Ok(())
}

fn setup_controllers() {
    let nsobject = foundation::nsobject();
    let base = objc::class_named("UIPresentationController")
        .unwrap_or_else(|| objc::define_class("UIPresentationController", Some(nsobject), true));
    // The delegate is weak, as UIKit's is.
    props::scalars(base, &[("delegate", 0)]);
    let base_methods: &[(&str, HostFn)] = &[
        ("presentedViewController", |m| {
            let v = props::get(m.x(0), "_presented");
            ret(m, v)
        }),
        ("presentingViewController", |m| {
            let v = props::get(props::get(m.x(0), "_presented"), "_presenting");
            ret(m, v)
        }),
        ("presentedView", |m| {
            let target = props::get(m.x(0), "_presented");
            let v = if target != 0 {
                vc(target, |c| c.view)
            } else {
                0
            };
            ret(m, v)
        }),
        ("containerView", |m| {
            let target = props::get(m.x(0), "_presented");
            let v = if target != 0 {
                vc(target, |c| c.view)
            } else {
                0
            };
            let w = if v != 0 {
                view::view(v, |d| d.superview)
            } else {
                0
            };
            ret(m, w)
        }),
        ("presentationStyle", |m| {
            let target = props::get(m.x(0), "_presented");
            let v = props::get(target, "modalPresentationStyle");
            ret(m, v)
        }),
        ("adaptivePresentationStyle", |m| {
            let target = props::get(m.x(0), "_presented");
            let v = props::get(target, "modalPresentationStyle");
            ret(m, v)
        }),
        ("containerViewWillLayoutSubviews", |_| Ok(())),
        ("containerViewDidLayoutSubviews", |_| Ok(())),
    ];
    for &(sel, f) in base_methods {
        objc::add_method(base, sel, f);
    }
    let sheet = objc::class_named("UISheetPresentationController")
        .unwrap_or_else(|| objc::define_class("UISheetPresentationController", Some(base), true));
    props::objects(sheet, &["detents", "sourceView"]);
    props::copies(
        sheet,
        &[
            "selectedDetentIdentifier",
            "largestUndimmedDetentIdentifier",
        ],
    );
    props::scalars(
        sheet,
        &[
            ("prefersGrabberVisible", 0),
            ("prefersScrollingExpandsWhenScrolledToEdge", 1),
            ("prefersEdgeAttachedInCompactHeight", 0),
            ("widthFollowsPreferredContentSizeWhenEdgeAttached", 0),
            ("prefersPageSizing", 1),
        ],
    );
    // UISheetPresentationControllerAutomaticDimension.
    props::doubles(sheet, &[("preferredCornerRadius", -1.0)]);
    objc::add_method(sheet, "animateChanges:", |m| {
        let block = m.x(2);
        if block != 0 {
            crate::blocks::invoke(m, block, &[])?;
        }
        Ok(())
    });
    objc::add_method(sheet, "invalidateDetents", |_| Ok(()));

    let detent = objc::class_named("UISheetPresentationControllerDetent").unwrap_or_else(|| {
        objc::define_class("UISheetPresentationControllerDetent", Some(nsobject), true)
    });
    props::copies(detent, &["identifier"]);
    fn make_detent(m: &mut dyn Machine, cls: Id, identifier: &str) -> Result<()> {
        let d = objc::send(m, cls, "new", &[])?;
        props::set_object(m, d, "identifier", foundation::string(identifier))?;
        ret(m, objc::autorelease(d))
    }
    objc::add_class_method(detent, "mediumDetent", |m| {
        let cls = m.x(0);
        make_detent(m, cls, "com.apple.UIKit.medium")
    });
    objc::add_class_method(detent, "largeDetent", |m| {
        let cls = m.x(0);
        make_detent(m, cls, "com.apple.UIKit.large")
    });
    objc::add_class_method(detent, "customDetentWithIdentifier:resolver:", |m| {
        let (cls, id) = (m.x(0), m.x(2));
        let name = foundation::string_value(id).unwrap_or_default();
        make_detent(m, cls, &name)
    });
}

pub fn setup() {
    setup_controllers();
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
        ("presentationController", |m| {
            let obj = m.x(0);
            let pc = presentation_controller(m, obj)?;
            ret(m, pc)
        }),
        ("sheetPresentationController", |m| {
            let obj = m.x(0);
            let style = props::get(obj, "modalPresentationStyle") as i64;
            let pc = if is_sheet_style(style) {
                presentation_controller(m, obj)?
            } else {
                0
            };
            ret(m, pc)
        }),
    ] {
        objc::add_method(cls, sel, f);
    }
}
