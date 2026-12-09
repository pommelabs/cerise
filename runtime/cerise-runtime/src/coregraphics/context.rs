//! CGContext: a drawing context that records what is drawn as display-list
//! ops instead of filling pixels. A view's `drawRect:` and an image
//! renderer both draw into one, and the ops are replayed where the view or
//! image is shown.
//!
//! The output space is y-down points with the origin at the context's top
//! left, which is what UIKit's contexts present to user code: their CTM
//! starts out as the identity in that space. Paths are transformed by the
//! CTM as they are built, as Core Graphics does.

use cerise_abi::{HostFn, Machine, Result};

use super::path::{self, Affine, PathData};
use crate::graphics::{clip_intersection, Color, DrawOp, Glyph, PathEl, Point, Rect, Size, Stroke};
use crate::mem;
use crate::objc::{self, Class, Id, Payload};
use crate::text::Face;
use crate::uikit::{point_arg, rect_arg, ret_rect};

#[derive(Clone, Copy)]
struct GState {
    ctm: Affine,
    fill: Color,
    stroke: Color,
    line_width: f64,
    alpha: f64,
    /// In output space.
    clip: Option<Rect>,
    /// How many [`DrawOp::PushClip`]s this state's path clips have pushed.
    path_clips: u32,
    /// The line dash: on and off lengths and phase, in user space.
    dash: Option<[f64; 3]>,
    round_cap: bool,
    /// `CGContextClipToMask`'s mask, an index into the context's masks.
    mask: Option<usize>,
}

impl Default for GState {
    fn default() -> Self {
        GState {
            ctm: Affine::IDENTITY,
            fill: Color::rgba(0.0, 0.0, 0.0, 1.0),
            stroke: Color::rgba(0.0, 0.0, 0.0, 1.0),
            line_width: 1.0,
            alpha: 1.0,
            clip: None,
            path_clips: 0,
            dash: None,
            round_cap: false,
            mask: None,
        }
    }
}

#[derive(Default)]
pub struct ContextData {
    pub ops: Vec<DrawOp>,
    pub size: Size,
    /// The scale UIKit reports for the backing store.
    pub scale: f64,
    gs: GState,
    stack: Vec<GState>,
    /// The current path, in output space.
    path: PathData,
    /// The pixels a bitmap context draws into.
    pub bitmap: Option<super::bitmap::Target>,
    /// `CGContextSetTextMatrix`; the identity when unset.
    pub(crate) text_matrix: Option<Affine>,
    /// Masks set with `CGContextClipToMask`: where each lies in output
    /// space, its coverage (one byte a pixel, rows from the top of that
    /// rectangle), and its size in pixels.
    masks: Vec<ClipMask>,
}

/// A mask image's coverage, placed in output space.
struct ClipMask {
    rect: Rect,
    width: u32,
    height: u32,
    coverage: Vec<u8>,
}

impl Payload for ContextData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl ContextData {
    fn fill_color(&self) -> Color {
        self.gs.fill.with_alpha_scaled(self.gs.alpha)
    }

    fn stroke_color(&self) -> Color {
        self.gs.stroke.with_alpha_scaled(self.gs.alpha)
    }

    /// How much the CTM scales lengths, on average.
    fn length_scale(&self) -> f64 {
        let [a, b, c, d, ..] = self.gs.ctm.0;
        ((a * d - b * c).abs()).sqrt()
    }

    /// Records `op`, given in output space; a bitmap context draws it
    /// into its buffer instead.
    pub(crate) fn emit(&mut self, op: DrawOp) {
        match &mut self.bitmap {
            Some(b) => b.draw_output(&op),
            None => self.ops.push(op),
        }
    }

    /// Fills a path given in output space with the fill colour.
    pub(crate) fn fill_output_path(&mut self, els: Vec<PathEl>) {
        self.fill_path(els);
    }

    fn fill_path(&mut self, els: Vec<PathEl>) {
        if els.is_empty() {
            return;
        }
        let color = self.fill_color();
        if let Some(i) = self.gs.mask {
            // Under a mask, a fill shows the colour where the mask covers,
            // within the path's bounds: the mask tinted with the colour (as
            // apps tint template images).
            let Some(mask) = self.masks.get(i) else {
                return;
            };
            let mut rgba = Vec::with_capacity(mask.coverage.len() * 4);
            let rgb =
                [color.r, color.g, color.b].map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
            for &a in &mask.coverage {
                rgba.extend_from_slice(&rgb);
                rgba.push(((a as f64) * color.a.clamp(0.0, 1.0)).round() as u8);
            }
            let bitmap = std::sync::Arc::new(crate::graphics::Bitmap {
                width: mask.width,
                height: mask.height,
                rgba,
            });
            let bounds = PathData {
                els,
                ..Default::default()
            }
            .bounds(true);
            let clip = clip_intersection(self.gs.clip, Some(bounds));
            let rect = mask.rect;
            self.emit(DrawOp::Image {
                rect,
                bitmap,
                alpha: 1.0,
                clip,
            });
            return;
        }
        let clip = self.gs.clip;
        self.emit(DrawOp::Path {
            path: els,
            color,
            stroke: None,
            clip,
        });
    }

