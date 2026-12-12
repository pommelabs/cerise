//! Interactions (`UIInteraction`): objects a view carries that add a
//! behaviour, such as a context menu, drag and drop or pointer effects.
//!
//! A view keeps the interactions added to it and tells each when it moves
//! onto or off the view. The behaviours themselves need a long press,
//! a drag session, a pointer or a find bar, none of which cerise has yet,
//! so the interactions are kept and stay idle: menus never open, drags
//! never start and the find navigator is never visible.

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, ret, ret_point};
use crate::foundation::{self, collections, props};
use crate::graphics::Point;
use crate::objc::{self, Class, Id};

/// The interaction classes and the initialiser that takes their delegate.
const CLASSES: &[(&str, &str)] = &[
    ("UIContextMenuInteraction", "initWithDelegate:"),
    ("UIDragInteraction", "initWithDelegate:"),
    ("UIDropInteraction", "initWithDelegate:"),
    ("UILargeContentViewerInteraction", "initWithDelegate:"),
    ("UIPointerInteraction", "initWithDelegate:"),
    ("UIPencilInteraction", "initWithDelegate:"),
    ("UIFindInteraction", "initWithSessionDelegate:"),
    ("UIToolTipInteraction", "initWithDefaultToolTip:"),
];

const INSET_KEYS: [&str; 4] = ["top", "left", "bottom", "right"];

fn add(m: &mut dyn Machine, view: Id, interaction: Id) -> Result<()> {
    if interaction == 0 {
        return Ok(());
    }
    let mut list = props::get(view, "_interactions");
    if list == 0 {
        let cls = objc::class_named("NSMutableArray").unwrap_or(0);
        list = objc::send(m, cls, "new", &[])?;
        props::set_raw(view, "_interactions", list);
    }
    if collections::items(list).contains(&interaction) {
        return Ok(());
    }
    objc::send(m, interaction, "willMoveToView:", &[view])?;
    objc::send(m, list, "addObject:", &[interaction])?;
    objc::send(m, interaction, "didMoveToView:", &[view]).map(drop)
}

