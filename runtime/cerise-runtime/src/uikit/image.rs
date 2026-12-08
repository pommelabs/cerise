//! `UIImage` and `UIImageView`.

use std::sync::Arc;

use cerise_abi::{HostFn, Machine, Result};

use super::view::{self, set_frame};
use super::{ret, ret_f, ret_size, store_strong};
use crate::assets;
use crate::env;
use crate::foundation;
use crate::graphics::{Bitmap, DrawOp, Rect, Size};
use crate::objc::{self, Class, Id, Payload};

#[derive(Default, Clone)]
pub struct ImageData {
    pub bitmap: Option<Arc<Bitmap>>,
    pub scale: f64,
    /// The name the image was loaded by, for automation.
    pub name: Option<String>,
    /// For an image drawn by a renderer: its size in points and the ops
    /// that draw it there.
    pub vector: Option<(Size, Arc<Vec<DrawOp>>)>,
    /// `capInsets` of a resizable image: top, left, bottom, right.
    pub cap_insets: [f64; 4],
    /// `UIImageRenderingMode`: automatic, always original or always
    /// template.
    pub rendering: u64,
    /// The colour `imageWithTintColor:` gave it, which it's drawn in.
    pub tint: Option<crate::graphics::Color>,
}

/// `UIImageRenderingModeAlwaysOriginal`.
const ORIGINAL: u64 = 1;
/// `UIImageRenderingModeAlwaysTemplate`.
const TEMPLATE: u64 = 2;

/// A copy of image `obj` (autoreleased) changed by `f`.
fn variant(obj: Id, f: impl FnOnce(&mut ImageData)) -> Id {
    let Some(mut d) = objc::try_payload(obj, |d: &mut ImageData| d.clone()) else {
        return obj;
    };
    f(&mut d);
    let copy = objc::create_instance(objc::isa(obj));
    objc::payload(copy, |x: &mut ImageData| *x = d);
    foundation::props::copy_all(obj, copy);
    objc::autorelease(copy)
}

/// `imageWithRenderingMode:`.
fn with_rendering_mode(m: &mut dyn Machine) -> Result<()> {
    let (obj, mode) = (m.x(0), m.x(2));
    ret(m, variant(obj, |d| d.rendering = mode))
}

/// `imageWithTintColor:` and `imageWithTintColor:renderingMode:`: drawn
/// in the colour, whatever tint its view has.
fn with_tint(m: &mut dyn Machine) -> Result<()> {
    let (obj, color) = (m.x(0), m.x(2));
    let mode = if objc::sel_name(m.x(1)).contains("renderingMode") {
        Some(m.x(3))
    } else {
        None
    };
    let tint = super::style::color_value(color);
    ret(
        m,
        variant(obj, |d| {
            d.tint = tint;
            if let Some(mode) = mode {
                d.rendering = mode;
            }
        }),
    )
}

/// The colour a view's template image is drawn in, if it is one: the
/// image's own tint, or else the view's tint colour when the image is a
/// template (or, with `auto_template`, has the automatic mode).
fn template_color(img: Id, view_obj: Id, auto_template: bool) -> Option<crate::graphics::Color> {
    let (rendering, tint) = objc::try_payload(img, |d: &mut ImageData| (d.rendering, d.tint))?;
    if let Some(t) = tint {
        return Some(t);
    }
    let template = rendering == TEMPLATE || (rendering == 0 && auto_template);
    if !template || rendering == ORIGINAL {
        return None;
    }
    Some(view_tint(view_obj))
}

/// `tintColor` as a view inherits it: its own, or its nearest
/// superview's, or the system blue.
pub(crate) fn view_tint(mut v: Id) -> crate::graphics::Color {
    // A button's configuration has already chosen (and dimmed) the colour
    // of its image.
    if foundation::props::get(v, "_configurationTint") != 0 {
        if let Some(c) = super::style::color_value(foundation::props::get(v, "_tintColor")) {
            return c;
        }
    }
    if tint_dimmed(v) {
        return dimmed_tint();
    }
    while v != 0 {
        let c = foundation::props::get(v, "_tintColor");
        if let Some(c) = super::style::color_value(c) {
            return c;
        }
        v = view::view(v, |d| d.superview);
    }
    crate::graphics::Color::rgba(0.0, 122.0 / 255.0, 1.0, 1.0)
}

/// Whether `v` shows its tint dimmed: the nearest view (itself or a
/// superview) whose `tintAdjustmentMode` is not automatic decides.
pub(crate) fn tint_dimmed(mut v: Id) -> bool {
    while v != 0 {
        match foundation::props::get(v, "tintAdjustmentMode") {
            0 => v = view::view(v, |d| d.superview),
            mode => return mode == 2,
        }
    }
    false
}

/// The grey a dimmed tint becomes: desaturated and darkened, measured
/// from the iOS 27.2 Simulator (Firefox's purple shield behind its menu
/// sheet reads 112 before the sheet's dimming).
pub(crate) fn dimmed_tint() -> crate::graphics::Color {
    crate::graphics::Color::rgba(0.44, 0.44, 0.44, 1.0)
}

/// `bitmap`'s shape filled with `color`: each pixel takes the colour, at
/// the colour's alpha times its own.
fn tinted(bitmap: &Arc<Bitmap>, color: crate::graphics::Color) -> Arc<Bitmap> {
    type Key = (usize, [u64; 4]);
    crate::process_local! {
        static CACHE: std::sync::Mutex<Vec<(Key, std::sync::Weak<Bitmap>, Arc<Bitmap>)>> =
            std::sync::Mutex::new(Vec::new());
    }
    let key = (
        Arc::as_ptr(bitmap) as usize,
        [color.r, color.g, color.b, color.a].map(f64::to_bits),
    );
    let hit = CACHE.with(|c| {
        let mut c = c.lock().unwrap();
        c.retain(|(_, src, _)| src.strong_count() > 0);
        c.iter()
            .find(|(k, src, _)| *k == key && src.upgrade().is_some())
            .map(|(_, _, t)| t.clone())
    });
    if let Some(t) = hit {
        return t;
    }
    let to8 = |x: f64| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    let (r, g, b) = (to8(color.r), to8(color.g), to8(color.b));
    let mut rgba = bitmap.rgba.clone();
    for px in rgba.as_chunks_mut::<4>().0 {
        px[0] = r;
        px[1] = g;
        px[2] = b;
        px[3] = (px[3] as f64 * color.a.clamp(0.0, 1.0)).round() as u8;
    }
    let t = Arc::new(Bitmap {
        width: bitmap.width,
        height: bitmap.height,
        rgba,
    });
    CACHE.with(|c| {
        let mut c = c.lock().unwrap();
        if c.len() >= 256 {
            c.remove(0);
        }
        c.push((key, Arc::downgrade(bitmap), t.clone()));
    });
    t
}

