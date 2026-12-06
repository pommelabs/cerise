//! `UICollectionViewCompositionalLayout`: sections made of groups of
//! items, each sized by dimensions relative to its container, with
//! boundary supplementary items (headers and footers), decoration items
//! and sections that scroll across.
//!
//! Written from Apple's documentation of the compositional layout classes
//! (`NSCollectionLayoutDimension`, `NSCollectionLayoutSize`,
//! `NSCollectionLayoutItem`, `NSCollectionLayoutGroup`,
//! `NSCollectionLayoutSection`, `NSCollectionLayoutBoundarySupplementaryItem`,
//! `NSCollectionLayoutDecorationItem` and their relatives). The layout
//! scrolls vertically. A group repeats its subitems until it is full; a
//! section repeats its group until its items run out, down the page, or
//! across it when it scrolls orthogonally (the collection view clips what
//! doesn't fit). Estimated dimensions are measured from the views.

use cerise_abi::{HostFn, Machine, Result};

use super::collection::{self as cv, Host};
use super::{ret, ret_bool, view};
use crate::foundation::{collections, props, string, string_value};
use crate::graphics::{Point, Rect, Size};
use crate::objc::{self, Class, Id};

// The dimension kinds.
const FRACTIONAL_WIDTH: u64 = 0;
const FRACTIONAL_HEIGHT: u64 = 1;
const ABSOLUTE: u64 = 2;
const ESTIMATED: u64 = 3;
const UNIFORM: u64 = 4;

// Group axes.
const HORIZONTAL: u64 = 0;
const VERTICAL: u64 = 1;
const CUSTOM: u64 = 2;

// UICollectionLayoutListAppearance.
const LIST_INSET_GROUPED: u64 = 2;
const LIST_SIDEBAR: u64 = 3;
// UICollectionLayoutListHeaderMode / FooterMode.
const LIST_SUPPLEMENTARY: u64 = 1;

fn class(name: &str, superclass: Option<Class>) -> Class {
    objc::class_named(name).unwrap_or_else(|| objc::define_class(name, superclass, true))
}

fn get_f(obj: Id, key: &str) -> f64 {
    props::get_f64(obj, key)
}

fn set_f(obj: Id, key: &str, v: f64) {
    props::set_raw(obj, key, v.to_bits());
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Dim {
    FracW(f64),
    FracH(f64),
    Abs(f64),
    Est(f64),
}

impl Dim {
    fn of(obj: Id) -> Dim {
        let v = get_f(obj, "dimension");
        match props::get(obj, "_kind") {
            FRACTIONAL_WIDTH => Dim::FracW(v),
            FRACTIONAL_HEIGHT => Dim::FracH(v),
            ESTIMATED | UNIFORM => Dim::Est(v),
            _ => Dim::Abs(v),
        }
    }

    fn resolve(self, container: Size) -> f64 {
        match self {
            Dim::FracW(f) => f * container.width,
            Dim::FracH(f) => f * container.height,
            Dim::Abs(v) | Dim::Est(v) => v,
        }
    }

    fn estimated(self) -> bool {
        matches!(self, Dim::Est(_))
    }
}

#[derive(Clone, Copy, Debug)]
struct LSize {
    w: Dim,
    h: Dim,
}

impl LSize {
    fn of(obj: Id) -> LSize {
        LSize {
            w: Dim::of(props::get(obj, "widthDimension")),
            h: Dim::of(props::get(obj, "heightDimension")),
        }
    }
    fn resolve(self, c: Size) -> Size {
        Size {
            width: self.w.resolve(c),
            height: self.h.resolve(c),
        }
    }
}

/// A supplementary item attached to an item, at an anchor.
#[derive(Clone, Debug)]
struct Attached {
    size: LSize,
    kind: String,
    edges: u64,
    offset: Point,
    fractional: bool,
    z: i64,
}

#[derive(Clone, Debug)]
enum Kind {
    Leaf,
    Group {
        axis: u64,
        subitems: Vec<Spec>,
        count: Option<usize>,
        spacing: f64,
        provider: Id,
    },
}

/// An item or group, read from its layout objects.
#[derive(Clone, Debug)]
struct Spec {
    size: LSize,
    /// top, leading, bottom, trailing.
    insets: [f64; 4],
    /// Fixed edge spacing: leading, top, trailing, bottom.
    edges: [f64; 4],
    attached: Vec<Attached>,
    kind: Kind,
}

fn spacing_value(obj: Id) -> f64 {
    if obj == 0 {
        0.0
    } else {
        get_f(obj, "spacing")
    }
}

impl Spec {
    fn of(obj: Id) -> Spec {
        let edge = props::get(obj, "edgeSpacing");
        let edges = if edge == 0 {
            [0.0; 4]
        } else {
            ["leading", "top", "trailing", "bottom"].map(|k| spacing_value(props::get(edge, k)))
        };
        let attached = collections::items(props::get(obj, "supplementaryItems"))
            .into_iter()
            .map(|s| {
                let anchor = props::get(s, "containerAnchor");
                Attached {
                    size: LSize::of(props::get(s, "layoutSize")),
                    kind: string_value(props::get(s, "elementKind")).unwrap_or_default(),
                    edges: props::get(anchor, "edges"),
                    offset: Point {
                        x: get_f(anchor, "offset.x"),
                        y: get_f(anchor, "offset.y"),
                    },
                    fractional: props::get(anchor, "isFractionalOffset") != 0,
                    z: props::get(s, "zIndex") as i64,
                }
            })
            .collect();
        let kind = if objc::is_kind_of(obj, "NSCollectionLayoutGroup") {
            let count = props::get(obj, "_count");
            Kind::Group {
                axis: props::get(obj, "_axis"),
                subitems: collections::items(props::get(obj, "subitems"))
                    .into_iter()
                    .map(Spec::of)
                    .collect(),
                count: (count > 0).then_some(count as usize),
                spacing: spacing_value(props::get(obj, "interItemSpacing")),
                provider: props::get(obj, "_itemProvider"),
            }
        } else {
            Kind::Leaf
        };
        Spec {
            size: LSize::of(props::get(obj, "layoutSize")),
            insets: cv::read_d4(obj, "contentInsets"),
            edges,
            attached,
            kind,
        }
    }
}

#[derive(Clone, Debug)]
struct Boundary {
    size: LSize,
    kind: String,
    alignment: u64,
    offset: Point,
    extends: bool,
    z: i64,
}

fn boundaries(list: Id) -> Vec<Boundary> {
    collections::items(list)
        .into_iter()
        .map(|b| Boundary {
            size: LSize::of(props::get(b, "layoutSize")),
            kind: string_value(props::get(b, "elementKind")).unwrap_or_default(),
            alignment: props::get(b, "alignment"),
            offset: Point {
                x: get_f(b, "offset.x"),
                y: get_f(b, "offset.y"),
            },
            extends: props::get(b, "extendsBoundary") != 0,
            z: props::get(b, "zIndex") as i64,
        })
        .collect()
}

/// An element placed by a layout pass, before it becomes attributes.
#[derive(Clone, Debug)]
enum Placed {
    Cell(i64, Rect),
    Supplementary(String, i64, Rect, i64),
    Decoration(String, Rect, i64),
}

/// One section being laid out.
struct Run<'a> {
    host: &'a Host,
    env: Id,
    section: i64,
    next: i64,
    count: i64,
    placed: Vec<Placed>,
    /// How many of each attached supplementary kind are placed.
    attached_index: std::collections::HashMap<String, i64>,
}

