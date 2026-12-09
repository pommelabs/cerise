//! A navigation bar's content: the top item's title (or title view) in the
//! middle, its left items (or a back button when the stack below it is
//! deeper than one) at the leading edge and its right items at the
//! trailing edge.
//!
//! Sources: Apple's public UINavigationBar, UINavigationItem and
//! UIViewController.title documentation
//! (developer.apple.com/documentation/uikit/uinavigationbar,
//! .../uinavigationitem, .../uiviewcontroller/title) for which items show
//! where; sizes are measured from iOS 26 Simulator screenshots.

use cerise_abi::{HostFn, Machine, Result};

use super::{parts, view};
use crate::foundation::{self, collections, props};
use crate::graphics::{Color, Rect};
use crate::objc::{self, Id};
use crate::text::{self, Face, Weight};

/// The glass capsules of a navigation bar's items are this tall.
pub(crate) const ITEM_HEIGHT: f64 = 44.0;
/// From the bar's edges to its outermost items.
const EDGE_MARGIN: f64 = 16.0;
/// Between neighbouring items on one side.
const ITEM_SPACING: f64 = 8.0;
/// Neighbouring plain items share one glass capsule, 14pt apart in it, and
/// a shared capsule keeps 12pt from the next glass shape (VLC's display
/// options and … buttons, then its search button, in the iOS 27.2
/// Simulator).
const GROUP_INNER_SPACING: f64 = 14.0;
const GROUP_SPACING: f64 = 12.0;
/// A title beside an integrated search button starts 12pt after the
/// leading items, instead of being centred (VLC's library tabs).
const LEADING_TITLE_GAP: f64 = 12.0;
/// UIBarButtonSystemItemSearch, UIBarButtonSystemItemClose.
const SYSTEM_SEARCH: u64 = 12;
const SYSTEM_CLOSE: u64 = 24;
const TITLE_SIZE: f64 = 17.0;
/// A large title's row under the bar's, its text and where the text's
/// line starts in it (measured from the iOS 27.2 Simulator: VLC's
/// Settings title, 34pt bold, is centred 34pt into the 52pt row).
pub(crate) const LARGE_TITLE_HEIGHT: f64 = 52.0;
const LARGE_TITLE_SIZE: f64 = 34.0;
const LARGE_TITLE_TOP: f64 = 13.0;
const LARGE_TITLE_MARGIN: f64 = 16.0;

/// The bar's items and title sit in its top 44pt row; the bar is 10pt
/// taller below it (see containers.rs).
fn row_height(bar_height: f64) -> f64 {
    bar_height.min(ITEM_HEIGHT)
}

fn title_face() -> Face {
    Face::system(Weight::Semibold, TITLE_SIZE)
}

/// The item whose content the bar shows: the last of its items.
fn top_item(bar: Id) -> Id {
    collections::items(props::get(bar, "items"))
        .last()
        .copied()
        .unwrap_or(0)
}

/// An item's plural items, or its single one.
fn side_items(item: Id, plural: &str, single: &str) -> Vec<Id> {
    let many = collections::items(props::get(item, plural));
    let items = if many.is_empty() {
        let one = props::get(item, single);
        if one == 0 {
            vec![]
        } else {
            vec![one]
        }
    } else {
        many
    };
    items
        .into_iter()
        .filter(|&i| props::get(i, "isHidden") & 0xff == 0)
        .collect()
}

/// The bar's back button item, made once.
fn back_item(m: &mut dyn Machine, bar: Id) -> Result<Id> {
    let existing = props::get(bar, "_backItem");
    if existing != 0 {
        return Ok(existing);
    }
    let cls = objc::class_named("UIBarButtonItem").unwrap_or(0);
    let item = objc::send(m, cls, "new", &[])?;
    props::set_raw(item, "_isBack", 1);
    props::set_raw(item, "_navigationBar", bar);
    props::set_object(m, bar, "_backItem", item)?;
    objc::release(m, item)?;
    Ok(item)
}

/// The items at the leading edge: the top item's left items, with the
/// back button before them when there is an item to go back to.
fn left_items(m: &mut dyn Machine, bar: Id, top: Id) -> Result<Vec<Id>> {
    let mut left = side_items(top, "leftBarButtonItems", "leftBarButtonItem");
    let depth = collections::items(props::get(bar, "items")).len();
    let supplement = left.is_empty() || props::get(top, "leftItemsSupplementBackButton") != 0;
    if depth >= 2 && supplement && props::get(top, "hidesBackButton") & 0xff == 0 {
        left.insert(0, back_item(m, bar)?);
    }
    Ok(left)
}