/// `bitmap`'s pixels upside down, for a pattern Core Animation draws
/// with Core Graphics' y axis.
pub(crate) fn flipped(bitmap: &Arc<Bitmap>) -> Arc<Bitmap> {
    crate::process_local! {
        static CACHE: std::sync::Mutex<Vec<(usize, std::sync::Weak<Bitmap>, Arc<Bitmap>)>> =
            std::sync::Mutex::new(Vec::new());
    }
    let key = Arc::as_ptr(bitmap) as usize;
    let hit = CACHE.with(|c| {
        let mut c = c.lock().unwrap();
        c.retain(|(_, src, _)| src.strong_count() > 0);
        c.iter()
            .find(|(k, src, _)| *k == key && src.upgrade().is_some())
            .map(|(_, _, t)| t.clone())
    });
    if let Some(t) = hit {
        return t;
    }
    let row = bitmap.width as usize * 4;
    let mut rgba = Vec::with_capacity(bitmap.rgba.len());
    for y in (0..bitmap.height as usize).rev() {
        match bitmap.rgba.get(y * row..y * row + row) {
            Some(r) => rgba.extend_from_slice(r),
            None => return bitmap.clone(),
        }
    }
    let t = Arc::new(Bitmap {
        width: bitmap.width,
        height: bitmap.height,
        rgba,
    });
    CACHE.with(|c| {
        let mut c = c.lock().unwrap();
        if c.len() >= 64 {
            c.remove(0);
        }
        c.push((key, Arc::downgrade(bitmap), t.clone()));
    });
    t
}

impl Payload for ImageData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

crate::process_local! {
    static CLASS: crate::process::Cell<Option<Class>> = const { crate::process::Cell::new(None) };
}

fn image_class() -> Class {
    CLASS.with(|c| c.get()).expect("UIKit not set up")
}

/// The size of a `UIImage` in points.
pub fn image_size(obj: Id) -> Size {
    objc::try_payload(obj, |d: &mut ImageData| match (&d.bitmap, &d.vector) {
        (_, Some((size, _))) => *size,
        (Some(b), _) if d.scale > 0.0 => Size {
            width: b.width as f64 / d.scale,
            height: b.height as f64 / d.scale,
        },
        _ => Size::default(),
    })
    .unwrap_or_default()
}

/// Makes a `UIImage` from recorded ops, with a retain count of one.
pub fn new_vector_image(size: Size, scale: f64, ops: Vec<DrawOp>) -> Id {
    let obj = objc::create_instance(image_class());
    objc::payload(obj, |d: &mut ImageData| {
        d.scale = scale;
        d.vector = Some((size, Arc::new(ops)));
    });
    obj
}

/// Makes a `UIImage` from pixels, with a retain count of one.
pub fn new_bitmap_image(bitmap: Arc<Bitmap>, scale: f64, name: Option<String>) -> Id {
    let obj = objc::create_instance(image_class());
    objc::payload(obj, |d: &mut ImageData| {
        d.bitmap = Some(bitmap);
        d.scale = scale;
        d.name = name;
    });
    obj
}

/// An image's pixels and their scale, for one made of pixels.
pub(crate) fn bitmap_of(img: Id) -> Option<Arc<Bitmap>> {
    objc::try_payload(img, |d: &mut ImageData| d.bitmap.clone()).flatten()
}

/// The scale a `...CGImage:scale:orientation:` message gives, else 1.
fn cgimage_scale(m: &dyn Machine) -> f64 {
    if objc::sel_name(m.x(1)).contains("scale") {
        m.d(0)
    } else {
        1.0
    }
}

/// A new image (retain count one) of `src`'s pixels or drawing at
/// `scale`, or nil.
fn from_cgimage(src: Id, scale: f64) -> Id {
    let parts = objc::try_payload(src, |d: &mut ImageData| {
        (d.bitmap.clone(), d.vector.clone(), d.scale)
    });
    match parts {
        Some((Some(b), _, _)) => new_bitmap_image(b, scale, None),
        Some((None, Some((size, ops)), s)) => {
            // A recording keeps its size in points at its own scale.
            let k = s / scale.max(f64::MIN_POSITIVE);
            let p = crate::graphics::Placement {
                sx: k,
                sy: k,
                dx: 0.0,
                dy: 0.0,
            };
            new_vector_image(
                Size {
                    width: size.width * k,
                    height: size.height * k,
                },
                scale,
                ops.iter().map(|op| op.placed(&p, 1.0, None)).collect(),
            )
        }
        _ => 0,
    }
}

/// The ops that draw `img` filling `rect`.
/// An image's average colour, its pixels weighted by their alpha: what a
/// pattern colour made from it looks like from a distance. A vector
/// image gives its first filled colour.
pub(crate) fn average_color(img: Id) -> Option<crate::graphics::Color> {
    let s = image_size(img);
    let rect = Rect::new(0.0, 0.0, s.width.max(1.0), s.height.max(1.0));
    for op in image_ops(img, rect) {
        match op {
            DrawOp::Image { bitmap, .. } => {
                let (mut r, mut g, mut b, mut a) = (0.0, 0.0, 0.0, 0.0);
                for px in bitmap.rgba.as_chunks::<4>().0 {
                    let w = px[3] as f64 / 255.0;
                    r += px[0] as f64 / 255.0 * w;
                    g += px[1] as f64 / 255.0 * w;
                    b += px[2] as f64 / 255.0 * w;
                    a += w;
                }
                let n = (bitmap.width * bitmap.height).max(1) as f64;
                if a <= 0.0 {
                    return Some(crate::graphics::Color::rgba(0.0, 0.0, 0.0, 0.0));
                }
                return Some(crate::graphics::Color::rgba(r / a, g / a, b / a, a / n));
            }
            DrawOp::Path {
                color,
                stroke: None,
                ..
            }
            | DrawOp::Fill { color, .. } => return Some(color),
            _ => {}
        }
    }
    None
}

pub fn image_ops(img: Id, rect: Rect) -> Vec<DrawOp> {
    let parts = objc::try_payload(img, |d: &mut ImageData| {
        (d.bitmap.clone(), d.vector.clone())
    });
    match parts {
        Some((_, Some((size, ops)))) => {
            let (sx, sy) = if size.width > 0.0 && size.height > 0.0 {
                (rect.width / size.width, rect.height / size.height)
            } else {
                (1.0, 1.0)
            };
            let p = crate::graphics::Placement {
                sx,
                sy,
                dx: rect.x,
                dy: rect.y,
            };
            ops.iter().map(|op| op.placed(&p, 1.0, None)).collect()
        }
        Some((Some(bitmap), None)) => vec![DrawOp::Image {
            rect,
            bitmap,
            alpha: 1.0,
            clip: None,
        }],
        _ => Vec::new(),
    }
}

pub fn image_name(obj: Id) -> Option<String> {
    objc::try_payload(obj, |d: &mut ImageData| d.name.clone()).flatten()
}

/// Decodes PNG data to pixels.
/// `bitmap` as a PNG file.
pub fn encode_png(bitmap: &Bitmap) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut e = png::Encoder::new(&mut out, bitmap.width, bitmap.height);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let mut w = e.write_header().ok()?;
    w.write_image_data(&bitmap.rgba).ok()?;
    w.finish().ok()?;
    Some(out)
}

