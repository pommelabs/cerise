//! Textures: pixels in memory, in one of Metal's pixel formats.
//!
//! Only the base mipmap level and the first slice are stored. A
//! multisample texture keeps one sample per pixel, so resolving it is a
//! copy.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use crate::foundation::props;
use crate::mem;
use crate::objc::Id;

/// Memory holding pixels, shared by a texture, its views and the
/// IOSurface it may come from.
pub(crate) struct Backing {
    pub ptr: u64,
    owned: bool,
    /// Goes up each time the pixels change on the CPU, so a host GPU's
    /// copy knows when it is out of date. Taken from [`NEXT_VERSION`], so
    /// no two backings ever share a version.
    version: AtomicU64,
}

/// The next version any backing gets. A host GPU caches its copies by
/// [`Backing::ptr`], and memory freed by one texture is often handed to
/// the next, so versions that started at 1 for every backing made a new
/// texture look like an up-to-date copy of the old one.
static NEXT_VERSION: AtomicU64 = AtomicU64::new(1);

impl Backing {
    pub fn new(len: usize) -> Arc<Backing> {
        Arc::new(Backing {
            ptr: mem::alloc(len.max(16)),
            owned: true,
            version: AtomicU64::new(NEXT_VERSION.fetch_add(1, Ordering::Relaxed)),
        })
    }

    pub fn version(&self) -> u64 {
        self.version.load(Ordering::Relaxed)
    }

    /// Notes that the pixels changed, and returns the new version.
    pub fn changed(&self) -> u64 {
        let v = NEXT_VERSION.fetch_add(1, Ordering::Relaxed);
        self.version.fetch_max(v, Ordering::Relaxed);
        v
    }
}

impl Drop for Backing {
    fn drop(&mut self) {
        if self.owned {
            mem::free(self.ptr);
        }
    }
}

pub(crate) struct Texture {
    pub width: u32,
    pub height: u32,
    /// `MTLPixelFormat`.
    pub format: u64,
    pub texture_type: u64,
    pub mip_levels: u64,
    pub sample_count: u64,
    pub usage: u64,
    pub iosurface: Id,
    pub bytes_per_row: usize,
    pub backing: Arc<Backing>,
}

// Pixel formats.
pub(crate) const A8_UNORM: u64 = 1;
pub(crate) const R8_UNORM: u64 = 10;
pub(crate) const R16_FLOAT: u64 = 25;
pub(crate) const RG8_UNORM: u64 = 30;
pub(crate) const R32_FLOAT: u64 = 55;
pub(crate) const RG16_FLOAT: u64 = 65;
pub(crate) const RGBA8_UNORM: u64 = 70;
pub(crate) const RGBA8_UNORM_SRGB: u64 = 71;
pub(crate) const BGRA8_UNORM: u64 = 80;
pub(crate) const BGRA8_UNORM_SRGB: u64 = 81;
pub(crate) const RGBA16_FLOAT: u64 = 115;
pub(crate) const RGBA32_FLOAT: u64 = 125;
/// Extended range: 10 bits in the top of each 16-bit channel, B G R A.
pub(crate) const R32_UINT: u64 = 53;
pub(crate) const R32_SINT: u64 = 54;
pub(crate) const RGBA8_UINT: u64 = 73;
pub(crate) const RGBA8_SINT: u64 = 74;
pub(crate) const RGBA16_UINT: u64 = 113;
pub(crate) const RGBA16_SINT: u64 = 114;
pub(crate) const RGBA32_UINT: u64 = 123;
pub(crate) const RGBA32_SINT: u64 = 124;
pub(crate) const BGRA10_XR: u64 = 552;
pub(crate) const BGRA10_XR_SRGB: u64 = 553;
pub(crate) const DEPTH32_FLOAT: u64 = 252;
pub(crate) const STENCIL8: u64 = 253;
pub(crate) const DEPTH24_STENCIL8: u64 = 255;
pub(crate) const DEPTH32_FLOAT_STENCIL8: u64 = 260;