/// An item the bar makes for a navigation item, kept on it under `key`.
fn made_item(m: &mut dyn Machine, top: Id, key: &str, system: Option<u64>) -> Result<Id> {
    let existing = props::get(top, key);
    if existing != 0 {
        return Ok(existing);
    }
    let cls = objc::class_named("UIBarButtonItem").unwrap_or(0);
    let item = objc::send(m, cls, "alloc", &[])?;
    let item = match system {
        Some(s) => objc::send(
            m,
            item,
            "initWithBarButtonSystemItem:target:action:",
            &[s, 0, 0],
        )?,
        None => {
            let image_cls = objc::class_named("UIImage").unwrap_or(0);
            let name = foundation::string("ellipsis");
            let image = objc::send(m, image_cls, "systemImageNamed:", &[name])?;
            objc::send(
                m,
                item,
                "initWithImage:style:target:action:",
                &[image, 0, 0, 0],
            )?
        }
    };
    props::set_object(m, top, key, item)?;
    objc::release(m, item)?;
    Ok(item)
}

/// Whether the item's search controller shows as a button in the bar:
/// iOS 26's integrated placements (anything but automatic, inline and
/// stacked).
fn integrated_search(top: Id) -> bool {
    props::get(top, "searchController") != 0
        && !matches!(props::get(top, "preferredSearchBarPlacement"), 0..=2)
}

/// The trailing items, outermost first, in groups that share a glass
/// capsule: the integrated search button alone, then the overflow button
/// for `additionalOverflowItems` and the right items, neighbouring plain
/// ones together.
fn right_groups(m: &mut dyn Machine, top: Id) -> Result<Vec<Vec<Id>>> {
    let mut groups: Vec<Vec<Id>> = Vec::new();
    if integrated_search(top) {
        let item = made_item(m, top, "_cerise_searchItem", Some(SYSTEM_SEARCH))?;
        // The button activates the item's search controller.
        let sc = props::get(top, "searchController");
        objc::send(m, item, "setTarget:", &[sc])?;
        objc::send(
            m,
            item,
            "setAction:",
            &[objc::sel("_ceriseActivateSearch:")],
        )?;
        groups.push(vec![item]);
    }
    let mut plain: Vec<Id> = Vec::new();
    let overflow = props::get(top, "additionalOverflowItems");
    if overflow != 0 {
        let item = made_item(m, top, "_cerise_overflowItem", None)?;
        props::set_raw(item, "_overflowElement", overflow);
        plain.push(item);
    }
    for item in side_items(top, "rightBarButtonItems", "rightBarButtonItem") {
        let alone = props::get(item, "customView") != 0 || props::get(item, "style") == 2;
        if alone {
            if !plain.is_empty() {
                groups.push(std::mem::take(&mut plain));
            }
            groups.push(vec![item]);
        } else {
            plain.push(item);
        }
    }
    if !plain.is_empty() {
        groups.push(plain);
    }
    Ok(groups)
}

/// The glass views behind the bar's groups of items: `n` of them, made or
/// reused, and the rest taken off the bar.
fn group_views(m: &mut dyn Machine, bar: Id, n: usize) -> Result<Vec<Id>> {
    let mut views = Vec::new();
    for i in 0.. {
        let key = format!("_cerise_group{i}");
        let mut v = props::get(bar, &key);
        if i >= n {
            if v == 0 {
                break;
            }
            if view::view(v, |d| d.superview) == bar {
                view::remove_from_superview(m, v)?;
            }
            continue;
        }
        if v == 0 {
            let cls = objc::class_named("_CeriseBarGroupView").unwrap_or_else(view::view_class);
            v = objc::send(m, cls, "alloc", &[])?;
            v = objc::send_f(m, v, "initWithFrame:", &[], &[0.0; 4])?;
            props::set_object(m, bar, &key, v)?;
            objc::release(m, v)?;
        }
        if view::view(v, |d| d.superview) != bar {
            objc::send(m, bar, "insertSubview:atIndex:", &[v, 0])?;
        }
        views.push(v);
    }
    Ok(views)
}

