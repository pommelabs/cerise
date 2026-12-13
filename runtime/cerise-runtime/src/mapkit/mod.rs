//! MapKit: `MKMapView` and its annotations.
//!
//! A map view shows the world in Web Mercator ([`geometry`]), drawn from
//! vector tiles ([`tiles`], styled by [`style`]): it keeps a center in map
//! points and a zoom, in map points per screen point. Dragging pans it and
//! a double tap zooms in. Annotations get views from the delegate or a red
//! pin; tapping one selects it and shows its callout. The user's location
//! comes from Core Location, which has one only when the host gives it one
//! ([`crate::corelocation`]).
//!
//! Sources: Apple's public MapKit documentation for MKMapView,
//! MKMapViewDelegate, MKAnnotation, MKAnnotationView, MKPinAnnotationView,
//! MKPointAnnotation, MKShape and MKUserLocation.

mod directions;
pub mod geometry;
pub mod mvt;
mod overlay;
mod search;
mod service;
pub mod style;
pub mod tiles;

use std::collections::HashMap;

use cerise_abi::{HostFn, Machine, Result};

use crate::foundation::{self, props};
use crate::graphics::{Color, DrawOp, PathEl, Point, Rect};
use crate::objc::{self, Id};
use crate::text::Face;
use crate::uikit::{bool_arg, point_arg, ret, ret_bool, ret_point, ret_rect, view};
use geometry::{Coordinate, MapPoint, MapRect, Region, WORLD};

/// The most zoomed in a map gets: about 4 cm per point.
const MIN_MAP_POINTS_PER_POINT: f64 = 0.25;
/// A pin's size, and where its needle ends (at the bottom middle).
const PIN: (f64, f64) = (28.0, 40.0);
/// The user location dot's size.
const DOT: f64 = 22.0;
const CALLOUT_HEIGHT: f64 = 46.0;

/// What a map view keeps beside its properties.
#[derive(Default)]
struct MapState {
    /// The center of the map, in map points.
    center: MapPoint,
    /// The size of map the view shows at least, in map points: set by
    /// `region`, kept across size changes.
    fit: (f64, f64),
    /// Annotations, retained, in the order added.
    annotations: Vec<Id>,
    /// The view for each annotation that has one (retained).
    views: HashMap<Id, Id>,
    /// Views waiting to be reused, by reuse identifier (retained).
    reusable: HashMap<String, Vec<Id>>,
    selected: Id,
    /// The selected annotation's callout view, retained.
    callout: Id,
    /// Where a pan started: the touch and the map's center then.
    drag: Option<(Point, MapPoint)>,
    /// Whether the map moved since its touch began.
    dragged: bool,
    /// The fingers on the map, by touch, and where they are.
    fingers: Vec<(Id, Point)>,
    /// A pinch: the fingers' distance apart and the map's scale when it
    /// began, and the map point between them.
    pinch: Option<(f64, f64, MapPoint)>,
    /// When the last tap ended, for double taps.
    last_tap: f64,
    /// The `MKUserLocation`, made on first use (retained).
    user_location: Id,
    /// Whether the delegate has been told of the first region.
    told_first_region: bool,
}

crate::process_local! {
    static MAPS: std::sync::Mutex<HashMap<Id, MapState>> = std::sync::Mutex::new(HashMap::new());
}

fn with<R>(map: Id, f: impl FnOnce(&mut MapState) -> R) -> R {
    MAPS.with(|maps| {
        let mut maps = maps.lock().unwrap();
        let st = maps.entry(map).or_insert_with(default_state);
        f(st)
    })
}

/// A map nobody has set a region on: the contiguous United States, as
/// the Simulator's US English device shows.
fn default_state() -> MapState {
    let r = geometry::rect_for_region(default_region());
    MapState {
        center: geometry::point_for(default_region().center),
        fit: (r.width, r.height),
        ..MapState::default()
    }
}

fn default_region() -> Region {
    Region {
        center: Coordinate {
            latitude: 38.5,
            longitude: -96.0,
        },
        latitude_delta: 30.0,
        longitude_delta: 60.0,
    }
}

fn bounds_size(map: Id) -> (f64, f64) {
    view::view(map, |v| (v.frame.width, v.frame.height))
}

/// Map points per screen point.
fn scale_of(st: &MapState, (w, h): (f64, f64)) -> f64 {
    let (w, h) = if w > 0.0 && h > 0.0 {
        (w, h)
    } else {
        (320.0, 460.0)
    };
    let s = (st.fit.0 / w).max(st.fit.1 / h);
    s.clamp(MIN_MAP_POINTS_PER_POINT, WORLD / w)
}

fn scale(map: Id) -> f64 {
    let size = bounds_size(map);
    with(map, |st| scale_of(st, size))
}

/// Keeps the center where the map shows no more than the world: across
/// it wraps around, but up and down it stops at the poles.
fn clamp_center(st: &mut MapState, size: (f64, f64)) {
    let s = scale_of(st, size);
    let half = size.1.max(1.0) * s / 2.0;
    st.center.x = st.center.x.rem_euclid(WORLD);
    st.center.y = if half * 2.0 >= WORLD {
        WORLD / 2.0
    } else {
        st.center.y.clamp(half, WORLD - half)
    };
}

fn visible_rect(map: Id) -> MapRect {
    let size = bounds_size(map);
    with(map, |st| {
        let s = scale_of(st, size);
        let (w, h) = (size.0 * s, size.1 * s);
        MapRect {
            x: st.center.x - w / 2.0,
            y: st.center.y - h / 2.0,
            width: w,
            height: h,
        }
    })
}

fn region(map: Id) -> Region {
    let r = visible_rect(map);
    let center = with(map, |st| geometry::coordinate_for(st.center));
    let full = geometry::region_for_rect(r);
    Region { center, ..full }
}

/// Where map point `p` is in the map view's bounds, taking the copy of
/// the world nearest the center.
fn point_in_view(map: Id, p: MapPoint) -> Point {
    let size = bounds_size(map);
    let (center, s) = with(map, |st| (st.center, scale_of(st, size)));
    let mut dx = p.x - center.x;
    if dx > WORLD / 2.0 {
        dx -= WORLD;
    } else if dx < -WORLD / 2.0 {
        dx += WORLD;
    }
    Point {
        x: size.0 / 2.0 + dx / s,
        y: size.1 / 2.0 + (p.y - center.y) / s,
    }
}

fn map_point_at(map: Id, p: Point) -> MapPoint {
    let size = bounds_size(map);
    let (center, s) = with(map, |st| (st.center, scale_of(st, size)));
    MapPoint {
        x: (center.x + (p.x - size.0 / 2.0) * s).rem_euclid(WORLD),
        y: (center.y + (p.y - size.1 / 2.0) * s).clamp(0.0, WORLD),
    }
}

fn delegate(map: Id) -> Id {
    props::get(map, "delegate")
}

fn tell(m: &mut dyn Machine, map: Id, selector: &str, args: &[u64]) -> Result<()> {
    let d = delegate(map);
    if d != 0 {
        let mut all = vec![map];
        all.extend_from_slice(args);
        objc::send_if_responds(m, d, selector, &all)?;
    }
    Ok(())
}

/// Moves the map, telling the delegate before and after.
fn move_to(
    m: &mut dyn Machine,
    map: Id,
    center: MapPoint,
    fit: Option<(f64, f64)>,
    animated: bool,
) -> Result<()> {
    tell(
        m,
        map,
        "mapView:regionWillChangeAnimated:",
        &[animated as u64],
    )?;
    let size = bounds_size(map);
    with(map, |st| {
        st.center = center;
        if let Some(f) = fit {
            st.fit = f;
        }
        clamp_center(st, size);
    });
    place_annotation_views(m, map)?;
    tell(
        m,
        map,
        "mapView:regionDidChangeAnimated:",
        &[animated as u64],
    )
}

/// Zooms by `factor` (2 zooms in one level) about the screen point `at`.
fn zoom(m: &mut dyn Machine, map: Id, factor: f64, at: Point, animated: bool) -> Result<()> {
    let size = bounds_size(map);
    let anchor = map_point_at(map, at);
    let (s, center) = with(map, |st| (scale_of(st, size), st.center));
    let new_s = (s / factor).clamp(MIN_MAP_POINTS_PER_POINT, WORLD / size.0.max(1.0));
    let k = new_s / s;
    let center = MapPoint {
        x: anchor.x + (center.x - anchor.x) * k,
        y: anchor.y + (center.y - anchor.y) * k,
    };
    move_to(
        m,
        map,
        center,
        Some((size.0 * new_s, size.1 * new_s)),
        animated,
    )
}

