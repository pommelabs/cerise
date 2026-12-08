//! CGPath and CGMutablePath: paths are objects whose payload is a list of
//! elements in user-space points.

use std::f64::consts::{FRAC_PI_2, PI};

use cerise_abi::{HostFn, Machine, Result};

use crate::graphics::{PathEl, Point, Rect};
use crate::mem;
use crate::objc::{self, Class, Id, Payload};
use crate::uikit::{rect_arg, ret_rect};

#[derive(Default, Clone)]
pub struct PathData {
    pub els: Vec<PathEl>,
    /// Where the current subpath started, for `Close`.
    pub(crate) start: Option<Point>,
    pub(crate) current: Option<Point>,
}

impl Payload for PathData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl PathData {
    pub(crate) fn move_to(&mut self, p: Point) {
        self.els.push(PathEl::MoveTo(p));
        self.start = Some(p);
        self.current = Some(p);
    }

    /// Adds a line, or starts a subpath there if there is none.
    pub(crate) fn line_to(&mut self, p: Point) {
        if self.current.is_none() {
            return self.move_to(p);
        }
        self.els.push(PathEl::LineTo(p));
        self.current = Some(p);
    }

    pub(crate) fn quad_to(&mut self, a: Point, p: Point) {
        if self.current.is_none() {
            self.move_to(a);
        }
        self.els.push(PathEl::QuadTo(a, p));
        self.current = Some(p);
    }

    pub(crate) fn cubic_to(&mut self, a: Point, b: Point, p: Point) {
        if self.current.is_none() {
            self.move_to(a);
        }
        self.els.push(PathEl::CubicTo(a, b, p));
        self.current = Some(p);
    }

    pub(crate) fn close(&mut self) {
        if self.current.is_some() {
            self.els.push(PathEl::Close);
            self.current = self.start;
        }
    }

    /// An arc of the circle at `c` with radius `r` from `a0` to `a1`
    /// radians, as cubic segments of at most a quarter turn. `clockwise`
    /// is in a y-down space, as UIKit draws.
    pub(crate) fn arc(&mut self, t: &Affine, c: Point, r: f64, a0: f64, a1: f64, clockwise: bool) {
        // CGPathAddArc's `clockwise` is in a flipped (y-up) sense: in UIKit's
        // y-down space a clockwise arc runs through decreasing angles.
        let mut sweep = a1 - a0;
        if clockwise {
            if sweep > 0.0 {
                sweep -= 2.0 * PI * (sweep / (2.0 * PI)).ceil();
            }
        } else if sweep < 0.0 {
            sweep += 2.0 * PI * (-sweep / (2.0 * PI)).ceil();
        }
        let pt = |a: f64| Point {
            x: c.x + r * a.cos(),
            y: c.y + r * a.sin(),
        };
        let first = t.apply(pt(a0));
        if self.current.is_some() {
            self.line_to(first);
        } else {
            self.move_to(first);
        }
        let n = ((sweep.abs() / FRAC_PI_2).ceil() as usize).max(1);
        let step = sweep / n as f64;
        let k = 4.0 / 3.0 * (step / 4.0).tan();
        let mut a = a0;
        for _ in 0..n {
            let b = a + step;
            let (p0, p3) = (pt(a), pt(b));
            let c1 = Point {
                x: p0.x - k * r * a.sin(),
                y: p0.y + k * r * a.cos(),
            };
            let c2 = Point {
                x: p3.x + k * r * b.sin(),
                y: p3.y - k * r * b.cos(),
            };
            self.cubic_to(t.apply(c1), t.apply(c2), t.apply(p3));
            a = b;
        }
    }

    pub(crate) fn add_rect(&mut self, t: &Affine, r: Rect) {
        self.move_to(t.apply(Point { x: r.x, y: r.y }));
        self.line_to(t.apply(Point {
            x: r.max_x(),
            y: r.y,
        }));
        self.line_to(t.apply(Point {
            x: r.max_x(),
            y: r.max_y(),
        }));
        self.line_to(t.apply(Point {
            x: r.x,
            y: r.max_y(),
        }));
        self.close();
    }

    pub(crate) fn add_ellipse(&mut self, t: &Affine, r: Rect) {
        let (cx, cy) = (r.x + r.width / 2.0, r.y + r.height / 2.0);
        let scale = Affine([r.width / 2.0, 0.0, 0.0, r.height / 2.0, cx, cy]);
        let t = scale.then(t);
        // Core Graphics draws ellipses clockwise from the right.
        self.arc(&t, Point::default(), 1.0, 0.0, 2.0 * PI, false);
        self.close();
    }