impl Run<'_> {
    fn mark(&self) -> (i64, usize) {
        (self.next, self.placed.len())
    }
    fn reset(&mut self, (next, len): (i64, usize)) {
        self.next = next;
        self.placed.truncate(len);
    }
}

fn inset(r: Rect, [t, l, b, tr]: [f64; 4]) -> Rect {
    Rect::new(
        r.x + l,
        r.y + t,
        (r.width - l - tr).max(0.0),
        (r.height - t - b).max(0.0),
    )
}

/// Places one item or group at `origin` in a container of `container`
/// size. `main` overrides its width (horizontal) or height (vertical) for
/// a group's `count` form. Returns its size including edge spacing, or
/// `None` when no items are left.
fn place(
    m: &mut dyn Machine,
    run: &mut Run,
    spec: &Spec,
    origin: Point,
    container: Size,
    main: Option<(u64, f64)>,
) -> Result<Option<Size>> {
    if run.next >= run.count {
        return Ok(None);
    }
    let [el, et, etr, eb] = spec.edges;
    let origin = Point {
        x: origin.x + el,
        y: origin.y + et,
    };
    let mut size = spec.size.resolve(container);
    match main {
        Some((HORIZONTAL, w)) => size.width = w,
        Some((VERTICAL, h)) => size.height = h,
        _ => {}
    }
    let est_w = spec.size.w.estimated() && main.is_none_or(|(a, _)| a != HORIZONTAL);
    let est_h = spec.size.h.estimated() && main.is_none_or(|(a, _)| a != VERTICAL);
    let size = match &spec.kind {
        Kind::Leaf => {
            let [t, l, b, tr] = spec.insets;
            let mut s = size;
            if est_w || est_h {
                let fixed = Size {
                    width: if est_w {
                        0.0
                    } else {
                        (s.width - l - tr).max(0.0)
                    },
                    height: if est_h {
                        0.0
                    } else {
                        (s.height - t - b).max(0.0)
                    },
                };
                let estimate = Size {
                    width: (s.width - l - tr).max(0.0),
                    height: (s.height - t - b).max(0.0),
                };
                let got = run
                    .host
                    .measure(m, None, run.section, run.next, fixed, estimate)?;
                s.width = got.width + l + tr;
                s.height = got.height + t + b;
            }
            let frame = Rect::new(origin.x, origin.y, s.width, s.height);
            let cell = inset(frame, spec.insets);
            run.placed.push(Placed::Cell(run.next, cell));
            place_attached(run, spec, cell);
            run.next += 1;
            s
        }
        Kind::Group { .. } => {
            let mark = run.mark();
            let extent = place_children(m, run, spec, origin, size)?;
            let mut final_size = size;
            if est_w {
                final_size.width = extent.width;
            }
            if est_h {
                final_size.height = extent.height;
            }
            if final_size != size && depends_on_group_size(spec) {
                run.reset(mark);
                place_children(m, run, spec, origin, final_size)?;
            }
            if run.mark().1 == mark.1 {
                return Ok(None);
            }
            final_size
        }
    };
    Ok(Some(Size {
        width: size.width + el + etr,
        height: size.height + et + eb,
    }))
}

/// Whether a group's subitems are sized from its size, so a measured
/// group size means laying them out again.
fn depends_on_group_size(spec: &Spec) -> bool {
    let Kind::Group { subitems, .. } = &spec.kind else {
        return false;
    };
    subitems.iter().any(|s| {
        matches!(s.size.w, Dim::FracW(_) | Dim::FracH(_))
            || matches!(s.size.h, Dim::FracW(_) | Dim::FracH(_))
    })
}

/// Where a supplementary item of size `s` sits on `item` at an anchor's
/// edges (NSDirectionalRectEdge: top 1, leading 2, bottom 4, trailing 8),
/// before its offset: inside the item, flush with each named edge and
/// centred along the others. An offset of half its size outward (as in
/// a badge's (0.5, -0.5) on the top trailing corner) centres it on them.
fn anchored(item: Rect, s: Size, edges: u64) -> (f64, f64) {
    let x = if edges & 2 != 0 {
        item.x
    } else if edges & 8 != 0 {
        item.x + item.width - s.width
    } else {
        item.x + (item.width - s.width) / 2.0
    };
    let y = if edges & 1 != 0 {
        item.y
    } else if edges & 4 != 0 {
        item.y + item.height - s.height
    } else {
        item.y + (item.height - s.height) / 2.0
    };
    (x, y)
}

