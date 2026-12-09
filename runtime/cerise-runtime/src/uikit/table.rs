//! Table views: `UITableView`, `UITableViewCell`,
//! `UITableViewHeaderFooterView` and `UITableViewController`.
//!
//! Written from Apple's UIKit documentation for those classes and their
//! data source and delegate protocols. Like the collection view, the
//! table makes a view for every row, header and footer, not only the
//! visible ones, which suits the sizes of tables apps show at once.
//! Rows with automatic heights are measured with Auto Layout as
//! self-sizing cells are, falling back to the standard height for cells
//! that only use their built-in labels. Updates aren't animated: batch
//! updates reload. Sizes and colours of the grouped styles are measured
//! from iOS 26 Simulator screenshots.

use std::collections::{BTreeSet, HashMap};
use std::sync::Mutex;

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, rect_arg, ret, ret_rect, view};
use crate::foundation::indexpath::{index_path, section_item};
use crate::foundation::{collections, props, string, string_value};
use crate::graphics::{rounded_rect, Color, DrawOp, PathEl, Point, Rect, Size, Stroke};
use crate::objc::{self, Class, Id};

// UITableViewStyle.
const STYLE_PLAIN: u64 = 0;
const STYLE_INSET_GROUPED: u64 = 2;

// UITableViewCellStyle.
const CELL_VALUE1: u64 = 1;
const CELL_VALUE2: u64 = 2;
const CELL_SUBTITLE: u64 = 3;

// UITableViewCellAccessoryType.
const ACCESSORY_DISCLOSURE: u64 = 1;
const ACCESSORY_DETAIL_DISCLOSURE: u64 = 2;
const ACCESSORY_CHECKMARK: u64 = 3;
const ACCESSORY_DETAIL: u64 = 4;

// UITableViewScrollPosition.
const SCROLL_TOP: u64 = 1;
const SCROLL_MIDDLE: u64 = 2;
const SCROLL_BOTTOM: u64 = 3;

/// UITableViewAutomaticDimension.
const AUTOMATIC: f64 = -1.0;
/// A row's height when nothing sets it, in plain tables and in grouped
/// ones (measured from Settings-style rows on iOS 26).
const PLAIN_ROW_HEIGHT: f64 = 44.0;
const GROUPED_ROW_HEIGHT: f64 = 52.0;
/// The margin either side of an inset grouped table's sections.
const INSET_MARGIN: f64 = 16.0;
/// The room an inset grouped table leaves below its last section.
const INSET_BOTTOM_PADDING: f64 = 20.0;
/// The corner radius of an inset grouped section.
const INSET_RADIUS: f64 = 26.0;
/// The leading and trailing margin inside a cell.
const CELL_MARGIN: f64 = 16.0;
/// The room between an accessory view and the cell's trailing edge, as
/// for the built-in accessories: Firefox's Settings > Browsing switches
/// end 20.33pt inside their inset grouped section in the iOS 27.2
/// Simulator (iPhone 16 Pro), and its chevron images 4pt further left
/// than a 16pt margin puts them.
const ACCESSORY_END: f64 = 20.0;
/// Grouped headers and footers without a title or view.
const FIRST_HEADER_HEIGHT: f64 = 35.0;
const HEADER_HEIGHT: f64 = 18.0;
const FOOTER_HEIGHT: f64 = 17.0;
/// A grouped header's title sits this far above its section, with this
/// much space above it.
const HEADER_TITLE_BOTTOM: f64 = 7.0;
const HEADER_TITLE_TOP: f64 = 22.0;
/// A grouped footer's text sits this far below its section.
const FOOTER_TITLE_TOP: f64 = 6.5;
/// A plain table's titled headers.
const PLAIN_HEADER_HEIGHT: f64 = 28.0;
const TITLE_FONT_SIZE: f64 = 13.0;
/// A cell separator's thickness: one point, three pixels at 3x, as
/// measured in Firefox's Settings on the iOS 27.2 Simulator.
const SEPARATOR_WEIGHT: f64 = 1.0;

const FLEXIBLE_SIZE: u64 = 2 | 16;

fn class(name: &str, superclass: Option<Class>) -> Class {
    objc::class_named(name).unwrap_or_else(|| objc::define_class(name, superclass, true))
}

fn nothing(_: &mut dyn Machine) -> Result<()> {
    Ok(())
}

fn set_f(obj: Id, key: &str, v: f64) {
    props::set_raw(obj, key, v.to_bits());
}

