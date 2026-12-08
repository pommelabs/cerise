//! Auto Layout's interface: layout anchors, constraints and layout guides.
//!
//! Active constraints are solved by the engine in [`super::autolayout`]
//! when views lay out.
//!
//! Names follow Apple's documentation for `NSLayoutAnchor`,
//! `NSLayoutConstraint` and `UILayoutGuide`.

use cerise_abi::{HostFn, Machine, Result};

use super::{autolayout, view};
use super::{bool_arg, ret, ret_bool};
use crate::foundation::{collections, props};
use crate::objc::{self, Class, Id};

fn nothing(_: &mut dyn Machine) -> Result<()> {
    Ok(())
}

fn class(name: &str, superclass: Option<Class>) -> Class {
    objc::class_named(name).unwrap_or_else(|| objc::define_class(name, superclass, false))
}

/// The anchors of views and layout guides: getter, anchor class, and the
/// `NSLayoutAttribute` it stands for.
const ANCHORS: [(&str, &str, u64); 12] = [
    ("leadingAnchor", "NSLayoutXAxisAnchor", 5),
    ("trailingAnchor", "NSLayoutXAxisAnchor", 6),
    ("leftAnchor", "NSLayoutXAxisAnchor", 1),
    ("rightAnchor", "NSLayoutXAxisAnchor", 2),
    ("centerXAnchor", "NSLayoutXAxisAnchor", 9),
    ("topAnchor", "NSLayoutYAxisAnchor", 3),
    ("bottomAnchor", "NSLayoutYAxisAnchor", 4),
    ("centerYAnchor", "NSLayoutYAxisAnchor", 10),
    ("firstBaselineAnchor", "NSLayoutYAxisAnchor", 12),
    ("lastBaselineAnchor", "NSLayoutYAxisAnchor", 11),
    ("widthAnchor", "NSLayoutDimension", 7),
    ("heightAnchor", "NSLayoutDimension", 8),
];

/// The standard spacing between sibling views, in points.
const SYSTEM_SPACING: f64 = 8.0;

/// An anchor getter: one anchor object per item and attribute, made on
/// first use.
fn anchor(m: &mut dyn Machine) -> Result<()> {
    let (obj, sel) = (m.x(0), m.x(1));
    let name = objc::sel_name(sel);
    let key = format!("_{name}");
    let mut a = props::get(obj, &key);
    if a == 0 {
        let (cls_name, attr) = ANCHORS
            .iter()
            .find(|(n, ..)| *n == name)
            .map_or(("NSLayoutAnchor", 0), |&(_, c, a)| (c, a));
        let cls = objc::class_named(cls_name).unwrap_or(0);
        a = objc::send(m, cls, "new", &[])?;
        // Weak, like UIKit's.
        props::set_raw(a, "item", obj);
        props::set_raw(a, "_attribute", attr);
        props::set_object(m, obj, &key, a)?;
        objc::release(m, a)?;
    }
    ret(m, a)
}

/// Every `constraint...` method of an anchor: a new, inactive constraint
/// between the two anchors' items.
fn anchor_constraint(m: &mut dyn Machine) -> Result<()> {
    let (obj, sel, other) = (m.x(0), m.x(1), m.x(2));
    let name = objc::sel_name(sel);
    let to_constant = name.contains("ToConstant:");
    let relation: i64 = if name.starts_with("constraintGreaterThanOrEqual") {
        1
    } else if name.starts_with("constraintLessThanOrEqual") {
        -1
    } else {
        0
    };
    // The floating-point arguments, in order: multiplier, then constant.
    let (multiplier, constant) = if to_constant {
        (1.0, m.d(0))
    } else if name.contains("SystemSpacing") {
        (1.0, SYSTEM_SPACING * m.d(0))
    } else if name.contains("multiplier:constant:") {
        (m.d(0), m.d(1))
    } else if name.contains("multiplier:") {
        (m.d(0), 0.0)
    } else if name.contains("constant:") {
        (1.0, m.d(0))
    } else {
        (1.0, 0.0)
    };
    let cls = objc::class_named("NSLayoutConstraint").unwrap_or(0);
    let c = objc::send(m, cls, "new", &[])?;
    props::set_raw(c, "firstItem", props::get(obj, "item"));
    props::set_raw(c, "firstAnchor", obj);
    props::set_raw(c, "firstAttribute", props::get(obj, "_attribute"));
    if !to_constant && other != 0 {
        props::set_raw(c, "secondItem", props::get(other, "item"));
        props::set_raw(c, "secondAnchor", other);
        props::set_raw(c, "secondAttribute", props::get(other, "_attribute"));
    }
    props::set_raw(c, "relation", relation as u64);
    props::set_raw(c, "multiplier", multiplier.to_bits());
    props::set_raw(c, "constant", constant.to_bits());
    ret(m, objc::autorelease(c))
}