/// Attached supplementary items, at their anchors on the item.
fn place_attached(run: &mut Run, spec: &Spec, item: Rect) {
    for a in &spec.attached {
        let s = a.size.resolve(Size {
            width: item.width,
            height: item.height,
        });
        let (x, y) = anchored(item, s, a.edges);
        let (dx, dy) = if a.fractional {
            (a.offset.x * s.width, a.offset.y * s.height)
        } else {
            (a.offset.x, a.offset.y)
        };
        let n = run.attached_index.entry(a.kind.clone()).or_insert(0);
        run.placed.push(Placed::Supplementary(
            a.kind.clone(),
            *n,
            Rect::new(x + dx, y + dy, s.width, s.height),
            a.z.max(1),
        ));
        *n += 1;
    }
}

/// A group's subitems along its axis. Returns how far they reach.
fn place_children(
    m: &mut dyn Machine,
    run: &mut Run,
    spec: &Spec,
    origin: Point,
    size: Size,
) -> Result<Size> {
    let Kind::Group {
        axis,
        subitems,
        count,
        spacing,
        provider,
    } = &spec.kind
    else {
        return Ok(size);
    };
    if *axis == CUSTOM {
        return place_custom(m, run, *provider, origin, size);
    }
    if subitems.is_empty() {
        return Ok(Size::default());
    }
    let horizontal = *axis == HORIZONTAL;
    let main_len = if horizontal { size.width } else { size.height };
    let mut pos = 0.0;
    let mut cross: f64 = 0.0;
    let mut placed_any = false;
    let mut index = 0usize;
    loop {
        let sub = &subitems[index % subitems.len()];
        let fixed_main = count.map(|n| {
            let n = n.max(1) as f64;
            (main_len - spacing * (n - 1.0)) / n
        });
        if let Some(n) = count {
            if index >= *n {
                break;
            }
        } else {
            let want = sub.size.resolve(size);
            let want = if horizontal { want.width } else { want.height };
            if index > 0 && pos + want > main_len + 0.5 {
                break;
            }
            // A full pass that placed nothing would repeat forever.
            if index >= subitems.len() && !placed_any {
                break;
            }
        }
        let at = if horizontal {
            Point {
                x: origin.x + pos,
                y: origin.y,
            }
        } else {
            Point {
                x: origin.x,
                y: origin.y + pos,
            }
        };
        let main = fixed_main.map(|v| (*axis, v));
        let Some(got) = place(m, run, sub, at, size, main)? else {
            break;
        };
        placed_any = true;
        let (along, across) = if horizontal {
            (got.width, got.height)
        } else {
            (got.height, got.width)
        };
        pos += along + spacing;
        cross = cross.max(across);
        index += 1;
        if count.is_none() && index > 10_000 {
            break;
        }
    }
    let used = (pos - spacing).max(0.0);
    Ok(if horizontal {
        Size {
            width: used,
            height: cross,
        }
    } else {
        Size {
            width: cross,
            height: used,
        }
    })
}

fn place_custom(
    m: &mut dyn Machine,
    run: &mut Run,
    provider: Id,
    origin: Point,
    size: Size,
) -> Result<Size> {
    if provider == 0 {
        return Ok(size);
    }
    crate::blocks::invoke(m, provider, &[run.env])?;
    let items = collections::items(m.x(0));
    for item in items {
        if run.next >= run.count {
            break;
        }
        let [x, y, w, h] = cv::read_d4(item, "_frame");
        run.placed.push(Placed::Cell(
            run.next,
            Rect::new(origin.x + x, origin.y + y, w, h),
        ));
        run.next += 1;
    }
    Ok(size)
}

/// A section, read from its layout object.
struct SectionSpec {
    group: Spec,
    /// top, leading, bottom, trailing.
    insets: [f64; 4],
    inter_group: f64,
    orthogonal: bool,
    boundary: Vec<Boundary>,
    decorations: Vec<(String, [f64; 4], i64)>,
    follows_insets: bool,
}

impl SectionSpec {
    fn of(obj: Id) -> SectionSpec {
        SectionSpec {
            group: Spec::of(props::get(obj, "_group")),
            insets: cv::read_d4(obj, "contentInsets"),
            inter_group: get_f(obj, "interGroupSpacing"),
            orthogonal: props::get(obj, "orthogonalScrollingBehavior") != 0,
            boundary: boundaries(props::get(obj, "boundarySupplementaryItems")),
            decorations: collections::items(props::get(obj, "decorationItems"))
                .into_iter()
                .map(|d| {
                    (
                        string_value(props::get(d, "elementKind")).unwrap_or_default(),
                        cv::read_d4(d, "contentInsets"),
                        props::get(d, "zIndex") as i64,
                    )
                })
                .collect(),
            follows_insets: props::get(obj, "supplementariesFollowContentInsets") != 0,
        }
    }
}