/// The item's search controller while it is active, else 0.
fn active_search(top: Id) -> Id {
    let sc = props::get(top, "searchController");
    if sc != 0 && props::get(sc, "isActive") != 0 {
        sc
    } else {
        0
    }
}

/// An active search controller's field fills the bar, as in the iOS 27.2
/// Simulator (VLC's library tabs after their search button): the item's
/// own items fold into a … button at the leading edge, a close button
/// takes the trailing edge, and the search bar sits in a glass capsule
/// between them, 12pt from each.
fn layout_search(m: &mut dyn Machine, bar: Id, top: Id, sc: Id) -> Result<()> {
    let overflow = made_item(m, top, "_cerise_searchOverflowItem", None)?;
    let close = made_item(m, top, "_cerise_searchCloseItem", Some(SYSTEM_CLOSE))?;
    objc::send(m, close, "setTarget:", &[sc])?;
    objc::send(m, close, "setAction:", &[objc::sel("_ceriseCloseSearch:")])?;
    let views = super::toolbar::sync_views(m, bar, &[overflow, close])?;
    let w = view::view(bar, |d| d.frame.width);
    let h = view::view(bar, |d| row_height(d.frame.height));
    let y = ((h - ITEM_HEIGHT) / 2.0).round();
    let side = ITEM_HEIGHT;
    view::set_frame(m, views[0], Rect::new(EDGE_MARGIN, y, side, side))?;
    view::set_frame(
        m,
        views[1],
        Rect::new(w - EDGE_MARGIN - side, y, side, side),
    )?;
    let x = EDGE_MARGIN + side + GROUP_SPACING;
    let field = Rect::new(x, y, (w - 2.0 * x).max(0.0), ITEM_HEIGHT);
    let backs = group_views(m, bar, 1)?;
    view::set_frame(m, backs[0], field)?;
    let shown = props::get(bar, "_titleView");
    if shown != 0 && view::view(shown, |d| d.superview) == bar {
        view::remove_from_superview(m, shown)?;
    }
    props::set_object(m, bar, "_titleView", 0)?;
    let sb = objc::send(m, sc, "searchBar", &[])?;
    let old = props::get(bar, "_searchBar");
    if old != 0 && old != sb {
        take_search_bar(m, bar)?;
    }
    if sb != 0 {
        props::set_raw(sb, "_inNavigationBar", 1);
        if view::view(sb, |d| d.superview) != bar {
            view::add_subview(m, bar, sb)?;
        }
        props::set_object(m, bar, "_searchBar", sb)?;
        view::set_frame(m, sb, field)?;
    }
    props::set_raw(bar, "_titleAtLeading", 0);
    props::set_raw(bar, "_titleLeading", x.to_bits());
    props::set_raw(bar, "_titleTrailing", (w - x).to_bits());
    Ok(())
}

/// Takes an active search's bar back out of the navigation bar.
fn take_search_bar(m: &mut dyn Machine, bar: Id) -> Result<()> {
    let sb = props::get(bar, "_searchBar");
    if sb == 0 {
        return Ok(());
    }
    props::set_raw(sb, "_inNavigationBar", 0);
    if view::view(sb, |d| d.superview) == bar {
        view::remove_from_superview(m, sb)?;
    }
    props::set_object(m, bar, "_searchBar", 0)
}

