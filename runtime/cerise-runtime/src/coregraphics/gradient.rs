//! CGGradient, and drawing it with `CGContextDrawLinearGradient` and
//! `CGContextDrawRadialGradient`. The evaluation here (where a point falls
//! along a gradient, and the colour there) is the one `CAGradientLayer`
//! draws with too.
//!
//! A gradient is an object, so `CFRetain`, `CFRelease` and Objective-C
//! memory management work on it, as for the other CG types here. Its
//! colours are blended with premultiplied alpha, as `CAGradientLayer`'s
//! are. The drawing fills the context's clip area; the geometry follows
//! the Core Graphics documentation for the two functions (an axial blend
//! between two points, and a blend between two circles, extended past
//! either end only when the options say so).

use cerise_abi::{HostFn, Machine, Result};

use super::color;
use crate::graphics::{Color, Point};
use crate::mem;
use crate::objc::{self, Class, Id, Payload};

/// `kCGGradientDrawsBeforeStartLocation`.
pub(crate) const BEFORE_START: u64 = 1;
/// `kCGGradientDrawsAfterEndLocation`.
pub(crate) const AFTER_END: u64 = 2;
/// Both: the end colours held flat beyond either end.
pub(crate) const EXTEND: u64 = BEFORE_START | AFTER_END;

#[derive(Default)]
struct GradientRef {
    /// Locations, ascending, with their colours.
    stops: Vec<(f64, Color)>,
}

