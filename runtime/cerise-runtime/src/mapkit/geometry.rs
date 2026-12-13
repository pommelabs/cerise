//! MapKit's geometry: coordinates, the Web Mercator "map points" MapKit
//! measures the flattened world in, and the C functions that convert
//! between them.
//!
//! Sources: Apple's public MapKit documentation (MKMapPoint, MKMapRect,
//! MKCoordinateRegion and the functions named below) for the API; the Web
//! Mercator projection (EPSG:3857) for the maths. The world is 2^28 map
//! points square, as `MKMapSizeWorld` reports in the Simulator.

use cerise_abi::{HostFn, Machine, Result};

/// The width and height of the world in map points.
pub const WORLD: f64 = 268_435_456.0;
/// The WGS 84 equatorial radius, in meters, that Web Mercator uses.
pub const EARTH_RADIUS: f64 = 6_378_137.0;
/// The latitude where Web Mercator's square world ends.
pub const MAX_LATITUDE: f64 = 85.051_128_779_806_59;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Coordinate {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MapPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MapRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// `MKMapRectNull`.
pub const NULL: MapRect = MapRect {
    x: f64::INFINITY,
    y: f64::INFINITY,
    width: 0.0,
    height: 0.0,
};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Region {
    pub center: Coordinate,
    pub latitude_delta: f64,
    pub longitude_delta: f64,
}

impl MapRect {
    pub fn is_null(&self) -> bool {
        self.x.is_infinite() || self.y.is_infinite()
    }
    pub fn max_x(&self) -> f64 {
        self.x + self.width
    }
    pub fn max_y(&self) -> f64 {
        self.y + self.height
    }
}

pub fn point_for(c: Coordinate) -> MapPoint {
    let lat = c.latitude.clamp(-MAX_LATITUDE, MAX_LATITUDE).to_radians();
    let x = (c.longitude + 180.0) / 360.0 * WORLD;
    let y = (1.0 - (lat.tan() + 1.0 / lat.cos()).ln() / std::f64::consts::PI) / 2.0 * WORLD;
    MapPoint { x, y }
}

pub fn coordinate_for(p: MapPoint) -> Coordinate {
    let longitude = p.x / WORLD * 360.0 - 180.0;
    let n = std::f64::consts::PI * (1.0 - 2.0 * p.y / WORLD);
    let latitude = n.sinh().atan().to_degrees();
    Coordinate {
        latitude,
        longitude,
    }
}

pub fn meters_per_map_point(latitude: f64) -> f64 {
    2.0 * std::f64::consts::PI * EARTH_RADIUS * latitude.to_radians().cos() / WORLD
}

/// The great-circle distance between two coordinates.
pub fn distance(a: Coordinate, b: Coordinate) -> f64 {
    let (la, lb) = (a.latitude.to_radians(), b.latitude.to_radians());
    let dlat = lb - la;
    let dlon = (b.longitude - a.longitude).to_radians();
    let h = (dlat / 2.0).sin().powi(2) + la.cos() * lb.cos() * (dlon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS * h.sqrt().min(1.0).asin()
}

/// Meters along a meridian per degree of latitude, on Web Mercator's
/// sphere.
fn meters_per_degree() -> f64 {
    EARTH_RADIUS * std::f64::consts::PI / 180.0
}

pub fn region_with_distance(center: Coordinate, lat_meters: f64, lon_meters: f64) -> Region {
    let cos = center.latitude.to_radians().cos().max(1e-9);
    Region {
        center,
        latitude_delta: lat_meters / meters_per_degree(),
        longitude_delta: lon_meters / (meters_per_degree() * cos),
    }
}

/// The map rectangle a region covers.
pub fn rect_for_region(r: Region) -> MapRect {
    let top = point_for(Coordinate {
        latitude: r.center.latitude + r.latitude_delta / 2.0,
        longitude: r.center.longitude - r.longitude_delta / 2.0,
    });
    let bottom = point_for(Coordinate {
        latitude: r.center.latitude - r.latitude_delta / 2.0,
        longitude: r.center.longitude + r.longitude_delta / 2.0,
    });
    let width = r.longitude_delta / 360.0 * WORLD;
    MapRect {
        x: top.x,
        y: top.y,
        width,
        height: bottom.y - top.y,
    }
}

pub fn region_for_rect(r: MapRect) -> Region {
    let nw = coordinate_for(MapPoint { x: r.x, y: r.y });
    let se = coordinate_for(MapPoint {
        x: r.max_x(),
        y: r.max_y(),
    });
    let center = coordinate_for(MapPoint {
        x: r.x + r.width / 2.0,
        y: r.y + r.height / 2.0,
    });
    Region {
        center,
        latitude_delta: nw.latitude - se.latitude,
        longitude_delta: r.width / WORLD * 360.0,
    }
}

pub fn union(a: MapRect, b: MapRect) -> MapRect {
    if a.is_null() {
        return b;
    }
    if b.is_null() {
        return a;
    }
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    MapRect {
        x,
        y,
        width: a.max_x().max(b.max_x()) - x,
        height: a.max_y().max(b.max_y()) - y,
    }
}

pub fn intersection(a: MapRect, b: MapRect) -> MapRect {
    if a.is_null() || b.is_null() {
        return NULL;
    }
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let (mx, my) = (a.max_x().min(b.max_x()), a.max_y().min(b.max_y()));
    if mx < x || my < y {
        return NULL;
    }
    MapRect {
        x,
        y,
        width: mx - x,
        height: my - y,
    }
}

pub fn contains(r: MapRect, p: MapPoint) -> bool {
    !r.is_null() && p.x >= r.x && p.x < r.max_x() && p.y >= r.y && p.y < r.max_y()
}

pub(crate) fn coord_arg(m: &dyn Machine, first: usize) -> Coordinate {
    Coordinate {
        latitude: m.d(first),
        longitude: m.d(first + 1),
    }
}

pub(crate) fn map_rect_arg(m: &dyn Machine, first: usize) -> MapRect {
    MapRect {
        x: m.d(first),
        y: m.d(first + 1),
        width: m.d(first + 2),
        height: m.d(first + 3),
    }
}

pub(crate) fn region_arg(m: &dyn Machine, first: usize) -> Region {
    Region {
        center: coord_arg(m, first),
        latitude_delta: m.d(first + 2),
        longitude_delta: m.d(first + 3),
    }
}

pub(crate) fn ret_doubles(m: &mut dyn Machine, v: &[f64]) -> Result<()> {
    for (i, &d) in v.iter().enumerate() {
        m.set_d(i, d);
    }
    Ok(())
}

pub(crate) fn ret_region(m: &mut dyn Machine, r: Region) -> Result<()> {
    ret_doubles(
        m,
        &[
            r.center.latitude,
            r.center.longitude,
            r.latitude_delta,
            r.longitude_delta,
        ],
    )
}

pub(crate) fn ret_map_rect(m: &mut dyn Machine, r: MapRect) -> Result<()> {
    ret_doubles(m, &[r.x, r.y, r.width, r.height])
}

pub(crate) fn ret_coord(m: &mut dyn Machine, c: Coordinate) -> Result<()> {
    ret_doubles(m, &[c.latitude, c.longitude])
}

fn ret_bool(m: &mut dyn Machine, v: bool) -> Result<()> {
    m.set_x(0, v as u64);
    Ok(())
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_MKMapPointForCoordinate", |m| {
            let p = point_for(coord_arg(m, 0));
            ret_doubles(m, &[p.x, p.y])
        }),
        ("_MKCoordinateForMapPoint", |m| {
            let c = coordinate_for(MapPoint {
                x: m.d(0),
                y: m.d(1),
            });
            ret_coord(m, c)
        }),
        ("_MKMetersPerMapPointAtLatitude", |m| {
            let v = meters_per_map_point(m.d(0));
            ret_doubles(m, &[v])
        }),
        ("_MKMapPointsPerMeterAtLatitude", |m| {
            let v = 1.0 / meters_per_map_point(m.d(0));
            ret_doubles(m, &[v])
        }),
        ("_MKMetersBetweenMapPoints", |m| {
            let a = coordinate_for(MapPoint {
                x: m.d(0),
                y: m.d(1),
            });
            let b = coordinate_for(MapPoint {
                x: m.d(2),
                y: m.d(3),
            });
            ret_doubles(m, &[distance(a, b)])
        }),
        ("_MKCoordinateRegionMakeWithDistance", |m| {
            let r = region_with_distance(coord_arg(m, 0), m.d(2), m.d(3));
            ret_region(m, r)
        }),
        ("_MKCoordinateRegionForMapRect", |m| {
            let r = region_for_rect(map_rect_arg(m, 0));
            ret_region(m, r)
        }),
        ("_MKMapRectUnion", |m| {
            let r = union(map_rect_arg(m, 0), map_rect_arg(m, 4));
            ret_map_rect(m, r)
        }),
        ("_MKMapRectIntersection", |m| {
            let r = intersection(map_rect_arg(m, 0), map_rect_arg(m, 4));
            ret_map_rect(m, r)
        }),
        ("_MKMapRectIntersectsRect", |m| {
            let r = intersection(map_rect_arg(m, 0), map_rect_arg(m, 4));
            ret_bool(m, !r.is_null())
        }),
        ("_MKMapRectContainsPoint", |m| {
            let (r, x, y) = (map_rect_arg(m, 0), m.d(4), m.d(5));
            ret_bool(m, contains(r, MapPoint { x, y }))
        }),
        ("_MKMapRectContainsRect", |m| {
            let (a, b) = (map_rect_arg(m, 0), map_rect_arg(m, 4));
            ret_bool(m, contains_rect(a, b))
        }),
        ("_MKMapRectInset", |m| {
            let r = inset(map_rect_arg(m, 0), m.d(4), m.d(5));
            ret_map_rect(m, r)
        }),
        ("_MKMapRectOffset", |m| {
            let r = map_rect_arg(m, 0);
            let r = if r.is_null() {
                r
            } else {
                MapRect {
                    x: r.x + m.d(4),
                    y: r.y + m.d(5),
                    ..r
                }
            };
            ret_map_rect(m, r)
        }),
        ("_MKMapRectDivide", |m| {
            let (r, slice, rest, amount, edge) =
                (map_rect_arg(m, 0), m.x(0), m.x(1), m.d(4), m.x(2));
            let (a, b) = divide(r, amount, edge);
            for (ptr, v) in [(slice, a), (rest, b)] {
                if ptr != 0 {
                    for (i, d) in [v.x, v.y, v.width, v.height].into_iter().enumerate() {
                        // SAFETY: the app passes room for an MKMapRect.
                        unsafe { crate::mem::write(ptr + 8 * i as u64, d) };
                    }
                }
            }
            Ok(())
        }),
        ("_MKMapRectSpans180thMeridian", |m| {
            let r = map_rect_arg(m, 0);
            ret_bool(m, !r.is_null() && r.max_x() > WORLD)
        }),
        ("_MKMapRectRemainder", |m| {
            let r = remainder(map_rect_arg(m, 0));
            ret_map_rect(m, r)
        }),
        ("_MKRoadWidthAtZoomScale", |m| {
            // A main road's width on screen, in map points at that scale.
            let scale = m.d(0);
            let w = if scale > 0.0 { 6.0 / scale } else { 0.0 };
            ret_doubles(m, &[w])
        }),
        ("_MKStringFromMapPoint", |m| {
            let s = format!("{{{}, {}}}", m.d(0), m.d(1));
            m.set_x(0, crate::foundation::string(&s));
            Ok(())
        }),
        ("_MKStringFromMapSize", |m| {
            let s = format!("{{{}, {}}}", m.d(0), m.d(1));
            m.set_x(0, crate::foundation::string(&s));
            Ok(())
        }),
        ("_MKStringFromMapRect", |m| {
            let r = map_rect_arg(m, 0);
            let s = format!("{{{{{}, {}}}, {{{}, {}}}}}", r.x, r.y, r.width, r.height);
            m.set_x(0, crate::foundation::string(&s));
            Ok(())
        }),
    ]
}

