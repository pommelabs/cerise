//! Overlays: shapes drawn on the map under its names, such as a route's
//! line, an area's outline or a circle around a place.
//!
//! `MKPolyline`, `MKPolygon` and `MKCircle` keep their points in map
//! points. A map view asks its delegate how to draw each overlay it's
//! given, with `mapView:rendererForOverlay:` (iOS 7 and later) or
//! `mapView:viewForOverlay:` (iOS 4 to 6), and draws the shapes of the
//! renderers and overlay views MapKit has: their stroke and fill colours,
//! line width and dashes. Line widths are in screen points, whatever the
//! zoom.
//!
//! Sources: Apple's public MapKit documentation for MKOverlay,
//! MKMultiPoint, MKPolyline, MKPolygon, MKCircle, MKOverlayRenderer,
//! MKOverlayPathRenderer and its subclasses, MKOverlayView and
//! MKOverlayPathView and its subclasses, MKOverlayLevel, and MKMapView's
//! overlay methods.

use std::collections::HashMap;

use cerise_abi::{HostFn, Machine, Result};

use super::geometry::{self, Coordinate, MapPoint, MapRect, WORLD};
use super::{point_in_view, scale, tell};
use crate::foundation::{self, props};
use crate::graphics::{Color, Dash, DrawOp, PathEl, Point, Rect, Stroke};
use crate::objc::{self, Id, Payload};
use crate::uikit::ret;

/// `MKOverlayLevelAboveRoads` and `MKOverlayLevelAboveLabels`.
const ABOVE_ROADS: u64 = 0;
const ABOVE_LABELS: u64 = 1;

/// A shape's points, in map points.
#[derive(Default)]
pub(super) struct Shape {
    pub points: Vec<MapPoint>,
    /// The `MKMapPoint` array `points` returns, made on first use.
    buffer: u64,
    /// A polygon's holes (retained `MKPolygon`s).
    interiors: Vec<Id>,
    /// A circle's center and radius in meters.
    circle: Option<(Coordinate, f64)>,
}

