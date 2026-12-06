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

use super::view;
use crate::foundation::{self, collections, props};
use crate::graphics::{Color, DrawOp, Glyph, Rect};
use crate::objc::{self, Id};
use crate::text::{self, Face, Weight};

/// The glass capsules of a navigation bar's items are this tall.
pub(crate) const ITEM_HEIGHT: f64 = 44.0;
/// From the bar's edges to its outermost items.
const EDGE_MARGIN: f64 = 16.0;
/// Between neighbouring items on one side.
const ITEM_SPACING: f64 = 8.0;
const TITLE_SIZE: f64 = 17.0;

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

/// Lays out the top item's content.
pub(crate) fn layout(m: &mut dyn Machine, bar: Id) -> Result<()> {
    let top = top_item(bar);
    let (left, right) = if top == 0 {
        (vec![], vec![])
    } else {
        (
            left_items(m, bar, top)?,
            side_items(top, "rightBarButtonItems", "rightBarButtonItem"),
        )
    };
    let all: Vec<Id> = left.iter().chain(&right).copied().collect();
    let views = super::toolbar::sync_views(m, bar, &all)?;
    let (w, h) = view::view(bar, |d| (d.frame.width, d.frame.height));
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
    // The first right item is the outermost.
    let mut x = w - EDGE_MARGIN;
    for (&item, &v) in right.iter().zip(&views[left.len()..]) {
        let s = super::toolbar::view_size(m, item, v, height)?;
        x -= s.width;
        view::set_frame(
            m,
            v,
            Rect::new(x, ((h - s.height) / 2.0).round(), s.width, s.height),
        )?;
        x -= ITEM_SPACING;
    }
    let trailing = x;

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

/// The top item's title, unless it shows a title view instead.
pub(crate) fn title(bar: Id) -> Option<String> {
    let top = top_item(bar);
    if top == 0 || props::get(top, "titleView") != 0 {
        return None;
    }
    foundation::string_value(props::get(top, "title")).filter(|t| !t.is_empty())
}

/// Draws the title in the middle of the bar, moved clear of the items
/// when they would cover it.
pub(crate) fn ops(obj: Id, rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let Some(t) = title(obj) else {
        return;
    };
    let face = title_face();
    let line = text::shape_line(face, TITLE_SIZE, &t);
    let metrics = text::line_metrics(face, TITLE_SIZE);
    let leading = f64::from_bits(props::get(obj, "_titleLeading"));
    let trailing = f64::from_bits(props::get(obj, "_titleTrailing"));
    let mut x = (rect.width - line.width) / 2.0;
    if trailing > leading && line.width <= trailing - leading {
        x = x.clamp(leading, trailing - line.width);
    }
    let x = rect.x + x.round();
    let baseline = rect.y + (rect.height - metrics.line_height) / 2.0 + metrics.ascent;
    let color = title_color(obj, top_item(obj));
    ops.push(DrawOp::Text {
        face,
        size: TITLE_SIZE,
        color: color.with_alpha_scaled(alpha),
        glyphs: line
            .glyphs
            .iter()
            .map(|g| Glyph {
                id: g.id,
                x: x + g.x,
                y: baseline,
            })
            .collect(),
        clip,
    });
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
    im(item, "setHidesBackButton:", |m| {
        let (obj, v) = (m.x(0), m.x(2));
        props::set_raw(obj, "hidesBackButton", v & 0xff);
        relayout(m, obj)
    });

    let bar = objc::class_named("UINavigationBar").expect("UINavigationBar first");
    props::objects(bar, &["_backItem", "_titleView"]);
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
