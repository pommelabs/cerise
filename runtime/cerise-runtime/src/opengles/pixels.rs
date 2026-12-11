//! Textures, and pixels going in and out.
//!
//! Colour textures are stored as RGBA8, whatever format the app gave:
//! each upload is widened to it. Rows stay in the order the app gave
//! them, which is GL's bottom-up order.

use std::sync::Arc;

use cerise_abi::{HostFn, Machine, Result};

use super::enums::*;
use super::{float, int, ret, stack, uint, with_gl, write_slice, Objects, State, Tex};
use crate::metal::texture::{self as mtex, Texture};
use crate::metal::Sampler;

/// Bytes per pixel of app data in `format` and `ty`, or `None` when the
/// pair isn't one GL ES takes.
fn pixel_size(format: u32, ty: u32) -> Option<usize> {
    let comps = match format {
        GL_ALPHA | GL_LUMINANCE | GL_DEPTH_COMPONENT | GL_RED_EXT => 1,
        GL_LUMINANCE_ALPHA | GL_RG_EXT | GL_DEPTH_STENCIL_OES => 2,
        GL_RGB => 3,
        GL_RGBA | GL_BGRA_EXT => 4,
        _ => return None,
    };
    Some(match ty {
        GL_UNSIGNED_BYTE => comps,
        GL_UNSIGNED_SHORT_5_6_5 | GL_UNSIGNED_SHORT_4_4_4_4 | GL_UNSIGNED_SHORT_5_5_5_1 => 2,
        GL_UNSIGNED_SHORT => 2 * comps,
        GL_UNSIGNED_INT | GL_UNSIGNED_INT_24_8_OES => 4,
        GL_FLOAT => 4 * comps,
        GL_HALF_FLOAT_OES | GL_HALF_FLOAT => 2 * comps,
        _ => return None,
    })
}

/// Bytes from one row to the next with `alignment`.
fn row_stride(width: usize, size: usize, alignment: i32) -> usize {
    let a = alignment.max(1) as usize;
    (width * size).div_ceil(a) * a
}

/// One pixel of app data as RGBA (0..1).
fn unpack(format: u32, ty: u32, p: &[u8]) -> [f32; 4] {
    let comps: Vec<f32> = match ty {
        GL_UNSIGNED_BYTE => p.iter().map(|&b| b as f32 / 255.0).collect(),
        GL_UNSIGNED_SHORT_5_6_5 => {
            let v = u16::from_le_bytes([p[0], p[1]]);
            return [
                (v >> 11) as f32 / 31.0,
                ((v >> 5) & 63) as f32 / 63.0,
                (v & 31) as f32 / 31.0,
                1.0,
            ];
        }
        GL_UNSIGNED_SHORT_4_4_4_4 => {
            let v = u16::from_le_bytes([p[0], p[1]]);
            return [
                (v >> 12) as f32 / 15.0,
                ((v >> 8) & 15) as f32 / 15.0,
                ((v >> 4) & 15) as f32 / 15.0,
                (v & 15) as f32 / 15.0,
            ];
        }
        GL_UNSIGNED_SHORT_5_5_5_1 => {
            let v = u16::from_le_bytes([p[0], p[1]]);
            return [
                (v >> 11) as f32 / 31.0,
                ((v >> 6) & 31) as f32 / 31.0,
                ((v >> 1) & 31) as f32 / 31.0,
                (v & 1) as f32,
            ];
        }
        GL_UNSIGNED_SHORT => p
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| u16::from_le_bytes(c) as f32 / 65535.0)
            .collect(),
        GL_UNSIGNED_INT => p
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&c| u32::from_le_bytes(c) as f32 / u32::MAX as f32)
            .collect(),
        GL_UNSIGNED_INT_24_8_OES => {
            let v = u32::from_le_bytes(p[..4].try_into().unwrap());
            vec![(v >> 8) as f32 / 16_777_215.0]
        }
        GL_FLOAT => p
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&c| f32::from_le_bytes(c))
            .collect(),
        GL_HALF_FLOAT_OES | GL_HALF_FLOAT => p
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| mtex::half_to_f32(u16::from_le_bytes(c)))
            .collect(),
        _ => vec![0.0; 4],
    };
    let c = |i: usize| comps.get(i).copied().unwrap_or(0.0);
    match format {
        GL_ALPHA => [0.0, 0.0, 0.0, c(0)],
        GL_LUMINANCE => [c(0), c(0), c(0), 1.0],
        GL_LUMINANCE_ALPHA => [c(0), c(0), c(0), c(1)],
        GL_RED_EXT | GL_DEPTH_COMPONENT | GL_DEPTH_STENCIL_OES => [c(0), 0.0, 0.0, 1.0],
        GL_RG_EXT => [c(0), c(1), 0.0, 1.0],
        GL_RGB => [c(0), c(1), c(2), 1.0],
        GL_BGRA_EXT => [c(2), c(1), c(0), c(3)],
        _ => [c(0), c(1), c(2), c(3)],
    }
}

