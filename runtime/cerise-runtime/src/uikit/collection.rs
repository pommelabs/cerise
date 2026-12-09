//! Collection views: `UICollectionView`, its reusable cells and
//! supplementary views, `UICollectionViewLayout` and its attributes, the
//! flow layout, and the compositional layout with its items, groups,
//! sections, dimensions and supplementary and decoration items.
//!
//! Written from Apple's UIKit documentation. The collection view asks its
//! layout for every element's attributes through the public layout
//! methods (`prepareLayout`, `collectionViewContentSize`,
//! `layoutAttributesForElementsInRect:`), so app-defined layouts work too.
//! It makes a view for every element, not only the visible ones, which
//! suits the sizes of collections apps show at once. Sizes with estimated
//! dimensions are measured with Auto Layout (`systemLayoutSizeFittingSize:`)
//! as self-sizing cells are. Animations of updates aren't modelled: batch
//! updates reload.

use std::collections::{BTreeSet, HashMap};
use std::sync::Mutex;

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, point_arg, rect_arg, ret, ret_bool, ret_rect, ret_size, size_arg, view};
use crate::foundation::indexpath::{index_path, section_item};
use crate::foundation::{collections, props, string, string_value};
use crate::graphics::{Point, Rect, Size};
use crate::objc::{self, Class, Id};

// UICollectionElementCategory.
const CATEGORY_CELL: u64 = 0;
const CATEGORY_SUPPLEMENTARY: u64 = 1;
const CATEGORY_DECORATION: u64 = 2;

// NSRectAlignment.
const ALIGN_TOP: u64 = 1;
const ALIGN_TOP_LEADING: u64 = 2;
const ALIGN_BOTTOM_LEADING: u64 = 4;
const ALIGN_BOTTOM: u64 = 5;
const ALIGN_BOTTOM_TRAILING: u64 = 6;
const ALIGN_TOP_TRAILING: u64 = 8;

/// UIViewAutoresizingFlexibleWidth | FlexibleHeight.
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

fn ret_d4(m: &mut dyn Machine, v: [f64; 4]) -> Result<()> {
    for (i, x) in v.into_iter().enumerate() {
        m.set_d(i, x);
    }
    Ok(())
}

/// A four-double struct property (`NSDirectionalEdgeInsets`,
/// `UIEdgeInsets`) kept as `{name}.0` to `{name}.3`, with its getter and
/// setter.
pub(crate) fn insets_property(cls: Class, getter: &'static str, setter: &'static str) {
    objc::add_method(cls, getter, |m| {
        let (obj, sel) = (m.x(0), m.x(1));
        let name = objc::sel_name(sel);
        let v = read_d4(obj, &name);
        ret_d4(m, v)
    });
    objc::add_method(cls, setter, |m| {
        let (obj, sel) = (m.x(0), m.x(1));
        let s = objc::sel_name(sel);
        let name = s
            .strip_prefix("set")
            .and_then(|r| r.strip_suffix(':'))
            .map(|r| {
                let mut c = r.chars();
                c.next()
                    .map(|f| f.to_lowercase().collect::<String>() + c.as_str())
                    .unwrap_or_default()
            })
            .unwrap_or_default();
        for i in 0..4 {
            set_f(obj, &format!("{name}.{i}"), m.d(i));
        }
        Ok(())
    });
}

pub(crate) fn read_d4(obj: Id, name: &str) -> [f64; 4] {
    [0, 1, 2, 3].map(|i| get_f(obj, &format!("{name}.{i}")))
}

fn size_property(cls: Class, getter: &'static str, setter: &'static str) {
    objc::add_method(cls, getter, |m| {
        let (obj, sel) = (m.x(0), m.x(1));
        let name = objc::sel_name(sel);
        let s = Size {
            width: get_f(obj, &format!("{name}.w")),
            height: get_f(obj, &format!("{name}.h")),
        };
        ret_size(m, s)
    });
    objc::add_method(cls, setter, |m| {
        let (obj, sel) = (m.x(0), m.x(1));
        let s = objc::sel_name(sel);
        let r = s.strip_prefix("set").and_then(|r| r.strip_suffix(':'));
        let name = r
            .map(|r| r[..1].to_lowercase() + &r[1..])
            .unwrap_or_default();
        set_f(obj, &format!("{name}.w"), m.d(0));
        set_f(obj, &format!("{name}.h"), m.d(1));
        let cv = props::get(obj, "collectionView");
        invalidate(m, cv)
    });
}

fn size_of(obj: Id, name: &str) -> Size {
    Size {
        width: get_f(obj, &format!("{name}.w")),
        height: get_f(obj, &format!("{name}.h")),
    }
}

// ---- Collection view state ---------------------------------------------------

/// What kind of element: a cell, or a supplementary or decoration view of
/// an element kind.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Element {
    Cell,
    Supplementary(String),
    Decoration(String),
}

type Key = (Element, i64, i64);

#[derive(Default)]
struct Cv {
    /// The views shown for each element, retained.
    views: HashMap<Key, Id>,
    /// Views waiting for reuse by reuse identifier, retained.
    pool: HashMap<String, Vec<Id>>,
    /// Registered cell classes or nibs by reuse identifier.
    cells: HashMap<String, (Id, Id)>,
    /// Registered supplementary classes or nibs by kind and identifier.
    supplementaries: HashMap<(String, String), (Id, Id)>,
    /// Item counts by section, from the data source.
    counts: Option<Vec<i64>>,
    /// Measured sizes of self-sizing elements by key and fitting width.
    measured: HashMap<(Key, u64), Size>,
    selected: BTreeSet<(i64, i64)>,
    /// The bounds size the layout was last prepared for.
    prepared_for: Option<Size>,
    needs_prepare: bool,
}

crate::process_local! {
    static VIEWS: Mutex<HashMap<Id, Cv>> = Mutex::new(HashMap::new());
}

fn cv<R>(obj: Id, f: impl FnOnce(&mut Cv) -> R) -> R {
    VIEWS.with(|v| f(v.lock().unwrap().entry(obj).or_default()))
}

/// Marks a collection view's elements for a reload at its next layout.
fn reload(m: &mut dyn Machine, obj: Id) -> Result<()> {
    cv(obj, |c| {
        c.counts = None;
        c.measured.clear();
        c.needs_prepare = true;
    });
    objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
}

/// The layout changes; the collection view prepares it again.
fn invalidate(m: &mut dyn Machine, obj: Id) -> Result<()> {
    if obj == 0 {
        return Ok(());
    }
    cv(obj, |c| c.needs_prepare = true);
    objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
}

fn counts(m: &mut dyn Machine, obj: Id) -> Result<Vec<i64>> {
    if let Some(c) = cv(obj, |c| c.counts.clone()) {
        return Ok(c);
    }
    let ds = props::get(obj, "dataSource");
    let mut out = Vec::new();
    if ds != 0 {
        let sections = objc::send_if_responds(m, ds, "numberOfSectionsInCollectionView:", &[obj])?
            .map_or(1, |n| n as i64);
        for s in 0..sections.max(0) {
            let n = objc::send(
                m,
                ds,
                "collectionView:numberOfItemsInSection:",
                &[obj, s as u64],
            )? as i64;
            out.push(n.max(0));
        }
    }
    cv(obj, |c| c.counts = Some(out.clone()));
    Ok(out)
}

fn new_from(m: &mut dyn Machine, (cls, nib): (Id, Id)) -> Result<Id> {
    if nib != 0 {
        let objects = objc::send(m, nib, "instantiateWithOwner:options:", &[0, 0])?;
        let first = collections::items(objects)
            .into_iter()
            .find(|&o| objc::is_kind_of(o, "UICollectionReusableView"))
            .unwrap_or(0);
        return Ok(objc::retain(first));
    }
    let obj = objc::send(m, cls, "alloc", &[])?;
    objc::send_f(m, obj, "initWithFrame:", &[], &[0.0; 4])
}

/// A reusable view for `identifier`: from the reuse pool, or made from
/// its registration. Autoreleased.
fn dequeue(m: &mut dyn Machine, obj: Id, identifier: &str, reg: Option<(Id, Id)>) -> Result<Id> {
    if let Some(v) = cv(obj, |c| c.pool.get_mut(identifier).and_then(Vec::pop)) {
        objc::send(m, v, "prepareForReuse", &[])?;
        return Ok(objc::autorelease(v));
    }
    let Some(reg) = reg else {
        return crate::foundation::exception::raise(
            m,
            crate::foundation::exception::INTERNAL_INCONSISTENCY,
            &format!(
                "could not dequeue a view with identifier {identifier} - must register a nib or a class for the identifier"
            ),
        )
        .map(|()| 0);
    };
    let v = new_from(m, reg)?;
    props::set_object(m, v, "reuseIdentifier", string(identifier))?;
    Ok(objc::autorelease(v))
}