/// Places boundary items of one edge; returns the height they take.
fn place_boundaries(
    m: &mut dyn Machine,
    run: &mut Run,
    items: &[&Boundary],
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<f64> {
    let mut used: f64 = 0.0;
    for (n, b) in items.iter().enumerate() {
        let container = Size { width, height };
        let mut s = b.size.resolve(container);
        if b.size.h.estimated() || b.size.w.estimated() {
            let fixed = Size {
                width: if b.size.w.estimated() { 0.0 } else { s.width },
                height: if b.size.h.estimated() { 0.0 } else { s.height },
            };
            s = run
                .host
                .measure(m, Some(&b.kind), run.section, n as i64, fixed, s)?;
        }
        let bx = match b.alignment {
            // Trailing alignments.
            6..=8 => x + width - s.width,
            // Leading ones.
            2..=4 => x,
            _ => x + (width - s.width) / 2.0,
        };
        let r = Rect::new(bx + b.offset.x, y + used + b.offset.y, s.width, s.height);
        run.placed
            .push(Placed::Supplementary(b.kind.clone(), 0, r, b.z));
        if b.extends {
            used += s.height;
        }
    }
    Ok(used)
}

/// Lays out one section from `y` across `width`; returns where it ends.
fn place_section(
    m: &mut dyn Machine,
    run: &mut Run,
    sec: &SectionSpec,
    y: f64,
    width: f64,
    height: f64,
) -> Result<f64> {
    let [top, lead, bottom, trail] = sec.insets;
    let content_w = (width - lead - trail).max(0.0);
    let (bx, bw) = if sec.follows_insets {
        (lead, content_w)
    } else {
        (0.0, width)
    };
    let start = y;
    let mut y = y;
    let headers: Vec<&Boundary> = sec
        .boundary
        .iter()
        .filter(|b| cv::is_top(b.alignment))
        .collect();
    let footers: Vec<&Boundary> = sec
        .boundary
        .iter()
        .filter(|b| cv::is_bottom(b.alignment))
        .collect();
    y += place_boundaries(m, run, &headers, bx, y, bw, height)?;
    y += top;
    let container = Size {
        width: content_w,
        height,
    };
    if sec.orthogonal {
        let mut x = lead;
        let mut tallest: f64 = 0.0;
        let mut first = true;
        while run.next < run.count {
            if !first {
                x += sec.inter_group;
            }
            let at = Point { x, y };
            let Some(s) = place(m, run, &sec.group, at, container, None)? else {
                break;
            };
            first = false;
            x += s.width;
            tallest = tallest.max(s.height);
        }
        y += tallest;
    } else {
        let mut first = true;
        while run.next < run.count {
            let gap = if first { 0.0 } else { sec.inter_group };
            let at = Point {
                x: lead,
                y: y + gap,
            };
            let Some(s) = place(m, run, &sec.group, at, container, None)? else {
                break;
            };
            first = false;
            y += gap + s.height;
        }
    }
    y += bottom;
    y += place_boundaries(m, run, &footers, bx, y, bw, height)?;
    for (kind, insets, z) in &sec.decorations {
        let r = inset(Rect::new(0.0, start, width, y - start), *insets);
        run.placed.push(Placed::Decoration(kind.clone(), r, *z));
    }
    Ok(y)
}

/// The layout environment a section provider is given.
fn environment(m: &mut dyn Machine, collection: Id, width: f64, height: f64) -> Result<Id> {
    let env_cls = objc::class_named("_UICollectionLayoutEnvironment").unwrap_or(0);
    let container_cls = objc::class_named("_UICollectionLayoutContainer").unwrap_or(0);
    let container = objc::autorelease(objc::create_instance(container_cls));
    let full = view::view(collection, |d| d.frame);
    set_f(container, "contentSize.w", full.width);
    set_f(container, "contentSize.h", full.height);
    set_f(container, "effectiveContentSize.w", width);
    set_f(container, "effectiveContentSize.h", height);
    objc::send(m, collection, "adjustedContentInset", &[])?;
    // NSDirectionalEdgeInsets: top, leading, bottom, trailing.
    let insets = [m.d(0), m.d(1), m.d(2), m.d(3)];
    for (i, v) in insets.into_iter().enumerate() {
        set_f(container, &format!("effectiveContentInsets.{i}"), v);
    }
    let env = objc::autorelease(objc::create_instance(env_cls));
    props::set_object(m, env, "container", container)?;
    let traits = objc::send(m, collection, "traitCollection", &[])?;
    props::set_object(m, env, "traitCollection", traits)?;
    Ok(env)
}

/// `prepareLayout`: every section from its provider (or the one section),
/// down the page.
fn prepare(m: &mut dyn Machine) -> Result<()> {
    let layout = m.x(0);
    let collection = props::get(layout, "collectionView");
    if collection == 0 {
        return cv::store(m, layout, Vec::new(), Size::default());
    }
    let host = Host { cv: collection };
    let counts = host.counts(m)?;
    let frame = view::view(collection, |d| d.frame);
    objc::send(m, collection, "adjustedContentInset", &[])?;
    let (it, il, ib, ir) = (m.d(0), m.d(1), m.d(2), m.d(3));
    let width = (frame.width - il - ir).max(0.0);
    let height = (frame.height - it - ib).max(0.0);
    let env = environment(m, collection, width, height)?;
    let config = props::get(layout, "configuration");
    let inter_section = if config == 0 {
        0.0
    } else {
        get_f(config, "interSectionSpacing")
    };
    let provider = props::get(layout, "_provider");
    let fixed = props::get(layout, "_section");
    let mut y = 0.0;
    let mut attrs = Vec::new();
    for (s, &n) in counts.iter().enumerate() {
        let section = if provider != 0 {
            crate::blocks::invoke(m, provider, &[s as u64, env])?;
            m.x(0)
        } else {
            fixed
        };
        if section == 0 {
            continue;
        }
        if s > 0 {
            y += inter_section;
        }
        let spec = SectionSpec::of(section);
        let mut run = Run {
            host: &host,
            env,
            section: s as i64,
            next: 0,
            count: n,
            placed: Vec::new(),
            attached_index: Default::default(),
        };
        y = place_section(m, &mut run, &spec, y, width, height)?;
        for p in run.placed {
            attrs.push(match p {
                Placed::Cell(i, r) => cv::cell_attributes(s as i64, i, r),
                Placed::Supplementary(k, i, r, z) => {
                    cv::supplementary_attributes(&k, s as i64, i, r, z)
                }
                Placed::Decoration(k, r, z) => cv::decoration_attributes(&k, s as i64, r, z),
            });
        }
    }
    cv::store(m, layout, attrs, Size { width, height: y })
}

fn is_kind(m: &mut dyn Machine, kind: u64) -> Result<()> {
    let same = props::get(m.x(0), "_kind") == kind;
    ret_bool(m, same)
}

fn dimension(m: &mut dyn Machine, kind: u64) -> Result<()> {
    let cls = m.x(0);
    let v = m.d(0);
    let d = objc::autorelease(objc::create_instance(cls));
    props::set_raw(d, "_kind", kind);
    set_f(d, "dimension", v);
    ret(m, d)
}

fn new_of(m: &mut dyn Machine, pairs: &[(&str, Id)]) -> Result<Id> {
    let cls = m.x(0);
    let obj = objc::autorelease(objc::create_instance(cls));
    for &(k, v) in pairs {
        props::set_object(m, obj, k, v)?;
    }
    Ok(obj)
}

fn group(m: &mut dyn Machine, axis: u64, form: &str) -> Result<()> {
    let (size, arg, count) = (m.x(2), m.x(3), m.x(4));
    let subitems = match form {
        "subitems" => arg,
        _ => collections::array(&[arg]),
    };
    let g = new_of(m, &[("layoutSize", size), ("subitems", subitems)])?;
    props::set_raw(g, "_axis", axis);
    if form == "count" {
        props::set_raw(g, "_count", count);
    }
    ret(m, g)
}

/// A list section, as `UICollectionLayoutListConfiguration` describes one:
/// full-width rows of estimated height 44, with a header or footer when
/// asked for.
fn list_section(m: &mut dyn Machine, config: Id) -> Result<Id> {
    let dim_cls = objc::class_named("NSCollectionLayoutDimension").unwrap_or(0);
    let size_cls = objc::class_named("NSCollectionLayoutSize").unwrap_or(0);
    let item_cls = objc::class_named("NSCollectionLayoutItem").unwrap_or(0);
    let group_cls = objc::class_named("NSCollectionLayoutGroup").unwrap_or(0);
    let section_cls = objc::class_named("NSCollectionLayoutSection").unwrap_or(0);
    let boundary_cls =
        objc::class_named("NSCollectionLayoutBoundarySupplementaryItem").unwrap_or(0);
    let full = objc::send_f(m, dim_cls, "fractionalWidthDimension:", &[], &[1.0])?;
    let est = objc::send_f(m, dim_cls, "estimatedDimension:", &[], &[44.0])?;
    let size = objc::send(
        m,
        size_cls,
        "sizeWithWidthDimension:heightDimension:",
        &[full, est],
    )?;
    let item = objc::send(m, item_cls, "itemWithLayoutSize:", &[size])?;
    let items = collections::array(&[item]);
    let group = objc::send(
        m,
        group_cls,
        "verticalGroupWithLayoutSize:subitems:",
        &[size, items],
    )?;
    let section = objc::send(m, section_cls, "sectionWithGroup:", &[group])?;
    let appearance = props::get(config, "appearance");
    if appearance == LIST_INSET_GROUPED || appearance == LIST_SIDEBAR {
        for (i, v) in [0.0, 20.0, 0.0, 20.0].into_iter().enumerate() {
            set_f(section, &format!("contentInsets.{i}"), v);
        }
    }
    let mut extra = Vec::new();
    for (mode, kind, alignment) in [
        ("headerMode", cv::HEADER_KIND, 1u64),
        ("footerMode", cv::FOOTER_KIND, 5),
    ] {
        if props::get(config, mode) == LIST_SUPPLEMENTARY {
            let b = objc::send(
                m,
                boundary_cls,
                "boundarySupplementaryItemWithLayoutSize:elementKind:alignment:",
                &[size, string(kind), alignment],
            )?;
            extra.push(b);
        }
    }
    if !extra.is_empty() {
        let arr = collections::array(&extra);
        props::set_object(m, section, "boundarySupplementaryItems", arr)?;
    }
    Ok(section)
}

pub(crate) fn setup(layout: Class) {
    use objc::{add_class_method as cm, add_method as im};
    let nsobject = objc::class_named("NSObject");

    let dim = class("NSCollectionLayoutDimension", nsobject);
    props::doubles(dim, &[("dimension", 0.0)]);
    for (sel, f) in [
        (
            "fractionalWidthDimension:",
            (|m: &mut dyn Machine| dimension(m, FRACTIONAL_WIDTH)) as HostFn,
        ),
        ("fractionalHeightDimension:", |m| {
            dimension(m, FRACTIONAL_HEIGHT)
        }),
        ("absoluteDimension:", |m| dimension(m, ABSOLUTE)),
        ("estimatedDimension:", |m| dimension(m, ESTIMATED)),
        ("uniformAcrossSiblingsWithEstimate:", |m| {
            dimension(m, UNIFORM)
        }),
    ] {
        cm(dim, sel, f);
    }
    for (sel, kind) in [
        ("isFractionalWidth", FRACTIONAL_WIDTH),
        ("isFractionalHeight", FRACTIONAL_HEIGHT),
        ("isAbsolute", ABSOLUTE),
        ("isEstimated", ESTIMATED),
        ("isUniformAcrossSiblings", UNIFORM),
    ] {
        let f: HostFn = match kind {
            FRACTIONAL_WIDTH => |m| is_kind(m, FRACTIONAL_WIDTH),
            FRACTIONAL_HEIGHT => |m| is_kind(m, FRACTIONAL_HEIGHT),
            ABSOLUTE => |m| is_kind(m, ABSOLUTE),
            ESTIMATED => |m| is_kind(m, ESTIMATED),
            _ => |m| is_kind(m, UNIFORM),
        };
        im(dim, sel, f);
    }

    let size = class("NSCollectionLayoutSize", nsobject);
    props::objects(size, &["widthDimension", "heightDimension"]);
    cm(size, "sizeWithWidthDimension:heightDimension:", |m| {
        let (w, h) = (m.x(2), m.x(3));
        let s = new_of(m, &[("widthDimension", w), ("heightDimension", h)])?;
        ret(m, s)
    });

    let spacing = class("NSCollectionLayoutSpacing", nsobject);
    props::doubles(spacing, &[("spacing", 0.0)]);
    props::scalars(spacing, &[("isFlexibleSpacing", 0)]);
    im(spacing, "isFixedSpacing", |m| {
        let fixed = props::get(m.x(0), "isFlexibleSpacing") == 0;
        ret_bool(m, fixed)
    });
    for (sel, flexible) in [("fixedSpacing:", 0u64), ("flexibleSpacing:", 1)] {
        let f: HostFn = if flexible == 0 {
            |m| {
                let v = m.d(0);
                let s = new_of(m, &[])?;
                set_f(s, "spacing", v);
                ret(m, s)
            }
        } else {
            |m| {
                let v = m.d(0);
                let s = new_of(m, &[])?;
                set_f(s, "spacing", v);
                props::set_raw(s, "isFlexibleSpacing", 1);
                ret(m, s)
            }
        };
        cm(spacing, sel, f);
    }

    let edge = class("NSCollectionLayoutEdgeSpacing", nsobject);
    props::objects(edge, &["leading", "top", "trailing", "bottom"]);
    cm(edge, "spacingForLeading:top:trailing:bottom:", |m| {
        let (l, t, tr, b) = (m.x(2), m.x(3), m.x(4), m.x(5));
        let e = new_of(
            m,
            &[("leading", l), ("top", t), ("trailing", tr), ("bottom", b)],
        )?;
        ret(m, e)
    });

    let anchor = class("NSCollectionLayoutAnchor", nsobject);
    props::scalars(
        anchor,
        &[
            ("edges", 0),
            ("isFractionalOffset", 0),
            ("isAbsoluteOffset", 0),
        ],
    );
    im(anchor, "offset", |m| {
        let obj = m.x(0);
        m.set_d(0, get_f(obj, "offset.x"));
        m.set_d(1, get_f(obj, "offset.y"));
        Ok(())
    });
    for (sel, mode) in [
        ("layoutAnchorWithEdges:", 0u64),
        ("layoutAnchorWithEdges:fractionalOffset:", 1),
        ("layoutAnchorWithEdges:absoluteOffset:", 2),
    ] {
        let f: HostFn = match mode {
            0 => |m| {
                let edges = m.x(2);
                let a = new_of(m, &[])?;
                props::set_raw(a, "edges", edges);
                ret(m, a)
            },
            1 => |m| {
                let (edges, x, y) = (m.x(2), m.d(0), m.d(1));
                let a = new_of(m, &[])?;
                props::set_raw(a, "edges", edges);
                props::set_raw(a, "isFractionalOffset", 1);
                set_f(a, "offset.x", x);
                set_f(a, "offset.y", y);
                ret(m, a)
            },
            _ => |m| {
                let (edges, x, y) = (m.x(2), m.d(0), m.d(1));
                let a = new_of(m, &[])?;
                props::set_raw(a, "edges", edges);
                props::set_raw(a, "isAbsoluteOffset", 1);
                set_f(a, "offset.x", x);
                set_f(a, "offset.y", y);
                ret(m, a)
            },
        };
        cm(anchor, sel, f);
    }

    let item = class("NSCollectionLayoutItem", nsobject);
    props::objects(item, &["layoutSize", "edgeSpacing"]);
    props::copies(item, &["supplementaryItems"]);
    cv::insets_property(item, "contentInsets", "setContentInsets:");
    im(item, "directionalContentInsets", |m| {
        let v = cv::read_d4(m.x(0), "contentInsets");
        for (i, x) in v.into_iter().enumerate() {
            m.set_d(i, x);
        }
        Ok(())
    });
    cm(item, "itemWithLayoutSize:", |m| {
        let size = m.x(2);
        let i = new_of(m, &[("layoutSize", size)])?;
        ret(m, i)
    });
    cm(item, "itemWithLayoutSize:supplementaryItems:", |m| {
        let (size, supps) = (m.x(2), m.x(3));
        let i = new_of(m, &[("layoutSize", size), ("supplementaryItems", supps)])?;
        ret(m, i)
    });
    im(item, "copyWithZone:", |m| {
        let obj = m.x(0);
        let copy = objc::create_instance(objc::isa(obj));
        props::copy_all(obj, copy);
        ret(m, copy)
    });

    let group_cls = class("NSCollectionLayoutGroup", Some(item));
    props::copies(group_cls, &["subitems"]);
    props::objects(group_cls, &["interItemSpacing", "_itemProvider"]);
    props::copies(group_cls, &["supplementaryItems"]);
    for (sel, f) in [
        (
            "horizontalGroupWithLayoutSize:subitem:count:",
            (|m: &mut dyn Machine| group(m, HORIZONTAL, "count")) as HostFn,
        ),
        (
            "horizontalGroupWithLayoutSize:repeatingSubitem:count:",
            |m| group(m, HORIZONTAL, "count"),
        ),
        ("horizontalGroupWithLayoutSize:subitems:", |m| {
            group(m, HORIZONTAL, "subitems")
        }),
        ("verticalGroupWithLayoutSize:subitem:count:", |m| {
            group(m, VERTICAL, "count")
        }),
        ("verticalGroupWithLayoutSize:repeatingSubitem:count:", |m| {
            group(m, VERTICAL, "count")
        }),
        ("verticalGroupWithLayoutSize:subitems:", |m| {
            group(m, VERTICAL, "subitems")
        }),
        ("customGroupWithLayoutSize:itemProvider:", |m| {
            let (size, provider) = (m.x(2), m.x(3));
            let g = new_of(m, &[("layoutSize", size)])?;
            let block = crate::blocks::copy(m, provider)?;
            props::set_object(m, g, "_itemProvider", block)?;
            objc::release(m, block)?;
            props::set_raw(g, "_axis", CUSTOM);
            ret(m, g)
        }),
    ] {
        cm(group_cls, sel, f);
    }
    im(group_cls, "visualDescription", |m| {
        ret(m, string("NSCollectionLayoutGroup"))
    });

    let custom = class("NSCollectionLayoutGroupCustomItem", nsobject);
    props::scalars(custom, &[("zIndex", 0)]);
    im(custom, "frame", |m| {
        let v = cv::read_d4(m.x(0), "_frame");
        for (i, x) in v.into_iter().enumerate() {
            m.set_d(i, x);
        }
        Ok(())
    });
    for (sel, with_z) in [
        ("customItemWithFrame:", false),
        ("customItemWithFrame:zIndex:", true),
    ] {
        let f: HostFn = if with_z {
            |m| {
                let (r, z) = ([m.d(0), m.d(1), m.d(2), m.d(3)], m.x(2));
                let c = new_of(m, &[])?;
                for (i, v) in r.into_iter().enumerate() {
                    set_f(c, &format!("_frame.{i}"), v);
                }
                props::set_raw(c, "zIndex", z);
                ret(m, c)
            }
        } else {
            |m| {
                let r = [m.d(0), m.d(1), m.d(2), m.d(3)];
                let c = new_of(m, &[])?;
                for (i, v) in r.into_iter().enumerate() {
                    set_f(c, &format!("_frame.{i}"), v);
                }
                ret(m, c)
            }
        };
        cm(custom, sel, f);
    }

    let supp = class("NSCollectionLayoutSupplementaryItem", Some(item));
    props::copies(supp, &["elementKind"]);
    props::objects(supp, &["containerAnchor", "itemAnchor"]);
    props::scalars(supp, &[("zIndex", 1)]);
    cm(
        supp,
        "supplementaryItemWithLayoutSize:elementKind:containerAnchor:",
        |m| {
            let (size, kind, anchor) = (m.x(2), m.x(3), m.x(4));
            let s = new_of(
                m,
                &[
                    ("layoutSize", size),
                    ("elementKind", kind),
                    ("containerAnchor", anchor),
                ],
            )?;
            ret(m, s)
        },
    );
    cm(
        supp,
        "supplementaryItemWithLayoutSize:elementKind:containerAnchor:itemAnchor:",
        |m| {
            let (size, kind, anchor, item_anchor) = (m.x(2), m.x(3), m.x(4), m.x(5));
            let s = new_of(
                m,
                &[
                    ("layoutSize", size),
                    ("elementKind", kind),
                    ("containerAnchor", anchor),
                    ("itemAnchor", item_anchor),
                ],
            )?;
            ret(m, s)
        },
    );

    let boundary = class("NSCollectionLayoutBoundarySupplementaryItem", Some(supp));
    props::scalars(
        boundary,
        &[
            ("alignment", 0),
            ("pinToVisibleBounds", 0),
            ("extendsBoundary", 1),
        ],
    );
    im(boundary, "offset", |m| {
        let obj = m.x(0);
        m.set_d(0, get_f(obj, "offset.x"));
        m.set_d(1, get_f(obj, "offset.y"));
        Ok(())
    });
    cm(
        boundary,
        "boundarySupplementaryItemWithLayoutSize:elementKind:alignment:",
        |m| {
            let (size, kind, alignment) = (m.x(2), m.x(3), m.x(4));
            let b = new_of(m, &[("layoutSize", size), ("elementKind", kind)])?;
            props::set_raw(b, "alignment", alignment);
            ret(m, b)
        },
    );
    cm(
        boundary,
        "boundarySupplementaryItemWithLayoutSize:elementKind:alignment:absoluteOffset:",
        |m| {
            let (size, kind, alignment, x, y) = (m.x(2), m.x(3), m.x(4), m.d(0), m.d(1));
            let b = new_of(m, &[("layoutSize", size), ("elementKind", kind)])?;
            props::set_raw(b, "alignment", alignment);
            set_f(b, "offset.x", x);
            set_f(b, "offset.y", y);
            ret(m, b)
        },
    );

    let decoration = class("NSCollectionLayoutDecorationItem", Some(item));
    props::copies(decoration, &["elementKind"]);
    props::scalars(decoration, &[("zIndex", 0)]);
    cm(
        decoration,
        "backgroundDecorationItemWithElementKind:",
        |m| {
            let kind = m.x(2);
            let d = new_of(m, &[("elementKind", kind)])?;
            ret(m, d)
        },
    );

    let section = class("NSCollectionLayoutSection", nsobject);
    props::objects(section, &["_group"]);
    props::copies(
        section,
        &[
            "boundarySupplementaryItems",
            "decorationItems",
            "visibleItemsInvalidationHandler",
        ],
    );
    props::doubles(section, &[("interGroupSpacing", 0.0)]);
    props::scalars(
        section,
        &[
            ("orthogonalScrollingBehavior", 0),
            ("supplementariesFollowContentInsets", 1),
            ("contentInsetsReference", 0),
            ("supplementaryContentInsetsReference", 0),
        ],
    );
    cv::insets_property(section, "contentInsets", "setContentInsets:");
    cm(section, "sectionWithGroup:", |m| {
        let g = m.x(2);
        let s = new_of(m, &[("_group", g)])?;
        ret(m, s)
    });
    cm(
        section,
        "sectionWithListConfiguration:layoutEnvironment:",
        |m| {
            let config = m.x(2);
            let s = list_section(m, config)?;
            ret(m, s)
        },
    );
    im(section, "copyWithZone:", |m| {
        let obj = m.x(0);
        let copy = objc::create_instance(objc::isa(obj));
        props::copy_all(obj, copy);
        ret(m, copy)
    });

    let list = class("UICollectionLayoutListConfiguration", nsobject);
    props::scalars(
        list,
        &[
            ("appearance", 0),
            ("headerMode", 0),
            ("footerMode", 0),
            ("showsSeparators", 1),
        ],
    );
    props::objects(list, &["backgroundColor", "separatorConfiguration"]);
    props::copies(
        list,
        &[
            "itemSeparatorHandler",
            "leadingSwipeActionsConfigurationProvider",
            "trailingSwipeActionsConfigurationProvider",
        ],
    );
    props::doubles(list, &[("headerTopPadding", 0.0)]);
    im(list, "initWithAppearance:", |m| {
        let (obj, a) = (m.x(0), m.x(2));
        props::set_raw(obj, "appearance", a);
        ret(m, obj)
    });
    im(list, "copyWithZone:", |m| {
        let obj = m.x(0);
        let copy = objc::create_instance(objc::isa(obj));
        props::copy_all(obj, copy);
        ret(m, copy)
    });

    let env = class("_UICollectionLayoutEnvironment", nsobject);
    props::objects(env, &["container", "traitCollection"]);
    let container = class("_UICollectionLayoutContainer", nsobject);
    for name in ["contentSize", "effectiveContentSize"] {
        im(container, name, |m| {
            let (obj, sel) = (m.x(0), m.x(1));
            let n = objc::sel_name(sel);
            m.set_d(0, get_f(obj, &format!("{n}.w")));
            m.set_d(1, get_f(obj, &format!("{n}.h")));
            Ok(())
        });
    }
    im(container, "contentInsets", |m| {
        for i in 0..4 {
            m.set_d(i, 0.0);
        }
        Ok(())
    });
    im(container, "effectiveContentInsets", |m| {
        let v = cv::read_d4(m.x(0), "effectiveContentInsets");
        for (i, x) in v.into_iter().enumerate() {
            m.set_d(i, x);
        }
        Ok(())
    });

    let config = class("UICollectionViewCompositionalLayoutConfiguration", nsobject);
    props::scalars(
        config,
        &[("scrollDirection", 0), ("contentInsetsReference", 0)],
    );
    props::doubles(config, &[("interSectionSpacing", 0.0)]);
    props::copies(config, &["boundarySupplementaryItems"]);
    im(config, "copyWithZone:", |m| {
        let obj = m.x(0);
        let copy = objc::create_instance(objc::isa(obj));
        props::copy_all(obj, copy);
        ret(m, copy)
    });

    let comp = class("UICollectionViewCompositionalLayout", Some(layout));
    props::objects(comp, &["_section", "_provider"]);
    props::copies(comp, &["configuration"]);
    for (sel, f) in [
        (
            "initWithSection:",
            (|m: &mut dyn Machine| init(m, false, false)) as HostFn,
        ),
        ("initWithSection:configuration:", |m| init(m, false, true)),
        ("initWithSectionProvider:", |m| init(m, true, false)),
        ("initWithSectionProvider:configuration:", |m| {
            init(m, true, true)
        }),
        ("prepareLayout", prepare),
        ("setConfiguration:", |m| {
            let (obj, c) = (m.x(0), m.x(2));
            let copy = objc::send(m, c, "copy", &[])?;
            props::set_object(m, obj, "configuration", copy)?;
            objc::release(m, copy)?;
            objc::send(m, obj, "invalidateLayout", &[]).map(drop)
        }),
    ] {
        im(comp, sel, f);
    }
    cm(comp, "layoutWithListConfiguration:", |m| {
        let (cls, config) = (m.x(0), m.x(2));
        let section = list_section(m, config)?;
        let obj = objc::send(m, cls, "alloc", &[])?;
        let obj = objc::send(m, obj, "initWithSection:", &[section])?;
        ret(m, objc::autorelease(obj))
    });
}

fn init(m: &mut dyn Machine, provider: bool, with_config: bool) -> Result<()> {
    let (obj, arg, config) = (m.x(0), m.x(2), m.x(3));
    if provider {
        let block = crate::blocks::copy(m, arg)?;
        props::set_object(m, obj, "_provider", block)?;
        objc::release(m, block)?;
    } else {
        props::set_object(m, obj, "_section", arg)?;
    }
    let config = if with_config && config != 0 {
        objc::send(m, config, "copy", &[])?
    } else {
        let cls =
            objc::class_named("UICollectionViewCompositionalLayoutConfiguration").unwrap_or(0);
        objc::send(m, cls, "new", &[])?
    };
    props::set_object(m, obj, "configuration", config)?;
    objc::release(m, config)?;
    ret(m, obj)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dimensions_resolve_against_their_container() {
        let c = Size {
            width: 400.0,
            height: 800.0,
        };
        assert_eq!(Dim::FracW(0.5).resolve(c), 200.0);
        assert_eq!(Dim::FracH(0.25).resolve(c), 200.0);
        assert_eq!(Dim::Abs(44.0).resolve(c), 44.0);
        assert_eq!(Dim::Est(60.0).resolve(c), 60.0);
        assert!(Dim::Est(1.0).estimated() && !Dim::Abs(1.0).estimated());
    }

    #[test]
    fn anchors_sit_inside_their_edges() {
        let item = Rect::new(10.0, 20.0, 100.0, 200.0);
        let s = Size {
            width: 100.0,
            height: 20.0,
        };
        // Firefox's tab title, anchored to the bottom.
        assert_eq!(anchored(item, s, 4), (10.0, 200.0));
        let badge = Size {
            width: 20.0,
            height: 20.0,
        };
        // Top trailing corner.
        assert_eq!(anchored(item, badge, 1 | 8), (90.0, 20.0));
        // Leading, centred vertically.
        assert_eq!(anchored(item, badge, 2), (10.0, 110.0));
    }

    #[test]
    fn insets_shrink_a_frame() {
        let r = inset(Rect::new(0.0, 0.0, 100.0, 50.0), [5.0, 10.0, 5.0, 10.0]);
        assert_eq!(r, Rect::new(10.0, 5.0, 80.0, 40.0));
    }
}