/// Whether `b` lies within `a`.
pub fn contains_rect(a: MapRect, b: MapRect) -> bool {
    !a.is_null()
        && !b.is_null()
        && b.x >= a.x
        && b.y >= a.y
        && b.max_x() <= a.max_x()
        && b.max_y() <= a.max_y()
}

/// `r` shrunk by `dx` on its left and right and `dy` on its top and
/// bottom (grown, for negative ones), about its center.
pub fn inset(r: MapRect, dx: f64, dy: f64) -> MapRect {
    if r.is_null() {
        return r;
    }
    let (w, h) = (r.width - 2.0 * dx, r.height - 2.0 * dy);
    if w < 0.0 || h < 0.0 {
        return NULL;
    }
    MapRect {
        x: r.x + dx,
        y: r.y + dy,
        width: w,
        height: h,
    }
}

/// `r` cut `amount` from `edge` (`CGRectEdge`: min x, min y, max x, max
/// y): the slice, and what's left.
pub fn divide(r: MapRect, amount: f64, edge: u64) -> (MapRect, MapRect) {
    let amount = amount.max(0.0);
    match edge {
        0 => {
            let a = amount.min(r.width);
            (
                MapRect { width: a, ..r },
                MapRect {
                    x: r.x + a,
                    width: r.width - a,
                    ..r
                },
            )
        }
        1 => {
            let a = amount.min(r.height);
            (
                MapRect { height: a, ..r },
                MapRect {
                    y: r.y + a,
                    height: r.height - a,
                    ..r
                },
            )
        }
        2 => {
            let a = amount.min(r.width);
            (
                MapRect {
                    x: r.max_x() - a,
                    width: a,
                    ..r
                },
                MapRect {
                    width: r.width - a,
                    ..r
                },
            )
        }
        _ => {
            let a = amount.min(r.height);
            (
                MapRect {
                    y: r.max_y() - a,
                    height: a,
                    ..r
                },
                MapRect {
                    height: r.height - a,
                    ..r
                },
            )
        }
    }
}

