//! Bitmap contexts: a CGContext whose drawing fills pixels in a buffer,
//! as `CGBitmapContextCreate` makes. Fills and glyphs are rasterised with
//! exact area coverage into the buffer, and images are sampled into it;
//! strokes aren't drawn.
//!
//! A bitmap context's output space is its pixel grid with the origin at
//! the bottom left, y up, as in Core Graphics.

use cerise_abi::{HostFn, Machine, Result};

use super::context;
use crate::graphics::{Color, Point, Rect, Size};
use crate::mem;

/// The buffer a bitmap context draws into.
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
}

impl Drop for Target {
    fn drop(&mut self) {
        if self.owned {
            mem::free(self.data);
        }
    }
}

/// Per-pixel coverage of an area: its left and top (in rows from the top)
/// and size, and one value per pixel.
pub struct Coverage {
    pub x0: i64,
    pub y0: i64,
    pub w: usize,
    pub h: usize,
    pub values: Vec<f32>,
}

/// Byte offsets of a pixel's channels.
struct Layout {
    bytes: usize,
    color: Vec<usize>,
    alpha: Option<usize>,
}

impl Target {
    fn alpha_info(&self) -> u32 {
        self.info & 0x1f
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

    /// Composites `color` with per-pixel `coverage` over the area `x0..x0+w`
    /// by `y0..y0+h` in rows from the top, clipped to `clip` (in output
    /// space) and the buffer.
    pub fn blend(&self, coverage: &Coverage, color: Color, clip: Option<Rect>) {
        let Coverage { x0, y0, w, h, .. } = *coverage;
        let Some(l) = self.layout() else {
            return;
        };
        if self.data == 0 {
            return;
        }
        let (mut cx0, mut cy0, mut cx1, mut cy1) =
            (0i64, 0i64, self.width as i64, self.height as i64);
        if let Some(c) = clip {
            let c = c.standardized();
            cx0 = cx0.max(c.x.floor() as i64);
            cx1 = cx1.min(c.max_x().ceil() as i64);
            // Output space is y up; rows count from the top.
            cy0 = cy0.max((self.height as f64 - c.max_y()).floor() as i64);
            cy1 = cy1.min((self.height as f64 - c.y).ceil() as i64);
        }
        let src: Vec<f64> = if self.components == 1 {
            vec![0.299 * color.r + 0.587 * color.g + 0.114 * color.b]
        } else {
            vec![color.r, color.g, color.b]
        };
        let premultiplied = matches!(self.alpha_info(), 1 | 2);
        for row in 0..h {
            let y = y0 + row as i64;
            if y < cy0 || y >= cy1 {
                continue;
            }
            for col in 0..w {
                let x = x0 + col as i64;
                if x < cx0 || x >= cx1 {
                    continue;
                }
                let cov = coverage.values[row * w + col].min(1.0) as f64;
                if cov <= 0.0 {
                    continue;
                }
                let a = color.a * cov;
                let p =
                    self.data + y as u64 * self.bytes_per_row as u64 + x as u64 * l.bytes as u64;
                // SAFETY: inside the buffer the app gave (or we made) for
                // `height` rows of `bytes_per_row`.
                unsafe {
                    let dst_a = match l.alpha {
                        Some(i) => mem::read::<u8>(p + i as u64) as f64 / 255.0,
                        None => 1.0,
                    };
                    for (c, &i) in l.color.iter().enumerate() {
                        let d = mem::read::<u8>(p + i as u64) as f64 / 255.0;
                        let v = if premultiplied || l.alpha.is_none() {
                            src[c] * a + d * (1.0 - a)
                        } else {
                            let out_a = a + dst_a * (1.0 - a);
                            if out_a > 0.0 {
                                (src[c] * a + d * dst_a * (1.0 - a)) / out_a
                            } else {
                                0.0
                            }
                        };
                        mem::write(p + i as u64, (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
                    }
                    if let Some(i) = l.alpha {
                        let out_a = a + dst_a * (1.0 - a);
                        mem::write(p + i as u64, (out_a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
                    }
                }
            }
        }
    }

    /// Draws `src` (straight RGBA) filling `rect` in output space (y up),
    /// upright as Core Graphics draws an image, at `alpha`, sampling the
    /// nearest source pixel, clipped to `clip` and the buffer.
    pub fn draw_bitmap(
        &self,
        src: &crate::graphics::Bitmap,
        rect: Rect,
        alpha: f64,
        clip: Option<Rect>,
    ) {
        let Some(l) = self.layout() else {
            return;
        };
        let r = rect.standardized();
        if self.data == 0 || src.width == 0 || src.height == 0 || r.width <= 0.0 || r.height <= 0.0
        {
            return;
        }
        let area = match clip {
            Some(c) => match intersect(r, c.standardized()) {
                Some(a) => a,
                None => return,
            },
            None => r,
        };
        let h = self.height as f64;
        let x0 = area.x.floor().max(0.0) as usize;
        let x1 = (area.max_x().ceil().max(0.0) as usize).min(self.width);
        let y0 = (h - area.max_y()).floor().max(0.0) as usize;
        let y1 = ((h - area.y).ceil().max(0.0) as usize).min(self.height);
        let top = h - r.max_y();
        let premultiplied = matches!(self.alpha_info(), 1 | 2);
        for y in y0..y1 {
            let v = ((y as f64 + 0.5 - top) / r.height * src.height as f64).floor();
            if v < 0.0 || v >= src.height as f64 {
                continue;
            }
            for x in x0..x1 {
                let u = ((x as f64 + 0.5 - r.x) / r.width * src.width as f64).floor();
                if u < 0.0 || u >= src.width as f64 {
                    continue;
                }
                let i = (v as usize * src.width as usize + u as usize) * 4;
                let a = src.rgba[i + 3] as f64 / 255.0 * alpha;
                if a <= 0.0 {
                    continue;
                }
                let rgb = [0, 1, 2].map(|k| src.rgba[i + k] as f64 / 255.0);
                let px: Vec<f64> = if self.components == 1 {
                    vec![0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2]]
                } else {
                    rgb.to_vec()
                };
                self.composite(&l, x, y, &px, a, premultiplied);
            }
        }
    }

    /// Source-over `src` at alpha `a` onto the pixel at `x`, `y` (rows
    /// from the top).
    fn composite(&self, l: &Layout, x: usize, y: usize, src: &[f64], a: f64, premultiplied: bool) {
        let p = self.data + (y * self.bytes_per_row + x * l.bytes) as u64;
        // SAFETY: `x` and `y` are inside the buffer.
        unsafe {
            let dst_a = match l.alpha {
                Some(i) => mem::read::<u8>(p + i as u64) as f64 / 255.0,
                None => 1.0,
            };
            let out_a = a + dst_a * (1.0 - a);
            for (c, &i) in l.color.iter().enumerate() {
                let d = mem::read::<u8>(p + i as u64) as f64 / 255.0;
                let v = if premultiplied || l.alpha.is_none() {
                    src[c] * a + d * (1.0 - a)
                } else if out_a > 0.0 {
                    (src[c] * a + d * dst_a * (1.0 - a)) / out_a
                } else {
                    0.0
                };
                mem::write(p + i as u64, (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
            }
            if let Some(i) = l.alpha {
                mem::write(p + i as u64, (out_a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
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
        let premultiplied = matches!(self.alpha_info(), 1 | 2);
        let mut rgba = Vec::with_capacity(self.width * self.height * 4);
        for y in 0..self.height {
            for x in 0..self.width {
                let p = self.data + (y * self.bytes_per_row + x * l.bytes) as u64;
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

    /// Fills polygons given in output space (y up).
    pub fn fill(&self, polys: &[Vec<Point>], color: Color, clip: Option<Rect>) {
        let h = self.height as f64;
        let flipped: Vec<Vec<Point>> = polys
            .iter()
            .map(|p| p.iter().map(|q| Point { x: q.x, y: h - q.y }).collect())
            .collect();
        if let Some(c) = coverage(&flipped, self.width, self.height) {
            self.blend(&c, color, clip);
        }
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
                let p = self.data + (y * self.bytes_per_row + x0 * l.bytes) as u64;
                // SAFETY: inside the buffer.
                unsafe { std::ptr::write_bytes(p as *mut u8, 0, (x1 - x0) * l.bytes) };
            }
        }
    }
}

/// Area coverage of polygons (y down) by the non-zero rule, over their
/// bounds clipped to `max_w` by `max_h`: the left and top of the area,
/// its size, and one value per pixel.
pub fn coverage(polys: &[Vec<Point>], max_w: usize, max_h: usize) -> Option<Coverage> {
    let pts = polys.iter().flatten();
    let (mut x0, mut y0, mut x1, mut y1) = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for p in pts {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    if !x0.is_finite() || !y0.is_finite() {
        return None;
    }
    let left = (x0.floor() as i64).max(0);
    let top = (y0.floor() as i64).max(0);
    let right = (x1.ceil() as i64).min(max_w as i64);
    let bottom = (y1.ceil() as i64).min(max_h as i64);
    if right <= left || bottom <= top {
        return None;
    }
    let (w, h) = ((right - left) as usize, (bottom - top) as usize);
    if w.saturating_mul(h) > 64 << 20 {
        return None;
    }
    // Two spare columns: coverage spills one pixel right of an edge, and
    // edges left of the area are clamped to its first column.
    let stride = w + 2;
    let mut acc = vec![0f32; stride * h];
    for poly in polys {
        if poly.len() < 2 {
            continue;
        }
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            let a = (
                (a.x - left as f64).max(0.0) as f32,
                (a.y - top as f64) as f32,
            );
            let b = (
                (b.x - left as f64).max(0.0) as f32,
                (b.y - top as f64) as f32,
            );
            line(&mut acc, stride, h, a, b);
        }
    }
    let mut out = vec![0f32; w * h];
    for y in 0..h {
        let mut sum = 0f32;
        for x in 0..stride {
            sum += acc[y * stride + x];
            if x < w {
                out[y * w + x] = sum.abs().min(1.0);
            }
        }
    }
    Some(Coverage {
        x0: left,
        y0: top,
        w,
        h,
        values: out,
    })
}

/// Adds a line's signed area to an accumulation buffer (the approach of
/// font-rs: each pixel gets the area the edge covers to its right).
fn line(acc: &mut [f32], stride: usize, h: usize, p0: (f32, f32), p1: (f32, f32)) {
    if p0.1 == p1.1 {
        return;
    }
    let (dir, p0, p1) = if p0.1 < p1.1 {
        (1.0, p0, p1)
    } else {
        (-1.0, p1, p0)
    };
    let dxdy = (p1.0 - p0.0) / (p1.1 - p0.1);
    let mut x = p0.0;
    let ystart = if p0.1 < 0.0 {
        x -= p0.1 * dxdy;
        0
    } else {
        p0.1 as usize
    };
    let yend = (p1.1.ceil().max(0.0) as usize).min(h);
    let maxx = (stride - 1) as i64;
    for y in ystart..yend {
        let ls = y * stride;
        let dy = ((y + 1) as f32).min(p1.1) - (y as f32).max(p0.1);
        let xnext = x + dxdy * dy;
        let d = dy * dir;
        let (x0, x1) = if x < xnext { (x, xnext) } else { (xnext, x) };
        let x0f = x0.floor();
        let x0i = x0f as i64;
        let x1c = x1.ceil();
        let x1i = x1c as i64;
        let mut add = |i: i64, v: f32| {
            let i = i.clamp(0, maxx) as usize;
            acc[ls + i] += v;
        };
        if x1i <= x0i + 1 {
            let xmf = 0.5 * (x + xnext) - x0f;
            add(x0i, d - d * xmf);
            add(x0i + 1, d * xmf);
        } else {
            let s = (x1 - x0).recip();
            let x0r = x0 - x0f;
            let a0 = 0.5 * s * (1.0 - x0r) * (1.0 - x0r);
            let x1r = x1 - x1c + 1.0;
            let am = 0.5 * s * x1r * x1r;
            add(x0i, d * a0);
            if x1i == x0i + 2 {
                add(x0i + 1, d * (1.0 - a0 - am));
            } else {
                let a1 = s * (1.5 - x0r);
                add(x0i + 1, d * (a1 - a0));
                for xi in x0i + 2..x1i - 1 {
                    add(xi, d * s);
                }
                let a2 = a1 + (x1i - x0i - 3) as f32 * s;
                add(x1i - 1, d * (1.0 - a2 - am));
            }
            add(x1i, d * am);
        }
        x = xnext;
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
        d.bitmap = Some(Target {
            data,
            width,
            height,
            bytes_per_row: bpr,
            bits_per_component: bpc,
            components,
            info,
            owned,
        });
        // The recording's clip is y down; a bitmap is y up and unclipped
        // until the app clips it.
        d.clip_rect_output(None);
    });
    ret(m, ctx)
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CGBitmapContextCreate", create),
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

/// The overlap of two rectangles, if they overlap.
fn intersect(a: Rect, b: Rect) -> Option<Rect> {
    let x0 = a.x.max(b.x);
    let y0 = a.y.max(b.y);
    let x1 = a.max_x().min(b.max_x());
    let y1 = a.max_y().min(b.max_y());
    (x1 > x0 && y1 > y0).then(|| Rect::new(x0, y0, x1 - x0, y1 - y0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Point> {
        vec![
            Point { x: x0, y: y0 },
            Point { x: x1, y: y0 },
            Point { x: x1, y: y1 },
            Point { x: x0, y: y1 },
        ]
    }

    #[test]
    fn draws_images_upright_and_reads_back() {
        let mut buf = vec![0u8; 4 * 4 * 4];
        let t = Target {
            data: buf.as_mut_ptr() as u64,
            width: 4,
            height: 4,
            bytes_per_row: 16,
            bits_per_component: 8,
            components: 3,
            // kCGImageAlphaPremultipliedLast.
            info: 1,
            owned: false,
        };
        // A red top row over a blue bottom row, drawn into the left half.
        let src = crate::graphics::Bitmap {
            width: 1,
            height: 2,
            rgba: vec![255, 0, 0, 255, 0, 0, 255, 255],
        };
        t.draw_bitmap(&src, Rect::new(0.0, 0.0, 2.0, 4.0), 1.0, None);
        let out = t.to_bitmap().unwrap();
        let px = |x: usize, y: usize| out.rgba[(y * 4 + x) * 4..][..4].to_vec();
        assert_eq!(px(0, 0), [255, 0, 0, 255], "top row is the image's top");
        assert_eq!(px(1, 3), [0, 0, 255, 255]);
        assert_eq!(px(3, 0), [0, 0, 0, 0], "right half untouched");
        drop(t);
        drop(buf);
    }

    #[test]
    fn covers_whole_and_partial_pixels() {
        let c = coverage(&[square(1.0, 1.0, 3.5, 2.0)], 8, 8).unwrap();
        assert_eq!((c.x0, c.y0, c.w, c.h), (1, 1, 3, 1));
        let v: Vec<f32> = c
            .values
            .iter()
            .map(|v| (v * 100.0).round() / 100.0)
            .collect();
        assert_eq!(v, [1.0, 1.0, 0.5]);
    }

    #[test]
    fn opposite_windings_cancel_and_holes_stay_empty() {
        let outer = square(0.0, 0.0, 4.0, 4.0);
        let mut hole = square(1.0, 1.0, 3.0, 3.0);
        hole.reverse();
        let c = coverage(&[outer, hole], 8, 8).unwrap();
        assert_eq!(c.values[0], 1.0);
        assert_eq!(c.values[4 + 1], 0.0);
    }

    #[test]
    fn fills_a_gray_bitmap_from_the_bottom_up() {
        let data = mem::alloc(4 * 4);
        let t = Target {
            data,
            width: 4,
            height: 4,
            bytes_per_row: 4,
            bits_per_component: 8,
            components: 1,
            info: 0,
            owned: true,
        };
        // The bottom-left pixel in output space is the last row.
        t.fill(
            &[square(0.0, 0.0, 1.0, 1.0)],
            Color::rgba(1.0, 1.0, 1.0, 1.0),
            None,
        );
        // SAFETY: 16 bytes were allocated.
        let px: Vec<u8> = (0..16)
            .map(|i| unsafe { mem::read::<u8>(data + i) })
            .collect();
        assert_eq!(px[12], 255);
        assert_eq!(px.iter().filter(|&&p| p != 0).count(), 1);
    }
}