fn get_f(obj: Id, key: &str) -> f64 {
    props::get_f64(obj, key)
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Element {
    Cell,
    Header,
    Footer,
}

type Key = (Element, i64, i64);

#[derive(Default)]
struct Tv {
    /// The views shown for rows, headers and footers, retained.
    views: HashMap<Key, Id>,
    /// Frames of the rows, headers and footers, in content coordinates.
    frames: HashMap<Key, Rect>,
    /// Each section's rows' extent, for the grouped backgrounds.
    sections: Vec<Rect>,
    /// Views waiting for reuse by reuse identifier, retained.
    pool: HashMap<String, Vec<Id>>,
    /// Registered cell classes or nibs by reuse identifier.
    cells: HashMap<String, (Id, Id)>,
    /// Registered header and footer classes or nibs by reuse identifier.
    headers: HashMap<String, (Id, Id)>,
    /// Row counts by section, from the data source.
    counts: Option<Vec<i64>>,
    selected: BTreeSet<(i64, i64)>,
}

crate::process_local! {
    static TABLES: Mutex<HashMap<Id, Tv>> = Mutex::new(HashMap::new());
}

fn tv<R>(obj: Id, f: impl FnOnce(&mut Tv) -> R) -> R {
    TABLES.with(|t| f(t.lock().unwrap().entry(obj).or_default()))
}

fn ip(s: i64, r: i64) -> Id {
    index_path(vec![s as u64, r as u64])
}

/// Marks the table for a reload at its next layout.
fn reload(m: &mut dyn Machine, obj: Id) -> Result<()> {
    tv(obj, |t| t.counts = None);
    objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
}

/// Lays the table out again at its next layout, keeping its rows.
fn relayout(m: &mut dyn Machine, obj: Id) -> Result<()> {
    objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
}

fn counts(m: &mut dyn Machine, obj: Id) -> Result<Vec<i64>> {
    if let Some(c) = tv(obj, |t| t.counts.clone()) {
        return Ok(c);
    }
    let ds = props::get(obj, "dataSource");
    let mut out = Vec::new();
    if ds != 0 {
        let sections = objc::send_if_responds(m, ds, "numberOfSectionsInTableView:", &[obj])?
            .map_or(1, |n| n as i64);
        for s in 0..sections.max(0) {
            let n = objc::send(m, ds, "tableView:numberOfRowsInSection:", &[obj, s as u64])? as i64;
            out.push(n.max(0));
        }
    }
    tv(obj, |t| t.counts = Some(out.clone()));
    Ok(out)
}

fn style(obj: Id) -> u64 {
    props::get(obj, "style")
}

fn grouped(obj: Id) -> bool {
    style(obj) != STYLE_PLAIN
}

// ---- Reuse -------------------------------------------------------------------

fn new_from(m: &mut dyn Machine, (cls, nib): (Id, Id), kind: &str, ident: &str) -> Result<Id> {
    if nib != 0 {
        let objects = objc::send(m, nib, "instantiateWithOwner:options:", &[0, 0])?;
        let first = collections::items(objects)
            .into_iter()
            .find(|&o| objc::is_kind_of(o, kind))
            .unwrap_or(0);
        return Ok(objc::retain(first));
    }
    let obj = objc::send(m, cls, "alloc", &[])?;
    if kind == "UITableViewCell" {
        objc::send(
            m,
            obj,
            "initWithStyle:reuseIdentifier:",
            &[0, string(ident)],
        )
    } else {
        objc::send(m, obj, "initWithReuseIdentifier:", &[string(ident)])
    }
}

/// A reusable view for `ident`: from the pool, or made from its
/// registration (or `None` without one). Autoreleased.
fn dequeue(
    m: &mut dyn Machine,
    obj: Id,
    ident: &str,
    reg: Option<(Id, Id)>,
    kind: &str,
) -> Result<Option<Id>> {
    if let Some(v) = tv(obj, |t| t.pool.get_mut(ident).and_then(Vec::pop)) {
        objc::send(m, v, "prepareForReuse", &[])?;
        return Ok(Some(objc::autorelease(v)));
    }
    let Some(reg) = reg else {
        return Ok(None);
    };
    let v = new_from(m, reg, kind, ident)?;
    if v != 0 && props::get(v, "reuseIdentifier") == 0 {
        props::set_object(m, v, "reuseIdentifier", string(ident))?;
    }
    Ok(Some(objc::autorelease(v)))
}

fn recycle(m: &mut dyn Machine, obj: Id, v: Id) -> Result<()> {
    view::remove_from_superview(m, v)?;
    match string_value(props::get(v, "reuseIdentifier")) {
        Some(id) => tv(obj, |t| t.pool.entry(id).or_default().push(v)),
        None => objc::release(m, v)?,
    }
    Ok(())
}

fn keep(m: &mut dyn Machine, obj: Id, key: Key, v: Id) -> Result<()> {
    objc::retain(v);
    let old = tv(obj, |t| t.views.insert(key, v));
    if let Some(old) = old.filter(|&o| o != v) {
        recycle(m, obj, old)?;
    } else if old == Some(v) {
        objc::release(m, v)?;
    }
    if view::view(v, |d| d.superview) != obj {
        view::add_subview(m, obj, v)?;
    }
    Ok(())
}

// ---- Layout ------------------------------------------------------------------

/// The height `v` wants at `width`: its Auto Layout fitting height, or
/// `fallback` when its constraints don't size it.
fn fitting_height(m: &mut dyn Machine, v: Id, width: f64, fallback: f64) -> Result<f64> {
    let f = view::view(v, |d| d.frame);
    view::set_frame(m, v, Rect::new(f.x, f.y, width, f.height.max(1.0)))?;
    let fit = super::autolayout::fitting_size(
        m,
        v,
        Size { width, height: 0.0 },
        [1000.0, super::autolayout::FITTING_PRIORITY],
    )?;
    Ok(if fit.height > 0.0 {
        fit.height
    } else {
        fallback
    })
}

/// A delegate's height for an element, if it gives one.
fn delegate_height(m: &mut dyn Machine, obj: Id, sel: &str, arg: u64) -> Result<Option<f64>> {
    let delegate = props::get(obj, "delegate");
    if delegate == 0 || !objc::responds_to(delegate, objc::sel(sel)) {
        return Ok(None);
    }
    objc::send(m, delegate, sel, &[obj, arg])?;
    Ok(Some(m.d(0)))
}

/// A header or footer: the delegate's view, or one showing the data
/// source's title, or nothing.
fn header_footer_view(
    m: &mut dyn Machine,
    obj: Id,
    s: i64,
    footer: bool,
) -> Result<(Id, Option<String>)> {
    let (view_sel, title_sel) = if footer {
        (
            "tableView:viewForFooterInSection:",
            "tableView:titleForFooterInSection:",
        )
    } else {
        (
            "tableView:viewForHeaderInSection:",
            "tableView:titleForHeaderInSection:",
        )
    };
    let delegate = props::get(obj, "delegate");
    if delegate != 0 {
        if let Some(v) = objc::send_if_responds(m, delegate, view_sel, &[obj, s as u64])? {
            if v != 0 {
                return Ok((v, None));
            }
        }
    }
    let ds = props::get(obj, "dataSource");
    let title = if ds != 0 {
        objc::send_if_responds(m, ds, title_sel, &[obj, s as u64])?
            .and_then(string_value)
            .filter(|t| !t.is_empty())
    } else {
        None
    };
    let Some(title) = title else {
        return Ok((0, None));
    };
    let ident = if footer {
        "_CeriseTitleFooter"
    } else {
        "_CeriseTitleHeader"
    };
    let cls = objc::class_named("UITableViewHeaderFooterView").unwrap_or(0);
    let v = dequeue(m, obj, ident, Some((cls, 0)), "UITableViewHeaderFooterView")?.unwrap_or(0);
    let label = objc::send(m, v, "textLabel", &[])?;
    let shown = if grouped(obj) && !footer {
        title.to_uppercase()
    } else {
        title.clone()
    };
    objc::send(m, label, "setText:", &[string(&shown)])?;
    props::set_raw(v, "_isFooter", footer as u64);
    props::set_raw(v, "_ceriseTitleView", 1);
    props::set_raw(v, "_tableStyle", style(obj));
    Ok((v, Some(title)))
}

/// The height of a title's text at `width`, in the header font.
fn title_height(title: &str, width: f64) -> f64 {
    let face = crate::text::Face::REGULAR;
    crate::text::measure(face, TITLE_FONT_SIZE, title, width, 0)
        .height
        .ceil()
}

/// Lays out the table: reloads what changed, then places the table
/// header, each section's header, rows and footer, and the table footer.
fn table_layout_subviews(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let sup = objc::superclass(objc::class_named("UITableView").unwrap_or(0));
    objc::send_super(m, obj, sup, "layoutSubviews", &[], &[])?;
    let width = view::view(obj, |d| d.frame.width);
    let height = view::view(obj, |d| d.frame.height);
    if tv(obj, |t| t.counts.is_none()) {
        let shown: Vec<Id> = tv(obj, |t| t.views.drain().map(|(_, v)| v).collect());
        for v in shown {
            recycle(m, obj, v)?;
        }
    }
    let counts = counts(m, obj)?;
    let is_grouped = grouped(obj);
    let inset = style(obj) == STYLE_INSET_GROUPED;
    let (x0, w) = if inset {
        (INSET_MARGIN, (width - 2.0 * INSET_MARGIN).max(0.0))
    } else {
        (0.0, width)
    };
    let ds = props::get(obj, "dataSource");
    let delegate = props::get(obj, "delegate");
    let mut y = 0.0;
    let header = props::get(obj, "tableHeaderView");
    if header != 0 {
        let h = view::view(header, |d| d.frame.height);
        view::set_frame(m, header, Rect::new(0.0, 0.0, width, h))?;
        y += h;
    }
    let mut frames = HashMap::new();
    let mut sections = Vec::new();
    let mut used: Vec<Key> = Vec::new();
    let row_default = if is_grouped {
        GROUPED_ROW_HEIGHT
    } else {
        PLAIN_ROW_HEIGHT
    };
    for (s, &n) in counts.iter().enumerate() {
        let s = s as i64;
        for footer in [false, true] {
            if footer {
                // The rows go between the header and the footer.
                let top = y;
                for r in 0..n {
                    let key = (Element::Cell, s, r);
                    let path = ip(s, r);
                    let cell = match tv(obj, |t| t.views.get(&key).copied()) {
                        Some(c) => c,
                        None if ds != 0 => {
                            let c = objc::send(
                                m,
                                ds,
                                "tableView:cellForRowAtIndexPath:",
                                &[obj, path],
                            )?;
                            if c != 0 {
                                keep(m, obj, key.clone(), c)?;
                            }
                            c
                        }
                        None => 0,
                    };
                    let mut h = match delegate_height(
                        m,
                        obj,
                        "tableView:heightForRowAtIndexPath:",
                        path,
                    )? {
                        Some(h) => h,
                        None => get_f(obj, "rowHeight"),
                    };
                    if h < 0.0 {
                        h = if cell != 0 {
                            props::set_raw(cell, "_tableStyle", style(obj));
                            let content = objc::send(m, cell, "contentView", &[])?;
                            let cw = w - accessory_width(cell);
                            let fallback = standard_height(m, cell, row_default, w)?;
                            let mut fit = fitting_height(m, content, cw, 0.0)?;
                            // Some cells hang their views from the cell
                            // itself rather than its content view; UIKit
                            // fits the whole cell, so they size it too.
                            let own =
                                view::view(cell, |d| d.subviews.clone())
                                    .into_iter()
                                    .any(|v| {
                                        v != content
                                            && !view::view(v, |d| d.translates_autoresizing)
                                    });
                            if own {
                                let cf = fitting_height(m, cell, w, 0.0)?;
                                fit = fit.max(cf);
                            }
                            if fit > 0.0 {
                                // A row its constraints size is a point
                                // taller than them where the table draws
                                // separators: Firefox's menu rows are 62.33,
                                // 72 and 53.33pt in the iOS 27.2 Simulator,
                                // their contents 61.33, 71 and 52.33.
                                let separator = if props::get(obj, "separatorStyle") != 0 {
                                    1.0
                                } else {
                                    0.0
                                };
                                fit.max(fallback.min(44.0)) + separator
                            } else {
                                fallback
                            }
                        } else {
                            row_default
                        };
                    }
                    let f = Rect::new(x0, y, w, h);
                    if cell != 0 {
                        used.push(key.clone());
                        configure_cell(m, obj, cell, s, r, n, f)?;
                    }
                    frames.insert(key, f);
                    y += h;
                }
                sections.push(Rect::new(x0, top, w, y - top));
            }
            let element = if footer {
                Element::Footer
            } else {
                Element::Header
            };
            let key = (element, s, 0);
            // As in UIKit, a header or footer view the delegate gave stays
            // until the table reloads; asking again on every layout would
            // hand each section a view laid out for another one.
            let shown = tv(obj, |t| t.views.get(&key).copied())
                .filter(|&v| props::get(v, "_ceriseTitleView") == 0);
            let (v, title) = match shown {
                Some(v) => (v, None),
                None => header_footer_view(m, obj, s, footer)?,
            };
            let sel = if footer {
                "tableView:heightForFooterInSection:"
            } else {
                "tableView:heightForHeaderInSection:"
            };
            // A grouped table only asks for a footer's height when the
            // footer has something to show: in the iOS 27.2 Simulator a
            // grouped table whose delegate answers heightForFooter (0,
            // CGFLOAT_MIN, 5 or 30) but gives no footer view or title still
            // has its 17.33pt footers. VLC's On Air sections rely on that
            // gap between their cards.
            let asks = !(footer && is_grouped) || {
                let ds = props::get(obj, "dataSource");
                (delegate != 0
                    && objc::responds_to(delegate, objc::sel("tableView:viewForFooterInSection:")))
                    || (ds != 0
                        && objc::responds_to(ds, objc::sel("tableView:titleForFooterInSection:")))
            };
            let asked = if asks {
                delegate_height(m, obj, sel, s as u64)?
            } else {
                None
            };
            let mut h = asked.unwrap_or_else(|| {
                get_f(
                    obj,
                    if footer {
                        "sectionFooterHeight"
                    } else {
                        "sectionHeaderHeight"
                    },
                )
            });
            if h < 0.0 {
                h = match (&title, v) {
                    (Some(t), _) if is_grouped && footer => {
                        FOOTER_TITLE_TOP + title_height(t, w - 2.0 * CELL_MARGIN) + FOOTER_HEIGHT
                    }
                    (Some(_), _) if is_grouped => HEADER_TITLE_TOP + 16.0 + HEADER_TITLE_BOTTOM,
                    (Some(_), _) if !footer => PLAIN_HEADER_HEIGHT,
                    (Some(t), _) => title_height(t, w - 2.0 * CELL_MARGIN) + 8.0,
                    (None, v) if v != 0 => {
                        let fallback = if footer { FOOTER_HEIGHT } else { HEADER_HEIGHT };
                        fitting_height(m, v, w, fallback)?
                    }
                    (None, _) if !is_grouped => 0.0,
                    (None, _) if footer => FOOTER_HEIGHT,
                    (None, _) if s == 0 && header == 0 => FIRST_HEADER_HEIGHT,
                    (None, _) => HEADER_HEIGHT,
                };
            }
            let f = Rect::new(x0, y, w, h);
            if v != 0 && h > 0.0 {
                keep(m, obj, key.clone(), v)?;
                used.push(key.clone());
                view::set_frame(m, v, f)?;
                let sel = if footer {
                    "tableView:willDisplayFooterView:forSection:"
                } else {
                    "tableView:willDisplayHeaderView:forSection:"
                };
                if delegate != 0 && shown.is_none() {
                    objc::send_if_responds(m, delegate, sel, &[obj, v, s as u64])?;
                }
            } else if v != 0 && title.is_some() {
                recycle_unused(m, obj, v)?;
            }
            frames.insert(key, f);
            y += h;
        }
    }
    let footer = props::get(obj, "tableFooterView");
    if footer != 0 {
        let h = view::view(footer, |d| d.frame.height);
        view::set_frame(m, footer, Rect::new(0.0, y, width, h))?;
        y += h;
    }
    // An inset grouped table's content runs 20pt past its end: Firefox's
    // menu table in the iOS 27.2 Simulator has sections ending at 211.67
    // and a content height of 231.67. Its table footer, as History's empty
    // state is, still follows the last section directly.
    if inset && !counts.is_empty() {
        y += INSET_BOTTOM_PADDING;
    }
    let stale: Vec<Id> = tv(obj, |t| {
        let gone: Vec<Key> = t
            .views
            .keys()
            .filter(|k| !used.contains(k))
            .cloned()
            .collect();
        gone.into_iter()
            .filter_map(|k| t.views.remove(&k))
            .collect()
    });
    for v in stale {
        recycle(m, obj, v)?;
    }
    tv(obj, |t| {
        t.frames = frames;
        t.sections = sections;
    });
    // The table's own header, footer and background stay behind its rows.
    let bg = props::get(obj, "backgroundView");
    view::view(obj, |d| {
        for v in [footer, header, bg] {
            if v != 0 && d.subviews.contains(&v) {
                d.subviews.retain(|&s| s != v);
                d.subviews.insert(0, v);
            }
        }
    });
    objc::send_f(m, obj, "setContentSize:", &[], &[width, y])?;
    if bg != 0 {
        let b = view::view(obj, |d| d.bounds_origin);
        view::set_frame(m, bg, Rect::new(b.x, b.y, width, height))?;
    }
    Ok(())
}

/// A title view made for a header or footer that turned out to have no
/// height goes back to the pool.
fn recycle_unused(m: &mut dyn Machine, obj: Id, v: Id) -> Result<()> {
    objc::retain(v);
    recycle(m, obj, v)
}

/// Whether the data source lets a row move: it must implement
/// `tableView:moveRowAtIndexPath:toIndexPath:`, and
/// `tableView:canMoveRowAtIndexPath:` defaults to YES.
fn can_move_row(m: &mut dyn Machine, obj: Id, s: i64, r: i64) -> Result<bool> {
    let ds = props::get(obj, "dataSource");
    if ds == 0 || !objc::responds_to(ds, objc::sel("tableView:moveRowAtIndexPath:toIndexPath:")) {
        return Ok(false);
    }
    Ok(
        objc::send_if_responds(m, ds, "tableView:canMoveRowAtIndexPath:", &[obj, ip(s, r)])?
            .is_none_or(|v| v & 0xff != 0),
    )
}

/// Places a cell, rounds it at the ends of an inset grouped section,
/// shows its selection and separator, and tells the delegate.
fn configure_cell(
    m: &mut dyn Machine,
    obj: Id,
    cell: Id,
    s: i64,
    r: i64,
    n: i64,
    f: Rect,
) -> Result<()> {
    let isnew = view::view(cell, |d| d.frame) != f || props::get(cell, "_shownIn") != obj;
    props::set_raw(cell, "_shownIn", obj);
    props::set_raw(cell, "_tableStyle", style(obj));
    view::set_frame(m, cell, f)?;
    let last = r == n - 1;
    let shows_separator = props::get(obj, "separatorStyle") != 0 && (!last || !grouped(obj));
    props::set_raw(cell, "_showsSeparator", shows_separator as u64);
    let color = props::get(obj, "separatorColor");
    props::set_raw(cell, "_separatorColor", color);
    let table_inset = [0, 1, 2, 3].map(|i| get_f(obj, &format!("separatorInset.{i}")));
    props::set_raw(cell, "_tableSeparatorLeft", table_inset[1].to_bits());
    props::set_raw(cell, "_tableSeparatorRight", table_inset[3].to_bits());
    if style(obj) == STYLE_INSET_GROUPED {
        let layer = objc::send(m, cell, "layer", &[])?;
        // kCALayerMinXMinYCorner | MaxXMinY are the top corners on iOS.
        let mut corners = 0;
        if r == 0 {
            corners |= 1 | 2;
        }
        if last {
            corners |= 4 | 8;
        }
        let radius = if corners != 0 { INSET_RADIUS } else { 0.0 };
        objc::send_f(m, layer, "setCornerRadius:", &[], &[radius])?;
        objc::send(
            m,
            layer,
            "setMaskedCorners:",
            &[if corners != 0 { corners } else { 15 }],
        )?;
        // A rounded row clips what it holds to its corners, as a card.
        objc::send(m, layer, "setMasksToBounds:", &[(corners != 0) as u64])?;
    }
    // A cell edits with its table, and shows a reorder control when it
    // asks for one and the data source can move its row.
    let table_editing = props::get(obj, "isEditing") & 0xff != 0;
    if table_editing != editing(cell) {
        objc::send(m, cell, "setEditing:animated:", &[table_editing as u64, 0])?;
    }
    let reorders = table_editing
        && props::get(cell, "showsReorderControl") & 0xff != 0
        && can_move_row(m, obj, s, r)?;
    if reorders != (props::get(cell, "_reorders") != 0) {
        props::set_raw(cell, "_reorders", reorders as u64);
        objc::send(m, cell, "setNeedsLayout", &[])?;
    }
    let selected = tv(obj, |t| t.selected.contains(&(s, r)));
    if selected != (props::get(cell, "isSelected") & 0xff != 0) {
        objc::send(m, cell, "setSelected:animated:", &[selected as u64, 0])?;
    }
    if isnew {
        let delegate = props::get(obj, "delegate");
        if delegate != 0 {
            objc::send_if_responds(
                m,
                delegate,
                "tableView:willDisplayCell:forRowAtIndexPath:",
                &[obj, cell, ip(s, r)],
            )?;
        }
    }
    Ok(())
}

/// Draws a grouped table's section backgrounds behind its rows.
pub(crate) fn table_ops(
    obj: Id,
    rect: Rect,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    if !grouped(obj) {
        return;
    }
    let origin = view::view(obj, |d| d.bounds_origin);
    let sections = tv(obj, |t| t.sections.clone());
    let radius = if style(obj) == STYLE_INSET_GROUPED {
        INSET_RADIUS
    } else {
        0.0
    };
    let fill = super::style::color_value(props::get(obj, "_sectionBackground"))
        .unwrap_or(Color::rgba(1.0, 1.0, 1.0, 1.0));
    // A section whose cells all have a clear background shows no card: on
    // iOS the grouped look is the cells' own background, and VLC's On Air
    // cells set theirs to clear to draw cards of their own.
    let clear_sections: Vec<i64> = tv(obj, |t| {
        let mut by_section: std::collections::HashMap<i64, bool> = std::collections::HashMap::new();
        for (k, &v) in &t.views {
            if k.0 != Element::Cell {
                continue;
            }
            let bg = view::view(v, |d| d.background);
            let clear = bg != 0 && super::style::color_value(bg).is_some_and(|c| c.a == 0.0);
            let e = by_section.entry(k.1).or_insert(true);
            *e = *e && clear;
        }
        by_section
            .into_iter()
            .filter(|&(_, c)| c)
            .map(|(s, _)| s)
            .collect()
    });
    for (i, s) in sections.into_iter().enumerate() {
        if s.height <= 0.0 || clear_sections.contains(&(i as i64)) {
            continue;
        }
        let r = Rect::new(
            rect.x + s.x - origin.x,
            rect.y + s.y - origin.y,
            s.width,
            s.height,
        );
        ops.push(DrawOp::Path {
            path: rounded_rect(r, [radius.min(r.height / 2.0); 4]),
            color: fill.with_alpha_scaled(alpha),
            stroke: None,
            clip,
        });
    }
}

// ---- Selection ---------------------------------------------------------------

fn set_cell_selected(m: &mut dyn Machine, obj: Id, s: i64, r: i64, on: bool) -> Result<()> {
    if let Some(c) = tv(obj, |t| t.views.get(&(Element::Cell, s, r)).copied()) {
        objc::send(m, c, "setSelected:animated:", &[on as u64, 0])?;
    }
    Ok(())
}

fn select(m: &mut dyn Machine, obj: Id, s: i64, r: i64) -> Result<()> {
    let multiple = props::get(obj, "allowsMultipleSelection") & 0xff != 0;
    let previous: Vec<(i64, i64)> = tv(obj, |t| {
        let prev: Vec<(i64, i64)> = if multiple {
            Vec::new()
        } else {
            t.selected
                .iter()
                .copied()
                .filter(|&x| x != (s, r))
                .collect()
        };
        for p in &prev {
            t.selected.remove(p);
        }
        t.selected.insert((s, r));
        prev
    });
    for (ps, pr) in previous {
        set_cell_selected(m, obj, ps, pr, false)?;
    }
    set_cell_selected(m, obj, s, r, true)
}

fn deselect(m: &mut dyn Machine, obj: Id, s: i64, r: i64) -> Result<()> {
    tv(obj, |t| t.selected.remove(&(s, r)));
    set_cell_selected(m, obj, s, r, false)
}

fn row_at(obj: Id, p: Point) -> Option<(i64, i64)> {
    tv(obj, |t| {
        t.frames.iter().find_map(|((e, s, r), f)| {
            (*e == Element::Cell
                && p.x >= f.x
                && p.x < f.x + f.width
                && p.y >= f.y
                && p.y < f.y + f.height)
                .then_some((*s, *r))
        })
    })
}

/// A tap on a row selects it, asking the delegate first and telling it
/// after, as the table's own gesture does.
fn table_touches_ended(m: &mut dyn Machine) -> Result<()> {
    let (obj, touches) = (m.x(0), m.x(2));
    if props::get(obj, "allowsSelection") & 0xff == 0 {
        return Ok(());
    }
    let touch = objc::send(m, touches, "anyObject", &[])?;
    if touch == 0 {
        return Ok(());
    }
    objc::send(m, touch, "locationInView:", &[obj])?;
    let p = Point {
        x: m.d(0),
        y: m.d(1),
    };
    let Some((s, r)) = row_at(obj, p) else {
        return Ok(());
    };
    let delegate = props::get(obj, "delegate");
    let multiple = props::get(obj, "allowsMultipleSelection") & 0xff != 0;
    if multiple && tv(obj, |t| t.selected.contains(&(s, r))) {
        deselect(m, obj, s, r)?;
        if delegate != 0 {
            objc::send_if_responds(
                m,
                delegate,
                "tableView:didDeselectRowAtIndexPath:",
                &[obj, ip(s, r)],
            )?;
        }
        return Ok(());
    }
    let (mut s, mut r) = (s, r);
    if delegate != 0 {
        if let Some(to) = objc::send_if_responds(
            m,
            delegate,
            "tableView:willSelectRowAtIndexPath:",
            &[obj, ip(s, r)],
        )? {
            if to == 0 {
                return Ok(());
            }
            (s, r) = section_item(to);
        }
    }
    let previous: Vec<(i64, i64)> = if multiple {
        Vec::new()
    } else {
        tv(obj, |t| {
            t.selected
                .iter()
                .copied()
                .filter(|&x| x != (s, r))
                .collect()
        })
    };
    select(m, obj, s, r)?;
    if delegate != 0 {
        for (ps, pr) in previous {
            objc::send_if_responds(
                m,
                delegate,
                "tableView:didDeselectRowAtIndexPath:",
                &[obj, ip(ps, pr)],
            )?;
        }
        objc::send_if_responds(
            m,
            delegate,
            "tableView:didSelectRowAtIndexPath:",
            &[obj, ip(s, r)],
        )?;
    }
    Ok(())
}

fn ret_index_paths(m: &mut dyn Machine, list: Vec<(i64, i64)>) -> Result<()> {
    if list.is_empty() {
        return ret(m, 0);
    }
    let ips: Vec<Id> = list.into_iter().map(|(s, r)| ip(s, r)).collect();
    ret(m, collections::array(&ips))
}

/// Lays the table out now if it needs it, so frames are current.
fn layout_now(m: &mut dyn Machine, obj: Id) -> Result<()> {
    objc::send(m, obj, "layoutIfNeeded", &[]).map(drop)
}

fn frame_of(m: &mut dyn Machine, obj: Id, key: &Key) -> Result<Rect> {
    layout_now(m, obj)?;
    Ok(tv(obj, |t| t.frames.get(key).copied().unwrap_or_default()))
}

fn set_table_view(m: &mut dyn Machine, obj: Id, name: &str, v: Id) -> Result<()> {
    let old = props::get(obj, name);
    if old == v {
        return Ok(());
    }
    if old != 0 && view::view(old, |d| d.superview) == obj {
        view::remove_from_superview(m, old)?;
    }
    props::set_object(m, obj, name, v)?;
    if v != 0 {
        view::add_subview(m, obj, v)?;
    }
    relayout(m, obj)
}

fn init_table(m: &mut dyn Machine, obj: Id, r: Rect, style: u64) -> Result<Id> {
    let sup = objc::superclass(objc::class_named("UITableView").unwrap_or(0));
    let obj = objc::send_super(
        m,
        obj,
        sup,
        "initWithFrame:",
        &[],
        &[r.x, r.y, r.width, r.height],
    )?;
    if obj == 0 {
        return Ok(0);
    }
    props::set_raw(obj, "style", style);
    set_f(obj, "separatorInset.1", CELL_MARGIN);
    let color = objc::class_named("UIColor").unwrap_or(0);
    let bg = if style == STYLE_PLAIN {
        "systemBackgroundColor"
    } else {
        "systemGroupedBackgroundColor"
    };
    let c = objc::send(m, color, bg, &[])?;
    objc::send(m, obj, "setBackgroundColor:", &[c])?;
    tv(obj, |_| ());
    Ok(obj)
}

fn setup_table_view() {
    use objc::add_method as im;
    let scroll = objc::class_named("UIScrollView");
    let cls = class("UITableView", scroll);
    props::scalars(
        cls,
        &[
            ("style", 0),
            // Weak, like UIKit's.
            ("dataSource", 0),
            ("delegate", 0),
            ("prefetchDataSource", 0),
            ("dragDelegate", 0),
            ("dropDelegate", 0),
            ("allowsSelection", 1),
            ("allowsMultipleSelection", 0),
            ("allowsSelectionDuringEditing", 0),
            ("allowsMultipleSelectionDuringEditing", 0),
            ("isEditing", 0),
            // UITableViewCellSeparatorStyleSingleLine.
            ("separatorStyle", 1),
            ("separatorInsetReference", 0),
            ("cellLayoutMarginsFollowReadableWidth", 0),
            ("insetsContentViewsToSafeArea", 1),
            ("remembersLastFocusedIndexPath", 0),
            ("selectionFollowsFocus", 0),
            ("allowsFocus", 0),
            ("allowsFocusDuringEditing", 0),
            ("dragInteractionEnabled", 0),
            ("isPrefetchingEnabled", 1),
            ("sectionIndexMinimumDisplayRowCount", 0),
            ("selfSizingInvalidation", 1),
            ("hasUncommittedUpdates", 0),
        ],
    );
    props::doubles(
        cls,
        &[
            ("rowHeight", AUTOMATIC),
            ("estimatedRowHeight", AUTOMATIC),
            ("sectionHeaderHeight", AUTOMATIC),
            ("sectionFooterHeight", AUTOMATIC),
            ("estimatedSectionHeaderHeight", AUTOMATIC),
            ("estimatedSectionFooterHeight", AUTOMATIC),
            ("sectionHeaderTopPadding", AUTOMATIC),
            ("fillerRowHeight", AUTOMATIC),
        ],
    );
    props::objects(
        cls,
        &[
            "separatorColor",
            "separatorEffect",
            "sectionIndexColor",
            "sectionIndexBackgroundColor",
            "sectionIndexTrackingBackgroundColor",
            "backgroundView",
            "tableHeaderView",
            "tableFooterView",
            "_sectionBackground",
        ],
    );
    super::collection::insets_property(cls, "separatorInset", "setSeparatorInset:");
    for name in [
        "rowHeight",
        "sectionHeaderHeight",
        "sectionFooterHeight",
        "sectionHeaderTopPadding",
    ] {
        let setter = format!("set{}{}:", name[..1].to_uppercase(), &name[1..]);
        im(cls, &setter, |m| {
            let (obj, sel, v) = (m.x(0), m.x(1), m.d(0));
            let s = objc::sel_name(sel);
            let name = s[3..s.len() - 1].to_string();
            let name = name[..1].to_lowercase() + &name[1..];
            set_f(obj, &name, v);
            relayout(m, obj)
        });
    }
    for (sel, f) in [
        (
            "initWithFrame:style:",
            (|m: &mut dyn Machine| {
                let (obj, style) = (m.x(0), m.x(2));
                let r = rect_arg(m, 0);
                let obj = init_table(m, obj, r, style)?;
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithFrame:", |m| {
            let obj = m.x(0);
            let r = rect_arg(m, 0);
            let obj = init_table(m, obj, r, STYLE_PLAIN)?;
            ret(m, obj)
        }),
        ("setDataSource:", |m| {
            let (obj, ds) = (m.x(0), m.x(2));
            props::set_raw(obj, "dataSource", ds);
            reload(m, obj)
        }),
        ("setDelegate:", |m| {
            let (obj, d) = (m.x(0), m.x(2));
            // Also the scroll view's delegate, which is the same property.
            props::set_raw(obj, "delegate", d);
            relayout(m, obj)
        }),
        ("setSeparatorStyle:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            props::set_raw(obj, "separatorStyle", v);
            relayout(m, obj)
        }),
        ("setSeparatorColor:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            props::set_object(m, obj, "separatorColor", v)?;
            relayout(m, obj)
        }),
        ("setTableHeaderView:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            set_table_view(m, obj, "tableHeaderView", v)
        }),
        ("setTableFooterView:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            set_table_view(m, obj, "tableFooterView", v)
        }),
        ("setBackgroundView:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            set_table_view(m, obj, "backgroundView", v)
        }),
        ("layoutSubviews", table_layout_subviews),
        ("touchesEnded:withEvent:", table_touches_ended),
        ("registerClass:forCellReuseIdentifier:", |m| {
            let (obj, c, id) = (m.x(0), m.x(2), m.x(3));
            let id = string_value(id).unwrap_or_default();
            tv(obj, |t| t.cells.insert(id, (c, 0)));
            Ok(())
        }),
        ("registerNib:forCellReuseIdentifier:", |m| {
            let (obj, nib, id) = (m.x(0), m.x(2), m.x(3));
            objc::retain(nib);
            let id = string_value(id).unwrap_or_default();
            tv(obj, |t| t.cells.insert(id, (0, nib)));
            Ok(())
        }),
        ("registerClass:forHeaderFooterViewReuseIdentifier:", |m| {
            let (obj, c, id) = (m.x(0), m.x(2), m.x(3));
            let id = string_value(id).unwrap_or_default();
            tv(obj, |t| t.headers.insert(id, (c, 0)));
            Ok(())
        }),
        ("registerNib:forHeaderFooterViewReuseIdentifier:", |m| {
            let (obj, nib, id) = (m.x(0), m.x(2), m.x(3));
            objc::retain(nib);
            let id = string_value(id).unwrap_or_default();
            tv(obj, |t| t.headers.insert(id, (0, nib)));
            Ok(())
        }),
        ("dequeueReusableCellWithIdentifier:", |m| {
            let (obj, id) = (m.x(0), m.x(2));
            let id = string_value(id).unwrap_or_default();
            let reg = tv(obj, |t| t.cells.get(&id).copied());
            let v = dequeue(m, obj, &id, reg, "UITableViewCell")?;
            ret(m, v.unwrap_or(0))
        }),
        ("dequeueReusableCellWithIdentifier:forIndexPath:", |m| {
            let (obj, id) = (m.x(0), m.x(2));
            let id = string_value(id).unwrap_or_default();
            let reg = tv(obj, |t| t.cells.get(&id).copied());
            match dequeue(m, obj, &id, reg, "UITableViewCell")? {
                Some(v) => ret(m, v),
                None => crate::foundation::exception::raise(
                    m,
                    crate::foundation::exception::INTERNAL_INCONSISTENCY,
                    &format!(
                        "unable to dequeue a cell with identifier {id} - must register a nib or a class for the identifier"
                    ),
                ),
            }
        }),
        ("dequeueReusableHeaderFooterViewWithIdentifier:", |m| {
            let (obj, id) = (m.x(0), m.x(2));
            let id = string_value(id).unwrap_or_default();
            let reg = tv(obj, |t| t.headers.get(&id).copied());
            let v = dequeue(m, obj, &id, reg, "UITableViewHeaderFooterView")?;
            ret(m, v.unwrap_or(0))
        }),
        ("reloadData", |m| {
            let obj = m.x(0);
            reload(m, obj)
        }),
        // UIKit sizes the content as soon as the table reloads, and its
        // layout pass runs before the main queue's next block: Firefox's
        // menu reads the content height from a DispatchQueue.main.async
        // block after reloading, and in the iOS 27.2 Simulator a table of
        // self-sizing rows reports its exact height there (537.33 for
        // rows of 53.33 and 73.67 in three inset grouped sections).
        ("contentSize", |m| {
            let obj = m.x(0);
            let pending = tv(obj, |t| t.counts.is_none());
            if pending && view::view(obj, |d| d.frame.width) > 0.0 {
                layout_now(m, obj)?;
            }
            let sup = objc::superclass(objc::class_named("UITableView").unwrap_or(0));
            objc::send_super(m, obj, sup, "contentSize", &[], &[]).map(drop)
        }),
        ("numberOfSections", |m| {
            let obj = m.x(0);
            let n = counts(m, obj)?.len();
            ret(m, n as u64)
        }),
        ("numberOfRowsInSection:", |m| {
            let (obj, s) = (m.x(0), m.x(2) as usize);
            let n = counts(m, obj)?.get(s).copied().unwrap_or(0);
            ret(m, n as u64)
        }),
        ("cellForRowAtIndexPath:", |m| {
            let (obj, path) = (m.x(0), m.x(2));
            let (s, r) = section_item(path);
            let v = tv(obj, |t| t.views.get(&(Element::Cell, s, r)).copied());
            ret(m, v.unwrap_or(0))
        }),
        ("headerViewForSection:", |m| {
            let (obj, s) = (m.x(0), m.x(2) as i64);
            let v = tv(obj, |t| t.views.get(&(Element::Header, s, 0)).copied());
            ret(m, v.unwrap_or(0))
        }),
        ("footerViewForSection:", |m| {
            let (obj, s) = (m.x(0), m.x(2) as i64);
            let v = tv(obj, |t| t.views.get(&(Element::Footer, s, 0)).copied());
            ret(m, v.unwrap_or(0))
        }),
        ("indexPathForCell:", |m| {
            let (obj, cell) = (m.x(0), m.x(2));
            let key = tv(obj, |t| {
                t.views
                    .iter()
                    .find(|(k, &v)| v == cell && k.0 == Element::Cell)
                    .map(|(k, _)| (k.1, k.2))
            });
            ret(m, key.map_or(0, |(s, r)| ip(s, r)))
        }),
        ("indexPathForRowAtPoint:", |m| {
            let obj = m.x(0);
            let p = super::point_arg(m, 0);
            layout_now(m, obj)?;
            let hit = row_at(obj, p);
            ret(m, hit.map_or(0, |(s, r)| ip(s, r)))
        }),
        ("indexPathsForRowsInRect:", |m| {
            let obj = m.x(0);
            let area = rect_arg(m, 0);
            layout_now(m, obj)?;
            let rows = rows_in(obj, area);
            ret_index_paths(m, rows)
        }),
        ("indexPathsForVisibleRows", |m| {
            let obj = m.x(0);
            let area = visible_rect(obj);
            let rows = rows_in(obj, area);
            ret_index_paths(m, rows)
        }),
        ("visibleCells", |m| {
            let obj = m.x(0);
            let area = visible_rect(obj);
            let rows = rows_in(obj, area);
            let cells: Vec<Id> = rows
                .into_iter()
                .filter_map(|(s, r)| tv(obj, |t| t.views.get(&(Element::Cell, s, r)).copied()))
                .collect();
            ret(m, collections::array(&cells))
        }),
        ("rectForRowAtIndexPath:", |m| {
            let (obj, path) = (m.x(0), m.x(2));
            let (s, r) = section_item(path);
            let f = frame_of(m, obj, &(Element::Cell, s, r))?;
            ret_rect(m, f)
        }),
        ("rectForHeaderInSection:", |m| {
            let (obj, s) = (m.x(0), m.x(2) as i64);
            let f = frame_of(m, obj, &(Element::Header, s, 0))?;
            ret_rect(m, f)
        }),
        ("rectForFooterInSection:", |m| {
            let (obj, s) = (m.x(0), m.x(2) as i64);
            let f = frame_of(m, obj, &(Element::Footer, s, 0))?;
            ret_rect(m, f)
        }),
        ("rectForSection:", |m| {
            let (obj, s) = (m.x(0), m.x(2) as i64);
            let h = frame_of(m, obj, &(Element::Header, s, 0))?;
            let f = frame_of(m, obj, &(Element::Footer, s, 0))?;
            let width = view::view(obj, |d| d.frame.width);
            ret_rect(m, Rect::new(0.0, h.y, width, f.max_y() - h.y))
        }),
        ("selectRowAtIndexPath:animated:scrollPosition:", |m| {
            let (obj, path, pos) = (m.x(0), m.x(2), m.x(4));
            if path == 0 {
                let all: Vec<(i64, i64)> = tv(obj, |t| t.selected.iter().copied().collect());
                for (s, r) in all {
                    deselect(m, obj, s, r)?;
                }
                return Ok(());
            }
            let (s, r) = section_item(path);
            select(m, obj, s, r)?;
            if pos != 0 {
                scroll_to(m, obj, s, r, pos)?;
            }
            Ok(())
        }),
        ("deselectRowAtIndexPath:animated:", |m| {
            let (obj, path) = (m.x(0), m.x(2));
            let (s, r) = section_item(path);
            deselect(m, obj, s, r)
        }),
        ("indexPathForSelectedRow", |m| {
            let obj = m.x(0);
            let first = tv(obj, |t| t.selected.iter().next().copied());
            ret(m, first.map_or(0, |(s, r)| ip(s, r)))
        }),
        ("indexPathsForSelectedRows", |m| {
            let obj = m.x(0);
            let all: Vec<(i64, i64)> = tv(obj, |t| t.selected.iter().copied().collect());
            ret_index_paths(m, all)
        }),
        ("scrollToRowAtIndexPath:atScrollPosition:animated:", |m| {
            let (obj, path, pos) = (m.x(0), m.x(2), m.x(3));
            let (s, r) = section_item(path);
            scroll_to(m, obj, s, r, pos)
        }),
        (
            "scrollToNearestSelectedRowAtScrollPosition:animated:",
            |m| {
                let (obj, pos) = (m.x(0), m.x(2));
                if let Some((s, r)) = tv(obj, |t| t.selected.iter().next().copied()) {
                    scroll_to(m, obj, s, r, pos)?;
                }
                Ok(())
            },
        ),
        ("setEditing:", |m| {
            let (obj, on) = (m.x(0), m.x(2) & 0xff);
            objc::send(m, obj, "setEditing:animated:", &[on, 0]).map(drop)
        }),
        ("setEditing:animated:", |m| {
            let (obj, on) = (m.x(0), bool_arg(m, 2));
            if (props::get(obj, "isEditing") & 0xff != 0) == on {
                return Ok(());
            }
            props::set_raw(obj, "isEditing", on as u64);
            // The rows take their editing accessories and controls.
            reload(m, obj)
        }),
        ("beginUpdates", nothing),
        ("endUpdates", |m| {
            let obj = m.x(0);
            reload(m, obj)
        }),
        ("performBatchUpdates:completion:", |m| {
            let (obj, updates, done) = (m.x(0), m.x(2), m.x(3));
            if updates != 0 {
                crate::blocks::invoke(m, updates, &[])?;
            }
            reload(m, obj)?;
            layout_now(m, obj)?;
            if done != 0 {
                crate::blocks::invoke(m, done, &[1])?;
            }
            Ok(())
        }),
        ("dealloc", |m| {
            let obj = m.x(0);
            let state = TABLES.with(|t| t.lock().unwrap().remove(&obj));
            if let Some(state) = state {
                for v in state.views.into_values() {
                    objc::release(m, v)?;
                }
                for v in state.pool.into_values().flatten() {
                    objc::release(m, v)?;
                }
                for (_, nib) in state.cells.into_values().chain(state.headers.into_values()) {
                    objc::release(m, nib)?;
                }
            }
            let sup = objc::superclass(objc::class_named("UITableView").unwrap_or(0));
            objc::send_super(m, obj, sup, "dealloc", &[], &[]).map(drop)
        }),
    ] {
        im(cls, sel, f);
    }
    // Updates to rows and sections reload: they aren't animated.
    for sel in [
        "reloadSections:withRowAnimation:",
        "reloadRowsAtIndexPaths:withRowAnimation:",
        "reconfigureRowsAtIndexPaths:",
        "insertRowsAtIndexPaths:withRowAnimation:",
        "deleteRowsAtIndexPaths:withRowAnimation:",
        "insertSections:withRowAnimation:",
        "deleteSections:withRowAnimation:",
        "moveRowAtIndexPath:toIndexPath:",
        "moveSection:toSection:",
        "reloadSectionIndexTitles",
    ] {
        im(cls, sel, |m| {
            let obj = m.x(0);
            reload(m, obj)
        });
    }
}