fn is_depth(format: u32) -> bool {
    matches!(format, GL_DEPTH_COMPONENT | GL_DEPTH_STENCIL_OES)
}

/// Converts `w` x `h` pixels of app data at `src` into texture rows.
fn convert_into(
    t: &Texture,
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
    format: u32,
    ty: u32,
    src: u64,
    alignment: i32,
) {
    let Some(size) = pixel_size(format, ty) else {
        return;
    };
    if src == 0 {
        return;
    }
    let stride = row_stride(w, size, alignment);
    let fast = format == GL_RGBA && ty == GL_UNSIGNED_BYTE && t.format == mtex::RGBA8_UNORM;
    for y in 0..h {
        if y0 + y >= t.height as usize {
            break;
        }
        let w = w.min((t.width as usize).saturating_sub(x0));
        // SAFETY: the app passed `h` rows of `stride` bytes.
        let row = unsafe {
            std::slice::from_raw_parts((src as usize + y * stride) as *const u8, w * size)
        };
        // SAFETY: a row of the texture.
        let dst = unsafe { t.row(y0 + y) };
        if fast {
            dst[x0 * 4..(x0 + w) * 4].copy_from_slice(row);
            continue;
        }
        for x in 0..w {
            let c = unpack(format, ty, &row[x * size..x * size + size]);
            if t.has_depth() {
                // SAFETY: inside the texture.
                unsafe { *t.depth_ptr(x0 + x, y0 + y) = c[0] };
            } else {
                t.write(x0 + x, y0 + y, c);
            }
        }
    }
    t.changed();
}

pub(crate) fn new_texture(w: u32, h: u32, format: u64) -> Texture {
    let mut t = Texture::new(w.max(1), h.max(1), format);
    t.usage = 1 | 4;
    t
}

fn tex_target_ok(target: u32) -> bool {
    target == GL_TEXTURE_2D
        || (GL_TEXTURE_CUBE_MAP_POSITIVE_X..=GL_TEXTURE_CUBE_MAP_NEGATIVE_Z).contains(&target)
}

/// The texture object bound to `target` on the active unit, made on
/// first use.
fn bound<'a>(st: &mut State, o: &'a mut Objects, target: u32) -> Option<&'a mut Tex> {
    let name = st.bound_texture(target);
    if name == 0 {
        // Texture 0 is a real object in GL; keep it per sharegroup.
        return Some(o.textures.entry(0).or_default());
    }
    o.textures.get_mut(&name)
}

/// Sets a level-0 image of the texture bound to `target`.
fn set_image(st: &mut State, o: &mut Objects, target: u32, image: Arc<Texture>, internal: u32) {
    let Some(t) = bound(st, o, target) else {
        return;
    };
    t.internal_format = internal;
    if target == GL_TEXTURE_2D {
        t.image = Some(image);
    } else {
        let face = (target - GL_TEXTURE_CUBE_MAP_POSITIVE_X) as usize;
        if t.faces.len() < 6 {
            t.faces.resize(6, None);
        }
        t.faces[face] = Some(image);
    }
}

fn image_of(st: &mut State, o: &mut Objects, target: u32) -> Option<Arc<Texture>> {
    let t = bound(st, o, target)?;
    if target == GL_TEXTURE_2D {
        t.image.clone()
    } else {
        t.faces
            .get((target - GL_TEXTURE_CUBE_MAP_POSITIVE_X) as usize)
            .cloned()
            .flatten()
    }
}

