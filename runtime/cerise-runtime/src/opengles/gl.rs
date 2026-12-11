//! State: capabilities, blending, depth and stencil, buffers, vertex
//! arrays, framebuffers, renderbuffers, queries and strings.

use std::sync::Arc;

use cerise_abi::{HostFn, Machine, Result};

use super::enums::*;
use super::{
    fixed, float, int, read_slice, ret, uint, with_gl, write_slice, Attachment, AttribArray,
    Buffer, Objects, Renderbuffer, State, Vao, MAX_ATTRIBS,
};
use crate::metal::texture as mtex;

// ---- Capabilities -------------------------------------------------------------------

const CAPS: &[u32] = &[
    GL_BLEND,
    GL_CULL_FACE,
    GL_DEPTH_TEST,
    GL_DITHER,
    GL_POLYGON_OFFSET_FILL,
    GL_SAMPLE_ALPHA_TO_COVERAGE,
    GL_SAMPLE_COVERAGE,
    GL_SCISSOR_TEST,
    GL_STENCIL_TEST,
];

fn set_cap(st: &mut State, cap: u32, on: bool) {
    if super::es1::set_cap(st, cap, on) {
        return;
    }
    if CAPS.contains(&cap) || (st.api == 1 && super::es1::is_cap(cap)) {
        st.caps.insert(cap, on);
    } else {
        st.set_error(GL_INVALID_ENUM);
    }
}

// ---- Buffers -----------------------------------------------------------------------

fn buffer_binding(st: &mut State, o: &mut Objects, target: u32) -> Option<u32> {
    match target {
        GL_ARRAY_BUFFER => Some(st.array_buffer),
        GL_ELEMENT_ARRAY_BUFFER => Some(st.vao(o).element_buffer),
        _ => {
            st.set_error(GL_INVALID_ENUM);
            None
        }
    }
}

fn bound_buffer<'a>(st: &mut State, o: &'a mut Objects, target: u32) -> Option<&'a mut Buffer> {
    let name = buffer_binding(st, o, target)?;
    if name == 0 {
        st.set_error(GL_INVALID_OPERATION);
        return None;
    }
    o.buffers.get_mut(&name)
}

fn gen_names(m: &mut dyn Machine, make: fn(&mut Objects, u32)) -> Result<()> {
    let (n, out) = (int(m, 0), m.x(1));
    let names: Vec<u32> = with_gl(Vec::new(), |_, o| {
        (0..n.max(0))
            .map(|_| {
                let name = o.name();
                make(o, name);
                name
            })
            .collect()
    });
    write_slice(out, &names);
    Ok(())
}

fn names(m: &dyn Machine) -> Vec<u32> {
    read_slice(m.x(1), int(m, 0).max(0) as usize)
}

fn bind_buffer(m: &mut dyn Machine) -> Result<()> {
    let (target, name) = (uint(m, 0), uint(m, 1));
    with_gl((), |st, o| {
        if name != 0 {
            o.buffers.entry(name).or_default();
        }
        match target {
            GL_ARRAY_BUFFER => st.array_buffer = name,
            GL_ELEMENT_ARRAY_BUFFER => st.vao_mut(o).element_buffer = name,
            _ => st.set_error(GL_INVALID_ENUM),
        }
    });
    Ok(())
}

fn delete_buffers(m: &mut dyn Machine) -> Result<()> {
    let list = names(m);
    with_gl((), |st, o| {
        for n in list {
            if n == 0 || o.buffers.remove(&n).is_none() {
                continue;
            }
            if st.array_buffer == n {
                st.array_buffer = 0;
            }
            let vao = st.vao_mut(o);
            if vao.element_buffer == n {
                vao.element_buffer = 0;
            }
            for a in vao.arrays.iter_mut() {
                if a.buffer == n {
                    a.buffer = 0;
                }
            }
        }
    });
    Ok(())
}

fn buffer_data(m: &mut dyn Machine) -> Result<()> {
    let (target, size, data, usage) = (uint(m, 0), m.x(1) as i64, m.x(2), uint(m, 3));
    with_gl((), |st, o| {
        if size < 0 {
            return st.set_error(GL_INVALID_VALUE);
        }
        let Some(b) = bound_buffer(st, o, target) else {
            return;
        };
        b.data = if data != 0 {
            read_slice(data, size as usize)
        } else {
            vec![0; size as usize]
        };
        b.usage = usage;
    });
    Ok(())
}

fn buffer_sub_data(m: &mut dyn Machine) -> Result<()> {
    let (target, offset, size, data) = (uint(m, 0), m.x(1) as i64, m.x(2) as i64, m.x(3));
    with_gl((), |st, o| {
        let Some(b) = bound_buffer(st, o, target) else {
            return;
        };
        if offset < 0 || size < 0 || (offset + size) as usize > b.data.len() {
            return st.set_error(GL_INVALID_VALUE);
        }
        let src: Vec<u8> = read_slice(data, size as usize);
        b.data[offset as usize..(offset + size) as usize].copy_from_slice(&src);
    });
    Ok(())
}

fn map_buffer(m: &mut dyn Machine, offset: u64, length: Option<u64>) -> Result<()> {
    let target = uint(m, 0);
    let ptr = with_gl(0, |st, o| {
        let Some(b) = bound_buffer(st, o, target) else {
            return 0;
        };
        if b.mapped.is_some() {
            st.set_error(GL_INVALID_OPERATION);
            return 0;
        }
        let len = length.unwrap_or(b.data.len() as u64 - offset.min(b.data.len() as u64));
        if offset + len > b.data.len() as u64 {
            st.set_error(GL_INVALID_VALUE);
            return 0;
        }
        let p = crate::mem::alloc(len.max(1) as usize);
        write_slice(p, &b.data[offset as usize..(offset + len) as usize]);
        b.mapped = Some(p);
        // Remember the range in the high half of `usage`'s neighbour.
        MAPS.with(|mm| mm.borrow_mut().insert(p, (offset, len)));
        p
    });
    ret(m, ptr)
}

thread_local! {
    static MAPS: std::cell::RefCell<std::collections::HashMap<u64, (u64, u64)>> = Default::default();
}