fn visible_rect(obj: Id) -> Rect {
    let (o, f) = view::view(obj, |d| (d.bounds_origin, d.frame));
    Rect::new(o.x, o.y, f.width, f.height)
}

fn rows_in(obj: Id, area: Rect) -> Vec<(i64, i64)> {
    let mut rows: Vec<(i64, i64)> = tv(obj, |t| {
        t.frames
            .iter()
            .filter(|((e, _, _), f)| {
                *e == Element::Cell && f.y < area.max_y() && f.max_y() > area.y && f.height > 0.0
            })
            .map(|((_, s, r), _)| (*s, *r))
            .collect()
    });
    rows.sort();
    rows
}

/// Scrolls so a row shows at `pos` (or just into view), within the
/// content.
fn scroll_to(m: &mut dyn Machine, obj: Id, s: i64, r: i64, pos: u64) -> Result<()> {
    let f = frame_of(m, obj, &(Element::Cell, s, r))?;
    let visible = visible_rect(obj);
    objc::send(m, obj, "adjustedContentInset", &[])?;
    let (top, bottom) = (m.d(0), m.d(2));
    objc::send(m, obj, "contentSize", &[])?;
    let content_h = m.d(1);
    let y = match pos {
        SCROLL_TOP => f.y - top,
        SCROLL_MIDDLE => f.y + f.height / 2.0 - visible.height / 2.0,
        SCROLL_BOTTOM => f.max_y() - visible.height + bottom,
        _ if f.y - top < visible.y => f.y - top,
        _ if f.max_y() + bottom > visible.max_y() => f.max_y() - visible.height + bottom,
        _ => return Ok(()),
    };
    let max = (content_h + bottom - visible.height).max(-top);
    let y = y.clamp(-top, max);
    objc::send_f(m, obj, "setContentOffset:", &[], &[visible.x, y]).map(drop)
}