/// `bitmap` as a baseline JPEG file at `quality` (0 to 1, as UIKit takes
/// it). JPEG has no alpha: see-through pixels come out over black, as
/// UIKit's do.
pub fn encode_jpeg(bitmap: &Bitmap, quality: f64) -> Option<Vec<u8>> {
    let width = u16::try_from(bitmap.width).ok()?;
    let height = u16::try_from(bitmap.height).ok()?;
    let rgb: Vec<u8> = bitmap
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| {
            let a = p[3] as u32;
            [0, 1, 2].map(|i| ((p[i] as u32 * a + 127) / 255) as u8)
        })
        .collect();
    let q = (quality.clamp(0.0, 1.0) * 100.0).round().max(1.0) as u8;
    let mut out = Vec::new();
    jpeg_encoder::Encoder::new(&mut out, q)
        .encode(&rgb, width, height, jpeg_encoder::ColorType::Rgb)
        .ok()?;
    Some(out)
}

/// A PNG or JPEG file's pixels.
pub fn decode_image(bytes: &[u8]) -> Option<Bitmap> {
    if bytes.starts_with(&[0xff, 0xd8]) {
        decode_jpeg(bytes)
    } else if bytes.starts_with(&[0, 0, 1, 0]) {
        decode_ico(bytes)
    } else {
        decode_png(bytes)
    }
}

/// A JPEG file's pixels, opaque.
pub fn decode_jpeg(bytes: &[u8]) -> Option<Bitmap> {
    use zune_jpeg::zune_core::{colorspace::ColorSpace, options::DecoderOptions};
    let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut d = zune_jpeg::JpegDecoder::new_with_options(std::io::Cursor::new(bytes), options);
    let rgba = d.decode().ok()?;
    let info = d.info()?;
    let (width, height) = (u32::from(info.width), u32::from(info.height));
    (rgba.len() == width as usize * height as usize * 4).then_some(Bitmap {
        width,
        height,
        rgba,
    })
}

pub fn decode_png(bytes: &[u8]) -> Option<Bitmap> {
    let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
    d.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = d.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let px = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => px.to_vec(),
        png::ColorType::Rgb => px
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => px
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        png::ColorType::Grayscale => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    Some(Bitmap {
        width: info.width,
        height: info.height,
        rgba,
    })
}

/// The largest image of a Windows icon (`.ico`) file. An entry holds
/// either a whole PNG file or a BMP's DIB without its file header, whose
/// height counts the XOR image and the 1-bit AND mask below it.
pub fn decode_ico(bytes: &[u8]) -> Option<Bitmap> {
    let u16_at = |o: usize| Some(u16::from_le_bytes(bytes.get(o..o + 2)?.try_into().ok()?));
    let u32_at = |o: usize| Some(u32::from_le_bytes(bytes.get(o..o + 4)?.try_into().ok()?));
    let count = usize::from(u16_at(4)?);
    let mut best: Option<(u32, u16, &[u8])> = None;
    for i in 0..count {
        let e = 6 + i * 16;
        let side = |b: u8| if b == 0 { 256 } else { u32::from(b) };
        let (w, h) = (side(*bytes.get(e)?), side(*bytes.get(e + 1)?));
        let bpp = u16_at(e + 6)?;
        let (len, off) = (u32_at(e + 8)? as usize, u32_at(e + 12)? as usize);
        let Some(data) = bytes.get(off..off.checked_add(len)?) else {
            continue;
        };
        let key = (w * h, bpp);
        if best.is_none_or(|(a, b, _)| key > (a, b)) {
            best = Some((key.0, key.1, data));
        }
    }
    let data = best?.2;
    if data.starts_with(b"\x89PNG") {
        decode_png(data)
    } else {
        decode_dib(data)
    }
}

/// A BITMAPINFOHEADER image as an icon stores it: bottom-up rows of
/// 1, 4, 8, 24 or 32 bits, then an AND mask that clears transparent pixels.
fn decode_dib(d: &[u8]) -> Option<Bitmap> {
    let u16_at = |o: usize| Some(u16::from_le_bytes(d.get(o..o + 2)?.try_into().ok()?));
    let u32_at = |o: usize| Some(u32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?));
    let header = u32_at(0)? as usize;
    let width = u32_at(4)?;
    let height = (u32_at(8)? as i32).unsigned_abs() / 2;
    let bpp = u16_at(14)?;
    if u32_at(16)? != 0 || width == 0 || height == 0 || width > 1024 || height > 1024 {
        return None;
    }
    let colors = match u32_at(32)? {
        0 if bpp <= 8 => 1usize << bpp,
        n => n as usize,
    };
    let palette = header;
    let pixels = palette + if bpp <= 8 { colors * 4 } else { 0 };
    let (w, h) = (width as usize, height as usize);
    let stride = (w * usize::from(bpp)).div_ceil(32) * 4;
    let mask_stride = w.div_ceil(32) * 4;
    let mask = pixels + stride * h;
    let mut rgba = vec![0u8; w * h * 4];
    let mut any_alpha = false;
    for y in 0..h {
        let row = pixels + (h - 1 - y) * stride;
        for x in 0..w {
            let px = match bpp {
                32 => {
                    let p = d.get(row + x * 4..row + x * 4 + 4)?;
                    any_alpha |= p[3] != 0;
                    [p[2], p[1], p[0], p[3]]
                }
                24 => {
                    let p = d.get(row + x * 3..row + x * 3 + 3)?;
                    [p[2], p[1], p[0], 255]
                }
                1 | 4 | 8 => {
                    let bit = x * usize::from(bpp);
                    let byte = *d.get(row + bit / 8)?;
                    let shift = 8 - usize::from(bpp) - bit % 8;
                    let index = usize::from(byte >> shift) & ((1 << bpp) - 1);
                    let p = d.get(palette + index * 4..palette + index * 4 + 4)?;
                    [p[2], p[1], p[0], 255]
                }
                _ => return None,
            };
            rgba[(y * w + x) * 4..][..4].copy_from_slice(&px);
        }
    }
    // A 32-bit image with an alpha channel ignores the mask.
    if !(bpp == 32 && any_alpha) {
        for y in 0..h {
            let row = mask + (h - 1 - y) * mask_stride;
            for x in 0..w {
                let clear = d
                    .get(row + x / 8)
                    .is_some_and(|b| b >> (7 - x % 8) & 1 == 1);
                let a = &mut rgba[(y * w + x) * 4 + 3];
                *a = if clear { 0 } else { 255 };
            }
        }
    }
    Some(Bitmap {
        width,
        height,
        rgba,
    })
}

/// The scale a file name's `@2x`/`@3x` suffix gives, or 1.
fn scale_of_path(path: &str) -> f64 {
    let stem = path.rsplit('/').next().unwrap_or(path);
    let stem = stem.rsplit_once('.').map(|(s, _)| s).unwrap_or(stem);
    let stem = stem.split('~').next().unwrap_or(stem);
    match stem.rsplit_once('@') {
        Some((_, "2x")) => 2.0,
        Some((_, "3x")) => 3.0,
        _ => 1.0,
    }
}