/// Puts a shown view back in the reuse pool.
fn recycle(m: &mut dyn Machine, obj: Id, v: Id) -> Result<()> {
    view::remove_from_superview(m, v)?;
    match string_value(props::get(v, "reuseIdentifier")) {
        Some(id) => cv(obj, |c| c.pool.entry(id).or_default().push(v)),
        None => objc::release(m, v)?,
    }
    Ok(())
}

/// The view for an element, asking the data source (or the layout, for
/// decorations) for it if there is none yet.
fn element_view(m: &mut dyn Machine, obj: Id, key: &Key) -> Result<Id> {
    if let Some(v) = cv(obj, |c| c.views.get(key).copied()) {
        return Ok(v);
    }
    let (elem, s, i) = key;
    let ip = index_path(vec![*s as u64, *i as u64]);
    let ds = props::get(obj, "dataSource");
    let v = match elem {
        Element::Cell if ds != 0 => {
            objc::send(m, ds, "collectionView:cellForItemAtIndexPath:", &[obj, ip])?
        }
        Element::Supplementary(kind) if ds != 0 => objc::send_if_responds(
            m,
            ds,
            "collectionView:viewForSupplementaryElementOfKind:atIndexPath:",
            &[obj, string(kind), ip],
        )?
        .unwrap_or(0),
        Element::Decoration(kind) => {
            let layout = props::get(obj, "collectionViewLayout");
            let reg = decoration_registration(layout, kind);
            match reg {
                Some(reg) => objc::autorelease(new_from(m, reg)?),
                None => 0,
            }
        }
        _ => 0,
    };
    if v == 0 {
        return Ok(0);
    }
    objc::retain(v);
    cv(obj, |c| c.views.insert(key.clone(), v));
    if view::view(v, |d| d.superview) != obj {
        view::add_subview(m, obj, v)?;
    }
    Ok(v)
}

/// The size an element's view wants at `width` (or `height`, for an
/// unknown width), for self-sizing: its Auto Layout fitting size, or its
/// estimate when it has no constraints to size it.
fn measure(m: &mut dyn Machine, obj: Id, key: Key, fixed: Size, estimate: Size) -> Result<Size> {
    let cache = (
        key.clone(),
        fixed.width.to_bits() ^ fixed.height.to_bits().rotate_left(1),
    );
    if let Some(s) = cv(obj, |c| c.measured.get(&cache).copied()) {
        return Ok(s);
    }
    let v = element_view(m, obj, &key)?;
    if v == 0 {
        return Ok(estimate);
    }
    let w = if fixed.width > 0.0 {
        fixed.width
    } else {
        estimate.width
    };
    let h = if fixed.height > 0.0 {
        fixed.height
    } else {
        estimate.height
    };
    let f = view::view(v, |d| d.frame);
    objc::send_f(m, v, "setFrame:", &[], &[f.x, f.y, w, h])?;
    let priorities = [
        if fixed.width > 0.0 {
            1000.0
        } else {
            super::autolayout::FITTING_PRIORITY
        },
        if fixed.height > 0.0 {
            1000.0
        } else {
            super::autolayout::FITTING_PRIORITY
        },
    ];
    let target = Size {
        width: fixed.width.max(0.0),
        height: fixed.height.max(0.0),
    };
    let fit = super::autolayout::fitting_size(m, v, target, priorities)?;
    let s = Size {
        width: if fixed.width > 0.0 {
            fixed.width
        } else if fit.width > 0.0 {
            fit.width
        } else {
            estimate.width
        },
        height: if fixed.height > 0.0 {
            fixed.height
        } else if fit.height > 0.0 {
            fit.height
        } else {
            estimate.height
        },
    };
    cv(obj, |c| c.measured.insert(cache, s));
    Ok(s)
}

/// Lays out the collection view: reloads what changed, prepares the
/// layout, and places a view for every element it lays out.
fn collection_layout_subviews(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let sup = objc::superclass(objc::class_named("UICollectionView").unwrap_or(0));
    objc::send_super(m, obj, sup, "layoutSubviews", &[], &[])?;
    let layout = props::get(obj, "collectionViewLayout");
    let bounds = view::view(obj, |d| d.frame);
    let size = Size {
        width: bounds.width,
        height: bounds.height,
    };
    let reloading = cv(obj, |c| c.counts.is_none());
    if reloading {
        let shown: Vec<Id> = cv(obj, |c| c.views.drain().map(|(_, v)| v).collect());
        for v in shown {
            recycle(m, obj, v)?;
        }
    }
    counts(m, obj)?;
    let prepare = cv(obj, |c| {
        let p = c.needs_prepare || c.prepared_for != Some(size);
        c.needs_prepare = false;
        c.prepared_for = Some(size);
        p
    });
    if layout == 0 {
        return Ok(());
    }
    if prepare {
        objc::send(m, layout, "prepareLayout", &[])?;
    }
    objc::send(m, layout, "collectionViewContentSize", &[])?;
    let content = Size {
        width: m.d(0),
        height: m.d(1),
    };
    let all = Rect::new(
        -1e6,
        -1e6,
        content.width.max(size.width) + 2e6,
        content.height.max(size.height) + 2e6,
    );
    let attrs = objc::send_f(
        m,
        layout,
        "layoutAttributesForElementsInRect:",
        &[],
        &[all.x, all.y, all.width, all.height],
    )?;
    let mut used = Vec::new();
    for a in collections::items(attrs) {
        let Some(key) = attributes_key(a) else {
            continue;
        };
        let isnew = cv(obj, |c| !c.views.contains_key(&key));
        let v = element_view(m, obj, &key)?;
        if v == 0 {
            continue;
        }
        used.push(key.clone());
        let f = attributes_frame(a);
        objc::send_f(m, v, "setFrame:", &[], &[f.x, f.y, f.width, f.height])?;
        let hidden = props::get(a, "isHidden") != 0;
        view::view(v, |d| d.hidden = hidden);
        objc::send(m, v, "applyLayoutAttributes:", &[a])?;
        if key.0 == Element::Cell {
            let selected = cv(obj, |c| c.selected.contains(&(key.1, key.2)));
            if selected != (props::get(v, "isSelected") != 0) {
                objc::send(m, v, "setSelected:", &[selected as u64])?;
            }
            if isnew {
                let delegate = props::get(obj, "delegate");
                let ip = index_path(vec![key.1 as u64, key.2 as u64]);
                if delegate != 0 {
                    objc::send_if_responds(
                        m,
                        delegate,
                        "collectionView:willDisplayCell:forItemAtIndexPath:",
                        &[obj, v, ip],
                    )?;
                }
            }
        }
    }
    let stale: Vec<(Key, Id)> = cv(obj, |c| {
        let gone: Vec<Key> = c
            .views
            .keys()
            .filter(|k| !used.contains(k))
            .cloned()
            .collect();
        gone.into_iter()
            .filter_map(|k| c.views.remove(&k).map(|v| (k, v)))
            .collect()
    });
    for (_, v) in stale {
        recycle(m, obj, v)?;
    }
    // Decorations go behind cells and supplementary views, after the
    // background view.
    let decorations: Vec<Id> = cv(obj, |c| {
        c.views
            .iter()
            .filter(|(k, _)| matches!(k.0, Element::Decoration(_)))
            .map(|(_, &v)| v)
            .collect()
    });
    if !decorations.is_empty() {
        let bg = props::get(obj, "backgroundView");
        view::view(obj, |d| {
            d.subviews.retain(|s| !decorations.contains(s));
            let at = d
                .subviews
                .iter()
                .position(|&s| s == bg)
                .map_or(0, |i| i + 1);
            for (n, &v) in decorations.iter().enumerate() {
                d.subviews.insert(at + n, v);
            }
        });
    }
    objc::send_f(
        m,
        obj,
        "setContentSize:",
        &[],
        &[content.width, content.height],
    )?;
    let bg = props::get(obj, "backgroundView");
    if bg != 0 {
        let b = view::view(obj, |d| d.bounds_origin);
        view::set_frame(m, bg, Rect::new(b.x, b.y, size.width, size.height))?;
    }
    Ok(())
}