// ---- Cells -------------------------------------------------------------------

/// A cell's content view, made with the cell.
fn content_view(m: &mut dyn Machine, cell: Id) -> Result<Id> {
    let v = props::get(cell, "_contentView");
    if v != 0 {
        return Ok(v);
    }
    let f = view::view(cell, |d| d.frame);
    let v = objc::send(m, view::view_class(), "alloc", &[])?;
    let v = objc::send_f(m, v, "initWithFrame:", &[], &[0.0, 0.0, f.width, f.height])?;
    props::set_object(m, cell, "_contentView", v)?;
    objc::release(m, v)?;
    // A cell's content view has 15pt side margins, as UIKit gives Firefox's
    // settings rows in the iOS 27.2 Simulator (lldb: the learn-more row's
    // contentView.layoutMargins.left is 15), and 11pt above and below.
    objc::send_f(m, v, "setLayoutMargins:", &[], &CONTENT_MARGINS)?;
    view::add_subview(m, cell, v)?;
    Ok(v)
}

/// A cell content view's layout margins: top, left, bottom, right.
const CONTENT_MARGINS: [f64; 4] = [11.0, 15.0, 11.0, 15.0];

fn new_label(m: &mut dyn Machine, size: f64, color: &str) -> Result<Id> {
    let label = objc::send(m, objc::class_named("UILabel").unwrap_or(0), "alloc", &[])?;
    let label = objc::send_f(m, label, "initWithFrame:", &[], &[0.0; 4])?;
    let font_cls = objc::class_named("UIFont").unwrap_or(0);
    let font = objc::send_f(m, font_cls, "systemFontOfSize:", &[], &[size])?;
    objc::send(m, label, "setFont:", &[font])?;
    let color_cls = objc::class_named("UIColor").unwrap_or(0);
    let c = objc::send(m, color_cls, color, &[])?;
    objc::send(m, label, "setTextColor:", &[c])?;
    Ok(label)
}

