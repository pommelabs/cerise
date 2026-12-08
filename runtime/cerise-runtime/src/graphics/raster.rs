//! The rasteriser: turns display-list ops into pixels with
//! [tiny-skia](https://github.com/linebender/tiny-skia). It is the one
//! place paths, glyphs and images become pixels, as Core Graphics is on
//! iOS: a bitmap context (`CGBitmapContextCreate`) draws through it into
//! the app's buffer, and a host draws the screen's display lists through
//! it, adding what a compositor does (layers, caching, shadows and
//! backdrop blurs) around it.
//!
//! Geometry is in points and `scale` device pixels per point, y down,
//! with the pixmap's top left at the origin.

use std::collections::HashMap;
use std::sync::Arc;

use tiny_skia::{
    FillRule, FilterQuality, IntRect, Mask, Paint, PathBuilder, Pattern, Pixmap, PixmapMut,
    PixmapRef, PremultipliedColorU8, SpreadMode, Transform,
};

use super::{Bitmap, Color, PathEl, Point, Rect, Stroke};
use crate::text::{self, Face};

/// A glyph rasterised at a pixel size: its metrics and one coverage
/// byte per pixel, rows from the top.
pub type Glyph = (fontdue::Metrics, Vec<u8>);

/// Rasterises glyph `id` of `face` at `size` points and `scale`.
pub fn rasterize_glyph(face: Face, size: f64, scale: f64, id: u16) -> Glyph {
    text::rasterize(face, id, (size * scale) as f32)
}

/// Rasterised glyphs, by face, pixel size and glyph.
#[derive(Default)]
pub struct Glyphs(HashMap<(Face, u32, u16), Arc<Glyph>>);

impl Glyphs {
    /// Glyph `id` of `face` at `size` points and `scale`, rasterised the
    /// first time it is asked for.
    pub fn get(&mut self, face: Face, size: f64, scale: f64, id: u16) -> Arc<Glyph> {
        let px = (size * scale) as f32;
        self.0
            .entry((face, px.to_bits(), id))
            .or_insert_with(|| Arc::new(text::rasterize(face, id, px)))
            .clone()
    }
}

/// `bitmap` (straight RGBA) as premultiplied pixels to draw from.
pub fn premultiplied(bitmap: &Bitmap) -> Option<Pixmap> {
    let mut src = Pixmap::new(bitmap.width, bitmap.height)?;
    for (px, rgba) in src
        .pixels_mut()
        .iter_mut()
        .zip(bitmap.rgba.as_chunks::<4>().0)
    {
        *px = tiny_skia::ColorU8::from_rgba(rgba[0], rgba[1], rgba[2], rgba[3]).premultiply();
    }
    Some(src)
}

/// A path in points as tiny-skia's; `None` when it is empty.
pub fn build_path(path: &[PathEl]) -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    let f = |v: f64| v as f32;
    for el in path {
        match *el {
            PathEl::MoveTo(p) => pb.move_to(f(p.x), f(p.y)),
            PathEl::LineTo(p) => pb.line_to(f(p.x), f(p.y)),
            PathEl::QuadTo(a, p) => pb.quad_to(f(a.x), f(a.y), f(p.x), f(p.y)),
            PathEl::CubicTo(a, b, p) => pb.cubic_to(f(a.x), f(a.y), f(b.x), f(b.y), f(p.x), f(p.y)),
            PathEl::Close => pb.close(),
        }
    }
    pb.finish()
}

/// A solid paint of `color`, not antialiased.
pub fn paint(color: Color) -> Paint<'static> {
    let mut p = Paint::default();
    // Extended-range components (a Display P3 colour from a nib, as sRGB,
    // can have red past 1) are clamped to what an sRGB pixel holds, not
    // dropped as invalid.
    let c = |v: f64| v.clamp(0.0, 1.0) as f32;
    p.set_color(
        tiny_skia::Color::from_rgba(c(color.r), c(color.g), c(color.b), c(color.a))
            .unwrap_or(tiny_skia::Color::TRANSPARENT),
    );
    p.anti_alias = false;
    p
}

/// Snaps a rectangle in points to whole device pixels.
pub fn pixel_rect(scale: f64, r: Rect) -> Option<IntRect> {
    let x0 = (r.x * scale).round() as i32;
    let y0 = (r.y * scale).round() as i32;
    let x1 = (r.max_x() * scale).round() as i32;
    let y1 = (r.max_y() * scale).round() as i32;
    IntRect::from_ltrb(x0, y0, x1, y1)
}

