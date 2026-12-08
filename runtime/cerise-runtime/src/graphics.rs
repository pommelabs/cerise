//! Geometry and what UIKit hands the host to draw.
//!
//! UIKit does not draw pixels itself. Each run-loop turn it produces a
//! [`Frame`]: a display list in points, screen coordinates, back to front,
//! plus a snapshot of the view tree for automation. The host rasterises the
//! display list at the device scale, with [`raster`], the rasteriser
//! bitmap contexts draw with too.

pub mod raster;

use serde::Serialize;

use crate::text::Face;

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    /// The rectangle with non-negative width and height, as CoreGraphics
    /// standardises it.
    pub fn standardized(self) -> Rect {
        let (x, width) = if self.width < 0.0 {
            (self.x + self.width, -self.width)
        } else {
            (self.x, self.width)
        };
        let (y, height) = if self.height < 0.0 {
            (self.y + self.height, -self.height)
        } else {
            (self.y, self.height)
        };
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    pub fn max_x(&self) -> f64 {
        self.x + self.width
    }

    pub fn max_y(&self) -> f64 {
        self.y + self.height
    }

    pub fn intersection(&self, other: &Rect) -> Option<Rect> {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let max_x = self.max_x().min(other.max_x());
        let max_y = self.max_y().min(other.max_y());
        (max_x > x && max_y > y).then(|| Rect::new(x, y, max_x - x, max_y - y))
    }

    pub fn offset(&self, dx: f64, dy: f64) -> Rect {
        Rect::new(self.x + dx, self.y + dy, self.width, self.height)
    }
}

/// Straight (not premultiplied) RGBA, each in 0..=1, in sRGB.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

impl Color {
    pub const fn rgba(r: f64, g: f64, b: f64, a: f64) -> Color {
        Color { r, g, b, a }
    }

    pub fn with_alpha_scaled(self, alpha: f64) -> Color {
        Color {
            a: self.a * alpha,
            ..self
        }
    }
}

/// A path element, in points.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PathEl {
    MoveTo(Point),
    LineTo(Point),
    QuadTo(Point, Point),
    CubicTo(Point, Point, Point),
    Close,
}

/// How a path is stroked.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Stroke {
    pub width: f64,
    /// Dashes: on and off lengths in points, starting `phase` points in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash: Option<Dash>,
    /// Round line caps, which turn short dashes into dots.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub round_cap: bool,
}

impl Stroke {
    /// A solid stroke `width` points wide, with butt caps.
    pub const fn solid(width: f64) -> Stroke {
        Stroke {
            width,
            dash: None,
            round_cap: false,
        }
    }
}

/// A two-length dash pattern, as Core Graphics' line dash with two
/// lengths (the only kind cerise keeps).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Dash {
    pub on: f64,
    pub off: f64,
    pub phase: f64,
}

/// A rounded rectangle's outline. `radii` are the top-left, top-right,
/// bottom-right and bottom-left corner radii, each clamped so that
/// adjacent corners fit, as Core Animation does.
pub fn rounded_rect(r: Rect, radii: [f64; 4]) -> Vec<PathEl> {
    let p = |x, y| Point { x, y };
    if r.width <= 0.0 || r.height <= 0.0 {
        return Vec::new();
    }
    // Scale all radii down together when two on one side overlap.
    let [tl, tr, br, bl] = radii.map(|v| v.max(0.0));
    let mut f: f64 = 1.0;
    for (sum, len) in [
        (tl + tr, r.width),
        (bl + br, r.width),
        (tl + bl, r.height),
        (tr + br, r.height),
    ] {
        if sum > len {
            f = f.min(len / sum);
        }
    }
    let [tl, tr, br, bl] = [tl * f, tr * f, br * f, bl * f];
    // The cubic approximation of a quarter circle.
    const K: f64 = 0.552_284_749_830_793_4;
    let (x0, y0, x1, y1) = (r.x, r.y, r.max_x(), r.max_y());
    let mut v = vec![
        PathEl::MoveTo(p(x0 + tl, y0)),
        PathEl::LineTo(p(x1 - tr, y0)),
    ];
    if tr > 0.0 {
        v.push(PathEl::CubicTo(
            p(x1 - tr + tr * K, y0),
            p(x1, y0 + tr - tr * K),
            p(x1, y0 + tr),
        ));
    }
    v.push(PathEl::LineTo(p(x1, y1 - br)));
    if br > 0.0 {
        v.push(PathEl::CubicTo(
            p(x1, y1 - br + br * K),
            p(x1 - br + br * K, y1),
            p(x1 - br, y1),
        ));
    }
    v.push(PathEl::LineTo(p(x0 + bl, y1)));
    if bl > 0.0 {
        v.push(PathEl::CubicTo(
            p(x0 + bl - bl * K, y1),
            p(x0, y1 - bl + bl * K),
            p(x0, y1 - bl),
        ));
    }
    v.push(PathEl::LineTo(p(x0, y0 + tl)));
    if tl > 0.0 {
        v.push(PathEl::CubicTo(
            p(x0, y0 + tl - tl * K),
            p(x0 + tl - tl * K, y0),
            p(x0 + tl, y0),
        ));
    }
    v.push(PathEl::Close);
    v
}

