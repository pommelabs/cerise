//! UIScrollView: a view whose bounds origin is its content offset.
//!
//! Scrolling by touch isn't wired up yet; the offset changes when the app
//! sets it, and the delegate hears about each change.

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, point_arg, ret, ret_bool, ret_point, ret_size, size_arg, view};
use crate::foundation::props;
use crate::graphics::{Point, Size};
use crate::objc::{self, Id};

/// `UIScrollViewContentInsetAdjustmentNever`.
const ADJUST_NEVER: u64 = 2;
/// `UIScrollViewContentInsetAdjustmentAlways`.
const ADJUST_ALWAYS: u64 = 3;
/// `UIScrollViewDecelerationRateNormal`.
const DECELERATION_NORMAL: f64 = 0.998;

const INSET_KEYS: [&str; 4] = ["_insetTop", "_insetLeft", "_insetBottom", "_insetRight"];

fn f(obj: Id, key: &str) -> f64 {
    props::get_f64(obj, key)
}

fn set_f(obj: Id, key: &str, v: f64) {
    props::set_raw(obj, key, v.to_bits());
}

fn insets(obj: Id) -> [f64; 4] {
    INSET_KEYS.map(|k| f(obj, k))
}

fn ret_insets(m: &mut dyn Machine, i: [f64; 4]) -> Result<()> {
    for (n, v) in i.into_iter().enumerate() {
        m.set_d(n, v);
    }
    Ok(())
}

/// The content inset plus the parts of the safe area the adjustment
/// behaviour adds. Automatic and scrollable-axes behaviour add the top and
/// bottom safe area, which is what they do for a vertically scrolling view.
pub(crate) fn adjusted_insets(m: &mut dyn Machine, obj: Id) -> Result<[f64; 4]> {
    let mut i = insets(obj);
    let behavior = props::get(obj, "contentInsetAdjustmentBehavior");
    if behavior == ADJUST_NEVER {
        return Ok(i);
    }
    objc::send(m, obj, "safeAreaInsets", &[])?;
    let safe = [m.d(0), m.d(1), m.d(2), m.d(3)];
    for n in 0..4 {
        if behavior == ADJUST_ALWAYS || n % 2 == 0 {
            i[n] += safe[n];
        }
    }
    Ok(i)
}

pub(crate) fn offset(obj: Id) -> Point {
    view::view(obj, |v| v.bounds_origin)
}

fn set_offset(m: &mut dyn Machine, obj: Id, p: Point) -> Result<()> {
    if offset(obj) == p {
        return Ok(());
    }
    view::view(obj, |v| {
        v.bounds_origin = p;
        v.needs_layout = true;
    });
    let delegate = props::get(obj, "delegate");
    if delegate != 0 {
        objc::send_if_responds(m, delegate, "scrollViewDidScroll:", &[obj])?;
    }
    Ok(())
}

/// Lays out the scroll view. When its adjusted content inset has changed,
/// as it does once the view first learns its safe area, a scroll view that
/// rests at the top-left of its content moves with the inset, so content
/// starts below bars and the status bar. Then it tells itself the inset
/// changed, as UIKit does.
fn scroll_layout_subviews(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let sup = objc::superclass(objc::class_named("UIScrollView").unwrap_or(0));
    objc::send_super(m, obj, sup, "layoutSubviews", &[], &[])?;
    let adjusted = adjusted_insets(m, obj)?;
    let (top, left) = (adjusted[0], adjusted[1]);
    let (last_top, last_left) = (f(obj, "_adjustedTop"), f(obj, "_adjustedLeft"));
    if top == last_top && left == last_left {
        return Ok(());
    }
    set_f(obj, "_adjustedTop", top);
    set_f(obj, "_adjustedLeft", left);
    let p = offset(obj);
    let moved = Point {
        x: if p.x == -last_left { -left } else { p.x },
        y: if p.y == -last_top { -top } else { p.y },
    };
    set_offset(m, obj, moved)?;
    objc::send(m, obj, "adjustedContentInsetDidChange", &[])?;
    Ok(())
}