fn attributes_key(a: Id) -> Option<Key> {
    let (s, i) = section_item(props::get(a, "indexPath"));
    let kind = string_value(props::get(a, "representedElementKind")).unwrap_or_default();
    Some(match props::get(a, "representedElementCategory") {
        CATEGORY_CELL => (Element::Cell, s, i),
        CATEGORY_SUPPLEMENTARY => (Element::Supplementary(kind), s, i),
        CATEGORY_DECORATION => (Element::Decoration(kind), s, i),
        _ => return None,
    })
}

fn attributes_frame(a: Id) -> Rect {
    let [x, y, w, h] = read_d4(a, "_frame");
    Rect::new(x, y, w, h)
}

fn set_attributes_frame(a: Id, r: Rect) {
    for (i, v) in [r.x, r.y, r.width, r.height].into_iter().enumerate() {
        set_f(a, &format!("_frame.{i}"), v);
    }
}

/// New layout attributes (autoreleased).
fn new_attributes(category: u64, kind: Option<&str>, s: i64, i: i64, frame: Rect) -> Id {
    let cls = objc::class_named("UICollectionViewLayoutAttributes").unwrap_or(0);
    let a = objc::create_instance(cls);
    props::set_raw(a, "representedElementCategory", category);
    if let Some(k) = kind {
        let ks = objc::retain(string(k));
        props::set_raw(a, "representedElementKind", ks);
    }
    let ip = objc::retain(index_path(vec![s as u64, i as u64]));
    props::set_raw(a, "indexPath", ip);
    set_attributes_frame(a, frame);
    objc::autorelease(a)
}

fn key_of(m: &mut dyn Machine, obj: Id, v: Id) -> Option<Key> {
    let _ = m;
    cv(obj, |c| {
        c.views
            .iter()
            .find(|(_, &x)| x == v)
            .map(|(k, _)| k.clone())
    })
}

/// The cell at a point in the collection view's content, if any.
fn item_at(obj: Id, p: Point) -> Option<(i64, i64)> {
    cv(obj, |c| {
        c.views.iter().find_map(|((e, s, i), &v)| {
            let f = view::view(v, |d| d.frame);
            (*e == Element::Cell
                && p.x >= f.x
                && p.x < f.x + f.width
                && p.y >= f.y
                && p.y < f.y + f.height)
                .then_some((*s, *i))
        })
    })
}

fn select(m: &mut dyn Machine, obj: Id, s: i64, i: i64, notify: bool) -> Result<()> {
    let delegate = props::get(obj, "delegate");
    let ip = index_path(vec![s as u64, i as u64]);
    if notify && delegate != 0 {
        let ok = objc::send_if_responds(
            m,
            delegate,
            "collectionView:shouldSelectItemAtIndexPath:",
            &[obj, ip],
        )?;
        if ok.is_some_and(|v| v & 0xff == 0) {
            return Ok(());
        }
    }
    let multiple = props::get(obj, "allowsMultipleSelection") != 0;
    let previous: Vec<(i64, i64)> = cv(obj, |c| {
        let prev = if multiple {
            Vec::new()
        } else {
            c.selected
                .iter()
                .copied()
                .filter(|&x| x != (s, i))
                .collect()
        };
        for p in &prev {
            c.selected.remove(p);
        }
        c.selected.insert((s, i));
        prev
    });
    for (ps, pi) in previous {
        set_cell_selected(m, obj, ps, pi, false)?;
        if notify && delegate != 0 {
            let pip = index_path(vec![ps as u64, pi as u64]);
            objc::send_if_responds(
                m,
                delegate,
                "collectionView:didDeselectItemAtIndexPath:",
                &[obj, pip],
            )?;
        }
    }
    set_cell_selected(m, obj, s, i, true)?;
    if notify && delegate != 0 {
        objc::send_if_responds(
            m,
            delegate,
            "collectionView:didSelectItemAtIndexPath:",
            &[obj, ip],
        )?;
    }
    Ok(())
}

fn set_cell_selected(m: &mut dyn Machine, obj: Id, s: i64, i: i64, on: bool) -> Result<()> {
    if let Some(v) = cv(obj, |c| c.views.get(&(Element::Cell, s, i)).copied()) {
        objc::send(m, v, "setSelected:", &[on as u64])?;
    }
    Ok(())
}

fn deselect(m: &mut dyn Machine, obj: Id, s: i64, i: i64) -> Result<()> {
    cv(obj, |c| c.selected.remove(&(s, i)));
    set_cell_selected(m, obj, s, i, false)
}

