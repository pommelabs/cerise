//! CoreGraphics geometry functions. `CGRect` arguments and results are
//! homogeneous floating-point aggregates, so they travel in `d` registers.

use cerise_abi::{Machine, Result};

pub mod bitmap;
pub mod color;
pub mod context;
pub mod gradient;
pub mod path;
pub mod pdf;

use crate::graphics::Rect;
use crate::uikit::{rect_arg, ret_rect};

fn ret_f(m: &mut dyn Machine, v: f64) -> Result<()> {
    m.set_d(0, v);
    Ok(())
}

macro_rules! rect_getter {
    ($name:ident, |$r:ident| $e:expr) => {
        pub(crate) fn $name(m: &mut dyn Machine) -> Result<()> {
            let $r = rect_arg(m, 0).standardized();
            ret_f(m, $e)
        }
    };
}

rect_getter!(get_min_x, |r| r.x);
rect_getter!(get_min_y, |r| r.y);
rect_getter!(get_max_x, |r| r.max_x());
rect_getter!(get_max_y, |r| r.max_y());
rect_getter!(get_mid_x, |r| r.x + r.width / 2.0);
rect_getter!(get_mid_y, |r| r.y + r.height / 2.0);
rect_getter!(get_width, |r| r.width);
rect_getter!(get_height, |r| r.height);

pub(crate) fn inset(m: &mut dyn Machine) -> Result<()> {
    let r = rect_arg(m, 0).standardized();
    let (dx, dy) = (m.d(4), m.d(5));
    let out = Rect::new(r.x + dx, r.y + dy, r.width - 2.0 * dx, r.height - 2.0 * dy);
    if out.width < 0.0 || out.height < 0.0 {
        return ret_rect(m, NULL);
    }
    ret_rect(m, out)
}

pub(crate) fn equal_to_rect(m: &mut dyn Machine) -> Result<()> {
    let a = rect_arg(m, 0).standardized();
    let b = rect_arg(m, 4).standardized();
    m.set_x(0, (a == b) as u64);
    Ok(())
}

/// `CGRectNull`: the empty rectangle at infinity.
pub const NULL: Rect = Rect::new(f64::INFINITY, f64::INFINITY, 0.0, 0.0);
/// `CGRectInfinite`.
pub const INFINITE: Rect = Rect::new(
    -8.988_465_674_311_579e307,
    -8.988_465_674_311_579e307,
    f64::MAX,
    f64::MAX,
);

fn ret_bool(m: &mut dyn Machine, v: bool) -> Result<()> {
    m.set_x(0, v as u64);
    Ok(())
}

fn is_null(r: Rect) -> bool {
    r.x.is_infinite() || r.y.is_infinite()
}

fn is_empty(r: Rect) -> bool {
    is_null(r) || r.width == 0.0 || r.height == 0.0
}