/// The extent `[x0, y0, x1, y1]` of a path's points, in points.
pub fn path_extent(path: &[PathEl]) -> Option<[f64; 4]> {
    let mut r: Option<[f64; 4]> = None;
    let mut add = |p: Point| {
        r = Some(match r {
            None => [p.x, p.y, p.x, p.y],
            Some([x0, y0, x1, y1]) => [x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y)],
        });
    };
    for el in path {
        match *el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => add(p),
            PathEl::QuadTo(a, p) => {
                add(a);
                add(p);
            }
            PathEl::CubicTo(a, b, p) => {
                add(a);
                add(b);
                add(p);
            }
            PathEl::Close => {}
        }
    }
    r.filter(|r| r.iter().all(|v| v.is_finite()))
}

/// The device pixels `(x0, y0, x1, y1)` a path can touch: its extent
/// grown by `by` points, and a pixel for antialiasing.
pub fn path_pixels(scale: f64, path: &[PathEl], by: f64) -> Option<[i32; 4]> {
    let [x0, y0, x1, y1] = path_extent(path)?;
    Some([
        ((x0 - by) * scale).floor() as i32 - 1,
        ((y0 - by) * scale).floor() as i32 - 1,
        ((x1 + by) * scale).ceil() as i32 + 1,
        ((y1 + by) * scale).ceil() as i32 + 1,
    ])
}

/// How far a stroke reaches out from its path, in points: half its width
/// to the side, more at a mitred corner.
pub fn stroke_reach(stroke: Option<Stroke>) -> f64 {
    stroke.map_or(0.0, |s| s.width * 2.0)
}

/// Whether a clip rectangle (points) cuts into what a path drawn with
/// `stroke` touches, so that drawing it needs a clip mask.
pub fn clip_cuts(scale: f64, path: &[PathEl], stroke: Option<Stroke>, clip: Rect) -> bool {
    let Some([x0, y0, x1, y1]) = path_pixels(scale, path, stroke_reach(stroke)) else {
        return true;
    };
    let Some(c) = pixel_rect(scale, clip) else {
        return true;
    };
    !(x0 >= c.left() && y0 >= c.top() && x1 <= c.right() && y1 <= c.bottom())
}

/// A `width`×`height` mask that is opaque inside `clip` (points, snapped
/// to device pixels).
pub fn rect_mask(width: u32, height: u32, scale: f64, clip: Rect) -> Option<Mask> {
    let r = pixel_rect(scale, clip)?;
    let mut mask = Mask::new(width, height)?;
    let mut rect = PathBuilder::new();
    rect.push_rect(r.to_rect());
    if let Some(rect) = rect.finish() {
        mask.fill_path(&rect, FillRule::Winding, false, Transform::identity());
    }
    Some(mask)
}

/// Narrows `mask` to a clip rectangle in points, snapped to device
/// pixels as [`rect_mask`] snaps it.
pub fn intersect_rect(mask: &mut Mask, scale: f64, clip: Rect) {
    let Some(r) = pixel_rect(scale, clip) else {
        mask.clear();
        return;
    };
    let mut rect = PathBuilder::new();
    rect.push_rect(r.to_rect());
    match rect.finish() {
        Some(rect) => mask.intersect_path(&rect, FillRule::Winding, false, Transform::identity()),
        None => mask.clear(),
    }
}

/// The antialiased coverage mask of a clip path given in points; `None`
/// when the path is empty.
pub fn clip_mask(
    width: u32,
    height: u32,
    scale: f64,
    path: &[PathEl],
    even_odd: bool,
) -> Option<Mask> {
    let p = build_path(path)?;
    let mut mask = Mask::new(width, height)?;
    mask.fill_path(&p, fill_rule(even_odd), true, device(scale));
    Some(mask)
}

/// Narrows `mask` to the inside of a clip path given in points.
pub fn intersect_path(mask: &mut Mask, scale: f64, path: &[PathEl], even_odd: bool) {
    match build_path(path) {
        Some(p) => mask.intersect_path(&p, fill_rule(even_odd), true, device(scale)),
        None => mask.clear(),
    }
}

