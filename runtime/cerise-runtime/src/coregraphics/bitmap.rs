//! Bitmap contexts: a CGContext whose drawing fills pixels in a buffer,
//! as `CGBitmapContextCreate` makes. A bitmap context draws the same ops
//! a recording context records, through the same rasteriser
//! ([`crate::graphics::raster`]) a host draws the screen with, straight
//! into the buffer: fills, strokes, path clips, glyphs and images.
//! Shadows and backdrop blurs, which are compositor effects, aren't drawn.
//!
//! A bitmap context's output space is its pixel grid with the origin at
//! the bottom left, y up, as in Core Graphics. Ops are drawn in device
//! space, its pixel grid with the origin at the top left, y down.

use cerise_abi::{HostFn, Machine, Result};
use tiny_skia::{Mask, Pixmap, PixmapMut, PixmapPaint, Transform};

use super::context;
use crate::graphics::raster::{self, Glyphs};
use crate::graphics::{DrawOp, Placement, Rect, Size};
use crate::mem;

/// The buffer a bitmap context draws into, and what its drawing has
/// open: path clips and groups.
pub struct Target {
    pub data: u64,
    pub width: usize,
    pub height: usize,
    pub bytes_per_row: usize,
    bits_per_component: usize,
    /// Colour components: 1 for gray, 3 for RGB.
    components: usize,
    /// `CGBitmapInfo`: alpha info in the low 5 bits, byte order above.
    info: u32,
    owned: bool,
    /// The buffer's pixels as premultiplied RGBA, for buffers in another
    /// layout: only what an op draws on is read in and written back.
    shadow: Option<Pixmap>,
    /// Path clips and groups open, innermost last.
    open: Vec<Open>,
    glyphs: Glyphs,
}

/// A clip or group a bitmap context has open.
enum Open {
    /// Drawing is clipped to the mask, the intersection of every path
    /// clip open.
    Clip(Mask),
    /// Drawing goes into a layer, composited when the group closes:
    /// through a gradient mask (`None` shows nothing), or a transform.
    Mask(Pixmap, Option<Mask>),
    Transform(Pixmap, Transform),
}

impl Drop for Target {
    fn drop(&mut self) {
        if self.owned {
            mem::free(self.data);
        }
    }
}

/// Byte offsets of a pixel's channels.
struct Layout {
    bytes: usize,
    color: Vec<usize>,
    alpha: Option<usize>,
}

/// The pixel rectangle `[x0, y0, x1, y1]` two overlap in.
fn meet(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
    [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ]
}

fn clip_pixels(clip: Option<Rect>) -> [i32; 4] {
    match clip.and_then(|c| raster::pixel_rect(1.0, c)) {
        Some(c) => [c.left(), c.top(), c.right(), c.bottom()],
        None if clip.is_some() => [0; 4],
        None => [i32::MIN, i32::MIN, i32::MAX, i32::MAX],
    }
}

impl Target {
    #[allow(clippy::too_many_arguments)]
    fn new(
        data: u64,
        width: usize,
        height: usize,
        bytes_per_row: usize,
        bits_per_component: usize,
        components: usize,
        info: u32,
        owned: bool,
    ) -> Target {
        Target {
            data,
            width,
            height,
            bytes_per_row,
            bits_per_component,
            components,
            info,
            owned,
            shadow: None,
            open: Vec::new(),
            glyphs: Glyphs::default(),
        }
    }

    fn alpha_info(&self) -> u32 {
        self.info & 0x1f
    }

    fn premultiplied(&self) -> bool {
        matches!(self.alpha_info(), 1 | 2)
    }

    fn layout(&self) -> Option<Layout> {
        if self.bits_per_component != 8 {
            return None;
        }
        let alpha = self.alpha_info();
        // kCGImageAlphaOnly.
        if alpha == 7 {
            return Some(Layout {
                bytes: 1,
                color: Vec::new(),
                alpha: Some(0),
            });
        }
        let n = self.components;
        let has_alpha_byte = alpha != 0;
        let bytes = n + has_alpha_byte as usize;
        // Channels in big-endian order: alpha (or skip) first or last.
        let first = matches!(alpha, 2 | 4 | 6);
        let mut order: Vec<Option<usize>> = Vec::new();
        if has_alpha_byte && first {
            order.push(None);
        }
        order.extend((0..n).map(Some));
        if has_alpha_byte && !first {
            order.push(None);
        }
        // kCGBitmapByteOrder32Little / 16Little reverse the bytes in memory.
        let little = matches!(self.info & 0x7000, 0x1000 | 0x2000);
        if little && bytes > 1 {
            order.reverse();
        }
        let mut color = vec![0; n];
        let mut alpha_at = None;
        for (i, c) in order.iter().enumerate() {
            match c {
                Some(c) => color[*c] = i,
                None => alpha_at = Some(i),
            }
        }
        // Skipped bytes (NoneSkipFirst/Last) aren't alpha.
        if matches!(alpha, 5 | 6) {
            alpha_at = None;
        }
        Some(Layout {
            bytes,
            color,
            alpha: alpha_at,
        })
    }

