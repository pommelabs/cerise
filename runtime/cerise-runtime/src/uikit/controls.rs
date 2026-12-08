//! UIControl's target-action plumbing and UISwitch.

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, ret, ret_bool, ret_size, view};
use crate::foundation::props;
use crate::graphics::Size;
use crate::objc::{self, Id, Sel};

/// A switch's fixed size on iOS 26 and later: 63 × 28pt, measured on
/// Firefox's settings switches in the iOS 27.2 Simulator (51 × 31 before).
const SWITCH_SIZE: Size = Size {
    width: 63.0,
    height: 28.0,
};

crate::process_local! {
    /// Target-action pairs by control. Targets are not retained, as on iOS.
    static TARGETS: std::sync::Mutex<std::collections::HashMap<Id, Vec<(Id, Sel, u64)>>> =
        std::sync::Mutex::new(std::collections::HashMap::new());
    /// `UIAction`s by control, with the events they handle. The control
    /// retains its actions.
    static ACTIONS: std::sync::Mutex<std::collections::HashMap<Id, Vec<(Id, u64)>>> =
        std::sync::Mutex::new(std::collections::HashMap::new());
}

/// UIControlEventPrimaryActionTriggered, which a button sends along with
/// touch-up-inside.
const PRIMARY_ACTION: u64 = 1 << 13;
const TOUCH_UP_INSIDE: u64 = 1 << 6;

fn add_action(m: &mut dyn Machine) -> Result<()> {
    let (obj, action, events) = (m.x(0), m.x(2), m.x(3));
    if action == 0 {
        return Ok(());
    }
    let added = ACTIONS.with(|a| {
        let mut a = a.lock().unwrap();
        let list = a.entry(obj).or_default();
        if list.iter().any(|&(x, e)| x == action && e == events) {
            false
        } else {
            list.push((action, events));
            true
        }
    });
    if added {
        objc::retain(action);
    }
    Ok(())
}

/// Removes `action`, or with no action every action with `identifier`,
/// or with neither every action, from the given events.
fn remove_actions(
    m: &mut dyn Machine,
    obj: Id,
    action: Id,
    identifier: Option<String>,
    events: u64,
) -> Result<()> {
    let removed: Vec<Id> = ACTIONS.with(|a| {
        let mut a = a.lock().unwrap();
        let Some(list) = a.get_mut(&obj) else {
            return Vec::new();
        };
        let mut gone = Vec::new();
        list.retain(|&(x, e)| {
            let matches = if action != 0 {
                x == action
            } else if identifier.is_some() {
                crate::foundation::string_value(props::get(x, "identifier")) == identifier
            } else {
                true
            };
            let drop = matches && e & events != 0;
            if drop {
                gone.push(x);
            }
            !drop
        });
        gone
    });
    for x in removed {
        objc::release(m, x)?;
    }
    Ok(())
}

/// Forgets a deallocated control's targets and actions, returning the
/// actions to release, so that a control later made at the same address
/// doesn't inherit them.
pub(crate) fn forget(obj: Id) -> Vec<Id> {
    TARGETS.with(|t| t.lock().unwrap().remove(&obj));
    ACTIONS
        .with(|a| a.lock().unwrap().remove(&obj))
        .map(|list| list.into_iter().map(|(x, _)| x).collect())
        .unwrap_or_default()
}

fn add_target(m: &mut dyn Machine) -> Result<()> {
    let (obj, target, action, events) = (m.x(0), m.x(2), m.x(3), m.x(4));
    TARGETS.with(|t| {
        let mut t = t.lock().unwrap();
        let list = t.entry(obj).or_default();
        if !list.contains(&(target, action, events)) {
            list.push((target, action, events));
        }
    });
    Ok(())
}

fn remove_target(m: &mut dyn Machine) -> Result<()> {
    let (obj, target, action, events) = (m.x(0), m.x(2), m.x(3), m.x(4));
    TARGETS.with(|t| {
        if let Some(list) = t.lock().unwrap().get_mut(&obj) {
            list.retain(|&(tg, a, e)| {
                !((target == 0 || tg == target) && (action == 0 || a == action) && e & events != 0)
            });
        }
    });
    // UIKit keeps a `UIAction` as one more target, so a nil target and
    // action take the actions for those events away too (Firefox's
    // toolbar buttons rely on this to swap their action on each update).
    if target == 0 && action == 0 {
        remove_actions(m, obj, 0, None, events)?;
    }
    Ok(())
}