fn set_active(m: &mut dyn Machine, items: &[Id], active: bool) -> Result<()> {
    for &c in items {
        if active {
            autolayout::activate(c);
        } else {
            autolayout::deactivate(m, c)?;
        }
    }
    Ok(())
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im};
    let nsobject = objc::class_named("NSObject");
    let base = class("NSLayoutAnchor", nsobject);
    for name in [
        "NSLayoutXAxisAnchor",
        "NSLayoutYAxisAnchor",
        "NSLayoutDimension",
    ] {
        class(name, Some(base));
    }
    // Weak, like UIKit's.
    props::scalars(base, &[("item", 0)]);
    for rel in ["Equal", "GreaterThanOrEqual", "LessThanOrEqual"] {
        for tail in [
            "ToAnchor:",
            "ToAnchor:constant:",
            "ToAnchor:multiplier:",
            "ToAnchor:multiplier:constant:",
            "ToConstant:",
            "ToSystemSpacingAfterAnchor:multiplier:",
            "ToSystemSpacingBelowAnchor:multiplier:",
        ] {
            im(base, &format!("constraint{rel}{tail}"), anchor_constraint);
        }
    }

    let constraint = class("NSLayoutConstraint", nsobject);
    props::scalars(
        constraint,
        &[
            ("isActive", 0),
            ("firstItem", 0),
            ("secondItem", 0),
            ("firstAnchor", 0),
            ("secondAnchor", 0),
            ("firstAttribute", 0),
            ("secondAttribute", 0),
            ("relation", 0),
            ("shouldBeArchived", 0),
        ],
    );
    props::doubles(constraint, &[("constant", 0.0), ("multiplier", 1.0)]);
    // UILayoutPriorityRequired.
    props::floats(constraint, &[("priority", 1000.0)]);
    props::copies(constraint, &["identifier"]);
    im(constraint, "setActive:", |m| {
        let (c, on) = (m.x(0), bool_arg(m, 2));
        set_active(m, &[c], on)
    });
    im(constraint, "isActive", |m| {
        let c = m.x(0);
        ret_bool(m, autolayout::is_active(c))
    });
    im(constraint, "setConstant:", |m| {
        props::set_raw(m.x(0), "constant", m.d(0).to_bits());
        autolayout::invalidate();
        Ok(())
    });
    im(constraint, "setPriority:", |m| {
        props::set_raw(m.x(0), "priority", props::float_bits(m.d(0)).to_bits());
        autolayout::invalidate();
        Ok(())
    });
    cm(constraint, "activateConstraints:", |m| {
        let items = collections::items(m.x(2));
        set_active(m, &items, true)
    });
    cm(constraint, "deactivateConstraints:", |m| {
        let items = collections::items(m.x(2));
        set_active(m, &items, false)
    });
    cm(
        constraint,
        "constraintWithItem:attribute:relatedBy:toItem:attribute:multiplier:constant:",
        |m| {
            let (cls, a, attr, rel, b, battr) = (m.x(0), m.x(2), m.x(3), m.x(4), m.x(5), m.x(6));
            let (mult, k) = (m.d(0), m.d(1));
            let c = objc::send(m, cls, "new", &[])?;
            for (key, v) in [
                ("firstItem", a),
                ("firstAttribute", attr),
                ("relation", rel),
                ("secondItem", b),
                ("secondAttribute", battr),
                ("multiplier", mult.to_bits()),
                ("constant", k.to_bits()),
            ] {
                props::set_raw(c, key, v);
            }
            ret(m, objc::autorelease(c))
        },
    );
    cm(
        constraint,
        "constraintsWithVisualFormat:options:metrics:views:",
        |m| ret(m, collections::array(&[])),
    );

    let guide = class("UILayoutGuide", nsobject);
    props::copies(guide, &["identifier"]);
    // Weak, like UIKit's.
    props::scalars(guide, &[("owningView", 0)]);

    // The guide's rectangle in its view's bounds: what the last layout
    // pass solved for it, or for a view's own guides before any pass, its
    // bounds less the insets the guide stands for.
    im(guide, "layoutFrame", |m| {
        let g = m.x(0);
        if props::get(g, "_lfSet") != 0 {
            let r = ["_lfX", "_lfY", "_lfW", "_lfH"].map(|k| props::get_f64(g, k));
            return super::ret_rect(m, crate::graphics::Rect::new(r[0], r[1], r[2], r[3]));
        }
        let owning = props::get(g, "owningView");
        if owning == 0 {
            return super::ret_rect(m, crate::graphics::Rect::new(0.0, 0.0, 0.0, 0.0));
        }
        let (origin, size) = super::view::view(owning, |d| (d.bounds_origin, d.frame));
        let sel = if props::get(owning, "_safeAreaLayoutGuide") == g {
            Some("safeAreaInsets")
        } else if props::get(owning, "_layoutMarginsGuide") == g
            || props::get(owning, "_readableContentGuide") == g
        {
            Some("layoutMargins")
        } else {
            None
        };
        let [t, l, b, r] = match sel {
            Some(sel) => {
                objc::send(m, owning, sel, &[])?;
                [m.d(0), m.d(1), m.d(2), m.d(3)]
            }
            None => [0.0; 4],
        };
        super::ret_rect(
            m,
            crate::graphics::Rect::new(
                origin.x + l,
                origin.y + t,
                (size.width - l - r).max(0.0),
                (size.height - t - b).max(0.0),
            ),
        )
    });

    let view_cls = super::view::view_class();
    for cls in [view_cls, guide] {
        for (name, ..) in ANCHORS {
            im(cls, name, anchor);
        }
    }
    for name in [
        "safeAreaLayoutGuide",
        "layoutMarginsGuide",
        "readableContentGuide",
        "keyboardLayoutGuide",
    ] {
        im(view_cls, name, owned_guide);
    }
    setup_margins(view_cls);
    for (sel, f) in [
        (
            "addConstraint:",
            (|m: &mut dyn Machine| {
                autolayout::activate(m.x(2));
                Ok(())
            }) as HostFn,
        ),
        ("addConstraints:", |m| {
            let items = collections::items(m.x(2));
            set_active(m, &items, true)
        }),
        ("removeConstraint:", |m| {
            let c = m.x(2);
            autolayout::deactivate(m, c)
        }),
        ("removeConstraints:", |m| {
            let items = collections::items(m.x(2));
            set_active(m, &items, false)
        }),
        ("addLayoutGuide:", |m| {
            let (obj, g) = (m.x(0), m.x(2));
            props::set_raw(g, "owningView", obj);
            let list = props::get(obj, "_guides");
            let mut items = collections::items(list);
            if !items.contains(&g) {
                items.push(g);
                let arr = collections::array(&items);
                props::set_object(m, obj, "_guides", arr)?;
            }
            Ok(())
        }),
        ("removeLayoutGuide:", |m| {
            let (obj, g) = (m.x(0), m.x(2));
            let items: Vec<Id> = collections::items(props::get(obj, "_guides"))
                .into_iter()
                .filter(|&x| x != g)
                .collect();
            props::set_raw(g, "owningView", 0);
            let arr = collections::array(&items);
            props::set_object(m, obj, "_guides", arr)
        }),
        ("constraints", |m| {
            let v = autolayout::constraints_of(m.x(0));
            ret(m, collections::array(&v))
        }),
        ("layoutGuides", |m| {
            let items = collections::items(props::get(m.x(0), "_guides"));
            ret(m, collections::array(&items))
        }),
        ("setNeedsUpdateConstraints", |m| {
            props::set_raw(m.x(0), "_needsUpdateConstraints", 1);
            autolayout::invalidate();
            Ok(())
        }),
        ("updateConstraintsIfNeeded", |m| {
            let obj = m.x(0);
            autolayout::update(m, obj, false)
        }),
        ("updateConstraints", nothing),
        ("needsUpdateConstraints", |m| {
            let needed = props::get(m.x(0), "_needsUpdateConstraints") != 0;
            ret_bool(m, needed)
        }),
        ("setContentHuggingPriority:forAxis:", |m| {
            set_priority(m, "_hug");
            Ok(())
        }),
        ("setContentCompressionResistancePriority:forAxis:", |m| {
            set_priority(m, "_resist");
            Ok(())
        }),
        ("contentHuggingPriorityForAxis:", |m| {
            get_priority(m, "_hug", 250.0)
        }),
        ("contentCompressionResistancePriorityForAxis:", |m| {
            get_priority(m, "_resist", 750.0)
        }),
        ("systemLayoutSizeFittingSize:", |m| {
            let (obj, target) = (m.x(0), super::size_arg(m, 0));
            let p = autolayout::FITTING_PRIORITY;
            let s = autolayout::fitting_size(m, obj, target, [p, p])?;
            super::ret_size(m, s)
        }),
        (
            "systemLayoutSizeFittingSize:withHorizontalFittingPriority:verticalFittingPriority:",
            |m| {
                let (obj, target) = (m.x(0), super::size_arg(m, 0));
                let p = [props::float_bits(m.d(2)), props::float_bits(m.d(3))];
                let s = autolayout::fitting_size(m, obj, target, p)?;
                super::ret_size(m, s)
            },
        ),
        ("invalidateIntrinsicContentSize", |m| {
            autolayout::invalidate();
            view::view(m.x(0), |v| v.needs_layout = true);
            Ok(())
        }),
    ] {
        im(view_cls, sel, f);
    }
    props::scalars(view_cls, &[("_needsUpdateConstraints", 0)]);
    props::objects(
        view_cls,
        &[
            "_guides",
            "_safeAreaLayoutGuide",
            "_layoutMarginsGuide",
            "_readableContentGuide",
            "_keyboardLayoutGuide",
        ],
    );
}

