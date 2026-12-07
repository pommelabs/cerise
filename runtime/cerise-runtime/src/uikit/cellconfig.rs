//! Cell configuration state (iOS 14 and later): `UIViewConfigurationState`,
//! `UICellConfigurationState`, and on table and collection view cells
//! `configurationState`, `configurationUpdateHandler`,
//! `setNeedsUpdateConfiguration` and `updateConfigurationUsingState:`.
//!
//! A cell updates its configuration before it first lays out and again
//! after it asks to (`setNeedsUpdateConfiguration`) or its selected or
//! highlighted state changes, as Apple's documentation describes: its
//! `updateConfigurationUsingState:` gets its current state, and calls the
//! update handler with the cell and that state.
//!
//! Sources: Apple's public UICellConfigurationState and UITableViewCell
//! documentation (developer.apple.com/documentation/uikit/uicellconfigurationstate,
//! .../uitableviewcell/configurationupdatehandler-1y2fm).

use cerise_abi::{HostFn, Machine, Result};

use super::{ret, view};
use crate::foundation::props;
use crate::objc::{self, Id};

/// The state's flags, each also a cell property of the same meaning.
const FLAGS: &[&str] = &[
    "isSelected",
    "isHighlighted",
    "isDisabled",
    "isFocused",
    "isPinned",
    "isEditing",
    "isExpanded",
    "isSwiped",
    "isReordering",
];

/// The cell needs its configuration updated before it next lays out.
pub(crate) fn mark(obj: Id) {
    props::set_raw(obj, "_needsUpdateConfiguration", 1);
    view::view(obj, |d| d.needs_layout = true);
}

/// Updates `obj`'s configuration if it asked to: called as a view is
/// about to lay out.
pub(crate) fn update_if_needed(m: &mut dyn Machine, obj: Id) -> Result<()> {
    if props::get(obj, "_needsUpdateConfiguration") == 0 {
        return Ok(());
    }
    props::set_raw(obj, "_needsUpdateConfiguration", 0);
    let state = objc::send(m, obj, "configurationState", &[])?;
    objc::send(m, obj, "updateConfigurationUsingState:", &[state]).map(drop)
}

/// A new (autoreleased) state for `cell`.
fn state_of(m: &mut dyn Machine, cell: Id) -> Result<Id> {
    let cls = objc::class_named("UICellConfigurationState").unwrap_or(0);
    let s = objc::send(m, cls, "new", &[])?;
    for &flag in FLAGS {
        let on = match flag {
            // Cells here always take touches.
            "isDisabled" => 0,
            _ => props::get(cell, flag) & 0xff,
        };
        props::set_raw(s, flag, on);
    }
    let traits = objc::send(m, cell, "traitCollection", &[])?;
    props::set_object(m, s, "traitCollection", traits)?;
    Ok(objc::autorelease(s))
}