fn set_region(m: &mut dyn Machine, map: Id, r: Region, animated: bool) -> Result<()> {
    if !(r.center.latitude.is_finite() && r.center.longitude.is_finite())
        || r.center.latitude.abs() > 90.0
        || r.center.longitude.abs() > 180.0
        || !(r.latitude_delta >= 0.0 && r.longitude_delta >= 0.0)
    {
        let reason = format!(
            "Invalid Region <center:{:+.8}, {:+.8} span:{:+.8}, {:+.8}>",
            r.center.latitude, r.center.longitude, r.latitude_delta, r.longitude_delta
        );
        return Err(cerise_abi::Trap::Crash(reason));
    }
    let rect = geometry::rect_for_region(r);
    move_to(
        m,
        map,
        geometry::point_for(r.center),
        Some((rect.width.max(1e-6), rect.height.max(1e-6))),
        animated,
    )
}

// ---- Annotations ------------------------------------------------------------

fn coordinate_of(m: &mut dyn Machine, annotation: Id) -> Result<Coordinate> {
    objc::send(m, annotation, "coordinate", &[])?;
    Ok(Coordinate {
        latitude: m.d(0),
        longitude: m.d(1),
    })
}

fn string_of(m: &mut dyn Machine, obj: Id, selector: &str) -> Result<Option<String>> {
    Ok(objc::send_if_responds(m, obj, selector, &[])?
        .and_then(foundation::string_value)
        .filter(|s| !s.is_empty()))
}

fn is_user_location(obj: Id) -> bool {
    obj != 0 && objc::is_kind_of(obj, "MKUserLocation")
}

/// A view for `annotation`: the delegate's, or the map's own (a red pin,
/// or the blue dot for the user's location).
fn make_view(m: &mut dyn Machine, map: Id, annotation: Id) -> Result<Id> {
    let d = delegate(map);
    if d != 0 {
        if let Some(v) =
            objc::send_if_responds(m, d, "mapView:viewForAnnotation:", &[map, annotation])?
        {
            if v != 0 {
                objc::retain(v);
                if props::get(v, "annotation") != annotation {
                    objc::send(m, v, "setAnnotation:", &[annotation])?;
                }
                return Ok(v);
            }
            // A delegate that answers nil for the user's location gets the
            // standard dot; for others, no view, as on iOS.
            if !is_user_location(annotation) {
                return Ok(0);
            }
        }
    }
    let (cls, id) = if is_user_location(annotation) {
        ("_MKUserLocationView", "")
    } else {
        ("MKPinAnnotationView", "")
    };
    let cls = objc::class_named(cls).expect("MapKit's classes");
    let v = objc::send(m, cls, "alloc", &[])?;
    let reuse = if id.is_empty() {
        0
    } else {
        foundation::new_string(id)
    };
    let v = objc::send(
        m,
        v,
        "initWithAnnotation:reuseIdentifier:",
        &[annotation, reuse],
    )?;
    if !is_user_location(annotation) {
        props::set_raw(v, "canShowCallout", 1);
    }
    Ok(v)
}

fn add_annotations(m: &mut dyn Machine, map: Id, list: &[Id]) -> Result<()> {
    let mut added = Vec::new();
    for &a in list {
        if a == 0 || with(map, |st| st.annotations.contains(&a)) {
            continue;
        }
        objc::retain(a);
        with(map, |st| st.annotations.push(a));
        let v = make_view(m, map, a)?;
        if v == 0 {
            continue;
        }
        with(map, |st| st.views.insert(a, v));
        props::set_raw(v, "_mapView", map);
        // Annotation views sit under the selected annotation's callout.
        let callout = with(map, |st| st.callout);
        if callout != 0 {
            objc::send(m, map, "insertSubview:belowSubview:", &[v, callout])?;
        } else {
            objc::send(m, map, "addSubview:", &[v])?;
        }
        place_view(m, map, a, v)?;
        added.push(v);
    }
    if !added.is_empty() {
        let views = foundation::collections::array(&added);
        tell(m, map, "mapView:didAddAnnotationViews:", &[views])?;
    }
    Ok(())
}

fn remove_annotation(m: &mut dyn Machine, map: Id, a: Id) -> Result<()> {
    // The user's location stays while the map shows it.
    if is_user_location(a) && props::get(map, "showsUserLocation") != 0 {
        return Ok(());
    }
    let (found, v) = with(map, |st| {
        let found = st.annotations.iter().position(|&x| x == a);
        if let Some(i) = found {
            st.annotations.remove(i);
        }
        (found.is_some(), st.views.remove(&a).unwrap_or(0))
    });
    if !found {
        return Ok(());
    }
    if with(map, |st| st.selected) == a {
        deselect(m, map, false)?;
    }
    if v != 0 {
        objc::send(m, v, "removeFromSuperview", &[])?;
        props::set_raw(v, "_mapView", 0);
        let id = foundation::string_value(props::get(v, "reuseIdentifier")).unwrap_or_default();
        if id.is_empty() {
            objc::release(m, v)?;
        } else {
            with(map, |st| st.reusable.entry(id).or_default().push(v));
        }
    }
    objc::release(m, a)
}

/// Puts an annotation's view at its coordinate.
fn place_view(m: &mut dyn Machine, map: Id, a: Id, v: Id) -> Result<()> {
    let c = coordinate_of(m, a)?;
    let p = point_in_view(map, geometry::point_for(c));
    let (ox, oy) = (
        props::get_f64(v, "_centerOffsetX"),
        props::get_f64(v, "_centerOffsetY"),
    );
    objc::send_f(m, v, "setCenter:", &[], &[p.x + ox, p.y + oy])?;
    Ok(())
}

fn place_annotation_views(m: &mut dyn Machine, map: Id) -> Result<()> {
    let views: Vec<(Id, Id)> = with(map, |st| {
        st.annotations
            .iter()
            .filter_map(|a| st.views.get(a).map(|&v| (*a, v)))
            .collect()
    });
    for (a, v) in views {
        place_view(m, map, a, v)?;
    }
    place_callout(m, map)
}

// ---- Selection and callouts ---------------------------------------------------

fn select(m: &mut dyn Machine, map: Id, a: Id, animated: bool) -> Result<()> {
    if with(map, |st| st.selected) == a {
        return Ok(());
    }
    deselect(m, map, animated)?;
    let v = with(map, |st| st.views.get(&a).copied().unwrap_or(0));
    with(map, |st| st.selected = a);
    if v == 0 {
        return Ok(());
    }
    props::set_raw(v, "isSelected", 1);
    if props::get(v, "canShowCallout") != 0 {
        if let Some(title) = string_of(m, a, "title")? {
            let subtitle = string_of(m, a, "subtitle")?;
            show_callout(m, map, v, &title, subtitle.as_deref())?;
        }
    }
    tell(m, map, "mapView:didSelectAnnotationView:", &[v])
}

fn deselect(m: &mut dyn Machine, map: Id, _animated: bool) -> Result<()> {
    let (a, callout) = with(map, |st| {
        (
            std::mem::take(&mut st.selected),
            std::mem::take(&mut st.callout),
        )
    });
    if callout != 0 {
        objc::send(m, callout, "removeFromSuperview", &[])?;
        objc::release(m, callout)?;
    }
    if a == 0 {
        return Ok(());
    }
    let v = with(map, |st| st.views.get(&a).copied().unwrap_or(0));
    if v != 0 {
        props::set_raw(v, "isSelected", 0);
        tell(m, map, "mapView:didDeselectAnnotationView:", &[v])?;
    }
    Ok(())
}

fn text_width(face: Face, size: f64, s: &str) -> f64 {
    crate::text::shape_line(face, size, s).width
}

fn show_callout(
    m: &mut dyn Machine,
    map: Id,
    v: Id,
    title: &str,
    subtitle: Option<&str>,
) -> Result<()> {
    let cls = objc::class_named("_MKCalloutView").expect("MapKit's classes");
    let c = objc::send(m, cls, "alloc", &[])?;
    let c = objc::send_f(m, c, "initWithFrame:", &[], &[0.0, 0.0, 10.0, 10.0])?;
    let mut width = text_width(Face::BOLD, 17.0, title);
    if let Some(s) = subtitle {
        width = width.max(text_width(Face::REGULAR, 12.0, s));
    }
    let mut left = 12.0;
    let mut right = 12.0;
    let accessories = [
        props::get(v, "leftCalloutAccessoryView"),
        props::get(v, "rightCalloutAccessoryView"),
    ];
    for (i, &acc) in accessories.iter().enumerate() {
        if acc == 0 {
            continue;
        }
        let f = view::view(acc, |d| d.frame);
        let (w, h) = if f.width > 0.0 {
            (f.width, f.height)
        } else {
            (24.0, 24.0)
        };
        let x = if i == 0 {
            left = 12.0 + w + 8.0;
            12.0
        } else {
            0.0
        };
        objc::send_f(
            m,
            acc,
            "setFrame:",
            &[],
            &[x, (CALLOUT_HEIGHT - h) / 2.0, w, h],
        )?;
        if i == 1 {
            right = w + 20.0;
        }
        objc::send(m, c, "addSubview:", &[acc])?;
        if objc::is_kind_of(acc, "UIControl") {
            let sel = objc::sel("_mapKitCalloutAccessoryTapped:");
            // UIControlEventTouchUpInside.
            objc::send(
                m,
                acc,
                "addTarget:action:forControlEvents:",
                &[map, sel, 1 << 6],
            )?;
        }
    }
    let total = (left + width.ceil() + right).max(80.0);
    if accessories[1] != 0 {
        let acc = accessories[1];
        let f = view::view(acc, |d| d.frame);
        objc::send_f(
            m,
            acc,
            "setFrame:",
            &[],
            &[total - f.width - 12.0, f.y, f.width, f.height],
        )?;
    }
    objc::send_f(
        m,
        c,
        "setFrame:",
        &[],
        &[0.0, 0.0, total, CALLOUT_HEIGHT + 10.0],
    )?;
    props::set_object(m, c, "_title", foundation::new_string(title))?;
    if let Some(s) = subtitle {
        props::set_object(m, c, "_subtitle", foundation::new_string(s))?;
    }
    props::set_raw(c, "_textX", left.to_bits());
    props::set_raw(c, "_annotationView", v);
    objc::send(m, map, "addSubview:", &[c])?;
    with(map, |st| st.callout = c);
    place_callout(m, map)
}

