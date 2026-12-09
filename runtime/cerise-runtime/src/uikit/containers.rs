//! View controller containment and `UINavigationController`.
//!
//! A parent keeps its children in order and sends them the appearance
//! messages it gets. A navigation controller is a parent whose children are
//! its stack: it shows the top controller's view, filling its own, with the
//! navigation bar over it unless the bar is hidden. Changes to the stack take
//! effect at once, without transitions.
//!
//! Behaviour follows Apple's documentation for `UIViewController`
//! ("Implementing a container view controller") and
//! `UINavigationController`.

use cerise_abi::{HostFn, Machine, Result};

use super::view::{self, vc, view};
use super::{bool_arg, ret, ret_bool};
use crate::foundation::{collections, props};
use crate::objc::{self, Class, Id};

/// The height of a navigation bar's row of content, below the status bar.
const BAR_HEIGHT: f64 = 44.0;
/// The bar itself is 10pt taller than its row: in the iOS 27.2 Simulator a
/// navigation bar under the status bar is 54pt tall (62 to 116 on an
/// iPhone 17 Pro), its items in the top 44pt, and its controller's safe
/// area starts at its bottom.
const BAR_BOTTOM_GAP: f64 = 10.0;
/// How far below a sheet's top edge its navigation bar starts, so the
/// title and buttons clear the sheet's round corners (measured from the
/// iOS 26 Simulator: a sheet's title sits about 38 pt below its top edge).
const SHEET_BAR_TOP: f64 = 16.0;
/// A sheet's content starts this far below its navigation bar: the
/// Simulator puts Firefox's first grouped row 10 pt lower in a sheet than
/// the 44 pt bar alone accounts for.
const SHEET_BAR_BOTTOM_GAP: f64 = 10.0;
/// How far below the bar's row a bottom palette starts (measured from the
/// iOS 27.2 Simulator: VLC's category bar's labels are centred 33pt below
/// the 44pt row, in a 45pt palette).
const PALETTE_GAP: f64 = 10.0;
/// A navigation controller's toolbar row.
const TOOLBAR_HEIGHT: f64 = 44.0;
/// How far the toolbar row sits into the bottom safe area.
const TOOLBAR_DROP: f64 = 4.0;
/// How far above the bottom safe area a shown toolbar ends its child's
/// safe area (measured from the iOS 26 Simulator: a toolbar takes 52pt
/// above the home indicator's 34).
const TOOLBAR_SAFE_HEIGHT: f64 = 52.0;

/// Sets what `nav`'s bars take from its top controller's safe area.
fn set_container_insets(m: &mut dyn Machine, c: Id, insets: [f64; 4]) -> Result<()> {
    let old = view::CONTAINER_INSET_KEYS.map(|k| props::get_f64(c, k));
    if old == insets {
        return Ok(());
    }
    for (k, v) in view::CONTAINER_INSET_KEYS.into_iter().zip(insets) {
        props::set_raw(c, k, v.to_bits());
    }
    safe_area_changed(m, c)
}

/// Tells a controller its view's safe area changed and lays the view out
/// again.
fn safe_area_changed(m: &mut dyn Machine, c: Id) -> Result<()> {
    let v = vc(c, |d| d.view);
    if v != 0 {
        view(v, |d| d.needs_layout = true);
        objc::send(m, c, "viewSafeAreaInsetsDidChange", &[])?;
        objc::send(m, v, "safeAreaInsetsDidChange", &[])?;
    }
    Ok(())
}

fn nothing(_: &mut dyn Machine) -> Result<()> {
    Ok(())
}

fn zero(m: &mut dyn Machine) -> Result<()> {
    ret(m, 0)
}

fn children(obj: Id) -> Vec<Id> {
    vc(obj, |c| c.children.clone())
}

// ---- Containment -------------------------------------------------------------

fn add_child(m: &mut dyn Machine, parent: Id, child: Id) -> Result<()> {
    if child == 0 || child == parent || vc(child, |c| c.parent) == parent {
        return Ok(());
    }
    if vc(child, |c| c.parent) != 0 {
        remove_from_parent(m, child)?;
    }
    objc::send(m, child, "willMoveToParentViewController:", &[parent])?;
    objc::retain(child);
    vc(parent, |c| c.children.push(child));
    vc(child, |c| c.parent = parent);
    Ok(())
}

fn remove_from_parent(m: &mut dyn Machine, child: Id) -> Result<()> {
    let parent = vc(child, |c| std::mem::replace(&mut c.parent, 0));
    if parent == 0 {
        return Ok(());
    }
    vc(parent, |c| c.children.retain(|&x| x != child));
    view::disappear(m, child)?;
    objc::send(m, child, "didMoveToParentViewController:", &[0])?;
    objc::release(m, child)
}

/// The nearest ancestor (or the controller itself) of a kind.
fn ancestor(mut obj: Id, kind: &str) -> Id {
    while obj != 0 {
        if objc::is_kind_of(obj, kind) {
            return obj;
        }
        obj = vc(obj, |c| c.parent);
    }
    0
}

fn navigation_item(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let mut item = props::get(obj, "_navigationItem");
    if item == 0 {
        let cls = objc::class_named("UINavigationItem").unwrap_or(0);
        item = objc::send(m, cls, "alloc", &[])?;
        item = objc::send(m, item, "init", &[])?;
        props::set_object(m, obj, "_navigationItem", item)?;
        objc::release(m, item)?;
    }
    ret(m, item)
}

// ---- UINavigationController --------------------------------------------------

fn nav_init_with_nib(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    vc(obj, |_| ());
    ret(m, obj)
}

/// UINavigationController's own `initWithNibName:bundle:`, called
/// directly as UIKit's other initializers do: a Swift subclass that only
/// overrides `init(rootViewController:)` traps if the nib initializer is
/// sent to it.
fn base_init(m: &mut dyn Machine, obj: Id) -> Result<Id> {
    let cls = objc::class_named("UINavigationController").unwrap_or(0);
    objc::send_super(m, obj, cls, "initWithNibName:bundle:", &[0, 0], &[])
}

fn nav_init_with_bar_class(m: &mut dyn Machine) -> Result<()> {
    let (obj, bar_cls, toolbar_cls) = (m.x(0), m.x(2), m.x(3));
    let obj = base_init(m, obj)?;
    if bar_cls != 0 {
        let bar = objc::send(m, bar_cls, "alloc", &[])?;
        let bar = objc::send_f(m, bar, "initWithFrame:", &[], &[0.0; 4])?;
        props::set_object(m, obj, "_navigationBar", bar)?;
        objc::release(m, bar)?;
    }
    props::set_raw(obj, "_toolbarClass", toolbar_cls);
    ret(m, obj)
}