/// Lays out the top item's content.
pub(crate) fn layout(m: &mut dyn Machine, bar: Id) -> Result<()> {
    let top = top_item(bar);
    if top != 0 {
        let sc = active_search(top);
        if sc != 0 {
            return layout_search(m, bar, top, sc);
        }
    }
    take_search_bar(m, bar)?;
    let (left, groups) = if top == 0 {
        (vec![], vec![])
    } else {
        (left_items(m, bar, top)?, right_groups(m, top)?)
    };
    let right: Vec<Id> = groups.iter().flatten().copied().collect();
    let all: Vec<Id> = left.iter().chain(&right).copied().collect();
    let views = super::toolbar::sync_views(m, bar, &all)?;
    let (w, h) = view::view(bar, |d| (d.frame.width, row_height(d.frame.height)));
    let height = ITEM_HEIGHT.min(h.max(0.0));

    let mut x = EDGE_MARGIN;
    for (&item, &v) in left.iter().zip(&views) {
        let s = super::toolbar::view_size(m, item, v, height)?;
        view::set_frame(
            m,
            v,
            Rect::new(x, ((h - s.height) / 2.0).round(), s.width, s.height),
        )?;
        x += s.width + ITEM_SPACING;
    }
    let leading = x;
    // The first right item is the outermost. A group of several items
    // shares one capsule, drawn by a view behind them.
    let shared = groups.iter().filter(|g| g.len() > 1).count();
    let backs = group_views(m, bar, shared)?;
    let mut backs = backs.into_iter();
    let mut x = w - EDGE_MARGIN;
    let mut right_views = views[left.len()..].iter().copied();
    for (gi, group) in groups.iter().enumerate() {
        let several = group.len() > 1;
        let end = x;
        let mut top_y = f64::MAX;
        let mut bottom_y: f64 = 0.0;
        for (k, &item) in group.iter().enumerate() {
            let v = right_views.next().unwrap_or(0);
            let s = super::toolbar::view_size(m, item, v, height)?;
            if k > 0 {
                x -= GROUP_INNER_SPACING;
            }
            x -= s.width;
            let y = ((h - s.height) / 2.0).round();
            view::set_frame(m, v, Rect::new(x, y, s.width, s.height))?;
            props::set_raw(v, "_grouped", several as u64);
            props::set_raw(v, "_groupView", 0);
            top_y = top_y.min(y);
            bottom_y = bottom_y.max(y + s.height);
        }
        if several {
            if let Some(back) = backs.next() {
                view::set_frame(m, back, Rect::new(x, top_y, end - x, bottom_y - top_y))?;
                // A menu opens from the group's capsule, not the item.
                let start = views.len() - right.len();
                for item in group {
                    let idx = right.iter().position(|i| i == item).unwrap_or(0);
                    props::set_raw(views[start + idx], "_groupView", back);
                }
            }
        }
        let next_several = groups.get(gi + 1).is_some_and(|g| g.len() > 1);
        x -= if several || next_several {
            GROUP_SPACING
        } else {
            ITEM_SPACING
        };
    }
    let trailing = x;
    // Beside an integrated search button the title sits at the leading
    // edge.
    let title_leading = top != 0 && integrated_search(top);
    props::set_raw(bar, "_titleAtLeading", title_leading as u64);
    let leading = if title_leading && !left.is_empty() {
        leading - ITEM_SPACING + LEADING_TITLE_GAP
    } else {
        leading
    };

    let title_view = if top == 0 {
        0
    } else {
        props::get(top, "titleView")
    };
    let shown = props::get(bar, "_titleView");
    if shown != title_view {
        if shown != 0 && view::view(shown, |d| d.superview) == bar {
            view::remove_from_superview(m, shown)?;
        }
        props::set_object(m, bar, "_titleView", title_view)?;
    }
    if title_view != 0 {
        if view::view(title_view, |d| d.superview) != bar {
            view::add_subview(m, bar, title_view)?;
        }
        let mut s = view::view(title_view, |d| crate::graphics::Size {
            width: d.frame.width,
            height: d.frame.height,
        });
        if s.width <= 0.0 || s.height <= 0.0 {
            objc::send(m, title_view, "intrinsicContentSize", &[])?;
            let (iw, ih) = (m.d(0), m.d(1));
            if s.width <= 0.0 && iw > 0.0 {
                s.width = iw;
            }
            if s.height <= 0.0 && ih > 0.0 {
                s.height = ih;
            }
        }
        // Centred in the bar, kept clear of the items when it can be.
        let room = (trailing - leading).max(0.0);
        let width = s.width.min(room.max(0.0));
        let cx = (w / 2.0).clamp(
            leading + width / 2.0,
            (trailing - width / 2.0).max(leading + width / 2.0),
        );
        let frame = Rect::new(
            (cx - width / 2.0).round(),
            ((h - s.height) / 2.0).round(),
            width,
            s.height,
        );
        view::set_frame(m, title_view, frame)?;
    }
    props::set_raw(bar, "_titleLeading", leading.to_bits());
    props::set_raw(bar, "_titleTrailing", trailing.to_bits());
    Ok(())
}

