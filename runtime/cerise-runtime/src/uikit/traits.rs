//! UITraitCollection: the environment views and controllers see (light
//! appearance, compact width and regular height on a phone in portrait,
//! the screen's scale, the default text size).

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use crate::foundation::props;
use crate::objc::{self, Class, Id};
use crate::{env, foundation};

crate::process_local! {
    static CLASS: crate::process::Cell<Class> = const { crate::process::Cell::new(0) };
    static CURRENT: std::sync::Mutex<Id> = std::sync::Mutex::new(0);
}

const SCALARS: &[(&str, u64)] = &[
    // UIUserInterfaceStyleLight.
    ("userInterfaceStyle", 1),
    // UIUserInterfaceSizeClassCompact / Regular.
    ("horizontalSizeClass", 1),
    ("verticalSizeClass", 2),
    // UIUserInterfaceIdiomPhone.
    ("userInterfaceIdiom", 0),
    ("layoutDirection", 0),
    ("accessibilityContrast", 0),
    ("legibilityWeight", 0),
    ("userInterfaceLevel", 0),
    // UIDisplayGamutP3.
    ("displayGamut", 1),
    // UIForceTouchCapabilityUnavailable.
    ("forceTouchCapability", 1),
    ("activeAppearance", 1),
    ("imageDynamicRange", 0),
    ("toolbarItemPresentationSize", 0),
];

fn class() -> Class {
    CLASS.with(|c| c.get())
}

/// A new trait collection with the device's traits (retained).
fn new_default() -> Id {
    let obj = objc::create_instance(class());
    props::set_raw(obj, "displayScale", env::device().scale.to_bits());
    props::set_raw(
        obj,
        "preferredContentSizeCategory",
        foundation::static_string("UICTContentSizeCategoryL"),
    );
    obj
}

/// The traits views, controllers and screens report.
pub fn default_collection() -> Id {
    crate::process_local! {
        static DEFAULT: std::sync::Mutex<Id> = std::sync::Mutex::new(0);
    }
    DEFAULT.with(|d| {
        let mut d = d.lock().unwrap();
        if *d == 0 {
            *d = objc::make_immortal(new_default());
        }
        *d
    })
}

/// A copy of `base` (or the defaults) with one trait changed.
fn with_trait(m: &mut dyn Machine, base: Id, name: &str, value: u64) -> Result<Id> {
    let obj = objc::create_instance(class());
    props::copy_all(
        if base == 0 {
            default_collection()
        } else {
            base
        },
        obj,
    );
    if name == "preferredContentSizeCategory" {
        props::set_object(m, obj, name, value)?;
    } else {
        props::set_raw(obj, name, value);
    }
    Ok(objc::autorelease(obj))
}