fn nav_init_with_root(m: &mut dyn Machine) -> Result<()> {
    let (obj, root) = (m.x(0), m.x(2));
    let obj = base_init(m, obj)?;
    set_stack(m, obj, &[root])?;
    ret(m, obj)
}

fn bar(m: &mut dyn Machine, nav: Id) -> Result<Id> {
    let existing = props::get(nav, "_navigationBar");
    if existing != 0 {
        return Ok(existing);
    }
    let cls = objc::class_named("UINavigationBar").unwrap_or_else(view::view_class);
    let bar = objc::send(m, cls, "alloc", &[])?;
    let bar = objc::send_f(m, bar, "initWithFrame:", &[], &[0.0; 4])?;
    props::set_object(m, nav, "_navigationBar", bar)?;
    objc::release(m, bar)?;
    Ok(bar)
}

/// The navigation controller's toolbar, made when first asked for.
fn toolbar(m: &mut dyn Machine, nav: Id) -> Result<Id> {
    let existing = props::get(nav, "_toolbar");
    if existing != 0 {
        return Ok(existing);
    }
    let cls = props::get(nav, "_toolbarClass");
    let cls = if cls != 0 {
        cls
    } else {
        objc::class_named("UIToolbar").unwrap_or_else(view::view_class)
    };
    let bar = objc::send(m, cls, "alloc", &[])?;
    let bar = objc::send_f(m, bar, "initWithFrame:", &[], &[0.0; 4])?;
    props::set_object(m, nav, "_toolbar", bar)?;
    objc::release(m, bar)?;
    Ok(bar)
}

/// The toolbar is hidden until the app shows it, as in UIKit.
fn toolbar_hidden(nav: Id) -> bool {
    props::get(nav, "_toolbarShown") == 0
}

/// Gives the toolbar the top controller's items.
fn sync_toolbar_items(m: &mut dyn Machine, nav: Id) -> Result<()> {
    let top = children(nav).last().copied().unwrap_or(0);
    let items = if top != 0 {
        props::get(top, "_toolbarItems")
    } else {
        0
    };
    let bar = toolbar(m, nav)?;
    objc::send(m, bar, "setItems:animated:", &[items, 0]).map(drop)
}

fn bar_hidden(nav: Id) -> bool {
    props::get(nav, "_navigationBarHidden") != 0
}

/// Replaces the stack, then shows its top controller.
fn set_stack(m: &mut dyn Machine, nav: Id, new: &[Id]) -> Result<()> {
    let old = children(nav);
    let nav_view = vc(nav, |c| c.view);
    for &c in old.iter().filter(|c| !new.contains(c)) {
        let v = vc(c, |d| d.view);
        if v != 0 && nav_view != 0 && view(v, |d| d.superview) == nav_view {
            view::remove_from_superview(m, v)?;
        }
        objc::send(m, c, "willMoveToParentViewController:", &[0])?;
        remove_from_parent(m, c)?;
    }
    for &c in new {
        add_child(m, nav, c)?;
    }
    // The stack's order is the order given.
    vc(nav, |d| {
        d.children.sort_by_key(|c| new.iter().position(|x| x == c))
    });
    for &c in new.iter().filter(|c| !old.contains(c)) {
        objc::send(m, c, "didMoveToParentViewController:", &[nav])?;
    }
    show_top(m, nav)
}

fn delegate_says(m: &mut dyn Machine, nav: Id, sel: &str, top: Id) -> Result<()> {
    let delegate = props::get(nav, "delegate");
    if delegate != 0 && top != 0 && objc::responds_to(delegate, objc::sel(sel)) {
        objc::send(m, delegate, sel, &[nav, top, 0])?;
    }
    Ok(())
}

/// Puts the top controller's view (and the bar) into the navigation
/// controller's view, once that is loaded.
fn show_top(m: &mut dyn Machine, nav: Id) -> Result<()> {
    let nav_view = vc(nav, |c| c.view);
    if nav_view == 0 {
        return Ok(());
    }
    let stack = children(nav);
    let top = stack.last().copied().unwrap_or(0);
    delegate_says(
        m,
        nav,
        "navigationController:willShowViewController:animated:",
        top,
    )?;
    for &c in &stack[..stack.len().saturating_sub(1)] {
        let v = vc(c, |d| d.view);
        if v != 0 && view(v, |d| d.superview) == nav_view {
            view::remove_from_superview(m, v)?;
        }
    }
    if top != 0 {
        let v = view::load_view(m, top)?;
        view::add_subview(m, nav_view, v)?;
    }
    let bar = bar(m, nav)?;
    super::navbar::show_items(m, bar, nav, &stack)?;
    if bar_hidden(nav) {
        view::remove_from_superview(m, bar)?;
    } else {
        view::add_subview(m, nav_view, bar)?;
    }
    show_palette(m, nav, nav_view, top)?;
    sync_toolbar_items(m, nav)?;
    let tb = toolbar(m, nav)?;
    if toolbar_hidden(nav) {
        view::remove_from_superview(m, tb)?;
    } else {
        view::add_subview(m, nav_view, tb)?;
    }
    layout_stack(m, nav)?;
    if objc::is_kind_of(view::window_of(nav_view), "UIWindow") && top != 0 {
        view::will_appear(m, top)?;
    }
    delegate_says(
        m,
        nav,
        "navigationController:didShowViewController:animated:",
        top,
    )
}

/// The top controller's view fills the navigation controller's; the bar
/// sits below the status bar.
fn layout_stack(m: &mut dyn Machine, nav: Id) -> Result<()> {
    let nav_view = vc(nav, |c| c.view);
    if nav_view == 0 {
        return Ok(());
    }
    let (w, h) = view(nav_view, |v| (v.frame.width, v.frame.height));
    objc::send(m, nav_view, "safeAreaInsets", &[])?;
    let (mut top_inset, bottom) = (m.d(0), m.d(2));
    let in_sheet = top_inset < 1.0 && props::get(nav_view, "_sheetOf") != 0;
    if in_sheet {
        top_inset = SHEET_BAR_TOP;
    }
    let mut child_insets = [0.0; 4];
    if !bar_hidden(nav) {
        let bar = bar(m, nav)?;
        let large = super::navbar::shows_large_title(bar);
        // A large title's row keeps its own measured place under the bar.
        let bar_h = if large {
            BAR_HEIGHT
        } else {
            BAR_HEIGHT + BAR_BOTTOM_GAP
        };
        objc::send_f(m, bar, "setFrame:", &[], &[0.0, top_inset, w, bar_h])?;
        child_insets[0] = top_inset + bar_h;
        if large {
            child_insets[0] += super::navbar::LARGE_TITLE_HEIGHT;
            if in_sheet {
                child_insets[0] += SHEET_BAR_BOTTOM_GAP;
            }
        }
    }
    let palette = props::get(nav, "_shownPalette");
    if palette != 0 && !bar_hidden(nav) {
        let h = palette_height(palette);
        let y = top_inset + BAR_HEIGHT + PALETTE_GAP;
        objc::send_f(m, palette, "setFrame:", &[], &[0.0, y, w, h])?;
        child_insets[0] = y + h;
    }
    if !toolbar_hidden(nav) {
        let tb = toolbar(m, nav)?;
        // On iOS 26 the toolbar's row sits a little into the bottom safe
        // area (measured from the Simulator).
        let y = h - bottom - TOOLBAR_HEIGHT + TOOLBAR_DROP.min(bottom);
        objc::send_f(m, tb, "setFrame:", &[], &[0.0, y, w, TOOLBAR_HEIGHT])?;
        child_insets[2] = bottom + TOOLBAR_SAFE_HEIGHT;
    }
    if let Some(&top) = children(nav).last() {
        let v = vc(top, |d| d.view);
        if v != 0 {
            objc::send_f(m, v, "setFrame:", &[], &[0.0, 0.0, w, h])?;
        }
        set_container_insets(m, top, child_insets)?;
    }
    view(nav_view, |v| v.needs_layout = true);
    Ok(())
}