    /// Whether the buffer is laid out as tiny-skia's pixmaps are
    /// (premultiplied RGBA bytes, rows back to back), so ops draw into
    /// it in place.
    fn native(&self, l: &Layout) -> bool {
        self.premultiplied()
            && l.bytes == 4
            && l.color == [0, 1, 2]
            && l.alpha == Some(3)
            && self.bytes_per_row == self.width * 4
    }

    /// Draws `op`, given in output space (y up), into the buffer.
    pub fn draw_output(&mut self, op: &DrawOp) {
        let flip = Placement {
            sx: 1.0,
            sy: -1.0,
            dx: 0.0,
            dy: self.height as f64,
        };
        self.draw(&op.placed(&flip, 1.0, None));
    }

    /// Draws `op`, given in device space (y down), into the buffer, or
    /// into the innermost group's layer while one is open.
    pub fn draw(&mut self, op: &DrawOp) {
        let Some(l) = self.layout() else {
            return;
        };
        if self.data == 0 {
            return;
        }
        let (w, h) = (self.width as u32, self.height as u32);
        match op {
            DrawOp::PushClip { path, even_odd } => {
                let mask = match self.clip_mask() {
                    Some(m) => {
                        let mut m = m.clone();
                        raster::intersect_path(&mut m, 1.0, path, *even_odd);
                        Some(m)
                    }
                    None => raster::clip_mask(w, h, 1.0, path, *even_odd),
                };
                let mask = mask.or_else(|| Mask::new(w, h));
                if let Some(m) = mask {
                    self.open.push(Open::Clip(m));
                }
                return;
            }
            DrawOp::PushGradientMask {
                rect,
                start,
                end,
                stops,
            } => {
                let mask = raster::gradient_mask(w, h, 1.0, *rect, *start, *end, stops);
                if let Some(layer) = Pixmap::new(w, h) {
                    self.open.push(Open::Mask(layer, mask));
                }
                return;
            }
            DrawOp::PushTransform {
                matrix: [a, b, c, d, tx, ty],
            } => {
                let t = Transform::from_row(
                    *a as f32, *b as f32, *c as f32, *d as f32, *tx as f32, *ty as f32,
                );
                if let Some(layer) = Pixmap::new(w, h) {
                    self.open.push(Open::Transform(layer, t));
                }
                return;
            }
            DrawOp::PopClip | DrawOp::PopTransform => {
                match self.open.pop() {
                    Some(Open::Mask(layer, mask)) => {
                        self.composite(&l, &layer, mask.as_ref(), None)
                    }
                    Some(Open::Transform(layer, t)) => self.composite(&l, &layer, None, Some(t)),
                    _ => {}
                }
                return;
            }
            // Compositor effects.
            DrawOp::Shadow { .. } | DrawOp::Backdrop { .. } => return,
            _ => {}
        }
        // Inside a group, drawing goes into its layer.
        let clip = self.clip_mask().cloned();
        if let Some(layer) = self.open.iter_mut().rev().find_map(|o| match o {
            Open::Mask(p, _) | Open::Transform(p, _) => Some(p),
            Open::Clip(_) => None,
        }) {
            paint_op(&mut layer.as_mut(), &mut self.glyphs, op, clip.as_ref());
            return;
        }
        let area = meet(self.op_pixels(op), [0, 0, w as i32, h as i32]);
        if area[2] <= area[0] || area[3] <= area[1] {
            return;
        }
        self.with_pixels(&l, area, |p, glyphs| paint_op(p, glyphs, op, clip.as_ref()));
    }

    /// The mask of the path clips open, if any.
    fn clip_mask(&self) -> Option<&Mask> {
        self.open.iter().rev().find_map(|o| match o {
            Open::Clip(m) => Some(m),
            _ => None,
        })
    }