impl Payload for GradientRef {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

crate::process_local! {
    static CLASS: crate::process::Cell<Class> = const { crate::process::Cell::new(0) };
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

/// A gradient with a retain count of one, or 0 with no colours.
fn new(colors: Vec<Color>, locations: Option<Vec<f64>>) -> Id {
    if colors.is_empty() {
        return 0;
    }
    let n = colors.len();
    let mut stops: Vec<(f64, Color)> = colors
        .into_iter()
        .enumerate()
        .map(|(i, c)| {
            let at = match &locations {
                Some(l) => l[i],
                None if n > 1 => i as f64 / (n - 1) as f64,
                None => 0.0,
            };
            (at, c)
        })
        .collect();
    stops.sort_by(|a, b| a.0.total_cmp(&b.0));
    let obj = objc::create_instance(CLASS.with(|c| c.get()));
    objc::payload(obj, |d: &mut GradientRef| d.stops = stops);
    obj
}

fn stops(obj: Id) -> Vec<(f64, Color)> {
    objc::try_payload(obj, |d: &mut GradientRef| d.stops.clone()).unwrap_or_default()
}

fn read_floats(ptr: u64, n: usize) -> Option<Vec<f64>> {
    if ptr == 0 {
        return None;
    }
    // SAFETY: the caller passes `n` CGFloats at `ptr`.
    Some(
        (0..n)
            .map(|i| unsafe { mem::read::<f64>(ptr + 8 * i as u64) })
            .collect(),
    )
}

/// `CGGradientCreateWithColors(space, colors, locations)`.
fn create_with_colors(m: &mut dyn Machine) -> Result<()> {
    let (array, locations) = (m.x(1), m.x(2));
    let colors: Vec<Color> = if array == 0 {
        Vec::new()
    } else {
        crate::foundation::collections::items(array)
            .into_iter()
            .map(|c| crate::uikit::style::any_color_value(c).unwrap_or_default())
            .collect()
    };
    let locations = read_floats(locations, colors.len());
    ret(m, new(colors, locations))
}

/// `CGGradientCreateWithColorComponents(space, components, locations,
/// count)`: each colour is the space's components then alpha.
fn create_with_components(m: &mut dyn Machine) -> Result<()> {
    let (space, components, locations, count) = (m.x(0), m.x(1), m.x(2), m.x(3) as usize);
    let per = color::components_of(space) + 1;
    let Some(values) = read_floats(components, count * per) else {
        return ret(m, 0);
    };
    let colors = values
        .chunks_exact(per)
        .map(|c| match c {
            [w, a] => Color::rgba(*w, *w, *w, *a),
            [r, g, b, a, ..] => Color::rgba(*r, *g, *b, *a),
            _ => Color::default(),
        })
        .collect();
    let locations = read_floats(locations, count);
    ret(m, new(colors, locations))
}

/// Where a parameter `t` falls, given the extension options: `None` when
/// the gradient doesn't reach there, else `t` clamped to the stops' range.
fn extend(t: f64, options: u64) -> Option<f64> {
    if t < 0.0 {
        (options & BEFORE_START != 0).then_some(0.0)
    } else if t > 1.0 {
        (options & AFTER_END != 0).then_some(1.0)
    } else {
        Some(t)
    }
}

/// The parameter of `p` along the axis from `s` to `e`.
pub(crate) fn linear_t(p: Point, s: Point, e: Point, options: u64) -> Option<f64> {
    let (dx, dy) = (e.x - s.x, e.y - s.y);
    let len2 = dx * dx + dy * dy;
    if len2 == 0.0 {
        return None;
    }
    extend(((p.x - s.x) * dx + (p.y - s.y) * dy) / len2, options)
}

/// The parameter of `p` for the blend between the circle `(c0, r0)` at 0
/// and `(c1, r1)` at 1: the largest `t` whose circle, of non-negative
/// radius, passes through `p`, among those the options let it draw.
pub(crate) fn radial_t(
    p: Point,
    c0: Point,
    r0: f64,
    c1: Point,
    r1: f64,
    options: u64,
) -> Option<f64> {
    // |p - c(t)| = r(t), with c(t) = c0 + t (c1 - c0), r(t) = r0 + t (r1 - r0):
    // a t^2 - 2 b t + c = 0.
    let (cdx, cdy, dr) = (c1.x - c0.x, c1.y - c0.y, r1 - r0);
    let (pdx, pdy) = (p.x - c0.x, p.y - c0.y);
    let a = cdx * cdx + cdy * cdy - dr * dr;
    let b = pdx * cdx + pdy * cdy + r0 * dr;
    let c = pdx * pdx + pdy * pdy - r0 * r0;
    let candidates: Vec<f64> = if a.abs() < 1e-12 {
        if b == 0.0 {
            return None;
        }
        vec![c / (2.0 * b)]
    } else {
        let disc = b * b - a * c;
        if disc < 0.0 {
            return None;
        }
        let root = disc.sqrt();
        let (t1, t2) = ((b + root) / a, (b - root) / a);
        vec![t1.max(t2), t1.min(t2)]
    };
    candidates
        .into_iter()
        .filter(|t| r0 + t * dr >= 0.0)
        .find_map(|t| extend(t, options))
}

/// The parameter of `p` going clockwise (y down) around `center`, a full
/// turn from the direction `start` (radians) being 1.
pub(crate) fn conic_t(p: Point, center: Point, start: f64) -> f64 {
    let angle = (p.y - center.y).atan2(p.x - center.x) - start;
    (angle / std::f64::consts::TAU).rem_euclid(1.0)
}

/// The colour at `t` along the axis, interpolated with premultiplied alpha
/// (so a stop at `transparent` fades rather than greys), as straight RGBA.
pub(crate) fn color_at(stops: &[(f64, Color)], t: f64) -> [f64; 4] {
    let pm = |c: Color| [c.r * c.a, c.g * c.a, c.b * c.a, c.a];
    let first = stops[0];
    let last = stops[stops.len() - 1];
    let v = if t <= first.0 {
        pm(first.1)
    } else if t >= last.0 {
        pm(last.1)
    } else {
        let i = stops.iter().rposition(|s| s.0 <= t).unwrap_or(0);
        let (a, b) = (stops[i], stops[(i + 1).min(stops.len() - 1)]);
        let span = b.0 - a.0;
        let f = if span > 0.0 { (t - a.0) / span } else { 1.0 };
        let (pa, pb) = (pm(a.1), pm(b.1));
        [0, 1, 2, 3].map(|k| pa[k] + (pb[k] - pa[k]) * f)
    };
    if v[3] <= 0.0 {
        [0.0; 4]
    } else {
        [v[0] / v[3], v[1] / v[3], v[2] / v[3], v[3]]
    }
}

fn draw(ctx: Id, gradient: Id, param: impl Fn(Point) -> Option<f64>) {
    let stops = stops(gradient);
    if stops.is_empty() {
        return;
    }
    let shade = |p: Point| param(p).map(|t| color_at(&stops, t));
    super::context::with(ctx, |d| d.paint_shading(&shade));
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CGGradientCreateWithColors", create_with_colors),
        (
            "_CGGradientCreateWithColorComponents",
            create_with_components,
        ),
        ("_CGGradientRetain", |m| {
            let obj = m.x(0);
            if obj != 0 {
                objc::retain(obj);
            }
            ret(m, obj)
        }),
        ("_CGGradientRelease", |m| {
            let obj = m.x(0);
            if obj != 0 {
                objc::release(m, obj)?;
            }
            Ok(())
        }),
        ("_CGGradientGetTypeID", |m| ret(m, 61)),
        ("_CGContextDrawLinearGradient", |m| {
            let (ctx, gradient, options) = (m.x(0), m.x(1), m.x(2));
            let s = Point {
                x: m.d(0),
                y: m.d(1),
            };
            let e = Point {
                x: m.d(2),
                y: m.d(3),
            };
            draw(ctx, gradient, |p| linear_t(p, s, e, options));
            Ok(())
        }),
        ("_CGContextDrawRadialGradient", |m| {
            let (ctx, gradient, options) = (m.x(0), m.x(1), m.x(2));
            let c0 = Point {
                x: m.d(0),
                y: m.d(1),
            };
            let r0 = m.d(2);
            let c1 = Point {
                x: m.d(3),
                y: m.d(4),
            };
            let r1 = m.d(5);
            draw(ctx, gradient, |p| radial_t(p, c0, r0, c1, r1, options));
            Ok(())
        }),
    ]
}

pub(crate) fn setup(nsobject: Class) {
    let cls = objc::define_class("CGGradient", Some(nsobject), true);
    CLASS.with(|c| c.set(cls));
}

#[cfg(test)]
mod tests {
    use super::*;