impl Payload for Shape {
    fn references(&self) -> Vec<Id> {
        self.interiors.clone()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl Drop for Shape {
    fn drop(&mut self) {
        if self.buffer != 0 {
            crate::mem::free(self.buffer);
        }
    }
}

fn shape<R>(obj: Id, f: impl FnOnce(&mut Shape) -> R) -> Option<R> {
    objc::try_payload(obj, f)
}

/// The points of a polyline or polygon.
pub(super) fn points(obj: Id) -> Vec<MapPoint> {
    shape(obj, |s| s.points.clone()).unwrap_or_default()
}

fn bounding(points: &[MapPoint]) -> MapRect {
    points.iter().fold(geometry::NULL, |r, p| {
        geometry::union(
            r,
            MapRect {
                x: p.x,
                y: p.y,
                width: 0.0,
                height: 0.0,
            },
        )
    })
}

fn circle_rect(c: Coordinate, radius: f64) -> MapRect {
    let p = geometry::point_for(c);
    let r = radius / geometry::meters_per_map_point(c.latitude);
    MapRect {
        x: p.x - r,
        y: p.y - r,
        width: 2.0 * r,
        height: 2.0 * r,
    }
}

fn bounding_rect(obj: Id) -> MapRect {
    match shape(obj, |s| (s.circle, s.points.clone())) {
        Some((Some((c, r)), _)) => circle_rect(c, r),
        Some((None, p)) => bounding(&p),
        None => geometry::NULL,
    }
}

// ---- Shapes ------------------------------------------------------------------

/// Reads `count` `MKMapPoint`s or `CLLocationCoordinate2D`s at `ptr`.
fn read_points(ptr: u64, count: u64, coordinates: bool) -> Vec<MapPoint> {
    (0..count)
        .map(|i| {
            // SAFETY: the app passes `count` pairs of doubles at `ptr`.
            let (a, b): (f64, f64) = unsafe {
                (
                    crate::mem::read(ptr + 16 * i),
                    crate::mem::read(ptr + 16 * i + 8),
                )
            };
            if coordinates {
                geometry::point_for(Coordinate {
                    latitude: a,
                    longitude: b,
                })
            } else {
                MapPoint { x: a, y: b }
            }
        })
        .collect()
}

/// A new autoreleased shape of class `cls` with `points`.
pub(super) fn new_shape(
    m: &mut dyn Machine,
    cls: &str,
    points: Vec<MapPoint>,
    interiors: Vec<Id>,
) -> Result<Id> {
    let c = objc::class_named(cls).expect("MapKit shape class");
    let obj = objc::send(m, c, "alloc", &[])?;
    let obj = objc::send(m, obj, "init", &[])?;
    for &i in &interiors {
        objc::retain(i);
    }
    shape_init(obj, points, interiors);
    Ok(objc::autorelease(obj))
}

fn shape_init(obj: Id, points: Vec<MapPoint>, interiors: Vec<Id>) {
    objc::payload(obj, |s: &mut Shape| {
        s.points = points;
        s.interiors = interiors;
    });
}

fn class_shape(m: &mut dyn Machine, coordinates: bool, interiors: bool) -> Result<()> {
    let (cls, ptr, count) = (m.x(0), m.x(2), m.x(3));
    let points = read_points(ptr, count, coordinates);
    let holes = if interiors {
        foundation::collections::items(m.x(4))
    } else {
        Vec::new()
    };
    let obj = objc::send(m, cls, "alloc", &[])?;
    let obj = objc::send(m, obj, "init", &[])?;
    for &i in &holes {
        objc::retain(i);
    }
    shape_init(obj, points, holes);
    ret(m, objc::autorelease(obj))
}

fn setup_shapes() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let shape_cls = objc::class_named("MKShape").expect("MKShape");
    let multi = define_class("MKMultiPoint", Some(shape_cls), true);
    im(multi, "pointCount", |m| {
        let n = points(m.x(0)).len() as u64;
        ret(m, n)
    });
    im(multi, "points", |m| {
        let obj = m.x(0);
        let buf = shape(obj, |s| {
            if s.buffer == 0 && !s.points.is_empty() {
                s.buffer = crate::mem::alloc(16 * s.points.len());
                for (i, p) in s.points.iter().enumerate() {
                    // SAFETY: a fresh buffer of `points.len()` pairs.
                    unsafe {
                        crate::mem::write(s.buffer + 16 * i as u64, p.x);
                        crate::mem::write(s.buffer + 16 * i as u64 + 8, p.y);
                    }
                }
            }
            s.buffer
        })
        .unwrap_or(0);
        ret(m, buf)
    });
    im(multi, "getCoordinates:range:", |m| {
        let (obj, out, loc, len) = (m.x(0), m.x(2), m.x(3), m.x(4));
        let pts = points(obj);
        for (i, p) in pts.iter().skip(loc as usize).take(len as usize).enumerate() {
            let c = geometry::coordinate_for(*p);
            // SAFETY: the app's buffer holds `len` coordinates.
            unsafe {
                crate::mem::write(out + 16 * i as u64, c.latitude);
                crate::mem::write(out + 16 * i as u64 + 8, c.longitude);
            }
        }
        Ok(())
    });
    im(multi, "coordinate", |m| {
        let r = bounding_rect(m.x(0));
        let c = geometry::coordinate_for(MapPoint {
            x: r.x + r.width / 2.0,
            y: r.y + r.height / 2.0,
        });
        geometry::ret_coord(m, c)
    });
    im(multi, "boundingMapRect", |m| {
        let r = bounding_rect(m.x(0));
        geometry::ret_map_rect(m, r)
    });
    im(multi, "intersectsMapRect:", |m| {
        let r = geometry::map_rect_arg(m, 0);
        let b = bounding_rect(m.x(0));
        let i = geometry::intersection(r, b);
        crate::uikit::ret_bool(m, i.x.is_finite())
    });

    let polyline = define_class("MKPolyline", Some(multi), true);
    cm(polyline, "polylineWithPoints:count:", |m| {
        class_shape(m, false, false)
    });
    cm(polyline, "polylineWithCoordinates:count:", |m| {
        class_shape(m, true, false)
    });

    let polygon = define_class("MKPolygon", Some(multi), true);
    cm(polygon, "polygonWithPoints:count:", |m| {
        class_shape(m, false, false)
    });
    cm(polygon, "polygonWithCoordinates:count:", |m| {
        class_shape(m, true, false)
    });
    cm(polygon, "polygonWithPoints:count:interiorPolygons:", |m| {
        class_shape(m, false, true)
    });
    cm(
        polygon,
        "polygonWithCoordinates:count:interiorPolygons:",
        |m| class_shape(m, true, true),
    );
    im(polygon, "interiorPolygons", |m| {
        let holes = shape(m.x(0), |s| s.interiors.clone()).unwrap_or_default();
        let v = if holes.is_empty() {
            0
        } else {
            foundation::collections::array(&holes)
        };
        ret(m, v)
    });

    let circle = define_class("MKCircle", Some(shape_cls), true);
    fn new_circle(m: &mut dyn Machine, cls: Id, c: Coordinate, radius: f64) -> Result<()> {
        let obj = objc::send(m, cls, "alloc", &[])?;
        let obj = objc::send(m, obj, "init", &[])?;
        objc::payload(obj, |s: &mut Shape| s.circle = Some((c, radius)));
        ret(m, objc::autorelease(obj))
    }
    cm(circle, "circleWithCenterCoordinate:radius:", |m| {
        let (cls, c, r) = (m.x(0), geometry::coord_arg(m, 0), m.d(2));
        new_circle(m, cls, c, r)
    });
    cm(circle, "circleWithMapRect:", |m| {
        let cls = m.x(0);
        let r = geometry::map_rect_arg(m, 0);
        let center = geometry::coordinate_for(MapPoint {
            x: r.x + r.width / 2.0,
            y: r.y + r.height / 2.0,
        });
        let radius = r.width.max(r.height) / 2.0 * geometry::meters_per_map_point(center.latitude);
        new_circle(m, cls, center, radius)
    });
    im(circle, "coordinate", |m| {
        let c = shape(m.x(0), |s| s.circle.map(|c| c.0))
            .flatten()
            .unwrap_or_default();
        geometry::ret_coord(m, c)
    });
    im(circle, "radius", |m| {
        let r = shape(m.x(0), |s| s.circle.map(|c| c.1))
            .flatten()
            .unwrap_or(0.0);
        crate::uikit::ret_f(m, r)
    });
    im(circle, "boundingMapRect", |m| {
        let r = bounding_rect(m.x(0));
        geometry::ret_map_rect(m, r)
    });
    im(circle, "intersectsMapRect:", |m| {
        let r = geometry::map_rect_arg(m, 0);
        let b = bounding_rect(m.x(0));
        let i = geometry::intersection(r, b);
        crate::uikit::ret_bool(m, i.x.is_finite())
    });
}

// ---- Renderers and overlay views ------------------------------------------

/// The style properties renderers and overlay path views share.
fn path_props(cls: objc::Class) {
    props::objects(cls, &["fillColor", "strokeColor", "lineDashPattern"]);
    props::doubles(
        cls,
        &[
            ("lineWidth", 0.0),
            ("miterLimit", 10.0),
            ("lineDashPhase", 0.0),
        ],
    );
    props::scalars(cls, &[("lineJoin", 1), ("lineCap", 1)]);
}

fn init_with_overlay(m: &mut dyn Machine) -> Result<()> {
    let (obj, overlay) = (m.x(0), m.x(2));
    let obj = objc::send(m, obj, "init", &[])?;
    if obj != 0 {
        props::set_object(m, obj, "overlay", overlay)?;
    }
    ret(m, obj)
}

fn setup_renderers() {
    use objc::{add_method as im, define_class};
    let nsobject = objc::class_named("NSObject").expect("NSObject");
    let uiview = crate::uikit::view::view_class();
    // iOS 7's renderers.
    let renderer = define_class("MKOverlayRenderer", Some(nsobject), true);
    props::objects(renderer, &["overlay"]);
    props::doubles(renderer, &[("alpha", 1.0), ("contentScaleFactor", 2.0)]);
    im(renderer, "initWithOverlay:", init_with_overlay);
    im(renderer, "setNeedsDisplay", |_| Ok(()));
    im(renderer, "setNeedsDisplayInMapRect:", |_| Ok(()));
    let path = define_class("MKOverlayPathRenderer", Some(renderer), true);
    path_props(path);
    let polyline = define_class("MKPolylineRenderer", Some(path), true);
    im(polyline, "initWithPolyline:", init_with_overlay);
    im(polyline, "polyline", |m| {
        let v = props::get(m.x(0), "overlay");
        ret(m, v)
    });
    let polygon = define_class("MKPolygonRenderer", Some(path), true);
    im(polygon, "initWithPolygon:", init_with_overlay);
    im(polygon, "polygon", |m| {
        let v = props::get(m.x(0), "overlay");
        ret(m, v)
    });
    let circle = define_class("MKCircleRenderer", Some(path), true);
    im(circle, "initWithCircle:", init_with_overlay);
    im(circle, "circle", |m| {
        let v = props::get(m.x(0), "overlay");
        ret(m, v)
    });

    // iOS 4's overlay views, drawn by the map as its renderers are.
    let view = define_class("MKOverlayView", Some(uiview), true);
    props::objects(view, &["overlay"]);
    im(view, "initWithOverlay:", |m| {
        let (obj, overlay) = (m.x(0), m.x(2));
        let obj = objc::send_f(m, obj, "initWithFrame:", &[], &[0.0, 0.0, 0.0, 0.0])?;
        if obj != 0 {
            props::set_object(m, obj, "overlay", overlay)?;
        }
        ret(m, obj)
    });
    let pview = define_class("MKOverlayPathView", Some(view), true);
    path_props(pview);
    for (name, init, getter) in [
        ("MKPolylineView", "initWithPolyline:", "polyline"),
        ("MKPolygonView", "initWithPolygon:", "polygon"),
        ("MKCircleView", "initWithCircle:", "circle"),
    ] {
        let cls = define_class(name, Some(pview), true);
        im(cls, init, |m| {
            let (obj, overlay) = (m.x(0), m.x(2));
            objc::send(m, obj, "initWithOverlay:", &[overlay]).and_then(|o| ret(m, o))
        });
        im(cls, getter, |m| {
            let v = props::get(m.x(0), "overlay");
            ret(m, v)
        });
    }
}

// ---- The map's overlays ----------------------------------------------------------

struct Entry {
    /// Retained.
    overlay: Id,
    level: u64,
    /// The renderer or overlay view the delegate gave (retained), or 0.
    renderer: Id,
}

crate::process_local! {
    static OVERLAYS: std::sync::Mutex<HashMap<Id, Vec<Entry>>> = std::sync::Mutex::new(HashMap::new());
}

fn with<R>(map: Id, f: impl FnOnce(&mut Vec<Entry>) -> R) -> R {
    OVERLAYS.with(|o| f(o.lock().unwrap().entry(map).or_default()))
}

/// The overlays on `map`, bottom first.
fn list(map: Id) -> Vec<Id> {
    with(map, |v| v.iter().map(|e| e.overlay).collect())
}

/// What the delegate says draws `overlay`: a renderer, else an overlay
/// view.
fn renderer_for(m: &mut dyn Machine, map: Id, overlay: Id) -> Result<Id> {
    let d = super::delegate(map);
    if d == 0 {
        return Ok(0);
    }
    for sel in ["mapView:rendererForOverlay:", "mapView:viewForOverlay:"] {
        if objc::responds_to(d, objc::sel(sel)) {
            let r = objc::send(m, d, sel, &[map, overlay])?;
            if r != 0 {
                return Ok(objc::retain(r));
            }
        }
    }
    Ok(0)
}

/// Adds `overlays` at `level`, at `index` among all (or on top).
fn insert(
    m: &mut dyn Machine,
    map: Id,
    overlays: &[Id],
    level: u64,
    index: Option<usize>,
) -> Result<()> {
    let mut added = Vec::new();
    for (i, &o) in overlays.iter().enumerate() {
        if o == 0 || with(map, |v| v.iter().any(|e| e.overlay == o)) {
            continue;
        }
        objc::retain(o);
        let entry = Entry {
            overlay: o,
            level,
            renderer: 0,
        };
        with(map, |v| match index {
            Some(at) => v.insert((at + i).min(v.len()), entry),
            None => v.push(entry),
        });
        let r = renderer_for(m, map, o)?;
        with(map, |v| {
            if let Some(e) = v.iter_mut().find(|e| e.overlay == o) {
                e.renderer = r;
            }
        });
        if r != 0 {
            added.push(r);
        }
    }
    if added.is_empty() {
        return Ok(());
    }
    let arr = foundation::collections::array(&added);
    let d = super::delegate(map);
    if d != 0 && objc::responds_to(d, objc::sel("mapView:didAddOverlayRenderers:")) {
        tell(m, map, "mapView:didAddOverlayRenderers:", &[arr])?;
    } else {
        tell(m, map, "mapView:didAddOverlayViews:", &[arr])?;
    }
    Ok(())
}

fn remove(m: &mut dyn Machine, map: Id, overlays: &[Id]) -> Result<()> {
    for &o in overlays {
        let gone = with(map, |v| {
            let i = v.iter().position(|e| e.overlay == o)?;
            Some(v.remove(i))
        });
        if let Some(e) = gone {
            objc::release(m, e.renderer)?;
            objc::release(m, e.overlay)?;
        }
    }
    Ok(())
}

/// Lets go of a map's overlays, when it goes.
pub(super) fn forget(m: &mut dyn Machine, map: Id) -> Result<()> {
    let gone = OVERLAYS.with(|o| o.lock().unwrap().remove(&map));
    for e in gone.into_iter().flatten() {
        objc::release(m, e.renderer)?;
        objc::release(m, e.overlay)?;
    }
    Ok(())
}

fn index_of(map: Id, o: Id) -> Option<usize> {
    with(map, |v| v.iter().position(|e| e.overlay == o))
}

fn level_of(map: Id, o: Id) -> u64 {
    with(map, |v| {
        v.iter()
            .find(|e| e.overlay == o)
            .map_or(ABOVE_LABELS, |e| e.level)
    })
}

pub(super) fn map_methods() -> Vec<(&'static str, HostFn)> {
    vec![
        ("overlays", |m| {
            let l = list(m.x(0));
            ret(m, foundation::collections::array(&l))
        }),
        ("overlaysInLevel:", |m| {
            let (map, level) = (m.x(0), m.x(2));
            let l: Vec<Id> = with(map, |v| {
                v.iter()
                    .filter(|e| e.level == level)
                    .map(|e| e.overlay)
                    .collect()
            });
            ret(m, foundation::collections::array(&l))
        }),
        ("addOverlay:", |m| {
            let (map, o) = (m.x(0), m.x(2));
            insert(m, map, &[o], ABOVE_LABELS, None)
        }),
        ("addOverlay:level:", |m| {
            let (map, o, level) = (m.x(0), m.x(2), m.x(3));
            insert(m, map, &[o], level, None)
        }),
        ("addOverlays:", |m| {
            let (map, l) = (m.x(0), foundation::collections::items(m.x(2)));
            insert(m, map, &l, ABOVE_LABELS, None)
        }),
        ("addOverlays:level:", |m| {
            let (map, l, level) = (m.x(0), foundation::collections::items(m.x(2)), m.x(3));
            insert(m, map, &l, level, None)
        }),
        ("insertOverlay:atIndex:", |m| {
            let (map, o, i) = (m.x(0), m.x(2), m.x(3));
            insert(m, map, &[o], ABOVE_LABELS, Some(i as usize))
        }),
        ("insertOverlay:atIndex:level:", |m| {
            let (map, o, i, level) = (m.x(0), m.x(2), m.x(3), m.x(4));
            insert(m, map, &[o], level, Some(i as usize))
        }),
        ("insertOverlay:aboveOverlay:", |m| {
            let (map, o, sibling) = (m.x(0), m.x(2), m.x(3));
            let at = index_of(map, sibling).map(|i| i + 1);
            let level = level_of(map, sibling);
            insert(m, map, &[o], level, at)
        }),
        ("insertOverlay:belowOverlay:", |m| {
            let (map, o, sibling) = (m.x(0), m.x(2), m.x(3));
            let at = index_of(map, sibling).or(Some(0));
            let level = level_of(map, sibling);
            insert(m, map, &[o], level, at)
        }),
        ("exchangeOverlayAtIndex:withOverlayAtIndex:", |m| {
            let (map, a, b) = (m.x(0), m.x(2) as usize, m.x(3) as usize);
            with(map, |v| {
                if a < v.len() && b < v.len() {
                    v.swap(a, b);
                }
            });
            Ok(())
        }),
        ("exchangeOverlay:withOverlay:", |m| {
            let (map, a, b) = (m.x(0), m.x(2), m.x(3));
            if let (Some(i), Some(j)) = (index_of(map, a), index_of(map, b)) {
                with(map, |v| v.swap(i, j));
            }
            Ok(())
        }),
        ("removeOverlay:", |m| {
            let (map, o) = (m.x(0), m.x(2));
            remove(m, map, &[o])
        }),
        ("removeOverlays:", |m| {
            let (map, l) = (m.x(0), foundation::collections::items(m.x(2)));
            remove(m, map, &l)
        }),
        ("rendererForOverlay:", |m| {
            let (map, o) = (m.x(0), m.x(2));
            let r = with(map, |v| {
                v.iter().find(|e| e.overlay == o).map_or(0, |e| e.renderer)
            });
            let r = if objc::is_kind_of(r, "MKOverlayRenderer") {
                r
            } else {
                0
            };
            ret(m, r)
        }),
        ("viewForOverlay:", |m| {
            let (map, o) = (m.x(0), m.x(2));
            let r = with(map, |v| {
                v.iter().find(|e| e.overlay == o).map_or(0, |e| e.renderer)
            });
            let r = if objc::is_kind_of(r, "MKOverlayView") {
                r
            } else {
                0
            };
            ret(m, r)
        }),
    ]
}

// ---- Drawing -----------------------------------------------------------------

/// `points` as a path in the map's bounds, each point taking the copy of
/// the world nearest the one before, so a line across the date line
/// stays whole.
fn view_path(map: Id, rect: Rect, points: &[MapPoint], close: bool) -> Vec<PathEl> {
    let Some(first) = points.first() else {
        return Vec::new();
    };
    let s = scale(map);
    let p0 = point_in_view(map, *first);
    let mut path = vec![PathEl::MoveTo(Point {
        x: rect.x + p0.x,
        y: rect.y + p0.y,
    })];
    let mut prev = (*first, p0);
    for p in &points[1..] {
        let mut dx = p.x - prev.0.x;
        if dx > WORLD / 2.0 {
            dx -= WORLD;
        } else if dx < -WORLD / 2.0 {
            dx += WORLD;
        }
        let v = Point {
            x: prev.1.x + dx / s,
            y: prev.1.y + (p.y - prev.0.y) / s,
        };
        path.push(PathEl::LineTo(Point {
            x: rect.x + v.x,
            y: rect.y + v.y,
        }));
        prev = (*p, v);
    }
    if close {
        path.push(PathEl::Close);
    }
    path
}

/// The fill and stroke a renderer or overlay path view asks for.
fn style_of(r: Id) -> (Option<Color>, Option<(Color, Stroke)>, f64) {
    let colour = |name| crate::uikit::style::color_value(props::get(r, name));
    let alpha = if objc::is_kind_of(r, "MKOverlayRenderer") {
        props::get_f64(r, "alpha")
    } else {
        // An overlay view's own alpha, as a view's.
        crate::uikit::view::view(r, |v| v.alpha)
    };
    let width = props::get_f64(r, "lineWidth");
    let dash = {
        let pattern: Vec<f64> = foundation::collections::items(props::get(r, "lineDashPattern"))
            .into_iter()
            .filter_map(|n| foundation::value::number_value(n).map(|v| v.as_f64()))
            .collect();
        match pattern[..] {
            [on, off, ..] => Some(Dash {
                on,
                off,
                phase: props::get_f64(r, "lineDashPhase"),
            }),
            [on] => Some(Dash {
                on,
                off: on,
                phase: props::get_f64(r, "lineDashPhase"),
            }),
            [] => None,
        }
    };
    let stroke = colour("strokeColor").map(|c| {
        (
            c,
            Stroke {
                // Core Graphics draws a zero-width line one pixel wide.
                width: if width > 0.0 { width } else { 0.5 },
                dash,
                round_cap: props::get(r, "lineCap") == 1,
            },
        )
    });
    (colour("fillColor"), stroke, alpha)
}

/// The overlays at `level`, for the map view drawn into `rect`.
pub(super) fn ops(
    map: Id,
    level: u64,
    rect: Rect,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    let entries: Vec<(Id, Id)> = with(map, |v| {
        v.iter()
            .filter(|e| e.level == level || (level == ABOVE_LABELS && e.level > ABOVE_LABELS))
            .map(|e| (e.overlay, e.renderer))
            .collect()
    });
    for (overlay, renderer) in entries {
        if renderer == 0 {
            continue;
        }
        let (fill, stroke, a) = style_of(renderer);
        let a = a * alpha;
        if a <= 0.0 {
            continue;
        }
        let path = if objc::is_kind_of(overlay, "MKCircle") {
            let Some((c, radius)) = shape(overlay, |s| s.circle).flatten() else {
                continue;
            };
            let center = point_in_view(map, geometry::point_for(c));
            let r = radius / geometry::meters_per_map_point(c.latitude) / scale(map);
            super::circle(rect.x + center.x, rect.y + center.y, r)
        } else if objc::is_kind_of(overlay, "MKPolygon") {
            let mut path = view_path(map, rect, &points(overlay), true);
            for hole in shape(overlay, |s| s.interiors.clone()).unwrap_or_default() {
                path.extend(view_path(map, rect, &points(hole), true));
            }
            path
        } else if objc::is_kind_of(overlay, "MKPolyline") {
            view_path(map, rect, &points(overlay), false)
        } else {
            continue;
        };
        if path.is_empty() {
            continue;
        }
        let closed = !objc::is_kind_of(overlay, "MKPolyline");
        if let (Some(f), true) = (fill, closed) {
            ops.push(DrawOp::Path {
                path: path.clone(),
                color: f.with_alpha_scaled(a),
                stroke: None,
                clip,
            });
        }
        if let Some((c, s)) = stroke {
            ops.push(DrawOp::Path {
                path,
                color: c.with_alpha_scaled(a),
                stroke: Some(s),
                clip,
            });
        }
    }
}

pub(super) fn setup() {
    setup_shapes();
    setup_renderers();
}

/// Overlay levels, for the map's drawing.
pub(super) const LEVELS: (u64, u64) = (ABOVE_ROADS, ABOVE_LABELS);