fn unmap_buffer(m: &mut dyn Machine) -> Result<()> {
    let target = uint(m, 0);
    let ok = with_gl(false, |st, o| {
        let Some(b) = bound_buffer(st, o, target) else {
            return false;
        };
        let Some(p) = b.mapped.take() else {
            st.set_error(GL_INVALID_OPERATION);
            return false;
        };
        if let Some((off, len)) = MAPS.with(|mm| mm.borrow_mut().remove(&p)) {
            let src: Vec<u8> = read_slice(p, len as usize);
            b.data[off as usize..(off + len) as usize].copy_from_slice(&src);
        }
        crate::mem::free(p);
        true
    });
    ret(m, ok as u64)
}

// ---- Vertex arrays ------------------------------------------------------------------

/// Sets array `index` of the bound vertex array object.
pub(crate) fn set_pointer(
    st: &mut State,
    o: &mut Objects,
    index: usize,
    size: i32,
    ty: u32,
    normalized: bool,
    stride: i32,
    ptr: u64,
) {
    let buffer = st.array_buffer;
    let a = &mut st.vao_mut(o).arrays[index];
    let enabled = a.enabled;
    *a = AttribArray {
        enabled,
        size,
        ty,
        normalized,
        stride,
        pointer: ptr,
        buffer,
    };
}

fn vertex_attrib_pointer(m: &mut dyn Machine) -> Result<()> {
    let (index, size, ty, normalized, stride, ptr) = (
        uint(m, 0),
        int(m, 1),
        uint(m, 2),
        m.x(3) & 0xff != 0,
        int(m, 4),
        m.x(5),
    );
    with_gl((), |st, o| {
        if index as usize >= MAX_ATTRIBS
            || !(1..=4).contains(&size) && size != GL_BGRA_EXT as i32
            || stride < 0
        {
            return st.set_error(GL_INVALID_VALUE);
        }
        set_pointer(st, o, index as usize, size, ty, normalized, stride, ptr);
    });
    Ok(())
}

fn enable_array(m: &mut dyn Machine, on: bool) -> Result<()> {
    let index = uint(m, 0) as usize;
    with_gl((), |st, o| {
        if index >= MAX_ATTRIBS {
            return st.set_error(GL_INVALID_VALUE);
        }
        st.vao_mut(o).arrays[index].enabled = on;
    });
    Ok(())
}

fn vertex_attrib(index: u32, v: [f32; 4]) {
    with_gl((), |st, _| {
        if index as usize >= MAX_ATTRIBS {
            return st.set_error(GL_INVALID_VALUE);
        }
        st.current_attrib[index as usize] = v;
    });
}

fn get_vertex_attrib(m: &mut dyn Machine, as_float: bool) -> Result<()> {
    let (index, pname, out) = (uint(m, 0) as usize, uint(m, 1), m.x(2));
    let v: Option<Vec<f32>> = with_gl(None, |st, o| {
        if index >= MAX_ATTRIBS {
            st.set_error(GL_INVALID_VALUE);
            return None;
        }
        let a = st.vao(o).arrays[index];
        Some(match pname {
            GL_VERTEX_ATTRIB_ARRAY_ENABLED => vec![a.enabled as u32 as f32],
            GL_VERTEX_ATTRIB_ARRAY_SIZE => vec![a.size as f32],
            GL_VERTEX_ATTRIB_ARRAY_STRIDE => vec![a.stride as f32],
            GL_VERTEX_ATTRIB_ARRAY_TYPE => vec![a.ty as f32],
            GL_VERTEX_ATTRIB_ARRAY_NORMALIZED => vec![a.normalized as u32 as f32],
            GL_VERTEX_ATTRIB_ARRAY_BUFFER_BINDING => vec![a.buffer as f32],
            GL_CURRENT_VERTEX_ATTRIB => st.current_attrib[index].to_vec(),
            _ => {
                st.set_error(GL_INVALID_ENUM);
                return None;
            }
        })
    });
    if let Some(v) = v {
        if as_float {
            write_slice(out, &v);
        } else {
            write_slice(out, &v.iter().map(|&x| x as i32).collect::<Vec<_>>());
        }
    }
    Ok(())
}

fn bind_vertex_array(m: &mut dyn Machine) -> Result<()> {
    let name = uint(m, 0);
    with_gl((), |st, o| {
        if name != 0 && !o.vaos.contains_key(&name) {
            return st.set_error(GL_INVALID_OPERATION);
        }
        st.vao = name;
    });
    Ok(())
}

// ---- Framebuffers and renderbuffers ----------------------------------------------------

fn bind_framebuffer(m: &mut dyn Machine) -> Result<()> {
    let (target, name) = (uint(m, 0), uint(m, 1));
    with_gl((), |st, o| {
        if name != 0 {
            o.framebuffers.entry(name).or_default();
        }
        match target {
            GL_FRAMEBUFFER => {
                st.draw_framebuffer = name;
                st.read_framebuffer = name;
            }
            GL_DRAW_FRAMEBUFFER_APPLE => st.draw_framebuffer = name,
            GL_READ_FRAMEBUFFER_APPLE => st.read_framebuffer = name,
            _ => st.set_error(GL_INVALID_ENUM),
        }
    });
    Ok(())
}

fn framebuffer_target(st: &mut State, target: u32) -> Option<u32> {
    let fb = match target {
        GL_FRAMEBUFFER | GL_DRAW_FRAMEBUFFER_APPLE => st.draw_framebuffer,
        GL_READ_FRAMEBUFFER_APPLE => st.read_framebuffer,
        _ => {
            st.set_error(GL_INVALID_ENUM);
            return None;
        }
    };
    if fb == 0 {
        st.set_error(GL_INVALID_OPERATION);
        return None;
    }
    Some(fb)
}

fn attach(st: &mut State, o: &mut Objects, target: u32, point: u32, a: Attachment) {
    let Some(fb) = framebuffer_target(st, target) else {
        return;
    };
    let f = o.framebuffers.entry(fb).or_default();
    match point {
        GL_COLOR_ATTACHMENT0 => f.color = a,
        GL_DEPTH_ATTACHMENT => f.depth = a,
        GL_STENCIL_ATTACHMENT => f.stencil = a,
        GL_DEPTH_STENCIL_ATTACHMENT => {
            f.depth = a;
            f.stencil = a;
        }
        _ => st.set_error(GL_INVALID_ENUM),
    }
}