fn tex_image_2d(m: &mut dyn Machine) -> Result<()> {
    let (target, level, internal, w, h, _border, format, ty) = (
        uint(m, 0),
        int(m, 1),
        uint(m, 2),
        int(m, 3),
        int(m, 4),
        int(m, 5),
        uint(m, 6),
        uint(m, 7),
    );
    let pixels = stack(m, 0);
    with_gl((), |st, o| {
        if !tex_target_ok(target) {
            return st.set_error(GL_INVALID_ENUM);
        }
        if w < 0 || h < 0 || level < 0 {
            return st.set_error(GL_INVALID_VALUE);
        }
        if pixel_size(format, ty).is_none() {
            return st.set_error(GL_INVALID_ENUM);
        }
        // Only level 0 is kept: draws sample the base level.
        if level > 0 {
            return;
        }
        let fmt = if is_depth(format) {
            mtex::DEPTH32_FLOAT
        } else {
            mtex::RGBA8_UNORM
        };
        let t = new_texture(w as u32, h as u32, fmt);
        convert_into(
            &t,
            0,
            0,
            w as usize,
            h as usize,
            format,
            ty,
            pixels,
            st.unpack_alignment,
        );
        set_image(st, o, target, Arc::new(t), internal);
    });
    Ok(())
}

fn tex_sub_image_2d(m: &mut dyn Machine) -> Result<()> {
    let (target, level, x, y, w, h, format, ty) = (
        uint(m, 0),
        int(m, 1),
        int(m, 2),
        int(m, 3),
        int(m, 4),
        int(m, 5),
        uint(m, 6),
        uint(m, 7),
    );
    let pixels = stack(m, 0);
    with_gl((), |st, o| {
        if !tex_target_ok(target) {
            return st.set_error(GL_INVALID_ENUM);
        }
        if level > 0 {
            return;
        }
        let Some(t) = image_of(st, o, target) else {
            return st.set_error(GL_INVALID_OPERATION);
        };
        if x < 0 || y < 0 || w < 0 || h < 0 || (x + w) as u32 > t.width || (y + h) as u32 > t.height
        {
            return st.set_error(GL_INVALID_VALUE);
        }
        super::draw::flush_if_uses(st, o, &t);
        convert_into(
            &t,
            x as usize,
            y as usize,
            w as usize,
            h as usize,
            format,
            ty,
            pixels,
            st.unpack_alignment,
        );
    });
    Ok(())
}

fn compressed_tex_image_2d(m: &mut dyn Machine) -> Result<()> {
    let (target, level, internal, w, h, _border, size, data) = (
        uint(m, 0),
        int(m, 1),
        uint(m, 2),
        int(m, 3),
        int(m, 4),
        int(m, 5),
        int(m, 6),
        m.x(7),
    );
    with_gl((), |st, o| {
        if !tex_target_ok(target) {
            return st.set_error(GL_INVALID_ENUM);
        }
        if level > 0 {
            return;
        }
        let t = new_texture(w as u32, h as u32, mtex::RGBA8_UNORM);
        let bytes = super::read_slice::<u8>(data, size.max(0) as usize);
        if super::pvrtc::decode(internal, w as usize, h as usize, &bytes, &t).is_none() {
            return st.set_error(GL_INVALID_ENUM);
        }
        t.changed();
        set_image(st, o, target, Arc::new(t), internal);
    });
    Ok(())
}

/// The read framebuffer's colour image, after its draws have run.
fn read_source(st: &mut State, o: &mut Objects) -> Option<Arc<Texture>> {
    super::draw::flush(st, o);
    let fb = st.read_framebuffer;
    super::draw::targets(o, fb).and_then(|t| t.color)
}

fn copy_tex_image_2d(m: &mut dyn Machine) -> Result<()> {
    let (target, level, internal, x, y, w, h) = (
        uint(m, 0),
        int(m, 1),
        uint(m, 2),
        int(m, 3),
        int(m, 4),
        int(m, 5),
        int(m, 6),
    );
    with_gl((), |st, o| {
        if !tex_target_ok(target) {
            return st.set_error(GL_INVALID_ENUM);
        }
        if level > 0 || w < 0 || h < 0 {
            return;
        }
        let Some(src) = read_source(st, o) else {
            return st.set_error(GL_INVALID_FRAMEBUFFER_OPERATION);
        };
        let t = new_texture(w as u32, h as u32, mtex::RGBA8_UNORM);
        copy_rect(&src, x, y, &t, 0, 0, w, h);
        set_image(st, o, target, Arc::new(t), internal);
    });
    Ok(())
}