/// A tap on a cell selects it, as the collection view's own gesture does.
fn collection_touches_ended(m: &mut dyn Machine) -> Result<()> {
    let (obj, touches) = (m.x(0), m.x(2));
    if props::get(obj, "allowsSelection") == 0 {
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
    if let Some((s, i)) = item_at(obj, p) {
        let already = cv(obj, |c| c.selected.contains(&(s, i)));
        if already && props::get(obj, "allowsMultipleSelection") != 0 {
            deselect(m, obj, s, i)?;
            let delegate = props::get(obj, "delegate");
            if delegate != 0 {
                let ip = index_path(vec![s as u64, i as u64]);
                objc::send_if_responds(
                    m,
                    delegate,
                    "collectionView:didDeselectItemAtIndexPath:",
                    &[obj, ip],
                )?;
            }
        } else {
            select(m, obj, s, i, true)?;
        }
    }
    Ok(())
}

fn ip_items(list: Id) -> Vec<(i64, i64)> {
    collections::items(list)
        .into_iter()
        .map(section_item)
        .collect()
}

fn ret_index_paths(m: &mut dyn Machine, list: Vec<(i64, i64)>) -> Result<()> {
    let ips: Vec<Id> = list
        .into_iter()
        .map(|(s, i)| index_path(vec![s as u64, i as u64]))
        .collect();
    ret(m, collections::array(&ips))
}

/// Element attributes from the layout for one element.
fn layout_attributes_for(m: &mut dyn Machine, obj: Id, key: &Key) -> Result<Id> {
    let layout = props::get(obj, "collectionViewLayout");
    let all = props::get(layout, "_attributes");
    Ok(collections::items(all)
        .into_iter()
        .find(|&a| attributes_key(a).as_ref() == Some(key))
        .unwrap_or_else(|| {
            let _ = m;
            0
        }))
}

fn setup_collection_view() {
    use objc::add_method as im;
    let scroll = objc::class_named("UIScrollView");
    let cvc = class("UICollectionView", scroll);
    props::scalars(
        cvc,
        &[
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
            ("isPrefetchingEnabled", 1),
            ("dragInteractionEnabled", 0),
            ("selectionFollowsFocus", 0),
            ("remembersLastFocusedIndexPath", 0),
            ("allowsFocus", 0),
            ("reorderingCadence", 0),
            ("selfSizingInvalidation", 1),
        ],
    );
    props::objects(cvc, &["collectionViewLayout", "backgroundView"]);
    for (sel, f) in [
        (
            "initWithFrame:collectionViewLayout:",
            (|m: &mut dyn Machine| {
                let (obj, layout) = (m.x(0), m.x(2));
                let r = rect_arg(m, 0);
                let sup = objc::superclass(objc::class_named("UICollectionView").unwrap_or(0));
                let obj = objc::send_super(
                    m,
                    obj,
                    sup,
                    "initWithFrame:",
                    &[],
                    &[r.x, r.y, r.width, r.height],
                )?;
                if obj != 0 {
                    set_layout(m, obj, layout)?;
                }
                ret(m, obj)
            }) as HostFn,
        ),
        ("setCollectionViewLayout:", |m| {
            let (obj, layout) = (m.x(0), m.x(2));
            set_layout(m, obj, layout)
        }),
        ("setCollectionViewLayout:animated:", |m| {
            let (obj, layout) = (m.x(0), m.x(2));
            set_layout(m, obj, layout)
        }),
        ("setCollectionViewLayout:animated:completion:", |m| {
            let (obj, layout, done) = (m.x(0), m.x(2), m.x(4));
            set_layout(m, obj, layout)?;
            if done != 0 {
                crate::blocks::invoke(m, done, &[1])?;
            }
            Ok(())
        }),
        ("setDataSource:", |m| {
            let (obj, ds) = (m.x(0), m.x(2));
            props::set_raw(obj, "dataSource", ds);
            reload(m, obj)
        }),
        ("setBackgroundView:", |m| {
            let (obj, bg) = (m.x(0), m.x(2));
            let old = props::get(obj, "backgroundView");
            if old != 0 {
                view::remove_from_superview(m, old)?;
            }
            props::set_object(m, obj, "backgroundView", bg)?;
            if bg != 0 {
                view::add_subview(m, obj, bg)?;
                // Behind every cell.
                view::view(obj, |d| {
                    d.subviews.retain(|&s| s != bg);
                    d.subviews.insert(0, bg);
                });
            }
            Ok(())
        }),
        ("layoutSubviews", collection_layout_subviews),
        ("registerClass:forCellWithReuseIdentifier:", |m| {
            let (obj, cls, id) = (m.x(0), m.x(2), m.x(3));
            let id = string_value(id).unwrap_or_default();
            cv(obj, |c| c.cells.insert(id, (cls, 0)));
            Ok(())
        }),
        ("registerNib:forCellWithReuseIdentifier:", |m| {
            let (obj, nib, id) = (m.x(0), m.x(2), m.x(3));
            let id = string_value(id).unwrap_or_default();
            objc::retain(nib);
            cv(obj, |c| c.cells.insert(id, (0, nib)));
            Ok(())
        }),
        (
            "registerClass:forSupplementaryViewOfKind:withReuseIdentifier:",
            |m| {
                let (obj, cls, kind, id) = (m.x(0), m.x(2), m.x(3), m.x(4));
                let kind = string_value(kind).unwrap_or_default();
                let id = string_value(id).unwrap_or_default();
                cv(obj, |c| c.supplementaries.insert((kind, id), (cls, 0)));
                Ok(())
            },
        ),
        (
            "registerNib:forSupplementaryViewOfKind:withReuseIdentifier:",
            |m| {
                let (obj, nib, kind, id) = (m.x(0), m.x(2), m.x(3), m.x(4));
                let kind = string_value(kind).unwrap_or_default();
                let id = string_value(id).unwrap_or_default();
                objc::retain(nib);
                cv(obj, |c| c.supplementaries.insert((kind, id), (0, nib)));
                Ok(())
            },
        ),
        (
            "dequeueReusableCellWithReuseIdentifier:forIndexPath:",
            |m| {
                let (obj, id) = (m.x(0), m.x(2));
                let id = string_value(id).unwrap_or_default();
                let reg = cv(obj, |c| c.cells.get(&id).copied());
                let v = dequeue(m, obj, &id, reg)?;
                ret(m, v)
            },
        ),
        (
            "dequeueReusableSupplementaryViewOfKind:withReuseIdentifier:forIndexPath:",
            |m| {
                let (obj, kind, id) = (m.x(0), m.x(2), m.x(3));
                let kind = string_value(kind).unwrap_or_default();
                let id = string_value(id).unwrap_or_default();
                let pool_id = format!("{kind}\u{0}{id}");
                let reg = cv(obj, |c| c.supplementaries.get(&(kind, id.clone())).copied());
                let v = dequeue(m, obj, &pool_id, reg)?;
                props::set_object(m, v, "reuseIdentifier", string(&pool_id))?;
                ret(m, v)
            },
        ),
        ("reloadData", |m| {
            let obj = m.x(0);
            reload(m, obj)
        }),
        ("numberOfSections", |m| {
            let obj = m.x(0);
            let n = counts(m, obj)?.len() as u64;
            ret(m, n)
        }),
        ("numberOfItemsInSection:", |m| {
            let (obj, s) = (m.x(0), m.x(2) as usize);
            let n = counts(m, obj)?.get(s).copied().unwrap_or(0) as u64;
            ret(m, n)
        }),
        ("cellForItemAtIndexPath:", |m| {
            let (obj, ip) = (m.x(0), m.x(2));
            let (s, i) = section_item(ip);
            let v = cv(obj, |c| c.views.get(&(Element::Cell, s, i)).copied());
            ret(m, v.unwrap_or(0))
        }),
        ("supplementaryViewForElementKind:atIndexPath:", |m| {
            let (obj, kind, ip) = (m.x(0), m.x(2), m.x(3));
            let (s, i) = section_item(ip);
            let key = (
                Element::Supplementary(string_value(kind).unwrap_or_default()),
                s,
                i,
            );
            let v = cv(obj, |c| c.views.get(&key).copied());
            ret(m, v.unwrap_or(0))
        }),
        ("visibleCells", |m| {
            let obj = m.x(0);
            let cells = visible(obj, |e| *e == Element::Cell);
            let views: Vec<Id> = cells.into_iter().map(|(_, v)| v).collect();
            ret(m, collections::array(&views))
        }),
        ("indexPathsForVisibleItems", |m| {
            let obj = m.x(0);
            let cells = visible(obj, |e| *e == Element::Cell);
            let list = cells.into_iter().map(|((_, s, i), _)| (s, i)).collect();
            ret_index_paths(m, list)
        }),
        ("visibleSupplementaryViewsOfKind:", |m| {
            let (obj, kind) = (m.x(0), string_value(m.x(2)).unwrap_or_default());
            let views: Vec<Id> = visible(obj, |e| *e == Element::Supplementary(kind.clone()))
                .into_iter()
                .map(|(_, v)| v)
                .collect();
            ret(m, collections::array(&views))
        }),
        ("indexPathsForVisibleSupplementaryElementsOfKind:", |m| {
            let (obj, kind) = (m.x(0), string_value(m.x(2)).unwrap_or_default());
            let list = visible(obj, |e| *e == Element::Supplementary(kind.clone()))
                .into_iter()
                .map(|((_, s, i), _)| (s, i))
                .collect();
            ret_index_paths(m, list)
        }),
        ("indexPathForCell:", |m| {
            let (obj, cell) = (m.x(0), m.x(2));
            match key_of(m, obj, cell) {
                Some((Element::Cell, s, i)) => ret(m, index_path(vec![s as u64, i as u64])),
                _ => ret(m, 0),
            }
        }),
        ("indexPathForSupplementaryView:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            match key_of(m, obj, v) {
                Some((Element::Supplementary(_), s, i)) => {
                    ret(m, index_path(vec![s as u64, i as u64]))
                }
                _ => ret(m, 0),
            }
        }),
        ("indexPathForItemAtPoint:", |m| {
            let (obj, p) = (m.x(0), point_arg(m, 0));
            match item_at(obj, p) {
                Some((s, i)) => ret(m, index_path(vec![s as u64, i as u64])),
                None => ret(m, 0),
            }
        }),
        ("layoutAttributesForItemAtIndexPath:", |m| {
            let (obj, ip) = (m.x(0), m.x(2));
            let (s, i) = section_item(ip);
            let a = layout_attributes_for(m, obj, &(Element::Cell, s, i))?;
            ret(m, a)
        }),
        (
            "layoutAttributesForSupplementaryElementOfKind:atIndexPath:",
            |m| {
                let (obj, kind, ip) = (m.x(0), m.x(2), m.x(3));
                let (s, i) = section_item(ip);
                let key = (
                    Element::Supplementary(string_value(kind).unwrap_or_default()),
                    s,
                    i,
                );
                let a = layout_attributes_for(m, obj, &key)?;
                ret(m, a)
            },
        ),
        ("indexPathsForSelectedItems", |m| {
            let obj = m.x(0);
            let list = cv(obj, |c| c.selected.iter().copied().collect());
            ret_index_paths(m, list)
        }),
        ("selectItemAtIndexPath:animated:scrollPosition:", |m| {
            let (obj, ip) = (m.x(0), m.x(2));
            if ip == 0 {
                let all: Vec<(i64, i64)> = cv(obj, |c| c.selected.iter().copied().collect());
                for (s, i) in all {
                    deselect(m, obj, s, i)?;
                }
                return Ok(());
            }
            let (s, i) = section_item(ip);
            select(m, obj, s, i, false)
        }),
        ("deselectItemAtIndexPath:animated:", |m| {
            let (obj, ip) = (m.x(0), m.x(2));
            let (s, i) = section_item(ip);
            deselect(m, obj, s, i)
        }),
        ("scrollToItemAtIndexPath:atScrollPosition:animated:", |m| {
            let (obj, ip, position) = (m.x(0), m.x(2), m.x(3));
            view::layout(m, obj)?;
            let (s, i) = section_item(ip);
            let a = layout_attributes_for(m, obj, &(Element::Cell, s, i))?;
            if a == 0 {
                return Ok(());
            }
            let f = attributes_frame(a);
            let b = view::view(obj, |d| d.frame);
            objc::send(m, obj, "contentSize", &[])?;
            let content = Size {
                width: m.d(0),
                height: m.d(1),
            };
            objc::send(m, obj, "contentOffset", &[])?;
            let mut p = Point {
                x: m.d(0),
                y: m.d(1),
            };
            // UICollectionViewScrollPosition: top 1, centredVertically 2,
            // bottom 4, left 8, centredHorizontally 16, right 32.
            if position & 1 != 0 {
                p.y = f.y;
            } else if position & 2 != 0 {
                p.y = f.y + f.height / 2.0 - b.height / 2.0;
            } else if position & 4 != 0 {
                p.y = f.y + f.height - b.height;
            }
            if position & 8 != 0 {
                p.x = f.x;
            } else if position & 16 != 0 {
                p.x = f.x + f.width / 2.0 - b.width / 2.0;
            } else if position & 32 != 0 {
                p.x = f.x + f.width - b.width;
            }
            p.y = p.y.clamp(0.0, (content.height - b.height).max(0.0));
            p.x = p.x.clamp(0.0, (content.width - b.width).max(0.0));
            objc::send_f(m, obj, "setContentOffset:", &[], &[p.x, p.y]).map(drop)
        }),
        ("performBatchUpdates:completion:", |m| {
            let (obj, updates, done) = (m.x(0), m.x(2), m.x(3));
            if updates != 0 {
                crate::blocks::invoke(m, updates, &[])?;
            }
            reload(m, obj)?;
            if done != 0 {
                crate::blocks::invoke(m, done, &[1])?;
            }
            Ok(())
        }),
        ("touchesEnded:withEvent:", collection_touches_ended),
        ("dealloc", |m| {
            let obj = m.x(0);
            let state = VIEWS.with(|v| v.lock().unwrap().remove(&obj));
            if let Some(state) = state {
                for v in state.views.into_values() {
                    objc::release(m, v)?;
                }
                for v in state.pool.into_values().flatten() {
                    objc::release(m, v)?;
                }
            }
            let sup = objc::superclass(objc::class_named("UICollectionView").unwrap_or(0));
            objc::send_super(m, obj, sup, "dealloc", &[], &[]).map(drop)
        }),
    ] {
        im(cvc, sel, f);
    }
    // Changes the collection view reloads for; updates aren't animated.
    for sel in [
        "reloadSections:",
        "insertSections:",
        "deleteSections:",
        "reloadItemsAtIndexPaths:",
        "reconfigureItemsAtIndexPaths:",
        "insertItemsAtIndexPaths:",
        "deleteItemsAtIndexPaths:",
        "moveSection:toSection:",
        "moveItemAtIndexPath:toIndexPath:",
    ] {
        im(cvc, sel, |m| {
            let obj = m.x(0);
            reload(m, obj)
        });
    }
    let _ = ip_items;
}