fn framebuffer_renderbuffer(m: &mut dyn Machine) -> Result<()> {
    let (target, point, _rbtarget, rb) = (uint(m, 0), uint(m, 1), uint(m, 2), uint(m, 3));
    with_gl((), |st, o| {
        let a = if rb == 0 {
            Attachment::None
        } else {
            Attachment::Renderbuffer(rb)
        };
        attach(st, o, target, point, a);
    });
    Ok(())
}

fn framebuffer_texture_2d(m: &mut dyn Machine) -> Result<()> {
    let (target, point, _textarget, tex) = (uint(m, 0), uint(m, 1), uint(m, 2), uint(m, 3));
    with_gl((), |st, o| {
        let a = if tex == 0 {
            Attachment::None
        } else {
            Attachment::Texture(tex)
        };
        attach(st, o, target, point, a);
    });
    Ok(())
}

fn renderbuffer_storage(
    st: &mut State,
    o: &mut Objects,
    samples: i32,
    internal: u32,
    w: i32,
    h: i32,
) {
    if w < 0 || h < 0 || w > 4096 || h > 4096 {
        return st.set_error(GL_INVALID_VALUE);
    }
    let format = match internal {
        GL_RGBA4 | GL_RGB5_A1 | GL_RGB565 | GL_RGBA8_OES | GL_RGB8_OES | GL_BGRA8_EXT => {
            mtex::RGBA8_UNORM
        }
        GL_DEPTH_COMPONENT16 | GL_DEPTH_COMPONENT24_OES => mtex::DEPTH32_FLOAT,
        GL_STENCIL_INDEX8 => mtex::STENCIL8,
        GL_DEPTH24_STENCIL8_OES => mtex::DEPTH32_FLOAT_STENCIL8,
        _ => return st.set_error(GL_INVALID_ENUM),
    };
    let rb = st.renderbuffer;
    let Some(r) = o.renderbuffers.get_mut(&rb) else {
        return st.set_error(GL_INVALID_OPERATION);
    };
    r.image = Some(Arc::new(super::pixels::new_texture(
        w as u32, h as u32, format,
    )));
    r.internal_format = internal;
    r.samples = samples.max(0) as u32;
}

fn get_renderbuffer_parameter(m: &mut dyn Machine) -> Result<()> {
    let (pname, out) = (uint(m, 1), m.x(2));
    let v = with_gl(None, |st, o| {
        let r = o.renderbuffers.get(&st.renderbuffer)?;
        let img = r.image.as_ref();
        let bits = |c: usize| -> i32 {
            match (img.map(|i| i.format), c) {
                (Some(mtex::RGBA8_UNORM), 0..=3) => 8,
                (Some(mtex::DEPTH32_FLOAT | mtex::DEPTH32_FLOAT_STENCIL8), 4) => 24,
                (Some(mtex::STENCIL8 | mtex::DEPTH32_FLOAT_STENCIL8), 5) => 8,
                _ => 0,
            }
        };
        Some(match pname {
            GL_RENDERBUFFER_WIDTH => img.map_or(0, |i| i.width as i32),
            GL_RENDERBUFFER_HEIGHT => img.map_or(0, |i| i.height as i32),
            GL_RENDERBUFFER_INTERNAL_FORMAT => r.internal_format as i32,
            GL_RENDERBUFFER_RED_SIZE => bits(0),
            GL_RENDERBUFFER_GREEN_SIZE => bits(1),
            GL_RENDERBUFFER_BLUE_SIZE => bits(2),
            GL_RENDERBUFFER_ALPHA_SIZE => bits(3),
            GL_RENDERBUFFER_DEPTH_SIZE => bits(4),
            GL_RENDERBUFFER_STENCIL_SIZE => bits(5),
            GL_RENDERBUFFER_SAMPLES_APPLE => r.samples as i32,
            _ => {
                st.set_error(GL_INVALID_ENUM);
                return None;
            }
        })
    });
    if let Some(v) = v {
        write_slice(out, &[v]);
    }
    Ok(())
}

fn get_attachment_parameter(m: &mut dyn Machine) -> Result<()> {
    let (target, point, pname, out) = (uint(m, 0), uint(m, 1), uint(m, 2), m.x(3));
    let v = with_gl(None, |st, o| {
        let fb = framebuffer_target(st, target)?;
        let f = o.framebuffers.get(&fb)?;
        let a = match point {
            GL_COLOR_ATTACHMENT0 => f.color,
            GL_DEPTH_ATTACHMENT => f.depth,
            GL_STENCIL_ATTACHMENT => f.stencil,
            _ => {
                st.set_error(GL_INVALID_ENUM);
                return None;
            }
        };
        Some(match (pname, a) {
            (GL_FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE, Attachment::None) => GL_NONE as i32,
            (GL_FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE, Attachment::Texture(_)) => GL_TEXTURE as i32,
            (GL_FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE, Attachment::Renderbuffer(_)) => {
                GL_RENDERBUFFER as i32
            }
            (
                GL_FRAMEBUFFER_ATTACHMENT_OBJECT_NAME,
                Attachment::Texture(n) | Attachment::Renderbuffer(n),
            ) => n as i32,
            (GL_FRAMEBUFFER_ATTACHMENT_TEXTURE_LEVEL, _) => 0,
            (GL_FRAMEBUFFER_ATTACHMENT_TEXTURE_CUBE_MAP_FACE, _) => 0,
            _ => {
                st.set_error(GL_INVALID_ENUM);
                return None;
            }
        })
    });
    if let Some(v) = v {
        write_slice(out, &[v]);
    }
    Ok(())
}

fn delete_framebuffers(m: &mut dyn Machine) -> Result<()> {
    let list = names(m);
    with_gl((), |st, o| {
        for n in list {
            if n == 0 || o.framebuffers.remove(&n).is_none() {
                continue;
            }
            if st.draw_framebuffer == n {
                super::draw::flush(st, o);
                st.draw_framebuffer = 0;
            }
            if st.read_framebuffer == n {
                st.read_framebuffer = 0;
            }
        }
    });
    Ok(())
}

