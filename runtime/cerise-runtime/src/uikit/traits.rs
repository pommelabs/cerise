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
    // UIVerticalBarEdgeUnspecified: a compact window has no vertical bar.
    ("verticalBarEdge", 0),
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

/// The device's traits in the dark appearance, which views and
/// controllers under `overrideUserInterfaceStyle` dark report.
fn dark_collection() -> Id {
    crate::process_local! {
        static DARK: std::sync::Mutex<Id> = std::sync::Mutex::new(0);
    }
    DARK.with(|d| {
        let mut d = d.lock().unwrap();
        if *d == 0 {
            let obj = new_default();
            props::set_raw(obj, "userInterfaceStyle", 2);
            *d = objc::make_immortal(obj);
        }
        *d
    })
}

/// UIUserInterfaceStyleDark.
pub(crate) const DARK: u64 = 2;

/// The interface style (1 light, 2 dark) `view` draws in: the nearest
/// `overrideUserInterfaceStyle` on it, on the controller it is the view
/// of, or on one of its superviews; else the device's (light). A
/// controller's override reaches its children's views this way too, as
/// they are inside its view.
pub(crate) fn interface_style(view: Id) -> u64 {
    let mut v = view;
    for _ in 0..512 {
        if v == 0 || !objc::is_kind_of(v, "UIView") {
            break;
        }
        let own = props::get(v, "overrideUserInterfaceStyle");
        if own != 0 {
            return own;
        }
        let (c, sup) = super::view::view(v, |d| (d.view_controller, d.superview));
        if c != 0 {
            let o = props::get(c, "overrideUserInterfaceStyle");
            if o != 0 {
                return o;
            }
        }
        v = sup;
    }
    1
}

/// The interface style a view controller sees: its own override, else
/// its view's, else its parent's.
pub(crate) fn controller_style(vc: Id) -> u64 {
    let mut c = vc;
    for _ in 0..64 {
        if c == 0 {
            break;
        }
        let own = props::get(c, "overrideUserInterfaceStyle");
        if own != 0 {
            return own;
        }
        let (view, parent) = super::view::vc(c, |d| (d.view, d.parent));
        if view != 0 {
            return interface_style(view);
        }
        c = parent;
    }
    1
}

