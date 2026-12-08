//! `UITabBarController`, `UITabBar` and `UITabBarItem`, as iOS 26 shows
//! them on an iPhone: a floating glass capsule near the bottom of the
//! screen, each tab an image over a title, the selected one on a grey pill
//! and in the tint colour.
//!
//! The controller keeps its tabs in order. Only the selected tab is a
//! child (it gets the appearance messages and its view fills the
//! controller's); the others know the controller as their parent, so
//! `tabBarController` and `navigationController` work from any tab, and
//! load their views when first selected, as in UIKit. An accessory set with
//! `setBottomAccessory:animated:` (VLC's mini player) floats in its own
//! glass capsule above the bar.
//!
//! Sources: Apple's public UITabBarController, UITabBar, UITabBarItem and
//! UITabAccessory documentation (developer.apple.com/documentation/uikit/
//! uitabbarcontroller and so on) for the API and its behaviour; sizes and
//! colours are measured from the iOS 27.2 Simulator showing VLC for iOS
//! (conformance's `vlc-ios`) on an iPhone 17 Pro.

use cerise_abi::{HostFn, Machine, Result};

use super::parts;
use super::view::{self, vc, view};
use super::{ret, ret_bool};
use crate::foundation::{self, collections, props};
use crate::graphics::{rounded_rect, Color, DrawOp, Rect};
use crate::objc::{self, Class, Id};
use crate::text::{self, Face, Weight};

/// The bar's height above the bottom safe area: the Simulator's tab bar
/// view is 83pt tall over a 34pt home indicator area.
const BAR_HEIGHT: f64 = 49.0;
/// The glass capsule: 21pt in from the screen's sides, from the top of the
/// bar view, 62pt tall.
const CAPSULE_INSET: f64 = 21.0;
const CAPSULE_HEIGHT: f64 = 62.0;
/// The selected tab's pill, inside the capsule: 4pt in from its ends, 6pt
/// from its top and bottom, and 77pt wide with five tabs.
const PILL_INSET_X: f64 = 4.0;
const PILL_INSET_Y: f64 = 6.0;
const ITEM_WIDTH: f64 = 77.0;
/// A tab's image is centred 24pt below the capsule's top and its title's
/// baseline is 48.67pt below it.
const IMAGE_CENTER_Y: f64 = 24.0;
const TITLE_BASELINE: f64 = 48.67;
const TITLE_SIZE: f64 = 10.0;
/// An accessory's capsule: 48pt tall, 8pt above the tab bar's capsule.
const ACCESSORY_HEIGHT: f64 = 48.0;
const ACCESSORY_GAP: f64 = 8.0;
/// UITabBarSystemItem values stored on an item as `_systemItem` plus one.
const SYSTEM_TITLES: [&str; 12] = [
    "More",
    "Favorites",
    "Featured",
    "Top Rated",
    "Recents",
    "Contacts",
    "History",
    "Bookmarks",
    "Search",
    "Downloads",
    "Most Recent",
    "Most Viewed",
];
/// NSNotFound, the selected index with no tabs.
const NOT_FOUND: u64 = i64::MAX as u64;

fn nothing(_: &mut dyn Machine) -> Result<()> {
    Ok(())
}

fn class(name: &str, superclass: &str, payload: bool) -> Class {
    objc::class_named(name)
        .unwrap_or_else(|| objc::define_class(name, objc::class_named(superclass), payload))
}

// ---- Tabs and selection ------------------------------------------------------

fn tabs(tbc: Id) -> Vec<Id> {
    collections::items(props::get(tbc, "_tabs"))
}

fn selected_index(tbc: Id) -> Option<usize> {
    let tabs = tabs(tbc);
    let i = props::get(tbc, "_selectedIndex") as usize;
    (i < tabs.len()).then_some(i)
}

fn selected(tbc: Id) -> Id {
    selected_index(tbc).map_or(0, |i| tabs(tbc)[i])
}

/// The tab bar, made when first asked for.
fn tab_bar(m: &mut dyn Machine, tbc: Id) -> Result<Id> {
    let existing = props::get(tbc, "_tabBar");
    if existing != 0 {
        return Ok(existing);
    }
    let cls = objc::class_named("UITabBar").unwrap_or_else(view::view_class);
    let bar = objc::send(m, cls, "alloc", &[])?;
    let bar = objc::send_f(m, bar, "initWithFrame:", &[], &[0.0; 4])?;
    props::set_raw(bar, "_controller", tbc);
    props::set_object(m, tbc, "_tabBar", bar)?;
    objc::release(m, bar)?;
    Ok(bar)
}