    pub(crate) fn add_rounded_rect(&mut self, t: &Affine, r: Rect, rx: f64, ry: f64) {
        let rx = rx.clamp(0.0, r.width / 2.0);
        let ry = ry.clamp(0.0, r.height / 2.0);
        if rx == 0.0 || ry == 0.0 {
            return self.add_rect(t, r);
        }
        let corner = |cx: f64, cy: f64| Affine([rx, 0.0, 0.0, ry, cx, cy]).then(t);
        let o = Point::default();
        self.move_to(t.apply(Point {
            x: r.x + rx,
            y: r.y,
        }));
        self.line_to(t.apply(Point {
            x: r.max_x() - rx,
            y: r.y,
        }));
        self.arc(
            &corner(r.max_x() - rx, r.y + ry),
            o,
            1.0,
            -FRAC_PI_2,
            0.0,
            false,
        );
        self.line_to(t.apply(Point {
            x: r.max_x(),
            y: r.max_y() - ry,
        }));
        self.arc(
            &corner(r.max_x() - rx, r.max_y() - ry),
            o,
            1.0,
            0.0,
            FRAC_PI_2,
            false,
        );
        self.line_to(t.apply(Point {
            x: r.x + rx,
            y: r.max_y(),
        }));
        self.arc(
            &corner(r.x + rx, r.max_y() - ry),
            o,
            1.0,
            FRAC_PI_2,
            PI,
            false,
        );
        self.line_to(t.apply(Point {
            x: r.x,
            y: r.y + ry,
        }));
        self.arc(&corner(r.x + rx, r.y + ry), o, 1.0, PI, 1.5 * PI, false);
        self.close();
    }

    /// The bounds of every point, control points included.
    pub(crate) fn bounds(&self, controls: bool) -> Rect {
        let mut pts = Vec::new();
        for el in &self.els {
            match *el {
                PathEl::MoveTo(p) | PathEl::LineTo(p) => pts.push(p),
                PathEl::QuadTo(a, p) => {
                    if controls {
                        pts.push(a);
                    }
                    pts.push(p);
                }
                PathEl::CubicTo(a, b, p) => {
                    if controls {
                        pts.extend([a, b]);
                    }
                    pts.push(p);
                }
                PathEl::Close => {}
            }
        }
        if !controls {
            pts = self.flatten().into_iter().flatten().collect();
        }
        if pts.is_empty() {
            return super::NULL;
        }
        let x0 = pts.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let y0 = pts.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        let x1 = pts.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        let y1 = pts.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
        Rect::new(x0, y0, x1 - x0, y1 - y0)
    }

    /// The path as closed polygons.
    pub fn flatten(&self) -> Vec<Vec<Point>> {
        let mut out: Vec<Vec<Point>> = Vec::new();
        let mut cur = Point::default();
        for el in &self.els {
            match *el {
                PathEl::MoveTo(p) => {
                    out.push(vec![p]);
                    cur = p;
                }
                PathEl::LineTo(p) => {
                    if out.is_empty() {
                        out.push(vec![cur]);
                    }
                    out.last_mut().unwrap().push(p);
                    cur = p;
                }
                PathEl::QuadTo(a, p) => {
                    for i in 1..=16 {
                        let t = i as f64 / 16.0;
                        let u = 1.0 - t;
                        let q = Point {
                            x: u * u * cur.x + 2.0 * u * t * a.x + t * t * p.x,
                            y: u * u * cur.y + 2.0 * u * t * a.y + t * t * p.y,
                        };
                        if out.is_empty() {
                            out.push(vec![cur]);
                        }
                        out.last_mut().unwrap().push(q);
                    }
                    cur = p;
                }
                PathEl::CubicTo(a, b, p) => {
                    for i in 1..=16 {
                        let t = i as f64 / 16.0;
                        let u = 1.0 - t;
                        let q = Point {
                            x: u * u * u * cur.x
                                + 3.0 * u * u * t * a.x
                                + 3.0 * u * t * t * b.x
                                + t * t * t * p.x,
                            y: u * u * u * cur.y
                                + 3.0 * u * u * t * a.y
                                + 3.0 * u * t * t * b.y
                                + t * t * t * p.y,
                        };
                        if out.is_empty() {
                            out.push(vec![cur]);
                        }
                        out.last_mut().unwrap().push(q);
                    }
                    cur = p;
                }
                PathEl::Close => {}
            }
        }
        out
    }