pub(crate) fn bytes_per_pixel(format: u64) -> usize {
    match format {
        A8_UNORM | R8_UNORM | STENCIL8 => 1,
        R16_FLOAT | RG8_UNORM => 2,
        RG16_FLOAT | R32_FLOAT | DEPTH32_FLOAT => 4,
        RGBA16_FLOAT
        | RGBA16_UINT
        | RGBA16_SINT
        | BGRA10_XR
        | BGRA10_XR_SRGB
        | DEPTH24_STENCIL8
        | DEPTH32_FLOAT_STENCIL8 => 8,
        RGBA32_FLOAT | RGBA32_UINT | RGBA32_SINT => 16,
        _ => 4,
    }
}

pub(crate) fn half_to_f32(h: u16) -> f32 {
    let sign = ((h >> 15) as u32) << 31;
    let exp = ((h >> 10) & 0x1f) as u32;
    let frac = (h & 0x3ff) as u32;
    let bits = if exp == 0 {
        if frac == 0 {
            sign
        } else {
            // Subnormal.
            let mut e = 127 - 15 + 1;
            let mut f = frac;
            while f & 0x400 == 0 {
                f <<= 1;
                e -= 1;
            }
            sign | ((e as u32) << 23) | ((f & 0x3ff) << 13)
        }
    } else if exp == 31 {
        sign | 0x7f80_0000 | (frac << 13)
    } else {
        sign | ((exp + 127 - 15) << 23) | (frac << 13)
    };
    f32::from_bits(bits)
}