/// Gives the bar each tab's item.
fn sync_items(m: &mut dyn Machine, tbc: Id) -> Result<()> {
    let bar = tab_bar(m, tbc)?;
    let mut items = Vec::new();
    for t in tabs(tbc) {
        let item = objc::send(m, t, "tabBarItem", &[])?;
        if item != 0 {
            items.push(item);
        }
    }
    let a = collections::array(&items);
    props::set_object(m, bar, "items", a)?;
    let sel = selected_index(tbc)
        .and_then(|i| items.get(i).copied())
        .unwrap_or(0);
    props::set_raw(bar, "selectedItem", sel);
    view(bar, |v| v.needs_display = true);
    Ok(())
}

fn set_tabs(m: &mut dyn Machine, tbc: Id, new: Id) -> Result<()> {
    let old = tabs(tbc);
    let shown = selected(tbc);
    let copy = if new == 0 {
        0
    } else {
        objc::send(m, new, "copy", &[])?
    };
    let new_tabs = collections::items(copy);
    if shown != 0 && !new_tabs.contains(&shown) {
        hide(m, tbc, shown)?;
    }
    for &t in &old {
        if !new_tabs.contains(&t) && vc(t, |c| c.parent) == tbc {
            vc(t, |c| c.parent = 0);
        }
    }
    for &t in &new_tabs {
        if vc(t, |c| c.parent) != tbc {
            if vc(t, |c| c.parent) != 0 {
                objc::send(m, t, "removeFromParentViewController", &[])?;
            }
            vc(t, |c| c.parent = tbc);
        }
    }
    let prev = props::get(tbc, "_tabs");
    props::set_raw(tbc, "_tabs", copy);
    objc::release(m, prev)?;
    // The selection stays on the same controller if it is still a tab.
    let index = new_tabs.iter().position(|&t| t == shown).unwrap_or(0);
    props::set_raw(
        tbc,
        "_selectedIndex",
        if new_tabs.is_empty() {
            NOT_FOUND
        } else {
            index as u64
        },
    );
    sync_items(m, tbc)?;
    show(m, tbc)
}

/// Takes a tab off screen: it stops being a child.
fn hide(m: &mut dyn Machine, tbc: Id, tab: Id) -> Result<()> {
    let is_child = vc(tbc, |c| c.children.contains(&tab));
    if !is_child {
        return Ok(());
    }
    view::disappear(m, tab)?;
    let v = vc(tab, |c| c.view);
    if v != 0 && view(v, |d| d.superview) == vc(tbc, |c| c.view) {
        view::remove_from_superview(m, v)?;
    }
    vc(tbc, |c| c.children.retain(|&x| x != tab));
    objc::release(m, tab)
}

/// Puts the selected tab's view in the controller's, under everything
/// else in it, with the bar on top of it.
fn show(m: &mut dyn Machine, tbc: Id) -> Result<()> {
    let tbc_view = vc(tbc, |c| c.view);
    if tbc_view == 0 {
        return Ok(());
    }
    let tab = selected(tbc);
    for c in vc(tbc, |c| c.children.clone()) {
        if c != tab {
            hide(m, tbc, c)?;
        }
    }
    if tab != 0 {
        if !vc(tbc, |c| c.children.contains(&tab)) {
            objc::retain(tab);
            vc(tbc, |c| c.children.push(tab));
            vc(tab, |c| c.parent = tbc);
        }
        let v = view::load_view(m, tab)?;
        if view(v, |d| d.superview) != tbc_view {
            objc::send(m, tbc_view, "insertSubview:atIndex:", &[v, 0])?;
        }
    }
    let bar = tab_bar(m, tbc)?;
    if view(bar, |d| d.superview) != tbc_view {
        view::add_subview(m, tbc_view, bar)?;
    }
    let accessory = accessory_view(tbc);
    if accessory != 0 && view(accessory, |d| d.superview) != tbc_view {
        view::add_subview(m, tbc_view, accessory)?;
    }
    sync_items(m, tbc)?;
    layout(m, tbc)?;
    if tab != 0 && objc::is_kind_of(view::window_of(tbc_view), "UIWindow") {
        view::will_appear(m, tab)?;
    }
    Ok(())
}