/// Puts the callout above its annotation's view.
fn place_callout(m: &mut dyn Machine, map: Id) -> Result<()> {
    let c = with(map, |st| st.callout);
    if c == 0 {
        return Ok(());
    }
    let v = props::get(c, "_annotationView");
    let vf = view::view(v, |d| d.frame);
    let cf = view::view(c, |d| d.frame);
    let off = (
        props::get_f64(v, "_calloutOffsetX"),
        props::get_f64(v, "_calloutOffsetY"),
    );
    // A pin's callout points at its head.
    let x = vf.x + vf.width / 2.0 + off.0 - cf.width / 2.0;
    let y = vf.y + off.1 - cf.height + 2.0;
    objc::send_f(m, c, "setFrame:", &[], &[x, y, cf.width, cf.height])?;
    Ok(())
}

// ---- Drawing ------------------------------------------------------------------

/// Tiles across the map for the zoom it shows, at least 256 points each.
fn tile_zoom(s: f64) -> u8 {
    let z = (WORLD / (s * 256.0)).log2().floor();
    z.clamp(0.0, 22.0) as u8
}

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::rgba(r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0, 1.0)
}

/// The layers a map type draws, bottom first, and whether its names are
/// over imagery.
fn layers_for(map_type: u64) -> (&'static [tiles::Layer], bool) {
    use tiles::Layer::*;
    match map_type {
        // Satellite, and its flyover.
        1 | 3 => (&[Imagery], true),
        // Hybrid, and its flyover.
        2 | 4 => (&[Imagery, Roads], true),
        // Standard and muted standard.
        _ => (&[Map], false),
    }
}

/// Draws the map's tiles, overlays and place names.
pub(crate) fn map_ops(map: Id, rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let clip = Some(match clip {
        Some(c) => c.intersection(&rect).unwrap_or_default(),
        None => rect,
    });
    let (layers, over_imagery) = layers_for(props::get(map, "mapType"));
    let (lr, lg, lb) = style::LAND;
    let ground = if over_imagery {
        rgb(0x0B, 0x1E, 0x3A)
    } else {
        rgb(lr, lg, lb)
    };
    ops.push(DrawOp::Fill {
        rect,
        color: ground.with_alpha_scaled(alpha),
        clip,
    });
    let size = (rect.width, rect.height);
    if size.0 <= 0.0 || size.1 <= 0.0 {
        return;
    }
    let mut labels: Vec<(style::Label, Point)> = Vec::new();
    for &layer in layers {
        tile_ops(map, layer, rect, alpha, clip, ops, &mut labels);
    }
    overlay::ops(map, overlay::LEVELS.0, rect, alpha, clip, ops);
    // The attribution, then the names around it.
    let mut placed = Vec::new();
    let mut after = Vec::new();
    let mut lines: Vec<&str> = Vec::new();
    if over_imagery {
        lines.extend(
            tiles::imagery_attribution()
                .into_iter()
                .flat_map(|t| t.split('\n')),
        );
    }
    if layers.iter().any(|&l| l != tiles::Layer::Imagery) {
        lines.extend(tiles::attribution());
    }
    let size = 9.0;
    let mut y = rect.y + rect.height - 6.0;
    for text in lines.into_iter().rev() {
        let line = crate::text::shape_line(Face::REGULAR, size, text);
        let x = rect.x + 6.0;
        let backing = Rect::new(x - 3.0, y - size - 2.0, line.width + 6.0, size + 4.0);
        placed.push(backing);
        after.push(DrawOp::Fill {
            rect: backing,
            color: Color::rgba(1.0, 1.0, 1.0, 0.7 * alpha),
            clip,
        });
        after.extend(line.ops(size, Color::rgba(0.3, 0.3, 0.3, alpha), x, y, clip));
        y -= size + 4.0;
    }
    label_ops(labels, placed, rect, alpha, clip, over_imagery, ops);
    overlay::ops(map, overlay::LEVELS.1, rect, alpha, clip, ops);
    ops.extend(after);
}

/// Draws one layer's tiles, and adds the names on them to `labels`.
fn tile_ops(
    map: Id,
    layer: tiles::Layer,
    rect: Rect,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
    labels: &mut Vec<(style::Label, Point)>,
) {
    let size = (rect.width, rect.height);
    let (center, s) = with(map, |st| (st.center, scale_of(st, size)));
    let z = tile_zoom(s);
    let n = 1u64 << z;
    let tile_pts = WORLD / n as f64 / s;
    let device = crate::env::scale();
    let px = ((tile_pts * device).ceil() as u32)
        .next_power_of_two()
        .clamp(256, 1024);
    let left = center.x - size.0 / 2.0 * s;
    let top = center.y - size.1 / 2.0 * s;
    let tile_map = WORLD / n as f64;
    let x0 = (left / tile_map).floor() as i64;
    let x1 = ((left + size.0 * s) / tile_map).floor() as i64;
    let y0 = ((top / tile_map).floor() as i64).max(0);
    let y1 = (((top + size.1 * s) / tile_map).floor() as i64).min(n as i64 - 1);
    for ty in y0..=y1 {
        for tx in x0..=x1 {
            let key = tiles::TileKey {
                z,
                x: tx.rem_euclid(n as i64) as u32,
                y: ty as u32,
            };
            let at = Rect::new(
                rect.x + (tx as f64 * tile_map - left) / s,
                rect.y + (ty as f64 * tile_map - top) / s,
                tile_pts,
                tile_pts,
            );
            let tile_clip = clip.and_then(|c| c.intersection(&at));
            if tile_clip.is_none() {
                continue;
            }
            match tiles::tile(layer, key, px) {
                Some(d) => {
                    ops.push(DrawOp::Image {
                        rect: at,
                        bitmap: d.bitmap.clone(),
                        alpha,
                        clip: tile_clip,
                    });
                    for l in d.labels.iter() {
                        let p = Point {
                            x: at.x + l.x * at.width,
                            y: at.y + l.y * at.height,
                        };
                        labels.push((l.clone(), p));
                    }
                }
                None => {
                    // An ancestor's part, larger and blurrier, until this
                    // one is ready.
                    if let Some((a, d)) = tiles::drawn_ancestor(layer, key) {
                        let k = z - a.z;
                        let span = tile_pts * (1u64 << k) as f64;
                        let ax = at.x - (key.x - (a.x << k)) as f64 * tile_pts;
                        let ay = at.y - (key.y - (a.y << k)) as f64 * tile_pts;
                        ops.push(DrawOp::Image {
                            rect: Rect::new(ax, ay, span, span),
                            bitmap: d.bitmap.clone(),
                            alpha,
                            clip: tile_clip,
                        });
                    }
                }
            }
        }
    }
}

