//! Bar appearances: `UIBarAppearance`, `UINavigationBarAppearance` and the
//! bar button item appearances they hold. They are stored only; bars don't
//! draw them yet.
//!
//! Properties follow Apple's documentation for these classes.

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use crate::foundation::props;
use crate::objc::{self, Class};

fn nothing(_: &mut dyn Machine) -> Result<()> {
    Ok(())
}

fn class(name: &str, superclass: &str) -> Class {
    objc::class_named(name)
        .unwrap_or_else(|| objc::define_class(name, objc::class_named(superclass), false))
}

/// `copyWithZone:`: a new appearance of the same class with the same
/// values. Nested appearances are shared.
fn copy(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let c = objc::send(m, objc::isa(obj), "alloc", &[])?;
    let c = objc::send(m, c, "init", &[])?;
    props::copy_all(obj, c);
    ret(m, c)
}

/// A getter that makes the nested appearance on first use: a state
/// appearance in a button appearance, a button appearance in a bar's.
fn lazy(cls: Class, names: &[&str]) {
    props::objects(cls, names);
    for n in names {
        objc::add_method(cls, n, |m| {
            let (obj, sel) = (m.x(0), m.x(1));
            let key = objc::sel_name(sel);
            let mut v = props::get(obj, &key);
            if v == 0 {
                let nested = if objc::is_kind_of(obj, "UIBarButtonItemAppearance") {
                    "UIBarButtonItemStateAppearance"
                } else {
                    "UIBarButtonItemAppearance"
                };
                let c = objc::class_named(nested).unwrap_or(0);
                v = objc::send(m, c, "new", &[])?;
                props::set_object(m, obj, &key, v)?;
                objc::release(m, v)?;
            }
            ret(m, v)
        });
    }
}

/// A `UIOffset` property, stored as two doubles.
fn offset(cls: Class, name: &'static str) {
    props::doubles(cls, &[(name, 0.0)]);
    objc::add_method(cls, name, |m| {
        let (obj, sel) = (m.x(0), m.x(1));
        let key = objc::sel_name(sel);
        let h = props::get_f64(obj, &format!("_{key}H"));
        let v = props::get_f64(obj, &format!("_{key}V"));
        m.set_d(0, h);
        m.set_d(1, v);
        Ok(())
    });
    let setter = format!("set{}{}:", name[..1].to_uppercase(), &name[1..]);
    objc::add_method(cls, &setter, |m| {
        let (obj, sel) = (m.x(0), m.x(1));
        let s = objc::sel_name(sel);
        let base = &s[3..s.len() - 1];
        let key = format!("{}{}", base[..1].to_lowercase(), &base[1..]);
        props::set_raw(obj, &format!("_{key}H"), m.d(0).to_bits());
        props::set_raw(obj, &format!("_{key}V"), m.d(1).to_bits());
        Ok(())
    });
}