/// One of a cell's built-in subviews, made the first time it's asked for
/// and added to the content view.
fn cell_part(m: &mut dyn Machine, cell: Id, key: &str) -> Result<Id> {
    let v = props::get(cell, key);
    if v != 0 {
        return Ok(v);
    }
    let style = props::get(cell, "_cellStyle");
    let v = match key {
        "_textLabel" => new_label(m, 17.0, "labelColor")?,
        "_detailTextLabel" => {
            let (size, color) = match style {
                CELL_SUBTITLE => (15.0, "secondaryLabelColor"),
                CELL_VALUE2 => (17.0, "labelColor"),
                _ => (17.0, "secondaryLabelColor"),
            };
            let l = new_label(m, size, color)?;
            if style == CELL_VALUE1 {
                // NSTextAlignmentRight.
                objc::send(m, l, "setTextAlignment:", &[2])?;
            }
            l
        }
        _ => {
            let cls = objc::class_named("UIImageView").unwrap_or(0);
            let v = objc::send(m, cls, "alloc", &[])?;
            objc::send_f(m, v, "initWithFrame:", &[], &[0.0; 4])?
        }
    };
    props::set_object(m, cell, key, v)?;
    objc::release(m, v)?;
    let content = content_view(m, cell)?;
    view::add_subview(m, content, v)?;
    Ok(v)
}