    /// Fills a path by the even-odd rule: drawn as the path clipped to
    /// itself by that rule, since drawn paths fill by the nonzero rule.
    fn fill_path_even_odd(&mut self, els: Vec<PathEl>) {
        if els.is_empty() {
            return;
        }
        self.emit(DrawOp::PushClip {
            path: els.clone(),
            even_odd: true,
        });
        self.fill_path(els);
        self.emit(DrawOp::PopClip);
    }

    fn stroke_path(&mut self, els: Vec<PathEl>) {
        if els.is_empty() {
            return;
        }
        let color = self.stroke_color();
        let clip = self.gs.clip;
        let k = self.length_scale();
        let stroke = Stroke {
            width: self.gs.line_width * k,
            dash: self.gs.dash.map(|[on, off, phase]| crate::graphics::Dash {
                on: on * k,
                off: off * k,
                phase: phase * k,
            }),
            round_cap: self.gs.round_cap,
        };
        self.emit(DrawOp::Path {
            path: els,
            color,
            stroke: Some(stroke),
            clip,
        });
    }

    fn rect_path(&self, r: Rect) -> Vec<PathEl> {
        let mut p = PathData::default();
        p.add_rect(&self.gs.ctm, r.standardized());
        p.els
    }

    fn take_path(&mut self) -> Vec<PathEl> {
        std::mem::take(&mut self.path).els
    }

    fn clip_to(&mut self, user: Rect) {
        let mut p = PathData::default();
        p.add_rect(&self.gs.ctm, user.standardized());
        self.gs.clip = clip_intersection(self.gs.clip, Some(p.bounds(true)));
    }

    /// Glyphs at user-space positions, drawn with the fill colour.
    pub fn show_glyphs(&mut self, face: Face, size: f64, color: Color, glyphs: &[Glyph]) {
        let t = self.gs.ctm;
        let glyphs = glyphs
            .iter()
            .map(|g| {
                let p = t.apply(Point { x: g.x, y: g.y });
                Glyph {
                    id: g.id,
                    x: p.x,
                    y: p.y,
                }
            })
            .collect();
        let clip = self.gs.clip;
        self.emit(DrawOp::Text {
            face,
            size: size * self.length_scale(),
            color: color.with_alpha_scaled(self.gs.alpha),
            glyphs,
            clip,
        });
    }

    /// Fills a user-space rectangle with `color`.
    pub fn fill_rect_with(&mut self, r: Rect, color: Color) {
        let saved = self.gs.fill;
        self.gs.fill = color;
        let els = self.rect_path(r);
        self.fill_path(els);
        self.gs.fill = saved;
    }

    /// Paints the whole clip area with a shading: `shade` gives the
    /// straight RGBA colour at a user-space point, or `None` to leave it
    /// untouched. Recorded as an image at the context's resolution, since
    /// the display list has no shading operation.
    pub(crate) fn paint_shading(&mut self, shade: &dyn Fn(Point) -> Option<[f64; 4]>) {
        const MAX_SIDE: f64 = 2048.0;
        let whole = Rect::new(0.0, 0.0, self.size.width, self.size.height);
        let area = match self.gs.clip {
            Some(c) => match clip_intersection(Some(c), Some(whole)) {
                Some(r) => r.standardized(),
                None => return,
            },
            None => whole,
        };
        if area.width <= 0.0 || area.height <= 0.0 || !area.width.is_finite() {
            return;
        }
        let Some(inverse) = self.gs.ctm.inverted() else {
            return;
        };
        let scale = if self.scale > 0.0 {
            self.scale
        } else {
            crate::env::device().scale
        };
        let w = (area.width * scale).ceil().clamp(1.0, MAX_SIDE) as u32;
        let h = (area.height * scale).ceil().clamp(1.0, MAX_SIDE) as u32;
        let (sx, sy) = (area.width / w as f64, area.height / h as f64);
        // An image's first row is its top: the lowest y in a recording's
        // output space, the highest in a bitmap context's (y up).
        let y_up = self.bitmap.is_some();
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for j in 0..h {
            for i in 0..w {
                let row = if y_up { h - 1 - j } else { j };
                let out = Point {
                    x: area.x + (i as f64 + 0.5) * sx,
                    y: area.y + (row as f64 + 0.5) * sy,
                };
                let c = shade(inverse.apply(out)).unwrap_or([0.0; 4]);
                rgba.extend(c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8));
            }
        }
        self.emit(DrawOp::Image {
            rect: area,
            bitmap: std::sync::Arc::new(crate::graphics::Bitmap {
                width: w,
                height: h,
                rgba,
            }),
            alpha: self.gs.alpha,
            clip: self.gs.clip,
        });
    }

    /// Replays recorded ops, drawn at `rect` in user space from a recording
    /// of `size`.
    pub fn draw_ops(&mut self, ops: &[DrawOp], size: Size, rect: Rect) {
        let [a, b, c, d, tx, ty] = self.gs.ctm.0;
        // Only axis-aligned CTMs place recordings faithfully.
        let _ = (b, c);
        let (sx, sy) = if size.width > 0.0 && size.height > 0.0 {
            (rect.width / size.width, rect.height / size.height)
        } else {
            (1.0, 1.0)
        };
        let p = crate::graphics::Placement {
            sx: sx * a,
            sy: sy * d,
            dx: rect.x * a + tx,
            dy: rect.y * d + ty,
        };
        let clip = self.gs.clip;
        let alpha = self.gs.alpha;
        for op in ops {
            self.emit(op.placed(&p, alpha, clip));
        }
    }

    /// Fills a user-space path with the fill colour.
    pub fn fill_user(&mut self, p: &PathData) {
        let els = path::transformed(p, &self.gs.ctm).els;
        self.fill_path(els);
    }

    /// Strokes a user-space path `width` wide with the stroke colour.
    pub fn stroke_user(&mut self, p: &PathData, width: f64) {
        let els = path::transformed(p, &self.gs.ctm).els;
        let saved = self.gs.line_width;
        self.gs.line_width = width;
        self.stroke_path(els);
        self.gs.line_width = saved;
    }

    /// Clips to a user-space path's bounds.
    pub fn clip_user(&mut self, p: &PathData) {
        if p.els.is_empty() {
            return;
        }
        let b = path::transformed(p, &self.gs.ctm).bounds(false);
        self.gs.clip = clip_intersection(self.gs.clip, Some(b));
    }

    pub fn clip_rect(&mut self, r: Rect) {
        self.clip_to(r);
    }

    pub fn set_fill(&mut self, c: Color) {
        self.gs.fill = c;
    }

    pub fn set_stroke(&mut self, c: Color) {
        self.gs.stroke = c;
    }

    pub fn fill(&self) -> Color {
        self.gs.fill
    }

    pub fn ctm(&self) -> [f64; 6] {
        self.gs.ctm.0
    }

    pub(crate) fn ctm_affine(&self) -> Affine {
        self.gs.ctm
    }

    /// Replaces the clip, in output space.
    pub(crate) fn clip_rect_output(&mut self, r: Option<Rect>) {
        self.gs.clip = r;
    }
}