    const O: Point = Point { x: 0.0, y: 0.0 };

    #[test]
    fn a_linear_gradient_runs_along_its_axis() {
        let e = Point { x: 10.0, y: 0.0 };
        assert_eq!(linear_t(Point { x: 5.0, y: 7.0 }, O, e, 0), Some(0.5));
        assert_eq!(linear_t(Point { x: -1.0, y: 0.0 }, O, e, 0), None);
        assert_eq!(
            linear_t(Point { x: -1.0, y: 0.0 }, O, e, BEFORE_START),
            Some(0.0)
        );
        assert_eq!(
            linear_t(Point { x: 11.0, y: 0.0 }, O, e, AFTER_END),
            Some(1.0)
        );
    }

    #[test]
    fn a_radial_gradient_between_concentric_circles() {
        // From radius 0 to radius 10 about the origin: t is distance / 10.
        let t = radial_t(Point { x: 3.0, y: 4.0 }, O, 0.0, O, 10.0, 0).unwrap();
        assert!((t - 0.5).abs() < 1e-9);
        assert_eq!(
            radial_t(Point { x: 30.0, y: 0.0 }, O, 0.0, O, 10.0, 0),
            None
        );
        assert_eq!(
            radial_t(Point { x: 30.0, y: 0.0 }, O, 0.0, O, 10.0, AFTER_END),
            Some(1.0)
        );
    }

    #[test]
    fn a_radial_gradient_between_offset_circles() {
        // Circle (0,0) r=1 to circle (10,0) r=1, a tube. Two circles pass
        // through (5, 0.5), centred 5 -/+ sqrt(0.75) along; the later wins.
        let c1 = Point { x: 10.0, y: 0.0 };
        let t = radial_t(Point { x: 5.0, y: 0.5 }, O, 1.0, c1, 1.0, 0).unwrap();
        assert!((t - (5.0 + 0.75f64.sqrt()) / 10.0).abs() < 1e-9, "{t}");
    }
}