fn send_actions(m: &mut dyn Machine) -> Result<()> {
    let (obj, mut events) = (m.x(0), m.x(2));
    if events & TOUCH_UP_INSIDE != 0 && objc::is_kind_of(obj, "UIButton") {
        events |= PRIMARY_ACTION;
    }
    let actions: Vec<Id> = ACTIONS.with(|a| {
        a.lock()
            .unwrap()
            .get(&obj)
            .map(|l| {
                l.iter()
                    .filter(|&&(_, e)| e & events != 0)
                    .map(|&(x, _)| x)
                    .collect()
            })
            .unwrap_or_default()
    });
    for action in actions {
        objc::retain(action);
        let r = super::button::perform(m, action, obj);
        objc::release(m, action)?;
        r?;
    }
    let list: Vec<(Id, Sel, u64)> =
        TARGETS.with(|t| t.lock().unwrap().get(&obj).cloned().unwrap_or_default());
    for (target, action, e) in list {
        if e & events != 0 && target != 0 {
            let imp = objc::resolve(target, action)?;
            m.call(imp, &[target, action, obj, 0], &[])?;
        }
    }
    Ok(())
}

pub(crate) fn setup() {
    use objc::{add_method as im, define_class};
    let control = define_class("UIControl", Some(view::view_class()), true);
    props::scalars(
        control,
        &[
            ("isEnabled", 1),
            ("isSelected", 0),
            ("isHighlighted", 0),
            ("contentHorizontalAlignment", 0),
            ("contentVerticalAlignment", 0),
        ],
    );
    for (sel, f) in [
        ("addTarget:action:forControlEvents:", add_target as HostFn),
        ("removeTarget:action:forControlEvents:", remove_target),
        ("sendActionsForControlEvents:", send_actions),
        ("addAction:forControlEvents:", add_action),
        ("removeAction:forControlEvents:", |m| {
            let (obj, action, events) = (m.x(0), m.x(2), m.x(3));
            remove_actions(m, obj, action, None, events)
        }),
        ("removeActionForIdentifier:forControlEvents:", |m| {
            let (obj, ident, events) = (m.x(0), m.x(2), m.x(3));
            match crate::foundation::string_value(ident) {
                Some(ident) => remove_actions(m, obj, 0, Some(ident), events),
                None => Ok(()),
            }
        }),
        ("state", |m| {
            let obj = m.x(0);
            let mut s = 0;
            if props::get(obj, "isHighlighted") & 0xff != 0 {
                s |= 1;
            }
            if props::get(obj, "isEnabled") & 0xff == 0 {
                s |= 2;
            }
            if props::get(obj, "isSelected") & 0xff != 0 {
                s |= 4;
            }
            ret(m, s)
        }),
        ("setEnabled:", |m| {
            let v = bool_arg(m, 2) as u64;
            props::set_raw(m.x(0), "isEnabled", v);
            Ok(())
        }),
        ("setSelected:", |m| {
            let v = bool_arg(m, 2) as u64;
            props::set_raw(m.x(0), "isSelected", v);
            Ok(())
        }),
        ("setHighlighted:", |m| {
            let v = bool_arg(m, 2) as u64;
            props::set_raw(m.x(0), "isHighlighted", v);
            Ok(())
        }),
        ("isTracking", |m| ret_bool(m, false)),
        ("isTouchInside", |m| ret_bool(m, false)),
        ("allTargets", |m| {
            let obj = m.x(0);
            let targets: Vec<Id> = TARGETS.with(|t| {
                t.lock()
                    .unwrap()
                    .get(&obj)
                    .map(|l| l.iter().map(|x| x.0).collect())
                    .unwrap_or_default()
            });
            ret(m, crate::foundation::set(&targets))
        }),
    ] {
        im(control, sel, f);
    }

    setup_control_extras(control);

    let switch = define_class("UISwitch", Some(control), true);
    props::scalars(switch, &[("isOn", 0)]);
    props::objects(switch, &["onTintColor", "thumbTintColor", "tintColor"]);
    for (sel, f) in [
        (
            "setOn:",
            (|m: &mut dyn Machine| {
                let v = bool_arg(m, 2) as u64;
                props::set_raw(m.x(0), "isOn", v);
                Ok(())
            }) as HostFn,
        ),
        ("setOn:animated:", |m| {
            let v = bool_arg(m, 2) as u64;
            props::set_raw(m.x(0), "isOn", v);
            Ok(())
        }),
        ("intrinsicContentSize", |m| ret_size(m, SWITCH_SIZE)),
        ("sizeThatFits:", |m| ret_size(m, SWITCH_SIZE)),
        // A switch is always its fixed size: UIKit ignores the size it is
        // made with, so `UISwitch()` is already 63 × 28 (Firefox pads its
        // settings switches by their frame's width).
        ("initWithFrame:", |m| {
            let obj = m.x(0);
            let frame = [m.d(0), m.d(1), SWITCH_SIZE.width, SWITCH_SIZE.height];
            let control = objc::class_named("UIControl").unwrap_or(0);
            let obj = objc::send_super(m, obj, control, "initWithFrame:", &[], &frame)?;
            ret(m, obj)
        }),
    ] {
        im(switch, sel, f);
    }

    // UIRefreshControl: the spinner a scroll view shows while pulled down
    // past its top. Nothing pulls it here, so it only keeps its state and
    // draws nothing until an app begins refreshing.
    let refresh = define_class("UIRefreshControl", Some(control), true);
    props::scalars(refresh, &[("isRefreshing", 0)]);
    props::objects(refresh, &["attributedTitle"]);
    im(refresh, "beginRefreshing", |m| {
        props::set_raw(m.x(0), "isRefreshing", 1);
        Ok(())
    });
    im(refresh, "endRefreshing", |m| {
        props::set_raw(m.x(0), "isRefreshing", 0);
        Ok(())
    });

    // UIPageControl: a dot per page, the current one in its own colour.
    let page = define_class("UIPageControl", Some(control), true);
    props::scalars(
        page,
        &[
            ("numberOfPages", 0),
            ("currentPage", 0),
            ("hidesForSinglePage", 0),
            ("backgroundStyle", 0),
            ("allowsContinuousInteraction", 1),
            ("direction", 0),
        ],
    );
    props::objects(
        page,
        &[
            "pageIndicatorTintColor",
            "currentPageIndicatorTintColor",
            "preferredIndicatorImage",
            "preferredCurrentPageIndicatorImage",
        ],
    );
    for (sel, f) in [
        (
            "sizeForNumberOfPages:",
            (|m: &mut dyn Machine| {
                let n = m.x(2) as i64;
                super::ret_size(m, page_control_size(n))
            }) as HostFn,
        ),
        ("intrinsicContentSize", |m| {
            let n = props::get(m.x(0), "numberOfPages") as i64;
            super::ret_size(m, page_control_size(n))
        }),
        ("sizeThatFits:", |m| {
            let n = props::get(m.x(0), "numberOfPages") as i64;
            super::ret_size(m, page_control_size(n))
        }),
        ("setCurrentPage:", |m| {
            let (obj, p) = (m.x(0), m.x(2));
            props::set_raw(obj, "currentPage", p);
            view::view(obj, |v| v.needs_display = true);
            Ok(())
        }),
        ("setNumberOfPages:", |m| {
            let (obj, n) = (m.x(0), m.x(2));
            props::set_raw(obj, "numberOfPages", n);
            let cur = props::get(obj, "currentPage") as i64;
            if cur >= n as i64 {
                props::set_raw(obj, "currentPage", (n as i64 - 1).max(0) as u64);
            }
            view::view(obj, |v| v.needs_display = true);
            Ok(())
        }),
        ("setHidesForSinglePage:", |m| {
            let (obj, v) = (m.x(0), m.x(2) & 0xff);
            props::set_raw(obj, "hidesForSinglePage", v);
            Ok(())
        }),
    ] {
        im(page, sel, f);
    }

    // UIProgressView: a track with the finished part filled in.
    let progress = define_class("UIProgressView", Some(view::view_class()), true);
    props::scalars(progress, &[("progressViewStyle", 0)]);
    props::floats(progress, &[("progress", 0.0)]);
    props::objects(
        progress,
        &[
            "progressTintColor",
            "trackTintColor",
            "progressImage",
            "trackImage",
            "observedProgress",
        ],
    );
    for (sel, f) in [
        (
            "initWithProgressViewStyle:",
            (|m: &mut dyn Machine| {
                let (obj, style) = (m.x(0), m.x(2));
                let obj = objc::send_f(
                    m,
                    obj,
                    "initWithFrame:",
                    &[],
                    &[0.0, 0.0, 0.0, PROGRESS_HEIGHT],
                )?;
                props::set_raw(obj, "progressViewStyle", style);
                ret(m, obj)
            }) as HostFn,
        ),
        // `progress` is a float: its bits are the low half of s0.
        ("setProgress:", |m| {
            let (obj, v) = (m.x(0), props::float_bits(m.d(0)));
            set_progress(obj, v);
            Ok(())
        }),
        ("setProgress:animated:", |m| {
            let (obj, v) = (m.x(0), props::float_bits(m.d(0)));
            set_progress(obj, v);
            Ok(())
        }),
        ("intrinsicContentSize", |m| {
            // UIViewNoIntrinsicMetric wide.
            ret_size(
                m,
                Size {
                    width: -1.0,
                    height: PROGRESS_HEIGHT,
                },
            )
        }),
        ("sizeThatFits:", |m| {
            let w = m.d(0);
            ret_size(
                m,
                Size {
                    width: w,
                    height: PROGRESS_HEIGHT,
                },
            )
        }),
    ] {
        im(progress, sel, f);
    }

    // UIActivityIndicatorView: its animating state and size. It doesn't
    // draw its spokes yet.
    let spinner = define_class("UIActivityIndicatorView", Some(view::view_class()), true);
    props::scalars(
        spinner,
        &[
            ("isAnimating", 0),
            ("hidesWhenStopped", 1),
            // UIActivityIndicatorViewStyleMedium.
            ("activityIndicatorViewStyle", 100),
        ],
    );
    props::objects(spinner, &["color"]);
    fn spinner_size(obj: Id) -> Size {
        // UIActivityIndicatorViewStyleLarge (101) and the old WhiteLarge (0).
        let d = if matches!(props::get(obj, "activityIndicatorViewStyle"), 0 | 101) {
            37.0
        } else {
            20.0
        };
        Size {
            width: d,
            height: d,
        }
    }
    fn set_animating(m: &mut dyn Machine, obj: Id, on: bool) -> Result<()> {
        props::set_raw(obj, "isAnimating", on as u64);
        if props::get(obj, "hidesWhenStopped") != 0 {
            objc::send(m, obj, "setHidden:", &[!on as u64])?;
        }
        Ok(())
    }
    for (sel, f) in [
        (
            "initWithActivityIndicatorStyle:",
            (|m: &mut dyn Machine| {
                let (obj, style) = (m.x(0), m.x(2));
                let obj = objc::send(m, obj, "init", &[])?;
                props::set_raw(obj, "activityIndicatorViewStyle", style);
                set_animating(m, obj, false)?;
                ret(m, obj)
            }) as HostFn,
        ),
        ("startAnimating", |m| {
            let obj = m.x(0);
            set_animating(m, obj, true)
        }),
        ("stopAnimating", |m| {
            let obj = m.x(0);
            set_animating(m, obj, false)
        }),
        ("setHidesWhenStopped:", |m| {
            let (obj, v) = (m.x(0), bool_arg(m, 2));
            props::set_raw(obj, "hidesWhenStopped", v as u64);
            let animating = props::get(obj, "isAnimating") != 0;
            if v && !animating {
                objc::send(m, obj, "setHidden:", &[1])?;
            }
            Ok(())
        }),
        ("intrinsicContentSize", |m| {
            let s = spinner_size(m.x(0));
            ret_size(m, s)
        }),
        ("sizeThatFits:", |m| {
            let s = spinner_size(m.x(0));
            ret_size(m, s)
        }),
    ] {
        im(spinner, sel, f);
    }
}