    /// Composites a closing group's layer onto what is under it.
    fn composite(&mut self, l: &Layout, layer: &Pixmap, mask: Option<&Mask>, t: Option<Transform>) {
        let clip = self.clip_mask().cloned();
        let mask = match (mask, clip) {
            (Some(m), Some(c)) => {
                let mut m = m.clone();
                for (a, b) in m.data_mut().iter_mut().zip(c.data()) {
                    *a = ((*a as u16 * *b as u16 + 127) / 255) as u8;
                }
                Some(m)
            }
            (Some(m), None) => Some(m.clone()),
            (None, c) => c,
        };
        let draw = |p: &mut PixmapMut| {
            p.draw_pixmap(
                0,
                0,
                layer.as_ref(),
                &PixmapPaint {
                    quality: tiny_skia::FilterQuality::Bilinear,
                    ..Default::default()
                },
                t.unwrap_or_default(),
                mask.as_ref(),
            )
        };
        if let Some(parent) = self.open.iter_mut().rev().find_map(|o| match o {
            Open::Mask(p, _) | Open::Transform(p, _) => Some(p),
            Open::Clip(_) => None,
        }) {
            draw(&mut parent.as_mut());
            return;
        }
        let area = [0, 0, self.width as i32, self.height as i32];
        self.with_pixels(l, area, |p, _| draw(p));
    }

    /// The device pixels `op` can change, before clipping to the buffer.
    fn op_pixels(&mut self, op: &DrawOp) -> [i32; 4] {
        let snapped = |r: Rect| {
            raster::pixel_rect(1.0, r)
                .map_or([0; 4], |r| [r.left(), r.top(), r.right(), r.bottom()])
        };
        match op {
            DrawOp::Fill { rect, clip, .. } => meet(snapped(*rect), clip_pixels(*clip)),
            DrawOp::Image { rect, clip, .. } => meet(snapped(*rect), clip_pixels(*clip)),
            DrawOp::Path {
                path, stroke, clip, ..
            } => meet(
                raster::path_pixels(1.0, path, raster::stroke_reach(*stroke)).unwrap_or([0; 4]),
                clip_pixels(clip.map(|c| grow(c, 1.0))),
            ),
            DrawOp::Text {
                face,
                size,
                glyphs,
                clip,
                ..
            } => {
                let mut r = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
                for g in glyphs {
                    let glyph = self.glyphs.get(*face, *size, 1.0, g.id);
                    let b = raster::glyph_pixels(&glyph, 1.0, g.x, g.y);
                    r = [
                        r[0].min(b[0]),
                        r[1].min(b[1]),
                        r[2].max(b[2]),
                        r[3].max(b[3]),
                    ];
                }
                meet(r, clip_pixels(*clip))
            }
            _ => [0; 4],
        }
    }

    /// Runs `f` on the buffer as a pixmap. Pixels outside `area` (device
    /// pixels, inside the buffer) must not change.
    fn with_pixels(
        &mut self,
        l: &Layout,
        area: [i32; 4],
        f: impl FnOnce(&mut PixmapMut, &mut Glyphs),
    ) {
        let (w, h) = (self.width as u32, self.height as u32);
        if self.native(l) {
            // SAFETY: the buffer the app gave (or we made) holds `height`
            // rows of `bytes_per_row`, which is `width` pixels of 4 bytes.
            let bytes = unsafe {
                std::slice::from_raw_parts_mut(self.data as *mut u8, self.width * self.height * 4)
            };
            if let Some(mut p) = PixmapMut::from_bytes(bytes, w, h) {
                f(&mut p, &mut self.glyphs);
            }
            return;
        }
        let mut shadow = match self.shadow.take() {
            Some(s) => s,
            None => match Pixmap::new(w, h) {
                Some(s) => s,
                None => return,
            },
        };
        self.read(l, &mut shadow, area);
        f(&mut shadow.as_mut(), &mut self.glyphs);
        self.write(l, &shadow, area);
        self.shadow = Some(shadow);
    }

    /// The address of the pixel at `x`, `y` (rows from the top).
    fn at(&self, l: &Layout, x: usize, y: usize) -> u64 {
        self.data + (y * self.bytes_per_row + x * l.bytes) as u64
    }

    /// Reads `area` of the buffer into `to` as premultiplied RGBA.
    fn read(&self, l: &Layout, to: &mut Pixmap, area: [i32; 4]) {
        let premultiplied = self.premultiplied();
        let width = self.width;
        let pixels = to.pixels_mut();
        for y in area[1] as usize..area[3] as usize {
            for x in area[0] as usize..area[2] as usize {
                let p = self.at(l, x, y);
                // SAFETY: inside the buffer.
                let (c, a) = unsafe {
                    let a = l.alpha.map_or(255, |i| mem::read::<u8>(p + i as u64));
                    let c: Vec<u8> = l
                        .color
                        .iter()
                        .map(|&i| mem::read::<u8>(p + i as u64))
                        .collect();
                    (c, a)
                };
                let rgb = match c.len() {
                    0 => [0, 0, 0],
                    1 | 2 => [c[0]; 3],
                    _ => [c[0], c[1], c[2]],
                };
                let px = if premultiplied || l.alpha.is_none() {
                    // Clamped to alpha, as premultiplied pixels must be.
                    tiny_skia::PremultipliedColorU8::from_rgba(
                        rgb[0].min(a),
                        rgb[1].min(a),
                        rgb[2].min(a),
                        a,
                    )
                } else {
                    Some(tiny_skia::ColorU8::from_rgba(rgb[0], rgb[1], rgb[2], a).premultiply())
                };
                pixels[y * width + x] = px.unwrap_or(tiny_skia::PremultipliedColorU8::TRANSPARENT);
            }
        }
    }

