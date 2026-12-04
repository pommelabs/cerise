//! Auto Layout's interface: layout anchors, constraints and layout guides.
//!
//! Constraints are made and stored, and can be activated, but are not
//! solved: views keep the frames their code and autoresizing give them.
//!
//! Names follow Apple's documentation for `NSLayoutAnchor`,
//! `NSLayoutConstraint` and `UILayoutGuide`.

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, ret, ret_bool};
use crate::foundation::{collections, props};
use crate::objc::{self, Class, Id};

fn nothing(_: &mut dyn Machine) -> Result<()> {
    Ok(())
}

fn class(name: &str, superclass: Option<Class>) -> Class {
    objc::class_named(name).unwrap_or_else(|| objc::define_class(name, superclass, false))
}

/// The anchors of views and layout guides: getter, anchor class.
const ANCHORS: [(&str, &str); 12] = [
    ("leadingAnchor", "NSLayoutXAxisAnchor"),
    ("trailingAnchor", "NSLayoutXAxisAnchor"),
    ("leftAnchor", "NSLayoutXAxisAnchor"),
    ("rightAnchor", "NSLayoutXAxisAnchor"),
    ("centerXAnchor", "NSLayoutXAxisAnchor"),
    ("topAnchor", "NSLayoutYAxisAnchor"),
    ("bottomAnchor", "NSLayoutYAxisAnchor"),
    ("centerYAnchor", "NSLayoutYAxisAnchor"),
    ("firstBaselineAnchor", "NSLayoutYAxisAnchor"),
    ("lastBaselineAnchor", "NSLayoutYAxisAnchor"),
    ("widthAnchor", "NSLayoutDimension"),
    ("heightAnchor", "NSLayoutDimension"),
];

/// An anchor getter: one anchor object per item and attribute, made on
/// first use.
fn anchor(m: &mut dyn Machine) -> Result<()> {
    let (obj, sel) = (m.x(0), m.x(1));
    let name = objc::sel_name(sel);
    let key = format!("_{name}");
    let mut a = props::get(obj, &key);
    if a == 0 {
        let cls_name = ANCHORS
            .iter()
            .find(|(n, _)| *n == name)
            .map_or("NSLayoutAnchor", |(_, c)| c);
        let cls = objc::class_named(cls_name).unwrap_or(0);
        a = objc::send(m, cls, "new", &[])?;
        // Weak, like UIKit's.
        props::set_raw(a, "item", obj);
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
    let cls = objc::class_named("NSLayoutConstraint").unwrap_or(0);
    let c = objc::send(m, cls, "new", &[])?;
    props::set_raw(c, "firstItem", props::get(obj, "item"));
    props::set_raw(c, "firstAnchor", obj);
    if !to_constant {
        props::set_raw(c, "secondItem", props::get(other, "item"));
        props::set_raw(c, "secondAnchor", other);
    }
    if name.ends_with("constant:") || to_constant {
        // The constant is the last floating-point argument.
        let d = if name.contains("multiplier:constant:") {
            m.d(1)
        } else {
            m.d(0)
        };
        props::set_raw(c, "constant", d.to_bits());
    }
    ret(m, objc::autorelease(c))
}

fn set_active(m: &mut dyn Machine, items: &[Id], active: bool) {
    let _ = m;
    for &c in items {
        props::set_raw(c, "isActive", active as u64);
    }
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
        props::set_raw(m.x(0), "isActive", bool_arg(m, 2) as u64);
        Ok(())
    });
    cm(constraint, "activateConstraints:", |m| {
        let items = collections::items(m.x(2));
        set_active(m, &items, true);
        Ok(())
    });
    cm(constraint, "deactivateConstraints:", |m| {
        let items = collections::items(m.x(2));
        set_active(m, &items, false);
        Ok(())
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

    let view_cls = super::view::view_class();
    for cls in [view_cls, guide] {
        for (name, _) in ANCHORS {
            im(cls, name, anchor);
        }
    }
    for name in [
        "safeAreaLayoutGuide",
        "layoutMarginsGuide",
        "readableContentGuide",
        "keyboardLayoutGuide",
    ] {
        im(view_cls, name, |m| {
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
        });
    }
    for (sel, f) in [
        ("addConstraint:", nothing as HostFn),
        ("addConstraints:", nothing),
        ("removeConstraint:", nothing),
        ("removeConstraints:", nothing),
        ("addLayoutGuide:", |m| {
            let (obj, g) = (m.x(0), m.x(2));
            props::set_raw(g, "owningView", obj);
            Ok(())
        }),
        ("removeLayoutGuide:", nothing),
        ("constraints", |m| ret(m, collections::array(&[]))),
        ("layoutGuides", |m| ret(m, collections::array(&[]))),
        ("setNeedsUpdateConstraints", nothing),
        ("updateConstraintsIfNeeded", nothing),
        ("updateConstraints", nothing),
        ("needsUpdateConstraints", |m| ret_bool(m, false)),
        ("setContentHuggingPriority:forAxis:", nothing),
        ("setContentCompressionResistancePriority:forAxis:", nothing),
        ("contentHuggingPriorityForAxis:", |m| {
            // UILayoutPriorityDefaultLow.
            m.set_d(0, 250.0);
            Ok(())
        }),
        ("contentCompressionResistancePriorityForAxis:", |m| {
            // UILayoutPriorityDefaultHigh.
            m.set_d(0, 750.0);
            Ok(())
        }),
    ] {
        im(view_cls, sel, f);
    }
}