crate::process_local! {
    static CLASS: crate::process::Cell<Class> = const { crate::process::Cell::new(0) };
    /// UIKit's context stack, innermost last. Each entry retained.
    static CURRENT: std::sync::Mutex<Vec<Id>> = const { std::sync::Mutex::new(Vec::new()) };
}

/// A recording context of `size` points, clipped to its bounds, with a
/// retain count of one.
pub fn new_recording(size: Size, scale: f64) -> Id {
    let obj = objc::create_instance(CLASS.with(|c| c.get()));
    objc::payload(obj, |d: &mut ContextData| {
        d.size = size;
        d.scale = scale;
        d.gs.clip = Some(Rect::new(0.0, 0.0, size.width, size.height));
    });
    obj
}

/// Runs `f` on a context's state; `None` if `ctx` isn't a context.
pub fn with<R>(ctx: Id, f: impl FnOnce(&mut ContextData) -> R) -> Option<R> {
    if ctx == 0 {
        return None;
    }
    objc::try_payload(ctx, f)
}

/// Moves the origin of `ctx`'s user space.
pub fn translate(ctx: Id, x: f64, y: f64) {
    with(ctx, |d| {
        d.gs.ctm = Affine([1.0, 0.0, 0.0, 1.0, x, y]).then(&d.gs.ctm)
    });
}

/// Takes the ops recorded so far, with the path clips still open closed.
pub fn take_ops(ctx: Id) -> Vec<DrawOp> {
    with(ctx, |d| {
        let mut ops = std::mem::take(&mut d.ops);
        ops.extend((0..d.gs.path_clips).map(|_| DrawOp::PopClip));
        ops
    })
    .unwrap_or_default()
}

/// The current UIKit context, or 0.
pub fn current() -> Id {
    CURRENT.with(|s| s.lock().unwrap().last().copied().unwrap_or(0))
}

/// `UIGraphicsPushContext`.
pub fn push(ctx: Id) {
    let ctx = objc::retain(ctx);
    CURRENT.with(|s| s.lock().unwrap().push(ctx));
}