/// The part of `r` past the world's right edge, moved to its left, or
/// null.
pub fn remainder(r: MapRect) -> MapRect {
    if r.is_null() || r.max_x() <= WORLD {
        return NULL;
    }
    let start = r.x.max(WORLD);
    MapRect {
        x: start - WORLD,
        y: r.y,
        width: r.max_x() - start,
        height: r.height,
    }
}

#[cfg(test)]
mod more_tests {
    use super::*;

    #[test]
    fn insets_divides_and_wraps() {
        let r = MapRect {
            x: 10.0,
            y: 10.0,
            width: 100.0,
            height: 50.0,
        };
        let i = inset(r, 10.0, -5.0);
        assert_eq!((i.x, i.y, i.width, i.height), (20.0, 5.0, 80.0, 60.0));
        assert!(inset(r, 60.0, 0.0).is_null());
        let (a, b) = divide(r, 30.0, 0);
        assert_eq!((a.width, b.x, b.width), (30.0, 40.0, 70.0));
        assert!(contains_rect(r, a) && contains_rect(r, b));
        let past = MapRect {
            x: WORLD - 10.0,
            y: 0.0,
            width: 30.0,
            height: 5.0,
        };
        let rest = remainder(past);
        assert_eq!((rest.x, rest.width), (0.0, 20.0));
        assert!(remainder(r).is_null());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() < eps
    }