pub(crate) fn f32_to_half(v: f32) -> u16 {
    let bits = v.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32;
    let frac = bits & 0x7f_ffff;
    if exp == 255 {
        return sign | 0x7c00 | if frac != 0 { 0x200 } else { 0 };
    }
    let e = exp - 127 + 15;
    if e >= 31 {
        return sign | 0x7c00;
    }
    if e <= 0 {
        if e < -10 {
            return sign;
        }
        let f = (frac | 0x80_0000) >> (1 - e);
        return sign | ((f + 0x1000) >> 13) as u16;
    }
    let h = sign as u32 | ((e as u32) << 10) | (frac >> 13);
    // Round to nearest.
    (h + ((frac >> 12) & 1)) as u16
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// An extended-range channel: (x - 384) / 510 for its 10 bits.
fn xr(p: &[u8], i: usize) -> f32 {
    let v = u16::from_le_bytes([p[i], p[i + 1]]) >> 6;
    (v as f32 - 384.0) / 510.0
}

fn to_xr(v: f32, p: &mut [u8], i: usize) {
    let x = (v * 510.0 + 384.0).round().clamp(0.0, 1023.0) as u16;
    p[i..i + 2].copy_from_slice(&(x << 6).to_le_bytes());
}

fn unorm(b: u8) -> f32 {
    b as f32 * (1.0 / 255.0)
}

fn to_unorm(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// Reads one pixel as RGBA.
pub(crate) fn load(format: u64, p: &[u8]) -> [f32; 4] {
    let h = |i: usize| half_to_f32(u16::from_le_bytes([p[i], p[i + 1]]));
    let f = |i: usize| f32::from_le_bytes([p[i], p[i + 1], p[i + 2], p[i + 3]]);
    match format {
        BGRA8_UNORM => [unorm(p[2]), unorm(p[1]), unorm(p[0]), unorm(p[3])],
        BGRA8_UNORM_SRGB => [
            srgb_to_linear(unorm(p[2])),
            srgb_to_linear(unorm(p[1])),
            srgb_to_linear(unorm(p[0])),
            unorm(p[3]),
        ],
        RGBA8_UNORM_SRGB => [
            srgb_to_linear(unorm(p[0])),
            srgb_to_linear(unorm(p[1])),
            srgb_to_linear(unorm(p[2])),
            unorm(p[3]),
        ],
        BGRA10_XR => [xr(p, 4), xr(p, 2), xr(p, 0), xr(p, 6)],
        BGRA10_XR_SRGB => [
            srgb_to_linear(xr(p, 4)),
            srgb_to_linear(xr(p, 2)),
            srgb_to_linear(xr(p, 0)),
            xr(p, 6),
        ],
        A8_UNORM => [0.0, 0.0, 0.0, unorm(p[0])],
        R8_UNORM => [unorm(p[0]), 0.0, 0.0, 1.0],
        RG8_UNORM => [unorm(p[0]), unorm(p[1]), 0.0, 1.0],
        R16_FLOAT => [h(0), 0.0, 0.0, 1.0],
        RG16_FLOAT => [h(0), h(2), 0.0, 1.0],
        R32_FLOAT | DEPTH32_FLOAT => [f(0), 0.0, 0.0, 1.0],
        RGBA16_FLOAT => [h(0), h(2), h(4), h(6)],
        RGBA32_FLOAT => [f(0), f(4), f(8), f(12)],
        _ => [unorm(p[0]), unorm(p[1]), unorm(p[2]), unorm(p[3])],
    }
}

/// Writes one pixel from RGBA.
pub(crate) fn store(format: u64, c: [f32; 4], p: &mut [u8]) {
    let h = |i: usize, v: f32, p: &mut [u8]| {
        p[i..i + 2].copy_from_slice(&f32_to_half(v).to_le_bytes());
    };
    match format {
        BGRA8_UNORM => {
            p[0] = to_unorm(c[2]);
            p[1] = to_unorm(c[1]);
            p[2] = to_unorm(c[0]);
            p[3] = to_unorm(c[3]);
        }
        BGRA8_UNORM_SRGB => {
            p[0] = to_unorm(linear_to_srgb(c[2]));
            p[1] = to_unorm(linear_to_srgb(c[1]));
            p[2] = to_unorm(linear_to_srgb(c[0]));
            p[3] = to_unorm(c[3]);
        }
        RGBA8_UNORM_SRGB => {
            p[0] = to_unorm(linear_to_srgb(c[0]));
            p[1] = to_unorm(linear_to_srgb(c[1]));
            p[2] = to_unorm(linear_to_srgb(c[2]));
            p[3] = to_unorm(c[3]);
        }
        BGRA10_XR => {
            to_xr(c[2], p, 0);
            to_xr(c[1], p, 2);
            to_xr(c[0], p, 4);
            to_xr(c[3], p, 6);
        }
        BGRA10_XR_SRGB => {
            to_xr(linear_to_srgb(c[2]), p, 0);
            to_xr(linear_to_srgb(c[1]), p, 2);
            to_xr(linear_to_srgb(c[0]), p, 4);
            to_xr(c[3], p, 6);
        }
        A8_UNORM => p[0] = to_unorm(c[3]),
        R8_UNORM => p[0] = to_unorm(c[0]),
        RG8_UNORM => {
            p[0] = to_unorm(c[0]);
            p[1] = to_unorm(c[1]);
        }
        R16_FLOAT => h(0, c[0], p),
        RG16_FLOAT => {
            h(0, c[0], p);
            h(2, c[1], p);
        }
        R32_FLOAT | DEPTH32_FLOAT => p[..4].copy_from_slice(&c[0].to_le_bytes()),
        RGBA16_FLOAT => {
            for (i, v) in c.iter().enumerate() {
                h(i * 2, *v, p);
            }
        }
        RGBA32_FLOAT => {
            for i in 0..4 {
                p[i * 4..i * 4 + 4].copy_from_slice(&c[i].to_le_bytes());
            }
        }
        _ => {
            for i in 0..4 {
                p[i] = to_unorm(c[i]);
            }
        }
    }
}

/// The channels of an integer format: count, bytes each, and whether
/// signed; `None` for formats that hold floats or normalised values.
fn integer_channels(format: u64) -> Option<(usize, usize, bool)> {
    Some(match format {
        R32_UINT => (1, 4, false),
        R32_SINT => (1, 4, true),
        RGBA8_UINT => (4, 1, false),
        RGBA8_SINT => (4, 1, true),
        RGBA16_UINT => (4, 2, false),
        RGBA16_SINT => (4, 2, true),
        RGBA32_UINT => (4, 4, false),
        RGBA32_SINT => (4, 4, true),
        _ => return None,
    })
}

/// Reads one pixel as a shader's `read` sees it: an integer format's
/// integers (missing channels 0, alpha 1), or the floats' bits.
pub(crate) fn load_texel(format: u64, p: &[u8]) -> [u32; 4] {
    let Some((n, size, signed)) = integer_channels(format) else {
        return load(format, p).map(f32::to_bits);
    };
    let mut out = [0, 0, 0, 1];
    for (k, v) in out.iter_mut().enumerate().take(n) {
        let b = &p[k * size..k * size + size];
        *v = match (size, signed) {
            (1, false) => b[0] as u32,
            (1, true) => b[0] as i8 as i32 as u32,
            (2, false) => u16::from_le_bytes([b[0], b[1]]) as u32,
            (2, true) => i16::from_le_bytes([b[0], b[1]]) as i32 as u32,
            _ => u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        };
    }
    out
}

/// Writes one pixel from a shader's `write`, as [`load_texel`] reads it.
/// Integers are clamped to the format's range, as Metal does.
pub(crate) fn store_texel(format: u64, texel: [u32; 4], p: &mut [u8]) {
    let Some((n, size, signed)) = integer_channels(format) else {
        return store(format, texel.map(f32::from_bits), p);
    };
    for (k, &v) in texel.iter().enumerate().take(n) {
        let b = &mut p[k * size..k * size + size];
        match (size, signed) {
            (1, false) => b[0] = v.min(255) as u8,
            (1, true) => b[0] = (v as i32).clamp(-128, 127) as i8 as u8,
            (2, false) => b.copy_from_slice(&(v.min(65535) as u16).to_le_bytes()),
            (2, true) => b.copy_from_slice(&((v as i32).clamp(-32768, 32767) as i16).to_le_bytes()),
            _ => b.copy_from_slice(&v.to_le_bytes()),
        }
    }
}

/// An `MTLRegion` (2D part).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Region {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

/// Reads an `MTLRegion` passed by pointer.
pub(crate) fn region(ptr: u64) -> Region {
    // SAFETY: an MTLRegion is six NSUIntegers.
    unsafe {
        Region {
            x: mem::read::<u64>(ptr) as usize,
            y: mem::read::<u64>(ptr + 8) as usize,
            w: mem::read::<u64>(ptr + 24) as usize,
            h: mem::read::<u64>(ptr + 32) as usize,
        }
    }
}

/// Reads an `MTLOrigin` or `MTLSize` passed by pointer: its x and y.
pub(crate) fn pair(ptr: u64) -> (usize, usize) {
    // SAFETY: both are three NSUIntegers.
    unsafe {
        (
            mem::read::<u64>(ptr) as usize,
            mem::read::<u64>(ptr + 8) as usize,
        )
    }
}

impl Texture {
    pub fn new(width: u32, height: u32, format: u64) -> Texture {
        let bpr = width as usize * bytes_per_pixel(format);
        Texture {
            width,
            height,
            format,
            texture_type: 2,
            mip_levels: 1,
            sample_count: 1,
            usage: 1,
            iosurface: 0,
            bytes_per_row: bpr,
            backing: Backing::new(bpr * height as usize),
        }
    }

    pub fn bpp(&self) -> usize {
        bytes_per_pixel(self.format)
    }

    /// Notes that the pixels changed on the CPU; returns the new version.
    pub fn changed(&self) -> u64 {
        self.backing.changed()
    }

    /// The bytes of row `y`.
    ///
    /// # Safety
    /// Rows may be written by another thread meanwhile; Metal leaves such
    /// races to the app too.
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn row(&self, y: usize) -> &mut [u8] {
        let start = self.backing.ptr as usize + y * self.bytes_per_row;
        std::slice::from_raw_parts_mut(start as *mut u8, self.width as usize * self.bpp())
    }

    pub fn read(&self, x: usize, y: usize) -> [f32; 4] {
        let bpp = self.bpp();
        // SAFETY: x and y are in bounds (callers clamp).
        let row = unsafe { self.row(y) };
        load(self.format, &row[x * bpp..x * bpp + bpp])
    }

    pub fn write(&self, x: usize, y: usize, c: [f32; 4]) {
        let bpp = self.bpp();
        // SAFETY: as in `read`.
        let row = unsafe { self.row(y) };
        store(self.format, c, &mut row[x * bpp..x * bpp + bpp]);
    }

    /// The texel at `x`, `y` as a shader's `read` sees it.
    pub fn read_texel(&self, x: usize, y: usize) -> [u32; 4] {
        let bpp = self.bpp();
        // SAFETY: as in `read`.
        let row = unsafe { self.row(y) };
        load_texel(self.format, &row[x * bpp..x * bpp + bpp])
    }

    /// Writes the texel at `x`, `y` from a shader's `write`.
    pub fn write_texel(&self, x: usize, y: usize, texel: [u32; 4]) {
        let bpp = self.bpp();
        // SAFETY: as in `read`.
        let row = unsafe { self.row(y) };
        store_texel(self.format, texel, &mut row[x * bpp..x * bpp + bpp]);
    }

    pub fn has_depth(&self) -> bool {
        matches!(
            self.format,
            DEPTH32_FLOAT | DEPTH24_STENCIL8 | DEPTH32_FLOAT_STENCIL8
        )
    }

    pub fn has_stencil(&self) -> bool {
        matches!(
            self.format,
            STENCIL8 | DEPTH24_STENCIL8 | DEPTH32_FLOAT_STENCIL8
        )
    }

    /// Where a pixel's depth (f32) is.
    pub fn depth_ptr(&self, x: usize, y: usize) -> *mut f32 {
        (self.backing.ptr as usize + y * self.bytes_per_row + x * self.bpp()) as *mut f32
    }

    /// Where a pixel's stencil value (u8) is.
    pub fn stencil_ptr(&self, x: usize, y: usize) -> *mut u8 {
        let off = if self.format == STENCIL8 { 0 } else { 4 };
        (self.backing.ptr as usize + y * self.bytes_per_row + x * self.bpp() + off) as *mut u8
    }

    /// Copies bytes into `r` (`replaceRegion:...`).
    pub fn replace(&self, r: Region, src: u64, src_bpr: usize) {
        self.changed();
        let bpp = self.bpp();
        for row in 0..r.h {
            let y = r.y + row;
            if y >= self.height as usize {
                break;
            }
            let w = r.w.min((self.width as usize).saturating_sub(r.x));
            // SAFETY: the source has `r.h` rows of `src_bpr` bytes.
            unsafe {
                let dst = self.row(y);
                let s = std::slice::from_raw_parts(
                    (src as usize + row * src_bpr) as *const u8,
                    w * bpp,
                );
                dst[r.x * bpp..(r.x + w) * bpp].copy_from_slice(s);
            }
        }
    }

    /// Copies `r` out to bytes (`getBytes:...`).
    pub fn read_into(&self, r: Region, dst: u64, dst_bpr: usize) {
        let bpp = self.bpp();
        for row in 0..r.h {
            let y = r.y + row;
            if y >= self.height as usize {
                break;
            }
            let w = r.w.min((self.width as usize).saturating_sub(r.x));
            // SAFETY: the destination has `r.h` rows of `dst_bpr` bytes.
            unsafe {
                let src = self.row(y);
                let d = std::slice::from_raw_parts_mut(
                    (dst as usize + row * dst_bpr) as *mut u8,
                    w * bpp,
                );
                d.copy_from_slice(&src[r.x * bpp..(r.x + w) * bpp]);
            }
        }
    }

    /// The same pixels seen in another format of the same size.
    pub fn view(&self, format: u64) -> Texture {
        Texture {
            format,
            backing: self.backing.clone(),
            ..*self
        }
    }

    /// Copies a rectangle of pixels from `src`, converting formats.
    #[allow(clippy::too_many_arguments)]
    pub fn copy_from(
        &self,
        src: &Texture,
        sx: usize,
        sy: usize,
        w: usize,
        h: usize,
        dx: usize,
        dy: usize,
    ) {
        let w = w
            .min((src.width as usize).saturating_sub(sx))
            .min((self.width as usize).saturating_sub(dx));
        let h = h
            .min((src.height as usize).saturating_sub(sy))
            .min((self.height as usize).saturating_sub(dy));
        let same = src.format == self.format;
        let bpp = self.bpp();
        self.changed();
        for row in 0..h {
            if same {
                // SAFETY: both rows are in bounds; the textures may alias,
                // so copy through a temporary.
                unsafe {
                    let s = src.row(sy + row)[sx * bpp..(sx + w) * bpp].to_vec();
                    self.row(dy + row)[dx * bpp..(dx + w) * bpp].copy_from_slice(&s);
                }
            } else {
                for col in 0..w {
                    let c = src.read(sx + col, sy + row);
                    self.write(dx + col, dy + row, c);
                }
            }
        }
    }
}

// `Texture` holds a raw backing shared deliberately; `..*self` needs Copy
// fields, so spell out the struct update for the Arc.
impl Clone for Texture {
    fn clone(&self) -> Self {
        Texture {
            backing: self.backing.clone(),
            ..*self
        }
    }
}

/// A texture for an `MTLTextureDescriptor`, over an IOSurface's memory if
/// one is given.
pub(crate) fn from_descriptor(desc: Id, iosurface: Option<Id>) -> Texture {
    let format = props::get(desc, "pixelFormat");
    let width = props::get(desc, "width").max(1) as u32;
    let height = props::get(desc, "height").max(1) as u32;
    let mut t = match iosurface.and_then(super::surface::backing_of) {
        Some((backing, bpr)) => Texture {
            width,
            height,
            format,
            texture_type: 2,
            mip_levels: 1,
            sample_count: 1,
            usage: 1,
            iosurface: iosurface.unwrap_or(0),
            bytes_per_row: bpr,
            backing,
        },
        None => Texture::new(width, height, format),
    };
    t.texture_type = props::get(desc, "textureType");
    t.mip_levels = props::get(desc, "mipmapLevelCount").max(1);
    t.sample_count = props::get(desc, "sampleCount").max(1);
    t.usage = props::get(desc, "usage");
    super::trace!(
        "texture {width}x{height} format {format} samples {} {}",
        t.sample_count,
        if t.iosurface != 0 { "(iosurface)" } else { "" }
    );
    t
}

/// How a host GPU sees a pixel format.
pub(crate) fn host_format(format: u64) -> crate::host::gpu::Format {
    use crate::host::gpu::Format as F;
    match format {
        A8_UNORM => F::A8Unorm,
        R8_UNORM => F::R8Unorm,
        RG8_UNORM => F::Rg8Unorm,
        RGBA8_UNORM => F::Rgba8Unorm,
        RGBA8_UNORM_SRGB => F::Rgba8UnormSrgb,
        BGRA8_UNORM => F::Bgra8Unorm,
        BGRA8_UNORM_SRGB => F::Bgra8UnormSrgb,
        R16_FLOAT => F::R16Float,
        RG16_FLOAT => F::Rg16Float,
        RGBA16_FLOAT => F::Rgba16Float,
        R32_FLOAT => F::R32Float,
        RGBA32_FLOAT => F::Rgba32Float,
        R32_UINT => F::R32Uint,
        R32_SINT => F::R32Sint,
        RGBA8_UINT => F::Rgba8Uint,
        RGBA8_SINT => F::Rgba8Sint,
        RGBA16_UINT => F::Rgba16Uint,
        RGBA16_SINT => F::Rgba16Sint,
        RGBA32_UINT => F::Rgba32Uint,
        RGBA32_SINT => F::Rgba32Sint,
        BGRA10_XR => F::Bgra10Xr,
        BGRA10_XR_SRGB => F::Bgra10XrSrgb,
        DEPTH32_FLOAT => F::Depth32Float,
        DEPTH32_FLOAT_STENCIL8 | DEPTH24_STENCIL8 => F::Depth32FloatStencil8,
        STENCIL8 => F::Stencil8,
        other => F::Other(other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_backing_never_shares_a_version_with_a_freed_one() {
        // Free a backing, then make ones of the same size until one gets
        // its memory back, as the next texture often does.
        let old = Backing::new(16 * 12 * 4);
        let (ptr, version) = (old.ptr, old.version());
        drop(old);
        let reused: Vec<_> = (0..64).map(|_| Backing::new(16 * 12 * 4)).collect();
        for b in &reused {
            assert_ne!(
                b.version(),
                version,
                "a new backing reused version {version}"
            );
        }
        if let Some(b) = reused.iter().find(|b| b.ptr == ptr) {
            assert!(b.version() > version);
        }
    }

    #[test]
    fn versions_go_up_when_the_pixels_change() {
        let b = Backing::new(64);
        let v = b.version();
        let w = b.changed();
        assert!(w > v);
        assert_eq!(b.version(), w);
    }
}