fn pan_recognizer(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let mut gr = props::get(obj, "_pan");
    if gr == 0 {
        let cls = objc::class_named("UIPanGestureRecognizer").expect("UIPanGestureRecognizer");
        gr = objc::send(m, cls, "alloc", &[])?;
        gr = objc::send(m, gr, "initWithTarget:action:", &[0, 0])?;
        objc::send(m, obj, "addGestureRecognizer:", &[gr])?;
        // The view's recognizer list keeps it; this is a weak back-reference.
        objc::release(m, gr)?;
        props::set_raw(obj, "_pan", gr);
    }
    ret(m, gr)
}

pub(crate) fn setup() {
    use objc::{add_method as im, define_class};
    let cls = define_class("UIScrollView", Some(view::view_class()), true);
    props::scalars(
        cls,
        &[
            ("delegate", 0),
            ("contentInsetAdjustmentBehavior", 0),
            ("isScrollEnabled", 1),
            ("isPagingEnabled", 0),
            ("bounces", 1),
            ("bouncesZoom", 1),
            ("alwaysBounceVertical", 0),
            ("alwaysBounceHorizontal", 0),
            ("showsVerticalScrollIndicator", 1),
            ("showsHorizontalScrollIndicator", 1),
            ("isDirectionalLockEnabled", 0),
            ("scrollsToTop", 1),
            ("delaysContentTouches", 1),
            ("canCancelContentTouches", 1),
            ("keyboardDismissMode", 0),
            ("indicatorStyle", 0),
            ("automaticallyAdjustsScrollIndicatorInsets", 1),
        ],
    );
    props::doubles(
        cls,
        &[
            ("decelerationRate", DECELERATION_NORMAL),
            ("zoomScale", 1.0),
            ("minimumZoomScale", 1.0),
            ("maximumZoomScale", 1.0),
        ],
    );
    props::objects(cls, &["refreshControl"]);
    // BOOL setters whose getters start with "is".
    for sel in [
        "setScrollEnabled:",
        "setPagingEnabled:",
        "setDirectionalLockEnabled:",
    ] {
        im(cls, sel, |m| {
            let key = match objc::sel_name(m.x(1)).as_str() {
                "setScrollEnabled:" => "isScrollEnabled",
                "setPagingEnabled:" => "isPagingEnabled",
                _ => "isDirectionalLockEnabled",
            };
            props::set_raw(m.x(0), key, bool_arg(m, 2) as u64);
            Ok(())
        });
    }
    for (sel, func) in [
        (
            "contentOffset",
            (|m: &mut dyn Machine| {
                let p = offset(m.x(0));
                ret_point(m, p)
            }) as HostFn,
        ),
        ("setContentOffset:", |m| {
            let (obj, p) = (m.x(0), point_arg(m, 0));
            set_offset(m, obj, p)
        }),
        // Animation isn't modelled: the offset moves at once.
        ("setContentOffset:animated:", |m| {
            let (obj, p, animated) = (m.x(0), point_arg(m, 0), m.x(2) & 0xff != 0);
            let moved = offset(obj) != p;
            set_offset(m, obj, p)?;
            // The scroll lands at once; an animated one that moved still
            // ends as UIKit's does, with scrollViewDidEndScrollingAnimation:
            // on the main queue's next turn. VLC's library turns touches
            // off for an animated page change until then.
            if animated && moved {
                objc::retain(obj);
                crate::dispatch::async_host(
                    crate::dispatch::main_queue(),
                    Box::new(move |m: &mut dyn Machine| {
                        let delegate = props::get(obj, "delegate");
                        if delegate != 0 {
                            objc::send_if_responds(
                                m,
                                delegate,
                                "scrollViewDidEndScrollingAnimation:",
                                &[obj],
                            )?;
                        }
                        objc::release(m, obj)
                    }),
                )?;
            }
            Ok(())
        }),
        ("contentSize", |m| {
            let obj = m.x(0);
            let s = Size {
                width: f(obj, "_contentWidth"),
                height: f(obj, "_contentHeight"),
            };
            ret_size(m, s)
        }),
        ("setContentSize:", |m| {
            let (obj, s) = (m.x(0), size_arg(m, 0));
            set_f(obj, "_contentWidth", s.width);
            set_f(obj, "_contentHeight", s.height);
            Ok(())
        }),
        ("contentInset", |m| {
            let i = insets(m.x(0));
            ret_insets(m, i)
        }),
        ("setContentInset:", |m| {
            let obj = m.x(0);
            for (n, k) in INSET_KEYS.into_iter().enumerate() {
                set_f(obj, k, m.d(n));
            }
            Ok(())
        }),
        ("adjustedContentInset", |m| {
            let obj = m.x(0);
            let i = adjusted_insets(m, obj)?;
            ret_insets(m, i)
        }),
        ("adjustedContentInsetDidChange", |_| Ok(())),
        ("scrollIndicatorInsets", |m| ret_insets(m, [0.0; 4])),
        ("setScrollIndicatorInsets:", |_| Ok(())),
        ("verticalScrollIndicatorInsets", |m| ret_insets(m, [0.0; 4])),
        ("setVerticalScrollIndicatorInsets:", |_| Ok(())),
        ("horizontalScrollIndicatorInsets", |m| {
            ret_insets(m, [0.0; 4])
        }),
        ("setHorizontalScrollIndicatorInsets:", |_| Ok(())),
        ("scrollRectToVisible:animated:", |_| Ok(())),
        ("flashScrollIndicators", |_| Ok(())),
        ("isDragging", |m| ret_bool(m, false)),
        ("isTracking", |m| ret_bool(m, false)),
        ("isDecelerating", |m| ret_bool(m, false)),
        ("isZooming", |m| ret_bool(m, false)),
        ("isZoomBouncing", |m| ret_bool(m, false)),
        ("layoutSubviews", scroll_layout_subviews),
        ("panGestureRecognizer", pan_recognizer),
        // Zooming is off unless the minimum and maximum scales differ.
        ("pinchGestureRecognizer", |m| ret(m, 0)),
        ("setZoomScale:animated:", |m| {
            let (obj, v) = (m.x(0), m.d(0));
            set_f(obj, "zoomScale", v);
            Ok(())
        }),
        ("touchesShouldCancelInContentView:", |m| ret_bool(m, true)),
        ("touchesShouldBegin:withEvent:inContentView:", |m| {
            ret_bool(m, true)
        }),
    ] {
        im(cls, sel, func);
    }
}