fn copy_tex_sub_image_2d(m: &mut dyn Machine) -> Result<()> {
    let (target, level, xo, yo, x, y, w, h) = (
        uint(m, 0),
        int(m, 1),
        int(m, 2),
        int(m, 3),
        int(m, 4),
        int(m, 5),
        int(m, 6),
        int(m, 7),
    );
    with_gl((), |st, o| {
        if level > 0 {
            return;
        }
        let Some(src) = read_source(st, o) else {
            return st.set_error(GL_INVALID_FRAMEBUFFER_OPERATION);
        };
        let Some(t) = image_of(st, o, target) else {
            return st.set_error(GL_INVALID_OPERATION);
        };
        copy_rect(&src, x, y, &t, xo, yo, w, h);
    });
    Ok(())
}

/// Copies a rectangle between images, clipping to both.
pub(crate) fn copy_rect(
    src: &Texture,
    sx: i32,
    sy: i32,
    dst: &Texture,
    dx: i32,
    dy: i32,
    w: i32,
    h: i32,
) {
    for j in 0..h {
        let (ys, yd) = (sy + j, dy + j);
        if ys < 0 || yd < 0 || ys >= src.height as i32 || yd >= dst.height as i32 {
            continue;
        }
        for i in 0..w {
            let (xs, xd) = (sx + i, dx + i);
            if xs < 0 || xd < 0 || xs >= src.width as i32 || xd >= dst.width as i32 {
                continue;
            }
            dst.write(xd as usize, yd as usize, src.read(xs as usize, ys as usize));
        }
    }
    dst.changed();
}

fn read_pixels(m: &mut dyn Machine) -> Result<()> {
    let (x, y, w, h, format, ty, out) = (
        int(m, 0),
        int(m, 1),
        int(m, 2),
        int(m, 3),
        uint(m, 4),
        uint(m, 5),
        m.x(6),
    );
    with_gl((), |st, o| {
        if w < 0 || h < 0 {
            return st.set_error(GL_INVALID_VALUE);
        }
        if !matches!((format, ty), (GL_RGBA | GL_BGRA_EXT, GL_UNSIGNED_BYTE)) {
            return st.set_error(GL_INVALID_OPERATION);
        }
        let Some(src) = read_source(st, o) else {
            return st.set_error(GL_INVALID_FRAMEBUFFER_OPERATION);
        };
        let stride = row_stride(w as usize, 4, st.pack_alignment);
        for j in 0..h {
            let sy = y + j;
            let mut row = vec![0u8; w as usize * 4];
            if sy >= 0 && sy < src.height as i32 {
                for i in 0..w {
                    let sx = x + i;
                    if sx < 0 || sx >= src.width as i32 {
                        continue;
                    }
                    let c = src.read(sx as usize, sy as usize);
                    let c = if format == GL_BGRA_EXT {
                        [c[2], c[1], c[0], c[3]]
                    } else {
                        c
                    };
                    for k in 0..4 {
                        row[i as usize * 4 + k] = (c[k].clamp(0.0, 1.0) * 255.0).round() as u8;
                    }
                }
            }
            write_slice(out + (j as usize * stride) as u64, &row);
        }
    });
    Ok(())
}

/// How draws sample a texture object.
pub(crate) fn sampler(t: &Tex) -> Sampler {
    let address = |w: u32| match w {
        GL_CLAMP_TO_EDGE => 0,
        GL_MIRRORED_REPEAT => 3,
        _ => 2,
    };
    Sampler {
        min_linear: matches!(
            t.min_filter,
            GL_LINEAR | GL_LINEAR_MIPMAP_NEAREST | GL_LINEAR_MIPMAP_LINEAR
        ),
        mag_linear: t.mag_filter == GL_LINEAR,
        address: [address(t.wrap_s), address(t.wrap_t)],
        normalized: true,
    }
}