/// The selected tab fills the controller's view; the bar sits at the
/// bottom, over the home indicator area, and takes its height (and the
/// accessory's) from the tab's safe area.
fn layout(m: &mut dyn Machine, tbc: Id) -> Result<()> {
    let tbc_view = vc(tbc, |c| c.view);
    if tbc_view == 0 {
        return Ok(());
    }
    let (w, h) = view(tbc_view, |v| (v.frame.width, v.frame.height));
    objc::send(m, tbc_view, "safeAreaInsets", &[])?;
    let bottom = m.d(2);
    let bar = tab_bar(m, tbc)?;
    let bar_h = bottom + BAR_HEIGHT;
    let hidden = view(bar, |v| v.hidden);
    view::set_frame(m, bar, Rect::new(0.0, h - bar_h, w, bar_h))?;
    let mut inset = if hidden { 0.0 } else { bar_h };
    let accessory = accessory_view(tbc);
    if accessory != 0 {
        let y = h - bar_h - ACCESSORY_GAP - ACCESSORY_HEIGHT;
        let frame = Rect::new(
            CAPSULE_INSET,
            y,
            (w - 2.0 * CAPSULE_INSET).max(0.0),
            ACCESSORY_HEIGHT,
        );
        view::set_frame(m, accessory, frame)?;
        let content = props::get(props::get(tbc, "bottomAccessory"), "contentView");
        if content != 0 {
            view::set_frame(m, content, Rect::new(0.0, 0.0, frame.width, frame.height))?;
        }
        inset += ACCESSORY_GAP + ACCESSORY_HEIGHT;
    }
    let tab = selected(tbc);
    if tab != 0 {
        let v = vc(tab, |d| d.view);
        if v != 0 {
            objc::send_f(m, v, "setFrame:", &[], &[0.0, 0.0, w, h])?;
        }
        let old = view::CONTAINER_INSET_KEYS.map(|k| props::get_f64(tab, k));
        let new = [0.0, 0.0, inset, 0.0];
        if old != new {
            for (k, v) in view::CONTAINER_INSET_KEYS.into_iter().zip(new) {
                props::set_raw(tab, k, v.to_bits());
            }
            let v = vc(tab, |d| d.view);
            if v != 0 {
                view(v, |d| d.needs_layout = true);
                objc::send(m, tab, "viewSafeAreaInsetsDidChange", &[])?;
                objc::send(m, v, "safeAreaInsetsDidChange", &[])?;
            }
        }
    }
    view(tbc_view, |v| v.needs_layout = true);
    Ok(())
}

/// Selects tab `index`, as a tap does when `ask` (the delegate may refuse
/// it and hears about it) or as setting `selectedIndex` does.
fn select(m: &mut dyn Machine, tbc: Id, index: usize, ask: bool) -> Result<()> {
    let all = tabs(tbc);
    let Some(&tab) = all.get(index) else {
        return Ok(());
    };
    let delegate = props::get(tbc, "delegate");
    let asks = |m: &mut dyn Machine, sel: &str| -> Result<bool> {
        Ok(ask && delegate != 0 && {
            let s = objc::sel(sel);
            objc::send(m, delegate, "respondsToSelector:", &[s])? & 0xff != 0
        })
    };
    if asks(m, "tabBarController:shouldSelectViewController:")?
        && objc::send(
            m,
            delegate,
            "tabBarController:shouldSelectViewController:",
            &[tbc, tab],
        )? & 0xff
            == 0
    {
        return Ok(());
    }
    if selected_index(tbc) == Some(index) {
        // Tapping the selected tab of a navigation controller goes back
        // to its root.
        if ask && objc::is_kind_of(tab, "UINavigationController") {
            objc::send(m, tab, "popToRootViewControllerAnimated:", &[1])?;
        }
    } else {
        props::set_raw(tbc, "_selectedIndex", index as u64);
        show(m, tbc)?;
    }
    if asks(m, "tabBarController:didSelectViewController:")? {
        objc::send(
            m,
            delegate,
            "tabBarController:didSelectViewController:",
            &[tbc, tab],
        )?;
    }
    Ok(())
}