/// A scroll view's content and frame layout guides.
pub(crate) fn setup_scroll_guides() {
    let Some(cls) = objc::class_named("UIScrollView") else {
        return;
    };
    for sel in ["contentLayoutGuide", "frameLayoutGuide"] {
        objc::add_method(cls, sel, owned_guide);
    }
    props::objects(cls, &["_contentLayoutGuide", "_frameLayoutGuide"]);
}

/// The priority setters' arguments: a `float` priority in `s0` and the
/// axis in `x2`.
fn set_priority(m: &mut dyn Machine, key: &str) {
    let (obj, axis) = (m.x(0), m.x(2).min(1));
    let p = props::float_bits(m.d(0));
    props::set_raw(obj, &format!("{key}{axis}"), p.to_bits());
    autolayout::invalidate();
}

fn get_priority(m: &mut dyn Machine, key: &str, default: f64) -> Result<()> {
    let (obj, axis) = (m.x(0), m.x(2).min(1));
    let p = match props::get(obj, &format!("{key}{axis}")) {
        0 => default,
        bits => f64::from_bits(bits),
    };
    m.set_d(0, props::as_float_reg(p));
    Ok(())
}

/// A layout guide a view owns, made on first use: its getter's name with
/// an underscore is where it is kept, which the engine reads to tell the
/// guides apart.
fn owned_guide(m: &mut dyn Machine) -> Result<()> {
    let (obj, sel) = (m.x(0), m.x(1));
    let key = format!("_{}", objc::sel_name(sel));
    let mut g = props::get(obj, &key);
    if g == 0 {
        let cls = objc::class_named("UILayoutGuide").unwrap_or(0);
        g = objc::send(m, cls, "new", &[])?;
        props::set_raw(g, "owningView", obj);
        props::set_object(m, obj, &key, g)?;
        objc::release(m, g)?;
    }
    ret(m, g)
}