/// An image file's pixels and scale. A path without a scale suffix also
/// finds its `@3x` and `@2x` variants, as `imageWithContentsOfFile:` does.
fn load_file(path: &str) -> Option<(Bitmap, f64)> {
    let mut candidates = vec![path.to_owned()];
    if scale_of_path(path) == 1.0 {
        let (base, ext) = match path.rsplit_once('.') {
            Some((b, e)) if !e.contains('/') => (b.to_owned(), format!(".{e}")),
            _ => (path.to_owned(), ".png".to_owned()),
        };
        let device = env::device().scale.round() as i64;
        let mut scales = vec![device, 3, 2];
        scales.dedup();
        let variants: Vec<String> = scales
            .into_iter()
            .filter(|&s| s > 1)
            .map(|s| format!("{base}@{s}x{ext}"))
            .collect();
        candidates.splice(0..0, variants);
        if !path.contains('.') {
            candidates.push(format!("{path}.png"));
        }
    }
    candidates.into_iter().find_map(|p| {
        let bytes = crate::host::files().read(p.as_ref()).ok()?;
        Some((decode_image(&bytes)?, scale_of_path(&p)))
    })
}

fn image_with_file(m: &mut dyn Machine) -> Result<()> {
    let path = foundation::string_value(m.x(2)).unwrap_or_default();
    let img = match load_file(&path) {
        Some((b, scale)) => objc::autorelease(new_bitmap_image(Arc::new(b), scale, None)),
        None => 0,
    };
    ret(m, img)
}

fn init_with_file(m: &mut dyn Machine) -> Result<()> {
    let (obj, path) = (m.x(0), foundation::string_value(m.x(2)).unwrap_or_default());
    init_with(m, obj, load_file(&path))
}

/// Fills in an alloc'd image, or releases it and returns nil.
fn init_with(m: &mut dyn Machine, obj: Id, v: Option<(Bitmap, f64)>) -> Result<()> {
    match v {
        Some((b, scale)) => {
            objc::payload(obj, |d: &mut ImageData| {
                d.bitmap = Some(Arc::new(b));
                d.scale = scale;
            });
            ret(m, obj)
        }
        None => {
            objc::release(m, obj)?;
            ret(m, 0)
        }
    }
}

/// Decodes an NSData's image. Swift's `Data` arrives as the overlay's own
/// NSData subclass, so its bytes are asked for (Firefox's search engine
/// icons are `UIImage(data:)` of Data from Rust).
fn data_image(m: &mut dyn Machine, data: Id, scale: f64) -> Result<Option<(Bitmap, f64)>> {
    let bytes = foundation::data::bytes(m, data)?;
    Ok(decode_image(&bytes).map(|b| (b, if scale > 0.0 { scale } else { 1.0 })))
}

fn image_named(m: &mut dyn Machine) -> Result<()> {
    named_in(m, None)
}

/// `+imageNamed:inBundle:...`: like `+imageNamed:`, in the given bundle's
/// catalog and folder (the main bundle's for nil).
fn image_named_in_bundle(m: &mut dyn Machine) -> Result<()> {
    let bundle = m.x(3);
    let dir = if bundle == 0 {
        None
    } else {
        let p = objc::send(m, bundle, "bundlePath", &[])?;
        foundation::string_value(p).map(std::path::PathBuf::from)
    };
    named_in(m, dir)
}

/// The image named by the string in `x2`, from the bundle at `dir` or the
/// main bundle: an asset, or a loose file.
fn named_in(m: &mut dyn Machine, dir: Option<std::path::PathBuf>) -> Result<()> {
    let name = foundation::string_value(m.x(2)).unwrap_or_default();
    let found = assets::image_in(dir.as_deref(), &name, env::device().scale).or_else(|| {
        // Loose files in the bundle.
        let dir = dir
            .clone()
            .unwrap_or_else(|| env::with(|e| e.bundle_path.clone()));
        let path = dir.join(&name);
        load_file(&path.display().to_string()).map(|(b, s)| (Arc::new(b), s))
    });
    let Some((bitmap, scale)) = found else {
        return ret(m, 0);
    };
    let obj = new_bitmap_image(bitmap, scale, Some(name));
    ret(m, objc::autorelease(obj))
}

/// The side of a symbol image's stand-in: a symbol at the body text size.
const SYMBOL_SIDE: f64 = 20.0;

/// `+systemImageNamed:` and its variants. SF Symbols are Apple's, so cerise
/// draws the nearest Material Symbols icon (symbols.rs), or for a name it
/// has none for, a ring, the size of a symbol, as a template image that
/// takes its view's tint.
fn system_image_named(m: &mut dyn Machine) -> Result<()> {
    let name = foundation::string_value(m.x(2)).unwrap_or_default();
    let ops = match super::symbols::symbol_ops(&name, SYMBOL_SIDE, 400.0) {
        Some(ops) => ops,
        None => {
            super::symbols::note_unmapped(&name);
            let inner = Rect::new(1.0, 1.0, SYMBOL_SIDE - 2.0, SYMBOL_SIDE - 2.0);
            vec![DrawOp::Path {
                path: crate::graphics::rounded_rect(inner, [inner.width / 2.0; 4]),
                color: crate::graphics::Color::rgba(0.0, 0.0, 0.0, 1.0),
                stroke: Some(crate::graphics::Stroke::solid(1.7)),
                clip: None,
            }]
        }
    };
    let size = Size {
        width: SYMBOL_SIDE,
        height: SYMBOL_SIDE,
    };
    let obj = new_vector_image(size, env::device().scale, ops);
    objc::payload(obj, |d: &mut ImageData| {
        d.rendering = TEMPLATE;
        d.name = Some(name);
    });
    ret(m, objc::autorelease(obj))
}

/// `UIImageConfiguration` and `UIImageSymbolConfiguration`: every
/// constructor answers a new configuration, which keeps nothing.
fn symbol_configurations(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im};
    let class = |name: &str, sup: Class| {
        objc::class_named(name).unwrap_or_else(|| objc::define_class(name, Some(sup), true))
    };
    let base = class("UIImageConfiguration", nsobject);
    let symbol = class("UIImageSymbolConfiguration", base);
    fn new_config(m: &mut dyn Machine) -> Result<()> {
        let cls = m.x(0);
        let c = objc::send(m, cls, "new", &[])?;
        ret(m, objc::autorelease(c))
    }
    for sel in [
        "configurationWithTraitCollection:",
        "configurationWithLocale:",
    ] {
        cm(base, sel, new_config);
    }
    for sel in [
        "unspecifiedConfiguration",
        "configurationWithTextStyle:",
        "configurationWithTextStyle:scale:",
        "configurationWithPointSize:",
        "configurationWithPointSize:weight:",
        "configurationWithPointSize:weight:scale:",
        "configurationWithWeight:",
        "configurationWithScale:",
        "configurationWithFont:",
        "configurationWithFont:scale:",
        "configurationWithHierarchicalColor:",
        "configurationWithPaletteColors:",
        "configurationPreferringMulticolor",
        "configurationPreferringMonochrome",
    ] {
        cm(symbol, sel, new_config);
    }
    for sel in [
        "configurationByApplyingConfiguration:",
        "configurationWithTraitCollection:",
        "configurationWithoutTextStyle",
        "configurationWithoutPointSizeAndWeight",
        "configurationWithoutScale",
        "copyWithZone:",
    ] {
        im(base, sel, |m| {
            let obj = m.x(0);
            let v = if objc::sel_name(m.x(1)).starts_with("copy") {
                objc::retain(obj)
            } else {
                objc::autorelease(objc::retain(obj))
            };
            ret(m, v)
        });
    }
}