// ---- The accessory -------------------------------------------------------------

/// The glass view holding the accessory's content view, if there is one.
fn accessory_view(tbc: Id) -> Id {
    props::get(tbc, "_accessoryView")
}

fn set_accessory(m: &mut dyn Machine, tbc: Id, accessory: Id) -> Result<()> {
    let old_view = accessory_view(tbc);
    if old_view != 0 {
        view::remove_from_superview(m, old_view)?;
        props::set_object(m, tbc, "_accessoryView", 0)?;
    }
    props::set_object(m, tbc, "bottomAccessory", accessory)?;
    if accessory != 0 {
        let cls = objc::class_named("_CeriseTabAccessoryView").unwrap_or_else(view::view_class);
        let v = objc::send(m, cls, "alloc", &[])?;
        let v = objc::send_f(m, v, "initWithFrame:", &[], &[0.0; 4])?;
        let content = props::get(accessory, "contentView");
        if content != 0 {
            view::add_subview(m, v, content)?;
        }
        props::set_object(m, tbc, "_accessoryView", v)?;
        objc::release(m, v)?;
        let tbc_view = vc(tbc, |c| c.view);
        if tbc_view != 0 {
            view::add_subview(m, tbc_view, v)?;
        }
    }
    layout(m, tbc)
}

// ---- Drawing -------------------------------------------------------------------

/// The capsule's rect in a bar of width `w`.
fn capsule(w: f64) -> Rect {
    Rect::new(
        CAPSULE_INSET,
        0.0,
        (w - 2.0 * CAPSULE_INSET).max(0.0),
        CAPSULE_HEIGHT,
    )
}

/// Each item's rect (its pill) in the bar, in bar coordinates.
fn item_rects(w: f64, n: usize) -> Vec<Rect> {
    let c = capsule(w);
    let inner = c.width - 2.0 * PILL_INSET_X;
    let item_w = ITEM_WIDTH.min(inner / n.max(1) as f64 * 1.1).min(inner);
    let step = if n > 1 {
        (inner - item_w) / (n - 1) as f64
    } else {
        0.0
    };
    (0..n)
        .map(|i| {
            let x = if n > 1 {
                c.x + PILL_INSET_X + step * i as f64
            } else {
                c.x + (c.width - item_w) / 2.0
            };
            Rect::new(x, c.y + PILL_INSET_Y, item_w, c.height - 2.0 * PILL_INSET_Y)
        })
        .collect()
}

/// Glass: a soft shadow under it, a white sheen and the rim.
fn glass_ops(rect: Rect, dark: bool, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let r = rect.height / 2.0;
    let below = rounded_rect(
        Rect::new(rect.x, rect.y + 3.0, rect.width, rect.height),
        [r; 4],
    );
    ops.push(DrawOp::Shadow {
        path: below,
        color: Color::rgba(0.0, 0.0, 0.0, 0.05 * alpha),
        blur: 10.0,
        clip,
    });
    let sheen = if dark {
        Color::rgba(1.0, 1.0, 1.0, 0.14)
    } else {
        Color::rgba(1.0, 1.0, 1.0, 0.4)
    };
    ops.push(DrawOp::Path {
        path: rounded_rect(rect, [r; 4]),
        color: sheen.with_alpha_scaled(alpha),
        stroke: None,
        clip,
    });
    super::toolbar::glass_rim_ops(rect, r, dark, alpha, clip, ops);
}

fn item_title(item: Id) -> Option<String> {
    if let Some(t) = foundation::string_value(props::get(item, "title")).filter(|t| !t.is_empty()) {
        return Some(t);
    }
    let sys = props::get(item, "_systemItem").checked_sub(1)?;
    SYSTEM_TITLES.get(sys as usize).map(|s| s.to_string())
}

