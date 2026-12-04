//! UIControl's target-action plumbing and UISwitch.

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, ret, ret_bool, ret_size, view};
use crate::foundation::props;
use crate::graphics::Size;
use crate::objc::{self, Id, Sel};

/// A switch's fixed size on iOS.
const SWITCH_SIZE: Size = Size {
    width: 51.0,
    height: 31.0,
};

crate::process_local! {
    /// Target-action pairs by control. Targets are not retained, as on iOS.
    static TARGETS: std::sync::Mutex<std::collections::HashMap<Id, Vec<(Id, Sel, u64)>>> =
        std::sync::Mutex::new(std::collections::HashMap::new());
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
    Ok(())
}

fn send_actions(m: &mut dyn Machine) -> Result<()> {
    let (obj, events) = (m.x(0), m.x(2));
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
    ] {
        im(switch, sel, f);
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

/// Draws a `UISwitch`: a pill-shaped track, `onTintColor` (system green by
/// default) when on and light grey when off, and a white thumb at the
/// matching end.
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
        Color::rgba(0.471, 0.471, 0.502, 0.16)
    };
    let h = r.height / 2.0;
    ops.push(DrawOp::Path {
        path: rounded_rect(r, [h; 4]),
        color: track.with_alpha_scaled(alpha),
        stroke: None,
        clip,
    });
    let d = r.height - 4.0;
    let x = if on { r.max_x() - 2.0 - d } else { r.x + 2.0 };
    let thumb = super::style::color_value(props::get(obj, "thumbTintColor"))
        .unwrap_or(Color::rgba(1.0, 1.0, 1.0, 1.0));
    ops.push(DrawOp::Path {
        path: rounded_rect(Rect::new(x, r.y + 2.0, d, d), [d / 2.0; 4]),
        color: thumb.with_alpha_scaled(alpha),
        stroke: None,
        clip,
    });
}