/// A mask that is the opacity of a linear gradient from `start` to `end`
/// (points) through `stops`, inside `rect` and empty outside it.
pub fn gradient_mask(
    width: u32,
    height: u32,
    scale: f64,
    rect: Rect,
    start: Point,
    end: Point,
    stops: &[(f64, f64)],
) -> Option<Mask> {
    let mut alpha = Pixmap::new(width, height)?;
    let area = tiny_skia::Rect::from_xywh(
        rect.x as f32,
        rect.y as f32,
        rect.width as f32,
        rect.height as f32,
    )?;
    let black = |a: f64| tiny_skia::Color::from_rgba(0.0, 0.0, 0.0, a.clamp(0.0, 1.0) as f32);
    let shader = match stops {
        [] => return None,
        [(_, a)] => tiny_skia::Shader::SolidColor(black(*a)?),
        _ => tiny_skia::LinearGradient::new(
            tiny_skia::Point::from_xy(start.x as f32, start.y as f32),
            tiny_skia::Point::from_xy(end.x as f32, end.y as f32),
            stops
                .iter()
                .map(|&(t, a)| {
                    tiny_skia::GradientStop::new(
                        t as f32,
                        black(a).unwrap_or(tiny_skia::Color::BLACK),
                    )
                })
                .collect(),
            SpreadMode::Pad,
            Transform::identity(),
        )
        // Start and end at one point: the last stop's opacity.
        .unwrap_or(tiny_skia::Shader::SolidColor(black(
            stops[stops.len() - 1].1,
        )?)),
    };
    let paint = Paint {
        shader,
        anti_alias: true,
        ..Default::default()
    };
    alpha.fill_rect(area, &paint, device(scale), None);
    Some(Mask::from_pixmap(
        alpha.as_ref(),
        tiny_skia::MaskType::Alpha,
    ))
}

fn fill_rule(even_odd: bool) -> FillRule {
    if even_odd {
        FillRule::EvenOdd
    } else {
        FillRule::Winding
    }
}

fn device(scale: f64) -> Transform {
    Transform::from_scale(scale as f32, scale as f32)
}

/// The whole pixmap, as a pixel rectangle.
fn whole(pixmap: &PixmapMut) -> Option<IntRect> {
    IntRect::from_xywh(0, 0, pixmap.width(), pixmap.height())
}

/// Fills a rectangle in points, snapped to device pixels, inside `clip`
/// and `mask`.
pub fn fill(
    pixmap: &mut PixmapMut,
    scale: f64,
    rect: Rect,
    color: Color,
    clip: Option<Rect>,
    mask: Option<&Mask>,
) {
    let rect = match clip {
        Some(c) => match rect.intersection(&c) {
            Some(r) => r,
            None => return,
        },
        None => rect,
    };
    // Cut to the pixmap first: tiny-skia rounds a rectangle's negative
    // top or left towards zero when it doesn't antialias, which fills one
    // row or column too many.
    if let Some(r) = pixel_rect(scale, rect)
        .zip(whole(pixmap))
        .and_then(|(r, s)| r.intersect(&s))
    {
        pixmap.fill_rect(r.to_rect(), &paint(color), Transform::identity(), mask);
    }
}

/// Fills or strokes a path given in points, antialiased, inside `mask`.
/// A clip rectangle that [`clip_cuts`] the path goes into the mask.
pub fn draw_path(
    pixmap: &mut PixmapMut,
    scale: f64,
    path: &[PathEl],
    color: Color,
    stroke: Option<Stroke>,
    mask: Option<&Mask>,
) {
    let Some(p) = build_path(path) else {
        return;
    };
    let mut paint = paint(color);
    paint.anti_alias = true;
    let t = device(scale);
    match stroke {
        Some(s) => {
            let stroke = tiny_skia::Stroke {
                width: s.width as f32,
                line_cap: if s.round_cap {
                    tiny_skia::LineCap::Round
                } else {
                    tiny_skia::LineCap::Butt
                },
                dash: s.dash.and_then(|d| {
                    tiny_skia::StrokeDash::new(vec![d.on as f32, d.off as f32], d.phase as f32)
                }),
                ..Default::default()
            };
            pixmap.stroke_path(&p, &paint, &stroke, t, mask);
        }
        None => pixmap.fill_path(&p, &paint, FillRule::Winding, t, mask),
    }
}