fn image_size_imp(m: &mut dyn Machine) -> Result<()> {
    let s = image_size(m.x(0));
    ret_size(m, s)
}

fn image_scale(m: &mut dyn Machine) -> Result<()> {
    let s = objc::try_payload(m.x(0), |d: &mut ImageData| d.scale).unwrap_or(1.0);
    ret_f(m, s)
}

/// The cap insets of a resizable image (top, left, bottom, right), zero
/// for others.
pub fn cap_insets(obj: Id) -> [f64; 4] {
    objc::try_payload(obj, |d: &mut ImageData| d.cap_insets).unwrap_or_default()
}

/// `resizableImageWithCapInsets:`: a copy of the image that records its
/// cap insets (a `UIEdgeInsets`, in `d0`-`d3`).
fn resizable(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let caps = [m.d(0), m.d(1), m.d(2), m.d(3)];
    let parts = objc::try_payload(obj, |d: &mut ImageData| {
        (d.bitmap.clone(), d.scale, d.name.clone(), d.vector.clone())
    });
    let Some((bitmap, scale, name, vector)) = parts else {
        return retain_autorelease_self(m);
    };
    let copy = objc::create_instance(image_class());
    objc::payload(copy, |d: &mut ImageData| {
        d.bitmap = bitmap;
        d.scale = scale;
        d.name = name;
        d.vector = vector;
        d.cap_insets = caps;
    });
    ret(m, objc::autorelease(copy))
}

fn retain_autorelease_self(m: &mut dyn Machine) -> Result<()> {
    let v = objc::autorelease(objc::retain(m.x(0)));
    ret(m, v)
}

/// `CGImageGetWidth` and friends, on the `UIImage` standing in for a
/// `CGImage`.
pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    fn pixels(obj: Id) -> (f64, f64) {
        let s = image_size(obj);
        let k = objc::try_payload(obj, |d: &mut ImageData| d.scale).unwrap_or(1.0);
        ((s.width * k).round(), (s.height * k).round())
    }
    vec![
        ("_CGImageGetWidth", |m| {
            let v = pixels(m.x(0)).0;
            ret(m, v as u64)
        }),
        ("_CGImageGetHeight", |m| {
            let v = pixels(m.x(0)).1;
            ret(m, v as u64)
        }),
        ("_CGImageRetain", |m| {
            let v = objc::retain(m.x(0));
            ret(m, v)
        }),
        ("_CGImageRelease", |m| {
            let v = m.x(0);
            if v != 0 {
                objc::release(m, v)?;
            }
            Ok(())
        }),
        // An image's pixels in a file: nil for an image cerise holds as
        // drawing rather than pixels, as UIKit returns nil for an image
        // without bitmap data.
        ("_UIImagePNGRepresentation", |m| {
            let png = objc::try_payload(m.x(0), |d: &mut ImageData| d.bitmap.clone())
                .flatten()
                .and_then(|b| encode_png(&b));
            ret(m, png.map_or(0, |bytes| foundation::data::data(&bytes)))
        }),
        ("_UIImageJPEGRepresentation", |m| {
            let quality = m.d(0);
            let jpeg = objc::try_payload(m.x(0), |d: &mut ImageData| d.bitmap.clone())
                .flatten()
                .and_then(|b| encode_jpeg(&b, quality));
            ret(m, jpeg.map_or(0, |bytes| foundation::data::data(&bytes)))
        }),
        ("_CGImageGetBitsPerComponent", |m| ret(m, 8)),
        ("_CGImageGetBitsPerPixel", |m| ret(m, 32)),
        ("_CGImageGetBytesPerRow", |m| {
            let v = pixels(m.x(0)).0 as u64 * 4;
            ret(m, v)
        }),
        // kCGImageAlphaLast.
        ("_CGImageGetAlphaInfo", |m| ret(m, 3)),
        // ImageIO: an image source holds the encoded bytes; its images are
        // UIImages, as cerise's CGImages are.
        ("_CGImageSourceCreateWithData", |m| {
            let bytes = {
                let o = m.x(0);
                foundation::data::bytes(m, o)?
            };
            ret(m, new_image_source(bytes))
        }),
        ("_CGImageSourceCreateWithURL", |m| {
            let url = m.x(0);
            let path = objc::send(m, url, "path", &[])?;
            let bytes = foundation::string_value(path)
                .and_then(|p| crate::host::files().read(std::path::Path::new(&p)).ok());
            ret(m, bytes.map(new_image_source).unwrap_or(0))
        }),
        ("_CGImageSourceGetCount", |m| {
            let v = source_bitmap(m.x(0)).is_some();
            ret(m, v as u64)
        }),
        // kCGImageStatusComplete, or kCGImageStatusUnknownType.
        ("_CGImageSourceGetStatus", |m| {
            let v: i64 = if source_bitmap(m.x(0)).is_some() {
                0
            } else {
                -3
            };
            ret(m, v as u64)
        }),
        ("_CGImageSourceGetType", |m| {
            let png = source_bytes(m.x(0)).starts_with(b"\x89PNG");
            let v = if png {
                foundation::static_string("public.png")
            } else {
                0
            };
            ret(m, v)
        }),
        ("_CGImageSourceCopyPropertiesAtIndex", |m| {
            let Some(b) = source_bitmap(m.x(0)) else {
                return ret(m, 0);
            };
            let n = |v: u64| foundation::value::number(foundation::value::Number::int(v as i64));
            let entries = [
                (
                    foundation::static_string("kCGImagePropertyPixelWidth"),
                    n(b.width as u64),
                ),
                (
                    foundation::static_string("kCGImagePropertyPixelHeight"),
                    n(b.height as u64),
                ),
                (
                    foundation::static_string("kCGImagePropertyOrientation"),
                    n(1),
                ),
            ];
            let cls = objc::class_named("NSDictionary").unwrap_or(0);
            let d = foundation::collections::new_dictionary_of(m, cls, &entries)?;
            ret(m, d)
        }),
        ("_CGImageSourceCopyProperties", |m| {
            let cls = objc::class_named("NSDictionary").unwrap_or(0);
            let d = foundation::collections::new_dictionary_of(m, cls, &[])?;
            ret(m, d)
        }),
        // The full image also stands in for a thumbnail: drawing scales it.
        ("_CGImageSourceCreateImageAtIndex", source_image),
        ("_CGImageSourceCreateThumbnailAtIndex", source_image),
        ("_CGImageSourceRemoveCacheAtIndex", |_| Ok(())),
    ]
}

#[derive(Default)]
struct ImageSourceData {
    bytes: Arc<Vec<u8>>,
    decoded: Option<Option<Arc<Bitmap>>>,
}

impl Payload for ImageSourceData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