/// iOS 26's scroll edge effects: a scroll view's four `UIScrollEdgeEffect`s
/// and their shared styles. They are stored only; edges draw no effect.
pub(crate) fn setup_edge_effects() {
    use objc::{add_class_method as cm, add_method as im};
    let nsobject = objc::class_named("NSObject");
    let style = objc::class_named("UIScrollEdgeEffectStyle")
        .unwrap_or_else(|| objc::define_class("UIScrollEdgeEffectStyle", nsobject, false));
    for name in ["automaticStyle", "softStyle", "hardStyle"] {
        cm(style, name, |m| {
            let (cls, sel) = (m.x(0), m.x(1));
            let key = format!("_{}", objc::sel_name(sel));
            let mut s = props::get(cls, &key);
            if s == 0 {
                s = objc::send(m, cls, "new", &[])?;
                // Lives for the whole run, like UIKit's shared styles.
                props::set_raw(cls, &key, s);
            }
            ret(m, s)
        });
    }
    let effect = objc::class_named("UIScrollEdgeEffect")
        .unwrap_or_else(|| objc::define_class("UIScrollEdgeEffect", nsobject, false));
    props::objects(effect, &["style"]);
    props::scalars(effect, &[("isHidden", 0)]);
    im(effect, "setHidden:", |m| {
        props::set_raw(m.x(0), "isHidden", bool_arg(m, 2) as u64);
        Ok(())
    });
    let Some(scroll) = objc::class_named("UIScrollView") else {
        return;
    };
    for name in [
        "topEdgeEffect",
        "leftEdgeEffect",
        "bottomEdgeEffect",
        "rightEdgeEffect",
    ] {
        im(scroll, name, |m| {
            let (obj, sel) = (m.x(0), m.x(1));
            let key = format!("_{}", objc::sel_name(sel));
            let mut e = props::get(obj, &key);
            if e == 0 {
                let cls = objc::class_named("UIScrollEdgeEffect").unwrap_or(0);
                e = objc::send(m, cls, "new", &[])?;
                props::set_object(m, obj, &key, e)?;
                objc::release(m, e)?;
            }
            ret(m, e)
        });
    }
}