/// The title's colour: the first appearance that sets one (the item's
/// before the bar's, scroll-edge before standard), else the bar's own
/// title attributes, else the label colour.
fn title_color(bar: Id, top: Id) -> Color {
    let mut dicts = vec![];
    for owner in [top, bar] {
        for name in ["scrollEdgeAppearance", "standardAppearance"] {
            let a = props::get(owner, name);
            if a != 0 {
                dicts.push(props::get(a, "titleTextAttributes"));
            }
        }
    }
    dicts.push(props::get(bar, "titleTextAttributes"));
    for dict in dicts.into_iter().filter(|&d| d != 0) {
        for (k, v) in collections::entries(dict) {
            if foundation::string_value(k).as_deref() == Some("NSColor") {
                if let Some(c) = super::style::color_value(v) {
                    return c;
                }
            }
        }
    }
    Color::rgba(0.0, 0.0, 0.0, 1.0)
}

/// Whether the bar shows its top item's title large, in a row under its
/// own: the bar prefers large titles, and the item asks for one (always),
/// or leaves it to the items before it (automatic), the first of which
/// shows one.
pub(crate) fn shows_large_title(bar: Id) -> bool {
    if props::get(bar, "prefersLargeTitles") & 0xff == 0 || title(bar).is_none() {
        return false;
    }
    let mut large = true;
    for item in collections::items(props::get(bar, "items")) {
        // UINavigationItemLargeTitleDisplayMode: automatic, always, never.
        match props::get(item, "largeTitleDisplayMode") {
            1 => large = true,
            2 => large = false,
            _ => {}
        }
    }
    large
}

/// The top item's title, unless it shows a title view instead.
pub(crate) fn title(bar: Id) -> Option<String> {
    let top = top_item(bar);
    if top == 0 || props::get(top, "titleView") != 0 || active_search(top) != 0 {
        return None;
    }
    foundation::string_value(props::get(top, "title")).filter(|t| !t.is_empty())
}

/// Shows the title in the bar's title label, in the middle of the bar,
/// moved clear of the items when they would cover it.
pub(crate) fn sync_parts(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let Some(t) = title(obj) else {
        return parts::hide(m, obj, "_barTitle");
    };
    if shows_large_title(obj) {
        // Large, at the leading margin in the row under the bar's; the
        // bar's own row shows no title.
        let face = Face::system(Weight::Bold, LARGE_TITLE_SIZE);
        let (width, height) = view::view(obj, |v| (v.frame.width, row_height(v.frame.height)));
        let color = title_color(obj, top_item(obj));
        parts::label(
            m,
            obj,
            "_barTitle",
            &parts::Text {
                text: &t,
                face,
                size: LARGE_TITLE_SIZE,
                color,
                alignment: parts::ALIGN_LEFT,
                lines: 1,
                line_spacing: 0.0,
                frame: Rect::new(
                    LARGE_TITLE_MARGIN,
                    height + LARGE_TITLE_TOP,
                    (width - 2.0 * LARGE_TITLE_MARGIN).max(0.0),
                    LARGE_TITLE_HEIGHT - LARGE_TITLE_TOP,
                ),
            },
        )?;
        return Ok(());
    }
    let face = title_face();
    let line = text::shape_line(face, TITLE_SIZE, &t);
    let (width, height) = view::view(obj, |v| (v.frame.width, row_height(v.frame.height)));
    let leading = f64::from_bits(props::get(obj, "_titleLeading"));
    let trailing = f64::from_bits(props::get(obj, "_titleTrailing"));
    let mut x = if props::get(obj, "_titleAtLeading") != 0 {
        leading
    } else {
        (width - line.width) / 2.0
    };
    if trailing > leading && line.width <= trailing - leading {
        x = x.clamp(leading, trailing - line.width);
    }
    let x = x.round();
    let color = title_color(obj, top_item(obj));
    parts::label(
        m,
        obj,
        "_barTitle",
        &parts::Text {
            text: &t,
            face,
            size: TITLE_SIZE,
            color,
            alignment: parts::ALIGN_LEFT,
            lines: 1,
            line_spacing: 0.0,
            frame: Rect::new(x, 0.0, (width - x).max(line.width), height),
        },
    )?;
    Ok(())
}

/// A tap on the back button: the navigation controller pops.
pub(crate) fn back_tapped(m: &mut dyn Machine, item: Id) -> Result<()> {
    let bar = props::get(item, "_navigationBar");
    let nav = props::get(bar, "_navigationController");
    if nav != 0 {
        objc::send(m, nav, "popViewControllerAnimated:", &[1])?;
    }
    Ok(())
}