fn visible(obj: Id, which: impl Fn(&Element) -> bool) -> Vec<(Key, Id)> {
    let b = view::view(obj, |d| {
        Rect::new(
            d.bounds_origin.x,
            d.bounds_origin.y,
            d.frame.width,
            d.frame.height,
        )
    });
    let mut out: Vec<(Key, Id)> = cv(obj, |c| {
        c.views
            .iter()
            .filter(|(k, _)| which(&k.0))
            .map(|(k, &v)| (k.clone(), v))
            .collect()
    });
    out.retain(|(_, v)| {
        let f = view::view(*v, |d| d.frame);
        f.x < b.x + b.width && f.x + f.width > b.x && f.y < b.y + b.height && f.y + f.height > b.y
    });
    out.sort_by_key(|((_, s, i), _)| (*s, *i));
    out
}

fn set_layout(m: &mut dyn Machine, obj: Id, layout: Id) -> Result<()> {
    let old = props::get(obj, "collectionViewLayout");
    if old != 0 && old != layout {
        props::set_raw(old, "collectionView", 0);
    }
    props::set_object(m, obj, "collectionViewLayout", layout)?;
    if layout != 0 {
        props::set_raw(layout, "collectionView", obj);
    }
    invalidate(m, obj)
}

// ---- Reusable views and cells -------------------------------------------------

fn setup_cells() {
    use objc::add_method as im;
    let reusable = class("UICollectionReusableView", Some(view::view_class()));
    props::copies(reusable, &["reuseIdentifier"]);
    for (sel, f) in [
        ("prepareForReuse", nothing as HostFn),
        ("applyLayoutAttributes:", nothing),
        ("willTransitionFromLayout:toLayout:", nothing),
        ("didTransitionFromLayout:toLayout:", nothing),
        ("preferredLayoutAttributesFittingAttributes:", |m| {
            let a = m.x(2);
            ret(m, a)
        }),
    ] {
        im(reusable, sel, f);
    }

    let cell = class("UICollectionViewCell", Some(reusable));
    props::scalars(cell, &[("isSelected", 0), ("isHighlighted", 0)]);
    props::objects(
        cell,
        &["_contentView", "backgroundView", "selectedBackgroundView"],
    );
    for (sel, f) in [
        (
            "contentView",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                let v = content_view(m, obj)?;
                ret(m, v)
            }) as HostFn,
        ),
        ("initWithFrame:", |m| {
            let obj = m.x(0);
            let r = rect_arg(m, 0);
            let sup = objc::superclass(objc::class_named("UICollectionViewCell").unwrap_or(0));
            let obj = objc::send_super(
                m,
                obj,
                sup,
                "initWithFrame:",
                &[],
                &[r.x, r.y, r.width, r.height],
            )?;
            if obj != 0 {
                content_view(m, obj)?;
            }
            ret(m, obj)
        }),
        ("setSelected:", |m| {
            let (obj, on) = (m.x(0), bool_arg(m, 2));
            props::set_raw(obj, "isSelected", on as u64);
            super::cellconfig::mark(obj);
            update_backgrounds(m, obj)
        }),
        ("setHighlighted:", |m| {
            let (obj, on) = (m.x(0), bool_arg(m, 2));
            props::set_raw(obj, "isHighlighted", on as u64);
            super::cellconfig::mark(obj);
            update_backgrounds(m, obj)
        }),
        ("setBackgroundView:", |m| {
            let (obj, bg) = (m.x(0), m.x(2));
            place_background(m, obj, "backgroundView", bg, 0)
        }),
        ("setSelectedBackgroundView:", |m| {
            let (obj, bg) = (m.x(0), m.x(2));
            place_background(m, obj, "selectedBackgroundView", bg, 1)
        }),
        ("dragStateDidChange:", nothing),
    ] {
        im(cell, sel, f);
    }
}

/// A cell's content view, made with the cell and kept the cell's size.
fn content_view(m: &mut dyn Machine, cell: Id) -> Result<Id> {
    let v = props::get(cell, "_contentView");
    if v != 0 {
        return Ok(v);
    }
    let f = view::view(cell, |d| d.frame);
    let cls = view::view_class();
    let v = objc::send(m, cls, "alloc", &[])?;
    let v = objc::send_f(m, v, "initWithFrame:", &[], &[0.0, 0.0, f.width, f.height])?;
    view::view(v, |d| d.autoresizing = FLEXIBLE_SIZE);
    props::set_object(m, cell, "_contentView", v)?;
    objc::release(m, v)?;
    view::add_subview(m, cell, v)?;
    Ok(v)
}

/// Backgrounds go behind the content view, the selected one in front of
/// the plain one.
fn place_background(m: &mut dyn Machine, cell: Id, key: &str, bg: Id, index: usize) -> Result<()> {
    let old = props::get(cell, key);
    if old != 0 {
        view::remove_from_superview(m, old)?;
    }
    props::set_object(m, cell, key, bg)?;
    if bg != 0 {
        let f = view::view(cell, |d| d.frame);
        view::set_frame(m, bg, Rect::new(0.0, 0.0, f.width, f.height))?;
        view::view(bg, |d| d.autoresizing = FLEXIBLE_SIZE);
        view::add_subview(m, cell, bg)?;
        view::view(cell, |d| {
            d.subviews.retain(|&s| s != bg);
            let at = index.min(d.subviews.len());
            d.subviews.insert(at, bg);
        });
    }
    update_backgrounds(m, cell)
}

fn update_backgrounds(m: &mut dyn Machine, cell: Id) -> Result<()> {
    let _ = m;
    let on = props::get(cell, "isSelected") != 0 || props::get(cell, "isHighlighted") != 0;
    let sel = props::get(cell, "selectedBackgroundView");
    if sel != 0 {
        view::view(sel, |d| d.hidden = !on);
    }
    Ok(())
}

// ---- Layouts and their attributes --------------------------------------------

fn decoration_registration(layout: Id, kind: &str) -> Option<(Id, Id)> {
    let cls = props::get(layout, &format!("_decoration.{kind}"));
    let nib = props::get(layout, &format!("_decorationNib.{kind}"));
    (cls != 0 || nib != 0).then_some((cls, nib))
}