fn delete_renderbuffers(m: &mut dyn Machine) -> Result<()> {
    let list = names(m);
    let surfaces: Vec<u64> = with_gl(Vec::new(), |st, o| {
        let mut s = Vec::new();
        for n in list {
            let Some(r) = o.renderbuffers.remove(&n) else {
                continue;
            };
            if r.surface != 0 {
                s.push(r.surface);
            }
            if st.renderbuffer == n {
                st.renderbuffer = 0;
            }
            for f in o.framebuffers.values_mut() {
                for a in [&mut f.color, &mut f.depth, &mut f.stencil] {
                    if *a == Attachment::Renderbuffer(n) {
                        *a = Attachment::None;
                    }
                }
            }
        }
        s
    });
    for s in surfaces {
        crate::objc::release(m, s)?;
    }
    Ok(())
}

// ---- Queries ------------------------------------------------------------------------

/// The value of a state variable, as numbers; `None` sets
/// `GL_INVALID_ENUM`.
fn get(st: &mut State, o: &mut Objects, pname: u32) -> Option<Vec<f64>> {
    let b = |v: bool| vec![v as u32 as f64];
    let i = |v: i64| vec![v as f64];
    let draw_targets = super::draw::targets(o, st.draw_framebuffer);
    let color_bits = draw_targets
        .as_ref()
        .map_or(0, |t| if t.color.is_some() { 8 } else { 0 });
    let depth_img = draw_targets.as_ref().and_then(|t| t.depth.clone());
    if let Some(v) = super::es1::get(st, pname) {
        return Some(v);
    }
    Some(match pname {
        GL_VIEWPORT => st.viewport.iter().map(|&x| x as f64).collect(),
        GL_SCISSOR_BOX => st.scissor.iter().map(|&x| x as f64).collect(),
        GL_DEPTH_RANGE => st.depth_range.iter().map(|&x| x as f64).collect(),
        GL_COLOR_CLEAR_VALUE => st.clear_color.iter().map(|&x| x as f64).collect(),
        GL_DEPTH_CLEAR_VALUE => vec![st.clear_depth as f64],
        GL_STENCIL_CLEAR_VALUE => i(st.clear_stencil as i64),
        GL_BLEND_COLOR => st.blend_color.iter().map(|&x| x as f64).collect(),
        GL_COLOR_WRITEMASK => st.color_mask.iter().map(|&x| x as u32 as f64).collect(),
        GL_DEPTH_WRITEMASK => b(st.depth_mask),
        GL_DEPTH_FUNC => i(st.depth_func as i64),
        GL_BLEND_SRC_RGB => i(st.blend_src[0] as i64),
        GL_BLEND_SRC_ALPHA => i(st.blend_src[1] as i64),
        GL_BLEND_DST_RGB => i(st.blend_dst[0] as i64),
        GL_BLEND_DST_ALPHA => i(st.blend_dst[1] as i64),
        GL_BLEND_EQUATION_RGB => i(st.blend_eq[0] as i64),
        GL_BLEND_EQUATION_ALPHA => i(st.blend_eq[1] as i64),
        GL_CULL_FACE_MODE => i(st.cull_mode as i64),
        GL_FRONT_FACE => i(st.front_face as i64),
        GL_LINE_WIDTH => vec![st.line_width as f64],
        GL_POLYGON_OFFSET_FACTOR => vec![st.polygon_offset[0] as f64],
        GL_POLYGON_OFFSET_UNITS => vec![st.polygon_offset[1] as f64],
        GL_STENCIL_FUNC => i(st.stencil[0].func as i64),
        GL_STENCIL_REF => i(st.stencil[0].reference as i64),
        GL_STENCIL_VALUE_MASK => i(st.stencil[0].mask as i64),
        GL_STENCIL_WRITEMASK => i(st.stencil[0].writemask as i64),
        GL_STENCIL_FAIL => i(st.stencil[0].fail as i64),
        GL_STENCIL_PASS_DEPTH_FAIL => i(st.stencil[0].zfail as i64),
        GL_STENCIL_PASS_DEPTH_PASS => i(st.stencil[0].zpass as i64),
        GL_STENCIL_BACK_FUNC => i(st.stencil[1].func as i64),
        GL_STENCIL_BACK_REF => i(st.stencil[1].reference as i64),
        GL_STENCIL_BACK_VALUE_MASK => i(st.stencil[1].mask as i64),
        GL_STENCIL_BACK_WRITEMASK => i(st.stencil[1].writemask as i64),
        GL_STENCIL_BACK_FAIL => i(st.stencil[1].fail as i64),
        GL_STENCIL_BACK_PASS_DEPTH_FAIL => i(st.stencil[1].zfail as i64),
        GL_STENCIL_BACK_PASS_DEPTH_PASS => i(st.stencil[1].zpass as i64),
        GL_ACTIVE_TEXTURE => i((GL_TEXTURE0 + st.active_texture) as i64),
        GL_TEXTURE_BINDING_2D => i(st.units[st.active_texture as usize].texture_2d as i64),
        GL_TEXTURE_BINDING_CUBE_MAP => i(st.units[st.active_texture as usize].texture_cube as i64),
        GL_ARRAY_BUFFER_BINDING => i(st.array_buffer as i64),
        GL_ELEMENT_ARRAY_BUFFER_BINDING => i(st.vao(o).element_buffer as i64),
        GL_VERTEX_ARRAY_BINDING_OES => i(st.vao as i64),
        GL_CURRENT_PROGRAM => i(st.program as i64),
        GL_FRAMEBUFFER_BINDING => i(st.draw_framebuffer as i64),
        GL_READ_FRAMEBUFFER_BINDING_APPLE => i(st.read_framebuffer as i64),
        GL_RENDERBUFFER_BINDING => i(st.renderbuffer as i64),
        GL_PACK_ALIGNMENT => i(st.pack_alignment as i64),
        GL_UNPACK_ALIGNMENT => i(st.unpack_alignment as i64),
        GL_GENERATE_MIPMAP_HINT => i(st.hints.get(&pname).copied().unwrap_or(GL_DONT_CARE) as i64),
        GL_FRAGMENT_SHADER_DERIVATIVE_HINT_OES => {
            i(st.hints.get(&pname).copied().unwrap_or(GL_DONT_CARE) as i64)
        }
        GL_RED_BITS | GL_GREEN_BITS | GL_BLUE_BITS | GL_ALPHA_BITS => i(color_bits),
        GL_DEPTH_BITS => i(if depth_img.as_ref().is_some_and(|d| d.has_depth()) {
            24
        } else {
            0
        }),
        GL_STENCIL_BITS => i(if depth_img.as_ref().is_some_and(|d| d.has_stencil()) {
            8
        } else {
            0
        }),
        GL_SUBPIXEL_BITS => i(4),
        GL_MAX_TEXTURE_SIZE | GL_MAX_CUBE_MAP_TEXTURE_SIZE | GL_MAX_RENDERBUFFER_SIZE => i(4096),
        GL_MAX_VIEWPORT_DIMS => vec![4096.0, 4096.0],
        GL_MAX_VERTEX_ATTRIBS => i(MAX_ATTRIBS as i64),
        GL_MAX_VERTEX_UNIFORM_VECTORS => i(128),
        GL_MAX_FRAGMENT_UNIFORM_VECTORS => i(64),
        GL_MAX_VARYING_VECTORS => i(8),
        GL_MAX_TEXTURE_IMAGE_UNITS | GL_MAX_COMBINED_TEXTURE_IMAGE_UNITS => i(8),
        GL_MAX_VERTEX_TEXTURE_IMAGE_UNITS => i(8),
        GL_MAX_SAMPLES_APPLE => i(4),
        GL_MAX_TEXTURE_MAX_ANISOTROPY_EXT => vec![16.0],
        GL_ALIASED_POINT_SIZE_RANGE => vec![1.0, 511.0],
        GL_ALIASED_LINE_WIDTH_RANGE => vec![1.0, 16.0],
        GL_SAMPLE_BUFFERS => i(0),
        GL_SAMPLES => i(0),
        GL_IMPLEMENTATION_COLOR_READ_FORMAT => i(GL_RGBA as i64),
        GL_IMPLEMENTATION_COLOR_READ_TYPE => i(GL_UNSIGNED_BYTE as i64),
        GL_NUM_COMPRESSED_TEXTURE_FORMATS => i(super::pvrtc::FORMATS.len() as i64),
        GL_COMPRESSED_TEXTURE_FORMATS => super::pvrtc::FORMATS.iter().map(|&f| f as f64).collect(),
        GL_NUM_SHADER_BINARY_FORMATS => i(0),
        GL_SHADER_BINARY_FORMATS => Vec::new(),
        GL_SHADER_COMPILER => b(true),
        cap if CAPS.contains(&cap) => b(st.enabled(cap)),
        _ => return None,
    })
}