/// A progress bar's height in points.
const PROGRESS_HEIGHT: f64 = 4.0;

/// Stores a progress value, clamped to 0...1, as a `float`.
fn set_progress(obj: Id, v: f64) {
    let v = (v as f32).clamp(0.0, 1.0) as f64;
    props::set_raw(obj, "progress", v.to_bits());
}

/// Draws a `UIProgressView`: a rounded track (clear in the bar style) and
/// the finished fraction over it in the progress tint, the system blue by
/// default.
pub(crate) fn progress_ops(
    obj: Id,
    rect: crate::graphics::Rect,
    alpha: f64,
    clip: Option<crate::graphics::Rect>,
    ops: &mut Vec<crate::graphics::DrawOp>,
) {
    use crate::graphics::{rounded_rect, Color, DrawOp, Rect};
    let bar = props::get(obj, "progressViewStyle") == 1;
    let radius = if bar { 0.0 } else { rect.height / 2.0 };
    let track = super::style::color_value(props::get(obj, "trackTintColor")).unwrap_or(if bar {
        Color::rgba(0.0, 0.0, 0.0, 0.0)
    } else {
        Color::rgba(0.471, 0.471, 0.502, 0.2)
    });
    if track.a > 0.0 {
        ops.push(DrawOp::Path {
            path: rounded_rect(rect, [radius; 4]),
            color: track.with_alpha_scaled(alpha),
            stroke: None,
            clip,
        });
    }
    let fraction = props::get_f64(obj, "progress").clamp(0.0, 1.0);
    let fill = super::style::color_value(props::get(obj, "progressTintColor"))
        .unwrap_or(Color::rgba(0.0, 0.478, 1.0, 1.0));
    if fraction > 0.0 {
        let done = Rect::new(rect.x, rect.y, rect.width * fraction, rect.height);
        ops.push(DrawOp::Path {
            path: rounded_rect(done, [radius.min(done.width / 2.0); 4]),
            color: fill.with_alpha_scaled(alpha),
            stroke: None,
            clip,
        });
    }
}

