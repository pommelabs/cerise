//! Where Metal's pictures go: IOSurfaces, `CAMetalLayer` and its
//! drawables, and Core Video's Metal texture cache.
//!
//! An IOSurface is a block of pixel memory that a texture can draw into
//! and a layer can show as its `contents`. Each time a command buffer
//! draws into one, its seed goes up, so the screen copy made from it
//! ([`contents_bitmap`]) is made again only when it changed.

use std::sync::{Arc, Mutex};

use cerise_abi::{HostFn, Machine, Result};

use super::texture::{self, Backing, Texture};
use super::{new_object, ret, texture_of, with_obj, Obj};
use crate::foundation::{self, props};
use crate::graphics::Bitmap;
use crate::objc::{self, Class, Id};

#[derive(Default)]
struct Surface {
    width: u32,
    height: u32,
    bytes_per_row: usize,
    /// The `kIOSurfacePixelFormat` four-character code.
    pixel_format: u32,
    backing: Option<Arc<Backing>>,
    seed: u64,
    /// The last screen copy and the seed it was made at.
    bitmap: Option<(u64, Arc<Bitmap>)>,
}

impl objc::Payload for Surface {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

crate::process_local! {
    static SURFACE_CLASS: crate::process::Cell<Class> = const { crate::process::Cell::new(0) };
    /// Serialises access to surfaces' payloads across threads.
    static LOCK: Mutex<()> = Mutex::new(());
}

fn is_surface(obj: Id) -> bool {
    obj != 0 && objc::isa(obj) == SURFACE_CLASS.with(|c| c.get())
}

fn with_surface<R>(obj: Id, f: impl FnOnce(&mut Surface) -> R) -> Option<R> {
    if !is_surface(obj) {
        return None;
    }
    LOCK.with(|l| {
        let _g = l.lock().unwrap();
        objc::try_payload(obj, f)
    })
}

/// A surface's memory and row length, for a texture over it.
pub(crate) fn backing_of(obj: Id) -> Option<(Arc<Backing>, usize)> {
    with_surface(obj, |s| s.backing.clone().map(|b| (b, s.bytes_per_row))).flatten()
}

/// Notes that a surface's pixels changed.
pub(crate) fn touched(obj: Id) {
    with_surface(obj, |s| s.seed += 1);
}

/// Notes that the app may have written a surface's pixels itself, between
/// locking and unlocking it.
fn unlocked(obj: Id) {
    with_surface(obj, |s| {
        s.seed += 1;
        if let Some(b) = &s.backing {
            b.changed();
        }
    });
}

/// The pixels a layer whose `contents` is `obj` shows, if `obj` is an
/// IOSurface.
pub(crate) fn contents_bitmap(obj: Id) -> Option<Arc<Bitmap>> {
    let (seed, cached, backing, w, h, bpr, format) = with_surface(obj, |s| {
        (
            s.seed,
            s.bitmap.clone(),
            s.backing.clone(),
            s.width,
            s.height,
            s.bytes_per_row,
            s.pixel_format,
        )
    })?;
    if let Some((at, b)) = cached {
        if at == seed {
            return Some(b);
        }
    }
    let backing = backing?;
    let mut rgba = vec![0u8; w as usize * h as usize * 4];
    // 'BGRA' is the usual layout; 'RGBA', 'w40a' (40ARGBLEWideGamut, which
    // BGRA10_XR textures use and Flutter picks on wide-gamut screens) and
    // 'RGhA' (half floats) are rarer.
    let (texture_format, bpp) = match &format.to_be_bytes() {
        b"RGBA" => (super::texture::RGBA8_UNORM, 4),
        b"w40a" => (super::texture::BGRA10_XR, 8),
        b"RGhA" => (super::texture::RGBA16_FLOAT, 8),
        _ => (super::texture::BGRA8_UNORM, 4),
    };
    for y in 0..h as usize {
        // SAFETY: the surface's memory has `h` rows of `bpr` bytes.
        let row = unsafe {
            std::slice::from_raw_parts(
                (backing.ptr as usize + y * bpr) as *const u8,
                w as usize * bpp,
            )
        };
        let out = &mut rgba[y * w as usize * 4..(y + 1) * w as usize * 4];
        for (o, p) in out
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(row.chunks_exact(bpp))
        {
            match bpp {
                4 if texture_format == super::texture::BGRA8_UNORM => {
                    o.copy_from_slice(&[p[2], p[1], p[0], p[3]])
                }
                4 => o.copy_from_slice(p),
                _ => {
                    let c = super::texture::load(texture_format, p);
                    for i in 0..4 {
                        o[i] = (c[i].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    }
                }
            }
        }
    }
    let bitmap = Arc::new(Bitmap {
        width: w,
        height: h,
        rgba,
    });
    with_surface(obj, |s| s.bitmap = Some((seed, bitmap.clone())));
    Some(bitmap)
}

/// The number for `key` in an options dictionary.
fn option(entries: &[(Id, Id)], key: &str) -> Option<u64> {
    let short = key.strip_prefix('k').unwrap_or(key);
    entries.iter().find_map(|&(k, v)| {
        let name = foundation::string_value(k)?;
        if name == key || name == short {
            foundation::value::number_value(v).map(|n| n.as_u64())
        } else {
            None
        }
    })
}

pub(crate) fn new_surface(
    width: u32,
    height: u32,
    bpr: usize,
    pixel_format: u32,
    alloc: usize,
) -> Id {
    let obj = objc::create_instance(SURFACE_CLASS.with(|c| c.get()));
    let len = alloc.max(bpr * height as usize);
    objc::payload(obj, |s: &mut Surface| {
        *s = Surface {
            width,
            height,
            bytes_per_row: bpr,
            pixel_format,
            backing: Some(Backing::new(len)),
            seed: 0,
            bitmap: None,
        }
    });
    obj
}

fn io_surface_create(m: &mut dyn Machine) -> Result<()> {
    let entries = foundation::collections::entries(m.x(0));
    let width = option(&entries, "kIOSurfaceWidth").unwrap_or(0) as u32;
    let height = option(&entries, "kIOSurfaceHeight").unwrap_or(0) as u32;
    let bpe = option(&entries, "kIOSurfaceBytesPerElement").unwrap_or(4) as usize;
    let bpr = option(&entries, "kIOSurfaceBytesPerRow").unwrap_or(0) as usize;
    let bpr = bpr.max(width as usize * bpe);
    let alloc = option(&entries, "kIOSurfaceAllocSize").unwrap_or(0) as usize;
    let format = option(&entries, "kIOSurfacePixelFormat").unwrap_or(0) as u32;
    if width == 0 || height == 0 {
        return ret(m, 0);
    }
    super::trace!(
        "IOSurface {width}x{height} bpr {bpr} format {:?}",
        String::from_utf8_lossy(&format.to_be_bytes())
    );
    ret(m, new_surface(width, height, bpr, format, alloc))
}

fn surface_field(m: &mut dyn Machine, f: fn(&Surface) -> u64) -> Result<()> {
    let v = with_surface(m.x(0), |s| f(s)).unwrap_or(0);
    ret(m, v)
}

// ---- CAMetalLayer ------------------------------------------------------------------

fn drawable_size(layer: Id) -> (f64, f64) {
    if props::get(layer, "_drawableSizeSet") != 0 {
        return (
            props::get_f64(layer, "_drawableW"),
            props::get_f64(layer, "_drawableH"),
        );
    }
    (0.0, 0.0)
}

fn next_drawable(m: &mut dyn Machine) -> Result<()> {
    let layer = m.x(0);
    let (mut w, mut h) = drawable_size(layer);
    if w <= 0.0 || h <= 0.0 {
        let scale = objc::send_f(m, layer, "contentsScale", &[], &[])?;
        let _ = scale;
        w = 1.0;
        h = 1.0;
    }
    let format = props::get(layer, "pixelFormat");
    let bpp = texture::bytes_per_pixel(format);
    let fourcc = if format == texture::RGBA8_UNORM {
        u32::from_be_bytes(*b"RGBA")
    } else {
        u32::from_be_bytes(*b"BGRA")
    };
    let surface = new_surface(w as u32, h as u32, w as usize * bpp, fourcc, 0);
    let (backing, bpr) = backing_of(surface).unwrap();
    let mut t = Texture::new(1, 1, format);
    t.width = w as u32;
    t.height = h as u32;
    t.bytes_per_row = bpr;
    t.backing = backing;
    t.iosurface = surface;
    t.usage = 4;
    let tex = new_object(Obj::Texture(Arc::new(t)));
    // The texture keeps the surface alive through the layer's contents
    // once presented; until then the drawable owns both.
    props::set_object(m, tex, "_surface", surface)?;
    objc::release(m, surface)?;
    let drawable = new_object(Obj::Drawable {
        layer,
        texture: tex,
    });
    ret(m, objc::autorelease(drawable))
}

fn drawable_parts(d: Id) -> (Id, Id) {
    with_obj(d, |o| match o {
        Obj::Drawable { layer, texture } => (*layer, *texture),
        _ => (0, 0),
    })
    .unwrap_or((0, 0))
}

/// Shows a drawable's texture on its layer.
fn present(m: &mut dyn Machine, drawable: Id) -> Result<()> {
    let (layer, tex) = drawable_parts(drawable);
    let surface = texture_of(tex).map_or(0, |t| t.iosurface);
    if layer != 0 && surface != 0 {
        objc::send(m, layer, "setContents:", &[surface])?;
    }
    Ok(())
}

pub(crate) fn drawable_methods() -> Vec<(&'static str, HostFn)> {
    vec![
        ("texture", |m| {
            let v = drawable_parts(m.x(0)).1;
            ret(m, v)
        }),
        ("layer", |m| {
            let v = drawable_parts(m.x(0)).0;
            ret(m, v)
        }),
        ("present", |m| {
            let d = m.x(0);
            present(m, d)
        }),
        ("presentAtTime:", |m| {
            let d = m.x(0);
            present(m, d)
        }),
        ("presentAfterMinimumDuration:", |m| {
            let d = m.x(0);
            present(m, d)
        }),
        ("addPresentedHandler:", |_| Ok(())),
        ("drawableID", |m| {
            let v = m.x(0);
            ret(m, v)
        }),
        ("presentedTime", |m| {
            m.set_d(0, 0.0);
            Ok(())
        }),
    ]
}

/// Presents `drawable` (from `presentDrawable:` once its command buffer
/// ran).
pub(crate) fn present_drawable(m: &mut dyn Machine, drawable: Id) -> Result<()> {
    if with_obj(drawable, |o| matches!(o, Obj::Drawable { .. })).unwrap_or(false) {
        return present(m, drawable);
    }
    objc::send(m, drawable, "present", &[]).map(|_| ())
}

// ---- Core Video texture cache ---------------------------------------------------------

const KCV_RETURN_ERROR: u64 = (-6660i64) as u64;

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_IOSurfaceCreate", io_surface_create),
        ("_IOSurfaceAlignProperty", |m| {
            // Rows and allocations are rounded up to 16 bytes.
            let v = m.x(1);
            ret(m, (v + 15) & !15)
        }),
        ("_IOSurfaceSetValue", |_| Ok(())),
        ("_IOSurfaceCopyValue", |m| ret(m, 0)),
        ("_IOSurfaceGetWidth", |m| {
            surface_field(m, |s| s.width as u64)
        }),
        ("_IOSurfaceGetHeight", |m| {
            surface_field(m, |s| s.height as u64)
        }),
        ("_IOSurfaceGetBytesPerRow", |m| {
            surface_field(m, |s| s.bytes_per_row as u64)
        }),
        ("_IOSurfaceGetPixelFormat", |m| {
            surface_field(m, |s| s.pixel_format as u64)
        }),
        ("_IOSurfaceGetBaseAddress", |m| {
            surface_field(m, |s| s.backing.as_ref().map_or(0, |b| b.ptr))
        }),
        ("_IOSurfaceGetSeed", |m| surface_field(m, |s| s.seed)),
        ("_IOSurfaceLock", |m| ret(m, 0)),
        ("_IOSurfaceUnlock", |m| {
            unlocked(m.x(0));
            ret(m, 0)
        }),
        ("_IOSurfaceIsInUse", |m| ret(m, 0)),
        ("_IOSurfaceIncrementUseCount", |_| Ok(())),
        ("_IOSurfaceDecrementUseCount", |_| Ok(())),
        ("_CVMetalTextureCacheCreate", |m| {
            let out = m.x(4);
            let cache = new_object(Obj::TextureCache);
            if out != 0 {
                // SAFETY: the app passes a pointer to a cache reference.
                unsafe { crate::mem::write(out, cache) };
            }
            ret(m, 0)
        }),
        ("_CVMetalTextureCacheCreateTextureFromImage", |m| {
            // No camera or video frames to wrap yet.
            ret(m, KCV_RETURN_ERROR)
        }),
        ("_CVMetalTextureCacheFlush", |_| Ok(())),
        // No CVMetalTextures are made yet (see above).
        ("_CVMetalTextureGetTexture", |m| ret(m, 0)),
        ("_CVBufferRelease", |m| {
            let b = m.x(0);
            objc::release(m, b)
        }),
        ("_CVPixelBufferRelease", |m| {
            let b = m.x(0);
            objc::release(m, b)
        }),
        ("_CVPixelBufferGetWidth", |m| ret(m, 0)),
        ("_CVPixelBufferGetHeight", |m| ret(m, 0)),
        ("_CVPixelBufferGetPixelFormatType", |m| ret(m, 0)),
    ]
}