fn get_v(m: &mut dyn Machine, kind: u8) -> Result<()> {
    let (pname, out) = (uint(m, 0), m.x(1));
    let v = with_gl(None, |st, o| {
        let r = get(st, o, pname);
        if r.is_none() {
            st.set_error(GL_INVALID_ENUM);
        }
        r
    });
    if let Some(v) = v {
        match kind {
            b'f' => write_slice(out, &v.iter().map(|&x| x as f32).collect::<Vec<_>>()),
            b'b' => write_slice(
                out,
                &v.iter().map(|&x| (x != 0.0) as u8).collect::<Vec<_>>(),
            ),
            b'x' => write_slice(
                out,
                &v.iter().map(|&x| (x * 65536.0) as i32).collect::<Vec<_>>(),
            ),
            _ => {
                // Colours and depths are scaled to the integer range.
                let scaled = matches!(
                    pname,
                    GL_COLOR_CLEAR_VALUE | GL_BLEND_COLOR | GL_DEPTH_CLEAR_VALUE | GL_DEPTH_RANGE
                );
                let ints: Vec<i32> = v
                    .iter()
                    .map(|&x| {
                        if scaled {
                            (x * i32::MAX as f64) as i32
                        } else {
                            x.round() as i64 as i32
                        }
                    })
                    .collect();
                write_slice(out, &ints);
            }
        }
    }
    Ok(())
}

fn strings(st: &State, name: u32) -> Option<&'static str> {
    let es1 = st.api == 1;
    Some(match name {
        GL_VENDOR => "Apple Inc.",
        GL_RENDERER => "Apple Software Renderer",
        GL_VERSION if es1 => "OpenGL ES-CM 1.1 Apple",
        GL_VERSION => "OpenGL ES 2.0 Apple",
        GL_SHADING_LANGUAGE_VERSION if !es1 => "OpenGL ES GLSL ES 1.00",
        GL_EXTENSIONS if es1 => concat!(
            "GL_APPLE_framebuffer_multisample GL_APPLE_texture_2D_limited_npot ",
            "GL_APPLE_texture_format_BGRA8888 GL_APPLE_texture_max_level GL_EXT_blend_minmax ",
            "GL_EXT_discard_framebuffer GL_EXT_read_format_bgra GL_EXT_texture_filter_anisotropic ",
            "GL_EXT_texture_lod_bias GL_IMG_read_format GL_IMG_texture_compression_pvrtc ",
            "GL_OES_blend_equation_separate GL_OES_blend_func_separate GL_OES_blend_subtract ",
            "GL_OES_depth24 GL_OES_draw_texture GL_OES_element_index_uint GL_OES_fbo_render_mipmap GL_OES_framebuffer_object ",
            "GL_OES_mapbuffer GL_OES_packed_depth_stencil GL_OES_point_size_array GL_OES_point_sprite ",
            "GL_OES_rgb8_rgba8 GL_OES_stencil_wrap GL_OES_stencil8 GL_OES_texture_mirrored_repeat ",
            "GL_OES_vertex_array_object"
        ),
        GL_EXTENSIONS => concat!(
            "GL_APPLE_framebuffer_multisample GL_APPLE_texture_format_BGRA8888 ",
            "GL_APPLE_texture_max_level GL_EXT_blend_minmax GL_EXT_debug_label GL_EXT_debug_marker ",
            "GL_EXT_discard_framebuffer GL_EXT_read_format_bgra GL_EXT_shader_texture_lod ",
            "GL_EXT_texture_filter_anisotropic GL_IMG_read_format GL_IMG_texture_compression_pvrtc ",
            "GL_OES_depth24 GL_OES_element_index_uint GL_OES_mapbuffer GL_OES_packed_depth_stencil ",
            "GL_OES_rgb8_rgba8 GL_OES_standard_derivatives GL_OES_texture_half_float ",
            "GL_OES_texture_float GL_OES_vertex_array_object GL_APPLE_texture_2D_limited_npot"
        ),
        _ => return None,
    })
}