/// Draws a `UISwitch`: a pill-shaped track, `onTintColor` (system green by
/// default) when on and grey when off, and a white pill-shaped thumb at
/// the matching end.
pub(crate) fn switch_ops(
    obj: Id,
    rect: crate::graphics::Rect,
    alpha: f64,
    clip: Option<crate::graphics::Rect>,
    ops: &mut Vec<crate::graphics::DrawOp>,
) {
    use crate::graphics::{rounded_rect, Color, DrawOp, Rect};
    let on = props::get(obj, "isOn") & 0xff != 0;
    let r = Rect::new(rect.x, rect.y, SWITCH_SIZE.width, SWITCH_SIZE.height);
    let track = if on {
        super::style::color_value(props::get(obj, "onTintColor"))
            .unwrap_or(Color::rgba(0.204, 0.780, 0.349, 1.0))
    } else {
        // #787880 at 43%: #C5C5C7 on a white cell, as UIKit's own off
        // track measures in the iOS 27.2 Simulator.
        Color::rgba(0.471, 0.471, 0.502, 0.43)
    };
    let h = r.height / 2.0;
    ops.push(DrawOp::Path {
        path: rounded_rect(r, [h; 4]),
        color: track.with_alpha_scaled(alpha),
        stroke: None,
        clip,
    });
    // The thumb is a 37 × 24pt pill, 2pt inside the track's ends (iOS 26
    // and later, measured in the iOS 27.2 Simulator).
    let (tw, th) = (37.0, r.height - 4.0);
    let x = if on { r.max_x() - 2.0 - tw } else { r.x + 2.0 };
    let thumb = super::style::color_value(props::get(obj, "thumbTintColor"))
        .unwrap_or(Color::rgba(1.0, 1.0, 1.0, 1.0));
    ops.push(DrawOp::Path {
        path: rounded_rect(Rect::new(x, r.y + 2.0, tw, th), [th / 2.0; 4]),
        color: thumb.with_alpha_scaled(alpha),
        stroke: None,
        clip,
    });
}