pub(crate) fn setup() {
    use objc::add_method as im;
    let nsobject = foundation::nsobject();
    let surface = objc::define_class("IOSurface", Some(nsobject), true);
    SURFACE_CLASS.with(|c| c.set(surface));
    for (sel, f) in [
        (
            "width",
            (|m| surface_field(m, |s| s.width as u64)) as HostFn,
        ),
        ("height", |m| surface_field(m, |s| s.height as u64)),
        ("bytesPerRow", |m| {
            surface_field(m, |s| s.bytes_per_row as u64)
        }),
        ("pixelFormat", |m| {
            surface_field(m, |s| s.pixel_format as u64)
        }),
        ("baseAddress", |m| {
            surface_field(m, |s| s.backing.as_ref().map_or(0, |b| b.ptr))
        }),
        ("seed", |m| surface_field(m, |s| s.seed)),
        ("isInUse", |m| ret(m, 0)),
        ("lockWithOptions:seed:", |m| ret(m, 0)),
        ("unlockWithOptions:seed:", |m| {
            unlocked(m.x(0));
            ret(m, 0)
        }),
        ("incrementUseCount", |_| Ok(())),
        ("decrementUseCount", |_| Ok(())),
    ] {
        im(surface, sel, f);
    }

    let Some(ca_layer) = objc::class_named("CALayer") else {
        return;
    };
    let layer = objc::define_class("CAMetalLayer", Some(ca_layer), true);
    props::objects(
        layer,
        &["device", "preferredDevice", "colorspace", "EDRMetadata"],
    );
    props::scalars(
        layer,
        &[
            ("pixelFormat", texture::BGRA8_UNORM),
            ("framebufferOnly", 1),
            ("presentsWithTransaction", 0),
            ("maximumDrawableCount", 3),
            ("allowsNextDrawableTimeout", 1),
            ("displaySyncEnabled", 1),
            ("wantsExtendedDynamicRangeContent", 0),
            ("developerHUDProperties", 0),
        ],
    );
    im(layer, "nextDrawable", next_drawable);
    im(layer, "drawableSize", |m| {
        let (w, h) = drawable_size(m.x(0));
        m.set_d(0, w);
        m.set_d(1, h);
        Ok(())
    });
    im(layer, "setDrawableSize:", |m| {
        let obj = m.x(0);
        props::set_raw(obj, "_drawableW", m.d(0).to_bits());
        props::set_raw(obj, "_drawableH", m.d(1).to_bits());
        props::set_raw(obj, "_drawableSizeSet", 1);
        Ok(())
    });
}