crate::process_local! {
    static SOURCE_CLASS: crate::process::Cell<Option<Class>> = const { crate::process::Cell::new(None) };
}

/// A `CGImageSourceRef` for `bytes`, with a retain count of one.
fn new_image_source(bytes: Vec<u8>) -> Id {
    let cls = SOURCE_CLASS.with(|c| c.get()).unwrap_or_else(|| {
        let cls = objc::define_class("CGImageSource", Some(foundation::nsobject()), true);
        SOURCE_CLASS.with(|c| c.set(Some(cls)));
        cls
    });
    let obj = objc::create_instance(cls);
    objc::payload(obj, |d: &mut ImageSourceData| d.bytes = Arc::new(bytes));
    obj
}

fn source_bytes(src: Id) -> Arc<Vec<u8>> {
    objc::try_payload(src, |d: &mut ImageSourceData| d.bytes.clone()).unwrap_or_default()
}

/// The source's image, decoded once.
fn source_bitmap(src: Id) -> Option<Arc<Bitmap>> {
    objc::try_payload(src, |d: &mut ImageSourceData| {
        if d.decoded.is_none() {
            d.decoded = Some(decode_image(&d.bytes).map(Arc::new));
        }
        d.decoded.clone().flatten()
    })
    .flatten()
}

fn source_image(m: &mut dyn Machine) -> Result<()> {
    let (src, index) = (m.x(0), m.x(1));
    let img = match source_bitmap(src) {
        Some(b) if index == 0 => new_bitmap_image(b, 1.0, None),
        _ => 0,
    };
    ret(m, img)
}

fn retain_self(m: &mut dyn Machine) -> Result<()> {
    let v = objc::retain(m.x(0));
    ret(m, v)
}

// ---- UIImageView -----------------------------------------------------------

fn image_view_image(m: &mut dyn Machine) -> Result<()> {
    let img = view::view(m.x(0), |v| v.image.unwrap_or(0));
    ret(m, img)
}

fn image_view_set_image(m: &mut dyn Machine) -> Result<()> {
    let (obj, img) = (m.x(0), m.x(2));
    let old = view::view(obj, |v| store_strong(v.image.get_or_insert(0), img));
    if image_size(old) != image_size(img) {
        super::autolayout::invalidate();
    }
    objc::release(m, old)
}

/// An image view's natural size is its image's, or none without one.
fn image_view_intrinsic_size(m: &mut dyn Machine) -> Result<()> {
    let img = view::view(m.x(0), |v| v.image.unwrap_or(0));
    let size = if img == 0 {
        Size {
            width: -1.0,
            height: -1.0,
        }
    } else {
        image_size(img)
    };
    ret_size(m, size)
}

fn image_view_init_with_image(m: &mut dyn Machine) -> Result<()> {
    let (obj, img) = (m.x(0), m.x(2));
    let size = image_size(img);
    let obj = objc::send_f(
        m,
        obj,
        "initWithFrame:",
        &[],
        &[0.0, 0.0, size.width, size.height],
    )?;
    if obj != 0 {
        objc::send(m, obj, "setImage:", &[img])?;
    }
    ret(m, obj)
}

fn image_view_size_that_fits(m: &mut dyn Machine) -> Result<()> {
    let img = view::view(m.x(0), |v| v.image.unwrap_or(0));
    ret_size(m, image_size(img))
}

fn image_view_size_to_fit(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let f = view::view(obj, |v| v.frame);
    let s = image_size(view::view(obj, |v| v.image.unwrap_or(0)));
    set_frame(m, obj, Rect::new(f.x, f.y, s.width, s.height))
}

// UIViewContentMode
const SCALE_TO_FILL: i64 = 0;
const SCALE_ASPECT_FIT: i64 = 1;
const SCALE_ASPECT_FILL: i64 = 2;
const CENTER: i64 = 4;
const TOP: i64 = 5;
const BOTTOM: i64 = 6;
const LEFT: i64 = 7;
const RIGHT: i64 = 8;
const TOP_LEFT: i64 = 9;
const TOP_RIGHT: i64 = 10;
const BOTTOM_LEFT: i64 = 11;
const BOTTOM_RIGHT: i64 = 12;

/// Where an image of `size` points goes in `bounds` for a content mode.
pub fn place(mode: i64, bounds: Rect, size: Size) -> Rect {
    if size.width <= 0.0 || size.height <= 0.0 {
        return bounds;
    }
    let scaled = |k: f64| Size {
        width: size.width * k,
        height: size.height * k,
    };
    let s = match mode {
        SCALE_TO_FILL => return bounds,
        SCALE_ASPECT_FIT => scaled((bounds.width / size.width).min(bounds.height / size.height)),
        SCALE_ASPECT_FILL => scaled((bounds.width / size.width).max(bounds.height / size.height)),
        _ => size,
    };
    let (dx, dy) = (bounds.width - s.width, bounds.height - s.height);
    let (fx, fy) = match mode {
        TOP => (0.5, 0.0),
        BOTTOM => (0.5, 1.0),
        LEFT => (0.0, 0.5),
        RIGHT => (1.0, 0.5),
        TOP_LEFT => (0.0, 0.0),
        TOP_RIGHT => (1.0, 0.0),
        BOTTOM_LEFT => (0.0, 1.0),
        BOTTOM_RIGHT => (1.0, 1.0),
        // Aspect fit and fill, centre, and redraw.
        _ => (0.5, 0.5),
    };
    let _ = CENTER;
    Rect::new(bounds.x + dx * fx, bounds.y + dy * fy, s.width, s.height)
}

/// The drawing for an image view whose bounds are at `rect` on screen.
/// `img` drawn in `rect`, filled with `color` unless it is an original
/// image or has a tint of its own: for controls that draw their images
/// as templates in their text colour.
/// Whether `img` is drawn in the colour it is given: not always-original
/// and without a tint colour of its own.
pub(crate) fn takes_tint(img: Id) -> bool {
    objc::try_payload(img, |d: &mut ImageData| {
        d.rendering != ORIGINAL && d.tint.is_none()
    })
    .unwrap_or(true)
}

pub(crate) fn tinted_image_ops(
    img: Id,
    rect: Rect,
    color: crate::graphics::Color,
    alpha: f64,
    clip: Option<Rect>,
) -> Vec<DrawOp> {
    // An image given a tint colour is drawn in it whatever its mode, as
    // `imageWithTintColor:renderingMode:` with always-original does;
    // otherwise only a non-original image takes `color`.
    let color = objc::try_payload(img, |d: &mut ImageData| (d.rendering, d.tint))
        .and_then(|(r, t)| t.or((r != ORIGINAL).then_some(color)));
    let p = crate::graphics::Placement::translate(0.0, 0.0);
    image_ops(img, rect)
        .iter()
        .map(|op| match (op.placed(&p, alpha, clip), color) {
            (
                DrawOp::Image {
                    rect,
                    bitmap,
                    alpha,
                    clip,
                },
                Some(c),
            ) => DrawOp::Image {
                rect,
                bitmap: tinted(&bitmap, c),
                alpha,
                clip,
            },
            // A drawn template image, such as a symbol's stand-in, takes
            // the tint's colour and keeps its own opacity.
            (
                DrawOp::Path {
                    path,
                    color: own,
                    stroke,
                    clip,
                },
                Some(c),
            ) => DrawOp::Path {
                path,
                color: c.with_alpha_scaled(own.a),
                stroke,
                clip,
            },
            (op, _) => op,
        })
        .collect()
}