/// UIView's default layout margins: 8 points on every side.
const DEFAULT_MARGIN: f64 = 8.0;
const MARGIN_KEYS: [&str; 4] = ["top", "left", "bottom", "right"];

fn set_d4(m: &mut dyn Machine, v: [f64; 4]) -> Result<()> {
    for (i, x) in v.into_iter().enumerate() {
        m.set_d(i, x);
    }
    Ok(())
}

/// The margins a view's code set (or the defaults).
fn own_margins(obj: Id) -> [f64; 4] {
    MARGIN_KEYS.map(|k| {
        let bits = props::get(obj, &format!("_margin.{k}"));
        if bits == 0 {
            DEFAULT_MARGIN
        } else {
            f64::from_bits(bits)
        }
    })
}

/// The margins in effect: the view's own, plus its safe area unless it
/// opts out with `insetsLayoutMarginsFromSafeArea`.
fn layout_margins(m: &mut dyn Machine, obj: Id) -> Result<[f64; 4]> {
    let mut v = own_margins(obj);
    if props::get(obj, "insetsLayoutMarginsFromSafeArea") & 0xff != 0 {
        objc::send(m, obj, "safeAreaInsets", &[])?;
        for (i, x) in v.iter_mut().enumerate() {
            *x += m.d(i);
        }
    }
    Ok(v)
}