    /// Writes `area` of `from` (premultiplied RGBA) to the buffer.
    fn write(&self, l: &Layout, from: &Pixmap, area: [i32; 4]) {
        let premultiplied = self.premultiplied();
        let pixels = from.pixels();
        for y in area[1] as usize..area[3] as usize {
            for x in area[0] as usize..area[2] as usize {
                let px = pixels[y * self.width + x];
                let (rgb, a) = if premultiplied || l.alpha.is_none() {
                    ([px.red(), px.green(), px.blue()], px.alpha())
                } else {
                    let c = px.demultiply();
                    ([c.red(), c.green(), c.blue()], c.alpha())
                };
                let p = self.at(l, x, y);
                // SAFETY: inside the buffer.
                unsafe {
                    if l.color.len() == 1 {
                        let v =
                            0.299 * rgb[0] as f64 + 0.587 * rgb[1] as f64 + 0.114 * rgb[2] as f64;
                        mem::write(p + l.color[0] as u64, v.round().clamp(0.0, 255.0) as u8);
                    } else {
                        for (c, &i) in l.color.iter().enumerate() {
                            mem::write(p + i as u64, rgb[c]);
                        }
                    }
                    if let Some(i) = l.alpha {
                        mem::write(p + i as u64, a);
                    }
                }
            }
        }
    }