/// The top controller's bottom palette (`_UINavigationBarPalette`, set
/// with the navigation item's private `_setBottomPalette:`), shown under
/// the bar in place of the one shown before.
fn show_palette(m: &mut dyn Machine, nav: Id, nav_view: Id, top: Id) -> Result<()> {
    let palette = if top == 0 || bar_hidden(nav) {
        0
    } else {
        let item = objc::send(m, top, "navigationItem", &[])?;
        props::get(item, "_bottomPalette")
    };
    let old = props::get(nav, "_shownPalette");
    if old != palette && old != 0 {
        view::remove_from_superview(m, old)?;
    }
    if palette != 0 {
        view::add_subview(m, nav_view, palette)?;
        // iOS hides what scrolls under the bar and its palette with its
        // scroll edge effect, which isn't drawn here: the palette takes
        // the controller's background instead, so content held above it
        // (VLC's pull-down search bar) stays hidden.
        if objc::send(m, palette, "backgroundColor", &[])? == 0 {
            let v = vc(top, |d| d.view);
            let bg = backdrop_color(m, v)?;
            objc::send(m, palette, "setBackgroundColor:", &[bg])?;
        }
    }
    props::set_raw(nav, "_shownPalette", palette);
    Ok(())
}

/// The colour behind a controller's content: its view's background, or
/// else the first a view just inside it has (VLC colours its pager's
/// container view, not the pager's own view).
fn backdrop_color(m: &mut dyn Machine, v: Id) -> Result<Id> {
    let mut level = vec![v];
    for _ in 0..3 {
        let mut next = Vec::new();
        for &w in &level {
            if w == 0 {
                continue;
            }
            let bg = objc::send(m, w, "backgroundColor", &[])?;
            if super::style::color_value(bg).is_some_and(|c| c.a > 0.0) {
                return Ok(bg);
            }
            next.extend(view(w, |d| d.subviews.clone()));
        }
        level = next;
    }
    Ok(0)
}

/// A palette's height: the one it prefers, or else its content view's.
fn palette_height(palette: Id) -> f64 {
    let preferred = props::get_f64(palette, "preferredHeight");
    if preferred > 0.0 {
        return preferred;
    }
    let content = props::get(palette, "_contentView");
    if content == 0 {
        0.0
    } else {
        view(content, |v| v.frame.height)
    }
}

/// iOS 26's private `_UINavigationBarPalette`: a view under a navigation
/// bar's row that holds a content view across the bar's width, as VLC
/// hosts its category bar. The navigation controller shows the top item's
/// bottom palette and starts its controller's safe area below it.
fn setup_palette(item: Class) {
    use objc::add_method as im;
    let Some(uiview) = objc::class_named("UIView") else {
        return;
    };
    let palette = objc::define_class("_UINavigationBarPalette", Some(uiview), true);
    props::objects(palette, &["_contentView"]);
    im(palette, "initWithContentView:", |m| {
        let (obj, content) = (m.x(0), m.x(2));
        let obj = objc::send_f(m, obj, "initWithFrame:", &[], &[0.0; 4])?;
        if obj != 0 && content != 0 {
            props::set_raw(obj, "_contentView", objc::retain(content));
            view::add_subview(m, obj, content)?;
        }
        ret(m, obj)
    });
    im(palette, "contentView", |m| {
        let c = props::get(m.x(0), "_contentView");
        ret(m, c)
    });
    im(palette, "preferredHeight", |m| {
        let h = props::get_f64(m.x(0), "preferredHeight");
        m.set_d(0, h);
        Ok(())
    });
    im(palette, "setPreferredHeight:", |m| {
        props::set_raw(m.x(0), "preferredHeight", m.d(0).to_bits());
        Ok(())
    });
    im(palette, "layoutSubviews", |m| {
        let obj = m.x(0);
        let content = props::get(obj, "_contentView");
        if content != 0 {
            let f = view(obj, |v| v.frame);
            objc::send_f(m, content, "setFrame:", &[], &[0.0, 0.0, f.width, f.height])?;
        }
        Ok(())
    });
    props::objects(item, &["_bottomPalette"]);
    im(item, "_bottomPalette", |m| {
        let p = props::get(m.x(0), "_bottomPalette");
        ret(m, p)
    });
    im(item, "_setBottomPalette:", |m| {
        let (obj, p) = (m.x(0), m.x(2));
        props::set_object(m, obj, "_bottomPalette", p)
    });
}

fn nav_load_view(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let b = super::style::screen_bounds();
    let v = objc::send(m, view::view_class(), "alloc", &[])?;
    let v = objc::send_f(m, v, "initWithFrame:", &[], &[b.x, b.y, b.width, b.height])?;
    objc::send(m, obj, "setView:", &[v])?;
    objc::release(m, v)?;
    show_top(m, obj)
}

fn nav_view_will_layout(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    layout_stack(m, obj)
}

fn nav_view_controllers(m: &mut dyn Machine) -> Result<()> {
    let a = collections::array(&children(m.x(0)));
    ret(m, a)
}

fn nav_set_view_controllers(m: &mut dyn Machine) -> Result<()> {
    let (obj, a) = (m.x(0), m.x(2));
    let items = collections::items(a);
    set_stack(m, obj, &items)
}

fn nav_push(m: &mut dyn Machine) -> Result<()> {
    let (obj, c) = (m.x(0), m.x(2));
    let mut stack = children(obj);
    stack.retain(|&x| x != c);
    stack.push(c);
    set_stack(m, obj, &stack)
}