pub(crate) fn setup() {
    use objc::add_method as im;
    let state = class("UIBarButtonItemStateAppearance", "NSObject");
    props::copies(state, &["titleTextAttributes"]);
    props::objects(state, &["backgroundImage"]);
    offset(state, "titlePositionAdjustment");
    offset(state, "backgroundImagePositionAdjustment");

    let item = class("UIBarButtonItemAppearance", "NSObject");
    lazy(item, &["normal", "disabled", "highlighted", "focused"]);
    for (sel, f) in [
        (
            "initWithStyle:",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                let obj = objc::send(m, obj, "init", &[])?;
                ret(m, obj)
            }) as HostFn,
        ),
        ("configureWithDefaultForStyle:", nothing),
        ("copyWithZone:", copy),
    ] {
        im(item, sel, f);
    }

    let bar = class("UIBarAppearance", "NSObject");
    props::objects(
        bar,
        &[
            "backgroundEffect",
            "backgroundColor",
            "backgroundImage",
            "shadowColor",
            "shadowImage",
        ],
    );
    props::scalars(
        bar,
        &[
            ("backgroundImageContentMode", 0),
            ("idiom", 0),
            ("overrideUserInterfaceStyle", 0),
        ],
    );
    for (sel, f) in [
        (
            "initWithIdiom:",
            (|m: &mut dyn Machine| {
                let (obj, idiom) = (m.x(0), m.x(2));
                let obj = objc::send(m, obj, "init", &[])?;
                props::set_raw(obj, "idiom", idiom);
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithBarAppearance:", |m| {
            let (obj, from) = (m.x(0), m.x(2));
            let obj = objc::send(m, obj, "init", &[])?;
            if from != 0 {
                props::copy_all(from, obj);
            }
            ret(m, obj)
        }),
        ("configureWithDefaultBackground", nothing),
        ("configureWithOpaqueBackground", nothing),
        ("configureWithTransparentBackground", |m| {
            let obj = m.x(0);
            props::set_object(m, obj, "backgroundColor", 0)?;
            props::set_object(m, obj, "shadowColor", 0)?;
            props::set_object(m, obj, "backgroundEffect", 0)
        }),
        ("copyWithZone:", copy),
    ] {
        im(bar, sel, f);
    }

    let nav = class("UINavigationBarAppearance", "UIBarAppearance");
    props::copies(
        nav,
        &[
            "titleTextAttributes",
            "largeTitleTextAttributes",
            "subtitleTextAttributes",
            "largeSubtitleTextAttributes",
        ],
    );
    props::objects(
        nav,
        &["backIndicatorImage", "backIndicatorTransitionMaskImage"],
    );
    offset(nav, "titlePositionAdjustment");
    lazy(
        nav,
        &[
            "buttonAppearance",
            "backButtonAppearance",
            "doneButtonAppearance",
            "prominentButtonAppearance",
        ],
    );
    im(nav, "setBackIndicatorImage:transitionMaskImage:", |m| {
        let (obj, image, mask) = (m.x(0), m.x(2), m.x(3));
        props::set_object(m, obj, "backIndicatorImage", image)?;
        props::set_object(m, obj, "backIndicatorTransitionMaskImage", mask)
    });

    let toolbar_appearance = class("UIToolbarAppearance", "UIBarAppearance");
    lazy(
        toolbar_appearance,
        &[
            "buttonAppearance",
            "doneButtonAppearance",
            "prominentButtonAppearance",
        ],
    );
}

/// A toolbar's height on a phone in portrait.
const TOOLBAR_HEIGHT: f64 = 44.0;

/// `UIToolbar`: its items and appearance. Items are kept; the bar draws
/// its background colour like any view, not its items.
pub(crate) fn setup_toolbar() {
    use objc::add_method as im;
    let toolbar = class("UIToolbar", "UIView");
    props::copies(toolbar, &["items"]);
    props::objects(
        toolbar,
        &[
            "barTintColor",
            "standardAppearance",
            "compactAppearance",
            "scrollEdgeAppearance",
            "compactScrollEdgeAppearance",
        ],
    );
    // UIBarStyleDefault, translucent; the delegate is weak.
    props::scalars(
        toolbar,
        &[("barStyle", 0), ("isTranslucent", 1), ("delegate", 0)],
    );
    for (sel, f) in [
        (
            "setItems:animated:",
            (|m: &mut dyn Machine| {
                let (obj, items) = (m.x(0), m.x(2));
                let copy = if items == 0 {
                    0
                } else {
                    objc::send(m, items, "copy", &[])?
                };
                let old = props::get(obj, "items");
                props::set_raw(obj, "items", copy);
                objc::release(m, old)?;
                super::toolbar::layout(m, obj)
            }) as HostFn,
        ),
        ("setItems:", |m| {
            let (obj, items) = (m.x(0), m.x(2));
            objc::send(m, obj, "setItems:animated:", &[items, 0]).map(drop)
        }),
        ("setTranslucent:", is_setter),
        ("setBackgroundImage:forToolbarPosition:barMetrics:", |m| {
            let (obj, image, pos, metrics) = (m.x(0), m.x(2), m.x(3), m.x(4));
            props::set_object(m, obj, &format!("_background.{pos}.{metrics}"), image)
        }),
        ("backgroundImageForToolbarPosition:barMetrics:", |m| {
            let (obj, pos, metrics) = (m.x(0), m.x(2), m.x(3));
            let v = props::get(obj, &format!("_background.{pos}.{metrics}"));
            ret(m, v)
        }),
        ("setShadowImage:forToolbarPosition:", |m| {
            let (obj, image, pos) = (m.x(0), m.x(2), m.x(3));
            props::set_object(m, obj, &format!("_shadow.{pos}"), image)
        }),
        ("shadowImageForToolbarPosition:", |m| {
            let (obj, pos) = (m.x(0), m.x(2));
            let v = props::get(obj, &format!("_shadow.{pos}"));
            ret(m, v)
        }),
        ("sizeThatFits:", |m| {
            let w = m.d(0);
            super::ret_size(
                m,
                crate::graphics::Size {
                    width: w,
                    height: TOOLBAR_HEIGHT,
                },
            )
        }),
        ("intrinsicContentSize", |m| {
            super::ret_size(
                m,
                crate::graphics::Size {
                    width: -1.0,
                    height: TOOLBAR_HEIGHT,
                },
            )
        }),
    ] {
        im(toolbar, sel, f);
    }
}