/// The width of the reorder control an editing row shows at its right
/// end, measured in the iOS 27.2 Simulator (Firefox's Settings > Search):
/// a 1pt divider 56pt from the row's end, then three bars.
const REORDER_WIDTH: f64 = 56.0;
/// The room between an accessory view and the reorder control.
const REORDER_GAP: f64 = 8.0;

/// Whether a cell shows its editing accessories, as UIKit does while the
/// cell is editing.
fn editing(cell: Id) -> bool {
    props::get(cell, "isEditing") & 0xff != 0
}

/// The accessory view a cell shows: its `editingAccessoryView` while
/// editing, else its `accessoryView`.
fn shown_accessory_view(cell: Id) -> Id {
    let key = if editing(cell) {
        "editingAccessoryView"
    } else {
        "accessoryView"
    };
    props::get(cell, key)
}

/// The accessory type a cell shows, by the same rule.
fn shown_accessory_type(cell: Id) -> u64 {
    let key = if editing(cell) {
        "editingAccessoryType"
    } else {
        "accessoryType"
    };
    props::get(cell, key)
}

/// The width of the reorder control, when the cell shows one.
fn reorder_width(cell: Id) -> f64 {
    if editing(cell) && props::get(cell, "_reorders") != 0 {
        REORDER_WIDTH
    } else {
        0.0
    }
}

/// How much of a cell's width its accessory and reorder control take from
/// the content view.
fn accessory_width(cell: Id) -> f64 {
    let reorder = reorder_width(cell);
    let custom = shown_accessory_view(cell);
    if custom != 0 {
        let end = if reorder > 0.0 {
            REORDER_GAP
        } else {
            ACCESSORY_END
        };
        return reorder + end + view::view(custom, |d| d.frame.width) + CELL_MARGIN;
    }
    reorder
        + match shown_accessory_type(cell) {
            0 => 0.0,
            ACCESSORY_DETAIL | ACCESSORY_DETAIL_DISCLOSURE => 52.0,
            _ => 36.0,
        }
}

/// The room a subtitle cell leaves above and below its two labels, and
/// between them: Firefox's settings rows with a subtitle in the iOS 27.2
/// Simulator are 56pt, a 17pt title at y 9 and a 12pt subtitle 2pt under
/// it, 10.33pt above the bottom.
const SUBTITLE_TOP: f64 = 9.0;
const SUBTITLE_GAP: f64 = 2.0;
const SUBTITLE_BOTTOM: f64 = 31.0 / 3.0;

/// The standard height of a cell that only uses its built-in labels: a
/// subtitle cell with a subtitle is as tall as both labels and the room
/// around them, at least the default.
fn standard_height(m: &mut dyn Machine, cell: Id, default: f64, width: f64) -> Result<f64> {
    let detail = props::get(cell, "_detailTextLabel");
    let has_detail =
        detail != 0 && super::view::label_string(detail).is_some_and(|t| !t.is_empty());
    if props::get(cell, "_cellStyle") != CELL_SUBTITLE || !has_detail {
        return Ok(default);
    }
    let w = (width - accessory_width(cell) - 2.0 * CELL_MARGIN).max(1.0);
    let text = props::get(cell, "_textLabel");
    let th = if text != 0 {
        label_height(m, text, w)?
    } else {
        0.0
    };
    let dh = label_height(m, detail, w)?;
    let h = SUBTITLE_TOP + th + SUBTITLE_GAP + dh + SUBTITLE_BOTTOM;
    let scale = crate::env::scale();
    Ok(default.max(((h * scale) - 1e-6).ceil() / scale))
}

/// A label's width on one line. A multi-line label is measured unwrapped,
/// not at its old frame's width.
fn label_width(m: &mut dyn Machine, label: Id) -> Result<f64> {
    if let Some(s) = view::wrapping_label_size(label, 0.0) {
        return Ok(s.width);
    }
    // Already rounded to the screen's pixels.
    objc::send(m, label, "intrinsicContentSize", &[])?;
    Ok(m.d(0).max(0.0))
}

/// A label's height when it wraps at `width`.
fn label_height(m: &mut dyn Machine, label: Id, width: f64) -> Result<f64> {
    if let Some(s) = view::wrapping_label_size(label, width) {
        return Ok(s.height);
    }
    objc::send(m, label, "intrinsicContentSize", &[])?;
    Ok(m.d(1).max(0.0))
}

/// Lays out a cell: the content view beside the accessory, and the
/// built-in image and labels in the content view by the cell's style.
fn cell_layout_subviews(m: &mut dyn Machine) -> Result<()> {
    let cell = m.x(0);
    let f = view::view(cell, |d| d.frame);
    let acc = accessory_width(cell);
    let content = content_view(m, cell)?;
    view::set_frame(
        m,
        content,
        Rect::new(0.0, 0.0, (f.width - acc).max(0.0), f.height),
    )?;
    // UIKit puts its own labels and image view back in the content view
    // when an app has taken them out (Firefox empties the content view in
    // prepareForReuse and still shows the labels).
    for key in ["_imageView", "_textLabel", "_detailTextLabel"] {
        let v = props::get(cell, key);
        if v != 0 && view::view(v, |d| d.superview) == 0 {
            view::add_subview(m, content, v)?;
        }
    }
    for key in ["backgroundView", "selectedBackgroundView"] {
        let bg = props::get(cell, key);
        if bg != 0 {
            view::set_frame(m, bg, Rect::new(0.0, 0.0, f.width, f.height))?;
        }
    }
    // Only the accessory view for the cell's editing state is shown.
    let custom = shown_accessory_view(cell);
    for key in ["accessoryView", "editingAccessoryView"] {
        let v = props::get(cell, key);
        if v != 0 && v != custom && view::view(v, |d| d.superview) == cell {
            view::remove_from_superview(m, v)?;
        }
    }
    if custom != 0 {
        if view::view(custom, |d| d.superview) != cell {
            view::add_subview(m, cell, custom)?;
        }
        let reorder = reorder_width(cell);
        let end = if reorder > 0.0 {
            REORDER_GAP
        } else {
            ACCESSORY_END
        };
        let a = view::view(custom, |d| d.frame);
        view::set_frame(
            m,
            custom,
            Rect::new(
                f.width - reorder - end - a.width,
                ((f.height - a.height) / 2.0).round(),
                a.width,
                a.height,
            ),
        )?;
    }
    let cw = (f.width - acc).max(0.0);
    let mut x = CELL_MARGIN;
    let image_view = props::get(cell, "_imageView");
    if image_view != 0 {
        let img = view::view(image_view, |d| d.image.unwrap_or(0));
        if img != 0 {
            let s = super::image::image_size(img);
            view::set_frame(
                m,
                image_view,
                Rect::new(x, ((f.height - s.height) / 2.0).round(), s.width, s.height),
            )?;
            x += s.width + CELL_MARGIN;
        } else {
            view::set_frame(m, image_view, Rect::default())?;
        }
    }
    let right = cw - if acc > 0.0 { 0.0 } else { CELL_MARGIN };
    let text = props::get(cell, "_textLabel");
    let detail = props::get(cell, "_detailTextLabel");
    let detail_shown =
        detail != 0 && super::view::label_string(detail).is_some_and(|t| !t.is_empty());
    let style = props::get(cell, "_cellStyle");
    match style {
        CELL_SUBTITLE if detail_shown => {
            let width = (right - x).max(0.0);
            let th = if text != 0 {
                label_height(m, text, width)?
            } else {
                0.0
            };
            let dh = label_height(m, detail, width)?;
            // Centred, a little above the middle, as the room above is
            // less than the room below.
            let content = th + SUBTITLE_GAP + dh;
            let scale = crate::env::scale();
            let top = ((f.height - content - (SUBTITLE_BOTTOM - SUBTITLE_TOP)) / 2.0 * scale)
                .round()
                / scale;
            if text != 0 {
                view::set_frame(m, text, Rect::new(x, top, (right - x).max(0.0), th))?;
            }
            view::set_frame(
                m,
                detail,
                Rect::new(x, top + th + SUBTITLE_GAP, (right - x).max(0.0), dh),
            )?;
        }
        CELL_VALUE1 | CELL_VALUE2 if detail_shown => {
            let tw = if text != 0 {
                label_width(m, text)?
            } else {
                0.0
            };
            let dw = label_width(m, detail)?;
            if style == CELL_VALUE2 {
                let split = x + 91.0;
                if text != 0 {
                    view::set_frame(
                        m,
                        text,
                        Rect::new(x, 0.0, (split - x - 6.0).max(0.0), f.height),
                    )?;
                }
                view::set_frame(
                    m,
                    detail,
                    Rect::new(split, 0.0, (right - split).max(0.0), f.height),
                )?;
            } else {
                let tw = tw.min((right - x).max(0.0));
                if text != 0 {
                    view::set_frame(m, text, Rect::new(x, 0.0, tw, f.height))?;
                }
                let dx = (right - dw).max(x + tw + 8.0);
                view::set_frame(
                    m,
                    detail,
                    Rect::new(dx, 0.0, (right - dx).max(0.0), f.height),
                )?;
            }
        }
        _ => {
            if text != 0 {
                view::set_frame(m, text, Rect::new(x, 0.0, (right - x).max(0.0), f.height))?;
            }
            if detail != 0 {
                view::set_frame(m, detail, Rect::default())?;
            }
        }
    }
    Ok(())
}