/// Places names, most important first, leaving out any that would
/// overlap one already placed.
fn label_ops(
    mut labels: Vec<(style::Label, Point)>,
    mut placed: Vec<Rect>,
    rect: Rect,
    alpha: f64,
    clip: Option<Rect>,
    over_imagery: bool,
    ops: &mut Vec<DrawOp>,
) {
    labels.sort_by_key(|l| (l.0.kind, l.0.rank));
    let mut seen = std::collections::HashSet::new();
    for (l, p) in labels {
        use style::LabelKind::*;
        // A place near a tile edge may be in two tiles' data.
        if !seen.insert((l.text.clone(), (p.x / 8.0) as i64, (p.y / 8.0) as i64)) {
            continue;
        }
        let (face, size, mut colour, upper) = match l.kind {
            Country => (Face::BOLD, 12.0, rgb(0x5E, 0x56, 0x6A), true),
            State => (Face::REGULAR, 10.0, rgb(0x8A, 0x83, 0x94), true),
            City => (Face::BOLD, 12.0, rgb(0x33, 0x33, 0x33), false),
            Town => (Face::REGULAR, 11.0, rgb(0x44, 0x44, 0x44), false),
            Village | Suburb => (Face::REGULAR, 10.0, rgb(0x55, 0x55, 0x55), false),
            Ocean | Sea | Lake => (Face::REGULAR, 11.0, rgb(0x4A, 0x7F, 0xB5), false),
        };
        if over_imagery {
            colour = Color::rgba(1.0, 1.0, 1.0, 1.0);
        }
        let text = if upper {
            l.text.to_uppercase()
        } else {
            l.text.clone()
        };
        let line = crate::text::shape_line(face, size, &text);
        let w = line.width;
        let city = matches!(l.kind, City | Town | Village);
        // Towns have a dot, with the name beside it.
        let (tx, baseline) = if city {
            (p.x + 5.0, p.y + size * 0.35)
        } else {
            (p.x - w / 2.0, p.y + size * 0.35)
        };
        let bbox = Rect::new(tx - 2.0, baseline - size - 1.0, w + 4.0, size + 4.0);
        if bbox.x < rect.x
            || bbox.y < rect.y
            || bbox.max_x() > rect.max_x()
            || bbox.max_y() > rect.max_y()
        {
            continue;
        }
        if placed.iter().any(|r| r.intersection(&bbox).is_some()) {
            continue;
        }
        placed.push(bbox);
        if city {
            let r = 2.5;
            ops.push(DrawOp::Path {
                path: crate::graphics::rounded_rect(
                    Rect::new(p.x - r, p.y - r, 2.0 * r, 2.0 * r),
                    [r; 4],
                ),
                color: Color::rgba(0.35, 0.35, 0.35, alpha),
                stroke: None,
                clip,
            });
        }
        // A halo keeps names readable over roads and borders: white on the
        // map, dark over imagery.
        let halo = if over_imagery {
            Color::rgba(0.0, 0.0, 0.0, 0.6 * alpha)
        } else {
            Color::rgba(1.0, 1.0, 1.0, 0.85 * alpha)
        };
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            ops.extend(line.ops(size, halo, tx + dx, baseline + dy, clip));
        }
        ops.extend(line.ops(size, colour.with_alpha_scaled(alpha), tx, baseline, clip));
    }
}

fn circle(cx: f64, cy: f64, r: f64) -> Vec<PathEl> {
    crate::graphics::rounded_rect(Rect::new(cx - r, cy - r, 2.0 * r, 2.0 * r), [r; 4])
}

/// A pin: a coloured head on a needle whose point is at the bottom
/// middle of the view.
fn pin_ops(v: Id, rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let tint = crate::uikit::style::color_value(props::get(v, "pinTintColor"));
    let colour = tint.unwrap_or_else(|| match props::get(v, "pinColor") {
        1 => rgb(0x3D, 0xB8, 0x4E),
        2 => rgb(0x9B, 0x59, 0xD6),
        _ => rgb(0xE5, 0x3B, 0x3B),
    });
    let cx = rect.x + rect.width / 2.0;
    let head = rect.y + 10.0;
    ops.push(DrawOp::Shadow {
        path: vec![
            PathEl::MoveTo(Point {
                x: cx - 4.0,
                y: rect.max_y(),
            }),
            PathEl::LineTo(Point {
                x: cx + 6.0,
                y: rect.max_y() - 3.0,
            }),
            PathEl::LineTo(Point {
                x: cx + 8.0,
                y: rect.max_y() - 1.0,
            }),
            PathEl::Close,
        ],
        color: Color::rgba(0.0, 0.0, 0.0, 0.25 * alpha),
        blur: 2.0,
        clip,
    });
    ops.push(DrawOp::Path {
        path: vec![
            PathEl::MoveTo(Point { x: cx, y: head }),
            PathEl::LineTo(Point {
                x: cx,
                y: rect.max_y(),
            }),
        ],
        color: Color::rgba(0.55, 0.55, 0.55, alpha),
        stroke: Some(crate::graphics::Stroke::solid(2.0)),
        clip,
    });
    ops.push(DrawOp::Path {
        path: circle(cx, head, 8.5),
        color: colour.with_alpha_scaled(alpha),
        stroke: None,
        clip,
    });
    ops.push(DrawOp::Path {
        path: circle(cx, head, 8.5),
        color: Color::rgba(0.0, 0.0, 0.0, 0.25 * alpha),
        stroke: Some(crate::graphics::Stroke::solid(0.75)),
        clip,
    });
    ops.push(DrawOp::Path {
        path: circle(cx - 3.0, head - 3.0, 3.0),
        color: Color::rgba(1.0, 1.0, 1.0, 0.55 * alpha),
        stroke: None,
        clip,
    });
}

/// The user's location: a blue dot in a white ring.
fn dot_ops(rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let (cx, cy) = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    ops.push(DrawOp::Shadow {
        path: circle(cx, cy + 0.5, DOT / 2.0),
        color: Color::rgba(0.0, 0.0, 0.0, 0.3 * alpha),
        blur: 2.0,
        clip,
    });
    ops.push(DrawOp::Path {
        path: circle(cx, cy, DOT / 2.0),
        color: Color::rgba(1.0, 1.0, 1.0, alpha),
        stroke: None,
        clip,
    });
    ops.push(DrawOp::Path {
        path: circle(cx, cy, DOT / 2.0 - 3.0),
        color: rgb(0x00, 0x7A, 0xFF).with_alpha_scaled(alpha),
        stroke: None,
        clip,
    });
}

/// A callout: a white bubble with the title and subtitle, and a point at
/// the bottom toward the annotation.
fn callout_ops(c: Id, rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let body = Rect::new(rect.x, rect.y, rect.width, CALLOUT_HEIGHT);
    let cx = rect.x + rect.width / 2.0;
    let mut path = crate::graphics::rounded_rect(body, [10.0; 4]);
    path.extend([
        PathEl::MoveTo(Point {
            x: cx - 9.0,
            y: body.max_y() - 0.5,
        }),
        PathEl::LineTo(Point {
            x: cx,
            y: rect.max_y(),
        }),
        PathEl::LineTo(Point {
            x: cx + 9.0,
            y: body.max_y() - 0.5,
        }),
        PathEl::Close,
    ]);
    ops.push(DrawOp::Shadow {
        path: path.clone(),
        color: Color::rgba(0.0, 0.0, 0.0, 0.2 * alpha),
        blur: 6.0,
        clip,
    });
    ops.push(DrawOp::Path {
        path,
        color: Color::rgba(1.0, 1.0, 1.0, alpha),
        stroke: None,
        clip,
    });
    let x = rect.x + f64::from_bits(props::get(c, "_textX"));
    let title = foundation::string_value(props::get(c, "_title")).unwrap_or_default();
    let subtitle = foundation::string_value(props::get(c, "_subtitle"));
    let black = Color::rgba(0.0, 0.0, 0.0, alpha);
    let grey = Color::rgba(0.42, 0.42, 0.45, alpha);
    let title_line = crate::text::shape_line(Face::BOLD, 17.0, &title);
    match subtitle {
        Some(s) => {
            ops.extend(title_line.ops(17.0, black, x, rect.y + 21.0, clip));
            let sub = crate::text::shape_line(Face::REGULAR, 12.0, &s);
            ops.extend(sub.ops(12.0, grey, x, rect.y + 37.0, clip));
        }
        None => ops.extend(title_line.ops(17.0, black, x, rect.y + 29.0, clip)),
    }
}

/// What a MapKit view draws before its subviews, if it's one.
pub(crate) fn ops(obj: Id, rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    if objc::is_kind_of(obj, "MKMapView") {
        map_ops(obj, rect, alpha, clip, ops);
    } else if objc::is_kind_of(obj, "_MKUserLocationView") {
        dot_ops(rect, alpha, clip, ops);
    } else if objc::is_kind_of(obj, "_MKCalloutView") {
        callout_ops(obj, rect, alpha, clip, ops);
    } else if objc::is_kind_of(obj, "MKAnnotationView") {
        let image = props::get(obj, "image");
        if image != 0 {
            let s = crate::uikit::image::image_size(image);
            let r = Rect::new(
                rect.x + (rect.width - s.width) / 2.0,
                rect.y + (rect.height - s.height) / 2.0,
                s.width,
                s.height,
            );
            ops.extend(
                crate::uikit::image::image_ops(image, r)
                    .into_iter()
                    .map(|op| {
                        op.placed(
                            &crate::graphics::Placement::translate(0.0, 0.0),
                            alpha,
                            clip,
                        )
                    }),
            );
        } else if objc::is_kind_of(obj, "MKPinAnnotationView") {
            pin_ops(obj, rect, alpha, clip, ops);
        }
    }
}

// ---- Touches --------------------------------------------------------------------

fn touch_point(m: &mut dyn Machine, touches: Id, view: Id) -> Result<Option<Point>> {
    let touch = objc::send(m, touches, "anyObject", &[])?;
    if touch == 0 {
        return Ok(None);
    }
    objc::send(m, touch, "locationInView:", &[view])?;
    Ok(Some(Point {
        x: m.d(0),
        y: m.d(1),
    }))
}