/// One glyph of a text run, positioned on its baseline, in points.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Glyph {
    pub id: u16,
    pub x: f64,
    pub y: f64,
}

/// Pixels of an image: straight (not premultiplied) 8-bit RGBA in sRGB, rows
/// packed.
#[derive(Clone, PartialEq)]
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl std::fmt::Debug for Bitmap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Bitmap({}x{})", self.width, self.height)
    }
}

/// Display lists name a bitmap's size, not its pixels.
impl Serialize for Bitmap {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut st = s.serialize_struct("Bitmap", 2)?;
        st.serialize_field("width", &self.width)?;
        st.serialize_field("height", &self.height)?;
        st.end()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum DrawOp {
    /// Fills a rectangle.
    Fill {
        rect: Rect,
        color: Color,
        clip: Option<Rect>,
    },
    /// Draws glyphs from one font face at `size` points.
    Text {
        face: Face,
        size: f64,
        color: Color,
        glyphs: Vec<Glyph>,
        clip: Option<Rect>,
    },
    /// Fills `path`, or strokes it when `stroke` is set.
    Path {
        path: Vec<PathEl>,
        color: Color,
        #[serde(skip_serializing_if = "Option::is_none")]
        stroke: Option<Stroke>,
        clip: Option<Rect>,
    },
    /// Draws `bitmap` scaled to fill `rect`, with `alpha` applied.
    Image {
        rect: Rect,
        bitmap: std::sync::Arc<Bitmap>,
        alpha: f64,
        clip: Option<Rect>,
    },
    /// Clips the ops up to the matching [`DrawOp::PopClip`] to the inside
    /// of `path` (antialiased), as well as to their own `clip`
    /// rectangles: rounded corners of views and layers that mask to their
    /// bounds, and Core Graphics path clips. Clips nest.
    PushClip {
        path: Vec<PathEl>,
        /// The even-odd rule, rather than non-zero winding.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        even_odd: bool,
    },
    /// Ends the innermost [`DrawOp::PushClip`] or
    /// [`DrawOp::PushGradientMask`].
    PopClip,
    /// Masks the ops up to the matching [`DrawOp::PopClip`] by a linear
    /// gradient of opacity, as a `CAGradientLayer` set as a layer's
    /// `mask` does: inside `rect` each point shows with the opacity the
    /// gradient has there, running from `start` to `end` (screen points)
    /// through `stops` (location from 0 at `start` to 1 at `end`, then
    /// opacity), held flat beyond the ends; nothing shows outside `rect`.
    PushGradientMask {
        rect: Rect,
        start: Point,
        end: Point,
        stops: Vec<(f64, f64)>,
    },
    /// Fills `path` with `color`, blurred by a Gaussian whose standard
    /// deviation is `blur` points: a layer's shadow.
    Shadow {
        path: Vec<PathEl>,
        color: Color,
        blur: f64,
        clip: Option<Rect>,
    },
    /// Liquid Glass and materials: replaces what is already drawn inside
    /// `path` with itself blurred by a Gaussian whose standard deviation
    /// is `blur` points, its saturation multiplied by `saturation` (1
    /// keeps it). The glass's tint and edges are drawn over it by the ops
    /// that follow.
    Backdrop {
        path: Vec<PathEl>,
        blur: f64,
        saturation: f64,
        clip: Option<Rect>,
    },
    /// Draws the ops up to the matching [`DrawOp::PopTransform`] through
    /// the affine `matrix` `[a, b, c, d, tx, ty]`, in screen points:
    /// `(x, y) -> (a x + c y + tx, b x + d y + ty)`. The ops inside are
    /// in screen points before the transform. Transforms nest.
    PushTransform { matrix: [f64; 6] },
    /// Ends the innermost [`DrawOp::PushTransform`].
    PopTransform,
}

/// A view in the automation snapshot. Frames are in screen coordinates.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ViewNode {
    pub class: String,
    pub frame: Rect,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The name an image view's image was loaded by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub subviews: Vec<ViewNode>,
}