/// Draws a tab bar: its glass capsule and the selected tab's pill. Each
/// tab's image and title are an image view and a label over it (see
/// [`sync_parts`]), as UIKit's tab bar buttons are.
pub(crate) fn ops(obj: Id, rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let dark = super::traits::interface_style(obj) == super::traits::DARK;
    let c = capsule(rect.width);
    let c = Rect::new(rect.x + c.x, rect.y + c.y, c.width, c.height);
    glass_ops(c, dark, alpha, clip, ops);
    let items = collections::items(props::get(obj, "items"));
    let selected = props::get(obj, "selectedItem");
    for (item, r) in items.iter().zip(item_rects(rect.width, items.len())) {
        if *item != selected {
            continue;
        }
        let r = Rect::new(rect.x + r.x, rect.y + r.y, r.width, r.height);
        let pill = if dark {
            Color::rgba(1.0, 1.0, 1.0, 0.12)
        } else {
            Color::rgba(0.0, 0.0, 0.0, 0.09)
        };
        ops.push(DrawOp::Path {
            path: rounded_rect(r, [r.height / 2.0; 4]),
            color: pill.with_alpha_scaled(alpha),
            stroke: None,
            clip,
        });
    }
}

/// Shows each tab's image and title in its image view and label: the
/// selected tab's in the tint colour, the others in the unselected tint.
pub(crate) fn sync_parts(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let dark = super::traits::interface_style(obj) == super::traits::DARK;
    let width = view::view(obj, |v| v.frame.width);
    let c = capsule(width);
    let items = collections::items(props::get(obj, "items"));
    let selected = props::get(obj, "selectedItem");
    let tint = super::image::view_tint(obj);
    let unselected = super::style::color_value(props::get(obj, "unselectedItemTintColor"))
        .filter(|_| props::get(obj, "unselectedItemTintColor") != 0)
        .unwrap_or(if dark {
            Color::rgba(1.0, 1.0, 1.0, 1.0)
        } else {
            Color::rgba(0.055, 0.055, 0.059, 1.0)
        });
    let metrics = text::line_metrics(Face::system(Weight::Semibold, TITLE_SIZE), TITLE_SIZE);
    let rects = item_rects(width, items.len());
    for (i, (item, r)) in items.iter().zip(&rects).enumerate() {
        let is_selected = *item == selected;
        let fg = if is_selected { tint } else { unselected };
        let cx = r.x + r.width / 2.0;
        let image = if is_selected && props::get(*item, "selectedImage") != 0 {
            props::get(*item, "selectedImage")
        } else {
            props::get(*item, "image")
        };
        let image_key = format!("_tabImage{i}");
        if image != 0 {
            let s = super::image::image_size(image);
            let at = Rect::new(
                cx - s.width / 2.0,
                c.y + IMAGE_CENTER_Y - s.height / 2.0,
                s.width,
                s.height,
            );
            parts::image(m, obj, &image_key, image, fg, 1.0, at)?;
        } else {
            parts::hide(m, obj, &image_key)?;
        }
        let title_key = format!("_tabTitle{i}");
        match item_title(*item) {
            Some(t) => {
                let frame = Rect::new(
                    r.x,
                    c.y + TITLE_BASELINE - metrics.ascent,
                    r.width,
                    metrics.line_height,
                );
                parts::label(
                    m,
                    obj,
                    &title_key,
                    &parts::Text {
                        text: &t,
                        face: Face::system(Weight::Semibold, TITLE_SIZE),
                        size: TITLE_SIZE,
                        color: fg,
                        alignment: parts::ALIGN_CENTER,
                        lines: 1,
                        line_spacing: 0.0,
                        frame,
                    },
                )?;
            }
            None => parts::hide(m, obj, &title_key)?,
        }
    }
    // Tabs no longer shown hide their parts.
    for i in items.len().. {
        let (image_key, title_key) = (format!("_tabImage{i}"), format!("_tabTitle{i}"));
        if props::get(obj, &image_key) == 0 && props::get(obj, &title_key) == 0 {
            break;
        }
        parts::hide(m, obj, &image_key)?;
        parts::hide(m, obj, &title_key)?;
    }
    Ok(())
}

/// Draws an accessory's glass capsule; its content view draws over it.
pub(crate) fn accessory_ops(
    obj: Id,
    rect: Rect,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    let dark = super::traits::interface_style(obj) == super::traits::DARK;
    glass_ops(rect, dark, alpha, clip, ops);
}

