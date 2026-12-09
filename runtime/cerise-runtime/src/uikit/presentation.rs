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
//! A popover (`.popover`) adapts to a sheet on this compact screen, as on
//! iPhone, unless its delegate's `adaptivePresentationStyle` answers
//! `.none`: then it shows at its `preferredContentSize` in a rounded box
//! beside its source, with an arrow pointing at the source, over a clear
//! view that dismisses it on a tap outside (asking the delegate first).
//!
//! Behaviour follows Apple's documentation for `UIViewController`
//! ("Presenting a view controller"), `UIModalPresentationStyle`,
//! `UIPresentationController`, `UISheetPresentationController`,
//! `UIPopoverPresentationController`, `UIPopoverPresentationControllerDelegate`
//! and `UIAdaptivePresentationControllerDelegate`.

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use super::view::{self, vc};
use crate::env::{Touch, TouchPhase};
use crate::foundation::{self, props};
use crate::graphics::Rect;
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
/// All four corners.
const ALL_CORNERS: u64 = 1 | 2 | 4 | 8;
/// A detent's largest height (`maximumDetentValue`) is the screen's
/// height less both safe areas; the sheet adds the bottom safe area below
/// it. In the iOS 27.2 Simulator on an 874pt screen with 62pt and 34pt
/// safe areas, Firefox's VPN sheet, a custom detent of 0.75 of
/// `maximumDetentValue`, floats with its top at 273.33pt and its bottom
/// at 866pt: 0.75 × 778 + 34 = 617.5pt, scaled by 386/402 and lifted 8pt
/// off the bottom.
/// A sheet below its largest height floats: inset this far from the
/// screen's sides and bottom, with every corner round and the bottom ones
/// following the screen's (measured from the same screenshot).
const FLOATING_INSET: f64 = 8.0;
const FLOATING_BOTTOM_RADIUS: f64 = 55.0;
/// The grabber: a capsule centred at the sheet's top, measured from the
/// same Simulator's menu sheet.
const GRABBER_SIZE: (f64, f64) = (56.0, 5.0);
const GRABBER_TOP: f64 = 5.5;
const GRABBER_RGB: [f64; 3] = [186.0 / 255.0, 184.0 / 255.0, 192.0 / 255.0];

/// `UIModalPresentationStyle.popover` and `.none`.
const POPOVER: i64 = 7;
const STYLE_NONE: i64 = -1;
/// `UIPopoverArrowDirection`'s up and down bits; `.any` is all four.
const ARROW_UP: u64 = 1;
const ARROW_DOWN: u64 = 2;
const ARROW_ANY: u64 = 15;
/// The popover's arrow and corners, as `UIPopoverBackgroundView`'s
/// `arrowHeight` and `arrowBase` describe them (measured on iOS's
/// standard popover chrome).
const ARROW_HEIGHT: f64 = 13.0;
const ARROW_BASE: f64 = 26.0;
/// A Liquid Glass popover's corners, fitted to Firefox's Google Lens tip
/// in the iOS 27.2 Simulator.
const POPOVER_CORNER_RADIUS: f64 = 34.0;
/// The rounding of the arrow's tip.
const ARROW_TIP_ROUND: f64 = 3.0;
/// `popoverLayoutMargins`' default: 10 points along each edge, inside the
/// safe area.
const POPOVER_MARGIN: f64 = 10.0;
/// The size of a popover whose controller gives no `preferredContentSize`.
const POPOVER_DEFAULT_SIZE: (f64, f64) = (320.0, 480.0);
/// Keys of a popover controller's `sourceRect` and `popoverLayoutMargins`.
const SOURCE_RECT_KEYS: [&str; 4] = ["_sourceX", "_sourceY", "_sourceW", "_sourceH"];
const MARGIN_KEYS: [&str; 4] = ["_marginTop", "_marginLeft", "_marginBottom", "_marginRight"];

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
    let popover = style == POPOVER && stays_popover(m, target)?;
    if popover {
        show_popover(m, target, window, content)?;
    } else if is_full_screen(style) {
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
        // What the sheet dims shows its tint dimmed too.
        for v in view::view(window, |d| d.subviews.clone()) {
            if props::get(v, "tintAdjustmentMode") == 0 && props::get(v, "_sheetOf") == 0 {
                props::set_raw(v, "_tintDimmedBy", target);
                objc::send(m, v, "setTintAdjustmentMode:", &[2])?;
            }
        }
        objc::send(m, window, "addSubview:", &[dim])?;
        props::set_object(m, target, "_dimmingView", dim)?;
        objc::release(m, dim)?;
        props::set_raw(content, "_sheetOf", target);
        objc::send(m, window, "addSubview:", &[content])?;
        size_sheet(m, target, content, w, h)?;
    }
    if is_full_screen(style) && !popover {
        objc::send(m, window, "addSubview:", &[content])?;
    }
    objc::send(m, content, "setNeedsLayout", &[])?;
    objc::send(m, content, "layoutIfNeeded", &[])?;
    if popover {
        // Laying the content out may have changed its preferred size.
        layout_popover(m, target)?;
    }
    view::will_appear(m, target)?;
    view::did_appear(m, target)?;
    if completion != 0 {
        crate::blocks::invoke(m, completion, &[])?;
    }
    Ok(())
}