/// Draws `src` (premultiplied) scaled to fill `rect` (in points). Pixels
/// outside the clip, `mask` and the image's snapped device rectangle are
/// left alone. Pixel-for-pixel copies stay exact; anything scaled is
/// filtered.
pub fn draw_image(
    pixmap: &mut PixmapMut,
    scale: f64,
    rect: Rect,
    src: PixmapRef,
    alpha: f64,
    clip: Option<Rect>,
    mask: Option<&Mask>,
) {
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return;
    }
    let Some(dest) = pixel_rect(scale, rect) else {
        return;
    };
    let area = match clip {
        Some(c) => match pixel_rect(scale, c).and_then(|c| c.intersect(&dest)) {
            Some(r) => r,
            None => return,
        },
        None => dest,
    };
    let (sx, sy) = (
        dest.width() as f32 / src.width() as f32,
        dest.height() as f32 / src.height() as f32,
    );
    let quality = if sx == 1.0 && sy == 1.0 {
        FilterQuality::Nearest
    } else {
        FilterQuality::Bilinear
    };
    let transform = Transform::from_row(sx, 0.0, 0.0, sy, dest.x() as f32, dest.y() as f32);
    let mut paint = Paint {
        shader: Pattern::new(
            src,
            SpreadMode::Pad,
            quality,
            alpha.clamp(0.0, 1.0) as f32,
            transform,
        ),
        ..Paint::default()
    };
    paint.anti_alias = false;
    // Cut to the pixmap, as `fill` does.
    if let Some(area) = whole(pixmap).and_then(|s| area.intersect(&s)) {
        pixmap.fill_rect(area.to_rect(), &paint, Transform::identity(), mask);
    }
}

/// The device pixels `(x0, y0, x1, y1)` a glyph drawn with its baseline
/// origin at `x`, `y` (points) covers.
pub fn glyph_pixels(glyph: &Glyph, scale: f64, x: f64, y: f64) -> [i32; 4] {
    let m = &glyph.0;
    let left = (x * scale).round() as i32 + m.xmin;
    let top = (y * scale).round() as i32 - m.height as i32 - m.ymin;
    [left, top, left + m.width as i32, top + m.height as i32]
}

/// Draws a rasterised glyph with its baseline origin at `x`, `y`
/// (points), in `color`, inside the clip (snapped to device pixels) and
/// `mask`.
#[allow(clippy::too_many_arguments)]
pub fn draw_glyph(
    pixmap: &mut PixmapMut,
    glyph: &Glyph,
    scale: f64,
    color: Color,
    x: f64,
    y: f64,
    clip: Option<Rect>,
    mask: Option<&Mask>,
) {
    let (metrics, coverage) = (&glyph.0, &glyph.1);
    if metrics.width == 0 || metrics.height == 0 {
        return;
    }
    let [left, top, ..] = glyph_pixels(glyph, scale, x, y);
    let clip = clip.and_then(|c| pixel_rect(scale, c));
    let (pw, ph) = (pixmap.width() as i32, pixmap.height() as i32);
    let pixels = pixmap.pixels_mut();
    for row in 0..metrics.height as i32 {
        for col in 0..metrics.width as i32 {
            let (px, py) = (left + col, top + row);
            if px < 0 || py < 0 || px >= pw || py >= ph {
                continue;
            }
            if let Some(c) = clip {
                if px < c.left() || py < c.top() || px >= c.right() || py >= c.bottom() {
                    continue;
                }
            }
            let i = (py * pw + px) as usize;
            let mut a = coverage[(row * metrics.width as i32 + col) as usize] as f64 / 255.0;
            if let Some(m) = mask {
                a *= m.data()[i] as f64 / 255.0;
            }
            let a = a * color.a;
            if a <= 0.0 {
                continue;
            }
            pixels[i] = blend(pixels[i], color, a);
        }
    }
}

/// Source-over blending of a straight-alpha colour at alpha `a` onto a
/// premultiplied pixel.
pub fn blend(dst: PremultipliedColorU8, c: Color, a: f64) -> PremultipliedColorU8 {
    let mix = |d: u8, s: f64| {
        ((s * 255.0 * a) + d as f64 * (1.0 - a))
            .round()
            .clamp(0.0, 255.0) as u8
    };
    let alpha = ((a * 255.0) + dst.alpha() as f64 * (1.0 - a))
        .round()
        .clamp(0.0, 255.0) as u8;
    PremultipliedColorU8::from_rgba(
        mix(dst.red(), c.r),
        mix(dst.green(), c.g),
        mix(dst.blue(), c.b),
        alpha,
    )
    .unwrap_or(dst)
}