/// The rest of UIControl: action sending, tracking defaults, context menus
/// and tool tips.
fn setup_control_extras(control: objc::Class) {
    use objc::add_method as im;
    props::scalars(
        control,
        &[
            ("isContextMenuInteractionEnabled", 0),
            ("showsMenuAsPrimaryAction", 0),
        ],
    );
    props::copies(control, &["toolTip"]);
    props::objects(control, &["_contextMenuInteraction"]);
    for (sel, f) in [
        (
            "effectiveContentHorizontalAlignment",
            (|m: &mut dyn Machine| {
                // Leading and trailing are left and right, left to right.
                let v = match props::get(m.x(0), "contentHorizontalAlignment") {
                    4 => 1,
                    5 => 2,
                    v => v,
                };
                ret(m, v)
            }) as HostFn,
        ),
        ("allControlEvents", |m| {
            let obj = m.x(0);
            let t = TARGETS.with(|t| {
                t.lock()
                    .unwrap()
                    .get(&obj)
                    .map_or(0, |l| l.iter().fold(0, |a, x| a | x.2))
            });
            let a = ACTIONS.with(|a| {
                a.lock()
                    .unwrap()
                    .get(&obj)
                    .map_or(0, |l| l.iter().fold(0, |a, x| a | x.1))
            });
            ret(m, t | a)
        }),
        ("actionsForTarget:forControlEvent:", |m| {
            let (obj, target, event) = (m.x(0), m.x(2), m.x(3));
            let names: Vec<String> = TARGETS.with(|t| {
                t.lock()
                    .unwrap()
                    .get(&obj)
                    .map(|l| {
                        l.iter()
                            .filter(|x| x.0 == target && x.2 & event != 0)
                            .map(|x| objc::sel_name(x.1))
                            .collect()
                    })
                    .unwrap_or_default()
            });
            if names.is_empty() {
                return ret(m, 0);
            }
            let strings: Vec<Id> = names.iter().map(|n| crate::foundation::string(n)).collect();
            ret(m, crate::foundation::array(&strings))
        }),
        ("sendAction:to:forEvent:", |m| {
            let (obj, action, target, event) = (m.x(0), m.x(2), m.x(3), m.x(4));
            let app = objc::class_named("UIApplication").unwrap_or(0);
            let app = objc::send(m, app, "sharedApplication", &[])?;
            objc::send(
                m,
                app,
                "sendAction:to:from:forEvent:",
                &[action, target, obj, event],
            )
            .map(drop)
        }),
        ("sendAction:", |m| {
            let (obj, action) = (m.x(0), m.x(2));
            super::button::perform(m, action, obj)
        }),
        ("performPrimaryAction", |m| {
            let obj = m.x(0);
            // UIControlEventPrimaryActionTriggered.
            objc::send(m, obj, "sendActionsForControlEvents:", &[1 << 13]).map(drop)
        }),
        ("beginTrackingWithTouch:withEvent:", |m| ret(m, 1)),
        ("continueTrackingWithTouch:withEvent:", |m| ret(m, 1)),
        ("endTrackingWithTouch:withEvent:", |_| Ok(())),
        ("cancelTrackingWithEvent:", |_| Ok(())),
        ("contextMenuInteraction", |m| {
            let v = props::get(m.x(0), "_contextMenuInteraction");
            ret(m, v)
        }),
        ("setContextMenuInteractionEnabled:", |m| {
            // Enabling gives the control a context menu interaction with
            // itself as the delegate, as UIKit does.
            let (obj, on) = (m.x(0), bool_arg(m, 2));
            props::set_raw(obj, "isContextMenuInteractionEnabled", on as u64);
            let existing = props::get(obj, "_contextMenuInteraction");
            if on && existing == 0 {
                let cls = objc::class_named("UIContextMenuInteraction").unwrap_or(0);
                let i = objc::send(m, cls, "alloc", &[])?;
                let i = objc::send(m, i, "initWithDelegate:", &[obj])?;
                objc::send(m, obj, "addInteraction:", &[i])?;
                props::set_raw(obj, "_contextMenuInteraction", i);
            } else if !on && existing != 0 {
                objc::send(m, obj, "removeInteraction:", &[existing])?;
                props::set_raw(obj, "_contextMenuInteraction", 0);
                objc::release(m, existing)?;
            }
            Ok(())
        }),
        (
            "contextMenuInteraction:configurationForMenuAtLocation:",
            |m| ret(m, 0),
        ),
        (
            "contextMenuInteraction:previewForHighlightingMenuWithConfiguration:",
            |m| ret(m, 0),
        ),
        (
            "contextMenuInteraction:previewForDismissingMenuWithConfiguration:",
            |m| ret(m, 0),
        ),
        (
            "contextMenuInteraction:willDisplayMenuForConfiguration:animator:",
            |_| Ok(()),
        ),
        (
            "contextMenuInteraction:willEndForConfiguration:animator:",
            |_| Ok(()),
        ),
        ("menuAttachmentPointForConfiguration:", |m| {
            let f = view::view(m.x(0), |v| v.frame);
            m.set_d(0, f.width / 2.0);
            m.set_d(1, f.height / 2.0);
            Ok(())
        }),
    ] {
        im(control, sel, f);
    }
}