/// Pops down to `keep` controllers and returns the popped ones,
/// autoreleased.
fn pop_to(m: &mut dyn Machine, obj: Id, keep: usize) -> Result<Vec<Id>> {
    let stack = children(obj);
    let keep = keep.max(1).min(stack.len());
    let popped = stack[keep..].to_vec();
    for &c in &popped {
        objc::autorelease(objc::retain(c));
    }
    set_stack(m, obj, &stack[..keep])?;
    Ok(popped)
}

fn nav_pop(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let n = children(obj).len();
    let popped = if n > 1 {
        pop_to(m, obj, n - 1)?
    } else {
        vec![]
    };
    ret(m, popped.first().copied().unwrap_or(0))
}

fn nav_pop_to_root(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let popped = pop_to(m, obj, 1)?;
    let a = collections::array(&popped);
    ret(m, a)
}

fn nav_pop_to(m: &mut dyn Machine) -> Result<()> {
    let (obj, target) = (m.x(0), m.x(2));
    let Some(i) = children(obj).iter().position(|&c| c == target) else {
        return ret(m, 0);
    };
    let popped = pop_to(m, obj, i + 1)?;
    let a = collections::array(&popped);
    ret(m, a)
}

fn nav_top(m: &mut dyn Machine) -> Result<()> {
    let top = children(m.x(0)).last().copied().unwrap_or(0);
    ret(m, top)
}

fn nav_bar(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let b = bar(m, obj)?;
    ret(m, b)
}

fn nav_is_bar_hidden(m: &mut dyn Machine) -> Result<()> {
    let h = bar_hidden(m.x(0));
    ret_bool(m, h)
}

fn nav_set_bar_hidden(m: &mut dyn Machine) -> Result<()> {
    let (obj, hidden) = (m.x(0), bool_arg(m, 2));
    if hidden == bar_hidden(obj) {
        return Ok(());
    }
    props::set_raw(obj, "_navigationBarHidden", hidden as u64);
    show_top(m, obj)
}

fn nav_set_toolbar_hidden(m: &mut dyn Machine) -> Result<()> {
    let (obj, hidden) = (m.x(0), bool_arg(m, 2));
    if hidden == toolbar_hidden(obj) {
        return Ok(());
    }
    props::set_raw(obj, "_toolbarShown", !hidden as u64);
    show_top(m, obj)
}

/// `setToolbarItems:animated:`: keeps a copy, and puts them in the
/// navigation controller's toolbar when this controller is on top.
fn vc_set_toolbar_items(m: &mut dyn Machine) -> Result<()> {
    let (obj, items) = (m.x(0), m.x(2));
    let copy = if items != 0 {
        objc::send(m, items, "copy", &[])?
    } else {
        0
    };
    props::set_object(m, obj, "_toolbarItems", copy)?;
    objc::release(m, copy)?;
    let nav = ancestor(vc(obj, |c| c.parent), "UINavigationController");
    if nav != 0 && children(nav).last() == Some(&obj) {
        sync_toolbar_items(m, nav)?;
    }
    Ok(())
}