/// Each touch in `touches`, and where it is in `view`.
fn touch_points(m: &mut dyn Machine, touches: Id, view: Id) -> Result<Vec<(Id, Point)>> {
    let mut out = Vec::new();
    for t in foundation::collections::items(touches) {
        objc::send(m, t, "locationInView:", &[view])?;
        out.push((
            t,
            Point {
                x: m.d(0),
                y: m.d(1),
            },
        ));
    }
    Ok(out)
}

fn midpoint(a: Point, b: Point) -> Point {
    Point {
        x: (a.x + b.x) / 2.0,
        y: (a.y + b.y) / 2.0,
    }
}

fn distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// Starts a pinch when two fingers are down, or a pan with one, from
/// where the fingers are now.
fn restart_gesture(map: Id) {
    let size = bounds_size(map);
    with(map, |st| {
        st.pinch = None;
        st.drag = None;
        match st.fingers[..] {
            [(_, a), (_, b), ..] => {
                let s = scale_of(st, size);
                let mid = midpoint(a, b);
                let anchor = MapPoint {
                    x: st.center.x + (mid.x - size.0 / 2.0) * s,
                    y: st.center.y + (mid.y - size.1 / 2.0) * s,
                };
                st.pinch = Some((distance(a, b).max(1.0), s, anchor));
            }
            [(_, p)] => st.drag = Some((p, st.center)),
            [] => {}
        }
    });
}

fn map_touches_began(m: &mut dyn Machine) -> Result<()> {
    let (map, touches) = (m.x(0), m.x(2));
    let new = touch_points(m, touches, map)?;
    if new.is_empty() {
        return Ok(());
    }
    let first = with(map, |st| {
        let first = st.fingers.is_empty();
        if first {
            st.dragged = false;
        }
        for (t, p) in new {
            st.fingers.retain(|f| f.0 != t);
            st.fingers.push((t, p));
        }
        first
    });
    // A second finger turns a pan into a pinch.
    if !first && with(map, |st| st.dragged) {
        tell(m, map, "mapView:regionDidChangeAnimated:", &[0])?;
        with(map, |st| st.dragged = false);
    }
    restart_gesture(map);
    Ok(())
}

fn map_touches_moved(m: &mut dyn Machine) -> Result<()> {
    let (map, touches) = (m.x(0), m.x(2));
    let moved = touch_points(m, touches, map)?;
    with(map, |st| {
        for (t, p) in moved {
            if let Some(f) = st.fingers.iter_mut().find(|f| f.0 == t) {
                f.1 = p;
            }
        }
    });
    if let Some((d0, s0, anchor)) = with(map, |st| st.pinch) {
        if props::get(map, "zoomEnabled") == 0 {
            return Ok(());
        }
        let (a, b) = with(map, |st| (st.fingers[0].1, st.fingers[1].1));
        let first = !with(map, |st| st.dragged);
        if first && (distance(a, b) - d0).abs() < 4.0 {
            return Ok(());
        }
        if first {
            tell(m, map, "mapView:regionWillChangeAnimated:", &[0])?;
        }
        let size = bounds_size(map);
        let s = (s0 * d0 / distance(a, b).max(1.0))
            .clamp(MIN_MAP_POINTS_PER_POINT, WORLD / size.0.max(1.0));
        let mid = midpoint(a, b);
        with(map, |st| {
            st.dragged = true;
            st.fit = (size.0 * s, size.1 * s);
            // The map point that was between the fingers stays there.
            st.center = MapPoint {
                x: anchor.x - (mid.x - size.0 / 2.0) * s,
                y: anchor.y - (mid.y - size.1 / 2.0) * s,
            };
            clamp_center(st, size);
        });
        return place_annotation_views(m, map);
    }
    if props::get(map, "scrollEnabled") == 0 {
        return Ok(());
    }
    let Some((start, center)) = with(map, |st| st.drag) else {
        return Ok(());
    };
    let Some(p) = with(map, |st| st.fingers.first().map(|f| f.1)) else {
        return Ok(());
    };
    let first = !with(map, |st| st.dragged);
    let (dx, dy) = (p.x - start.x, p.y - start.y);
    if first && dx.hypot(dy) < 4.0 {
        return Ok(());
    }
    if first {
        tell(m, map, "mapView:regionWillChangeAnimated:", &[0])?;
    }
    let s = scale(map);
    let size = bounds_size(map);
    with(map, |st| {
        st.dragged = true;
        st.center = MapPoint {
            x: center.x - dx * s,
            y: center.y - dy * s,
        };
        clamp_center(st, size);
    });
    place_annotation_views(m, map)
}

/// Takes `touches` off the map. Whether a gesture had moved the map,
/// and whether any finger is still down.
fn lift(m: &mut dyn Machine, map: Id, touches: Id) -> Result<(bool, bool, bool)> {
    let lifted = touch_points(m, touches, map)?;
    let (was_pinch, moved, left) = with(map, |st| {
        let was_pinch = st.pinch.is_some();
        st.fingers.retain(|f| !lifted.iter().any(|l| l.0 == f.0));
        (was_pinch, st.dragged, !st.fingers.is_empty())
    });
    Ok((was_pinch, moved, left))
}

fn map_touches_ended(m: &mut dyn Machine) -> Result<()> {
    let (map, touches) = (m.x(0), m.x(2));
    let p = touch_point(m, touches, map)?;
    let (was_pinch, moved, left) = lift(m, map, touches)?;
    if left {
        // The fingers left go on panning, or pinching, from here.
        if moved {
            tell(m, map, "mapView:regionDidChangeAnimated:", &[0])?;
            with(map, |st| st.dragged = false);
        }
        with(map, |st| st.last_tap = 0.0);
        restart_gesture(map);
        if was_pinch {
            // Lifting one finger of a pinch is never a tap.
            with(map, |st| st.dragged = true);
        }
        return Ok(());
    }
    with(map, |st| {
        st.drag = None;
        st.pinch = None;
    });
    if moved {
        with(map, |st| st.dragged = false);
        return tell(m, map, "mapView:regionDidChangeAnimated:", &[0]);
    }
    if was_pinch {
        return Ok(());
    }
    // A tap on the map deselects; a second tap soon after zooms in.
    deselect(m, map, true)?;
    let now = crate::host::platform::since_epoch().as_secs_f64();
    let double = now - with(map, |st| st.last_tap) < 0.35;
    with(map, |st| st.last_tap = if double { 0.0 } else { now });
    if double && props::get(map, "zoomEnabled") != 0 {
        if let Some(p) = p {
            zoom(m, map, 2.0, p, true)?;
        }
    }
    Ok(())
}

fn map_touches_cancelled(m: &mut dyn Machine) -> Result<()> {
    let (map, touches) = (m.x(0), m.x(2));
    let (_, moved, left) = lift(m, map, touches)?;
    if moved {
        tell(m, map, "mapView:regionDidChangeAnimated:", &[0])?;
        with(map, |st| st.dragged = false);
    }
    if left {
        restart_gesture(map);
    } else {
        with(map, |st| {
            st.drag = None;
            st.pinch = None;
        });
    }
    Ok(())
}

/// A tap on an annotation's view selects its annotation.
fn annotation_touches_ended(m: &mut dyn Machine) -> Result<()> {
    let v = m.x(0);
    let map = props::get(v, "_mapView");
    let a = props::get(v, "annotation");
    if map == 0 || a == 0 || props::get(v, "isEnabled") == 0 {
        return Ok(());
    }
    select(m, map, a, true)
}

// ---- Classes --------------------------------------------------------------------

fn coord_props(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let c = Coordinate {
        latitude: props::get_f64(obj, "_latitude"),
        longitude: props::get_f64(obj, "_longitude"),
    };
    geometry::ret_coord(m, c)
}

fn set_coord_props(obj: Id, c: Coordinate) {
    props::set_raw(obj, "_latitude", c.latitude.to_bits());
    props::set_raw(obj, "_longitude", c.longitude.to_bits());
}