    /// Whether `p` is inside, by the winding or even-odd rule.
    pub(crate) fn contains(&self, p: Point, even_odd: bool) -> bool {
        let mut winding = 0i32;
        for poly in self.flatten() {
            for i in 0..poly.len() {
                let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                if (a.y <= p.y) != (b.y <= p.y) {
                    let x = a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x);
                    if x > p.x {
                        winding += if b.y > a.y { 1 } else { -1 };
                    }
                }
            }
        }
        if even_odd {
            winding % 2 != 0
        } else {
            winding != 0
        }
    }
}

/// A `CGAffineTransform`, `{a, b, c, d, tx, ty}`.
#[derive(Clone, Copy)]
pub(crate) struct Affine(pub [f64; 6]);

impl Affine {
    pub(crate) const IDENTITY: Affine = Affine([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    pub(crate) fn scale(sx: f64, sy: f64) -> Affine {
        Affine([sx, 0.0, 0.0, sy, 0.0, 0.0])
    }

    pub(crate) fn translation(tx: f64, ty: f64) -> Affine {
        Affine([1.0, 0.0, 0.0, 1.0, tx, ty])
    }

    /// A rotation by `angle` radians (clockwise with y down).
    pub(crate) fn rotation(angle: f64) -> Affine {
        let (s, c) = angle.sin_cos();
        Affine([c, s, -s, c, 0.0, 0.0])
    }

    /// The transform at `p`, or the identity for NULL.
    pub(crate) fn at(p: u64) -> Affine {
        if p == 0 {
            return Self::IDENTITY;
        }
        // SAFETY: the caller passes a CGAffineTransform pointer.
        Affine(std::array::from_fn(|i| unsafe {
            mem::read(p + 8 * i as u64)
        }))
    }

    pub(crate) fn apply(&self, p: Point) -> Point {
        let [a, b, c, d, tx, ty] = self.0;
        Point {
            x: a * p.x + c * p.y + tx,
            y: b * p.x + d * p.y + ty,
        }
    }

    /// The inverse transform, or `None` when it squashes the plane flat.
    pub(crate) fn inverted(&self) -> Option<Affine> {
        let [a, b, c, d, tx, ty] = self.0;
        let det = a * d - b * c;
        if det == 0.0 || !det.is_finite() {
            return None;
        }
        let (ia, ib, ic, id) = (d / det, -b / det, -c / det, a / det);
        Some(Affine([
            ia,
            ib,
            ic,
            id,
            -(tx * ia + ty * ic),
            -(tx * ib + ty * id),
        ]))
    }

    /// `self` then `next`.
    pub(crate) fn then(&self, next: &Affine) -> Affine {
        let [a, b, c, d, tx, ty] = self.0;
        let [a2, b2, c2, d2, tx2, ty2] = next.0;
        Affine([
            a * a2 + b * c2,
            a * b2 + b * d2,
            c * a2 + d * c2,
            c * b2 + d * d2,
            tx * a2 + ty * c2 + tx2,
            tx * b2 + ty * d2 + ty2,
        ])
    }
}

crate::process_local! {
    static CLASS: crate::process::Cell<Class> = const { crate::process::Cell::new(0) };
}

/// Makes a path object with a retain count of one.
/// The outline of a stroke `width` wide: one closed rectangle around each
/// straight piece of the flattened path. Joins and caps are left out, so
/// the area is slightly smaller than the real stroke's at corners and ends.
pub(crate) fn stroked(d: &PathData, width: f64) -> PathData {
    let mut out = PathData::default();
    let h = width / 2.0;
    for line in d.flatten() {
        for pair in line.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let len = (dx * dx + dy * dy).sqrt();
            if len == 0.0 {
                continue;
            }
            let (nx, ny) = (-dy / len * h, dx / len * h);
            out.move_to(Point {
                x: a.x + nx,
                y: a.y + ny,
            });
            out.line_to(Point {
                x: b.x + nx,
                y: b.y + ny,
            });
            out.line_to(Point {
                x: b.x - nx,
                y: b.y - ny,
            });
            out.line_to(Point {
                x: a.x - nx,
                y: a.y - ny,
            });
            out.close();
        }
    }
    out
}

pub fn new(data: PathData) -> Id {
    let obj = objc::create_instance(CLASS.with(|c| c.get()));
    objc::payload(obj, |d: &mut PathData| *d = data);
    obj
}

/// A path's elements.
pub fn elements(obj: Id) -> Option<Vec<PathEl>> {
    objc::try_payload(obj, |d: &mut PathData| d.els.clone())
}

pub(crate) fn data(obj: Id) -> PathData {
    objc::try_payload(obj, |d: &mut PathData| d.clone()).unwrap_or_default()
}

fn edit(obj: Id, f: impl FnOnce(&mut PathData)) {
    objc::try_payload(obj, f);
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn pt(m: &dyn Machine, i: usize) -> Point {
    Point {
        x: m.d(i),
        y: m.d(i + 1),
    }
}

/// `CGPathApply(path, info, function)`: calls `function(info, &element)`
/// with each `CGPathElement {type, points}`.
fn apply(m: &mut dyn Machine) -> Result<()> {
    let (path, info, func) = (m.x(0), m.x(1), m.x(2));
    let element = mem::leak(16);
    let points = mem::leak(48);
    for el in data(path).els {
        let (kind, ps): (u32, Vec<Point>) = match el {
            PathEl::MoveTo(p) => (0, vec![p]),
            PathEl::LineTo(p) => (1, vec![p]),
            PathEl::QuadTo(a, p) => (2, vec![a, p]),
            PathEl::CubicTo(a, b, p) => (3, vec![a, b, p]),
            PathEl::Close => (4, vec![]),
        };
        // SAFETY: fresh allocations of the right sizes.
        unsafe {
            for (i, p) in ps.iter().enumerate() {
                mem::write(points + 16 * i as u64, p.x);
                mem::write(points + 16 * i as u64 + 8, p.y);
            }
            mem::write(element, kind);
            mem::write(element + 8, points);
        }
        m.call(func, &[info, element], &[])?;
    }
    Ok(())
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CGPathCreateMutable", |m| ret(m, new(PathData::default()))),
        ("_CGPathCreateMutableCopy", |m| {
            let d = data(m.x(0));
            ret(m, new(d))
        }),
        ("_CGPathCreateCopy", |m| {
            let d = data(m.x(0));
            ret(m, new(d))
        }),
        ("_CGPathCreateMutableCopyByTransformingPath", |m| {
            let (d, t) = (data(m.x(0)), Affine::at(m.x(1)));
            ret(m, new(transformed(&d, &t)))
        }),
        ("_CGPathCreateCopyByTransformingPath", |m| {
            let (d, t) = (data(m.x(0)), Affine::at(m.x(1)));
            ret(m, new(transformed(&d, &t)))
        }),
        ("_CGPathCreateCopyByStrokingPath", |m| {
            // (path, transform, lineWidth, lineCap, lineJoin, miterLimit)
            let (d, t, w) = (data(m.x(0)), Affine::at(m.x(1)), m.d(0));
            ret(m, new(stroked(&transformed(&d, &t), w)))
        }),
        ("_CGPathRetain", |m| {
            let v = objc::retain(m.x(0));
            ret(m, v)
        }),
        ("_CGPathRelease", |m| {
            let v = m.x(0);
            objc::release(m, v)
        }),
        ("_CGPathMoveToPoint", |m| {
            let (t, p) = (Affine::at(m.x(1)), pt(m, 0));
            edit(m.x(0), |d| d.move_to(t.apply(p)));
            Ok(())
        }),
        ("_CGPathAddLineToPoint", |m| {
            let (t, p) = (Affine::at(m.x(1)), pt(m, 0));
            edit(m.x(0), |d| d.line_to(t.apply(p)));
            Ok(())
        }),
        ("_CGPathAddQuadCurveToPoint", |m| {
            let (t, a, p) = (Affine::at(m.x(1)), pt(m, 0), pt(m, 2));
            edit(m.x(0), |d| d.quad_to(t.apply(a), t.apply(p)));
            Ok(())
        }),
        ("_CGPathAddCurveToPoint", |m| {
            let (t, a, b, p) = (Affine::at(m.x(1)), pt(m, 0), pt(m, 2), pt(m, 4));
            edit(m.x(0), |d| d.cubic_to(t.apply(a), t.apply(b), t.apply(p)));
            Ok(())
        }),
        ("_CGPathCloseSubpath", |m| {
            edit(m.x(0), |d| d.close());
            Ok(())
        }),
        ("_CGPathAddRect", |m| {
            let (t, r) = (Affine::at(m.x(1)), rect_arg(m, 0));
            edit(m.x(0), |d| d.add_rect(&t, r));
            Ok(())
        }),
        ("_CGPathAddEllipseInRect", |m| {
            let (t, r) = (Affine::at(m.x(1)), rect_arg(m, 0));
            edit(m.x(0), |d| d.add_ellipse(&t, r));
            Ok(())
        }),
        ("_CGPathAddRoundedRect", |m| {
            let (t, r, rx, ry) = (Affine::at(m.x(1)), rect_arg(m, 0), m.d(4), m.d(5));
            edit(m.x(0), |d| d.add_rounded_rect(&t, r, rx, ry));
            Ok(())
        }),
        ("_CGPathAddArc", |m| {
            // (path, m, x, y, radius, startAngle, endAngle, clockwise)
            let (t, c, r, a0, a1, cw) = (
                Affine::at(m.x(1)),
                pt(m, 0),
                m.d(2),
                m.d(3),
                m.d(4),
                m.x(2) & 0xff != 0,
            );
            edit(m.x(0), |d| d.arc(&t, c, r, a0, a1, cw));
            Ok(())
        }),
        ("_CGPathAddRelativeArc", |m| {
            let (t, c, r, a0, delta) = (Affine::at(m.x(1)), pt(m, 0), m.d(2), m.d(3), m.d(4));
            edit(m.x(0), |d| d.arc(&t, c, r, a0, a0 + delta, delta < 0.0));
            Ok(())
        }),
        ("_CGPathAddArcToPoint", |m| {
            // A corner arc tangent to (current → p1) and (p1 → p2).
            let (t, p1, p2, r) = (Affine::at(m.x(1)), pt(m, 0), pt(m, 2), m.d(4));
            edit(m.x(0), |d| {
                let Some(p0) = d.current else {
                    return d.move_to(t.apply(p1));
                };
                arc_to(d, &t, p0, p1, p2, r);
            });
            Ok(())
        }),
        ("_CGPathAddPath", |m| {
            let (dst, t, src) = (m.x(0), Affine::at(m.x(1)), m.x(2));
            let add = transformed(&data(src), &t);
            edit(dst, |d| {
                d.els.extend(add.els);
                d.current = add.current;
                d.start = add.start;
            });
            Ok(())
        }),
        ("_CGPathCreateWithRect", |m| {
            let (r, t) = (rect_arg(m, 0), Affine::at(m.x(0)));
            let mut d = PathData::default();
            d.add_rect(&t, r);
            ret(m, new(d))
        }),
        ("_CGPathCreateWithEllipseInRect", |m| {
            let (r, t) = (rect_arg(m, 0), Affine::at(m.x(0)));
            let mut d = PathData::default();
            d.add_ellipse(&t, r);
            ret(m, new(d))
        }),
        ("_CGPathCreateWithRoundedRect", |m| {
            let (r, rx, ry, t) = (rect_arg(m, 0), m.d(4), m.d(5), Affine::at(m.x(0)));
            let mut d = PathData::default();
            d.add_rounded_rect(&t, r, rx, ry);
            ret(m, new(d))
        }),
        ("_CGPathIsEmpty", |m| {
            let v = data(m.x(0)).els.is_empty();
            ret(m, v as u64)
        }),
        ("_CGPathGetBoundingBox", |m| {
            let r = data(m.x(0)).bounds(true);
            ret_rect(m, r)
        }),
        ("_CGPathGetPathBoundingBox", |m| {
            let r = data(m.x(0)).bounds(false);
            ret_rect(m, r)
        }),
        ("_CGPathGetCurrentPoint", |m| {
            let p = data(m.x(0)).current.unwrap_or_default();
            m.set_d(0, p.x);
            m.set_d(1, p.y);
            Ok(())
        }),
        ("_CGPathContainsPoint", |m| {
            // (path, m, point, eoFill)
            let (d, t, p, eo) = (
                data(m.x(0)),
                Affine::at(m.x(1)),
                pt(m, 0),
                m.x(2) & 0xff != 0,
            );
            let d = transformed(&d, &t);
            ret(m, d.contains(p, eo) as u64)
        }),
        ("_CGPathEqualToPath", |m| {
            let v = data(m.x(0)).els == data(m.x(1)).els;
            ret(m, v as u64)
        }),
        ("_CGPathApply", apply),
    ]
}

pub(crate) fn transformed(d: &PathData, t: &Affine) -> PathData {
    let f = |p: Point| t.apply(p);
    PathData {
        els: d
            .els
            .iter()
            .map(|el| match *el {
                PathEl::MoveTo(p) => PathEl::MoveTo(f(p)),
                PathEl::LineTo(p) => PathEl::LineTo(f(p)),
                PathEl::QuadTo(a, p) => PathEl::QuadTo(f(a), f(p)),
                PathEl::CubicTo(a, b, p) => PathEl::CubicTo(f(a), f(b), f(p)),
                PathEl::Close => PathEl::Close,
            })
            .collect(),
        start: d.start.map(f),
        current: d.current.map(f),
    }
}

/// `CGPathAddArcToPoint`'s geometry, with `p0` already in device space.
pub(crate) fn arc_to(d: &mut PathData, t: &Affine, p0: Point, p1: Point, p2: Point, r: f64) {
    let p1d = t.apply(p1);
    let (v1x, v1y) = (p0.x - p1d.x, p0.y - p1d.y);
    let p2d = t.apply(p2);
    let (v2x, v2y) = (p2d.x - p1d.x, p2d.y - p1d.y);
    let (l1, l2) = (
        (v1x * v1x + v1y * v1y).sqrt(),
        (v2x * v2x + v2y * v2y).sqrt(),
    );
    let cross = v1x * v2y - v1y * v2x;
    if l1 == 0.0 || l2 == 0.0 || cross.abs() < 1e-12 || r <= 0.0 {
        return d.line_to(p1d);
    }
    let (u1x, u1y, u2x, u2y) = (v1x / l1, v1y / l1, v2x / l2, v2y / l2);
    let cos = (u1x * u2x + u1y * u2y).clamp(-1.0, 1.0);
    let half = cos.acos() / 2.0;
    let dist = r / half.tan();
    let t1 = Point {
        x: p1d.x + u1x * dist,
        y: p1d.y + u1y * dist,
    };
    let t2 = Point {
        x: p1d.x + u2x * dist,
        y: p1d.y + u2y * dist,
    };
    // The bisector's centre.
    let (bx, by) = (u1x + u2x, u1y + u2y);
    let bl = (bx * bx + by * by).sqrt();
    let cd = r / half.sin();
    let c = Point {
        x: p1d.x + bx / bl * cd,
        y: p1d.y + by / bl * cd,
    };
    let a0 = (t1.y - c.y).atan2(t1.x - c.x);
    let a1 = (t2.y - c.y).atan2(t2.x - c.x);
    d.line_to(t1);
    d.arc(&Affine::IDENTITY, c, r, a0, a1, cross > 0.0);
}

pub(crate) fn setup(nsobject: Class) {
    let cls = objc::define_class("CGPath", Some(nsobject), true);
    CLASS.with(|c| c.set(cls));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_rects_contain_their_middle_but_not_their_corners() {
        let mut d = PathData::default();
        d.add_rounded_rect(
            &Affine::IDENTITY,
            Rect::new(0.0, 0.0, 100.0, 50.0),
            20.0,
            20.0,
        );
        assert!(d.contains(Point { x: 50.0, y: 25.0 }, false));
        assert!(!d.contains(Point { x: 1.0, y: 1.0 }, false));
        let b = d.bounds(false);
        assert!(
            (b.width - 100.0).abs() < 0.01 && (b.height - 50.0).abs() < 0.01,
            "{b:?}"
        );
    }

    #[test]
    fn arcs_to_a_point_round_the_corner() {
        let mut d = PathData::default();
        d.move_to(Point { x: 0.0, y: 0.0 });
        let id = Affine::IDENTITY;
        arc_to(
            &mut d,
            &id,
            Point { x: 0.0, y: 0.0 },
            Point { x: 10.0, y: 0.0 },
            Point { x: 10.0, y: 10.0 },
            5.0,
        );
        let end = d.current.unwrap();
        assert!(
            (end.x - 10.0).abs() < 1e-9 && (end.y - 5.0).abs() < 1e-9,
            "{end:?}"
        );
        // The arc bulges towards the corner, not away from it.
        let b = d.bounds(false);
        assert!(b.max_x() <= 10.0 + 1e-9 && b.y >= -1e-9, "{b:?}");
    }

    #[test]
    fn ellipses_fill_their_rect() {
        let mut d = PathData::default();
        d.add_ellipse(&Affine::IDENTITY, Rect::new(10.0, 10.0, 20.0, 20.0));
        let b = d.bounds(false);
        assert!(
            (b.x - 10.0).abs() < 0.01 && (b.width - 20.0).abs() < 0.01,
            "{b:?}"
        );
    }
}