fn tex_parameter(st: &mut State, o: &mut Objects, target: u32, pname: u32, v: f32) {
    if target != GL_TEXTURE_2D && target != GL_TEXTURE_CUBE_MAP {
        return st.set_error(GL_INVALID_ENUM);
    }
    let Some(t) = bound(st, o, target) else {
        return;
    };
    let e = v as u32;
    match pname {
        GL_TEXTURE_MIN_FILTER => t.min_filter = e,
        GL_TEXTURE_MAG_FILTER => t.mag_filter = e,
        GL_TEXTURE_WRAP_S => t.wrap_s = e,
        GL_TEXTURE_WRAP_T => t.wrap_t = e,
        GL_GENERATE_MIPMAP => t.generate_mipmap = v != 0.0,
        GL_TEXTURE_MAX_ANISOTROPY_EXT => t.max_anisotropy = v,
        GL_TEXTURE_MAX_LEVEL_APPLE
        | GL_TEXTURE_WRAP_R
        | GL_TEXTURE_MIN_LOD
        | GL_TEXTURE_MAX_LOD
        | GL_TEXTURE_BASE_LEVEL
        | GL_TEXTURE_COMPARE_MODE
        | GL_TEXTURE_COMPARE_FUNC => {}
        _ => st.set_error(GL_INVALID_ENUM),
    }
}

fn get_tex_parameter(st: &mut State, o: &mut Objects, target: u32, pname: u32) -> Option<f32> {
    let t = bound(st, o, target)?;
    Some(match pname {
        GL_TEXTURE_MIN_FILTER => t.min_filter as f32,
        GL_TEXTURE_MAG_FILTER => t.mag_filter as f32,
        GL_TEXTURE_WRAP_S => t.wrap_s as f32,
        GL_TEXTURE_WRAP_T => t.wrap_t as f32,
        GL_GENERATE_MIPMAP => t.generate_mipmap as u32 as f32,
        GL_TEXTURE_MAX_ANISOTROPY_EXT => t.max_anisotropy,
        _ => {
            st.set_error(GL_INVALID_ENUM);
            return None;
        }
    })
}

fn gen_textures(m: &mut dyn Machine) -> Result<()> {
    let (n, out) = (int(m, 0), m.x(1));
    let names: Vec<u32> = with_gl(Vec::new(), |_, o| {
        (0..n.max(0))
            .map(|_| {
                let name = o.name();
                o.textures.insert(name, Tex::default());
                name
            })
            .collect()
    });
    write_slice(out, &names);
    Ok(())
}

fn delete_textures(m: &mut dyn Machine) -> Result<()> {
    let (n, ptr) = (int(m, 0), m.x(1));
    let names: Vec<u32> = super::read_slice(ptr, n.max(0) as usize);
    with_gl((), |st, o| {
        for name in names {
            if name == 0 || o.textures.remove(&name).is_none() {
                continue;
            }
            for u in st.units.iter_mut() {
                if u.texture_2d == name {
                    u.texture_2d = 0;
                }
                if u.texture_cube == name {
                    u.texture_cube = 0;
                }
            }
        }
    });
    Ok(())
}

fn bind_texture(m: &mut dyn Machine) -> Result<()> {
    let (target, name) = (uint(m, 0), uint(m, 1));
    with_gl((), |st, o| {
        if target != GL_TEXTURE_2D && target != GL_TEXTURE_CUBE_MAP {
            return st.set_error(GL_INVALID_ENUM);
        }
        if name != 0 {
            let t = o.textures.entry(name).or_default();
            if t.target != 0 && t.target != target {
                return st.set_error(GL_INVALID_OPERATION);
            }
            t.target = target;
        }
        let u = &mut st.units[st.active_texture as usize];
        if target == GL_TEXTURE_2D {
            u.texture_2d = name;
        } else {
            u.texture_cube = name;
        }
    });
    Ok(())
}

fn active_texture(m: &mut dyn Machine) -> Result<()> {
    let unit = uint(m, 0);
    with_gl((), |st, _| {
        let i = unit.wrapping_sub(GL_TEXTURE0);
        if i >= 16 {
            return st.set_error(GL_INVALID_ENUM);
        }
        st.active_texture = i;
    });
    Ok(())
}