/// The insets of a layout region (see `UIViewLayoutRegion` in app.rs).
fn region_insets(m: &mut dyn Machine, obj: Id, region: Id) -> Result<[f64; 4]> {
    if props::get(region, "_kind") == 0 {
        objc::send(m, obj, "safeAreaInsets", &[])?;
        Ok([m.d(0), m.d(1), m.d(2), m.d(3)])
    } else {
        layout_margins(m, obj)
    }
}

fn setup_margins(view_cls: Class) {
    use objc::add_method as im;
    props::scalars(
        view_cls,
        &[
            ("insetsLayoutMarginsFromSafeArea", 1),
            ("preservesSuperviewLayoutMargins", 0),
        ],
    );
    for (sel, f) in [
        (
            "layoutMargins",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                let v = layout_margins(m, obj)?;
                set_d4(m, v)
            }) as HostFn,
        ),
        ("directionalLayoutMargins", |m| {
            // Left to right: leading is left.
            let obj = m.x(0);
            let v = layout_margins(m, obj)?;
            set_d4(m, v)
        }),
        ("setLayoutMargins:", |m| {
            let obj = m.x(0);
            for (i, k) in MARGIN_KEYS.iter().enumerate() {
                // Zero is kept as -0.0, so that it differs from "unset".
                let v = if m.d(i) == 0.0 { -0.0f64 } else { m.d(i) };
                props::set_raw(obj, &format!("_margin.{k}"), v.to_bits());
            }
            objc::send(m, obj, "layoutMarginsDidChange", &[])?;
            objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
        }),
        ("setDirectionalLayoutMargins:", |m| {
            let obj = m.x(0);
            let d = [m.d(0), m.d(1), m.d(2), m.d(3)];
            objc::send_f(m, obj, "setLayoutMargins:", &[], &d).map(drop)
        }),
        ("layoutMarginsDidChange", nothing),
        ("systemMinimumLayoutMargins", |m| {
            set_d4(m, [0.0, 16.0, 0.0, 16.0])
        }),
        ("layoutGuideForLayoutRegion:", |m| {
            let (obj, region) = (m.x(0), m.x(2));
            let getter = match props::get(region, "_kind") {
                1 => "layoutMarginsGuide",
                2 => "readableContentGuide",
                _ => "safeAreaLayoutGuide",
            };
            let g = objc::send(m, obj, getter, &[])?;
            ret(m, g)
        }),
        ("edgeInsetsForLayoutRegion:", |m| {
            let (obj, region) = (m.x(0), m.x(2));
            let v = region_insets(m, obj, region)?;
            set_d4(m, v)
        }),
        ("directionalEdgeInsetsForLayoutRegion:", |m| {
            let (obj, region) = (m.x(0), m.x(2));
            let v = region_insets(m, obj, region)?;
            set_d4(m, v)
        }),
    ] {
        im(view_cls, sel, f);
    }
}