    /// The buffer's pixels as straight RGBA, as `CGBitmapContextCreateImage`
    /// copies them.
    pub fn to_bitmap(&self) -> Option<crate::graphics::Bitmap> {
        let l = self.layout()?;
        if self.data == 0 {
            return None;
        }
        let premultiplied = self.premultiplied();
        let mut rgba = Vec::with_capacity(self.width * self.height * 4);
        for y in 0..self.height {
            for x in 0..self.width {
                let p = self.at(&l, x, y);
                // SAFETY: inside the buffer.
                let (a, c) = unsafe {
                    let a = match l.alpha {
                        Some(i) => mem::read::<u8>(p + i as u64),
                        None => 255,
                    };
                    let c: Vec<u8> = l
                        .color
                        .iter()
                        .map(|&i| mem::read::<u8>(p + i as u64))
                        .collect();
                    (a, c)
                };
                let mut rgb = match c.len() {
                    0 => [0, 0, 0],
                    1 | 2 => [c[0]; 3],
                    _ => [c[0], c[1], c[2]],
                };
                if premultiplied && a > 0 && a < 255 {
                    rgb = rgb.map(|v| ((v as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8);
                }
                rgba.extend_from_slice(&[rgb[0], rgb[1], rgb[2], a]);
            }
        }
        Some(crate::graphics::Bitmap {
            width: self.width as u32,
            height: self.height as u32,
            rgba,
        })
    }

    /// Sets every pixel to zero in a rectangle of output space.
    pub fn clear(&self, r: Rect) {
        let Some(l) = self.layout() else {
            return;
        };
        let r = r.standardized();
        let x0 = r.x.round().max(0.0) as usize;
        let x1 = (r.max_x().round().max(0.0) as usize).min(self.width);
        let y0 = (self.height as f64 - r.max_y()).round().max(0.0) as usize;
        let y1 = ((self.height as f64 - r.y).round().max(0.0) as usize).min(self.height);
        for y in y0..y1 {
            if x1 > x0 {
                let p = self.at(&l, x0, y);
                // SAFETY: inside the buffer.
                unsafe { std::ptr::write_bytes(p as *mut u8, 0, (x1 - x0) * l.bytes) };
            }
        }
    }
}

fn grow(r: Rect, by: f64) -> Rect {
    Rect::new(r.x - by, r.y - by, r.width + 2.0 * by, r.height + 2.0 * by)
}

/// Draws a drawing op (device space, one pixel a point) onto `pixmap`
/// through the rasteriser, inside `clip`, the path clips' mask.
fn paint_op(pixmap: &mut PixmapMut, glyphs: &mut Glyphs, op: &DrawOp, clip: Option<&Mask>) {
    match op {
        DrawOp::Fill {
            rect,
            color,
            clip: r,
        } => raster::fill(pixmap, 1.0, *rect, *color, *r, clip),
        DrawOp::Path {
            path,
            color,
            stroke,
            clip: r,
        } => {
            let cut = r.filter(|r| raster::clip_cuts(1.0, path, *stroke, *r));
            let mask = match (cut, clip) {
                (None, _) => None,
                (Some(r), Some(m)) => {
                    let mut m = m.clone();
                    raster::intersect_rect(&mut m, 1.0, r);
                    Some(m)
                }
                (Some(r), None) => match raster::rect_mask(pixmap.width(), pixmap.height(), 1.0, r)
                {
                    Some(m) => Some(m),
                    None => return,
                },
            };
            raster::draw_path(pixmap, 1.0, path, *color, *stroke, mask.as_ref().or(clip));
        }
        DrawOp::Image {
            rect,
            bitmap,
            alpha,
            clip: r,
        } => {
            if let Some(src) = raster::premultiplied(bitmap) {
                raster::draw_image(pixmap, 1.0, *rect, src.as_ref(), *alpha, *r, clip);
            }
        }
        DrawOp::Text {
            face,
            size,
            color,
            glyphs: gs,
            clip: r,
        } => {
            for g in gs {
                let glyph = glyphs.get(*face, *size, 1.0, g.id);
                raster::draw_glyph(pixmap, &glyph, 1.0, *color, g.x, g.y, *r, clip);
            }
        }
        _ => {}
    }
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn target<R>(ctx: u64, f: impl FnOnce(&Target) -> R) -> Option<R> {
    context::with(ctx, |d| d.bitmap.as_ref().map(f)).flatten()
}

/// `CGBitmapContextCreate(data, width, height, bitsPerComponent,
/// bytesPerRow, space, bitmapInfo)`.
fn create(m: &mut dyn Machine) -> Result<()> {
    let (data, width, height, bpc, mut bpr, space, info) = (
        m.x(0),
        m.x(1) as usize,
        m.x(2) as usize,
        m.x(3) as usize,
        m.x(4) as usize,
        m.x(5),
        m.x(6) as u32,
    );
    let components = if space == 0 {
        0
    } else {
        super::color::components_of(space)
    };
    let alpha = info & 0x1f;
    let bytes = (components + (alpha != 0) as usize) * bpc.max(1) / 8;
    if width == 0 || height == 0 || bytes == 0 {
        return ret(m, 0);
    }
    if bpr == 0 {
        bpr = (width * bytes + 15) & !15;
    }
    let (data, owned) = if data == 0 {
        (mem::alloc(bpr * height), true)
    } else {
        (data, false)
    };
    let ctx = context::new_recording(
        Size {
            width: width as f64,
            height: height as f64,
        },
        1.0,
    );
    context::with(ctx, |d| {
        d.bitmap = Some(Target::new(
            data, width, height, bpr, bpc, components, info, owned,
        ));
        // The recording's clip is y down; a bitmap is y up and unclipped
        // until the app clips it.
        d.clip_rect_output(None);
    });
    ret(m, ctx)
}

/// Draws `ops`, in points with y down, into a new `width` x `height`
/// image at `scale` pixels per point: a drawn image's pixels.
pub(crate) fn rasterize(
    ops: &[DrawOp],
    width: usize,
    height: usize,
    scale: f64,
) -> Option<crate::graphics::Bitmap> {
    let mut buf = vec![0u8; width.checked_mul(height)?.checked_mul(4)?];
    let mut t = Target::new(
        buf.as_mut_ptr() as u64,
        width,
        height,
        width * 4,
        8,
        3,
        // kCGImageAlphaPremultipliedLast.
        1,
        false,
    );
    let place = Placement {
        sx: scale,
        sy: scale,
        dx: 0.0,
        dy: 0.0,
    };
    for op in ops {
        t.draw(&op.placed(&place, 1.0, None));
    }
    let out = t.to_bitmap();
    drop(t);
    drop(buf);
    out
}

/// Pixels laid out as `CGImageCreate` describes them, as straight RGBA.
#[allow(clippy::too_many_arguments)]
pub(crate) fn image_from_pixels(
    bytes: &[u8],
    width: usize,
    height: usize,
    bits_per_component: usize,
    bits_per_pixel: usize,
    bytes_per_row: usize,
    components: usize,
    info: u32,
) -> Option<crate::graphics::Bitmap> {
    if width == 0
        || height == 0
        || bytes.len() < bytes_per_row * (height - 1) + width * bits_per_pixel / 8
    {
        return None;
    }
    let mut copy = bytes.to_vec();
    let t = Target::new(
        copy.as_mut_ptr() as u64,
        width,
        height,
        bytes_per_row,
        bits_per_component,
        components,
        info,
        false,
    );
    if t.layout()?.bytes * 8 != bits_per_pixel {
        return None;
    }
    let b = t.to_bitmap();
    drop(t);
    drop(copy);
    b
}

/// `CGImageCreate(width, height, bitsPerComponent, bitsPerPixel,
/// bytesPerRow, space, bitmapInfo, provider, decode, shouldInterpolate,
/// intent)`: the provider is the CFData holding the pixels.
fn image_create(m: &mut dyn Machine) -> Result<()> {
    let (w, h, bpc, bpp, bpr, space, info, provider) = (
        m.x(0) as usize,
        m.x(1) as usize,
        m.x(2) as usize,
        m.x(3) as usize,
        m.x(4) as usize,
        m.x(5),
        m.x(6) as u32,
        m.x(7),
    );
    let bytes = crate::foundation::data::bytes_of(provider);
    let components = if space == 0 {
        3
    } else {
        super::color::components_of(space)
    };
    let img = image_from_pixels(&bytes, w, h, bpc, bpp, bpr, components, info).map_or(0, |b| {
        crate::uikit::image::new_bitmap_image(std::sync::Arc::new(b), 1.0, None)
    });
    ret(m, img)
}

/// `CGImageCreateWithImageInRect(image, rect)`: the pixels inside `rect`
/// (in pixels, from the top left), or NULL when they don't meet.
fn image_in_rect(m: &mut dyn Machine) -> Result<()> {
    let img = m.x(0);
    let (x, y, w, h) = (m.d(0), m.d(1), m.d(2), m.d(3));
    let Some(src) = crate::uikit::image::bitmap_of(img) else {
        return ret(m, 0);
    };
    let (sw, sh) = (src.width as f64, src.height as f64);
    let (x0, y0) = (x.floor().max(0.0), y.floor().max(0.0));
    let (x1, y1) = ((x + w).ceil().min(sw), (y + h).ceil().min(sh));
    if !(x1 > x0 && y1 > y0) {
        return ret(m, 0);
    }
    let (x0, y0, x1, y1) = (x0 as usize, y0 as usize, x1 as usize, y1 as usize);
    let mut rgba = Vec::with_capacity((x1 - x0) * (y1 - y0) * 4);
    for row in y0..y1 {
        let start = (row * src.width as usize + x0) * 4;
        rgba.extend_from_slice(&src.rgba[start..start + (x1 - x0) * 4]);
    }
    let b = crate::graphics::Bitmap {
        width: (x1 - x0) as u32,
        height: (y1 - y0) as u32,
        rgba,
    };
    let v = crate::uikit::image::new_bitmap_image(std::sync::Arc::new(b), 1.0, None);
    ret(m, v)
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CGBitmapContextCreate", create),
        ("_CGImageCreate", image_create),
        ("_CGImageCreateWithImageInRect", image_in_rect),
        // A data provider is the CFData it reads from.
        ("_CGDataProviderCreateWithCFData", |m| {
            let v = crate::objc::retain(m.x(0));
            ret(m, v)
        }),
        ("_CGDataProviderCopyData", |m| {
            let v = crate::objc::retain(m.x(0));
            ret(m, v)
        }),
        ("_CGDataProviderRetain", |m| {
            let v = crate::objc::retain(m.x(0));
            ret(m, v)
        }),
        ("_CGDataProviderRelease", |m| {
            let v = m.x(0);
            if v != 0 {
                crate::objc::release(m, v)?;
            }
            Ok(())
        }),
        // `CGDataProviderCreateWithData(info, data, size, release)`: a copy
        // of the bytes. The release callback isn't called; the caller's
        // buffer stays theirs.
        ("_CGDataProviderCreateWithData", |m| {
            let (p, n) = (m.x(1), m.x(2) as usize);
            // SAFETY: the caller passes `n` readable bytes.
            let bytes = if p == 0 {
                Vec::new()
            } else {
                unsafe { mem::bytes(p, n) }
            };
            let v = crate::foundation::data::new_data(&bytes);
            ret(m, v)
        }),
        ("_CGBitmapContextCreateWithData", create),
        // The pixels so far, copied into a new image (owned by the caller).
        ("_CGBitmapContextCreateImage", |m| {
            let img = target(m.x(0), |t| t.to_bitmap()).flatten().map_or(0, |b| {
                crate::uikit::image::new_bitmap_image(std::sync::Arc::new(b), 1.0, None)
            });
            ret(m, img)
        }),
        ("_CGBitmapContextGetData", |m| {
            let v = target(m.x(0), |t| t.data).unwrap_or(0);
            ret(m, v)
        }),
        ("_CGBitmapContextGetWidth", |m| {
            let v = target(m.x(0), |t| t.width as u64).unwrap_or(0);
            ret(m, v)
        }),
        ("_CGBitmapContextGetHeight", |m| {
            let v = target(m.x(0), |t| t.height as u64).unwrap_or(0);
            ret(m, v)
        }),
        ("_CGBitmapContextGetBytesPerRow", |m| {
            let v = target(m.x(0), |t| t.bytes_per_row as u64).unwrap_or(0);
            ret(m, v)
        }),
        ("_CGBitmapContextGetBitsPerComponent", |m| {
            let v = target(m.x(0), |t| t.bits_per_component as u64).unwrap_or(0);
            ret(m, v)
        }),
        ("_CGBitmapContextGetBitsPerPixel", |m| {
            let v = target(m.x(0), |t| t.layout().map_or(0, |l| l.bytes as u64 * 8)).unwrap_or(0);
            ret(m, v)
        }),
        ("_CGBitmapContextGetBitmapInfo", |m| {
            let v = target(m.x(0), |t| t.info as u64).unwrap_or(0);
            ret(m, v)
        }),
        ("_CGBitmapContextGetAlphaInfo", |m| {
            let v = target(m.x(0), |t| t.alpha_info() as u64).unwrap_or(0);
            ret(m, v)
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::{Bitmap, Color, Glyph, PathEl, Point, Stroke};
    use crate::text::Face;

    fn square(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<PathEl> {
        let p = |x, y| Point { x, y };
        vec![
            PathEl::MoveTo(p(x0, y0)),
            PathEl::LineTo(p(x1, y0)),
            PathEl::LineTo(p(x1, y1)),
            PathEl::LineTo(p(x0, y1)),
            PathEl::Close,
        ]
    }

    fn fill(path: Vec<PathEl>, color: Color) -> DrawOp {
        DrawOp::Path {
            path,
            color,
            stroke: None,
            clip: None,
        }
    }

    const WHITE: Color = Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };

    /// A `w`×`h` target over `buf`, in `info`'s layout with
    /// `components` colour components.
    fn target(buf: &mut [u8], w: usize, h: usize, components: usize, info: u32) -> Target {
        let bytes = buf.len() / (w * h);
        Target::new(
            buf.as_mut_ptr() as u64,
            w,
            h,
            w * bytes,
            8,
            components,
            info,
            false,
        )
    }

    /// Premultiplied RGBA, kCGImageAlphaPremultipliedLast: drawn in place.
    fn rgba(buf: &mut [u8], w: usize, h: usize) -> Target {
        target(buf, w, h, 3, 1)
    }

    fn px(buf: &[u8], w: usize, x: usize, y: usize) -> [u8; 4] {
        buf[(y * w + x) * 4..][..4].try_into().unwrap()
    }

    #[test]
    fn fills_a_gray_bitmap_from_the_bottom_up() {
        let mut buf = vec![0u8; 16];
        let mut t = target(&mut buf, 4, 4, 1, 0);
        // The bottom-left pixel in output space is the last row.
        t.draw_output(&fill(square(0.0, 0.0, 1.0, 1.0), WHITE));
        drop(t);
        assert_eq!(buf[12], 255);
        assert_eq!(buf.iter().filter(|&&p| p != 0).count(), 1);
    }

    #[test]
    fn strokes_are_drawn() {
        let mut buf = vec![0u8; 8 * 8 * 4];
        let mut t = rgba(&mut buf, 8, 8);
        t.draw(&DrawOp::Path {
            path: square(2.0, 2.0, 6.0, 6.0),
            color: WHITE,
            stroke: Some(Stroke {
                width: 2.0,
                dash: None,
                round_cap: false,
            }),
            clip: None,
        });
        drop(t);
        assert_eq!(px(&buf, 8, 1, 4), [255; 4], "on the stroke");
        assert_eq!(px(&buf, 8, 4, 4), [0; 4], "inside it");
    }

    #[test]
    fn even_odd_clips_leave_holes() {
        let mut buf = vec![0u8; 8 * 8 * 4];
        let mut t = rgba(&mut buf, 8, 8);
        let mut both = square(0.0, 0.0, 8.0, 8.0);
        both.extend(square(2.0, 2.0, 6.0, 6.0));
        t.draw(&DrawOp::PushClip {
            path: both.clone(),
            even_odd: true,
        });
        t.draw(&fill(both, WHITE));
        t.draw(&DrawOp::PopClip);
        // Closed clips no longer apply.
        t.draw(&fill(
            square(7.0, 7.0, 8.0, 8.0),
            Color::rgba(1.0, 0.0, 0.0, 1.0),
        ));
        drop(t);
        assert_eq!(px(&buf, 8, 0, 0), [255; 4]);
        assert_eq!(px(&buf, 8, 4, 4), [0; 4], "the hole");
        assert_eq!(px(&buf, 8, 7, 7), [255, 0, 0, 255]);
    }

    #[test]
    fn path_clips_cut_glyphs_and_images_too() {
        let mut buf = vec![0u8; 8 * 8 * 4];
        let mut t = rgba(&mut buf, 8, 8);
        t.draw(&DrawOp::PushClip {
            path: square(0.0, 0.0, 4.0, 8.0),
            even_odd: false,
        });
        t.draw(&DrawOp::Image {
            rect: Rect::new(0.0, 0.0, 8.0, 8.0),
            bitmap: std::sync::Arc::new(Bitmap {
                width: 1,
                height: 1,
                rgba: vec![0, 0, 255, 255],
            }),
            alpha: 1.0,
            clip: None,
        });
        drop(t);
        assert_eq!(px(&buf, 8, 3, 3), [0, 0, 255, 255]);
        assert_eq!(px(&buf, 8, 4, 3), [0; 4]);
    }

    #[test]
    fn draws_images_upright_and_reads_back() {
        let mut buf = vec![0u8; 4 * 4 * 4];
        let mut t = rgba(&mut buf, 4, 4);
        // A red top row over a blue bottom row, drawn into the left half
        // of output space, which is y up.
        let flip = Placement {
            sx: 1.0,
            sy: -1.0,
            dx: 0.0,
            dy: 4.0,
        };
        let rect = flip.rect(Rect::new(0.0, 0.0, 2.0, 4.0));
        t.draw(&DrawOp::Image {
            rect,
            bitmap: std::sync::Arc::new(Bitmap {
                width: 1,
                height: 2,
                rgba: vec![255, 0, 0, 255, 0, 0, 255, 255],
            }),
            alpha: 1.0,
            clip: None,
        });
        let out = t.to_bitmap().unwrap();
        drop(t);
        let px = |x: usize, y: usize| out.rgba[(y * 4 + x) * 4..][..4].to_vec();
        assert_eq!(px(0, 0), [255, 0, 0, 255], "top row is the image's top");
        assert_eq!(px(1, 3), [0, 0, 255, 255]);
        assert_eq!(px(3, 0), [0, 0, 0, 0], "right half untouched");
    }

    #[test]
    fn draws_into_little_endian_bgra() {
        let mut buf = vec![0u8; 4 * 4 * 4];
        // kCGImageAlphaPremultipliedFirst | kCGBitmapByteOrder32Little.
        let mut t = target(&mut buf, 4, 4, 3, 2 | 0x2000);
        t.draw(&fill(
            square(0.0, 0.0, 2.0, 4.0),
            Color::rgba(1.0, 0.0, 0.0, 1.0),
        ));
        t.draw(&fill(
            square(0.0, 0.0, 4.0, 1.0),
            Color::rgba(0.0, 0.0, 1.0, 0.5),
        ));
        drop(t);
        // B, G, R, A in memory; premultiplied.
        assert_eq!(px(&buf, 4, 0, 1), [0, 0, 255, 255]);
        assert_eq!(px(&buf, 4, 3, 1), [0; 4], "not drawn on");
        assert_eq!(px(&buf, 4, 0, 0), [128, 0, 127, 255]);
        assert_eq!(px(&buf, 4, 3, 0), [128, 0, 0, 128]);
    }

    #[test]
    fn draws_glyphs() {
        let mut buf = vec![0u8; 32 * 32 * 4];
        let mut t = rgba(&mut buf, 32, 32);
        let id = crate::text::font(Face::REGULAR).lookup_glyph_index('H');
        t.draw(&DrawOp::Text {
            face: Face::REGULAR,
            size: 20.0,
            color: WHITE,
            glyphs: vec![Glyph {
                id,
                x: 4.0,
                y: 24.0,
            }],
            clip: None,
        });
        drop(t);
        let inked = buf.chunks(4).filter(|p| p[3] > 128).count();
        assert!(inked > 20, "{inked} pixels inked");
        assert_eq!(px(&buf, 32, 2, 2), [0; 4]);
    }

    #[test]
    fn images_from_little_endian_skip_first_pixels() {
        // kCGBitmapByteOrder32Little | kCGImageAlphaNoneSkipFirst: B, G,
        // R, unused in memory. Two pixels a row, rows padded to 12 bytes.
        let bytes = [
            0x30, 0x20, 0x10, 0, 1, 2, 3, 0, 9, 9, 9, 9, //
            0, 0, 0xff, 0, 0xff, 0, 0, 0, 9, 9, 9, 9,
        ];
        let b = image_from_pixels(&bytes, 2, 2, 8, 32, 12, 3, 0x2000 | 6).unwrap();
        assert_eq!((b.width, b.height), (2, 2));
        assert_eq!(&b.rgba[..4], &[0x10, 0x20, 0x30, 0xff]);
        assert_eq!(&b.rgba[8..16], &[0xff, 0, 0, 0xff, 0, 0, 0xff, 0xff]);
        assert!(image_from_pixels(&bytes[..10], 2, 2, 8, 32, 12, 3, 6).is_none());
    }
}