/// `setHidden:` and the like for a BOOL property stored as `isHidden`.
pub(crate) fn is_setter(m: &mut dyn Machine) -> Result<()> {
    let (obj, sel) = (m.x(0), m.x(1));
    let s = objc::sel_name(sel);
    let key = format!("is{}", &s[3..s.len() - 1]);
    props::set_raw(obj, &key, super::bool_arg(m, 2) as u64);
    Ok(())
}

/// Sets stored properties on a new item and returns it.
fn init_with(m: &mut dyn Machine, values: &[(&str, u64)], objects: &[(&str, u64)]) -> Result<()> {
    let obj = m.x(0);
    let obj = objc::send(m, obj, "init", &[])?;
    for &(k, v) in values {
        props::set_raw(obj, k, v);
    }
    for &(k, v) in objects {
        props::set_object(m, obj, k, v)?;
    }
    ret(m, obj)
}

/// `UIBarItem` and `UIBarButtonItem`: stored only, as bars don't draw yet.
pub(crate) fn setup_items() {
    use objc::{add_class_method as cm, add_method as im};
    let item = class("UIBarItem", "NSObject");
    props::copies(item, &["title"]);
    props::objects(
        item,
        &["image", "landscapeImagePhone", "largeContentSizeImage"],
    );
    props::scalars(item, &[("isEnabled", 1), ("tag", 0)]);
    im(item, "setEnabled:", is_setter);
    im(item, "setTitleTextAttributes:forState:", |m| {
        let (obj, attrs, state) = (m.x(0), m.x(2), m.x(3));
        props::set_object(m, obj, &format!("_titleTextAttributes{state}"), attrs)
    });
    im(item, "titleTextAttributesForState:", |m| {
        let (obj, state) = (m.x(0), m.x(2));
        ret(m, props::get(obj, &format!("_titleTextAttributes{state}")))
    });

    let button = class("UIBarButtonItem", "UIBarItem");
    props::objects(
        button,
        &[
            "customView",
            "primaryAction",
            "menu",
            "tintColor",
            "badge",
            "menuRepresentation",
        ],
    );
    props::copies(button, &["possibleTitles", "identifier"]);
    props::scalars(
        button,
        &[
            ("action", 0),
            // Weak, like UIKit's.
            ("target", 0),
            ("buttonGroup", 0),
            ("style", 0),
            ("isHidden", 0),
            ("isSelected", 0),
            ("isSymbolAnimationEnabled", 0),
            ("hidesSharedBackground", 0),
            ("sharesBackground", 1),
            ("isPaddingRemoved", 0),
            ("changesSelectionAsPrimaryAction", 0),
            ("preferredMenuElementOrder", 0),
            ("axisBehavior", 0),
            ("visibilityPriority", 0),
        ],
    );
    props::doubles(button, &[("width", 0.0)]);
    for sel in [
        "setHidden:",
        "setSelected:",
        "setSymbolAnimationEnabled:",
        "setPaddingRemoved:",
    ] {
        im(button, sel, is_setter);
    }
    for (sel, f) in [
        (
            "initWithCustomView:",
            (|m: &mut dyn Machine| {
                let v = m.x(2);
                init_with(m, &[], &[("customView", v)])
            }) as HostFn,
        ),
        ("initWithTitle:style:target:action:", |m| {
            let (t, s, tg, a) = (m.x(2), m.x(3), m.x(4), m.x(5));
            init_with(
                m,
                &[("style", s), ("target", tg), ("action", a)],
                &[("title", t)],
            )
        }),
        ("initWithImage:style:target:action:", |m| {
            let (i, s, tg, a) = (m.x(2), m.x(3), m.x(4), m.x(5));
            init_with(
                m,
                &[("style", s), ("target", tg), ("action", a)],
                &[("image", i)],
            )
        }),
        (
            "initWithImage:landscapeImagePhone:style:target:action:",
            |m| {
                let (i, l, s, tg, a) = (m.x(2), m.x(3), m.x(4), m.x(5), m.x(6));
                init_with(
                    m,
                    &[("style", s), ("target", tg), ("action", a)],
                    &[("image", i), ("landscapeImagePhone", l)],
                )
            },
        ),
        ("initWithBarButtonSystemItem:target:action:", |m| {
            // The system item is kept plus one, so 0 means none.
            let (s, tg, a) = (m.x(2) + 1, m.x(3), m.x(4));
            init_with(m, &[("_systemItem", s), ("target", tg), ("action", a)], &[])
        }),
        ("initWithBarButtonSystemItem:primaryAction:menu:", |m| {
            let (s, p, mn) = (m.x(2) + 1, m.x(3), m.x(4));
            init_with(
                m,
                &[("_systemItem", s)],
                &[("primaryAction", p), ("menu", mn)],
            )
        }),
        ("initWithPrimaryAction:", |m| {
            let p = m.x(2);
            init_with(m, &[], &[("primaryAction", p)])
        }),
        ("initWithTitle:menu:", |m| {
            let (t, mn) = (m.x(2), m.x(3));
            init_with(m, &[], &[("title", t), ("menu", mn)])
        }),
        ("initWithImage:menu:", |m| {
            let (i, mn) = (m.x(2), m.x(3));
            init_with(m, &[], &[("image", i), ("menu", mn)])
        }),
        ("initWithTitle:image:primaryAction:menu:", |m| {
            let (t, i, p, mn) = (m.x(2), m.x(3), m.x(4), m.x(5));
            init_with(
                m,
                &[],
                &[
                    ("title", t),
                    ("image", i),
                    ("primaryAction", p),
                    ("menu", mn),
                ],
            )
        }),
        ("initWithTitle:image:target:action:menu:", |m| {
            let (t, i, tg, a, mn) = (m.x(2), m.x(3), m.x(4), m.x(5), m.x(6));
            init_with(
                m,
                &[("target", tg), ("action", a)],
                &[("title", t), ("image", i), ("menu", mn)],
            )
        }),
        ("setBackgroundImage:forState:barMetrics:", nothing),
        ("setBackgroundImage:forState:style:barMetrics:", nothing),
        ("setBackButtonBackgroundImage:forState:barMetrics:", nothing),
        ("setTitlePositionAdjustment:forBarMetrics:", nothing),
        (
            "setBackButtonTitlePositionAdjustment:forBarMetrics:",
            nothing,
        ),
        (
            "setBackgroundVerticalPositionAdjustment:forBarMetrics:",
            nothing,
        ),
        (
            "setBackButtonBackgroundVerticalPositionAdjustment:forBarMetrics:",
            nothing,
        ),
    ] {
        im(button, sel, f);
    }
    for (sel, f) in [
        (
            "fixedSpaceItemOfWidth:",
            (|m: &mut dyn Machine| {
                let (cls, w) = (m.x(0), m.d(0));
                let b = objc::send(m, cls, "new", &[])?;
                props::set_raw(b, "width", w.to_bits());
                // UIBarButtonSystemItemFixedSpace, plus one.
                props::set_raw(b, "_systemItem", 7);
                ret(m, objc::autorelease(b))
            }) as HostFn,
        ),
        ("fixedSpaceItem", |m| {
            let cls = m.x(0);
            let b = objc::send(m, cls, "new", &[])?;
            props::set_raw(b, "_systemItem", 7);
            ret(m, objc::autorelease(b))
        }),
        ("flexibleSpaceItem", |m| {
            let cls = m.x(0);
            let b = objc::send(m, cls, "new", &[])?;
            // UIBarButtonSystemItemFlexibleSpace, plus one.
            props::set_raw(b, "_systemItem", 6);
            ret(m, objc::autorelease(b))
        }),
    ] {
        cm(button, sel, f);
    }
}

