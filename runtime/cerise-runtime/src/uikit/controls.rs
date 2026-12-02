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
}