pub(crate) fn setup() {
    use objc::add_method as im;
    let Some(vc_cls) = objc::class_named("UIViewController") else {
        return;
    };
    let nsobject = objc::class_named("NSObject");

    for (sel, f) in [
        (
            "addChildViewController:",
            (|m: &mut dyn Machine| {
                let (p, c) = (m.x(0), m.x(2));
                add_child(m, p, c)
            }) as HostFn,
        ),
        ("removeFromParentViewController", |m| {
            let c = m.x(0);
            remove_from_parent(m, c)
        }),
        ("willMoveToParentViewController:", nothing),
        ("didMoveToParentViewController:", nothing),
        ("childViewControllers", |m| {
            let a = collections::array(&children(m.x(0)));
            ret(m, a)
        }),
        ("parentViewController", |m| {
            let p = vc(m.x(0), |c| c.parent);
            ret(m, p)
        }),
        ("navigationController", |m| {
            let start = vc(m.x(0), |c| c.parent);
            ret(m, ancestor(start, "UINavigationController"))
        }),
        ("tabBarController", |m| {
            let start = vc(m.x(0), |c| c.parent);
            ret(m, ancestor(start, "UITabBarController"))
        }),
        ("splitViewController", |m| {
            let start = vc(m.x(0), |c| c.parent);
            ret(m, ancestor(start, "UISplitViewController"))
        }),
        ("navigationItem", navigation_item),
        ("transitionCoordinator", zero),
        ("isMovingToParentViewController", zero),
        ("isMovingFromParentViewController", zero),
        ("isBeingPresented", zero),
        ("isBeingDismissed", zero),
    ] {
        im(vc_cls, sel, f);
    }
    props::scalars(
        vc_cls,
        &[
            ("hidesBottomBarWhenPushed", 0),
            ("isModalInPresentation", 0),
            // UIModalPresentationAutomatic and UIModalTransitionStyleCoverVertical.
            ("modalPresentationStyle", (-2i64) as u64),
            ("modalTransitionStyle", 0),
            ("definesPresentationContext", 0),
            ("providesPresentationContextTransitionStyle", 0),
            // UIRectEdgeAll.
            ("edgesForExtendedLayout", 15),
            ("extendedLayoutIncludesOpaqueBars", 0),
            ("modalPresentationCapturesStatusBarAppearance", 0),
            // Weak, like UIKit's.
            ("transitioningDelegate", 0),
        ],
    );
    props::objects(vc_cls, &["_toolbarItems", "_editButtonItem"]);
    // Editing: the flag, and an Edit button that toggles it.
    props::scalars(vc_cls, &[("isEditing", 0)]);
    im(vc_cls, "setEditing:", |m| {
        let (obj, on) = (m.x(0), m.x(2) & 0xff);
        objc::send(m, obj, "setEditing:animated:", &[on, 0]).map(drop)
    });
    im(vc_cls, "setEditing:animated:", |m| {
        let obj = m.x(0);
        let on = super::bool_arg(m, 2);
        props::set_raw(obj, "isEditing", on as u64);
        let item = props::get(obj, "_editButtonItem");
        if item != 0 {
            // UIBarButtonSystemItemDone while editing, Edit otherwise,
            // stored plus one as the toolbar code reads it.
            props::set_raw(item, "_systemItem", if on { 1 } else { 3 });
            props::set_raw(item, "style", if on { 2 } else { 0 });
        }
        Ok(())
    });
    im(vc_cls, "editButtonItem", |m| {
        let obj = m.x(0);
        let mut item = props::get(obj, "_editButtonItem");
        if item == 0 {
            let cls = objc::class_named("UIBarButtonItem").unwrap_or(0);
            item = objc::send(m, cls, "alloc", &[])?;
            // UIBarButtonSystemItemEdit, targeting the controller.
            let toggle = objc::sel("_cerise_toggleEditing:");
            item = objc::send(
                m,
                item,
                "initWithBarButtonSystemItem:target:action:",
                &[2, obj, toggle],
            )?;
            props::set_object(m, obj, "_editButtonItem", item)?;
            objc::release(m, item)?;
        }
        ret(m, item)
    });
    im(vc_cls, "_cerise_toggleEditing:", |m| {
        let obj = m.x(0);
        let on = props::get(obj, "isEditing") & 0xff == 0;
        objc::send(m, obj, "setEditing:animated:", &[on as u64, 1]).map(drop)
    });
    im(vc_cls, "additionalSafeAreaInsets", |m| {
        let obj = m.x(0);
        for (n, k) in view::ADDITIONAL_INSET_KEYS.into_iter().enumerate() {
            m.set_d(n, props::get_f64(obj, k));
        }
        Ok(())
    });
    im(vc_cls, "setAdditionalSafeAreaInsets:", |m| {
        let obj = m.x(0);
        let insets = [m.d(0), m.d(1), m.d(2), m.d(3)];
        for (k, v) in view::ADDITIONAL_INSET_KEYS.into_iter().zip(insets) {
            props::set_raw(obj, k, v.to_bits());
        }
        safe_area_changed(m, obj)
    });
    im(vc_cls, "viewSafeAreaInsetsDidChange", nothing);
    // `preferredContentSize`: the size a popover or a container should
    // give the controller's view. Setting it tells the parent, as
    // UIKit's `UIContentContainer` does.
    im(vc_cls, "preferredContentSize", |m| {
        let obj = m.x(0);
        m.set_d(0, props::get_f64(obj, "_preferredContentW"));
        m.set_d(1, props::get_f64(obj, "_preferredContentH"));
        Ok(())
    });
    im(vc_cls, "setPreferredContentSize:", |m| {
        let (obj, w, h) = (m.x(0), m.d(0), m.d(1));
        let old = (
            props::get_f64(obj, "_preferredContentW"),
            props::get_f64(obj, "_preferredContentH"),
        );
        props::set_raw(obj, "_preferredContentW", w.to_bits());
        props::set_raw(obj, "_preferredContentH", h.to_bits());
        if old == (w, h) {
            return Ok(());
        }
        super::presentation::preferred_size_changed(m, obj)?;
        let parent = objc::send(m, obj, "parentViewController", &[])?;
        if parent != 0 {
            objc::send_if_responds(
                m,
                parent,
                "preferredContentSizeDidChangeForChildContentContainer:",
                &[obj],
            )?;
        }
        Ok(())
    });
    for sel in [
        "preferredContentSizeDidChangeForChildContentContainer:",
        "systemLayoutFittingSizeDidChangeForChildContentContainer:",
    ] {
        im(vc_cls, sel, nothing);
    }
    im(vc_cls, "toolbarItems", |m| {
        let v = props::get(m.x(0), "_toolbarItems");
        ret(m, v)
    });
    im(vc_cls, "setToolbarItems:", vc_set_toolbar_items);
    im(vc_cls, "setToolbarItems:animated:", vc_set_toolbar_items);
    im(vc_cls, "setModalInPresentation:", |m| {
        props::set_raw(m.x(0), "isModalInPresentation", bool_arg(m, 2) as u64);
        Ok(())
    });
    for (sel, f) in [
        (
            // UIInterfaceOrientationMaskAllButUpsideDown, the iPhone default.
            "supportedInterfaceOrientations",
            (|m: &mut dyn Machine| ret(m, 26)) as HostFn,
        ),
        // UIInterfaceOrientationPortrait.
        ("preferredInterfaceOrientationForPresentation", |m| {
            ret(m, 1)
        }),
        ("shouldAutorotate", |m| ret_bool(m, true)),
        ("setNeedsUpdateOfSupportedInterfaceOrientations", nothing),
        ("setNeedsUpdateOfPrefersPointerLocked", nothing),
        ("childViewControllerForHomeIndicatorAutoHidden", zero),
        (
            "childViewControllerForScreenEdgesDeferringSystemGestures",
            zero,
        ),
        ("childViewControllerForPointerLock", zero),
        ("preferredScreenEdgesDeferringSystemGestures", zero),
    ] {
        im(vc_cls, sel, f);
    }
    for sel in [
        "presentationController",
        "sheetPresentationController",
        "popoverPresentationController",
    ] {
        im(vc_cls, sel, zero);
    }

    let item = objc::class_named("UINavigationItem")
        .unwrap_or_else(|| objc::define_class("UINavigationItem", nsobject, false));
    define_item(item);
    setup_palette(item);

    let nav = objc::define_class("UINavigationController", Some(vc_cls), true);
    let nav_methods: [(&str, HostFn); 29] = [
        ("initWithNibName:bundle:", nav_init_with_nib),
        (
            "initWithNavigationBarClass:toolbarClass:",
            nav_init_with_bar_class,
        ),
        ("initWithRootViewController:", nav_init_with_root),
        ("loadView", nav_load_view),
        ("viewWillLayoutSubviews", nav_view_will_layout),
        ("viewControllers", nav_view_controllers),
        ("setViewControllers:", nav_set_view_controllers),
        ("setViewControllers:animated:", nav_set_view_controllers),
        ("pushViewController:animated:", nav_push),
        ("showViewController:sender:", nav_push),
        ("popViewControllerAnimated:", nav_pop),
        ("popToRootViewControllerAnimated:", nav_pop_to_root),
        ("popToViewController:animated:", nav_pop_to),
        ("topViewController", nav_top),
        ("visibleViewController", nav_top),
        ("childViewControllerForStatusBarStyle", nav_top),
        ("childViewControllerForStatusBarHidden", nav_top),
        ("navigationBar", nav_bar),
        ("isNavigationBarHidden", nav_is_bar_hidden),
        ("setNavigationBarHidden:", nav_set_bar_hidden),
        ("setNavigationBarHidden:animated:", nav_set_bar_hidden),
        ("toolbar", |m| {
            let obj = m.x(0);
            let t = toolbar(m, obj)?;
            ret(m, t)
        }),
        ("isToolbarHidden", |m| {
            let h = toolbar_hidden(m.x(0));
            ret_bool(m, h)
        }),
        ("setToolbarHidden:", nav_set_toolbar_hidden),
        ("setToolbarHidden:animated:", nav_set_toolbar_hidden),
        ("interactivePopGestureRecognizer", zero),
        ("interactiveContentPopGestureRecognizer", zero),
        ("barHideOnTapGestureRecognizer", zero),
        ("barHideOnSwipeGestureRecognizer", zero),
    ];
    for (sel, f) in nav_methods {
        im(nav, sel, f);
    }
    // Weak, like UIKit's.
    props::scalars(
        nav,
        &[
            ("delegate", 0),
            ("hidesBarsOnSwipe", 0),
            ("hidesBarsOnTap", 0),
            ("hidesBarsWhenKeyboardAppears", 0),
            ("hidesBarsWhenVerticallyCompact", 0),
        ],
    );
}