fn intersection(a: Rect, b: Rect) -> Rect {
    let (a, b) = (a.standardized(), b.standardized());
    if is_null(a) || is_null(b) {
        return NULL;
    }
    let (x0, y0) = (a.x.max(b.x), a.y.max(b.y));
    let (x1, y1) = (a.max_x().min(b.max_x()), a.max_y().min(b.max_y()));
    if x1 < x0 || y1 < y0 {
        return NULL;
    }
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

fn union(a: Rect, b: Rect) -> Rect {
    let (a, b) = (a.standardized(), b.standardized());
    if is_null(a) {
        return b;
    }
    if is_null(b) {
        return a;
    }
    let (x0, y0) = (a.x.min(b.x), a.y.min(b.y));
    let (x1, y1) = (a.max_x().max(b.max_x()), a.max_y().max(b.max_y()));
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

fn contains_point(r: Rect, x: f64, y: f64) -> bool {
    let r = r.standardized();
    !is_null(r) && x >= r.x && x < r.max_x() && y >= r.y && y < r.max_y()
}

/// `CGAffineTransform`, `{a, b, c, d, tx, ty}`. At 48 bytes it is passed by
/// reference and returned through `x8`.
type Transform = [f64; 6];

const IDENTITY: Transform = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

fn read_t(p: u64) -> Transform {
    // SAFETY: the caller passes a pointer to a CGAffineTransform.
    std::array::from_fn(|i| unsafe { crate::mem::read(p + 8 * i as u64) })
}

fn ret_t(m: &mut dyn Machine, t: Transform) -> Result<()> {
    let out = m.x(8);
    for (i, v) in t.into_iter().enumerate() {
        // SAFETY: the caller passes room for a CGAffineTransform in x8.
        unsafe { crate::mem::write(out + 8 * i as u64, v) };
    }
    Ok(())
}

/// `t1` then `t2`.
fn concat(t1: Transform, t2: Transform) -> Transform {
    let [a, b, c, d, tx, ty] = t1;
    let [a2, b2, c2, d2, tx2, ty2] = t2;
    [
        a * a2 + b * c2,
        a * b2 + b * d2,
        c * a2 + d * c2,
        c * b2 + d * d2,
        tx * a2 + ty * c2 + tx2,
        tx * b2 + ty * d2 + ty2,
    ]
}

fn apply(t: Transform, x: f64, y: f64) -> (f64, f64) {
    let [a, b, c, d, tx, ty] = t;
    (a * x + c * y + tx, b * x + d * y + ty)
}

fn scale(sx: f64, sy: f64) -> Transform {
    [sx, 0.0, 0.0, sy, 0.0, 0.0]
}

fn translation(tx: f64, ty: f64) -> Transform {
    [1.0, 0.0, 0.0, 1.0, tx, ty]
}

fn rotation(angle: f64) -> Transform {
    let (s, c) = angle.sin_cos();
    [c, s, -s, c, 0.0, 0.0]
}

fn apply_rect(t: Transform, r: Rect) -> Rect {
    let r = r.standardized();
    if is_null(r) {
        return r;
    }
    let corners = [
        apply(t, r.x, r.y),
        apply(t, r.max_x(), r.y),
        apply(t, r.x, r.max_y()),
        apply(t, r.max_x(), r.max_y()),
    ];
    let x0 = corners.iter().map(|c| c.0).fold(f64::INFINITY, f64::min);
    let y0 = corners.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
    let x1 = corners
        .iter()
        .map(|c| c.0)
        .fold(f64::NEG_INFINITY, f64::max);
    let y1 = corners
        .iter()
        .map(|c| c.1)
        .fold(f64::NEG_INFINITY, f64::max);
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

/// `CGRectDivide(rect, &slice, &remainder, amount, edge)`.
fn divide(m: &mut dyn Machine) -> Result<()> {
    let r = rect_arg(m, 0).standardized();
    let (slice_p, rem_p, amount, edge) = (m.x(0), m.x(1), m.d(4).max(0.0), m.x(2) as u32);
    let (slice, rem) = match edge {
        // CGRectMinXEdge
        0 => {
            let a = amount.min(r.width);
            (
                Rect::new(r.x, r.y, a, r.height),
                Rect::new(r.x + a, r.y, r.width - a, r.height),
            )
        }
        // CGRectMinYEdge
        1 => {
            let a = amount.min(r.height);
            (
                Rect::new(r.x, r.y, r.width, a),
                Rect::new(r.x, r.y + a, r.width, r.height - a),
            )
        }
        // CGRectMaxXEdge
        2 => {
            let a = amount.min(r.width);
            (
                Rect::new(r.max_x() - a, r.y, a, r.height),
                Rect::new(r.x, r.y, r.width - a, r.height),
            )
        }
        _ => {
            let a = amount.min(r.height);
            (
                Rect::new(r.x, r.max_y() - a, r.width, a),
                Rect::new(r.x, r.y, r.width, r.height - a),
            )
        }
    };
    for (p, v) in [(slice_p, slice), (rem_p, rem)] {
        if p != 0 {
            for (i, f) in [v.x, v.y, v.width, v.height].into_iter().enumerate() {
                // SAFETY: the caller passes CGRect pointers (or NULL).
                unsafe { crate::mem::write(p + 8 * i as u64, f) };
            }
        }
    }
    Ok(())
}

pub(crate) fn functions() -> Vec<(&'static str, cerise_abi::HostFn)> {
    vec![
        ("_CGRectOffset", |m| {
            let r = rect_arg(m, 0);
            if is_null(r) {
                return ret_rect(m, r);
            }
            let (dx, dy) = (m.d(4), m.d(5));
            ret_rect(m, r.standardized().offset(dx, dy))
        }),
        ("_CGRectIsEmpty", |m| {
            let r = rect_arg(m, 0);
            ret_bool(m, is_empty(r))
        }),
        ("_CGRectIsNull", |m| {
            let r = rect_arg(m, 0);
            ret_bool(m, is_null(r))
        }),
        ("_CGRectIsInfinite", |m| {
            let r = rect_arg(m, 0);
            ret_bool(m, r == INFINITE)
        }),
        ("_CGRectStandardize", |m| {
            let r = rect_arg(m, 0).standardized();
            ret_rect(m, r)
        }),
        ("_CGRectIntegral", |m| {
            let r = rect_arg(m, 0).standardized();
            if is_null(r) {
                return ret_rect(m, r);
            }
            let (x0, y0) = (r.x.floor(), r.y.floor());
            let (x1, y1) = (r.max_x().ceil(), r.max_y().ceil());
            ret_rect(m, Rect::new(x0, y0, x1 - x0, y1 - y0))
        }),
        ("_CGRectIntersection", |m| {
            let r = intersection(rect_arg(m, 0), rect_arg(m, 4));
            ret_rect(m, r)
        }),
        ("_CGRectIntersectsRect", |m| {
            let r = intersection(rect_arg(m, 0), rect_arg(m, 4));
            ret_bool(m, !is_null(r))
        }),
        ("_CGRectUnion", |m| {
            let r = union(rect_arg(m, 0), rect_arg(m, 4));
            ret_rect(m, r)
        }),
        ("_CGRectContainsPoint", |m| {
            let (r, x, y) = (rect_arg(m, 0), m.d(4), m.d(5));
            ret_bool(m, contains_point(r, x, y))
        }),
        ("_CGRectContainsRect", |m| {
            let (a, b) = (rect_arg(m, 0), rect_arg(m, 4));
            ret_bool(m, !is_null(b) && union(a, b) == a.standardized())
        }),
        ("_CGRectDivide", divide),
        ("_CGPointEqualToPoint", |m| {
            let v = m.d(0) == m.d(2) && m.d(1) == m.d(3);
            ret_bool(m, v)
        }),
        ("_CGSizeEqualToSize", |m| {
            let v = m.d(0) == m.d(2) && m.d(1) == m.d(3);
            ret_bool(m, v)
        }),
        ("_CGAffineTransformMake", |m| {
            let t = [m.d(0), m.d(1), m.d(2), m.d(3), m.d(4), m.d(5)];
            ret_t(m, t)
        }),
        ("_CGAffineTransformMakeScale", |m| {
            let t = scale(m.d(0), m.d(1));
            ret_t(m, t)
        }),
        ("_CGAffineTransformMakeTranslation", |m| {
            let t = translation(m.d(0), m.d(1));
            ret_t(m, t)
        }),
        ("_CGAffineTransformMakeRotation", |m| {
            let t = rotation(m.d(0));
            ret_t(m, t)
        }),
        ("_CGAffineTransformScale", |m| {
            let t = concat(scale(m.d(0), m.d(1)), read_t(m.x(0)));
            ret_t(m, t)
        }),
        ("_CGAffineTransformTranslate", |m| {
            let t = concat(translation(m.d(0), m.d(1)), read_t(m.x(0)));
            ret_t(m, t)
        }),
        ("_CGAffineTransformRotate", |m| {
            let t = concat(rotation(m.d(0)), read_t(m.x(0)));
            ret_t(m, t)
        }),
        ("_CGAffineTransformConcat", |m| {
            let t = concat(read_t(m.x(0)), read_t(m.x(1)));
            ret_t(m, t)
        }),
        ("_CGAffineTransformInvert", |m| {
            let t = read_t(m.x(0));
            let [a, b, c, d, tx, ty] = t;
            let det = a * d - b * c;
            if det == 0.0 {
                // A singular transform comes back unchanged.
                return ret_t(m, t);
            }
            let (ia, ib, ic, id) = (d / det, -b / det, -c / det, a / det);
            ret_t(
                m,
                [ia, ib, ic, id, -(tx * ia + ty * ic), -(tx * ib + ty * id)],
            )
        }),
        ("_CGAffineTransformIsIdentity", |m| {
            let t = read_t(m.x(0));
            ret_bool(m, t == IDENTITY)
        }),
        ("_CGAffineTransformEqualToTransform", |m| {
            let v = read_t(m.x(0)) == read_t(m.x(1));
            ret_bool(m, v)
        }),
        ("_CGPointApplyAffineTransform", |m| {
            let (x, y) = apply(read_t(m.x(0)), m.d(0), m.d(1));
            m.set_d(0, x);
            m.set_d(1, y);
            Ok(())
        }),
        ("_CGSizeApplyAffineTransform", |m| {
            let [a, b, c, d, _, _] = read_t(m.x(0));
            let (w, h) = (m.d(0), m.d(1));
            m.set_d(0, a * w + c * h);
            m.set_d(1, b * w + d * h);
            Ok(())
        }),
        ("_CGRectApplyAffineTransform", |m| {
            let r = apply_rect(read_t(m.x(0)), rect_arg(m, 0));
            ret_rect(m, r)
        }),
    ]
}

/// `CGAffineTransformIdentity`'s storage.
pub(crate) fn identity_data() -> u64 {
    let p = crate::mem::leak(48);
    for (i, v) in IDENTITY.into_iter().enumerate() {
        // SAFETY: fresh 48-byte allocation.
        unsafe { crate::mem::write(p + 8 * i as u64, v) };
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transforms_compose_like_core_graphics() {
        // Scaling then translating: translate's offset isn't scaled.
        let t = concat(scale(2.0, 2.0), translation(10.0, 0.0));
        assert_eq!(apply(t, 1.0, 1.0), (12.0, 2.0));
        // CGAffineTransformTranslate(scale) translates in scaled space.
        let t = concat(translation(10.0, 0.0), scale(2.0, 2.0));
        assert_eq!(apply(t, 0.0, 0.0), (20.0, 0.0));
    }

    #[test]
    fn rect_set_operations() {
        let a = Rect::new(0.0, 0.0, 10.0, 10.0);
        let b = Rect::new(5.0, 5.0, 10.0, 10.0);
        assert_eq!(intersection(a, b), Rect::new(5.0, 5.0, 5.0, 5.0));
        assert_eq!(union(a, b), Rect::new(0.0, 0.0, 15.0, 15.0));
        assert!(is_null(intersection(a, Rect::new(20.0, 0.0, 1.0, 1.0))));
        assert!(contains_point(a, 0.0, 0.0) && !contains_point(a, 10.0, 5.0));
    }
}