/// Stores a prepared layout's attributes and content size.
fn store_prepared(m: &mut dyn Machine, layout: Id, attrs: &[Id], content: Size) -> Result<()> {
    let arr = collections::array(attrs);
    props::set_object(m, layout, "_attributes", arr)?;
    set_f(layout, "_contentW", content.width);
    set_f(layout, "_contentH", content.height);
    Ok(())
}

fn intersects(a: Rect, b: Rect) -> bool {
    a.x <= b.x + b.width && a.x + a.width >= b.x && a.y <= b.y + b.height && a.y + a.height >= b.y
}

fn setup_layouts() {
    use objc::{add_class_method as cm, add_method as im};
    let nsobject = objc::class_named("NSObject");
    let attrs = class("UICollectionViewLayoutAttributes", nsobject);
    props::scalars(
        attrs,
        &[
            ("representedElementCategory", 0),
            ("zIndex", 0),
            ("isHidden", 0),
        ],
    );
    props::objects(attrs, &["indexPath", "representedElementKind"]);
    props::doubles(attrs, &[("alpha", 1.0)]);
    for (sel, f) in [
        (
            "frame",
            (|m: &mut dyn Machine| {
                let f = attributes_frame(m.x(0));
                ret_rect(m, f)
            }) as HostFn,
        ),
        ("setFrame:", |m| {
            let r = rect_arg(m, 0);
            set_attributes_frame(m.x(0), r);
            Ok(())
        }),
        ("bounds", |m| {
            let f = attributes_frame(m.x(0));
            ret_rect(m, Rect::new(0.0, 0.0, f.width, f.height))
        }),
        ("setBounds:", |m| {
            let (obj, r) = (m.x(0), rect_arg(m, 0));
            let f = attributes_frame(obj);
            let c = (f.x + f.width / 2.0, f.y + f.height / 2.0);
            set_attributes_frame(
                obj,
                Rect::new(c.0 - r.width / 2.0, c.1 - r.height / 2.0, r.width, r.height),
            );
            Ok(())
        }),
        ("size", |m| {
            let f = attributes_frame(m.x(0));
            ret_size(
                m,
                Size {
                    width: f.width,
                    height: f.height,
                },
            )
        }),
        ("setSize:", |m| {
            let (obj, s) = (m.x(0), size_arg(m, 0));
            let f = attributes_frame(obj);
            set_attributes_frame(obj, Rect::new(f.x, f.y, s.width, s.height));
            Ok(())
        }),
        ("center", |m| {
            let f = attributes_frame(m.x(0));
            m.set_d(0, f.x + f.width / 2.0);
            m.set_d(1, f.y + f.height / 2.0);
            Ok(())
        }),
        ("setCenter:", |m| {
            let (obj, p) = (m.x(0), point_arg(m, 0));
            let f = attributes_frame(obj);
            set_attributes_frame(
                obj,
                Rect::new(p.x - f.width / 2.0, p.y - f.height / 2.0, f.width, f.height),
            );
            Ok(())
        }),
        ("copyWithZone:", |m| {
            let obj = m.x(0);
            let copy = objc::create_instance(objc::isa(obj));
            props::copy_all(obj, copy);
            ret(m, copy)
        }),
    ] {
        im(attrs, sel, f);
    }
    for (sel, f) in [
        (
            "layoutAttributesForCellWithIndexPath:",
            (|m: &mut dyn Machine| {
                let (cls, ip) = (m.x(0), m.x(2));
                let a = objc::autorelease(objc::create_instance(cls));
                props::set_object(m, a, "indexPath", ip)?;
                ret(m, a)
            }) as HostFn,
        ),
        (
            "layoutAttributesForSupplementaryViewOfKind:withIndexPath:",
            |m| {
                let (cls, kind, ip) = (m.x(0), m.x(2), m.x(3));
                let a = objc::autorelease(objc::create_instance(cls));
                props::set_raw(a, "representedElementCategory", CATEGORY_SUPPLEMENTARY);
                props::set_object(m, a, "representedElementKind", kind)?;
                props::set_object(m, a, "indexPath", ip)?;
                ret(m, a)
            },
        ),
        (
            "layoutAttributesForDecorationViewOfKind:withIndexPath:",
            |m| {
                let (cls, kind, ip) = (m.x(0), m.x(2), m.x(3));
                let a = objc::autorelease(objc::create_instance(cls));
                props::set_raw(a, "representedElementCategory", CATEGORY_DECORATION);
                props::set_object(m, a, "representedElementKind", kind)?;
                props::set_object(m, a, "indexPath", ip)?;
                ret(m, a)
            },
        ),
    ] {
        cm(attrs, sel, f);
    }

    let layout = class("UICollectionViewLayout", nsobject);
    props::scalars(layout, &[("collectionView", 0)]);
    props::objects(layout, &["_attributes"]);
    for (sel, f) in [
        ("prepareLayout", nothing as HostFn),
        ("invalidateLayout", |m| {
            let cv = props::get(m.x(0), "collectionView");
            invalidate(m, cv)
        }),
        ("invalidateLayoutWithContext:", |m| {
            let cv = props::get(m.x(0), "collectionView");
            invalidate(m, cv)
        }),
        ("collectionViewContentSize", |m| {
            let obj = m.x(0);
            ret_size(
                m,
                Size {
                    width: get_f(obj, "_contentW"),
                    height: get_f(obj, "_contentH"),
                },
            )
        }),
        ("layoutAttributesForElementsInRect:", |m| {
            let (obj, r) = (m.x(0), rect_arg(m, 0));
            let all = collections::items(props::get(obj, "_attributes"));
            let hits: Vec<Id> = all
                .into_iter()
                .filter(|&a| intersects(attributes_frame(a), r))
                .map(handed_out)
                .collect();
            ret(m, collections::array(&hits))
        }),
        ("layoutAttributesForItemAtIndexPath:", |m| {
            let (obj, ip) = (m.x(0), m.x(2));
            let (s, i) = section_item(ip);
            let a = find_attributes(obj, &(Element::Cell, s, i));
            ret(m, handed_out(a))
        }),
        (
            "layoutAttributesForSupplementaryViewOfKind:atIndexPath:",
            |m| {
                let (obj, kind, ip) = (m.x(0), m.x(2), m.x(3));
                let (s, i) = section_item(ip);
                let key = (
                    Element::Supplementary(string_value(kind).unwrap_or_default()),
                    s,
                    i,
                );
                ret(m, handed_out(find_attributes(obj, &key)))
            },
        ),
        (
            "layoutAttributesForDecorationViewOfKind:atIndexPath:",
            |m| {
                let (obj, kind, ip) = (m.x(0), m.x(2), m.x(3));
                let (s, i) = section_item(ip);
                let key = (
                    Element::Decoration(string_value(kind).unwrap_or_default()),
                    s,
                    i,
                );
                ret(m, handed_out(find_attributes(obj, &key)))
            },
        ),
        ("shouldInvalidateLayoutForBoundsChange:", |m| {
            ret_bool(m, false)
        }),
        ("registerClass:forDecorationViewOfKind:", |m| {
            let (obj, cls, kind) = (m.x(0), m.x(2), m.x(3));
            let kind = string_value(kind).unwrap_or_default();
            props::set_raw(obj, &format!("_decoration.{kind}"), cls);
            Ok(())
        }),
        ("registerNib:forDecorationViewOfKind:", |m| {
            let (obj, nib, kind) = (m.x(0), m.x(2), m.x(3));
            let kind = string_value(kind).unwrap_or_default();
            props::set_raw(obj, &format!("_decorationNib.{kind}"), objc::retain(nib));
            Ok(())
        }),
        ("targetContentOffsetForProposedContentOffset:", |m| {
            let p = point_arg(m, 0);
            m.set_d(0, p.x);
            m.set_d(1, p.y);
            Ok(())
        }),
        ("developmentLayoutDirection", |m| ret(m, 0)),
        ("flipsHorizontallyInOppositeLayoutDirection", |m| {
            ret_bool(m, false)
        }),
    ] {
        im(layout, sel, f);
    }
    cm(layout, "layoutAttributesClass", |m| {
        let c = objc::class_named("UICollectionViewLayoutAttributes").unwrap_or(0);
        ret(m, c)
    });
    let context = class("UICollectionViewLayoutInvalidationContext", nsobject);
    props::scalars(
        context,
        &[
            ("invalidateEverything", 1),
            ("invalidateDataSourceCounts", 0),
        ],
    );
    cm(layout, "invalidationContextClass", |m| {
        let c = objc::class_named("UICollectionViewLayoutInvalidationContext").unwrap_or(0);
        ret(m, c)
    });

    setup_flow_layout(layout);
    super::collection_compositional::setup(layout);
}