/// Sizes a sheet's view `content` on a `w` × `h` screen for its
/// controller `target`'s detents: the full sheet below the status bar, or
/// floating above the screen's edges when a detent stops it lower.
fn size_sheet(m: &mut dyn Machine, target: Id, content: Id, w: f64, h: f64) -> Result<()> {
    let safe = crate::env::device().safe_area;
    let (safe_top, safe_bottom) = (safe[0], safe[2]);
    let top = safe_top + SHEET_GAP;
    let detent = first_detent_height(m, target, h - safe_top - safe_bottom)?;
    // The sheet reaches the detent's height above the bottom safe area.
    let floating = detent
        .map(|d| d + safe_bottom)
        .filter(|&d| d < h - top - 0.5);
    // A sheet that stops below full height is laid out at the screen's
    // full width, running to the screen's bottom, and drawn scaled by
    // (W - 16) / W about its centre, then shifted so its bottom sits the
    // inset above the screen's. Measured in the iOS 27.2 Simulator on a
    // 402pt-wide iPhone: every such sheet's UIDropShadowView has bounds
    // 402 × (detent + bottom safe area), transform scale 386/402 and
    // ty = h/2 · (1 - s) - 8; full-height sheets keep the identity.
    match floating {
        Some(d) => {
            let s = (w - 2.0 * FLOATING_INSET) / w;
            let ty = d / 2.0 * (1.0 - s) - FLOATING_INSET;
            objc::send_f(m, content, "setFrame:", &[], &[0.0, h - d, w, d])?;
            view::set_view_transform(content, [s, 0.0, 0.0, s, 0.0, ty]);
        }
        None => {
            if props::get(content, "_tset") != 0 {
                view::set_view_transform(content, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
            }
            objc::send_f(m, content, "setFrame:", &[], &[0.0, top, w, h - top])?;
        }
    };
    let layer = objc::send(m, content, "layer", &[])?;
    if layer != 0 {
        objc::send_f(m, layer, "setCornerRadius:", &[], &[SHEET_CORNER_RADIUS])?;
        if floating.is_some() {
            objc::send(m, layer, "setMaskedCorners:", &[ALL_CORNERS])?;
            props::set_raw(
                layer,
                "_bottomCornerRadius",
                FLOATING_BOTTOM_RADIUS.to_bits(),
            );
        } else {
            // Only the top corners round; the sheet runs off the
            // bottom of the screen.
            objc::send(m, layer, "setMaskedCorners:", &[SHEET_TOP_CORNERS])?;
        }
        objc::send(m, layer, "setMasksToBounds:", &[1])?;
    }
    decorate_sheet(m, target, content, floating.is_some())
}

/// The sheet's own backdrop, behind the app's view (iOS draws the sheet
/// on a light glass material, which an app's translucent background lets
/// through), and its grabber when the controller asks for one: views of
/// the window that follow the sheet's frame.
fn decorate_sheet(m: &mut dyn Machine, target: Id, content: Id, floating: bool) -> Result<()> {
    let window = view::view(content, |d| d.superview);
    let f = view::view(content, |d| d.frame);
    let view_cls = objc::class_named("UIView").unwrap_or(0);
    let color_cls = objc::class_named("UIColor").unwrap_or(0);
    let mut backdrop = props::get(target, "_sheetBackdrop");
    if backdrop == 0 {
        backdrop = objc::send(m, view_cls, "new", &[])?;
        let white = objc::send_f(m, color_cls, "colorWithWhite:alpha:", &[], &[1.0, 1.0])?;
        objc::send(m, backdrop, "setBackgroundColor:", &[white])?;
        objc::send(m, backdrop, "setUserInteractionEnabled:", &[0])?;
        props::set_object(m, target, "_sheetBackdrop", backdrop)?;
        objc::release(m, backdrop)?;
    }
    objc::send_f(
        m,
        backdrop,
        "setFrame:",
        &[],
        &[f.x, f.y, f.width, f.height],
    )?;
    view::set_view_transform(backdrop, view::view_transform(content));
    // Where the sheet shows, its transform applied.
    let t = view::view_transform(content);
    let f = {
        let (w, h) = (f.width * t[0], f.height * t[3]);
        Rect::new(
            f.x + (f.width - w) / 2.0 + t[4],
            f.y + (f.height - h) / 2.0 + t[5],
            w,
            h,
        )
    };
    let layer = objc::send(m, backdrop, "layer", &[])?;
    objc::send_f(m, layer, "setCornerRadius:", &[], &[SHEET_CORNER_RADIUS])?;
    if floating {
        objc::send(m, layer, "setMaskedCorners:", &[ALL_CORNERS])?;
        props::set_raw(
            layer,
            "_bottomCornerRadius",
            FLOATING_BOTTOM_RADIUS.to_bits(),
        );
    } else {
        objc::send(m, layer, "setMaskedCorners:", &[SHEET_TOP_CORNERS])?;
        props::set_raw(layer, "_bottomCornerRadius", 0);
    }
    objc::send(m, layer, "setMasksToBounds:", &[1])?;
    if window != 0 {
        objc::send(
            m,
            window,
            "insertSubview:belowSubview:",
            &[backdrop, content],
        )?;
    }

    let pc = props::get(target, "_presentationController");
    let wants_grabber = pc != 0
        && objc::is_kind_of(pc, "UISheetPresentationController")
        && props::get(pc, "prefersGrabberVisible") & 0xff != 0;
    let mut grabber = props::get(target, "_sheetGrabber");
    if !wants_grabber {
        if grabber != 0 {
            objc::send(m, grabber, "removeFromSuperview", &[])?;
            props::set_object(m, target, "_sheetGrabber", 0)?;
        }
        return Ok(());
    }
    if grabber == 0 {
        grabber = objc::send(m, view_cls, "new", &[])?;
        let grey = objc::send_f(
            m,
            color_cls,
            "colorWithRed:green:blue:alpha:",
            &[],
            &[GRABBER_RGB[0], GRABBER_RGB[1], GRABBER_RGB[2], 1.0],
        )?;
        objc::send(m, grabber, "setBackgroundColor:", &[grey])?;
        objc::send(m, grabber, "setUserInteractionEnabled:", &[0])?;
        let gl = objc::send(m, grabber, "layer", &[])?;
        objc::send_f(m, gl, "setCornerRadius:", &[], &[GRABBER_SIZE.1 / 2.0])?;
        props::set_object(m, target, "_sheetGrabber", grabber)?;
        objc::release(m, grabber)?;
    }
    let (gw, gh) = GRABBER_SIZE;
    objc::send_f(
        m,
        grabber,
        "setFrame:",
        &[],
        &[f.x + (f.width - gw) / 2.0, f.y + GRABBER_TOP, gw, gh],
    )?;
    if window != 0 {
        objc::send(
            m,
            window,
            "insertSubview:aboveSubview:",
            &[grabber, content],
        )?;
    }
    Ok(())
}

/// Takes a sheet's backdrop and grabber, or a popover's box and arrow,
/// off screen.
fn remove_decorations(m: &mut dyn Machine, target: Id) -> Result<()> {
    for key in [
        "_sheetBackdrop",
        "_sheetGrabber",
        "_popoverBox",
        "_popoverArrow",
    ] {
        let v = props::get(target, key);
        if v != 0 {
            objc::send(m, v, "removeFromSuperview", &[])?;
            props::set_object(m, target, key, 0)?;
        }
    }
    Ok(())
}

/// Sizes the sheet `pc` presents again, if it is on screen.
fn resize_presented_sheet(m: &mut dyn Machine, pc: Id) -> Result<()> {
    let target = props::get(pc, "_presented");
    if target == 0 || props::get(target, "_presenting") == 0 {
        return Ok(());
    }
    let style = props::get(target, "modalPresentationStyle") as i64;
    if is_full_screen(style) {
        return Ok(());
    }
    let content = vc(target, |c| c.view);
    if content == 0 || props::get(content, "_sheetOf") != target {
        return Ok(());
    }
    let window = view::view(content, |d| d.superview);
    if window == 0 {
        return Ok(());
    }
    let frame = view::view(window, |v| v.frame);
    size_sheet(m, target, content, frame.width, frame.height)?;
    objc::send(m, content, "setNeedsLayout", &[])?;
    Ok(())
}

/// The height a sheet starts at: its selected detent, or else its
/// smallest, resolved against `max`, the largest height a detent can
/// have. `None` when its controller has no detents.
fn first_detent_height(m: &mut dyn Machine, target: Id, max: f64) -> Result<Option<f64>> {
    let pc = props::get(target, "_presentationController");
    if pc == 0 || !objc::is_kind_of(pc, "UISheetPresentationController") {
        return Ok(None);
    }
    let detents = props::get(pc, "detents");
    if detents == 0 {
        return Ok(None);
    }
    let selected = foundation::string_value(props::get(pc, "selectedDetentIdentifier"));
    let mut heights = Vec::new();
    for d in foundation::collections::items(detents) {
        let height = detent_height(m, d, max)?;
        let id = foundation::string_value(props::get(d, "identifier"));
        if selected.is_some() && id == selected {
            return Ok(Some(height));
        }
        heights.push(height);
    }
    Ok(heights.into_iter().reduce(f64::min))
}

/// A detent's height: large is the most a sheet gets, medium about half
/// of it, and a custom one what its resolver answers.
fn detent_height(m: &mut dyn Machine, detent: Id, max: f64) -> Result<f64> {
    let resolver = props::get(detent, "_resolver");
    if resolver != 0 {
        let cls =
            objc::class_named("_UISheetPresentationControllerDetentResolutionContext").unwrap_or(0);
        let ctx = objc::create_instance(cls);
        props::set_raw(ctx, "maximumDetentValue", max.to_bits());
        crate::blocks::invoke(m, resolver, &[ctx])?;
        let v = m.d(0);
        objc::release(m, ctx)?;
        // A resolver may answer nil (as NaN) to leave the detent out.
        return Ok(if v.is_finite() {
            v.clamp(0.0, max)
        } else {
            max
        });
    }
    let id = foundation::string_value(props::get(detent, "identifier"));
    Ok(if id.as_deref() == Some("com.apple.UIKit.medium") {
        (max / 2.0).round()
    } else {
        max
    })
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
    remove_decorations(m, target)?;
    let dim = props::get(target, "_dimmingView");
    if dim != 0 {
        let window = view::view(dim, |d| d.superview);
        for v in view::view(window, |d| d.subviews.clone()) {
            if props::get(v, "_tintDimmedBy") == target {
                props::set_raw(v, "_tintDimmedBy", 0);
                objc::send(m, v, "setTintAdjustmentMode:", &[0])?;
            }
        }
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

// ---- Popovers -------------------------------------------------------------------

/// Whether a popover stays a popover on this (horizontally compact)
/// screen: only when its delegate's `adaptivePresentationStyle` answers
/// `.none`. Otherwise it adapts, as UIKit's do on iPhone.
fn stays_popover(m: &mut dyn Machine, target: Id) -> Result<bool> {
    let pc = presentation_controller(m, target)?;
    let delegate = props::get(pc, "delegate");
    if delegate == 0 {
        return Ok(false);
    }
    let style = if objc::responds_to(
        delegate,
        objc::sel("adaptivePresentationStyleForPresentationController:traitCollection:"),
    ) {
        let cls = objc::class_named("UITraitCollection").unwrap_or(0);
        let traits = objc::send(m, cls, "currentTraitCollection", &[])?;
        objc::send(
            m,
            delegate,
            "adaptivePresentationStyleForPresentationController:traitCollection:",
            &[pc, traits],
        )?
    } else {
        match objc::send_if_responds(
            m,
            delegate,
            "adaptivePresentationStyleForPresentationController:",
            &[pc],
        )? {
            Some(v) => v,
            None => return Ok(false),
        }
    };
    Ok(style as i64 == STYLE_NONE)
}

/// Puts `content`, the view of the popover `target`, on screen: in a
/// rounded box with an arrow at its source, over a clear view that
/// dismisses it when the touch lands outside.
fn show_popover(m: &mut dyn Machine, target: Id, window: Id, content: Id) -> Result<()> {
    let bounds = view::view(window, |d| d.frame);
    let catcher_cls = objc::class_named("_UIPopoverDismissingView").unwrap_or(0);
    let catcher = objc::send(m, catcher_cls, "alloc", &[])?;
    let catcher = objc::send_f(
        m,
        catcher,
        "initWithFrame:",
        &[],
        &[0.0, 0.0, bounds.width, bounds.height],
    )?;
    props::set_raw(catcher, "_popoverOf", target);
    // What the popover covers shows its tint dimmed, as behind a sheet
    // (the iOS 27.2 Simulator greys Firefox's toolbar under its hints).
    for v in view::view(window, |d| d.subviews.clone()) {
        if props::get(v, "tintAdjustmentMode") == 0 && props::get(v, "_sheetOf") == 0 {
            props::set_raw(v, "_tintDimmedBy", target);
            objc::send(m, v, "setTintAdjustmentMode:", &[2])?;
        }
    }
    objc::send(m, window, "addSubview:", &[catcher])?;
    // Dismissal takes it away with a sheet's dimming view.
    props::set_object(m, target, "_dimmingView", catcher)?;
    objc::release(m, catcher)?;

    let view_cls = objc::class_named("UIView").unwrap_or(0);
    let arrow = objc::send(m, view_cls, "new", &[])?;
    objc::send(m, arrow, "setUserInteractionEnabled:", &[0])?;
    let shape_cls = objc::class_named("CAShapeLayer").unwrap_or(0);
    let shape = objc::send(m, shape_cls, "layer", &[])?;
    let arrow_layer = objc::send(m, arrow, "layer", &[])?;
    objc::send(m, arrow_layer, "addSublayer:", &[shape])?;
    props::set_raw(arrow, "_popoverArrowShape", shape);
    objc::send(m, window, "addSubview:", &[arrow])?;
    props::set_object(m, target, "_popoverArrow", arrow)?;
    objc::release(m, arrow)?;

    let popover_box = objc::send(m, view_cls, "new", &[])?;
    let layer = objc::send(m, popover_box, "layer", &[])?;
    objc::send_f(m, layer, "setCornerRadius:", &[], &[POPOVER_CORNER_RADIUS])?;
    objc::send(m, layer, "setMasksToBounds:", &[1])?;
    // Liquid Glass, with its rim.
    props::set_raw(layer, "_glassRim", 1);
    let (blur, saturation) = super::effects::glass_backdrop(0);
    props::set_raw(layer, "_backdropBlur", blur.to_bits());
    props::set_raw(layer, "_backdropSaturation", saturation.to_bits());
    objc::send(m, popover_box, "addSubview:", &[content])?;
    objc::send(m, window, "addSubview:", &[popover_box])?;
    props::set_object(m, target, "_popoverBox", popover_box)?;
    objc::release(m, popover_box)?;
    layout_popover(m, target)
}

/// The popover's colour: its controller's `backgroundColor`, else the
/// system background as glass lets what is behind show through (Firefox's
/// Lens tip is (251,250,255) over (246,245,250) in the Simulator).
fn popover_color(m: &mut dyn Machine, pc: Id) -> Result<Id> {
    let c = props::get(pc, "backgroundColor");
    if c != 0 {
        return Ok(c);
    }
    let cls = objc::class_named("UIColor").unwrap_or(0);
    let base = objc::send(m, cls, "systemBackgroundColor", &[])?;
    objc::send_f(
        m,
        base,
        "colorWithAlphaComponent:",
        &[],
        &[POPOVER_GLASS_ALPHA],
    )
}

/// How much of the system background a glass popover shows.
const POPOVER_GLASS_ALPHA: f64 = 0.8;

/// The view a popover points at: its `sourceView`, else its `sourceItem`
/// or `barButtonItem` (a view itself, or a bar item's custom view).
fn source_view(pc: Id) -> Id {
    let sv = props::get(pc, "sourceView");
    if sv != 0 {
        return sv;
    }
    for key in ["sourceItem", "barButtonItem"] {
        let item = props::get(pc, key);
        if item == 0 {
            continue;
        }
        if objc::is_kind_of(item, "UIView") {
            return item;
        }
        let custom = props::get(item, "customView");
        if custom != 0 {
            return custom;
        }
    }
    0
}

/// The popover's source on screen: its `sourceRect` in its source view
/// (the view's bounds when the rect is null or empty, as for a source
/// item), else the screen's middle.
fn popover_source(m: &mut dyn Machine, pc: Id, screen: (f64, f64)) -> Result<[f64; 4]> {
    let sv = source_view(pc);
    if sv == 0 {
        return Ok([screen.0 / 2.0, screen.1 / 2.0, 0.0, 0.0]);
    }
    let mut r = SOURCE_RECT_KEYS.map(|k| props::get_f64(pc, k));
    if !r.iter().all(|v| v.is_finite())
        || (r[2] == 0.0 && r[3] == 0.0 && r[0] == 0.0 && r[1] == 0.0)
    {
        let (o, f) = view::view(sv, |d| (d.bounds_origin, d.frame));
        r = [o.x, o.y, f.width, f.height];
    }
    objc::send_f(m, sv, "convertRect:toView:", &[0], &r)?;
    Ok([m.d(0), m.d(1), m.d(2), m.d(3)])
}

/// Places a popover's box and arrow for its preferred size, next to its
/// source and inside the safe area and layout margins, on the side its
/// permitted arrow directions allow with the most room.
fn layout_popover(m: &mut dyn Machine, target: Id) -> Result<()> {
    let (popover_box, arrow) = (
        props::get(target, "_popoverBox"),
        props::get(target, "_popoverArrow"),
    );
    let pc = props::get(target, "_presentationController");
    if popover_box == 0 || arrow == 0 || pc == 0 {
        return Ok(());
    }
    let window = view::view(popover_box, |d| d.superview);
    let screen = view::view(window, |d| d.frame);
    let (sw, sh) = (screen.width, screen.height);
    let mut size = (
        props::get_f64(target, "_preferredContentW"),
        props::get_f64(target, "_preferredContentH"),
    );
    if size.0 <= 0.0 {
        size.0 = POPOVER_DEFAULT_SIZE.0;
    }
    if size.1 <= 0.0 {
        size.1 = POPOVER_DEFAULT_SIZE.1;
    }
    let safe = crate::env::device().safe_area;
    let margins = MARGIN_KEYS.map(|k| props::get_f64(pc, k));
    // Margins that reach into the safe area (Firefox's hints cancel it
    // out) still leave 10 points at the screen's edge, as the iOS 27.2
    // Simulator shows.
    let inset: [f64; 4] = std::array::from_fn(|i| (safe[i] + margins[i]).max(POPOVER_MARGIN));
    let (top, left, bottom, right) = (inset[0], inset[1], sh - inset[2], sw - inset[3]);
    let src = popover_source(m, pc, (sw, sh))?;
    for (k, v) in POPOVER_SOURCE_SEEN.iter().zip(src) {
        props::set_raw(target, k, v.to_bits());
    }
    let (above, below) = (
        src[1] - ARROW_HEIGHT - top,
        bottom - (src[1] + src[3]) - ARROW_HEIGHT,
    );
    let mut permitted = props::get(pc, "permittedArrowDirections") & (ARROW_UP | ARROW_DOWN);
    if permitted == 0 {
        permitted = ARROW_UP | ARROW_DOWN;
    }
    // An up arrow hangs the popover below its source.
    let direction = match permitted {
        ARROW_UP => ARROW_UP,
        ARROW_DOWN => ARROW_DOWN,
        _ if below >= size.1 || below >= above => ARROW_UP,
        _ => ARROW_DOWN,
    };
    let room = if direction == ARROW_UP { below } else { above };
    let (w, h) = (size.0.min(right - left).max(0.0), size.1.min(room).max(0.0));
    let mid = src[0] + src[2] / 2.0;
    let x = (mid - w / 2.0).clamp(left, (right - w).max(left));
    let (y, arrow_y) = if direction == ARROW_UP {
        let a = src[1] + src[3];
        (a + ARROW_HEIGHT, a)
    } else {
        let a = src[1] - ARROW_HEIGHT;
        (a - h, a)
    };
    props::set_raw(pc, "arrowDirection", direction);
    objc::send_f(m, popover_box, "setFrame:", &[], &[x, y, w, h])?;
    let content = vc(target, |c| c.view);
    if content != 0 {
        objc::send_f(m, content, "setFrame:", &[], &[0.0, 0.0, w, h])?;
    }
    let color = popover_color(m, pc)?;
    objc::send(m, popover_box, "setBackgroundColor:", &[color])?;

    // The arrow stays clear of the box's rounded corners.
    let lo = x + POPOVER_CORNER_RADIUS + ARROW_BASE / 2.0;
    let hi = x + w - POPOVER_CORNER_RADIUS - ARROW_BASE / 2.0;
    let tip = if lo <= hi {
        mid.clamp(lo, hi)
    } else {
        x + w / 2.0
    };
    objc::send_f(
        m,
        arrow,
        "setFrame:",
        &[],
        &[tip - ARROW_BASE / 2.0, arrow_y, ARROW_BASE, ARROW_HEIGHT],
    )?;
    let path_cls = objc::class_named("UIBezierPath").unwrap_or(0);
    let path = objc::send(m, path_cls, "bezierPath", &[])?;
    let (tip_y, base_y) = if direction == ARROW_UP {
        (0.0, ARROW_HEIGHT)
    } else {
        (ARROW_HEIGHT, 0.0)
    };
    // Straight sides that meet in a rounded tip.
    let k = ARROW_TIP_ROUND / (ARROW_BASE / 2.0);
    let near = |t: f64| tip_y + (base_y - tip_y) * k * t;
    objc::send_f(m, path, "moveToPoint:", &[], &[0.0, base_y])?;
    objc::send_f(
        m,
        path,
        "addLineToPoint:",
        &[],
        &[ARROW_BASE / 2.0 - ARROW_TIP_ROUND, near(1.0)],
    )?;
    objc::send_f(
        m,
        path,
        "addQuadCurveToPoint:controlPoint:",
        &[],
        &[
            ARROW_BASE / 2.0 + ARROW_TIP_ROUND,
            near(1.0),
            ARROW_BASE / 2.0,
            tip_y,
        ],
    )?;
    objc::send_f(m, path, "addLineToPoint:", &[], &[ARROW_BASE, base_y])?;
    objc::send(m, path, "closePath", &[])?;
    let cg_path = objc::send(m, path, "CGPath", &[])?;
    let shape = props::get(arrow, "_popoverArrowShape");
    objc::send(m, shape, "setPath:", &[cg_path])?;
    let cg_color = objc::send(m, color, "CGColor", &[])?;
    objc::send(m, shape, "setFillColor:", &[cg_color])?;
    Ok(())
}

/// Where `layout_popover` last found a popover's source.
const POPOVER_SOURCE_SEEN: [&str; 4] = [
    "_popoverSrcX",
    "_popoverSrcY",
    "_popoverSrcW",
    "_popoverSrcH",
];

/// After a layout pass of `window`, a popover on it whose source moved
/// (an address bar the keyboard pushed up, say) moves with it, as UIKit's
/// popovers follow their `sourceView`.
pub fn follow_popover_sources(m: &mut dyn Machine, window: Id) -> Result<()> {
    let screen = view::view(window, |d| (d.frame.width, d.frame.height));
    for sub in view::view(window, |d| d.subviews.clone()) {
        let target = props::get(sub, "_popoverOf");
        if target == 0 || props::get(target, "_presenting") == 0 {
            continue;
        }
        let pc = props::get(target, "_presentationController");
        let popover_box = props::get(target, "_popoverBox");
        if pc == 0 || popover_box == 0 {
            continue;
        }
        let src = popover_source(m, pc, screen)?;
        let seen = POPOVER_SOURCE_SEEN.map(|k| f64::from_bits(props::get(target, k)));
        if src.iter().zip(seen).all(|(a, b)| (a - b).abs() < 0.01) {
            continue;
        }
        layout_popover(m, target)?;
        view::layout(m, popover_box)?;
    }
    Ok(())
}

/// A presented controller's `preferredContentSize` changed: a popover
/// resizes to it.
pub(crate) fn preferred_size_changed(m: &mut dyn Machine, obj: Id) -> Result<()> {
    if props::get(obj, "_popoverBox") != 0 {
        layout_popover(m, obj)?;
    }
    Ok(())
}

/// A touch outside the popover `target` dismisses it, unless its delegate
/// says no.
fn dismiss_popover_by_tap(m: &mut dyn Machine, target: Id) -> Result<()> {
    let (pc, delegate) = delegate_of(target);
    if pc != 0 {
        if let Some(v) = objc::send_if_responds(
            m,
            delegate,
            "popoverPresentationControllerShouldDismissPopover:",
            &[pc],
        )? {
            if v & 0xff == 0 {
                return Ok(());
            }
        }
    }
    objc::retain(pc);
    let r = dismiss_by_drag(m, target);
    if let Ok(true) = r {
        objc::send_if_responds(
            m,
            delegate,
            "popoverPresentationControllerDidDismissPopover:",
            &[pc],
        )?;
    }
    objc::release(m, pc)?;
    r.map(|_| ())
}

// ---- Presentation controllers ---------------------------------------------------

fn is_sheet_style(style: i64) -> bool {
    // automatic, pageSheet, formSheet.
    matches!(style, -2 | 1 | 2)
}

/// The presentation controller for `obj`, made on first use.
fn presentation_controller(m: &mut dyn Machine, obj: Id) -> Result<Id> {
    let existing = props::get(obj, "_presentationController");
    let style = props::get(obj, "modalPresentationStyle") as i64;
    // One made before the style became `.popover` gives way to a popover
    // controller, which keeps its delegate.
    let stale = existing != 0
        && style == POPOVER
        && !objc::is_kind_of(existing, "UIPopoverPresentationController")
        && props::get(obj, "_presenting") == 0;
    if existing != 0 && !stale {
        return Ok(existing);
    }
    let old_delegate = if stale {
        props::get(existing, "delegate")
    } else {
        0
    };
    let name = if is_sheet_style(style) {
        "UISheetPresentationController"
    } else if style == POPOVER {
        "UIPopoverPresentationController"
    } else {
        "UIPresentationController"
    };
    let cls = objc::class_named(name).unwrap_or(0);
    let pc = objc::send(m, cls, "alloc", &[])?;
    let pc = objc::send(m, pc, "init", &[])?;
    // The controller keeps it; it points back without keeping the controller.
    props::set_raw(pc, "_presented", obj);
    if old_delegate != 0 {
        props::set_raw(pc, "delegate", old_delegate);
    }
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
    // Its backdrop and grabber go with it.
    let target = props::get(sheet, "_sheetOf");
    for key in ["_sheetBackdrop", "_sheetGrabber"] {
        let v = if target != 0 {
            props::get(target, key)
        } else {
            0
        };
        if v != 0 {
            let g = view::view(v, |d| d.frame);
            let gy = g.y + (y - f.y);
            objc::send_f(m, v, "setFrame:", &[], &[g.x, gy, g.width, g.height])?;
        }
    }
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
    objc::add_method(sheet, "invalidateDetents", |m| {
        let pc = m.x(0);
        resize_presented_sheet(m, pc)
    });
    // A sheet on screen moves to its new detents, as apps that size their
    // menus to fit after laying them out expect.
    objc::add_method(sheet, "setDetents:", |m| {
        let (pc, v) = (m.x(0), m.x(2));
        let copy = objc::send(m, v, "copy", &[])?;
        props::set_object(m, pc, "detents", copy)?;
        objc::release(m, copy)?;
        resize_presented_sheet(m, pc)
    });
    objc::add_method(sheet, "setSelectedDetentIdentifier:", |m| {
        let (pc, v) = (m.x(0), m.x(2));
        let copy = objc::send(m, v, "copy", &[])?;
        props::set_object(m, pc, "selectedDetentIdentifier", copy)?;
        objc::release(m, copy)?;
        resize_presented_sheet(m, pc)
    });

    setup_popover(base);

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
        let (cls, id, resolver) = (m.x(0), m.x(2), m.x(3));
        let name = foundation::string_value(id).unwrap_or_default();
        make_detent(m, cls, &name)?;
        let d = m.x(0);
        let block = crate::blocks::copy(m, resolver)?;
        props::set_raw(d, "_resolver", block);
        ret(m, d)
    });
    // What a custom detent's resolver is given.
    let context = objc::define_class(
        "_UISheetPresentationControllerDetentResolutionContext",
        Some(nsobject),
        true,
    );
    props::doubles(context, &[("maximumDetentValue", 0.0)]);
    objc::add_method(context, "traitCollection", |m| {
        let cls = objc::class_named("UITraitCollection").unwrap_or(0);
        let t = objc::send(m, cls, "currentTraitCollection", &[])?;
        ret(m, t)
    });
}

/// `UIPopoverPresentationController`, and the clear view behind a
/// popover that dismisses it.
fn setup_popover(base: Id) {
    let popover = objc::class_named("UIPopoverPresentationController")
        .unwrap_or_else(|| objc::define_class("UIPopoverPresentationController", Some(base), true));
    // The source view is weak, as UIKit's is.
    props::scalars(
        popover,
        &[
            ("sourceView", 0),
            ("permittedArrowDirections", ARROW_ANY),
            // `.unknown` until it is on screen.
            ("arrowDirection", u64::MAX),
            ("canOverlapSourceViewRect", 0),
        ],
    );
    props::objects(
        popover,
        &[
            "backgroundColor",
            "barButtonItem",
            "passthroughViews",
            "sourceItem",
            "popoverBackgroundViewClass",
        ],
    );
    objc::add_method(popover, "init", |m| {
        let obj = m.x(0);
        let cls = objc::class_named("UIPopoverPresentationController").unwrap_or(0);
        let superclass = objc::superclass(cls);
        let obj = objc::send_super(m, obj, superclass, "init", &[], &[])?;
        // The source rect starts null, and the margins at their default.
        for k in SOURCE_RECT_KEYS {
            props::set_raw(obj, k, f64::INFINITY.to_bits());
        }
        for k in MARGIN_KEYS {
            props::set_raw(obj, k, POPOVER_MARGIN.to_bits());
        }
        ret(m, obj)
    });
    let rect_methods: &[(&str, HostFn)] = &[
        ("sourceRect", |m| {
            let pc = m.x(0);
            let r = SOURCE_RECT_KEYS.map(|k| props::get_f64(pc, k));
            for (i, v) in r.into_iter().enumerate() {
                m.set_d(i, v);
            }
            Ok(())
        }),
        ("setSourceRect:", |m| {
            let pc = m.x(0);
            let r = [m.d(0), m.d(1), m.d(2), m.d(3)];
            for (k, v) in SOURCE_RECT_KEYS.into_iter().zip(r) {
                props::set_raw(pc, k, v.to_bits());
            }
            relayout(m, pc)
        }),
        ("popoverLayoutMargins", |m| {
            let pc = m.x(0);
            let r = MARGIN_KEYS.map(|k| props::get_f64(pc, k));
            for (i, v) in r.into_iter().enumerate() {
                m.set_d(i, v);
            }
            Ok(())
        }),
        ("setPopoverLayoutMargins:", |m| {
            let pc = m.x(0);
            let r = [m.d(0), m.d(1), m.d(2), m.d(3)];
            for (k, v) in MARGIN_KEYS.into_iter().zip(r) {
                props::set_raw(pc, k, v.to_bits());
            }
            relayout(m, pc)
        }),
    ];
    fn relayout(m: &mut dyn Machine, pc: Id) -> Result<()> {
        let target = props::get(pc, "_presented");
        if target != 0 {
            preferred_size_changed(m, target)?;
        }
        Ok(())
    }
    for &(sel, f) in rect_methods {
        objc::add_method(popover, sel, f);
    }
    objc::add_method(popover, "adaptivePresentationStyle", |m| {
        // A popover becomes a full-screen presentation on iPhone unless
        // its delegate keeps it.
        let pc = m.x(0);
        let target = props::get(pc, "_presented");
        let v = if props::get(target, "_popoverBox") != 0 {
            POPOVER
        } else {
            0
        };
        ret(m, v as u64)
    });

    let catcher = objc::define_class("_UIPopoverDismissingView", Some(view::view_class()), true);
    objc::add_method(catcher, "touchesEnded:withEvent:", |m| {
        let target = props::get(m.x(0), "_popoverOf");
        if target != 0 && props::get(target, "_presenting") != 0 {
            dismiss_popover_by_tap(m, target)?;
        }
        Ok(())
    });
    for sel in [
        "touchesBegan:withEvent:",
        "touchesMoved:withEvent:",
        "touchesCancelled:withEvent:",
    ] {
        objc::add_method(catcher, sel, |_| Ok(()));
    }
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
        // iPhone OS 3's modal API, removed from the SDK since: the same
        // presentation without a completion block.
        ("presentModalViewController:animated:", |m| {
            m.set_x(4, 0);
            present(m)
        }),
        ("dismissModalViewControllerAnimated:", |m| {
            m.set_x(3, 0);
            dismiss(m)
        }),
        ("modalViewController", |m| {
            let p = presented(m.x(0));
            ret(m, p)
        }),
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
        ("popoverPresentationController", |m| {
            let obj = m.x(0);
            let style = props::get(obj, "modalPresentationStyle") as i64;
            let pc = if style == POPOVER {
                presentation_controller(m, obj)?
            } else {
                0
            };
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