/// `UIGraphicsPopContext`.
pub fn pop(m: &mut dyn Machine) -> Result<()> {
    let top = CURRENT.with(|s| s.lock().unwrap().pop());
    match top {
        Some(c) => objc::release(m, c),
        None => Ok(()),
    }
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn edit(m: &dyn Machine, f: impl FnOnce(&mut ContextData)) -> Result<()> {
    with(m.x(0), f);
    Ok(())
}

fn rgba(m: &dyn Machine) -> Color {
    Color::rgba(m.d(0), m.d(1), m.d(2), m.d(3))
}

fn cg_color(obj: Id) -> Option<Color> {
    crate::uikit::style::any_color_value(obj)
}

/// Reads `count` CGFloats at `ptr`.
fn floats(ptr: u64, count: usize) -> Vec<f64> {
    if ptr == 0 {
        return Vec::new();
    }
    // SAFETY: the caller passes an array of `count` CGFloats.
    (0..count)
        .map(|i| unsafe { mem::read::<f64>(ptr + 8 * i as u64) })
        .collect()
}

/// Components in a colour space with `n` colour components, plus alpha.
fn components_color(c: &[f64]) -> Color {
    match c.len() {
        0 => Color::rgba(0.0, 0.0, 0.0, 1.0),
        1 => Color::rgba(c[0], c[0], c[0], 1.0),
        2 => Color::rgba(c[0], c[0], c[0], c[1]),
        3 => Color::rgba(c[0], c[1], c[2], 1.0),
        _ => Color::rgba(c[0], c[1], c[2], c[3]),
    }
}

fn add_to_path(
    m: &dyn Machine,
    f: impl FnOnce(&mut PathData, &Affine, &dyn Machine),
) -> Result<()> {
    with(m.x(0), |d| {
        let t = d.gs.ctm;
        f(&mut d.path, &t, m)
    });
    Ok(())
}

/// `CGPathDrawingMode`.
fn draw_path(d: &mut ContextData, mode: u64) {
    let els = d.take_path();
    match mode {
        0 => d.fill_path(els),
        1 => d.fill_path_even_odd(els),
        2 => d.stroke_path(els),
        // Fill then stroke: kCGPathFillStroke, kCGPathEOFillStroke.
        3 => {
            d.fill_path(els.clone());
            d.stroke_path(els);
        }
        _ => {
            d.fill_path_even_odd(els.clone());
            d.stroke_path(els);
        }
    }
}

/// The inverse of `t`, or `t` itself when it has none, as
/// `CGAffineTransformInvert` does.
fn invert(t: &Affine) -> Affine {
    t.inverted().unwrap_or(*t)
}

fn write_affine(ptr: u64, t: &Affine) {
    if ptr == 0 {
        return;
    }
    for (i, v) in t.0.iter().enumerate() {
        // SAFETY: the caller passes room for a CGAffineTransform.
        unsafe { mem::write(ptr + 8 * i as u64, *v) };
    }
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CGContextRetain", |m| {
            let c = m.x(0);
            ret(m, objc::retain(c))
        }),
        ("_CGContextRelease", |m| {
            let c = m.x(0);
            if c != 0 {
                objc::release(m, c)?;
            }
            Ok(())
        }),
        ("_CGContextSaveGState", |m| {
            edit(m, |d| {
                let g = d.gs;
                d.stack.push(g);
            })
        }),
        ("_CGContextRestoreGState", |m| {
            edit(m, |d| {
                if let Some(g) = d.stack.pop() {
                    for _ in g.path_clips..d.gs.path_clips {
                        d.emit(DrawOp::PopClip);
                    }
                    d.gs = g;
                }
            })
        }),
        ("_CGContextTranslateCTM", |m| {
            let (x, y) = (m.d(0), m.d(1));
            edit(m, |d| {
                d.gs.ctm = Affine([1.0, 0.0, 0.0, 1.0, x, y]).then(&d.gs.ctm)
            })
        }),
        ("_CGContextScaleCTM", |m| {
            let (x, y) = (m.d(0), m.d(1));
            edit(m, |d| {
                d.gs.ctm = Affine([x, 0.0, 0.0, y, 0.0, 0.0]).then(&d.gs.ctm)
            })
        }),
        ("_CGContextRotateCTM", |m| {
            let (s, c) = m.d(0).sin_cos();
            edit(m, |d| {
                d.gs.ctm = Affine([c, s, -s, c, 0.0, 0.0]).then(&d.gs.ctm)
            })
        }),
        ("_CGContextConcatCTM", |m| {
            let t = Affine::at(m.x(1));
            edit(m, |d| d.gs.ctm = t.then(&d.gs.ctm))
        }),
        ("_CGContextGetCTM", |m| {
            // UIKit's contexts map user space onto a y-up backing store
            // `scale` pixels per point.
            let (ctx, out) = (m.x(0), m.x(8));
            let t = with(ctx, |d| {
                let s = if d.scale > 0.0 { d.scale } else { 1.0 };
                let base = Affine([s, 0.0, 0.0, -s, 0.0, d.size.height * s]);
                d.gs.ctm.then(&base)
            })
            .unwrap_or(Affine::IDENTITY);
            write_affine(out, &t);
            Ok(())
        }),
        ("_CGContextGetUserSpaceToDeviceSpaceTransform", |m| {
            let (ctx, out) = (m.x(0), m.x(8));
            let t = with(ctx, |d| d.gs.ctm).unwrap_or(Affine::IDENTITY);
            write_affine(out, &t);
            Ok(())
        }),
        ("_CGContextConvertPointToDeviceSpace", |m| {
            let p = point_arg(m, 0);
            let t = with(m.x(0), |d| d.gs.ctm).unwrap_or(Affine::IDENTITY);
            crate::uikit::ret_point(m, t.apply(p))
        }),
        ("_CGContextConvertPointToUserSpace", |m| {
            let p = point_arg(m, 0);
            let t = with(m.x(0), |d| invert(&d.gs.ctm)).unwrap_or(Affine::IDENTITY);
            crate::uikit::ret_point(m, t.apply(p))
        }),
        ("_CGContextSetFillColorWithColor", |m| {
            let c = cg_color(m.x(1));
            edit(m, |d| d.gs.fill = c.unwrap_or_default())
        }),
        ("_CGContextSetStrokeColorWithColor", |m| {
            let c = cg_color(m.x(1));
            edit(m, |d| d.gs.stroke = c.unwrap_or_default())
        }),
        ("_CGContextSetRGBFillColor", |m| {
            let c = rgba(m);
            edit(m, |d| d.gs.fill = c)
        }),
        ("_CGContextSetRGBStrokeColor", |m| {
            let c = rgba(m);
            edit(m, |d| d.gs.stroke = c)
        }),
        ("_CGContextSetGrayFillColor", |m| {
            let (g, a) = (m.d(0), m.d(1));
            edit(m, |d| d.gs.fill = Color::rgba(g, g, g, a))
        }),
        ("_CGContextSetGrayStrokeColor", |m| {
            let (g, a) = (m.d(0), m.d(1));
            edit(m, |d| d.gs.stroke = Color::rgba(g, g, g, a))
        }),
        ("_CGContextSetFillColor", |m| {
            let c = components_color(&floats(m.x(1), 4));
            edit(m, |d| d.gs.fill = c)
        }),
        ("_CGContextSetStrokeColor", |m| {
            let c = components_color(&floats(m.x(1), 4));
            edit(m, |d| d.gs.stroke = c)
        }),
        ("_CGContextSetFillColorSpace", |_| Ok(())),
        ("_CGContextSetStrokeColorSpace", |_| Ok(())),
        ("_CGContextSetLineWidth", |m| {
            let w = m.d(0);
            edit(m, |d| d.gs.line_width = w)
        }),
        ("_CGContextSetAlpha", |m| {
            let a = m.d(0);
            edit(m, |d| d.gs.alpha = a.clamp(0.0, 1.0))
        }),
        // kCGLineCapRound is 1.
        ("_CGContextSetLineCap", |m| {
            let round = m.x(1) == 1;
            edit(m, |d| d.gs.round_cap = round)
        }),
        // Dashes of one or two lengths (`lengths` repeats when it has
        // one); longer patterns keep their first two.
        ("_CGContextSetLineDash", |m| {
            let (phase, lengths, count) = (m.d(0), m.x(1), m.x(2));
            let dash = match count {
                0 => None,
                n if lengths != 0 => {
                    let l = floats(lengths, n.min(2) as usize);
                    let (on, off) = (l[0], *l.get(1).unwrap_or(&l[0]));
                    (on + off > 0.0).then_some([on, off, phase])
                }
                _ => None,
            };
            edit(m, |d| d.gs.dash = dash)
        }),
        // State the recording doesn't keep: line joins, antialiasing,
        // blend modes, shadows and text modes.
        ("_CGContextSetLineJoin", |_| Ok(())),
        ("_CGContextSetMiterLimit", |_| Ok(())),
        ("_CGContextSetFlatness", |_| Ok(())),
        ("_CGContextSetShouldAntialias", |_| Ok(())),
        ("_CGContextSetAllowsAntialiasing", |_| Ok(())),
        ("_CGContextSetShouldSmoothFonts", |_| Ok(())),
        ("_CGContextSetAllowsFontSmoothing", |_| Ok(())),
        ("_CGContextSetShouldSubpixelPositionFonts", |_| Ok(())),
        ("_CGContextSetShouldSubpixelQuantizeFonts", |_| Ok(())),
        ("_CGContextSetInterpolationQuality", |_| Ok(())),
        ("_CGContextSetBlendMode", |_| Ok(())),
        ("_CGContextSetShadow", |_| Ok(())),
        ("_CGContextSetShadowWithColor", |_| Ok(())),
        ("_CGContextSetTextDrawingMode", |_| Ok(())),
        ("_CGContextSetCharacterSpacing", |_| Ok(())),
        ("_CGContextSetTextMatrix", |m| {
            let t = Affine::at(m.x(1));
            edit(m, |d| d.text_matrix = Some(t))
        }),
        ("_CGContextGetTextMatrix", |m| {
            let t = with(m.x(0), |d| d.text_matrix.unwrap_or(Affine::IDENTITY))
                .unwrap_or(Affine::IDENTITY);
            // A CGAffineTransform is returned through x8.
            write_affine(m.x(8), &t);
            Ok(())
        }),
        ("_CGContextSetAllowsFontSubpixelPositioning", |_| Ok(())),
        ("_CGContextSetAllowsFontSubpixelQuantization", |_| Ok(())),
        ("_CGContextSetTextPosition", |_| Ok(())),
        ("_CGContextBeginTransparencyLayer", |_| Ok(())),
        ("_CGContextBeginTransparencyLayerWithRect", |_| Ok(())),
        ("_CGContextEndTransparencyLayer", |_| Ok(())),
        ("_CGContextFlush", |_| Ok(())),
        ("_CGContextSynchronize", |_| Ok(())),
        ("_CGContextFillRect", |m| {
            let r = rect_arg(m, 0);
            edit(m, |d| {
                let els = d.rect_path(r);
                d.fill_path(els)
            })
        }),
        ("_CGContextFillRects", |m| {
            let (ptr, n) = (m.x(1), m.x(2) as usize);
            let v = floats(ptr, n * 4);
            edit(m, |d| {
                for r in v.as_chunks::<4>().0.iter() {
                    let els = d.rect_path(Rect::new(r[0], r[1], r[2], r[3]));
                    d.fill_path(els);
                }
            })
        }),
        ("_CGContextStrokeRect", |m| {
            let r = rect_arg(m, 0);
            edit(m, |d| {
                let els = d.rect_path(r);
                d.stroke_path(els)
            })
        }),
        ("_CGContextStrokeRectWithWidth", |m| {
            let (r, w) = (rect_arg(m, 0), m.d(4));
            edit(m, |d| {
                let saved = d.gs.line_width;
                d.gs.line_width = w;
                let els = d.rect_path(r);
                d.stroke_path(els);
                d.gs.line_width = saved;
            })
        }),
        // A bitmap context zeroes the pixels. A recording can't erase what
        // is under it; the backing store starts out clear, so clearing
        // leaves what was there.
        ("_CGContextClearRect", |m| {
            let r = rect_arg(m, 0);
            edit(m, |d| {
                if let Some(b) = &d.bitmap {
                    let mut p = PathData::default();
                    p.add_rect(&d.gs.ctm, r.standardized());
                    b.clear(p.bounds(true));
                }
            })
        }),
        ("_CGContextFillEllipseInRect", |m| {
            let r = rect_arg(m, 0);
            edit(m, |d| {
                let mut p = PathData::default();
                p.add_ellipse(&d.gs.ctm, r.standardized());
                d.fill_path(p.els)
            })
        }),
        ("_CGContextStrokeEllipseInRect", |m| {
            let r = rect_arg(m, 0);
            edit(m, |d| {
                let mut p = PathData::default();
                p.add_ellipse(&d.gs.ctm, r.standardized());
                d.stroke_path(p.els)
            })
        }),
        ("_CGContextStrokeLineSegments", |m| {
            let (ptr, n) = (m.x(1), m.x(2) as usize);
            let v = floats(ptr, n * 2);
            edit(m, |d| {
                let mut p = PathData::default();
                for s in v.as_chunks::<4>().0.iter() {
                    p.move_to(d.gs.ctm.apply(Point { x: s[0], y: s[1] }));
                    p.line_to(d.gs.ctm.apply(Point { x: s[2], y: s[3] }));
                }
                d.stroke_path(p.els)
            })
        }),
        ("_CGContextBeginPath", |m| {
            edit(m, |d| d.path = PathData::default())
        }),
        ("_CGContextMoveToPoint", |m| {
            add_to_path(m, |p, t, m| p.move_to(t.apply(point_arg(m, 0))))
        }),
        ("_CGContextAddLineToPoint", |m| {
            add_to_path(m, |p, t, m| p.line_to(t.apply(point_arg(m, 0))))
        }),
        ("_CGContextAddCurveToPoint", |m| {
            add_to_path(m, |p, t, m| {
                p.cubic_to(
                    t.apply(point_arg(m, 0)),
                    t.apply(point_arg(m, 2)),
                    t.apply(point_arg(m, 4)),
                )
            })
        }),
        ("_CGContextAddQuadCurveToPoint", |m| {
            add_to_path(m, |p, t, m| {
                p.quad_to(t.apply(point_arg(m, 0)), t.apply(point_arg(m, 2)))
            })
        }),
        ("_CGContextAddArc", |m| {
            add_to_path(m, |p, t, m| {
                p.arc(
                    t,
                    point_arg(m, 0),
                    m.d(2),
                    m.d(3),
                    m.d(4),
                    m.x(1) as u32 != 0,
                )
            })
        }),
        ("_CGContextAddArcToPoint", |m| {
            add_to_path(m, |p, t, m| {
                let p0 = p.current.unwrap_or_default();
                path::arc_to(p, t, p0, point_arg(m, 0), point_arg(m, 2), m.d(4))
            })
        }),
        ("_CGContextAddRect", |m| {
            add_to_path(m, |p, t, m| p.add_rect(t, rect_arg(m, 0).standardized()))
        }),
        ("_CGContextAddRects", |m| {
            let v = floats(m.x(1), m.x(2) as usize * 4);
            add_to_path(m, |p, t, _| {
                for r in v.as_chunks::<4>().0.iter() {
                    p.add_rect(t, Rect::new(r[0], r[1], r[2], r[3]).standardized());
                }
            })
        }),
        ("_CGContextAddLines", |m| {
            let v = floats(m.x(1), m.x(2) as usize * 2);
            add_to_path(m, |p, t, _| {
                for (i, q) in v.as_chunks::<2>().0.iter().enumerate() {
                    let q = t.apply(Point { x: q[0], y: q[1] });
                    if i == 0 {
                        p.move_to(q)
                    } else {
                        p.line_to(q)
                    }
                }
            })
        }),
        ("_CGContextAddEllipseInRect", |m| {
            add_to_path(m, |p, t, m| p.add_ellipse(t, rect_arg(m, 0).standardized()))
        }),
        ("_CGContextAddPath", |m| {
            let els = path::data(m.x(1));
            add_to_path(m, |p, t, _| {
                let moved = path::transformed(&els, t);
                p.els.extend(moved.els);
                p.start = moved.start.or(p.start);
                p.current = moved.current.or(p.current);
            })
        }),
        ("_CGContextClosePath", |m| edit(m, |d| d.path.close())),
        ("_CGContextIsPathEmpty", |m| {
            let v = with(m.x(0), |d| d.path.els.is_empty()).unwrap_or(true);
            ret(m, v as u64)
        }),
        ("_CGContextGetPathCurrentPoint", |m| {
            let p = with(m.x(0), |d| {
                let inv = invert(&d.gs.ctm);
                d.path.current.map(|p| inv.apply(p)).unwrap_or_default()
            })
            .unwrap_or_default();
            crate::uikit::ret_point(m, p)
        }),
        ("_CGContextGetPathBoundingBox", |m| {
            let r = with(m.x(0), |d| {
                if d.path.els.is_empty() {
                    return super::NULL;
                }
                path::transformed(&d.path, &invert(&d.gs.ctm)).bounds(false)
            })
            .unwrap_or(super::NULL);
            ret_rect(m, r)
        }),
        ("_CGContextCopyPath", |m| {
            let d = with(m.x(0), |d| path::transformed(&d.path, &invert(&d.gs.ctm)))
                .unwrap_or_default();
            ret(m, path::new(d))
        }),
        ("_CGContextReplacePathWithStrokedPath", |_| Ok(())),
        ("_CGContextFillPath", |m| edit(m, |d| draw_path(d, 0))),
        ("_CGContextEOFillPath", |m| edit(m, |d| draw_path(d, 1))),
        ("_CGContextStrokePath", |m| edit(m, |d| draw_path(d, 2))),
        ("_CGContextDrawPath", |m| {
            let mode = m.x(1);
            edit(m, |d| draw_path(d, mode))
        }),
        ("_CGContextClipToRect", |m| {
            let r = rect_arg(m, 0);
            edit(m, |d| d.clip_to(r))
        }),
        ("_CGContextClipToMask", clip_to_mask),
        ("_CGContextClipToRects", |m| {
            let v = floats(m.x(1), m.x(2) as usize * 4);
            edit(m, |d| {
                // The union of the rectangles' bounds.
                let mut b: Option<Rect> = None;
                for r in v.as_chunks::<4>().0.iter() {
                    let r = Rect::new(r[0], r[1], r[2], r[3]).standardized();
                    b = Some(match b {
                        None => r,
                        Some(u) => {
                            let x0 = u.x.min(r.x);
                            let y0 = u.y.min(r.y);
                            Rect::new(
                                x0,
                                y0,
                                u.max_x().max(r.max_x()) - x0,
                                u.max_y().max(r.max_y()) - y0,
                            )
                        }
                    });
                }
                if let Some(b) = b {
                    d.clip_to(b);
                }
            })
        }),
        // Clips to the current path's bounds: the recording keeps
        // rectangular clips only.
        ("_CGContextClip", |m| clip_to_path(m, false)),
        ("_CGContextEOClip", |m| clip_to_path(m, true)),
        ("_CGContextGetClipBoundingBox", |m| {
            let r = with(m.x(0), |d| {
                let c =
                    d.gs.clip
                        .unwrap_or(Rect::new(0.0, 0.0, d.size.width, d.size.height));
                let mut p = PathData::default();
                p.add_rect(&invert(&d.gs.ctm), c);
                p.bounds(true)
            })
            .unwrap_or(super::NULL);
            ret_rect(m, r)
        }),
        ("_CGContextDrawImage", |m| {
            let (r, img) = (rect_arg(m, 0), m.x(1));
            draw_image(m.x(0), r, img);
            Ok(())
        }),
        ("_CGContextGetTypeID", |m| ret(m, 60)),
    ]
}