/// A copy of a prepared layout's attributes, as the layout hands them out.
/// Layout subclasses often edit what super returns (a stretchy header that
/// grows by the pull-down offset, say); on iOS that never changes what the
/// layout itself computed, so the next call starts from the prepared frame
/// again instead of from the edited one.
fn handed_out(a: Id) -> Id {
    if a == 0 {
        return 0;
    }
    let copy = objc::create_instance(objc::isa(a));
    props::copy_all(a, copy);
    objc::autorelease(copy)
}

fn find_attributes(layout: Id, key: &Key) -> Id {
    collections::items(props::get(layout, "_attributes"))
        .into_iter()
        .find(|&a| attributes_key(a).as_ref() == Some(key))
        .unwrap_or(0)
}

// ---- UICollectionViewFlowLayout ------------------------------------------------

fn flow_delegate_size(
    m: &mut dyn Machine,
    cv: Id,
    layout: Id,
    sel: &str,
    arg: u64,
    fallback: Size,
) -> Result<Size> {
    let d = props::get(cv, "delegate");
    if d != 0 && objc::responds_to(d, objc::sel(sel)) {
        objc::send(m, d, sel, &[cv, layout, arg])?;
        return Ok(Size {
            width: m.d(0),
            height: m.d(1),
        });
    }
    Ok(fallback)
}

fn flow_delegate_f(
    m: &mut dyn Machine,
    cv: Id,
    layout: Id,
    sel: &str,
    arg: u64,
    fallback: f64,
) -> Result<f64> {
    let d = props::get(cv, "delegate");
    if d != 0 && objc::responds_to(d, objc::sel(sel)) {
        objc::send(m, d, sel, &[cv, layout, arg])?;
        return Ok(m.d(0));
    }
    Ok(fallback)
}

/// The flow layout, scrolling vertically: items fill rows across the
/// width, each row spread to both edges (a lone item is centred), with
/// headers and footers across the width between sections.
/// Lays out a flow layout's items in lines across the scroll direction:
/// rows down the collection view, or with a horizontal `scrollDirection`,
/// columns along it (VLC's category bar, a single row of tabs that
/// scrolls sideways). Lines hold as many items as fit, spread to the
/// line's ends; a line of one is centred.
fn flow_prepare(m: &mut dyn Machine) -> Result<()> {
    let layout = m.x(0);
    let cv = props::get(layout, "collectionView");
    if cv == 0 {
        return store_prepared(m, layout, &[], Size::default());
    }
    let horizontal = props::get(layout, "scrollDirection") == 1;
    let frame = view::view(cv, |d| d.frame);
    objc::send(m, cv, "adjustedContentInset", &[])?;
    let (adj_t, adj_l, adj_b, adj_r) = (m.d(0), m.d(1), m.d(2), m.d(3));
    // The room across the scroll direction.
    let across = if horizontal {
        frame.height - adj_t - adj_b
    } else {
        frame.width - adj_l - adj_r
    };
    // A rectangle from its place along the scroll direction and across it.
    let rect = |along: f64, at: f64, along_len: f64, across_len: f64| {
        if horizontal {
            Rect::new(along, at, along_len, across_len)
        } else {
            Rect::new(at, along, across_len, along_len)
        }
    };
    let sections = counts(m, cv)?;
    let header = size_of(layout, "headerReferenceSize");
    let footer = size_of(layout, "footerReferenceSize");
    let item_size = size_of(layout, "itemSize");
    let estimated = size_of(layout, "estimatedItemSize");
    let mut attrs = Vec::new();
    let mut pos = 0.0;
    for (s, &n) in sections.iter().enumerate() {
        let s = s as i64;
        let [it, il, ib, ir] = {
            let d = props::get(cv, "delegate");
            let sel = "collectionView:layout:insetForSectionAtIndex:";
            if d != 0 && objc::responds_to(d, objc::sel(sel)) {
                objc::send(m, d, sel, &[cv, layout, s as u64])?;
                [m.d(0), m.d(1), m.d(2), m.d(3)]
            } else {
                read_d4(layout, "sectionInset")
            }
        };
        // The section's insets along the scroll direction (before, after)
        // and across it (start, end).
        let (before, after, start, end_inset) = if horizontal {
            (il, ir, it, ib)
        } else {
            (it, ib, il, ir)
        };
        let line = flow_delegate_f(
            m,
            cv,
            layout,
            "collectionView:layout:minimumLineSpacingForSectionAtIndex:",
            s as u64,
            get_f(layout, "minimumLineSpacing"),
        )?;
        let inter = flow_delegate_f(
            m,
            cv,
            layout,
            "collectionView:layout:minimumInteritemSpacingForSectionAtIndex:",
            s as u64,
            get_f(layout, "minimumInteritemSpacing"),
        )?;
        let h = flow_delegate_size(
            m,
            cv,
            layout,
            "collectionView:layout:referenceSizeForHeaderInSection:",
            s as u64,
            header,
        )?;
        let h_len = if horizontal { h.width } else { h.height };
        if h_len > 0.0 {
            attrs.push(objc::retain(new_attributes(
                CATEGORY_SUPPLEMENTARY,
                Some(HEADER_KIND),
                s,
                0,
                rect(pos, 0.0, h_len, across),
            )));
            pos += h_len;
        }
        pos += before;
        let room = across - start - end_inset;
        // Each item's (length along, length across).
        let mut sizes = Vec::new();
        for i in 0..n {
            let ip = index_path(vec![s as u64, i as u64]);
            let base = if estimated.width > 0.0 || estimated.height > 0.0 {
                let fixed = Size {
                    width: 0.0,
                    height: 0.0,
                };
                measure(m, cv, (Element::Cell, s, i), fixed, estimated)?
            } else {
                item_size
            };
            let sz = flow_delegate_size(
                m,
                cv,
                layout,
                "collectionView:layout:sizeForItemAtIndexPath:",
                ip,
                base,
            )?;
            sizes.push(if horizontal {
                (sz.width, sz.height.min(room))
            } else {
                (sz.height, sz.width.min(room))
            });
        }
        let mut i = 0usize;
        let mut first_line = true;
        while i < sizes.len() {
            let mut end = i;
            let mut used = 0.0;
            while end < sizes.len() {
                let add = sizes[end].1 + if end > i { inter } else { 0.0 };
                if end > i && used + add > room + 0.01 {
                    break;
                }
                used += add;
                end += 1;
            }
            if !first_line {
                pos += line;
            }
            first_line = false;
            let count = end - i;
            let line_len = sizes[i..end].iter().map(|s| s.0).fold(0.0, f64::max);
            let total: f64 = sizes[i..end].iter().map(|s| s.1).sum();
            let (mut at, gap) = if count == 1 {
                (start + (room - total) / 2.0, 0.0)
            } else {
                (start, (room - total) / (count - 1) as f64)
            };
            for (k, &(along, across_len)) in sizes[i..end].iter().enumerate() {
                let p = pos + (line_len - along) / 2.0;
                attrs.push(objc::retain(new_attributes(
                    CATEGORY_CELL,
                    None,
                    s,
                    (i + k) as i64,
                    rect(p, at, along, across_len),
                )));
                at += across_len + gap;
            }
            pos += line_len;
            i = end;
        }
        pos += after;
        let f = flow_delegate_size(
            m,
            cv,
            layout,
            "collectionView:layout:referenceSizeForFooterInSection:",
            s as u64,
            footer,
        )?;
        let f_len = if horizontal { f.width } else { f.height };
        if f_len > 0.0 {
            attrs.push(objc::retain(new_attributes(
                CATEGORY_SUPPLEMENTARY,
                Some(FOOTER_KIND),
                s,
                0,
                rect(pos, 0.0, f_len, across),
            )));
            pos += f_len;
        }
    }
    let content = if horizontal {
        Size {
            width: pos,
            height: across,
        }
    } else {
        Size {
            width: across,
            height: pos,
        }
    };
    store_prepared(m, layout, &attrs, content)?;
    for a in attrs {
        objc::release(m, a)?;
    }
    Ok(())
}

/// `UICollectionElementKindSectionHeader` and `...Footer`.
pub(crate) const HEADER_KIND: &str = "UICollectionElementKindSectionHeader";
pub(crate) const FOOTER_KIND: &str = "UICollectionElementKindSectionFooter";