fn init_cell(m: &mut dyn Machine, obj: Id, style: u64, ident: Id, r: Rect) -> Result<Id> {
    let sup = objc::superclass(objc::class_named("UITableViewCell").unwrap_or(0));
    let obj = objc::send_super(
        m,
        obj,
        sup,
        "initWithFrame:",
        &[],
        &[r.x, r.y, r.width, r.height],
    )?;
    if obj == 0 {
        return Ok(0);
    }
    props::set_raw(obj, "_cellStyle", style);
    if ident != 0 {
        let copy = objc::send(m, ident, "copy", &[])?;
        props::set_object(m, obj, "reuseIdentifier", copy)?;
        objc::release(m, copy)?;
    }
    let content = content_view(m, obj)?;
    view::view(content, |d| d.autoresizing = FLEXIBLE_SIZE);
    Ok(obj)
}

/// Draws a cell's highlight, accessory and separator.
/// The reorder control: a divider down the row at the control's left edge
/// and three grey bars, as the iOS 27.2 Simulator draws them.
fn reorder_ops(rect: Rect, mid: f64, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let left = rect.max_x() - REORDER_WIDTH;
    let divider = Color::rgba(0.91, 0.91, 0.91, 1.0);
    ops.push(DrawOp::Path {
        path: rounded_rect(Rect::new(left, rect.y, 1.0, rect.height), [0.0; 4]),
        color: divider.with_alpha_scaled(alpha),
        stroke: None,
        clip,
    });
    let bar = Color::rgba(0.773, 0.773, 0.78, 1.0);
    let (x0, x1, thick) = (rect.max_x() - 44.0, rect.max_x() - 23.0, 1.4);
    for i in [-1.0, 0.0, 1.0] {
        let cy = mid + 0.5 + i * 4.8;
        ops.push(DrawOp::Path {
            path: rounded_rect(Rect::new(x0, cy - thick / 2.0, x1 - x0, thick), [0.0; 4]),
            color: bar.with_alpha_scaled(alpha),
            stroke: None,
            clip,
        });
    }
}

pub(crate) fn cell_ops(obj: Id, rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let on =
        props::get(obj, "isSelected") & 0xff != 0 || props::get(obj, "isHighlighted") & 0xff != 0;
    if on
        && props::get(obj, "selectionStyle") != 0
        && props::get(obj, "selectedBackgroundView") == 0
    {
        let layer = props::get(obj, "_layer");
        let path = crate::quartzcore::layer::rounded_clip(layer, rect)
            .unwrap_or_else(|| rounded_rect(rect, [0.0; 4]));
        ops.push(DrawOp::Path {
            path,
            color: Color::rgba(0.82, 0.82, 0.84, alpha),
            stroke: None,
            clip,
        });
    }
    let accessory = if shown_accessory_view(obj) != 0 {
        0
    } else {
        shown_accessory_type(obj)
    };
    let mid = rect.y + rect.height / 2.0;
    let reorder = reorder_width(obj);
    if reorder > 0.0 {
        reorder_ops(rect, mid, alpha, clip, ops);
    }
    let right = rect.max_x() - reorder - 20.0;
    match accessory {
        ACCESSORY_DISCLOSURE | ACCESSORY_DETAIL_DISCLOSURE => {
            // UIKit draws the chevron in a fixed grey; the cell's tint
            // colour doesn't change it (Firefox's purple-tinted settings
            // rows show grey chevrons in the iOS 27.2 Simulator).
            let c = Color::rgba(0.235, 0.235, 0.263, 0.3);
            let (w, h) = (7.0, 13.0);
            // Its point reaches 20.33pt inside the cell's trailing edge
            // (Firefox's Settings > Search rows, iOS 27.2 Simulator).
            let x = right - w - 2.0;
            ops.push(DrawOp::Path {
                path: vec![
                    PathEl::MoveTo(Point {
                        x,
                        y: mid - h / 2.0,
                    }),
                    PathEl::LineTo(Point { x: x + w, y: mid }),
                    PathEl::LineTo(Point {
                        x,
                        y: mid + h / 2.0,
                    }),
                ],
                color: c.with_alpha_scaled(alpha),
                stroke: Some(Stroke {
                    round_cap: true,
                    ..Stroke::solid(2.2)
                }),
                clip,
            });
        }
        ACCESSORY_CHECKMARK => {
            let c = super::image::view_tint(obj);
            let x = right - 14.0;
            ops.push(DrawOp::Path {
                path: vec![
                    PathEl::MoveTo(Point { x, y: mid }),
                    PathEl::LineTo(Point {
                        x: x + 5.0,
                        y: mid + 5.5,
                    }),
                    PathEl::LineTo(Point {
                        x: x + 14.0,
                        y: mid - 6.5,
                    }),
                ],
                color: c.with_alpha_scaled(alpha),
                stroke: Some(Stroke {
                    round_cap: true,
                    ..Stroke::solid(2.2)
                }),
                clip,
            });
        }
        _ => {}
    }
    if props::get(obj, "_showsSeparator") != 0 {
        let own = [0, 1, 2, 3].map(|i| get_f(obj, &format!("separatorInset.{i}")));
        let own_set = props::get(obj, "_separatorInsetSet") != 0;
        let (mut left, right_inset) = if own_set {
            (own[1], own[3])
        } else {
            (
                get_f(obj, "_tableSeparatorLeft"),
                get_f(obj, "_tableSeparatorRight"),
            )
        };
        // The separator starts under the text, past the image.
        let image_view = props::get(obj, "_imageView");
        if !own_set && image_view != 0 && view::view(image_view, |d| d.image.unwrap_or(0)) != 0 {
            let f = view::view(image_view, |d| d.frame);
            left = left.max(f.max_x() + CELL_MARGIN);
        }
        let right_inset = if props::get(obj, "_tableStyle") == STYLE_PLAIN || own_set {
            right_inset
        } else {
            right_inset.max(CELL_MARGIN)
        };
        let c = super::style::color_value(props::get(obj, "_separatorColor"))
            .unwrap_or(Color::rgba(0.235, 0.235, 0.263, 0.29));
        let h = SEPARATOR_WEIGHT;
        let line = Rect::new(
            rect.x + left,
            rect.max_y() - h,
            (rect.width - left - right_inset).max(0.0),
            h,
        );
        ops.push(DrawOp::Fill {
            rect: line,
            color: c.with_alpha_scaled(alpha),
            clip,
        });
    }
}