/// `CGContextClipToMask(c, rect, mask)`: later drawing shows only where the
/// mask image covers `rect`, by its alpha (or its grey level, for an image
/// without alpha), with the image's top row at the rectangle's top in user
/// space as Quartz draws images (so at the bottom on screen unless the CTM
/// flips y, as apps that tint images do). Solid fills honour it; other
/// drawing is clipped to the rectangle.
fn clip_to_mask(m: &mut dyn Machine) -> Result<()> {
    let (ctx, img) = (m.x(0), m.x(1));
    let r = rect_arg(m, 0);
    let bitmap = crate::uikit::image::image_ops(img, Rect::new(0.0, 0.0, 1.0, 1.0))
        .into_iter()
        .find_map(|op| match op {
            DrawOp::Image { bitmap, .. } => Some(bitmap),
            _ => None,
        });
    with(ctx, |d| {
        d.clip_to(r);
        let Some(b) = bitmap else {
            return;
        };
        let mut p = PathData::default();
        p.add_rect(&d.gs.ctm, r.standardized());
        let rect = p.bounds(true);
        // Quartz puts the image's first row at the user-space top (max y):
        // on screen that is the top only when the CTM flips y.
        let flipped = d.gs.ctm.0[3] < 0.0;
        let has_alpha = b.rgba.as_chunks::<4>().0.iter().any(|px| px[3] != 255);
        let (w, h) = (b.width as usize, b.height as usize);
        let mut coverage = vec![0u8; w * h];
        for y in 0..h {
            let src = if flipped { y } else { h - 1 - y };
            for x in 0..w {
                let px = &b.rgba[(src * w + x) * 4..(src * w + x) * 4 + 4];
                coverage[y * w + x] = if has_alpha {
                    px[3]
                } else {
                    ((px[0] as u32 + px[1] as u32 + px[2] as u32) / 3) as u8
                };
            }
        }
        d.masks.push(ClipMask {
            rect,
            width: b.width,
            height: b.height,
            coverage,
        });
        d.gs.mask = Some(d.masks.len() - 1);
    });
    Ok(())
}