/// Asks the bar showing `item` to lay its content out again.
fn relayout(m: &mut dyn Machine, item: Id) -> Result<()> {
    let bar = props::get(item, "_navigationBar");
    if bar != 0 {
        objc::send(m, bar, "setNeedsLayout", &[])?;
    }
    Ok(())
}

/// Stores a property of a navigation item, then has its bar lay out again.
fn store(m: &mut dyn Machine, copy: bool) -> Result<()> {
    let (obj, sel, value) = (m.x(0), m.x(1), m.x(2));
    let name = objc::sel_name(sel);
    let key = name
        .strip_prefix("set")
        .and_then(|k| k.strip_suffix(':'))
        .unwrap_or_default();
    let mut c = key.chars();
    let key = match c.next() {
        Some(f) => format!("{}{}", f.to_ascii_lowercase(), c.as_str()),
        None => return Ok(()),
    };
    if copy {
        let v = if value == 0 {
            0
        } else {
            objc::send(m, value, "copy", &[])?
        };
        props::set_object(m, obj, &key, v)?;
        objc::release(m, v)?;
    } else {
        props::set_object(m, obj, &key, value)?;
    }
    relayout(m, obj)
}

/// The navigation controller gives its bar the stack's items.
pub(crate) fn show_items(m: &mut dyn Machine, bar: Id, nav: Id, controllers: &[Id]) -> Result<()> {
    props::set_raw(bar, "_navigationController", nav);
    let mut items = Vec::with_capacity(controllers.len());
    for &c in controllers {
        let item = objc::send(m, c, "navigationItem", &[])?;
        if item != 0 {
            items.push(item);
        }
    }
    let array = collections::array(&items);
    objc::send(m, bar, "setItems:", &[array]).map(drop)
}

pub(crate) fn setup() {
    use objc::add_method as im;
    let item = objc::class_named("UINavigationItem").expect("UINavigationItem first");
    for sel in [
        "setTitle:",
        "setLeftBarButtonItems:",
        "setRightBarButtonItems:",
    ] {
        im(item, sel, |m| store(m, true));
    }
    for sel in [
        "setTitleView:",
        "setLeftBarButtonItem:",
        "setRightBarButtonItem:",
    ] {
        im(item, sel, |m| store(m, false));
    }
    // The search controller hears which item holds it, so it can have
    // that item's bar show its field when it becomes active.
    im(item, "setSearchController:", |m| {
        let (obj, sc) = (m.x(0), m.x(2));
        let old = props::get(obj, "searchController");
        if old != 0 && old != sc && props::get(old, "_navigationItem") == obj {
            props::set_raw(old, "_navigationItem", 0);
        }
        if sc != 0 {
            props::set_raw(sc, "_navigationItem", obj);
        }
        props::set_object(m, obj, "searchController", sc)?;
        relayout(m, obj)
    });
    im(item, "setHidesBackButton:", |m| {
        let (obj, v) = (m.x(0), m.x(2));
        props::set_raw(obj, "hidesBackButton", v & 0xff);
        relayout(m, obj)
    });

    let bar = objc::class_named("UINavigationBar").expect("UINavigationBar first");
    props::objects(bar, &["_backItem", "_titleView", "_searchBar"]);
    for (sel, f) in [
        (
            "setItems:",
            (|m: &mut dyn Machine| {
                let (obj, items) = (m.x(0), m.x(2));
                let copy = if items == 0 {
                    0
                } else {
                    objc::send(m, items, "copy", &[])?
                };
                for i in collections::items(copy) {
                    props::set_raw(i, "_navigationBar", obj);
                }
                let old = props::get(obj, "items");
                props::set_raw(obj, "items", copy);
                objc::release(m, old)?;
                objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
            }) as HostFn,
        ),
        ("layoutSubviews", |m| {
            let obj = m.x(0);
            layout(m, obj)
        }),
        ("dealloc", |m| {
            let obj = m.x(0);
            super::toolbar::forget(m, obj)?;
            // Its items outlive it.
            for i in collections::items(props::get(obj, "items")) {
                if props::get(i, "_navigationBar") == obj {
                    props::set_raw(i, "_navigationBar", 0);
                }
            }
            let sup = objc::superclass(objc::class_named("UINavigationBar").unwrap_or(0));
            objc::send_super(m, obj, sup, "dealloc", &[], &[]).map(drop)
        }),
    ] {
        im(bar, sel, f);
    }
}