/// `UINavigationItem`: what a controller shows in the bar. Stored only.
fn define_item(item: Class) {
    use objc::add_method as im;
    props::objects(
        item,
        &[
            "titleView",
            "leftBarButtonItem",
            "rightBarButtonItem",
            "backBarButtonItem",
            "searchController",
            "standardAppearance",
            "scrollEdgeAppearance",
            "compactAppearance",
            "compactScrollEdgeAppearance",
            "backAction",
            "pinnedTrailingGroup",
            "subtitleView",
            "largeSubtitleView",
            "documentProperties",
            "additionalOverflowItems",
        ],
    );
    props::copies(
        item,
        &[
            "title",
            "prompt",
            "backButtonTitle",
            "leftBarButtonItems",
            "rightBarButtonItems",
            "attributedTitle",
            "largeTitle",
            "subtitle",
            "attributedSubtitle",
            "largeSubtitle",
            "largeAttributedSubtitle",
            "centerItemGroups",
            "leadingItemGroups",
            "trailingItemGroups",
            "customizationIdentifier",
            "titleMenuProvider",
        ],
    );
    props::scalars(
        item,
        &[
            ("hidesBackButton", 0),
            ("leftItemsSupplementBackButton", 0),
            ("largeTitleDisplayMode", 0),
            ("backButtonDisplayMode", 0),
            ("hidesSearchBarWhenScrolling", 1),
            ("preferredSearchBarPlacement", 0),
            ("style", 0),
            ("titleAlignment", 0),
            ("verticalBarCompressionBehavior", 0),
            ("navigationBarMinimization", 0),
            ("searchBarPlacement", 0),
            ("searchBarPlacementAllowsExternalIntegration", 0),
            ("searchBarPlacementAllowsToolbarIntegration", 0),
            // Weak, like UIKit's.
            ("overflowPresentationSource", 0),
            ("renameDelegate", 0),
        ],
    );
    im(item, "setHidesBackButton:animated:", |m| {
        let (obj, v) = (m.x(0), m.x(2));
        objc::send(m, obj, "setHidesBackButton:", &[v]).map(|_| ())
    });
    im(item, "setLeftBarButtonItem:animated:", |m| {
        let (obj, v) = (m.x(0), m.x(2));
        objc::send(m, obj, "setLeftBarButtonItem:", &[v]).map(|_| ())
    });
    im(item, "setRightBarButtonItem:animated:", |m| {
        let (obj, v) = (m.x(0), m.x(2));
        objc::send(m, obj, "setRightBarButtonItem:", &[v]).map(|_| ())
    });
    im(item, "setLeftBarButtonItems:animated:", |m| {
        let (obj, v) = (m.x(0), m.x(2));
        objc::send(m, obj, "setLeftBarButtonItems:", &[v]).map(|_| ())
    });
    im(item, "setRightBarButtonItems:animated:", |m| {
        let (obj, v) = (m.x(0), m.x(2));
        objc::send(m, obj, "setRightBarButtonItems:", &[v]).map(|_| ())
    });
    im(item, "initWithTitle:", |m| {
        let (obj, t) = (m.x(0), m.x(2));
        let obj = objc::send(m, obj, "init", &[])?;
        objc::send(m, obj, "setTitle:", &[t])?;
        ret(m, obj)
    });
}

// ---- Animations --------------------------------------------------------------

/// Runs an animation's changes at once and reports it finished: views have
/// no animations yet, so they show the end state on the next frame.
fn animate(m: &mut dyn Machine, animations: u64, completion: u64) -> Result<()> {
    if animations != 0 {
        crate::blocks::invoke(m, animations, &[])?;
    }
    if completion != 0 {
        crate::blocks::invoke(m, completion, &[1])?;
    }
    Ok(())
}

pub(crate) fn setup_animations() {
    use objc::add_class_method as cm;
    let view_cls = view::view_class();
    for (sel, f) in [
        (
            "animateWithDuration:animations:",
            (|m: &mut dyn Machine| {
                let a = m.x(2);
                animate(m, a, 0)
            }) as HostFn,
        ),
        ("animateWithDuration:animations:completion:", |m| {
            let (a, c) = (m.x(2), m.x(3));
            animate(m, a, c)
        }),
        ("animateWithDuration:delay:options:animations:completion:", |m| {
            let (a, c) = (m.x(3), m.x(4));
            animate(m, a, c)
        }),
        (
            "animateWithDuration:delay:usingSpringWithDamping:initialSpringVelocity:options:animations:completion:",
            |m| {
                let (a, c) = (m.x(3), m.x(4));
                animate(m, a, c)
            },
        ),
        ("animateKeyframesWithDuration:delay:options:animations:completion:", |m| {
            let (a, c) = (m.x(3), m.x(4));
            animate(m, a, c)
        }),
        ("addKeyframeWithRelativeStartTime:relativeDuration:animations:", |m| {
            let a = m.x(2);
            animate(m, a, 0)
        }),
        ("transitionWithView:duration:options:animations:completion:", |m| {
            let (a, c) = (m.x(4), m.x(5));
            animate(m, a, c)
        }),
        ("performWithoutAnimation:", |m| {
            let a = m.x(2);
            animate(m, a, 0)
        }),
        ("setAnimationsEnabled:", nothing),
        ("areAnimationsEnabled", |m| ret_bool(m, true)),
        ("inheritedAnimationDuration", |m| {
            m.set_d(0, 0.0);
            Ok(())
        }),
    ] {
        cm(view_cls, sel, f);
    }
}

// ---- UIPageViewController ----------------------------------------------------