/// `tintColor` on every view: its own, else its superview's, else the
/// system tint. And `UINavigationBar`'s stored appearance and items.
pub(crate) fn setup_navigation_bar() {
    use objc::add_method as im;
    let view_cls = super::view::view_class();
    props::scalars(view_cls, &[("tintAdjustmentMode", 0)]);
    im(view_cls, "setTintColor:", |m| {
        let (obj, c) = (m.x(0), m.x(2));
        props::set_object(m, obj, "_tintColor", c)?;
        objc::send(m, obj, "tintColorDidChange", &[]).map(|_| ())
    });
    im(view_cls, "tintColorDidChange", nothing);
    // Changing the mode tells the view and everything in it that the
    // tint it shows has changed.
    im(view_cls, "setTintAdjustmentMode:", |m| {
        let (obj, mode) = (m.x(0), m.x(2));
        props::set_raw(obj, "tintAdjustmentMode", mode);
        tint_changed(m, obj)
    });
    // Read back, an automatic mode is the one in effect: the nearest
    // superview's that is not automatic, else normal (Apple's
    // `tintAdjustmentMode` documentation). Firefox's tab counter fades its
    // number when this reads dimmed.
    im(view_cls, "tintAdjustmentMode", |m| {
        let mut v = m.x(0);
        while v != 0 {
            match props::get(v, "tintAdjustmentMode") {
                0 => v = super::view::view(v, |d| d.superview),
                mode => return ret(m, mode),
            }
        }
        ret(m, 1)
    });
    fn tint_changed(m: &mut dyn Machine, v: crate::objc::Id) -> Result<()> {
        objc::send(m, v, "tintColorDidChange", &[])?;
        for s in super::view::view(v, |d| d.subviews.clone()) {
            tint_changed(m, s)?;
        }
        Ok(())
    }
    im(view_cls, "tintColor", |m| {
        let mut v = m.x(0);
        // A button's configuration has already dimmed its image's tint.
        let own = props::get(v, "_tintColor");
        if own != 0 && props::get(v, "_configurationTint") != 0 {
            return ret(m, own);
        }
        if super::image::tint_dimmed(v) {
            let g = super::image::dimmed_tint();
            let color = objc::class_named("UIColor").unwrap_or(0);
            let c = objc::send_f(m, color, "colorWithWhite:alpha:", &[], &[g.r, 1.0])?;
            return ret(m, c);
        }
        while v != 0 {
            let c = props::get(v, "_tintColor");
            if c != 0 {
                return ret(m, c);
            }
            v = super::view::view(v, |d| d.superview);
        }
        let color = objc::class_named("UIColor").unwrap_or(0);
        let c = objc::send(m, color, "tintColor", &[])?;
        ret(m, c)
    });

    let bar = class("UINavigationBar", "UIView");
    props::objects(
        bar,
        &[
            "standardAppearance",
            "scrollEdgeAppearance",
            "compactAppearance",
            "compactScrollEdgeAppearance",
            "barTintColor",
            "shadowImage",
            "backIndicatorImage",
            "backIndicatorTransitionMaskImage",
        ],
    );
    props::copies(
        bar,
        &["titleTextAttributes", "largeTitleTextAttributes", "items"],
    );
    props::scalars(
        bar,
        &[
            ("isTranslucent", 1),
            ("prefersLargeTitles", 0),
            ("barStyle", 0),
            ("behavioralStyle", 0),
            // Weak, like UIKit's.
            ("delegate", 0),
        ],
    );
    im(bar, "setTranslucent:", is_setter);
    for (sel, f) in [
        (
            "topItem",
            (|m: &mut dyn Machine| {
                let items = crate::foundation::collections::items(props::get(m.x(0), "items"));
                ret(m, items.last().copied().unwrap_or(0))
            }) as HostFn,
        ),
        ("backItem", |m| {
            let items = crate::foundation::collections::items(props::get(m.x(0), "items"));
            let n = items.len();
            ret(m, if n >= 2 { items[n - 2] } else { 0 })
        }),
        ("setItems:animated:", |m| {
            let (obj, a) = (m.x(0), m.x(2));
            objc::send(m, obj, "setItems:", &[a]).map(|_| ())
        }),
        ("setBackgroundImage:forBarMetrics:", nothing),
        ("setBackgroundImage:forBarPosition:barMetrics:", nothing),
        ("setTitleVerticalPositionAdjustment:forBarMetrics:", nothing),
    ] {
        im(bar, sel, f);
    }
}