/// `CGContextClip` and `CGContextEOClip`. Drawing is clipped to the path
/// itself, until the graphics state is restored.
fn clip_to_path(m: &mut dyn Machine, even_odd: bool) -> Result<()> {
    edit(m, |d| {
        let p = std::mem::take(&mut d.path);
        if !p.els.is_empty() {
            let b = p.bounds(false);
            d.gs.clip = clip_intersection(d.gs.clip, Some(b));
            d.emit(DrawOp::PushClip {
                path: p.els,
                even_odd,
            });
            d.gs.path_clips += 1;
        }
    })
}

/// Draws a PDF page into a context: the page's paths through the context's
/// transform, colours and clips (PDFKit's `-[PDFPage drawWithBox:toContext:]`).
pub(crate) struct PdfSink(pub Id);

fn placed_path(t: &Affine, path: Vec<PathEl>) -> Vec<PathEl> {
    path.into_iter()
        .map(|el| match el {
            PathEl::MoveTo(p) => PathEl::MoveTo(t.apply(p)),
            PathEl::LineTo(p) => PathEl::LineTo(t.apply(p)),
            PathEl::QuadTo(a, p) => PathEl::QuadTo(t.apply(a), t.apply(p)),
            PathEl::CubicTo(a, b, p) => PathEl::CubicTo(t.apply(a), t.apply(b), t.apply(p)),
            PathEl::Close => PathEl::Close,
        })
        .collect()
}