/// A tap on the bar: the item under it, if any, is selected.
fn bar_touches_ended(m: &mut dyn Machine) -> Result<()> {
    let (bar, touches) = (m.x(0), m.x(2));
    let Some(t) = collections::items(touches).into_iter().next() else {
        return Ok(());
    };
    let p = super::touch::location_in(t, bar);
    let w = view(bar, |v| v.frame.width);
    let items = collections::items(props::get(bar, "items"));
    let rects = item_rects(w, items.len());
    // Nearest item centre along the capsule, for a tap anywhere in it.
    let c = capsule(w);
    if p.y < c.y || p.y > c.y + c.height || p.x < c.x || p.x > c.x + c.width {
        return Ok(());
    }
    let Some(index) = rects
        .iter()
        .enumerate()
        .min_by(|a, b| {
            let da = (a.1.x + a.1.width / 2.0 - p.x).abs();
            let db = (b.1.x + b.1.width / 2.0 - p.x).abs();
            da.total_cmp(&db)
        })
        .map(|(i, _)| i)
    else {
        return Ok(());
    };
    let tbc = props::get(bar, "_controller");
    if tbc != 0 {
        select(m, tbc, index, true)?;
    } else {
        props::set_raw(bar, "selectedItem", items[index]);
        view(bar, |v| v.needs_display = true);
    }
    let delegate = props::get(bar, "delegate");
    if delegate != 0 {
        let s = objc::sel("tabBar:didSelectItem:");
        if objc::send(m, delegate, "respondsToSelector:", &[s])? & 0xff != 0 {
            objc::send(m, delegate, "tabBar:didSelectItem:", &[bar, items[index]])?;
        }
    }
    Ok(())
}

// ---- Classes -------------------------------------------------------------------