fn setup_annotations() {
    use objc::{add_method as im, define_class};
    let nsobject = objc::class_named("NSObject").expect("NSObject");
    let shape = define_class("MKShape", Some(nsobject), true);
    props::copies(shape, &["title", "subtitle"]);
    let point = define_class("MKPointAnnotation", Some(shape), true);
    props::doubles(point, &[("_latitude", 0.0), ("_longitude", 0.0)]);
    im(point, "coordinate", |m| {
        let obj = m.x(0);
        coord_props(m, obj)
    });
    im(point, "setCoordinate:", |m| {
        set_coord_props(m.x(0), geometry::coord_arg(m, 0));
        Ok(())
    });
    im(point, "initWithCoordinate:", |m| {
        let obj = m.x(0);
        set_coord_props(obj, geometry::coord_arg(m, 0));
        ret(m, obj)
    });
    im(point, "initWithCoordinate:title:subtitle:", |m| {
        let (obj, title, subtitle) = (m.x(0), m.x(2), m.x(3));
        set_coord_props(obj, geometry::coord_arg(m, 0));
        objc::send(m, obj, "setTitle:", &[title])?;
        objc::send(m, obj, "setSubtitle:", &[subtitle])?;
        ret(m, obj)
    });

    // The user's location: its coordinate is Core Location's.
    let user = define_class("MKUserLocation", Some(nsobject), true);
    props::copies(user, &["title", "subtitle"]);
    props::objects(user, &["location", "heading"]);
    props::scalars(user, &[("isUpdating", 0)]);
    im(user, "coordinate", |m| {
        let loc = props::get(m.x(0), "location");
        let c = crate::corelocation::coordinate(loc).unwrap_or(Coordinate {
            latitude: -180.0,
            longitude: -180.0,
        });
        geometry::ret_coord(m, c)
    });
    im(user, "init", |m| {
        let obj = m.x(0);
        objc::send(
            m,
            obj,
            "setTitle:",
            &[foundation::new_string("My Location")],
        )?;
        ret(m, obj)
    });
}