impl super::pdf::Sink for PdfSink {
    fn save(&mut self) {
        with(self.0, |d| {
            let g = d.gs;
            d.stack.push(g);
        });
    }
    fn restore(&mut self) {
        with(self.0, |d| {
            if let Some(g) = d.stack.pop() {
                for _ in g.path_clips..d.gs.path_clips {
                    d.emit(DrawOp::PopClip);
                }
                d.gs = g;
            }
        });
    }
    fn concat(&mut self, t: Affine) {
        with(self.0, |d| d.gs.ctm = t.then(&d.gs.ctm));
    }
    fn fill(&mut self, path: Vec<PathEl>, color: Color, even_odd: bool) {
        with(self.0, |d| {
            let els = placed_path(&d.gs.ctm, path);
            let old = d.gs.fill;
            d.gs.fill = color;
            if even_odd {
                d.fill_path_even_odd(els);
            } else {
                d.fill_path(els);
            }
            d.gs.fill = old;
        });
    }
    fn stroke(&mut self, path: Vec<PathEl>, color: Color, width: f64) {
        with(self.0, |d| {
            let els = placed_path(&d.gs.ctm, path);
            let (old, old_width) = (d.gs.stroke, d.gs.line_width);
            d.gs.stroke = color;
            d.gs.line_width = width;
            d.stroke_path(els);
            d.gs.stroke = old;
            d.gs.line_width = old_width;
        });
    }
    fn clip(&mut self, path: Vec<PathEl>, even_odd: bool) {
        with(self.0, |d| {
            let els = placed_path(&d.gs.ctm, path);
            let p = PathData {
                els,
                ..Default::default()
            };
            let b = p.bounds(false);
            d.gs.clip = clip_intersection(d.gs.clip, Some(b));
            d.emit(DrawOp::PushClip {
                path: p.els,
                even_odd,
            });
            d.gs.path_clips += 1;
        });
    }
}