fn collection_for(style: u64) -> Id {
    if style == DARK {
        dark_collection()
    } else {
        default_collection()
    }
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

/// The system trait definitions (`UITrait`s in Objective-C), each with its
/// readable name and whether it changes how dynamic colours resolve.
const DEFINITIONS: &[(&str, &str, bool)] = &[
    ("UITraitUserInterfaceIdiom", "User Interface Idiom", false),
    ("UITraitUserInterfaceStyle", "User Interface Style", true),
    ("UITraitLayoutDirection", "Layout Direction", false),
    ("UITraitDisplayScale", "Display Scale", false),
    ("UITraitHorizontalSizeClass", "Horizontal Size Class", false),
    ("UITraitVerticalSizeClass", "Vertical Size Class", false),
    (
        "UITraitPreferredContentSizeCategory",
        "Preferred Content Size Category",
        false,
    ),
    ("UITraitLegibilityWeight", "Legibility Weight", false),
    (
        "UITraitAccessibilityContrast",
        "Accessibility Contrast",
        true,
    ),
    ("UITraitUserInterfaceLevel", "User Interface Level", true),
    ("UITraitActiveAppearance", "Active Appearance", true),
    ("UITraitDisplayGamut", "Display Gamut", true),
    (
        "UITraitTabAccessoryEnvironment",
        "Tab Accessory Environment",
        false,
    ),
    ("UITraitVerticalBarEdge", "Vertical Bar Edge", false),
];

/// Whether `cls` is one of the system trait definitions, which adopt
/// `UITraitDefinition`. Swift checks this when it bridges an `NSArray` of
/// traits to `[UITrait]`.
pub(crate) fn is_definition(cls: Class) -> bool {
    let name = objc::class_name(cls);
    DEFINITIONS.iter().any(|&(n, _, _)| n == name)
}

fn definition_of(cls: Class) -> Option<(&'static str, &'static str, bool)> {
    let name = objc::class_name(cls);
    DEFINITIONS.iter().copied().find(|&(n, _, _)| n == name)
}

fn setup_definitions() {
    use objc::{add_class_method as cm, define_class};
    for &(name, _, _) in DEFINITIONS {
        let cls = define_class(name, Some(foundation::nsobject()), false);
        cm(cls, "identifier", |m| {
            let id = definition_of(m.x(0)).map_or("", |d| d.0);
            ret(m, foundation::static_string(id))
        });
        cm(cls, "name", |m| {
            let name = definition_of(m.x(0)).map_or("", |d| d.1);
            ret(m, foundation::static_string(name))
        });
        cm(cls, "affectsColorAppearance", |m| {
            let v = definition_of(m.x(0)).is_some_and(|d| d.2);
            ret(m, v as u64)
        });
    }
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("UITraitCollection", Some(foundation::nsobject()), false);
    CLASS.with(|c| c.set(cls));
    setup_definitions();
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
        ("systemTraitsAffectingVerticalBarEdge", |m| {
            // The bar's edge follows the window's width and reading direction.
            let traits: Vec<Id> = ["UITraitHorizontalSizeClass", "UITraitLayoutDirection"]
                .into_iter()
                .filter_map(objc::class_named)
                .collect();
            ret(m, foundation::array(&traits))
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

    // Views and controllers report the device's traits in the interface
    // style they are overridden to; everything else reports the device's.
    if let Some(c) = objc::class_named("UIView") {
        im(c, "traitCollection", |m| {
            let t = collection_for(interface_style(m.x(0)));
            ret(m, t)
        });
    }
    if let Some(c) = objc::class_named("UIViewController") {
        im(c, "traitCollection", |m| {
            let t = collection_for(controller_style(m.x(0)));
            ret(m, t)
        });
    }
    for name in ["UIScreen", "UIWindowScene", "UIPresentationController"] {
        if let Some(c) = objc::class_named(name) {
            im(c, "traitCollection", |m| ret(m, default_collection()));
        }
    }
    setup_registrations();
    // The text size range a view allows. The device's size (Large) is
    // inside every limit an app can set, so the limits are kept and change
    // nothing.
    if let Some(c) = objc::class_named("UIView") {
        props::copies(
            c,
            &["minimumContentSizeCategory", "maximumContentSizeCategory"],
        );
        objc::add_method(c, "appliedContentSizeCategoryLimitsDescription", |m| {
            ret(m, foundation::static_string(""))
        });
    }
    // A view or controller set to dark reports dark traits, and glass,
    // materials and the status bar draw dark under it. React Native sets
    // it for `Appearance.setColorScheme`.
    for name in ["UIView", "UIViewController"] {
        if let Some(c) = objc::class_named(name) {
            props::scalars(c, &[("overrideUserInterfaceStyle", 0)]);
        }
    }
}

/// `registerForTraitChanges:…` on views, view controllers and window scenes
/// (UITraitChangeObservable). A registration keeps its traits and its
/// handler, or its target and action, until it is unregistered or its owner
/// goes away. The device's traits are fixed for the life of the app, so no
/// registered trait ever changes and the handlers are never called.
/// UIContentSizeCategoryAdjusting on the text views, once they exist, and
/// UITextDraggable/UITextDroppable: cerise has no drag and drop, so text
/// views have no drag or drop interaction and are never dragging.
pub(crate) fn setup_text_adjusting() {
    for name in ["UITextField", "UITextView"] {
        if let Some(c) = objc::class_named(name) {
            props::objects(c, &["textDragDelegate", "textDropDelegate"]);
            props::scalars(c, &[("textDragOptions", 0)]);
            for sel in [
                "textDragInteraction",
                "textDropInteraction",
                "isTextDragActive",
                "isTextDropActive",
            ] {
                objc::add_method(c, sel, |m| ret(m, 0));
            }
        }
    }
    // UIContentSizeCategoryAdjusting. The text size category is fixed for
    // the run, so there is never a change to adjust to; the setting is kept.
    for name in ["UILabel", "UITextField", "UITextView"] {
        if let Some(c) = objc::class_named(name) {
            props::scalars(c, &[("adjustsFontForContentSizeCategory", 0)]);
        }
    }
    // UIAccessibilityContentSizeCategoryImageAdjusting: likewise, images
    // never need to grow for an accessibility text size during a run.
    for name in ["UIButton", "UIImageView", "NSTextAttachment"] {
        if let Some(c) = objc::class_named(name) {
            props::scalars(
                c,
                &[("adjustsImageSizeForAccessibilityContentSizeCategory", 0)],
            );
        }
    }
}

fn setup_registrations() {
    use objc::{add_method as im, define_class};
    let token = define_class(
        "_UITraitChangeRegistration",
        Some(foundation::nsobject()),
        false,
    );
    props::objects(token, &["traits", "handler"]);
    // The target is held weakly, as UIKit does.
    props::scalars(token, &[("target", 0), ("action", 0)]);
    REGISTRATION.with(|c| c.set(token));

    for name in ["UIView", "UIViewController", "UIWindowScene"] {
        let Some(c) = objc::class_named(name) else {
            continue;
        };
        props::objects(c, &["_traitRegistrations"]);
        im(c, "registerForTraitChanges:withHandler:", |m| {
            let (owner, traits, handler) = (m.x(0), m.x(2), m.x(3));
            let block = objc::send(m, handler, "copy", &[])?;
            register(m, owner, traits, block, 0, 0)
        });
        im(c, "registerForTraitChanges:withTarget:action:", |m| {
            let (owner, traits, target, action) = (m.x(0), m.x(2), m.x(3), m.x(4));
            register(m, owner, traits, 0, target, action)
        });
        im(c, "registerForTraitChanges:withAction:", |m| {
            // The action is sent to the owner itself.
            let (owner, traits, action) = (m.x(0), m.x(2), m.x(3));
            register(m, owner, traits, 0, owner, action)
        });
        im(c, "unregisterForTraitChanges:", |m| {
            let (owner, token) = (m.x(0), m.x(2));
            let list = props::get(owner, "_traitRegistrations");
            if list != 0 {
                objc::send(m, list, "removeObjectIdenticalTo:", &[token])?;
            }
            Ok(())
        });
    }
}

crate::process_local! {
    static REGISTRATION: crate::process::Cell<Class> = const { crate::process::Cell::new(0) };
}

/// Makes a registration for `owner`, keeps it in the owner's list and
/// returns it. `handler` is an owned (copied) block or 0.
fn register(
    m: &mut dyn Machine,
    owner: Id,
    traits: Id,
    handler: Id,
    target: Id,
    action: u64,
) -> Result<()> {
    let token = objc::create_instance(REGISTRATION.with(|c| c.get()));
    let traits = objc::send(m, traits, "copy", &[])?;
    props::set_raw(token, "traits", traits);
    props::set_raw(token, "handler", handler);
    props::set_raw(token, "target", target);
    props::set_raw(token, "action", action);
    let mut list = props::get(owner, "_traitRegistrations");
    if list == 0 {
        let cls = objc::class_named("NSMutableArray").unwrap_or(0);
        list = objc::send(m, cls, "new", &[])?;
        props::set_raw(owner, "_traitRegistrations", list);
    }
    objc::send(m, list, "addObject:", &[token])?;
    objc::release(m, token)?;
    ret(m, token)
}

/// The text size categories, smallest first.
const SIZE_CATEGORIES: [&str; 12] = [
    "UICTContentSizeCategoryXS",
    "UICTContentSizeCategoryS",
    "UICTContentSizeCategoryM",
    "UICTContentSizeCategoryL",
    "UICTContentSizeCategoryXL",
    "UICTContentSizeCategoryXXL",
    "UICTContentSizeCategoryXXXL",
    "UICTContentSizeCategoryAccessibilityM",
    "UICTContentSizeCategoryAccessibilityL",
    "UICTContentSizeCategoryAccessibilityXL",
    "UICTContentSizeCategoryAccessibilityXXL",
    "UICTContentSizeCategoryAccessibilityXXXL",
];

/// A category's place in `SIZE_CATEGORIES`; unknown and unspecified
/// categories come before the smallest.
fn size_rank(category: Id) -> Option<usize> {
    let name = foundation::string_value(category)?;
    SIZE_CATEGORIES.iter().position(|&c| c == name)
}

/// `UIContentSizeCategoryIsAccessibilityCategory` and
/// `UIContentSizeCategoryCompareToCategory` (an NSComparisonResult).
pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_UIContentSizeCategoryIsAccessibilityCategory", |m| {
            let accessible = size_rank(m.x(0)).is_some_and(|r| r >= 7);
            ret(m, accessible as u64)
        }),
        ("_UIContentSizeCategoryCompareToCategory", |m| {
            let (a, b) = (size_rank(m.x(0)), size_rank(m.x(1)));
            let r: i64 = match a.cmp(&b) {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            };
            ret(m, r as u64)
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accessibility_sizes_come_after_the_standard_ones() {
        let rank = |n: &str| SIZE_CATEGORIES.iter().position(|&c| c == n);
        assert!(rank("UICTContentSizeCategoryL") < rank("UICTContentSizeCategoryAccessibilityM"));
        assert_eq!(rank("UICTContentSizeCategoryAccessibilityM"), Some(7));
        assert!(None < Some(0));
    }
}