pub(crate) fn setup() {
    use objc::{add_method as im, define_class};
    let nsobject = objc::class_named("NSObject").expect("NSObject first");
    let base = objc::class_named("UIViewConfigurationState")
        .unwrap_or_else(|| define_class("UIViewConfigurationState", Some(nsobject), true));
    let cell_state = objc::class_named("UICellConfigurationState")
        .unwrap_or_else(|| define_class("UICellConfigurationState", Some(base), true));
    let flags: Vec<(&str, u64)> = FLAGS.iter().map(|&f| (f, 0)).collect();
    props::scalars(base, &flags);
    props::scalars(cell_state, &[("cellDragState", 0), ("cellDropState", 0)]);
    props::objects(base, &["traitCollection", "_custom"]);
    for (sel, f) in [
        (
            "initWithTraitCollection:",
            (|m: &mut dyn Machine| {
                let (obj, traits) = (m.x(0), m.x(2));
                let obj = objc::send(m, obj, "init", &[])?;
                props::set_object(m, obj, "traitCollection", traits)?;
                ret(m, obj)
            }) as HostFn,
        ),
        ("customStateForKey:", |m| {
            let (obj, key) = (m.x(0), m.x(2));
            let d = props::get(obj, "_custom");
            let v = if d == 0 {
                0
            } else {
                objc::send(m, d, "objectForKey:", &[key])?
            };
            ret(m, v)
        }),
        ("objectForKeyedSubscript:", |m| {
            let (obj, key) = (m.x(0), m.x(2));
            let v = objc::send(m, obj, "customStateForKey:", &[key])?;
            ret(m, v)
        }),
        ("setCustomState:forKey:", |m| {
            let (obj, value, key) = (m.x(0), m.x(2), m.x(3));
            let mut d = props::get(obj, "_custom");
            if d == 0 {
                let cls = objc::class_named("NSMutableDictionary").unwrap_or(0);
                d = objc::send(m, cls, "new", &[])?;
                props::set_object(m, obj, "_custom", d)?;
                objc::release(m, d)?;
            }
            if value == 0 {
                objc::send(m, d, "removeObjectForKey:", &[key]).map(drop)
            } else {
                objc::send(m, d, "setObject:forKey:", &[value, key]).map(drop)
            }
        }),
        ("setObject:forKeyedSubscript:", |m| {
            let (obj, value, key) = (m.x(0), m.x(2), m.x(3));
            objc::send(m, obj, "setCustomState:forKey:", &[value, key]).map(drop)
        }),
        ("copyWithZone:", |m| {
            let obj = m.x(0);
            let cls = objc::isa(obj);
            let c = objc::send(m, cls, "new", &[])?;
            for &flag in FLAGS {
                props::set_raw(c, flag, props::get(obj, flag));
            }
            for key in ["cellDragState", "cellDropState"] {
                props::set_raw(c, key, props::get(obj, key));
            }
            props::set_object(m, c, "traitCollection", props::get(obj, "traitCollection"))?;
            let custom = props::get(obj, "_custom");
            if custom != 0 {
                let copy = objc::send(m, custom, "mutableCopy", &[])?;
                props::set_object(m, c, "_custom", copy)?;
                objc::release(m, copy)?;
            }
            ret(m, c)
        }),
    ] {
        im(base, sel, f);
    }

    for name in ["UITableViewCell", "UICollectionViewCell"] {
        let Some(cell) = objc::class_named(name) else {
            continue;
        };
        props::copies(cell, &["configurationUpdateHandler"]);
        for (sel, f) in [
            (
                "configurationState",
                (|m: &mut dyn Machine| {
                    let obj = m.x(0);
                    let s = state_of(m, obj)?;
                    ret(m, s)
                }) as HostFn,
            ),
            ("setConfigurationUpdateHandler:", |m| {
                let (obj, block) = (m.x(0), m.x(2));
                let copy = if block == 0 {
                    0
                } else {
                    objc::send(m, block, "copy", &[])?
                };
                props::set_object(m, obj, "configurationUpdateHandler", copy)?;
                if copy != 0 {
                    objc::release(m, copy)?;
                }
                mark(obj);
                Ok(())
            }),
            ("setNeedsUpdateConfiguration", |m| {
                mark(m.x(0));
                Ok(())
            }),
            // The background a cell of its kind has by default: a plain
            // table's (and a collection view's) list cell, or a grouped
            // table's.
            ("defaultBackgroundConfiguration", |m| {
                let obj = m.x(0);
                let grouped =
                    objc::is_kind_of(obj, "UITableViewCell") && props::get(obj, "_tableStyle") != 0;
                let cls = objc::class_named("UIBackgroundConfiguration").unwrap_or(0);
                let sel = if grouped {
                    "listGroupedCellConfiguration"
                } else {
                    "listPlainCellConfiguration"
                };
                let c = objc::send(m, cls, sel, &[])?;
                ret(m, c)
            }),
            // A background configuration shows as the cell's background
            // colour, resolved for its tint.
            ("setBackgroundConfiguration:", |m| {
                let (obj, config) = (m.x(0), m.x(2));
                let copy = if config == 0 {
                    0
                } else {
                    objc::send(m, config, "copy", &[])?
                };
                props::set_object(m, obj, "backgroundConfiguration", copy)?;
                if copy != 0 {
                    objc::release(m, copy)?;
                    let tint = objc::send(m, obj, "tintColor", &[])?;
                    let color =
                        objc::send(m, copy, "resolvedBackgroundColorForTintColor:", &[tint])?;
                    objc::send(m, obj, "setBackgroundColor:", &[color])?;
                }
                Ok(())
            }),
            ("updateConfigurationUsingState:", |m| {
                let (obj, state) = (m.x(0), m.x(2));
                let handler = props::get(obj, "configurationUpdateHandler");
                if handler != 0 {
                    crate::blocks::invoke(m, handler, &[obj, state])?;
                }
                Ok(())
            }),
        ] {
            im(cell, sel, f);
        }
    }
}