fn get_string(m: &mut dyn Machine) -> Result<()> {
    let name = uint(m, 0);
    let s = with_gl(None, |st, _| {
        let s = strings(st, name);
        if s.is_none() {
            st.set_error(GL_INVALID_ENUM);
        }
        s
    });
    let p = s.map_or(0, |s| {
        STRINGS.with(|c| {
            *c.borrow_mut()
                .entry(s)
                .or_insert_with(|| crate::mem::leak_cstr(s))
        })
    });
    ret(m, p)
}

thread_local! {
    static STRINGS: std::cell::RefCell<std::collections::HashMap<&'static str, u64>> = Default::default();
}

// ---- Entry points --------------------------------------------------------------------

macro_rules! state {
    (|$st:ident, $m:ident| $body:expr) => {
        |$m: &mut dyn Machine| {
            with_gl((), |$st: &mut State, _: &mut Objects| $body);
            Ok(())
        }
    };
}

fn stencil_faces(face: u32) -> &'static [usize] {
    match face {
        GL_FRONT => &[0],
        GL_BACK => &[1],
        _ => &[0, 1],
    }
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_glGetError", |m| {
            let e = with_gl(0, |st, _| std::mem::take(&mut st.error));
            ret(m, e as u64)
        }),
        ("_glGetString", get_string),
        ("_glGetIntegerv", |m| get_v(m, b'i')),
        ("_glGetFloatv", |m| get_v(m, b'f')),
        ("_glGetBooleanv", |m| get_v(m, b'b')),
        ("_glGetFixedv", |m| get_v(m, b'x')),
        ("_glEnable", state!(|st, m| set_cap(st, uint(m, 0), true))),
        ("_glDisable", state!(|st, m| set_cap(st, uint(m, 0), false))),
        ("_glIsEnabled", |m| {
            let cap = uint(m, 0);
            let v = with_gl(false, |st, _| st.enabled(cap));
            ret(m, v as u64)
        }),
        (
            "_glHint",
            state!(|st, m| {
                st.hints.insert(uint(m, 0), uint(m, 1));
            }),
        ),
        (
            "_glViewport",
            state!(|st, m| st.viewport = [int(m, 0), int(m, 1), int(m, 2), int(m, 3)]),
        ),
        (
            "_glScissor",
            state!(|st, m| st.scissor = [int(m, 0), int(m, 1), int(m, 2), int(m, 3)]),
        ),
        (
            "_glDepthRangef",
            state!(
                |st, m| st.depth_range = [float(m, 0).clamp(0.0, 1.0), float(m, 1).clamp(0.0, 1.0)]
            ),
        ),
        (
            "_glDepthRangex",
            state!(|st, m| st.depth_range = [fixed(int(m, 0)), fixed(int(m, 1))]),
        ),
        (
            "_glClearColor",
            state!(|st, m| st.clear_color = [float(m, 0), float(m, 1), float(m, 2), float(m, 3)]),
        ),
        (
            "_glClearColorx",
            state!(|st, m| {
                st.clear_color = [
                    fixed(int(m, 0)),
                    fixed(int(m, 1)),
                    fixed(int(m, 2)),
                    fixed(int(m, 3)),
                ]
            }),
        ),
        (
            "_glClearDepthf",
            state!(|st, m| st.clear_depth = float(m, 0)),
        ),
        (
            "_glClearDepthx",
            state!(|st, m| st.clear_depth = fixed(int(m, 0))),
        ),
        (
            "_glClearStencil",
            state!(|st, m| st.clear_stencil = int(m, 0)),
        ),
        (
            "_glColorMask",
            state!(|st, m| {
                st.color_mask = [
                    m.x(0) & 0xff != 0,
                    m.x(1) & 0xff != 0,
                    m.x(2) & 0xff != 0,
                    m.x(3) & 0xff != 0,
                ]
            }),
        ),
        (
            "_glDepthMask",
            state!(|st, m| st.depth_mask = m.x(0) & 0xff != 0),
        ),
        ("_glDepthFunc", state!(|st, m| st.depth_func = uint(m, 0))),
        (
            "_glBlendFunc",
            state!(|st, m| {
                st.blend_src = [uint(m, 0); 2];
                st.blend_dst = [uint(m, 1); 2];
            }),
        ),
        (
            "_glBlendFuncSeparate",
            state!(|st, m| {
                st.blend_src = [uint(m, 0), uint(m, 2)];
                st.blend_dst = [uint(m, 1), uint(m, 3)];
            }),
        ),
        (
            "_glBlendFuncSeparateOES",
            state!(|st, m| {
                st.blend_src = [uint(m, 0), uint(m, 2)];
                st.blend_dst = [uint(m, 1), uint(m, 3)];
            }),
        ),
        (
            "_glBlendEquation",
            state!(|st, m| st.blend_eq = [uint(m, 0); 2]),
        ),
        (
            "_glBlendEquationOES",
            state!(|st, m| st.blend_eq = [uint(m, 0); 2]),
        ),
        (
            "_glBlendEquationSeparate",
            state!(|st, m| st.blend_eq = [uint(m, 0), uint(m, 1)]),
        ),
        (
            "_glBlendEquationSeparateOES",
            state!(|st, m| st.blend_eq = [uint(m, 0), uint(m, 1)]),
        ),
        (
            "_glBlendColor",
            state!(|st, m| st.blend_color = [float(m, 0), float(m, 1), float(m, 2), float(m, 3)]),
        ),
        ("_glCullFace", state!(|st, m| st.cull_mode = uint(m, 0))),
        ("_glFrontFace", state!(|st, m| st.front_face = uint(m, 0))),
        ("_glLineWidth", state!(|st, m| st.line_width = float(m, 0))),
        (
            "_glLineWidthx",
            state!(|st, m| st.line_width = fixed(int(m, 0))),
        ),
        (
            "_glPolygonOffset",
            state!(|st, m| st.polygon_offset = [float(m, 0), float(m, 1)]),
        ),
        (
            "_glPolygonOffsetx",
            state!(|st, m| st.polygon_offset = [fixed(int(m, 0)), fixed(int(m, 1))]),
        ),
        ("_glSampleCoverage", |_| Ok(())),
        ("_glSampleCoveragex", |_| Ok(())),
        (
            "_glStencilFunc",
            state!(|st, m| {
                for &f in stencil_faces(GL_FRONT_AND_BACK) {
                    st.stencil[f].func = uint(m, 0);
                    st.stencil[f].reference = int(m, 1);
                    st.stencil[f].mask = uint(m, 2);
                }
            }),
        ),
        (
            "_glStencilFuncSeparate",
            state!(|st, m| {
                for &f in stencil_faces(uint(m, 0)) {
                    st.stencil[f].func = uint(m, 1);
                    st.stencil[f].reference = int(m, 2);
                    st.stencil[f].mask = uint(m, 3);
                }
            }),
        ),
        (
            "_glStencilOp",
            state!(|st, m| {
                for &f in stencil_faces(GL_FRONT_AND_BACK) {
                    st.stencil[f].fail = uint(m, 0);
                    st.stencil[f].zfail = uint(m, 1);
                    st.stencil[f].zpass = uint(m, 2);
                }
            }),
        ),
        (
            "_glStencilOpSeparate",
            state!(|st, m| {
                for &f in stencil_faces(uint(m, 0)) {
                    st.stencil[f].fail = uint(m, 1);
                    st.stencil[f].zfail = uint(m, 2);
                    st.stencil[f].zpass = uint(m, 3);
                }
            }),
        ),
        (
            "_glStencilMask",
            state!(|st, m| {
                for &f in stencil_faces(GL_FRONT_AND_BACK) {
                    st.stencil[f].writemask = uint(m, 0);
                }
            }),
        ),
        (
            "_glStencilMaskSeparate",
            state!(|st, m| {
                for &f in stencil_faces(uint(m, 0)) {
                    st.stencil[f].writemask = uint(m, 1);
                }
            }),
        ),
        // Buffers.
        ("_glGenBuffers", |m| {
            gen_names(m, |o, n| {
                o.buffers.insert(n, Buffer::default());
            })
        }),
        ("_glDeleteBuffers", delete_buffers),
        ("_glBindBuffer", bind_buffer),
        ("_glBufferData", buffer_data),
        ("_glBufferSubData", buffer_sub_data),
        ("_glIsBuffer", |m| {
            let n = uint(m, 0);
            let v = with_gl(false, |_, o| n != 0 && o.buffers.contains_key(&n));
            ret(m, v as u64)
        }),
        ("_glGetBufferParameteriv", |m| {
            let (target, pname, out) = (uint(m, 0), uint(m, 1), m.x(2));
            let v = with_gl(None, |st, o| {
                let b = bound_buffer(st, o, target)?;
                Some(match pname {
                    GL_BUFFER_SIZE => b.data.len() as i32,
                    GL_BUFFER_USAGE => b.usage as i32,
                    GL_BUFFER_MAPPED_OES => b.mapped.is_some() as i32,
                    GL_BUFFER_ACCESS_OES => GL_WRITE_ONLY_OES as i32,
                    _ => {
                        st.set_error(GL_INVALID_ENUM);
                        return None;
                    }
                })
            });
            if let Some(v) = v {
                write_slice(out, &[v]);
            }
            Ok(())
        }),
        ("_glMapBufferOES", |m| map_buffer(m, 0, None)),
        ("_glMapBufferRangeEXT", |m| {
            let (off, len) = (m.x(1), m.x(2));
            map_buffer(m, off, Some(len))
        }),
        ("_glFlushMappedBufferRangeEXT", |_| Ok(())),
        ("_glUnmapBufferOES", unmap_buffer),
        ("_glGetBufferPointervOES", |m| {
            let (target, out) = (uint(m, 0), m.x(2));
            let p = with_gl(0, |st, o| {
                bound_buffer(st, o, target)
                    .and_then(|b| b.mapped)
                    .unwrap_or(0)
            });
            write_slice(out, &[p]);
            Ok(())
        }),
        // Vertex arrays.
        ("_glVertexAttribPointer", vertex_attrib_pointer),
        ("_glEnableVertexAttribArray", |m| enable_array(m, true)),
        ("_glDisableVertexAttribArray", |m| enable_array(m, false)),
        ("_glVertexAttrib1f", |m| {
            vertex_attrib(uint(m, 0), [float(m, 0), 0.0, 0.0, 1.0]);
            Ok(())
        }),
        ("_glVertexAttrib2f", |m| {
            vertex_attrib(uint(m, 0), [float(m, 0), float(m, 1), 0.0, 1.0]);
            Ok(())
        }),
        ("_glVertexAttrib3f", |m| {
            vertex_attrib(uint(m, 0), [float(m, 0), float(m, 1), float(m, 2), 1.0]);
            Ok(())
        }),
        ("_glVertexAttrib4f", |m| {
            vertex_attrib(
                uint(m, 0),
                [float(m, 0), float(m, 1), float(m, 2), float(m, 3)],
            );
            Ok(())
        }),
        ("_glVertexAttrib1fv", |m| attrib_v(m, 1)),
        ("_glVertexAttrib2fv", |m| attrib_v(m, 2)),
        ("_glVertexAttrib3fv", |m| attrib_v(m, 3)),
        ("_glVertexAttrib4fv", |m| attrib_v(m, 4)),
        ("_glGetVertexAttribfv", |m| get_vertex_attrib(m, true)),
        ("_glGetVertexAttribiv", |m| get_vertex_attrib(m, false)),
        ("_glGetVertexAttribPointerv", |m| {
            let (index, out) = (uint(m, 0) as usize, m.x(2));
            let p = with_gl(0, |st, o| {
                st.vao(o).arrays.get(index).map_or(0, |a| a.pointer)
            });
            write_slice(out, &[p]);
            Ok(())
        }),
        ("_glGenVertexArraysOES", |m| {
            gen_names(m, |o, n| {
                o.vaos.insert(n, Vao::default());
            })
        }),
        ("_glBindVertexArrayOES", bind_vertex_array),
        ("_glDeleteVertexArraysOES", |m| {
            let list = names(m);
            with_gl((), |st, o| {
                for n in list {
                    if o.vaos.remove(&n).is_some() && st.vao == n {
                        st.vao = 0;
                    }
                }
            });
            Ok(())
        }),
        ("_glIsVertexArrayOES", |m| {
            let n = uint(m, 0);
            let v = with_gl(false, |_, o| o.vaos.contains_key(&n));
            ret(m, v as u64)
        }),
        // Framebuffers and renderbuffers (core, and the ES 1.1 OES names).
        ("_glGenFramebuffers", |m| {
            gen_names(m, |o, n| {
                o.framebuffers.insert(n, Default::default());
            })
        }),
        ("_glGenFramebuffersOES", |m| {
            gen_names(m, |o, n| {
                o.framebuffers.insert(n, Default::default());
            })
        }),
        ("_glBindFramebuffer", bind_framebuffer),
        ("_glBindFramebufferOES", bind_framebuffer),
        ("_glDeleteFramebuffers", delete_framebuffers),
        ("_glDeleteFramebuffersOES", delete_framebuffers),
        ("_glIsFramebuffer", is_framebuffer),
        ("_glIsFramebufferOES", is_framebuffer),
        ("_glFramebufferRenderbuffer", framebuffer_renderbuffer),
        ("_glFramebufferRenderbufferOES", framebuffer_renderbuffer),
        ("_glFramebufferTexture2D", framebuffer_texture_2d),
        ("_glFramebufferTexture2DOES", framebuffer_texture_2d),
        ("_glCheckFramebufferStatus", check_status),
        ("_glCheckFramebufferStatusOES", check_status),
        (
            "_glGetFramebufferAttachmentParameteriv",
            get_attachment_parameter,
        ),
        (
            "_glGetFramebufferAttachmentParameterivOES",
            get_attachment_parameter,
        ),
        ("_glGenRenderbuffers", |m| {
            gen_names(m, |o, n| {
                o.renderbuffers.insert(n, Renderbuffer::default());
            })
        }),
        ("_glGenRenderbuffersOES", |m| {
            gen_names(m, |o, n| {
                o.renderbuffers.insert(n, Renderbuffer::default());
            })
        }),
        ("_glBindRenderbuffer", bind_renderbuffer),
        ("_glBindRenderbufferOES", bind_renderbuffer),
        ("_glDeleteRenderbuffers", delete_renderbuffers),
        ("_glDeleteRenderbuffersOES", delete_renderbuffers),
        ("_glIsRenderbuffer", is_renderbuffer),
        ("_glIsRenderbufferOES", is_renderbuffer),
        ("_glRenderbufferStorage", |m| {
            let (internal, w, h) = (uint(m, 1), int(m, 2), int(m, 3));
            with_gl((), |st, o| renderbuffer_storage(st, o, 0, internal, w, h));
            Ok(())
        }),
        ("_glRenderbufferStorageOES", |m| {
            let (internal, w, h) = (uint(m, 1), int(m, 2), int(m, 3));
            with_gl((), |st, o| renderbuffer_storage(st, o, 0, internal, w, h));
            Ok(())
        }),
        ("_glRenderbufferStorageMultisampleAPPLE", |m| {
            let (samples, internal, w, h) = (int(m, 1), uint(m, 2), int(m, 3), int(m, 4));
            with_gl((), |st, o| {
                renderbuffer_storage(st, o, samples, internal, w, h)
            });
            Ok(())
        }),
        ("_glGetRenderbufferParameteriv", get_renderbuffer_parameter),
        (
            "_glGetRenderbufferParameterivOES",
            get_renderbuffer_parameter,
        ),
        // Debug labels and markers.
        ("_glLabelObjectEXT", |_| Ok(())),
        ("_glGetObjectLabelEXT", |m| {
            let (len, out) = (m.x(3), m.x(4));
            if len != 0 {
                write_slice(len, &[0i32]);
            }
            if out != 0 && int(m, 2) > 0 {
                write_slice(out, &[0u8]);
            }
            Ok(())
        }),
        ("_glInsertEventMarkerEXT", |_| Ok(())),
        ("_glPushGroupMarkerEXT", |_| Ok(())),
        ("_glPopGroupMarkerEXT", |_| Ok(())),
    ]
}