pub(crate) fn image_view_ops(
    obj: Id,
    rect: Rect,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    let (img, mode) = view::view(obj, |v| (v.image.unwrap_or(0), v.content_mode));
    let placed = place(mode, rect, image_size(img));
    let p = crate::graphics::Placement::translate(0.0, 0.0);
    // A button's image view draws automatic images as templates.
    let auto_template = foundation::props::get(obj, "_templateImages") != 0;
    let color = template_color(img, obj, auto_template);
    ops.extend(image_ops(img, placed).iter().map(|op| {
        let op = op.placed(&p, alpha, clip);
        match (op, color) {
            (
                DrawOp::Image {
                    rect,
                    bitmap,
                    alpha,
                    clip,
                },
                Some(c),
            ) => DrawOp::Image {
                rect,
                bitmap: tinted(&bitmap, c),
                alpha,
                clip,
            },
            // A drawn template image, such as a symbol's stand-in, takes
            // the tint's colour and keeps its own opacity.
            (
                DrawOp::Path {
                    path,
                    color: own,
                    stroke,
                    clip,
                },
                Some(c),
            ) => DrawOp::Path {
                path,
                color: c.with_alpha_scaled(own.a),
                stroke,
                clip,
            },
            (op, _) => op,
        }
    }));
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let nsobject = foundation::nsobject();
    let image = define_class("UIImage", Some(nsobject), true);
    cm(image, "imageNamed:", image_named);
    for sel in [
        "imageNamed:inBundle:compatibleWithTraitCollection:",
        "imageNamed:inBundle:withConfiguration:",
    ] {
        cm(image, sel, image_named_in_bundle);
    }
    cm(image, "imageNamed:withConfiguration:", image_named);
    for sel in [
        "systemImageNamed:",
        "systemImageNamed:withConfiguration:",
        "systemImageNamed:compatibleWithTraitCollection:",
        "systemImageNamed:variableValue:withConfiguration:",
    ] {
        cm(image, sel, system_image_named);
    }
    cm(image, "imageWithContentsOfFile:", image_with_file);
    cm(image, "imageWithData:", |m| {
        let data = m.x(2);
        let v = data_image(m, data, 1.0)?;
        let img = v
            .map(|(b, s)| objc::autorelease(new_bitmap_image(Arc::new(b), s, None)))
            .unwrap_or(0);
        ret(m, img)
    });
    cm(image, "imageWithData:scale:", |m| {
        let (data, scale) = (m.x(2), m.d(0));
        let v = data_image(m, data, scale)?;
        let img = v
            .map(|(b, s)| objc::autorelease(new_bitmap_image(Arc::new(b), s, None)))
            .unwrap_or(0);
        ret(m, img)
    });
    for sel in ["imageWithCGImage:", "imageWithCGImage:scale:orientation:"] {
        cm(image, sel, |m| {
            let img = from_cgimage(m.x(2), cgimage_scale(m));
            ret(m, objc::autorelease(img))
        });
    }
    // An init answers a new image in place of the one allocated.
    for sel in ["initWithCGImage:", "initWithCGImage:scale:orientation:"] {
        im(image, sel, |m| {
            let (obj, img) = (m.x(0), from_cgimage(m.x(2), cgimage_scale(m)));
            objc::release(m, obj)?;
            ret(m, img)
        });
    }
    // An animated image shows its first frame wherever it is drawn; it
    // keeps its frames and duration for `images` and `duration`.
    foundation::props::objects(image, &["_animationImages"]);
    foundation::props::doubles(image, &[("_animationDuration", 0.0)]);
    cm(image, "animatedImageWithImages:duration:", |m| {
        let (frames, duration) = (m.x(2), m.d(0));
        let first = foundation::collections::items(frames)
            .first()
            .copied()
            .unwrap_or(0);
        let Some(data) = objc::try_payload(first, |d: &mut ImageData| d.clone()) else {
            return ret(m, 0);
        };
        let img = objc::create_instance(image_class());
        objc::payload(img, |d: &mut ImageData| *d = data);
        let frames = objc::send(m, frames, "copy", &[])?;
        foundation::props::set_object(m, img, "_animationImages", frames)?;
        objc::release(m, frames)?;
        foundation::props::set_raw(img, "_animationDuration", duration.to_bits());
        ret(m, objc::autorelease(img))
    });
    im(image, "initWithContentsOfFile:", init_with_file);
    im(image, "initWithData:", |m| {
        let (obj, data) = (m.x(0), m.x(2));
        let v = data_image(m, data, 1.0)?;
        init_with(m, obj, v)
    });
    im(image, "initWithData:scale:", |m| {
        let (obj, data, scale) = (m.x(0), m.x(2), m.d(0));
        let v = data_image(m, data, scale)?;
        init_with(m, obj, v)
    });
    for (sel, f) in [
        // The image stands in for its CGImage.
        ("CGImage", retain_autorelease_self as HostFn),
        ("imageWithRenderingMode:", with_rendering_mode),
        ("imageWithTintColor:", with_tint),
        ("imageWithTintColor:renderingMode:", with_tint),
        ("resizableImageWithCapInsets:", resizable),
        ("resizableImageWithCapInsets:resizingMode:", resizable),
        ("imageWithAlignmentRectInsets:", retain_autorelease_self),
        (
            "imageFlippedForRightToLeftLayoutDirection",
            retain_autorelease_self,
        ),
        ("imageWithConfiguration:", retain_autorelease_self),
        ("renderingMode", |m| {
            let v = objc::try_payload(m.x(0), |d: &mut ImageData| d.rendering).unwrap_or(0);
            ret(m, v)
        }),
        ("capInsets", |m| {
            let [t, l, b, r] = cap_insets(m.x(0));
            super::ret_rect(m, Rect::new(t, l, b, r))
        }),
        ("alignmentRectInsets", |m| {
            super::ret_rect(m, Rect::default())
        }),
        ("resizingMode", |m| ret(m, 0)),
        ("imageOrientation", |m| ret(m, 0)),
        ("images", |m| {
            let v = foundation::props::get(m.x(0), "_animationImages");
            ret(m, v)
        }),
        ("duration", |m| {
            let v = foundation::props::get_f64(m.x(0), "_animationDuration");
            ret_f(m, v)
        }),
        ("isSymbolImage", |m| ret(m, 0)),
        // Images here are never made from a Core Image image.
        ("CIImage", |m| ret(m, 0)),
    ] {
        im(image, sel, f);
    }
    for (sel, f) in [
        ("size", image_size_imp as HostFn),
        ("scale", image_scale),
        ("copyWithZone:", retain_self),
    ] {
        im(image, sel, f);
    }
    CLASS.with(|c| c.set(Some(image)));

    let image_view = define_class("UIImageView", Some(view::view_class()), true);
    // A symbol configuration is kept, but cerise's symbol stand-ins are all
    // one size, so it changes nothing yet.
    foundation::props::objects(image_view, &["preferredSymbolConfiguration"]);
    symbol_configurations(nsobject);
    for (sel, f) in [
        ("initWithImage:", image_view_init_with_image as HostFn),
        ("image", image_view_image),
        ("setImage:", image_view_set_image),
        ("sizeThatFits:", image_view_size_that_fits),
        ("sizeToFit", image_view_size_to_fit),
        ("intrinsicContentSize", image_view_intrinsic_size),
    ] {
        im(image_view, sel, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_takes_the_tint_colour_and_keeps_its_shape() {
        let src = Arc::new(Bitmap {
            width: 2,
            height: 1,
            rgba: vec![10, 20, 30, 255, 200, 100, 50, 0],
        });
        let purple = crate::graphics::Color::rgba(0.5, 0.0, 1.0, 0.5);
        let t = tinted(&src, purple);
        assert_eq!(t.rgba, vec![128, 0, 255, 128, 128, 0, 255, 0]);
        // The same image in the same colour is tinted once.
        assert!(Arc::ptr_eq(&t, &tinted(&src, purple)));
    }

    #[test]
    fn png_and_jpeg_files_decode_to_the_same_pixels() {
        let bitmap = Bitmap {
            width: 2,
            height: 1,
            rgba: vec![255, 0, 0, 255, 0, 0, 255, 255],
        };
        let png = super::encode_png(&bitmap).unwrap();
        assert_eq!(super::decode_png(&png).unwrap().rgba, bitmap.rgba);
        let jpeg = super::encode_jpeg(&bitmap, 0.9).unwrap();
        assert_eq!(&jpeg[..2], &[0xff, 0xd8]);
        let back = super::decode_image(&jpeg).unwrap();
        assert_eq!((back.width, back.height), (2, 1));
        let p = &back.rgba;
        assert!(p[0] > 200 && p[6] > 150 && p[3] == 255, "{p:?}");
    }

    /// An `.ico` file of the given (width, height, bpp, entry bytes).
    fn ico(entries: &[(u8, u8, u16, Vec<u8>)]) -> Vec<u8> {
        let mut out = vec![0, 0, 1, 0, entries.len() as u8, 0];
        let mut off = 6 + 16 * entries.len();
        for (w, h, bpp, data) in entries {
            out.extend([*w, *h, 0, 0, 1, 0]);
            out.extend(bpp.to_le_bytes());
            out.extend((data.len() as u32).to_le_bytes());
            out.extend((off as u32).to_le_bytes());
            off += data.len();
        }
        for (.., data) in entries {
            out.extend(data);
        }
        out
    }

    /// A BITMAPINFOHEADER for a w×h icon image (height doubled for the mask).
    fn dib_header(w: u32, h: u32, bpp: u16, colors: u32) -> Vec<u8> {
        let mut d = Vec::new();
        d.extend(40u32.to_le_bytes());
        d.extend(w.to_le_bytes());
        d.extend((h * 2).to_le_bytes());
        d.extend(1u16.to_le_bytes());
        d.extend(bpp.to_le_bytes());
        d.extend([0; 16]); // compression, image size, resolution
        d.extend(colors.to_le_bytes());
        d.extend([0; 4]);
        d
    }

    #[test]
    fn ico_bmp_entries_decode_bottom_up_with_mask() {
        // 2×2, 24-bit: bottom row blue, green; top row red, white.
        let mut d = dib_header(2, 2, 24, 0);
        d.extend([255, 0, 0, 0, 255, 0, 0, 0]); // bottom row, padded to 8
        d.extend([0, 0, 255, 255, 255, 255, 0, 0]); // top row
        d.extend([0, 0, 0, 0]); // mask bottom row: opaque
        d.extend([0x40, 0, 0, 0]); // mask top row: second pixel clear
        let b = super::decode_image(&ico(&[(2, 2, 24, d)])).unwrap();
        assert_eq!((b.width, b.height), (2, 2));
        assert_eq!(&b.rgba[..8], &[255, 0, 0, 255, 255, 255, 255, 0]);
        assert_eq!(&b.rgba[8..], &[0, 0, 255, 255, 0, 255, 0, 255]);

        // 4-bit paletted, 3×1: indexes 1, 0, 1.
        let mut d = dib_header(3, 1, 4, 2);
        d.extend([0, 0, 0, 0, 0, 128, 255, 0]); // black, orange
        d.extend([0x10, 0x10, 0, 0]);
        d.extend([0, 0, 0, 0]);
        let b = super::decode_image(&ico(&[(3, 1, 4, d)])).unwrap();
        assert_eq!(b.rgba, [255, 128, 0, 255, 0, 0, 0, 255, 255, 128, 0, 255]);
    }

    #[test]
    fn ico_picks_the_largest_entry_even_as_png() {
        let big = Bitmap {
            width: 3,
            height: 3,
            rgba: [10, 20, 30, 40].repeat(9),
        };
        let png = super::encode_png(&big).unwrap();
        let mut small = dib_header(1, 1, 32, 0);
        small.extend([1, 2, 3, 4, 0, 0, 0, 0]);
        let b = super::decode_image(&ico(&[(1, 1, 32, small.clone()), (3, 3, 32, png)])).unwrap();
        assert_eq!(b.rgba, big.rgba);
        // A 32-bit BMP with alpha keeps its own alpha.
        let b = super::decode_image(&ico(&[(1, 1, 32, small)])).unwrap();
        assert_eq!(b.rgba, [3, 2, 1, 4]);
    }

    const B: Rect = Rect::new(10.0, 20.0, 100.0, 50.0);
    const S: Size = Size {
        width: 20.0,
        height: 10.0,
    };

    #[test]
    fn content_modes_place_the_image() {
        assert_eq!(place(SCALE_TO_FILL, B, S), B);
        assert_eq!(
            place(SCALE_ASPECT_FIT, B, S),
            Rect::new(10.0, 20.0, 100.0, 50.0)
        );
        assert_eq!(
            place(
                SCALE_ASPECT_FIT,
                B,
                Size {
                    width: 10.0,
                    height: 10.0
                }
            ),
            Rect::new(35.0, 20.0, 50.0, 50.0)
        );
        assert_eq!(
            place(
                SCALE_ASPECT_FILL,
                B,
                Size {
                    width: 10.0,
                    height: 10.0
                }
            ),
            Rect::new(10.0, -5.0, 100.0, 100.0)
        );
        assert_eq!(place(CENTER, B, S), Rect::new(50.0, 40.0, 20.0, 10.0));
        assert_eq!(place(BOTTOM_RIGHT, B, S), Rect::new(90.0, 60.0, 20.0, 10.0));
    }

    #[test]
    fn flipping_reverses_the_rows() {
        let b = Arc::new(Bitmap {
            width: 1,
            height: 2,
            rgba: vec![255, 0, 0, 255, 0, 0, 0, 0],
        });
        assert_eq!(flipped(&b).rgba, vec![0, 0, 0, 0, 255, 0, 0, 255]);
    }
}