fn setup_flow_layout(layout: Class) {
    let flow = class("UICollectionViewFlowLayout", Some(layout));
    props::scalars(
        flow,
        &[
            ("scrollDirection", 0),
            ("sectionHeadersPinToVisibleBounds", 0),
            ("sectionFootersPinToVisibleBounds", 0),
            ("sectionInsetReference", 0),
        ],
    );
    props::doubles(
        flow,
        &[
            ("minimumLineSpacing", 10.0),
            ("minimumInteritemSpacing", 10.0),
        ],
    );
    size_property(flow, "itemSize", "setItemSize:");
    size_property(flow, "estimatedItemSize", "setEstimatedItemSize:");
    size_property(flow, "headerReferenceSize", "setHeaderReferenceSize:");
    size_property(flow, "footerReferenceSize", "setFooterReferenceSize:");
    insets_property(flow, "sectionInset", "setSectionInset:");
    objc::add_method(flow, "init", |m| {
        let obj = m.x(0);
        set_f(obj, "itemSize.w", 50.0);
        set_f(obj, "itemSize.h", 50.0);
        ret(m, obj)
    });
    objc::add_method(flow, "prepareLayout", flow_prepare);
}

// ---- Shared with the compositional layout ------------------------------------

/// What the compositional layout needs from its collection view.
pub(crate) struct Host {
    pub cv: Id,
}

impl Host {
    pub fn counts(&self, m: &mut dyn Machine) -> Result<Vec<i64>> {
        counts(m, self.cv)
    }
    /// Measures a cell (`kind` None) or supplementary view.
    pub fn measure(
        &self,
        m: &mut dyn Machine,
        kind: Option<&str>,
        s: i64,
        i: i64,
        fixed: Size,
        estimate: Size,
    ) -> Result<Size> {
        let elem = match kind {
            None => Element::Cell,
            Some(k) => Element::Supplementary(k.to_string()),
        };
        measure(m, self.cv, (elem, s, i), fixed, estimate)
    }
}

pub(crate) fn cell_attributes(s: i64, i: i64, r: Rect) -> Id {
    objc::retain(new_attributes(CATEGORY_CELL, None, s, i, r))
}

pub(crate) fn supplementary_attributes(kind: &str, s: i64, i: i64, r: Rect, z: i64) -> Id {
    let a = objc::retain(new_attributes(CATEGORY_SUPPLEMENTARY, Some(kind), s, i, r));
    props::set_raw(a, "zIndex", z as u64);
    a
}

pub(crate) fn decoration_attributes(kind: &str, s: i64, r: Rect, z: i64) -> Id {
    let a = objc::retain(new_attributes(CATEGORY_DECORATION, Some(kind), s, 0, r));
    props::set_raw(a, "zIndex", z as u64);
    a
}

pub(crate) fn store(m: &mut dyn Machine, layout: Id, attrs: Vec<Id>, content: Size) -> Result<()> {
    store_prepared(m, layout, &attrs, content)?;
    for a in attrs {
        objc::release(m, a)?;
    }
    Ok(())
}

// ---- UICollectionViewController ------------------------------------------------

/// `UICollectionViewController`: its view is a collection view with the
/// layout it was made with, whose data source and delegate it is.
fn setup_controller() {
    use objc::add_method as im;
    let vc = objc::class_named("UIViewController");
    let cls = class("UICollectionViewController", vc);
    props::scalars(
        cls,
        &[
            ("clearsSelectionOnViewWillAppear", 1),
            ("installsStandardGestureForInteractiveMovement", 1),
        ],
    );
    props::objects(cls, &["_layout", "_collectionView"]);
    // Its view is a wrapper with the collection view inside, filling it
    // (flexible width and height), as in the iOS 27.2 Simulator: so an app
    // can pin the collection view to the view with constraints (VLC's album
    // page pulls it up under the navigation bar).
    class(
        "UICollectionViewControllerWrapperView",
        Some(view::view_class()),
    );
    fn fill_wrapper(m: &mut dyn Machine, w: Id, c: Id) -> Result<()> {
        let b = view::view(w, |d| d.frame);
        objc::send_f(m, c, "setFrame:", &[], &[0.0, 0.0, b.width, b.height])?;
        view::view(c, |d| d.autoresizing = 2 | 16);
        view::add_subview(m, w, c)
    }
    /// The collection view, made with the controller's layout on first use.
    fn collection_view(m: &mut dyn Machine, obj: Id) -> Result<Id> {
        let existing = props::get(obj, "_collectionView");
        if existing != 0 {
            return Ok(existing);
        }
        let b = super::style::screen_bounds();
        let cls = objc::class_named("UICollectionView").unwrap_or(0);
        let c = objc::send(m, cls, "alloc", &[])?;
        let layout = props::get(obj, "_layout");
        let c = objc::send_f(
            m,
            c,
            "initWithFrame:collectionViewLayout:",
            &[layout],
            &[b.x, b.y, b.width, b.height],
        )?;
        objc::send(m, c, "setDataSource:", &[obj])?;
        objc::send(m, c, "setDelegate:", &[obj])?;
        props::set_object(m, obj, "_collectionView", c)?;
        objc::release(m, c)?;
        Ok(c)
    }
    for (sel, f) in [
        (
            "initWithCollectionViewLayout:",
            (|m: &mut dyn Machine| {
                let (obj, layout) = (m.x(0), m.x(2));
                // UIViewController's own initializer, not sent to a
                // subclass that may not have inherited it.
                let vc = objc::class_named("UIViewController").unwrap_or(0);
                let obj = objc::send_super(m, obj, vc, "initWithNibName:bundle:", &[0, 0], &[])?;
                if obj != 0 {
                    props::set_object(m, obj, "_layout", layout)?;
                }
                ret(m, obj)
            }) as HostFn,
        ),
        ("loadView", |m| {
            let obj = m.x(0);
            let b = super::style::screen_bounds();
            let wrapper = objc::class_named("UICollectionViewControllerWrapperView").unwrap_or(0);
            let w = objc::send(m, wrapper, "alloc", &[])?;
            let w = objc::send_f(m, w, "initWithFrame:", &[], &[b.x, b.y, b.width, b.height])?;
            let c = collection_view(m, obj)?;
            fill_wrapper(m, w, c)?;
            objc::send(m, obj, "setView:", &[w])?;
            objc::release(m, w)
        }),
        ("collectionView", |m| {
            let obj = m.x(0);
            objc::send(m, obj, "view", &[])?;
            let c = props::get(obj, "_collectionView");
            ret(m, c)
        }),
        ("setCollectionView:", |m| {
            let (obj, c) = (m.x(0), m.x(2));
            let old = props::get(obj, "_collectionView");
            objc::retain(old);
            props::set_object(m, obj, "_collectionView", c)?;
            if objc::send(m, obj, "isViewLoaded", &[])? & 1 != 0 {
                let w = objc::send(m, obj, "view", &[])?;
                if old != 0 && old != c && view::view(old, |d| d.superview) == w {
                    view::remove_from_superview(m, old)?;
                }
                if c != 0 {
                    fill_wrapper(m, w, c)?;
                }
            }
            objc::release(m, old)
        }),
        ("collectionViewLayout", |m| {
            let obj = m.x(0);
            let c = props::get(obj, "_collectionView");
            let l = if c != 0 {
                props::get(c, "collectionViewLayout")
            } else {
                props::get(obj, "_layout")
            };
            ret(m, l)
        }),
        ("numberOfSectionsInCollectionView:", |m| ret(m, 1)),
        ("collectionView:numberOfItemsInSection:", |m| ret(m, 0)),
    ] {
        im(cls, sel, f);
    }
}

pub(crate) fn setup() {
    setup_cells();
    setup_layouts();
    setup_collection_view();
    setup_controller();
}

/// The alignments that put a boundary item above a section's content,
/// and below it.
pub(crate) fn is_top(alignment: u64) -> bool {
    matches!(
        alignment,
        ALIGN_TOP | ALIGN_TOP_LEADING | ALIGN_TOP_TRAILING
    )
}

pub(crate) fn is_bottom(alignment: u64) -> bool {
    matches!(
        alignment,
        ALIGN_BOTTOM | ALIGN_BOTTOM_LEADING | ALIGN_BOTTOM_TRAILING
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rects_touching_intersect() {
        let a = Rect::new(0.0, 0.0, 10.0, 10.0);
        assert!(intersects(a, Rect::new(5.0, 5.0, 10.0, 10.0)));
        assert!(!intersects(a, Rect::new(20.0, 0.0, 5.0, 5.0)));
    }

    #[test]
    fn alignments() {
        assert!(is_top(ALIGN_TOP) && is_top(ALIGN_TOP_LEADING));
        assert!(is_bottom(ALIGN_BOTTOM) && !is_bottom(ALIGN_TOP));
    }
}