fn setup_cells() {
    use objc::add_method as im;
    let cell = class("UITableViewCell", Some(view::view_class()));
    props::copies(cell, &["reuseIdentifier"]);
    props::scalars(
        cell,
        &[
            ("isSelected", 0),
            ("isHighlighted", 0),
            // UITableViewCellSelectionStyleDefault.
            ("selectionStyle", 3),
            ("accessoryType", 0),
            ("editingAccessoryType", 0),
            ("editingStyle", 0),
            ("isEditing", 0),
            ("showsReorderControl", 0),
            ("shouldIndentWhileEditing", 1),
            ("indentationLevel", 0),
            ("focusStyle", 0),
            ("userInteractionEnabledWhileDragging", 0),
            ("automaticallyUpdatesContentConfiguration", 1),
            ("automaticallyUpdatesBackgroundConfiguration", 1),
        ],
    );
    props::doubles(cell, &[("indentationWidth", 10.0)]);
    props::objects(
        cell,
        &[
            "_contentView",
            "_textLabel",
            "_detailTextLabel",
            "_imageView",
            "backgroundView",
            "selectedBackgroundView",
            "multipleSelectionBackgroundView",
            "accessoryView",
            "editingAccessoryView",
            "contentConfiguration",
            "backgroundConfiguration",
        ],
    );
    super::collection::insets_property(cell, "separatorInset", "_setSeparatorInsetValue:");
    for (sel, f) in [
        (
            "initWithStyle:reuseIdentifier:",
            (|m: &mut dyn Machine| {
                let (obj, style, ident) = (m.x(0), m.x(2), m.x(3));
                let obj = init_cell(m, obj, style, ident, Rect::new(0.0, 0.0, 320.0, 44.0))?;
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithFrame:", |m| {
            let obj = m.x(0);
            let r = rect_arg(m, 0);
            let obj = init_cell(m, obj, 0, 0, r)?;
            ret(m, obj)
        }),
        ("contentView", |m| {
            let obj = m.x(0);
            let v = content_view(m, obj)?;
            ret(m, v)
        }),
        ("textLabel", |m| {
            let obj = m.x(0);
            let v = cell_part(m, obj, "_textLabel")?;
            ret(m, v)
        }),
        ("detailTextLabel", |m| {
            let obj = m.x(0);
            if props::get(obj, "_cellStyle") == 0 {
                return ret(m, 0);
            }
            let v = cell_part(m, obj, "_detailTextLabel")?;
            ret(m, v)
        }),
        ("imageView", |m| {
            let obj = m.x(0);
            let v = cell_part(m, obj, "_imageView")?;
            ret(m, v)
        }),
        ("setSeparatorInset:", |m| {
            let obj = m.x(0);
            for i in 0..4 {
                set_f(obj, &format!("separatorInset.{i}"), m.d(i));
            }
            props::set_raw(obj, "_separatorInsetSet", 1);
            Ok(())
        }),
        ("setAccessoryType:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            props::set_raw(obj, "accessoryType", v);
            objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
        }),
        ("setAccessoryView:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            let old = props::get(obj, "accessoryView");
            if old != 0 && view::view(old, |d| d.superview) == obj {
                view::remove_from_superview(m, old)?;
            }
            props::set_object(m, obj, "accessoryView", v)?;
            if v != 0 {
                view::add_subview(m, obj, v)?;
            }
            objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
        }),
        ("setEditingAccessoryType:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            props::set_raw(obj, "editingAccessoryType", v);
            objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
        }),
        ("setEditingAccessoryView:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            let old = props::get(obj, "editingAccessoryView");
            if old != 0 && view::view(old, |d| d.superview) == obj {
                view::remove_from_superview(m, old)?;
            }
            // Laid out, and added, when the cell is editing.
            props::set_object(m, obj, "editingAccessoryView", v)?;
            objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
        }),
        ("setShowsReorderControl:", |m| {
            let (obj, on) = (m.x(0), bool_arg(m, 2));
            props::set_raw(obj, "showsReorderControl", on as u64);
            objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
        }),
        ("setBackgroundView:", |m| {
            let (obj, bg) = (m.x(0), m.x(2));
            place_background(m, obj, "backgroundView", bg, 0)
        }),
        ("setSelectedBackgroundView:", |m| {
            let (obj, bg) = (m.x(0), m.x(2));
            place_background(m, obj, "selectedBackgroundView", bg, 1)
        }),
        ("setSelected:", |m| {
            let (obj, on) = (m.x(0), m.x(2) & 0xff);
            objc::send(m, obj, "setSelected:animated:", &[on, 0]).map(drop)
        }),
        ("setSelected:animated:", |m| {
            let (obj, on) = (m.x(0), bool_arg(m, 2));
            props::set_raw(obj, "isSelected", on as u64);
            super::cellconfig::mark(obj);
            update_backgrounds(obj);
            Ok(())
        }),
        ("setHighlighted:", |m| {
            let (obj, on) = (m.x(0), m.x(2) & 0xff);
            objc::send(m, obj, "setHighlighted:animated:", &[on, 0]).map(drop)
        }),
        ("setHighlighted:animated:", |m| {
            let (obj, on) = (m.x(0), bool_arg(m, 2));
            props::set_raw(obj, "isHighlighted", on as u64);
            super::cellconfig::mark(obj);
            update_backgrounds(obj);
            Ok(())
        }),
        ("setEditing:", |m| {
            let (obj, on) = (m.x(0), m.x(2) & 0xff);
            objc::send(m, obj, "setEditing:animated:", &[on, 0]).map(drop)
        }),
        ("setEditing:animated:", |m| {
            let (obj, on) = (m.x(0), bool_arg(m, 2));
            props::set_raw(obj, "isEditing", on as u64);
            super::cellconfig::mark(obj);
            objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
        }),
        ("prepareForReuse", nothing),
        ("layoutSubviews", cell_layout_subviews),
        ("sizeThatFits:", |m| {
            let (obj, w) = (m.x(0), m.d(0));
            let style = props::get(obj, "_tableStyle");
            let default = if style == STYLE_PLAIN {
                PLAIN_ROW_HEIGHT
            } else {
                GROUPED_ROW_HEIGHT
            };
            let h = standard_height(m, obj, default, w)?;
            super::ret_size(
                m,
                Size {
                    width: w,
                    height: h,
                },
            )
        }),
    ] {
        im(cell, sel, f);
    }

    let hf = class("UITableViewHeaderFooterView", Some(view::view_class()));
    props::copies(hf, &["reuseIdentifier"]);
    props::objects(
        hf,
        &[
            "_contentView",
            "_textLabel",
            "_detailTextLabel",
            "backgroundView",
            "contentConfiguration",
            "backgroundConfiguration",
        ],
    );
    props::scalars(hf, &[("automaticallyUpdatesContentConfiguration", 1)]);
    for (sel, f) in [
        (
            "initWithReuseIdentifier:",
            (|m: &mut dyn Machine| {
                let (obj, ident) = (m.x(0), m.x(2));
                let obj = init_header(m, obj, ident, Rect::new(0.0, 0.0, 320.0, 28.0))?;
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithFrame:", |m| {
            let obj = m.x(0);
            let r = rect_arg(m, 0);
            let obj = init_header(m, obj, 0, r)?;
            ret(m, obj)
        }),
        ("contentView", |m| {
            let obj = m.x(0);
            let v = content_view(m, obj)?;
            ret(m, v)
        }),
        ("textLabel", |m| {
            let obj = m.x(0);
            let v = props::get(obj, "_textLabel");
            if v != 0 {
                return ret(m, v);
            }
            let l = new_label(m, TITLE_FONT_SIZE, "secondaryLabelColor")?;
            // Titles wrap.
            objc::send(m, l, "setNumberOfLines:", &[0])?;
            props::set_object(m, obj, "_textLabel", l)?;
            objc::release(m, l)?;
            let content = content_view(m, obj)?;
            view::add_subview(m, content, l)?;
            ret(m, l)
        }),
        ("detailTextLabel", |m| {
            let obj = m.x(0);
            let v = props::get(obj, "_detailTextLabel");
            if v != 0 {
                return ret(m, v);
            }
            let l = new_label(m, TITLE_FONT_SIZE, "secondaryLabelColor")?;
            props::set_object(m, obj, "_detailTextLabel", l)?;
            objc::release(m, l)?;
            let content = content_view(m, obj)?;
            view::add_subview(m, content, l)?;
            ret(m, l)
        }),
        ("setBackgroundView:", |m| {
            let (obj, bg) = (m.x(0), m.x(2));
            place_background(m, obj, "backgroundView", bg, 0)
        }),
        ("prepareForReuse", nothing),
        ("setNeedsUpdateConfiguration", nothing),
        ("layoutSubviews", |m| {
            // The title sits at the bottom of a header and the top of a
            // footer, inset like the rows' text.
            let obj = m.x(0);
            let f = view::view(obj, |d| d.frame);
            let content = content_view(m, obj)?;
            view::set_frame(m, content, Rect::new(0.0, 0.0, f.width, f.height))?;
            let bg = props::get(obj, "backgroundView");
            if bg != 0 {
                view::set_frame(m, bg, Rect::new(0.0, 0.0, f.width, f.height))?;
            }
            let label = props::get(obj, "_textLabel");
            if label == 0 {
                return Ok(());
            }
            let w = (f.width - 2.0 * CELL_MARGIN).max(0.0);
            let footer = props::get(obj, "_isFooter") != 0;
            let grouped = props::get(obj, "_tableStyle") != STYLE_PLAIN;
            let text = super::view::label_string(label).unwrap_or_default();
            let h = title_height(&text, w);
            let y = if footer && grouped {
                FOOTER_TITLE_TOP
            } else if grouped {
                (f.height - HEADER_TITLE_BOTTOM - h).max(0.0)
            } else {
                ((f.height - h) / 2.0).round()
            };
            view::set_frame(m, label, Rect::new(CELL_MARGIN, y, w, h))
        }),
    ] {
        im(hf, sel, f);
    }
}

fn init_header(m: &mut dyn Machine, obj: Id, ident: Id, r: Rect) -> Result<Id> {
    let sup = objc::superclass(objc::class_named("UITableViewHeaderFooterView").unwrap_or(0));
    let obj = objc::send_super(
        m,
        obj,
        sup,
        "initWithFrame:",
        &[],
        &[r.x, r.y, r.width, r.height],
    )?;
    if obj == 0 {
        return Ok(0);
    }
    if ident != 0 {
        let copy = objc::send(m, ident, "copy", &[])?;
        props::set_object(m, obj, "reuseIdentifier", copy)?;
        objc::release(m, copy)?;
    }
    let content = content_view(m, obj)?;
    view::view(content, |d| d.autoresizing = FLEXIBLE_SIZE);
    Ok(obj)
}

/// Backgrounds go behind the content view, the selected one in front of
/// the plain one.
fn place_background(m: &mut dyn Machine, cell: Id, key: &str, bg: Id, index: usize) -> Result<()> {
    let old = props::get(cell, key);
    if old != 0 && view::view(old, |d| d.superview) == cell {
        view::remove_from_superview(m, old)?;
    }
    props::set_object(m, cell, key, bg)?;
    if bg != 0 {
        let f = view::view(cell, |d| d.frame);
        view::set_frame(m, bg, Rect::new(0.0, 0.0, f.width, f.height))?;
        view::add_subview(m, cell, bg)?;
        view::view(cell, |d| {
            d.subviews.retain(|&s| s != bg);
            let at = index.min(d.subviews.len());
            d.subviews.insert(at, bg);
        });
    }
    update_backgrounds(cell);
    Ok(())
}

fn update_backgrounds(cell: Id) {
    let on =
        props::get(cell, "isSelected") & 0xff != 0 || props::get(cell, "isHighlighted") & 0xff != 0;
    let sel = props::get(cell, "selectedBackgroundView");
    if sel != 0 {
        view::view(sel, |d| d.hidden = !on);
    }
}

// ---- UITableViewController ---------------------------------------------------

fn setup_controller() {
    use objc::add_method as im;
    let vc = objc::class_named("UIViewController");
    let cls = class("UITableViewController", vc);
    props::scalars(
        cls,
        &[("_tableStyle", 0), ("clearsSelectionOnViewWillAppear", 1)],
    );
    props::objects(cls, &["refreshControl", "_tableView"]);
    for (sel, f) in [
        (
            "initWithStyle:",
            (|m: &mut dyn Machine| {
                let (obj, style) = (m.x(0), m.x(2));
                // UIViewController's own initializer, not sent to a
                // subclass that may not have inherited it.
                let vc = objc::class_named("UIViewController").unwrap_or(0);
                let obj = objc::send_super(m, obj, vc, "initWithNibName:bundle:", &[0, 0], &[])?;
                if obj != 0 {
                    props::set_raw(obj, "_tableStyle", style);
                }
                ret(m, obj)
            }) as HostFn,
        ),
        ("loadView", |m| {
            let obj = m.x(0);
            let mut table = props::get(obj, "_tableView");
            if table == 0 {
                let b = super::style::screen_bounds();
                let cls = objc::class_named("UITableView").unwrap_or(0);
                let t = objc::send(m, cls, "alloc", &[])?;
                let style = props::get(obj, "_tableStyle");
                table = objc::send_f(
                    m,
                    t,
                    "initWithFrame:style:",
                    &[style],
                    &[b.x, b.y, b.width, b.height],
                )?;
                objc::send(m, table, "setDataSource:", &[obj])?;
                objc::send(m, table, "setDelegate:", &[obj])?;
                props::set_object(m, obj, "_tableView", table)?;
                objc::release(m, table)?;
            }
            objc::send(m, obj, "setView:", &[table]).map(drop)
        }),
        ("tableView", |m| {
            let obj = m.x(0);
            objc::send(m, obj, "view", &[])?;
            let t = props::get(obj, "_tableView");
            ret(m, t)
        }),
        ("setTableView:", |m| {
            let (obj, t) = (m.x(0), m.x(2));
            props::set_object(m, obj, "_tableView", t)?;
            objc::send(m, obj, "setView:", &[t]).map(drop)
        }),
        ("numberOfSectionsInTableView:", |m| ret(m, 1)),
        ("tableView:numberOfRowsInSection:", |m| ret(m, 0)),
        ("viewWillAppear:", |m| {
            let (obj, animated) = (m.x(0), m.x(2));
            let sup = objc::superclass(objc::class_named("UITableViewController").unwrap_or(0));
            objc::send_super(m, obj, sup, "viewWillAppear:", &[animated], &[])?;
            if props::get(obj, "clearsSelectionOnViewWillAppear") & 0xff != 0 {
                let t = props::get(obj, "_tableView");
                if t != 0 {
                    let all: Vec<(i64, i64)> = tv(t, |x| x.selected.iter().copied().collect());
                    for (s, r) in all {
                        deselect(m, t, s, r)?;
                    }
                }
            }
            Ok(())
        }),
    ] {
        im(cls, sel, f);
    }
}

pub(crate) fn setup() {
    setup_table_view();
    setup_cells();
    setup_controller();
}