/// The scroll view a page view controller shows its pages in, as UIKit's
/// does (apps find it among the view's subviews).
fn page_scroll_view(m: &mut dyn Machine, obj: Id) -> Result<Id> {
    let existing = props::get(obj, "_pageScrollView");
    if existing != 0 {
        return Ok(existing);
    }
    let v = view::load_view(m, obj)?;
    let b = view(v, |d| d.frame);
    let cls = objc::class_named("UIScrollView").unwrap_or_else(view::view_class);
    let s = objc::send(m, cls, "alloc", &[])?;
    let s = objc::send_f(m, s, "initWithFrame:", &[], &[0.0, 0.0, b.width, b.height])?;
    // Flexible width and height.
    view(s, |d| d.autoresizing = 2 | 16);
    objc::send_if_responds(m, s, "setPagingEnabled:", &[1])?;
    objc::send_if_responds(m, s, "setShowsHorizontalScrollIndicator:", &[0])?;
    objc::send_if_responds(m, s, "setShowsVerticalScrollIndicator:", &[0])?;
    // The pages lay out their own safe areas; the pager itself never
    // shifts them (UIContentInsetAdjustmentNever).
    objc::send_if_responds(m, s, "setContentInsetAdjustmentBehavior:", &[2])?;
    props::set_object(m, obj, "_pageScrollView", s)?;
    objc::release(m, s)?;
    view::add_subview(m, v, s)?;
    Ok(s)
}

/// Shows `pages` (one, or two side by side when double-sided) in place
/// of the current ones, as children of the page view controller.
fn set_pages(m: &mut dyn Machine, obj: Id, pages: &[Id]) -> Result<()> {
    let scroll = page_scroll_view(m, obj)?;
    let old = collections::items(props::get(obj, "_pages"));
    for &c in old.iter().filter(|c| !pages.contains(c)) {
        objc::send(m, c, "willMoveToParentViewController:", &[0])?;
        let v = vc(c, |d| d.view);
        if v != 0 && view(v, |d| d.superview) == scroll {
            view::remove_from_superview(m, v)?;
        }
        remove_from_parent(m, c)?;
    }
    let b = view(scroll, |d| d.frame);
    let w = b.width / pages.len().max(1) as f64;
    for (i, &c) in pages.iter().enumerate() {
        let fresh = !old.contains(&c);
        if fresh {
            add_child(m, obj, c)?;
        }
        let v = view::load_view(m, c)?;
        objc::send_f(m, v, "setFrame:", &[], &[w * i as f64, 0.0, w, b.height])?;
        view(v, |d| d.autoresizing = 2 | 16);
        view::add_subview(m, scroll, v)?;
        if fresh {
            objc::send(m, c, "didMoveToParentViewController:", &[obj])?;
            if objc::is_kind_of(view::window_of(v), "UIWindow") {
                view::will_appear(m, c)?;
            }
        }
    }
    let arr = collections::array(pages);
    props::set_object(m, obj, "_pages", arr)
}

pub(crate) fn setup_page_view_controller() {
    use objc::add_method as im;
    let Some(vc_cls) = objc::class_named("UIViewController") else {
        return;
    };
    let cls = objc::class_named("UIPageViewController")
        .unwrap_or_else(|| objc::define_class("UIPageViewController", Some(vc_cls), true));
    props::scalars(
        cls,
        &[
            // UIPageViewControllerTransitionStylePageCurl.
            ("transitionStyle", 0),
            ("navigationOrientation", 0),
            // UIPageViewControllerSpineLocationNone.
            ("spineLocation", 0),
            ("isDoubleSided", 0),
            // Weak, like UIKit's.
            ("dataSource", 0),
            ("delegate", 0),
        ],
    );
    props::objects(cls, &["_pages", "_pageScrollView", "_options"]);
    for (sel, f) in [
        (
            "initWithTransitionStyle:navigationOrientation:options:",
            (|m: &mut dyn Machine| {
                let (obj, style, orientation, options) = (m.x(0), m.x(2), m.x(3), m.x(4));
                // UIViewController's own initializer, not sent to a
                // subclass that may not have inherited it.
                let vc = objc::class_named("UIViewController").unwrap_or(0);
                let obj = objc::send_super(m, obj, vc, "initWithNibName:bundle:", &[0, 0], &[])?;
                if obj != 0 {
                    props::set_raw(obj, "transitionStyle", style);
                    props::set_raw(obj, "navigationOrientation", orientation);
                    // A page curl's spine is at the leading edge
                    // (UIPageViewControllerSpineLocationMin).
                    props::set_raw(obj, "spineLocation", if style == 0 { 1 } else { 0 });
                    props::set_object(m, obj, "_options", options)?;
                }
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithNibName:bundle:", |m| {
            let obj = m.x(0);
            let vc = objc::class_named("UIViewController").unwrap_or(0);
            let obj = objc::send_super(m, obj, vc, "initWithNibName:bundle:", &[0, 0], &[])?;
            if obj != 0 {
                props::set_raw(obj, "transitionStyle", 1);
            }
            ret(m, obj)
        }),
        ("viewDidLoad", |m| {
            let obj = m.x(0);
            let vc = objc::class_named("UIViewController").unwrap_or(0);
            objc::send_super(m, obj, vc, "viewDidLoad", &[], &[])?;
            page_scroll_view(m, obj).map(drop)
        }),
        ("viewControllers", |m| {
            let v = props::get(m.x(0), "_pages");
            let v = if v != 0 { v } else { collections::array(&[]) };
            ret(m, v)
        }),
        ("setViewControllers:direction:animated:completion:", |m| {
            let (obj, list, done) = (m.x(0), m.x(2), m.x(5));
            let pages = collections::items(list);
            set_pages(m, obj, &pages)?;
            if done != 0 {
                crate::blocks::invoke(m, done, &[1])?;
            }
            Ok(())
        }),
        ("setDoubleSided:", |m| {
            let v = bool_arg(m, 2) as u64;
            props::set_raw(m.x(0), "isDoubleSided", v);
            Ok(())
        }),
        ("gestureRecognizers", |m| {
            let a = collections::array(&[]);
            ret(m, a)
        }),
    ] {
        im(cls, sel, f);
    }
}

// ---- UIArrangementViewController ---------------------------------------------

/// The placements' keys: UIArrangementViewControllerViewPlacementPrimary
/// (1) and ...Secondary (2).
fn placement_key(placement: u64) -> Option<&'static str> {
    match placement {
        1 => Some("_primary"),
        2 => Some("_secondary"),
        _ => None,
    }
}

/// Whether the arrangement shows its secondary controller: only with a
/// regular width. On an iPhone, as in the Simulator, the primary fills the
/// controller's view and the secondary is hidden.
fn shows_secondary() -> bool {
    crate::env::device().width >= 600.0
}

/// Shows the primary controller's view filling the arrangement's, once its
/// view is loaded.
fn show_primary(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let own = vc(obj, |c| c.view);
    let primary = props::get(obj, "_primary");
    if own == 0 || primary == 0 {
        return Ok(());
    }
    let v = view::load_view(m, primary)?;
    if view(v, |d| d.superview) != own {
        let f = view(own, |d| d.frame);
        objc::send_f(m, v, "setFrame:", &[], &[0.0, 0.0, f.width, f.height])?;
        // UIViewAutoresizingFlexibleWidth | FlexibleHeight.
        objc::send(m, v, "setAutoresizingMask:", &[18])?;
        view::add_subview(m, own, v)?;
    }
    Ok(())
}