fn setup_annotation_views() {
    use objc::{add_method as im, define_class};
    let uiview = crate::uikit::view::view_class();
    let av = define_class("MKAnnotationView", Some(uiview), true);
    props::objects(
        av,
        &[
            "annotation",
            "image",
            "leftCalloutAccessoryView",
            "rightCalloutAccessoryView",
        ],
    );
    props::copies(av, &["reuseIdentifier"]);
    props::scalars(
        av,
        &[
            ("isEnabled", 1),
            ("isHighlighted", 0),
            ("isSelected", 0),
            ("canShowCallout", 0),
            ("isDraggable", 0),
            ("dragState", 0),
            ("_mapView", 0),
        ],
    );
    props::doubles(
        av,
        &[
            ("_centerOffsetX", 0.0),
            ("_centerOffsetY", 0.0),
            ("_calloutOffsetX", 0.0),
            ("_calloutOffsetY", 0.0),
        ],
    );
    for (sel, f) in [
        (
            "initWithAnnotation:reuseIdentifier:",
            (|m: &mut dyn Machine| {
                let (obj, a, id) = (m.x(0), m.x(2), m.x(3));
                let obj = objc::send_super(
                    m,
                    obj,
                    crate::uikit::view::view_class(),
                    "initWithFrame:",
                    &[],
                    &[0.0, 0.0, 0.0, 0.0],
                )?;
                if obj == 0 {
                    return ret(m, 0);
                }
                props::set_object(m, obj, "annotation", a)?;
                if id != 0 {
                    let copy = objc::send(m, id, "copy", &[])?;
                    props::set_object(m, obj, "reuseIdentifier", copy)?;
                    objc::release(m, copy)?;
                }
                objc::send(m, obj, "setBackgroundColor:", &[0])?;
                if objc::is_kind_of(obj, "MKPinAnnotationView") {
                    objc::send_f(m, obj, "setFrame:", &[], &[0.0, 0.0, PIN.0, PIN.1])?;
                    props::set_raw(obj, "_centerOffsetY", (-PIN.1 / 2.0).to_bits());
                    props::set_raw(obj, "_calloutOffsetY", (-3.0f64).to_bits());
                } else if objc::is_kind_of(obj, "_MKUserLocationView") {
                    objc::send_f(m, obj, "setFrame:", &[], &[0.0, 0.0, DOT, DOT])?;
                }
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithFrame:", |m| {
            let obj = m.x(0);
            let frame = [m.d(0), m.d(1), m.d(2), m.d(3)];
            let obj = objc::send_super(
                m,
                obj,
                crate::uikit::view::view_class(),
                "initWithFrame:",
                &[],
                &frame,
            )?;
            ret(m, obj)
        }),
        ("prepareForReuse", |_| Ok(())),
        ("setImage:", |m| {
            let (obj, img) = (m.x(0), m.x(2));
            props::set_object(m, obj, "image", img)?;
            if img != 0 {
                let s = crate::uikit::image::image_size(img);
                let c = view::view(obj, |d| {
                    (
                        d.frame.x + d.frame.width / 2.0,
                        d.frame.y + d.frame.height / 2.0,
                    )
                });
                objc::send_f(
                    m,
                    obj,
                    "setFrame:",
                    &[],
                    &[c.0 - s.width / 2.0, c.1 - s.height / 2.0, s.width, s.height],
                )?;
            }
            Ok(())
        }),
        ("centerOffset", |m| {
            let v = m.x(0);
            ret_point(
                m,
                Point {
                    x: props::get_f64(v, "_centerOffsetX"),
                    y: props::get_f64(v, "_centerOffsetY"),
                },
            )
        }),
        ("setCenterOffset:", |m| {
            let (v, p) = (m.x(0), point_arg(m, 0));
            props::set_raw(v, "_centerOffsetX", p.x.to_bits());
            props::set_raw(v, "_centerOffsetY", p.y.to_bits());
            Ok(())
        }),
        ("calloutOffset", |m| {
            let v = m.x(0);
            ret_point(
                m,
                Point {
                    x: props::get_f64(v, "_calloutOffsetX"),
                    y: props::get_f64(v, "_calloutOffsetY"),
                },
            )
        }),
        ("setCalloutOffset:", |m| {
            let (v, p) = (m.x(0), point_arg(m, 0));
            props::set_raw(v, "_calloutOffsetX", p.x.to_bits());
            props::set_raw(v, "_calloutOffsetY", p.y.to_bits());
            Ok(())
        }),
        ("isEnabled", |m| {
            let v = props::get(m.x(0), "isEnabled");
            ret(m, v)
        }),
        ("setEnabled:", |m| {
            props::set_raw(m.x(0), "isEnabled", bool_arg(m, 2) as u64);
            Ok(())
        }),
        ("setHighlighted:", |m| {
            props::set_raw(m.x(0), "isHighlighted", bool_arg(m, 2) as u64);
            Ok(())
        }),
        ("setSelected:", |m| {
            let on = bool_arg(m, 2);
            set_selected(m, on)
        }),
        ("setSelected:animated:", |m| {
            let on = bool_arg(m, 2);
            set_selected(m, on)
        }),
        ("setDraggable:", |m| {
            props::set_raw(m.x(0), "isDraggable", bool_arg(m, 2) as u64);
            Ok(())
        }),
        ("setDragState:animated:", |m| {
            props::set_raw(m.x(0), "dragState", m.x(2));
            Ok(())
        }),
        ("touchesBegan:withEvent:", |_| Ok(())),
        ("touchesMoved:withEvent:", |_| Ok(())),
        ("touchesEnded:withEvent:", annotation_touches_ended),
        ("touchesCancelled:withEvent:", |_| Ok(())),
    ] {
        im(av, sel, f);
    }
    fn set_selected(m: &mut dyn Machine, on: bool) -> Result<()> {
        let v = m.x(0);
        let (map, a) = (props::get(v, "_mapView"), props::get(v, "annotation"));
        if map != 0 && a != 0 {
            if on {
                select(m, map, a, false)
            } else if with(map, |st| st.selected) == a {
                deselect(m, map, false)
            } else {
                Ok(())
            }
        } else {
            props::set_raw(v, "isSelected", on as u64);
            Ok(())
        }
    }

    let pin = define_class("MKPinAnnotationView", Some(av), true);
    props::objects(pin, &["pinTintColor"]);
    props::scalars(pin, &[("pinColor", 0), ("animatesDrop", 0)]);
    for (sel, which) in [
        ("redPinColor", 0u8),
        ("greenPinColor", 1),
        ("purplePinColor", 2),
    ] {
        let f: HostFn = match which {
            0 => |m| pin_colour(m, (0xE5, 0x3B, 0x3B)),
            1 => |m| pin_colour(m, (0x3D, 0xB8, 0x4E)),
            _ => |m| pin_colour(m, (0x9B, 0x59, 0xD6)),
        };
        objc::add_class_method(pin, sel, f);
    }
    fn pin_colour(m: &mut dyn Machine, (r, g, b): (u8, u8, u8)) -> Result<()> {
        let cls = objc::class_named("UIColor").expect("UIColor");
        let c = objc::send_f(
            m,
            cls,
            "colorWithRed:green:blue:alpha:",
            &[],
            &[r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0, 1.0],
        )?;
        ret(m, c)
    }

    define_class("_MKUserLocationView", Some(av), true);
    let callout = define_class("_MKCalloutView", Some(uiview), true);
    props::objects(callout, &["_title", "_subtitle"]);
    props::scalars(callout, &[("_textX", 0), ("_annotationView", 0)]);
}

fn annotations_arg(list: Id) -> Vec<Id> {
    foundation::collections::items(list)
}

/// Shows or hides the user's location, as `showsUserLocation` says and
/// Core Location allows.
fn update_user_location(m: &mut dyn Machine, map: Id) -> Result<()> {
    let shows = props::get(map, "showsUserLocation") != 0;
    let mut user = with(map, |st| st.user_location);
    if user == 0 {
        let cls = objc::class_named("MKUserLocation").expect("MKUserLocation");
        user = objc::send(m, cls, "alloc", &[])?;
        user = objc::send(m, user, "init", &[])?;
        with(map, |st| st.user_location = user);
    }
    let present = with(map, |st| st.annotations.contains(&user));
    let location = if shows {
        crate::corelocation::current_location(m)?
    } else {
        0
    };
    if shows && location != 0 {
        props::set_object(m, user, "location", location)?;
        props::set_raw(user, "isUpdating", 1);
        if !present {
            tell(m, map, "mapViewWillStartLocatingUser:", &[])?;
            add_annotations(m, map, &[user])?;
            tell(m, map, "mapView:didUpdateUserLocation:", &[user])?;
        }
    } else if present {
        props::set_raw(user, "isUpdating", 0);
        // Hiding it is the one way the user's location leaves the map.
        props::set_raw(map, "showsUserLocation", 0);
        remove_annotation(m, map, user)?;
        props::set_raw(map, "showsUserLocation", shows as u64);
        tell(m, map, "mapViewDidStopLocatingUser:", &[])?;
    }
    Ok(())
}

fn setup_map_view() {
    use objc::{add_method as im, define_class};
    let uiview = crate::uikit::view::view_class();
    let cls = define_class("MKMapView", Some(uiview), true);
    props::objects(cls, &[]);
    props::scalars(
        cls,
        &[
            ("delegate", 0),
            ("mapType", 0),
            ("zoomEnabled", 1),
            ("scrollEnabled", 1),
            ("rotateEnabled", 1),
            ("pitchEnabled", 1),
            ("showsUserLocation", 0),
            ("userTrackingMode", 0),
            ("showsCompass", 1),
            ("showsScale", 0),
            ("showsBuildings", 1),
            ("showsTraffic", 0),
            ("showsPointsOfInterest", 1),
        ],
    );
    fn init_map(m: &mut dyn Machine, obj: Id) -> Result<()> {
        // Maps clip their tiles and annotations to their bounds.
        objc::send(m, obj, "setClipsToBounds:", &[1])?;
        with(obj, |_| ());
        Ok(())
    }
    for (sel, f) in [
        (
            "initWithFrame:",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                let frame = [m.d(0), m.d(1), m.d(2), m.d(3)];
                let obj = objc::send_super(
                    m,
                    obj,
                    crate::uikit::view::view_class(),
                    "initWithFrame:",
                    &[],
                    &frame,
                )?;
                if obj != 0 {
                    init_map(m, obj)?;
                }
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithCoder:", |m| {
            let (obj, coder) = (m.x(0), m.x(2));
            let obj = objc::send_super(
                m,
                obj,
                crate::uikit::view::view_class(),
                "initWithCoder:",
                &[coder],
                &[],
            )?;
            if obj == 0 {
                return ret(m, 0);
            }
            init_map(m, obj)?;
            for (key, prop) in [
                ("MKMapType", "mapType"),
                ("MKZoomEnabled", "zoomEnabled"),
                ("MKScrollEnabled", "scrollEnabled"),
                ("MKRotateEnabled", "rotateEnabled"),
                ("MKPitchEnabled", "pitchEnabled"),
                ("MKShowsUserLocation", "showsUserLocation"),
            ] {
                if let Some(v) = crate::uikit::nib::coded_number(coder, key) {
                    props::set_raw(obj, prop, v as u64);
                }
            }
            ret(m, obj)
        }),
        ("dealloc", |m| {
            let map = m.x(0);
            let st = MAPS.with(|maps| maps.lock().unwrap().remove(&map));
            if let Some(st) = st {
                for v in st.views.values().chain(st.reusable.values().flatten()) {
                    props::set_raw(*v, "_mapView", 0);
                    objc::release(m, *v)?;
                }
                for a in st.annotations {
                    objc::release(m, a)?;
                }
                objc::release(m, st.callout)?;
                objc::release(m, st.user_location)?;
            }
            overlay::forget(m, map)?;
            objc::send_super(
                m,
                map,
                crate::uikit::view::view_class(),
                "dealloc",
                &[],
                &[],
            )?;
            Ok(())
        }),
        ("layoutSubviews", |m| {
            let map = m.x(0);
            objc::send_super(
                m,
                map,
                crate::uikit::view::view_class(),
                "layoutSubviews",
                &[],
                &[],
            )?;
            let size = bounds_size(map);
            with(map, |st| clamp_center(st, size));
            update_user_location(m, map)?;
            place_annotation_views(m, map)?;
            // The delegate hears of the first region once the map has a
            // size, as when iOS first shows it.
            if size.0 > 0.0
                && size.1 > 0.0
                && !with(map, |st| std::mem::replace(&mut st.told_first_region, true))
            {
                tell(m, map, "mapView:regionDidChangeAnimated:", &[0])?;
            }
            Ok(())
        }),
        ("isZoomEnabled", |m| {
            let v = props::get(m.x(0), "zoomEnabled");
            ret(m, v)
        }),
        ("isScrollEnabled", |m| {
            let v = props::get(m.x(0), "scrollEnabled");
            ret(m, v)
        }),
        ("isRotateEnabled", |m| {
            let v = props::get(m.x(0), "rotateEnabled");
            ret(m, v)
        }),
        ("isPitchEnabled", |m| {
            let v = props::get(m.x(0), "pitchEnabled");
            ret(m, v)
        }),
        ("setShowsUserLocation:", |m| {
            let map = m.x(0);
            props::set_raw(map, "showsUserLocation", bool_arg(m, 2) as u64);
            update_user_location(m, map)
        }),
        ("userLocation", |m| {
            let map = m.x(0);
            if with(map, |st| st.user_location) == 0 {
                update_user_location(m, map)?;
            }
            let u = with(map, |st| st.user_location);
            ret(m, u)
        }),
        ("isUserLocationVisible", |m| {
            let map = m.x(0);
            let user = with(map, |st| st.user_location);
            let visible = if user != 0 && with(map, |st| st.annotations.contains(&user)) {
                let c = coordinate_of(m, user)?;
                geometry::contains(visible_rect(map), geometry::point_for(c))
            } else {
                false
            };
            ret_bool(m, visible)
        }),
        ("region", |m| {
            let r = region(m.x(0));
            geometry::ret_region(m, r)
        }),
        ("setRegion:", |m| {
            let r = geometry::region_arg(m, 0);
            let map = m.x(0);
            set_region(m, map, r, false)
        }),
        ("setRegion:animated:", |m| {
            let r = geometry::region_arg(m, 0);
            let animated = bool_arg(m, 2);
            let map = m.x(0);
            set_region(m, map, r, animated)
        }),
        ("regionThatFits:", |m| {
            let map = m.x(0);
            let r = geometry::region_arg(m, 0);
            let size = bounds_size(map);
            let rect = geometry::rect_for_region(r);
            let mut st = MapState {
                center: geometry::point_for(r.center),
                fit: (rect.width, rect.height),
                ..MapState::default()
            };
            clamp_center(&mut st, size);
            let s = scale_of(&st, size);
            let (w, h) = (size.0 * s, size.1 * s);
            let fitted = geometry::region_for_rect(MapRect {
                x: st.center.x - w / 2.0,
                y: st.center.y - h / 2.0,
                width: w,
                height: h,
            });
            geometry::ret_region(
                m,
                Region {
                    center: r.center,
                    ..fitted
                },
            )
        }),
        ("centerCoordinate", |m| {
            let c = with(m.x(0), |st| geometry::coordinate_for(st.center));
            geometry::ret_coord(m, c)
        }),
        ("setCenterCoordinate:", |m| {
            let c = geometry::coord_arg(m, 0);
            let map = m.x(0);
            move_to(m, map, geometry::point_for(c), None, false)
        }),
        ("setCenterCoordinate:animated:", |m| {
            let c = geometry::coord_arg(m, 0);
            let animated = bool_arg(m, 2);
            let map = m.x(0);
            move_to(m, map, geometry::point_for(c), None, animated)
        }),
        ("visibleMapRect", |m| {
            let r = visible_rect(m.x(0));
            geometry::ret_map_rect(m, r)
        }),
        ("setVisibleMapRect:", |m| {
            let r = geometry::map_rect_arg(m, 0);
            let c = MapPoint {
                x: r.x + r.width / 2.0,
                y: r.y + r.height / 2.0,
            };
            let map = m.x(0);
            move_to(m, map, c, Some((r.width, r.height)), false)
        }),
        ("setVisibleMapRect:animated:", |m| {
            let r = geometry::map_rect_arg(m, 0);
            let animated = bool_arg(m, 2);
            let c = MapPoint {
                x: r.x + r.width / 2.0,
                y: r.y + r.height / 2.0,
            };
            let map = m.x(0);
            move_to(m, map, c, Some((r.width, r.height)), animated)
        }),
        ("convertCoordinate:toPointToView:", |m| {
            let (map, to) = (m.x(0), m.x(2));
            let c = geometry::coord_arg(m, 0);
            let p = point_in_view(map, geometry::point_for(c));
            let p = if to != 0 && to != map {
                objc::send_f(m, map, "convertPoint:toView:", &[to], &[p.x, p.y])?;
                Point {
                    x: m.d(0),
                    y: m.d(1),
                }
            } else {
                p
            };
            ret_point(m, p)
        }),
        ("convertPoint:toCoordinateFromView:", |m| {
            let (map, from) = (m.x(0), m.x(2));
            let mut p = point_arg(m, 0);
            if from != 0 && from != map {
                objc::send_f(m, map, "convertPoint:fromView:", &[from], &[p.x, p.y])?;
                p = Point {
                    x: m.d(0),
                    y: m.d(1),
                };
            }
            let c = geometry::coordinate_for(map_point_at(map, p));
            geometry::ret_coord(m, c)
        }),
        ("convertRegion:toRectToView:", |m| {
            let (map, to) = (m.x(0), m.x(2));
            let r = geometry::rect_for_region(geometry::region_arg(m, 0));
            let a = point_in_view(map, MapPoint { x: r.x, y: r.y });
            let s = scale(map);
            let mut rect = Rect::new(a.x, a.y, r.width / s, r.height / s);
            if to != 0 && to != map {
                objc::send_f(
                    m,
                    map,
                    "convertRect:toView:",
                    &[to],
                    &[rect.x, rect.y, rect.width, rect.height],
                )?;
                rect = Rect::new(m.d(0), m.d(1), m.d(2), m.d(3));
            }
            ret_rect(m, rect)
        }),
        ("convertRect:toRegionFromView:", |m| {
            let (map, from) = (m.x(0), m.x(2));
            let mut rect = crate::uikit::rect_arg(m, 0);
            if from != 0 && from != map {
                objc::send_f(
                    m,
                    map,
                    "convertRect:fromView:",
                    &[from],
                    &[rect.x, rect.y, rect.width, rect.height],
                )?;
                rect = Rect::new(m.d(0), m.d(1), m.d(2), m.d(3));
            }
            let a = map_point_at(
                map,
                Point {
                    x: rect.x,
                    y: rect.y,
                },
            );
            let s = scale(map);
            let r = geometry::region_for_rect(MapRect {
                x: a.x,
                y: a.y,
                width: rect.width * s,
                height: rect.height * s,
            });
            geometry::ret_region(m, r)
        }),
        ("addAnnotation:", |m| {
            let (map, a) = (m.x(0), m.x(2));
            add_annotations(m, map, &[a])
        }),
        ("addAnnotations:", |m| {
            let (map, list) = (m.x(0), m.x(2));
            add_annotations(m, map, &annotations_arg(list))
        }),
        ("removeAnnotation:", |m| {
            let (map, a) = (m.x(0), m.x(2));
            remove_annotation(m, map, a)
        }),
        ("removeAnnotations:", |m| {
            let (map, list) = (m.x(0), m.x(2));
            for a in annotations_arg(list) {
                remove_annotation(m, map, a)?;
            }
            Ok(())
        }),
        ("annotations", |m| {
            let list = with(m.x(0), |st| st.annotations.clone());
            ret(m, foundation::collections::array(&list))
        }),
        ("annotationsInMapRect:", |m| {
            let (map, r) = (m.x(0), geometry::map_rect_arg(m, 0));
            let list = with(map, |st| st.annotations.clone());
            let mut inside = Vec::new();
            for a in list {
                let c = coordinate_of(m, a)?;
                if geometry::contains(r, geometry::point_for(c)) {
                    inside.push(a);
                }
            }
            let arr = foundation::collections::array(&inside);
            let cls = objc::class_named("NSSet").expect("NSSet");
            let set = objc::send(m, cls, "setWithArray:", &[arr])?;
            ret(m, set)
        }),
        ("viewForAnnotation:", |m| {
            let (map, a) = (m.x(0), m.x(2));
            let v = with(map, |st| st.views.get(&a).copied().unwrap_or(0));
            ret(m, v)
        }),
        ("dequeueReusableAnnotationViewWithIdentifier:", |m| {
            let (map, id) = (m.x(0), m.x(2));
            let id = foundation::string_value(id).unwrap_or_default();
            let v = with(map, |st| st.reusable.get_mut(&id).and_then(Vec::pop)).unwrap_or(0);
            if v == 0 {
                return ret(m, 0);
            }
            objc::send(m, v, "prepareForReuse", &[])?;
            ret(m, objc::autorelease(v))
        }),
        ("selectAnnotation:animated:", |m| {
            let (map, a, animated) = (m.x(0), m.x(2), bool_arg(m, 3));
            select(m, map, a, animated)
        }),
        ("deselectAnnotation:animated:", |m| {
            let (map, a, animated) = (m.x(0), m.x(2), bool_arg(m, 3));
            if a == 0 || with(map, |st| st.selected) == a {
                deselect(m, map, animated)?;
            }
            Ok(())
        }),
        ("selectedAnnotations", |m| {
            let a = with(m.x(0), |st| st.selected);
            let list = if a == 0 { vec![] } else { vec![a] };
            ret(m, foundation::collections::array(&list))
        }),
        ("setSelectedAnnotations:", |m| {
            let (map, list) = (m.x(0), m.x(2));
            match annotations_arg(list).first() {
                Some(&a) => select(m, map, a, false),
                None => deselect(m, map, false),
            }
        }),
        ("annotationVisibleRect", |m| {
            let size = bounds_size(m.x(0));
            ret_rect(m, Rect::new(0.0, 0.0, size.0, size.1))
        }),
        ("showAnnotations:animated:", |m| {
            let (map, list, animated) = (m.x(0), m.x(2), bool_arg(m, 3));
            let list = annotations_arg(list);
            if list.is_empty() {
                return Ok(());
            }
            add_annotations(m, map, &list)?;
            let mut r = geometry::NULL;
            for a in list {
                let p = geometry::point_for(coordinate_of(m, a)?);
                r = geometry::union(
                    r,
                    MapRect {
                        x: p.x,
                        y: p.y,
                        width: 0.0,
                        height: 0.0,
                    },
                );
            }
            // Room around the pins, and at least a few streets across.
            let pad = (r.width.max(r.height) * 0.15).max(2000.0);
            let c = MapPoint {
                x: r.x + r.width / 2.0,
                y: r.y + r.height / 2.0,
            };
            move_to(
                m,
                map,
                c,
                Some((r.width + 2.0 * pad, r.height + 2.0 * pad)),
                animated,
            )
        }),
        ("_mapKitCalloutAccessoryTapped:", |m| {
            let (map, control) = (m.x(0), m.x(2));
            let a = with(map, |st| st.selected);
            let v = with(map, |st| st.views.get(&a).copied().unwrap_or(0));
            if v != 0 {
                tell(
                    m,
                    map,
                    "mapView:annotationView:calloutAccessoryControlTapped:",
                    &[v, control],
                )?;
            }
            Ok(())
        }),
        ("touchesBegan:withEvent:", map_touches_began),
        ("touchesMoved:withEvent:", map_touches_moved),
        ("touchesEnded:withEvent:", map_touches_ended),
        ("touchesCancelled:withEvent:", map_touches_cancelled),
    ] {
        im(cls, sel, f);
    }
    for (sel, f) in overlay::map_methods() {
        im(cls, sel, f);
    }
}