/// The trait values of `obj` that are set, by name.
fn values(obj: Id) -> Vec<(&'static str, u64)> {
    let mut v: Vec<(&'static str, u64)> = SCALARS
        .iter()
        .map(|&(n, _)| (n, props::get(obj, n)))
        .collect();
    v.push(("displayScale", props::get(obj, "displayScale")));
    v
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("UITraitCollection", Some(foundation::nsobject()), false);
    CLASS.with(|c| c.set(cls));
    props::scalars(cls, SCALARS);
    props::doubles(cls, &[("displayScale", 0.0)]);
    props::objects(cls, &["preferredContentSizeCategory"]);

    for (sel, f) in [
        (
            "currentTraitCollection",
            (|m: &mut dyn Machine| {
                let c = CURRENT.with(|c| *c.lock().unwrap());
                ret(m, if c == 0 { default_collection() } else { c })
            }) as HostFn,
        ),
        ("setCurrentTraitCollection:", |m| {
            let new = objc::retain(m.x(2));
            let old = CURRENT.with(|c| std::mem::replace(&mut *c.lock().unwrap(), new));
            objc::release(m, old)
        }),
        ("traitCollectionWithUserInterfaceStyle:", |m| {
            let v = m.x(2);
            let t = with_trait(m, 0, "userInterfaceStyle", v)?;
            ret(m, t)
        }),
        ("traitCollectionWithHorizontalSizeClass:", |m| {
            let v = m.x(2);
            let t = with_trait(m, 0, "horizontalSizeClass", v)?;
            ret(m, t)
        }),
        ("traitCollectionWithVerticalSizeClass:", |m| {
            let v = m.x(2);
            let t = with_trait(m, 0, "verticalSizeClass", v)?;
            ret(m, t)
        }),
        ("traitCollectionWithUserInterfaceIdiom:", |m| {
            let v = m.x(2);
            let t = with_trait(m, 0, "userInterfaceIdiom", v)?;
            ret(m, t)
        }),
        ("traitCollectionWithLayoutDirection:", |m| {
            let v = m.x(2);
            let t = with_trait(m, 0, "layoutDirection", v)?;
            ret(m, t)
        }),
        ("traitCollectionWithDisplayScale:", |m| {
            let v = m.d(0).to_bits();
            let t = with_trait(m, 0, "displayScale", v)?;
            ret(m, t)
        }),
        ("traitCollectionWithPreferredContentSizeCategory:", |m| {
            let v = m.x(2);
            let t = with_trait(m, 0, "preferredContentSizeCategory", v)?;
            ret(m, t)
        }),
        ("traitCollectionWithTraitsFromCollections:", |m| {
            // Later collections win; with only whole collections to merge,
            // the last one carries every trait.
            let list = foundation::items(m.x(2));
            let last = list.last().copied().unwrap_or(0);
            let obj = objc::create_instance(class());
            props::copy_all(
                if last == 0 {
                    default_collection()
                } else {
                    last
                },
                obj,
            );
            ret(m, objc::autorelease(obj))
        }),
    ] {
        cm(cls, sel, f);
    }
    for (sel, f) in [
        (
            "performAsCurrentTraitCollection:",
            (|m: &mut dyn Machine| {
                let (obj, block) = (m.x(0), m.x(2));
                let old = CURRENT.with(|c| std::mem::replace(&mut *c.lock().unwrap(), obj));
                let r = crate::blocks::invoke(m, block, &[]);
                CURRENT.with(|c| *c.lock().unwrap() = old);
                r
            }) as HostFn,
        ),
        (
            "hasDifferentColorAppearanceComparedToTraitCollection:",
            |m| {
                let (a, b) = (m.x(0), m.x(2));
                let differ = b == 0
                    || [
                        "userInterfaceStyle",
                        "accessibilityContrast",
                        "userInterfaceLevel",
                        "displayGamut",
                    ]
                    .iter()
                    .any(|n| props::get(a, n) != props::get(b, n));
                ret(m, differ as u64)
            },
        ),
        ("containsTraitsInCollection:", |m| {
            let (a, b) = (m.x(0), m.x(2));
            ret(m, (b == 0 || values(a) == values(b)) as u64)
        }),
        ("isEqual:", |m| {
            let (a, b) = (m.x(0), m.x(2));
            let eq = a == b || (b != 0 && objc::isa(b) == class() && values(a) == values(b));
            ret(m, eq as u64)
        }),
        ("hash", |m| {
            let h = values(m.x(0))
                .iter()
                .fold(17u64, |h, &(_, v)| h.wrapping_mul(31).wrapping_add(v));
            ret(m, h)
        }),
        ("copyWithZone:", |m| {
            let obj = objc::retain(m.x(0));
            ret(m, obj)
        }),
    ] {
        im(cls, sel, f);
    }

    // Everything that has traits reports the device's.
    for name in [
        "UIView",
        "UIViewController",
        "UIScreen",
        "UIWindowScene",
        "UIPresentationController",
    ] {
        if let Some(c) = objc::class_named(name) {
            im(c, "traitCollection", |m| ret(m, default_collection()));
        }
    }
    // Kept, but the trait collection stays the device's (light) for now:
    // React Native sets it for `Appearance.setColorScheme`.
    for name in ["UIView", "UIViewController"] {
        if let Some(c) = objc::class_named(name) {
            props::scalars(c, &[("overrideUserInterfaceStyle", 0)]);
        }
    }
}