fn setup_item() {
    use objc::add_method as im;
    let item = class("UITabBarItem", "UIBarItem", false);
    props::objects(
        item,
        &[
            "selectedImage",
            "badgeColor",
            "standardAppearance",
            "scrollEdgeAppearance",
        ],
    );
    props::copies(item, &["badgeValue"]);
    props::scalars(item, &[("_systemItem", 0)]);
    for (sel, f) in [
        (
            "initWithTitle:image:tag:",
            (|m: &mut dyn Machine| {
                let (obj, title, image, tag) = (m.x(0), m.x(2), m.x(3), m.x(4));
                let base = objc::class_named("UIBarItem").unwrap_or(0);
                let obj = objc::send_super(m, obj, base, "init", &[], &[])?;
                objc::send(m, obj, "setTitle:", &[title])?;
                objc::send(m, obj, "setImage:", &[image])?;
                objc::send(m, obj, "setTag:", &[tag])?;
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithTitle:image:selectedImage:", |m| {
            let (obj, title, image, sel_image) = (m.x(0), m.x(2), m.x(3), m.x(4));
            let base = objc::class_named("UIBarItem").unwrap_or(0);
            let obj = objc::send_super(m, obj, base, "init", &[], &[])?;
            objc::send(m, obj, "setTitle:", &[title])?;
            objc::send(m, obj, "setImage:", &[image])?;
            objc::send(m, obj, "setSelectedImage:", &[sel_image])?;
            ret(m, obj)
        }),
        ("initWithTabBarSystemItem:tag:", |m| {
            let (obj, system, tag) = (m.x(0), m.x(2), m.x(3));
            let base = objc::class_named("UIBarItem").unwrap_or(0);
            let obj = objc::send_super(m, obj, base, "init", &[], &[])?;
            props::set_raw(obj, "_systemItem", system + 1);
            objc::send(m, obj, "setTag:", &[tag])?;
            ret(m, obj)
        }),
    ] {
        im(item, sel, f);
    }
    for sel in [
        "setBadgeTextAttributes:forState:",
        "setTitlePositionAdjustment:",
    ] {
        im(item, sel, nothing);
    }
}

fn setup_bar() {
    use objc::add_method as im;
    let bar = class("UITabBar", "UIView", false);
    props::copies(bar, &["items"]);
    props::objects(
        bar,
        &[
            "barTintColor",
            "unselectedItemTintColor",
            "selectionIndicatorImage",
            "backgroundImage",
            "shadowImage",
            "standardAppearance",
            "scrollEdgeAppearance",
        ],
    );
    // The delegate is weak; so is the controller the bar belongs to.
    props::scalars(
        bar,
        &[
            ("selectedItem", 0),
            ("delegate", 0),
            ("_controller", 0),
            ("barStyle", 0),
            ("isTranslucent", 1),
            ("itemPositioning", 0),
        ],
    );
    props::doubles(bar, &[("itemWidth", 0.0), ("itemSpacing", 0.0)]);
    im(bar, "setItems:animated:", |m| {
        let (obj, items) = (m.x(0), m.x(2));
        objc::send(m, obj, "setItems:", &[items]).map(drop)
    });
    im(bar, "setTranslucent:", super::bars::is_setter);
    im(bar, "touchesEnded:withEvent:", bar_touches_ended);
    for sel in [
        "touchesBegan:withEvent:",
        "touchesMoved:withEvent:",
        "touchesCancelled:withEvent:",
    ] {
        im(bar, sel, nothing);
    }

    let accessory = class("UITabAccessory", "NSObject", false);
    props::objects(accessory, &["contentView"]);
    im(accessory, "initWithContentView:", |m| {
        let (obj, content) = (m.x(0), m.x(2));
        let base = objc::class_named("NSObject").unwrap_or(0);
        let obj = objc::send_super(m, obj, base, "init", &[], &[])?;
        props::set_object(m, obj, "contentView", content)?;
        ret(m, obj)
    });
    class("_CeriseTabAccessoryView", "UIView", false);

    let sidebar = class("UITabBarControllerSidebar", "NSObject", false);
    props::objects(
        sidebar,
        &[
            "headerContentConfiguration",
            "footerContentConfiguration",
            "bottomBarView",
        ],
    );
    // Hidden: an iPhone has no sidebar. The delegate is weak.
    props::scalars(
        sidebar,
        &[("isHidden", 1), ("preferredLayout", 0), ("delegate", 0)],
    );
}

fn setup_controller() {
    use objc::add_method as im;
    let Some(vc_cls) = objc::class_named("UIViewController") else {
        return;
    };
    // A controller's item, made from its title when first asked for.
    props::objects(vc_cls, &["_tabBarItem"]);
    im(vc_cls, "tabBarItem", |m| {
        let obj = m.x(0);
        let mut item = props::get(obj, "_tabBarItem");
        // A navigation controller shows its root controller's item.
        if item == 0 && objc::is_kind_of(obj, "UINavigationController") {
            if let Some(&root) = vc(obj, |c| c.children.clone()).first() {
                let i = objc::send(m, root, "tabBarItem", &[])?;
                return ret(m, i);
            }
        }
        if item == 0 {
            let cls = objc::class_named("UITabBarItem").unwrap_or(0);
            let title = vc(obj, |c| c.title);
            item = objc::send(m, cls, "alloc", &[])?;
            item = objc::send(m, item, "initWithTitle:image:tag:", &[title, 0, 0])?;
            props::set_object(m, obj, "_tabBarItem", item)?;
            objc::release(m, item)?;
        }
        ret(m, item)
    });
    im(vc_cls, "setTabBarItem:", |m| {
        let (obj, item) = (m.x(0), m.x(2));
        props::set_object(m, obj, "_tabBarItem", item)?;
        let tbc = vc(obj, |c| c.parent);
        if objc::is_kind_of(tbc, "UITabBarController") {
            sync_items(m, tbc)?;
        }
        Ok(())
    });

    let tbc = class("UITabBarController", "UIViewController", true);
    props::scalars(
        tbc,
        &[
            ("_tabs", 0),
            ("_selectedIndex", NOT_FOUND),
            ("delegate", 0),
            ("tabBarMinimizeBehavior", 0),
            ("mode", 0),
        ],
    );
    props::objects(
        tbc,
        &["_tabBar", "bottomAccessory", "_accessoryView", "_sidebar"],
    );
    props::copies(tbc, &["customizableViewControllers"]);
    let methods: [(&str, HostFn); 20] = [
        ("initWithNibName:bundle:", |m| {
            let obj = m.x(0);
            vc(obj, |_| ());
            ret(m, obj)
        }),
        ("loadView", |m| {
            let obj = m.x(0);
            let b = super::style::screen_bounds();
            let v = objc::send(m, view::view_class(), "alloc", &[])?;
            let v = objc::send_f(m, v, "initWithFrame:", &[], &[b.x, b.y, b.width, b.height])?;
            objc::send(m, obj, "setView:", &[v])?;
            objc::release(m, v)?;
            show(m, obj)
        }),
        ("viewWillLayoutSubviews", |m| {
            let obj = m.x(0);
            layout(m, obj)
        }),
        ("viewControllers", |m| {
            let a = props::get(m.x(0), "_tabs");
            ret(m, a)
        }),
        ("setViewControllers:", |m| {
            let (obj, a) = (m.x(0), m.x(2));
            set_tabs(m, obj, a)
        }),
        ("setViewControllers:animated:", |m| {
            let (obj, a) = (m.x(0), m.x(2));
            objc::send(m, obj, "setViewControllers:", &[a]).map(drop)
        }),
        ("selectedIndex", |m| {
            let i = selected_index(m.x(0)).map_or(NOT_FOUND, |i| i as u64);
            ret(m, i)
        }),
        ("setSelectedIndex:", |m| {
            let (obj, i) = (m.x(0), m.x(2));
            select(m, obj, i as usize, false)
        }),
        ("selectedViewController", |m| {
            let s = selected(m.x(0));
            ret(m, s)
        }),
        ("setSelectedViewController:", |m| {
            let (obj, c) = (m.x(0), m.x(2));
            match tabs(obj).iter().position(|&t| t == c) {
                Some(i) => select(m, obj, i, false),
                None => Ok(()),
            }
        }),
        ("tabBar", |m| {
            let obj = m.x(0);
            let b = tab_bar(m, obj)?;
            ret(m, b)
        }),
        ("childViewControllerForStatusBarStyle", |m| {
            let s = selected(m.x(0));
            ret(m, s)
        }),
        ("childViewControllerForStatusBarHidden", |m| {
            let s = selected(m.x(0));
            ret(m, s)
        }),
        ("setBottomAccessory:", |m| {
            let (obj, a) = (m.x(0), m.x(2));
            set_accessory(m, obj, a)
        }),
        ("setBottomAccessory:animated:", |m| {
            let (obj, a) = (m.x(0), m.x(2));
            set_accessory(m, obj, a)
        }),
        ("sidebar", |m| {
            let obj = m.x(0);
            let mut s = props::get(obj, "_sidebar");
            if s == 0 {
                let cls = objc::class_named("UITabBarControllerSidebar").unwrap_or(0);
                s = objc::send(m, cls, "new", &[])?;
                props::set_object(m, obj, "_sidebar", s)?;
                objc::release(m, s)?;
            }
            ret(m, s)
        }),
        ("moreNavigationController", |m| ret(m, 0)),
        ("setTabBarHidden:animated:", |m| {
            let (obj, hidden) = (m.x(0), m.x(2) & 0xff);
            let bar = tab_bar(m, obj)?;
            objc::send(m, bar, "setHidden:", &[hidden])?;
            layout(m, obj)
        }),
        ("isTabBarHidden", |m| {
            let obj = m.x(0);
            let bar = tab_bar(m, obj)?;
            let h = view(bar, |v| v.hidden);
            ret_bool(m, h)
        }),
        ("setTabBarHidden:", |m| {
            let (obj, hidden) = (m.x(0), m.x(2) & 0xff);
            objc::send(m, obj, "setTabBarHidden:animated:", &[hidden, 0]).map(drop)
        }),
    ];
    for (sel, f) in methods {
        im(tbc, sel, f);
    }
}

pub(crate) fn setup() {
    setup_item();
    setup_bar();
    setup_controller();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Five tabs on an iPhone 17 Pro: pills 77pt wide starting 4pt inside
    /// the capsule, 68.75pt apart, as the iOS 27.2 Simulator places VLC's.
    #[test]
    fn five_tabs_sit_where_the_simulator_puts_them() {
        let r = item_rects(402.0, 5);
        assert_eq!(r.len(), 5);
        assert!((r[0].x - 25.0).abs() < 0.01);
        assert!((r[0].width - 77.0).abs() < 0.01);
        assert!((r[1].x - r[0].x - 68.75).abs() < 0.01);
        assert!((r[4].x + r[4].width - 377.0).abs() < 0.01);
        assert!((r[0].y - 6.0).abs() < 0.01 && (r[0].height - 50.0).abs() < 0.01);
    }
}