/// What the screen shows after one run-loop turn.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Frame {
    /// Screen size in points.
    pub size: Size,
    pub scale: f64,
    pub ops: Vec<DrawOp>,
    /// Visible windows, back to front.
    pub windows: Vec<ViewNode>,
}

/// A scale then a translation: `p -> (p.x * sx + dx, p.y * sy + dy)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub sx: f64,
    pub sy: f64,
    pub dx: f64,
    pub dy: f64,
}

impl Placement {
    pub const fn translate(dx: f64, dy: f64) -> Placement {
        Placement {
            sx: 1.0,
            sy: 1.0,
            dx,
            dy,
        }
    }

    pub fn point(&self, p: Point) -> Point {
        Point {
            x: p.x * self.sx + self.dx,
            y: p.y * self.sy + self.dy,
        }
    }

    pub fn rect(&self, r: Rect) -> Rect {
        Rect::new(
            r.x * self.sx + self.dx,
            r.y * self.sy + self.dy,
            r.width * self.sx,
            r.height * self.sy,
        )
        .standardized()
    }
}

/// Intersects two optional clips; `None` is no clip.
pub fn clip_intersection(a: Option<Rect>, b: Option<Rect>) -> Option<Rect> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.intersection(&b).unwrap_or_default()),
        (a, b) => a.or(b),
    }
}

impl PathEl {
    /// This element placed by `p`.
    pub fn placed(&self, p: &Placement) -> PathEl {
        match *self {
            PathEl::MoveTo(a) => PathEl::MoveTo(p.point(a)),
            PathEl::LineTo(a) => PathEl::LineTo(p.point(a)),
            PathEl::QuadTo(a, b) => PathEl::QuadTo(p.point(a), p.point(b)),
            PathEl::CubicTo(a, b, c) => PathEl::CubicTo(p.point(a), p.point(b), p.point(c)),
            PathEl::Close => PathEl::Close,
        }
    }
}