    #[test]
    fn map_points_round_trip() {
        let c = Coordinate {
            latitude: 37.3349,
            longitude: -122.009,
        };
        let back = coordinate_for(point_for(c));
        assert!(close(back.latitude, c.latitude, 1e-9));
        assert!(close(back.longitude, c.longitude, 1e-9));
        let origin = point_for(Coordinate::default());
        assert!(close(origin.x, WORLD / 2.0, 1e-6));
        assert!(close(origin.y, WORLD / 2.0, 1e-6));
    }

    #[test]
    fn meters_per_point_at_the_equator() {
        assert!(close(meters_per_map_point(0.0), 0.149_291, 1e-6));
    }

    #[test]
    fn regions_from_distances_and_rects() {
        let c = Coordinate {
            latitude: 0.0,
            longitude: 10.0,
        };
        let r = region_with_distance(c, 111_319.49, 111_319.49);
        assert!(close(r.latitude_delta, 1.0, 1e-4));
        assert!(close(r.longitude_delta, 1.0, 1e-4));
        let back = region_for_rect(rect_for_region(r));
        assert!(close(back.center.longitude, 10.0, 1e-9));
        assert!(close(back.center.latitude, 0.0, 1e-9));
        assert!(close(back.longitude_delta, r.longitude_delta, 1e-9));
        assert!(close(back.latitude_delta, r.latitude_delta, 1e-6));
    }

    #[test]
    fn rect_set_operations() {
        let a = MapRect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
        let b = MapRect {
            x: 5.0,
            y: 5.0,
            width: 10.0,
            height: 10.0,
        };
        assert_eq!(
            intersection(a, b),
            MapRect {
                x: 5.0,
                y: 5.0,
                width: 5.0,
                height: 5.0
            }
        );
        assert_eq!(union(a, NULL), a);
        assert!(intersection(a, MapRect { x: 20.0, ..a }).is_null());
        assert!(contains(a, MapPoint { x: 0.0, y: 9.9 }));
        assert!(!contains(a, MapPoint { x: 10.0, y: 0.0 }));
    }
}