fn attrib_v(m: &mut dyn Machine, n: usize) -> Result<()> {
    let (index, ptr) = (uint(m, 0), m.x(1));
    let v: Vec<f32> = read_slice(ptr, n);
    let mut out = [0.0, 0.0, 0.0, 1.0];
    out[..v.len()].copy_from_slice(&v);
    vertex_attrib(index, out);
    Ok(())
}

fn bind_renderbuffer(m: &mut dyn Machine) -> Result<()> {
    let name = uint(m, 1);
    with_gl((), |st, o| {
        if name != 0 {
            o.renderbuffers.entry(name).or_default();
        }
        st.renderbuffer = name;
    });
    Ok(())
}

fn is_framebuffer(m: &mut dyn Machine) -> Result<()> {
    let n = uint(m, 0);
    let v = with_gl(false, |_, o| n != 0 && o.framebuffers.contains_key(&n));
    ret(m, v as u64)
}

fn is_renderbuffer(m: &mut dyn Machine) -> Result<()> {
    let n = uint(m, 0);
    let v = with_gl(false, |_, o| n != 0 && o.renderbuffers.contains_key(&n));
    ret(m, v as u64)
}

fn check_status(m: &mut dyn Machine) -> Result<()> {
    let target = uint(m, 0);
    let v = with_gl(0, |st, o| {
        let fb = match target {
            GL_FRAMEBUFFER | GL_DRAW_FRAMEBUFFER_APPLE => st.draw_framebuffer,
            GL_READ_FRAMEBUFFER_APPLE => st.read_framebuffer,
            _ => {
                st.set_error(GL_INVALID_ENUM);
                return 0;
            }
        };
        super::draw::status(o, fb)
    });
    ret(m, v as u64)
}