impl DrawOp {
    /// This op placed by `p`, with `alpha` applied and clipped to `clip`
    /// (in the placed space). Text sizes scale with the vertical scale.
    pub fn placed(&self, p: &Placement, alpha: f64, clip: Option<Rect>) -> DrawOp {
        let own = |c: &Option<Rect>| clip_intersection(c.map(|c| p.rect(c)), clip);
        match self {
            DrawOp::Fill { rect, color, clip } => DrawOp::Fill {
                rect: p.rect(*rect),
                color: color.with_alpha_scaled(alpha),
                clip: own(clip),
            },
            DrawOp::Text {
                face,
                size,
                color,
                glyphs,
                clip,
            } => DrawOp::Text {
                face: *face,
                size: size * p.sy.abs(),
                color: color.with_alpha_scaled(alpha),
                glyphs: glyphs
                    .iter()
                    .map(|g| {
                        let q = p.point(Point { x: g.x, y: g.y });
                        Glyph {
                            id: g.id,
                            x: q.x,
                            y: q.y,
                        }
                    })
                    .collect(),
                clip: own(clip),
            },
            DrawOp::Path {
                path,
                color,
                stroke,
                clip,
            } => DrawOp::Path {
                path: path.iter().map(|el| el.placed(p)).collect(),
                color: color.with_alpha_scaled(alpha),
                stroke: stroke.map(|s| {
                    let k = (p.sx.abs() + p.sy.abs()) / 2.0;
                    Stroke {
                        width: s.width * k,
                        dash: s.dash.map(|d| Dash {
                            on: d.on * k,
                            off: d.off * k,
                            phase: d.phase * k,
                        }),
                        round_cap: s.round_cap,
                    }
                }),
                clip: own(clip),
            },
            DrawOp::Image {
                rect,
                bitmap,
                alpha: a,
                clip,
            } => DrawOp::Image {
                rect: p.rect(*rect),
                bitmap: bitmap.clone(),
                alpha: a * alpha,
                clip: own(clip),
            },
            DrawOp::PushClip { path, even_odd } => DrawOp::PushClip {
                path: path.iter().map(|el| el.placed(p)).collect(),
                even_odd: *even_odd,
            },
            DrawOp::PopClip => DrawOp::PopClip,
            DrawOp::PushGradientMask {
                rect,
                start,
                end,
                stops,
            } => DrawOp::PushGradientMask {
                rect: p.rect(*rect),
                start: p.point(*start),
                end: p.point(*end),
                stops: stops.clone(),
            },
            DrawOp::Shadow {
                path,
                color,
                blur,
                clip,
            } => DrawOp::Shadow {
                path: path.iter().map(|el| el.placed(p)).collect(),
                color: color.with_alpha_scaled(alpha),
                blur: blur * ((p.sx.abs() + p.sy.abs()) / 2.0),
                clip: own(clip),
            },
            DrawOp::Backdrop {
                path,
                blur,
                saturation,
                clip,
            } => DrawOp::Backdrop {
                path: path.iter().map(|el| el.placed(p)).collect(),
                blur: blur * ((p.sx.abs() + p.sy.abs()) / 2.0),
                saturation: *saturation,
                clip: own(clip),
            },
            DrawOp::PushTransform {
                matrix: [a, b, c, d, tx, ty],
            } => {
                // p · M · p⁻¹, with p = scale (sx, sy) then translate.
                let (sx, sy) = (p.sx, p.sy);
                let (ox, oy) = (p.dx, p.dy);
                let (a2, b2, c2, d2) = (*a, b * sy / sx, c * sx / sy, *d);
                // Translation: p(M(p⁻¹(0))).
                let ix = -ox / sx;
                let iy = -oy / sy;
                let mx = a * ix + c * iy + tx;
                let my = b * ix + d * iy + ty;
                DrawOp::PushTransform {
                    matrix: [a2, b2, c2, d2, mx * sx + ox, my * sy + oy],
                }
            }
            DrawOp::PopTransform => DrawOp::PopTransform,
        }
    }
}

#[cfg(test)]
mod transform_tests {
    use super::*;

    /// Placing a transform op conjugates it: placing a point then applying
    /// the placed matrix matches applying the matrix then placing.
    #[test]
    fn placed_transforms_conjugate() {
        let m = [0.8, 0.3, -0.3, 0.8, 5.0, -2.0];
        let p = Placement {
            sx: 2.0,
            sy: 3.0,
            dx: 10.0,
            dy: 20.0,
        };
        let DrawOp::PushTransform { matrix: q } =
            (DrawOp::PushTransform { matrix: m }).placed(&p, 1.0, None)
        else {
            panic!("not a transform");
        };
        let apply =
            |m: [f64; 6], x: f64, y: f64| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
        for (x, y) in [(0.0, 0.0), (1.0, 2.0), (-4.0, 7.0)] {
            let a = p.point(Point { x, y });
            let (ax, ay) = apply(q, a.x, a.y);
            let (bx, by) = apply(m, x, y);
            let b = p.point(Point { x: bx, y: by });
            assert!((ax - b.x).abs() < 1e-9 && (ay - b.y).abs() < 1e-9);
        }
    }
}