fn remove(m: &mut dyn Machine, view: Id, interaction: Id) -> Result<()> {
    let list = props::get(view, "_interactions");
    if list == 0 || !collections::items(list).contains(&interaction) {
        return Ok(());
    }
    objc::retain(interaction);
    objc::send(m, interaction, "willMoveToView:", &[0])?;
    objc::send(m, list, "removeObjectIdenticalTo:", &[interaction])?;
    objc::send(m, interaction, "didMoveToView:", &[0])?;
    objc::release(m, interaction)
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let view = super::view::view_class();
    props::objects(view, &["_interactions"]);
    for (sel, f) in [
        (
            "addInteraction:",
            (|m: &mut dyn Machine| {
                let (v, i) = (m.x(0), m.x(2));
                add(m, v, i)
            }) as HostFn,
        ),
        ("removeInteraction:", |m| {
            let (v, i) = (m.x(0), m.x(2));
            remove(m, v, i)
        }),
        ("interactions", |m| {
            let items = collections::items(props::get(m.x(0), "_interactions"));
            ret(m, foundation::array(&items))
        }),
        ("setInteractions:", |m| {
            let (v, new) = (m.x(0), m.x(2));
            for i in collections::items(props::get(v, "_interactions")) {
                remove(m, v, i)?;
            }
            for i in collections::items(new) {
                add(m, v, i)?;
            }
            Ok(())
        }),
    ] {
        im(view, sel, f);
    }

    // A view's mask view. It is kept for the app; cerise draws the view
    // unmasked.
    props::objects(view, &["maskView"]);

    // UILargeContentViewerItem: what the large content viewer would show
    // for the view. Kept for the app; the viewer never opens.
    props::scalars(
        view,
        &[
            ("showsLargeContentViewer", 0),
            ("scalesLargeContentImage", 0),
        ],
    );
    props::copies(view, &["largeContentTitle"]);
    props::objects(view, &["largeContentImage"]);
    for (sel, f) in [
        (
            "largeContentImageInsets",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                for (i, k) in INSET_KEYS.iter().enumerate() {
                    m.set_d(i, props::get_f64(obj, &format!("_largeContentInsets.{k}")));
                }
                Ok(())
            }) as HostFn,
        ),
        ("setLargeContentImageInsets:", |m| {
            let obj = m.x(0);
            for (i, k) in INSET_KEYS.iter().enumerate() {
                props::set_raw(obj, &format!("_largeContentInsets.{k}"), m.d(i).to_bits());
            }
            Ok(())
        }),
    ] {
        im(view, sel, f);
    }

    let nsobject = foundation::nsobject();
    for &(name, init) in CLASSES {
        let cls: Class = define_class(name, Some(nsobject), false);
        // The view and the delegate are weak.
        props::scalars(cls, &[("view", 0), ("delegate", 0), ("isEnabled", 1)]);
        im(cls, init, |m| {
            let (obj, arg) = (m.x(0), m.x(2));
            if objc::is_kind_of(obj, "UIToolTipInteraction") {
                let tip = if arg == 0 {
                    0
                } else {
                    objc::send(m, arg, "copy", &[])?
                };
                props::set_raw(obj, "defaultToolTip", tip);
            } else {
                props::set_raw(obj, "delegate", arg);
            }
            ret(m, obj)
        });
        im(cls, "willMoveToView:", |_| Ok(()));
        im(cls, "didMoveToView:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            props::set_raw(obj, "view", v);
            Ok(())
        });
        im(cls, "setEnabled:", |m| {
            let obj = m.x(0);
            props::set_raw(obj, "isEnabled", bool_arg(m, 2) as u64);
            Ok(())
        });
    }

    if let Some(menu) = objc::class_named("UIContextMenuInteraction") {
        // UIContextMenuInteractionAppearanceRich.
        im(menu, "menuAppearance", |m| ret(m, 1));
        im(menu, "locationInView:", |m| {
            ret_point(m, Point { x: 0.0, y: 0.0 })
        });
        im(menu, "updateVisibleMenuWithBlock:", |_| Ok(()));
        im(menu, "dismissMenu", |_| Ok(()));
    }
    if let Some(drag) = objc::class_named("UIDragInteraction") {
        props::scalars(drag, &[("allowsSimultaneousRecognitionDuringLift", 0)]);
        // Drags are off by default on iPhone.
        props::scalars(drag, &[("isEnabled", 0)]);
        cm(drag, "isEnabledByDefault", |m| ret(m, 0));
    }
    if let Some(drop) = objc::class_named("UIDropInteraction") {
        props::scalars(drop, &[("allowsSimultaneousDropSessions", 0)]);
    }
    if let Some(viewer) = objc::class_named("UILargeContentViewerInteraction") {
        im(viewer, "init", |m| {
            let obj = m.x(0);
            ret(m, obj)
        });
        im(viewer, "gestureRecognizerForExclusionRelationship", |m| {
            ret(m, 0)
        });
        // Only on when an accessibility text size is chosen.
        cm(viewer, "isEnabled", |m| ret(m, 0));
    }
    if let Some(pointer) = objc::class_named("UIPointerInteraction") {
        im(pointer, "invalidate", |_| Ok(()));
    }
    // What a pointer delegate answers with. No pointer ever asks, so the
    // region and style are only kept.
    let region = define_class("UIPointerRegion", Some(nsobject), false);
    props::copies(region, &["identifier"]);
    props::doubles(
        region,
        &[("_x", 0.0), ("_y", 0.0), ("_w", 0.0), ("_h", 0.0)],
    );
    cm(region, "regionWithRect:identifier:", |m| {
        let (cls, id) = (m.x(0), m.x(2));
        let r = [m.d(0), m.d(1), m.d(2), m.d(3)];
        let obj = objc::send(m, cls, "new", &[])?;
        for (k, v) in ["_x", "_y", "_w", "_h"].into_iter().zip(r) {
            props::set_raw(obj, k, v.to_bits());
        }
        objc::send(m, obj, "setIdentifier:", &[id])?;
        ret(m, objc::autorelease(obj))
    });
    im(region, "rect", |m| {
        let obj = m.x(0);
        for (i, k) in ["_x", "_y", "_w", "_h"].into_iter().enumerate() {
            m.set_d(i, props::get_f64(obj, k));
        }
        Ok(())
    });
    let style = define_class("UIPointerStyle", Some(nsobject), false);
    props::scalars(style, &[("_hidden", 0)]);
    cm(style, "hiddenPointerStyle", |m| {
        let cls = m.x(0);
        let obj = objc::send(m, cls, "new", &[])?;
        props::set_raw(obj, "_hidden", 1);
        ret(m, objc::autorelease(obj))
    });
    cm(style, "systemPointerStyle", |m| {
        let cls = m.x(0);
        let obj = objc::send(m, cls, "new", &[])?;
        ret(m, objc::autorelease(obj))
    });

    if let Some(pencil) = objc::class_named("UIPencilInteraction") {
        // Made with `init` and a delegate set later, too.
        im(pencil, "init", |m| {
            let obj = m.x(0);
            ret(m, obj)
        });
        // There is no pencil to tap or squeeze; the user's choice is to
        // ignore it, and drawing with a finger is allowed.
        cm(pencil, "preferredTapAction", |m| ret(m, 0));
        cm(pencil, "preferredSqueezeAction", |m| ret(m, 0));
        cm(pencil, "prefersPencilOnlyDrawing", |m| ret(m, 0));
        cm(pencil, "prefersHoverToolPreview", |m| ret(m, 0));
    }
    if let Some(find) = objc::class_named("UIFindInteraction") {
        props::copies(find, &["searchText", "replacementText"]);
        for sel in ["isFindNavigatorVisible", "activeFindSession"] {
            im(find, sel, |m| ret(m, 0));
        }
        for sel in [
            "presentFindNavigatorShowingReplace:",
            "dismissFindNavigator",
            "findNext",
            "findPrevious",
            "updateResultCount",
        ] {
            im(find, sel, |_| Ok(()));
        }
    }
    if let Some(tip) = objc::class_named("UIToolTipInteraction") {
        props::copies(tip, &["defaultToolTip"]);
        // Its delegate is settable.
        im(tip, "init", |m| {
            let obj = m.x(0);
            ret(m, obj)
        });
    }
}