/// MapKit's classes, after UIKit's.
pub(crate) fn setup() {
    setup_annotations();
    setup_annotation_views();
    setup_map_view();
    overlay::setup();
    search::setup();
    directions::setup();
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    geometry::functions()
}

/// MapKit's data symbols.
pub(crate) fn data() -> Vec<(&'static str, u64)> {
    fn doubles(v: &[f64]) -> u64 {
        let p = crate::mem::leak(8 * v.len());
        for (i, d) in v.iter().enumerate() {
            // SAFETY: fresh allocation of `v.len()` doubles.
            unsafe { crate::mem::write(p + 8 * i as u64, *d) };
        }
        p
    }
    let mut v = vec![
        ("_MKMapSizeWorld", doubles(&[WORLD, WORLD])),
        ("_MKMapRectWorld", doubles(&[0.0, 0.0, WORLD, WORLD])),
        (
            "_MKMapRectNull",
            doubles(&[f64::INFINITY, f64::INFINITY, 0.0, 0.0]),
        ),
    ];
    v.extend(foundation::string_constants(&[
        ("_MKErrorDomain", "MKErrorDomain"),
        (
            "_MKAnnotationCalloutInfoDidChangeNotification",
            "MKAnnotationCalloutInfoDidChangeNotification",
        ),
    ]));
    v
}