/// A page dot's diameter and the distance between neighbouring dots'
/// centres, measured from the iOS 27.2 Simulator (VLC's onboarding pages).
const PAGE_DOT: f64 = 8.0;
const PAGE_PITCH: f64 = 17.67;
/// The control's height with its dots in the middle.
const PAGE_CONTROL_HEIGHT: f64 = 26.0;

fn page_control_size(n: i64) -> crate::graphics::Size {
    let n = n.max(0) as f64;
    crate::graphics::Size {
        width: if n > 0.0 {
            (n - 1.0) * PAGE_PITCH + PAGE_DOT + 2.0 * 8.0
        } else {
            0.0
        },
        height: PAGE_CONTROL_HEIGHT,
    }
}

/// Draws a `UIPageControl`: its dots in a row in the middle, the current
/// page's in `currentPageIndicatorTintColor` (default black) and the
/// others in `pageIndicatorTintColor` (default black at 30%).
pub(crate) fn page_control_ops(
    obj: Id,
    rect: crate::graphics::Rect,
    alpha: f64,
    clip: Option<crate::graphics::Rect>,
    ops: &mut Vec<crate::graphics::DrawOp>,
) {
    use crate::graphics::{rounded_rect, Color, DrawOp, Rect};
    let n = props::get(obj, "numberOfPages") as i64;
    if n <= 0 || (n == 1 && props::get(obj, "hidesForSinglePage") & 0xff != 0) {
        return;
    }
    let current = props::get(obj, "currentPage") as i64;
    let color = |key: &str, default: Color| {
        let c = props::get(obj, key);
        if c == 0 {
            default
        } else {
            super::style::color_value(c).unwrap_or(default)
        }
    };
    let on = color(
        "currentPageIndicatorTintColor",
        Color::rgba(0.0, 0.0, 0.0, 1.0),
    );
    let off = color("pageIndicatorTintColor", Color::rgba(0.0, 0.0, 0.0, 0.3));
    let width = (n - 1) as f64 * PAGE_PITCH + PAGE_DOT;
    let x0 = rect.x + (rect.width - width) / 2.0;
    let y = rect.y + (rect.height - PAGE_DOT) / 2.0;
    for i in 0..n {
        let dot = Rect::new(x0 + i as f64 * PAGE_PITCH, y, PAGE_DOT, PAGE_DOT);
        let c = if i == current { on } else { off };
        ops.push(DrawOp::Path {
            path: rounded_rect(dot, [PAGE_DOT / 2.0; 4]),
            color: c.with_alpha_scaled(alpha),
            stroke: None,
            clip,
        });
    }
}