fn pixel_store(m: &mut dyn Machine) -> Result<()> {
    let (pname, v) = (uint(m, 0), int(m, 1));
    with_gl((), |st, _| {
        if !matches!(v, 1 | 2 | 4 | 8) {
            return st.set_error(GL_INVALID_VALUE);
        }
        match pname {
            GL_PACK_ALIGNMENT => st.pack_alignment = v,
            GL_UNPACK_ALIGNMENT => st.unpack_alignment = v,
            _ => st.set_error(GL_INVALID_ENUM),
        }
    });
    Ok(())
}

fn crop(target: u32, r: [f32; 4]) {
    with_gl((), |st, o| {
        if let Some(t) = bound(st, o, target) {
            t.crop = Some(r);
        }
    });
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_glGenTextures", gen_textures),
        ("_glDeleteTextures", delete_textures),
        ("_glBindTexture", bind_texture),
        ("_glIsTexture", |m| {
            let n = uint(m, 0);
            let v = with_gl(false, |_, o| {
                n != 0 && o.textures.get(&n).is_some_and(|t| t.target != 0)
            });
            ret(m, v as u64)
        }),
        ("_glActiveTexture", active_texture),
        ("_glTexImage2D", tex_image_2d),
        ("_glTexSubImage2D", tex_sub_image_2d),
        ("_glCompressedTexImage2D", compressed_tex_image_2d),
        ("_glCompressedTexSubImage2D", |_| Ok(())),
        ("_glCopyTexImage2D", copy_tex_image_2d),
        ("_glCopyTexSubImage2D", copy_tex_sub_image_2d),
        ("_glReadPixels", read_pixels),
        ("_glPixelStorei", pixel_store),
        // Draws sample the base level, so there is nothing to make.
        ("_glGenerateMipmap", |_| Ok(())),
        ("_glGenerateMipmapOES", |_| Ok(())),
        ("_glTexParameteri", |m| {
            let (t, p, v) = (uint(m, 0), uint(m, 1), int(m, 2));
            with_gl((), |st, o| tex_parameter(st, o, t, p, v as f32));
            Ok(())
        }),
        ("_glTexParameterx", |m| {
            let (t, p, v) = (uint(m, 0), uint(m, 1), int(m, 2));
            with_gl((), |st, o| tex_parameter(st, o, t, p, v as f32));
            Ok(())
        }),
        ("_glTexParameterf", |m| {
            let (t, p, v) = (uint(m, 0), uint(m, 1), float(m, 0));
            with_gl((), |st, o| tex_parameter(st, o, t, p, v));
            Ok(())
        }),
        ("_glTexParameteriv", |m| {
            let (t, p, ptr) = (uint(m, 0), uint(m, 1), m.x(2));
            if p == GL_TEXTURE_CROP_RECT_OES {
                let r: Vec<i32> = super::read_slice(ptr, 4);
                crop(t, [r[0] as f32, r[1] as f32, r[2] as f32, r[3] as f32]);
                return Ok(());
            }
            let v = super::read_slice::<i32>(ptr, 1)
                .first()
                .copied()
                .unwrap_or(0);
            with_gl((), |st, o| tex_parameter(st, o, t, p, v as f32));
            Ok(())
        }),
        ("_glTexParameterfv", |m| {
            let (t, p, ptr) = (uint(m, 0), uint(m, 1), m.x(2));
            if p == GL_TEXTURE_CROP_RECT_OES {
                let r: Vec<f32> = super::read_slice(ptr, 4);
                crop(t, [r[0], r[1], r[2], r[3]]);
                return Ok(());
            }
            let v = super::read_slice::<f32>(ptr, 1)
                .first()
                .copied()
                .unwrap_or(0.0);
            with_gl((), |st, o| tex_parameter(st, o, t, p, v));
            Ok(())
        }),
        ("_glGetTexParameteriv", |m| {
            let (t, p, out) = (uint(m, 0), uint(m, 1), m.x(2));
            if let Some(v) = with_gl(None, |st, o| get_tex_parameter(st, o, t, p)) {
                write_slice(out, &[v as i32]);
            }
            Ok(())
        }),
        ("_glGetTexParameterfv", |m| {
            let (t, p, out) = (uint(m, 0), uint(m, 1), m.x(2));
            if let Some(v) = with_gl(None, |st, o| get_tex_parameter(st, o, t, p)) {
                write_slice(out, &[v]);
            }
            Ok(())
        }),
    ]
}