/// The ops recorded so far, with the path clips still open closed.
pub fn recorded_ops(ctx: Id) -> Vec<DrawOp> {
    with(ctx, |d| {
        let mut ops = d.ops.clone();
        ops.extend((0..d.gs.path_clips).map(|_| DrawOp::PopClip));
        ops
    })
    .unwrap_or_default()
}

/// Draws a `UIImage` (which also stands in for `CGImage`) filling a
/// user-space rectangle. Core Graphics would draw it upside down in a
/// UIKit context; the recording draws it upright.
pub fn draw_image(ctx: Id, r: Rect, img: Id) {
    // A bitmap context draws the image upright too: in device space (y
    // down), where its output-space rectangle lands.
    let device = with(ctx, |d| {
        let b = d.bitmap.as_ref()?;
        let mut p = PathData::default();
        p.add_rect(&d.gs.ctm, r.standardized());
        let h = b.height as f64;
        let flip = |r: Rect| Rect::new(r.x, h - r.max_y(), r.width, r.height);
        Some((flip(p.bounds(true)), d.gs.alpha, d.gs.clip.map(flip)))
    })
    .flatten();
    if let Some((rect, alpha, clip)) = device {
        let ops = crate::uikit::image::image_ops(img, rect);
        let p = crate::graphics::Placement {
            sx: 1.0,
            sy: 1.0,
            dx: 0.0,
            dy: 0.0,
        };
        with(ctx, |d| {
            if let Some(b) = &mut d.bitmap {
                for op in &ops {
                    b.draw(&op.placed(&p, alpha, clip));
                }
            }
        });
        return;
    }
    let ops = crate::uikit::image::image_ops(img, r.standardized());
    with(ctx, |d| {
        let [a, _, _, dd, tx, ty] = d.gs.ctm.0;
        let p = crate::graphics::Placement {
            sx: a,
            sy: dd,
            dx: tx,
            dy: ty,
        };
        let (alpha, clip) = (d.gs.alpha, d.gs.clip);
        d.ops
            .extend(ops.iter().map(|op| op.placed(&p, alpha, clip)));
    });
}

pub(crate) fn setup(nsobject: Class) {
    let cls = objc::define_class("CGContext", Some(nsobject), true);
    CLASS.with(|c| c.set(cls));
}