fn arrangement_set(m: &mut dyn Machine, obj: Id, child: Id, placement: u64) -> Result<()> {
    let Some(key) = placement_key(placement) else {
        return Ok(());
    };
    let old = props::get(obj, key);
    if old == child {
        return Ok(());
    }
    if old != 0 {
        let v = vc(old, |c| c.view);
        if v != 0 {
            view::remove_from_superview(m, v)?;
        }
        objc::send(m, old, "willMoveToParentViewController:", &[0])?;
        remove_from_parent(m, old)?;
    }
    props::set_object(m, obj, key, child)?;
    if child != 0 {
        add_child(m, obj, child)?;
        objc::send(m, child, "didMoveToParentViewController:", &[obj])?;
    }
    show_primary(m, obj)
}

/// `UIArrangementViewController` (iOS 27.1) and its arrangements: a
/// container of a primary and a secondary controller. The arrangements an
/// app gives it are kept; on an iPhone's compact width the primary fills
/// the view and the secondary is hidden, which `stateForPlacement:` says.
pub(crate) fn setup_arrangement_view_controller() {
    use objc::{add_class_method as cm, add_method as im};
    let (Some(vc_cls), Some(nsobject)) = (
        objc::class_named("UIViewController"),
        objc::class_named("NSObject"),
    ) else {
        return;
    };
    let class = |name: &str, sup: Class| {
        objc::class_named(name).unwrap_or_else(|| objc::define_class(name, Some(sup), true))
    };
    let cls = class("UIArrangementViewController", vc_cls);
    props::objects(cls, &["_primary", "_secondary", "_arrangement"]);
    for (sel, f) in [
        (
            "setViewController:forPlacement:",
            (|m: &mut dyn Machine| {
                let (obj, child, placement) = (m.x(0), m.x(2), m.x(3));
                arrangement_set(m, obj, child, placement)
            }) as HostFn,
        ),
        ("setViewController:forPlacement:animated:", |m| {
            let (obj, child, placement) = (m.x(0), m.x(2), m.x(3));
            arrangement_set(m, obj, child, placement)
        }),
        ("viewControllerForPlacement:", |m| {
            let (obj, placement) = (m.x(0), m.x(2));
            let c = placement_key(placement).map_or(0, |k| props::get(obj, k));
            ret(m, c)
        }),
        ("placementForViewController:", |m| {
            let (obj, child) = (m.x(0), m.x(2));
            let p = if child != 0 && props::get(obj, "_primary") == child {
                1
            } else if child != 0 && props::get(obj, "_secondary") == child {
                2
            } else {
                0
            };
            ret(m, p)
        }),
        ("stateForPlacement:", |m| {
            let (obj, placement) = (m.x(0), m.x(2));
            let Some(key) = placement_key(placement) else {
                return ret(m, 0);
            };
            if props::get(obj, key) == 0 {
                return ret(m, 0);
            }
            let cls = objc::class_named("UIArrangementViewState").unwrap_or(0);
            let state = objc::create_instance(cls);
            let hidden = placement == 2 && !shows_secondary();
            props::set_raw(state, "isHidden", hidden as u64);
            ret(m, objc::autorelease(state))
        }),
        ("updateArrangement:", |m| {
            let (obj, a) = (m.x(0), m.x(2));
            props::set_object(m, obj, "_arrangement", a)
        }),
        ("updateArrangement:animated:", |m| {
            let (obj, a) = (m.x(0), m.x(2));
            props::set_object(m, obj, "_arrangement", a)
        }),
        ("viewDidLoad", |m| {
            let obj = m.x(0);
            let vc = objc::class_named("UIViewController").unwrap_or(0);
            objc::send_super(m, obj, vc, "viewDidLoad", &[], &[])?;
            show_primary(m, obj)
        }),
        // The primary fills the view at each layout.
        ("viewWillLayoutSubviews", |m| {
            let obj = m.x(0);
            let (own, primary) = (vc(obj, |c| c.view), props::get(obj, "_primary"));
            let v = if primary == 0 {
                0
            } else {
                vc(primary, |c| c.view)
            };
            if own != 0 && v != 0 && view(v, |d| d.superview) == own {
                let f = view(own, |d| d.frame);
                objc::send_f(m, v, "setFrame:", &[], &[0.0, 0.0, f.width, f.height])?;
            }
            Ok(())
        }),
    ] {
        im(cls, sel, f);
    }

    let state = class("UIArrangementViewState", nsobject);
    props::scalars(state, &[("isHidden", 0), ("splitAxis", 0), ("zIndex", 0)]);
    im(state, "copyWithZone:", |m| {
        let o = objc::retain(m.x(0));
        ret(m, o)
    });

    let arrangement = class("UIArrangement", nsobject);
    im(arrangement, "copyWithZone:", |m| {
        let o = objc::retain(m.x(0));
        ret(m, o)
    });
    for (props_name, name, maker) in [
        (
            "UISplitArrangementViewProperties",
            "UISplitArrangement",
            "splitArrangement",
        ),
        (
            "UIOverlayArrangementViewProperties",
            "UIOverlayArrangement",
            "overlayArrangement",
        ),
    ] {
        let p = class(props_name, nsobject);
        props::scalars(p, &[("layoutPriority", 0), ("edge", 0)]);
        im(p, "copyWithZone:", |m| {
            let o = objc::retain(m.x(0));
            ret(m, o)
        });
        let a = class(name, arrangement);
        props::scalars(a, &[("axes", 0)]);
        props::objects(a, &["_defaultViewProperties"]);
        cm(a, maker, |m| {
            let cls = m.x(0);
            let o = objc::send(m, cls, "new", &[])?;
            ret(m, objc::autorelease(o))
        });
        im(a, "defaultViewProperties", |m| {
            let obj = m.x(0);
            let mut p = props::get(obj, "_defaultViewProperties");
            if p == 0 {
                let name = if objc::is_kind_of(obj, "UISplitArrangement") {
                    "UISplitArrangementViewProperties"
                } else {
                    "UIOverlayArrangementViewProperties"
                };
                let cls = objc::class_named(name).unwrap_or(0);
                p = objc::send(m, cls, "new", &[])?;
                props::set_object(m, obj, "_defaultViewProperties", p)?;
                objc::release(m, p)?;
            }
            ret(m, p)
        });
        im(a, "setViewProperties:forPlacement:", |m| {
            let (obj, p, placement) = (m.x(0), m.x(2), m.x(3));
            props::set_object(m, obj, &format!("_viewProperties{placement}"), p)
        });
    }
}
