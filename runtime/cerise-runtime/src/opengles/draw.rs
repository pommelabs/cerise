//! Draws, clears, render passes and presentation.

use std::sync::Arc;

use cerise_abi::{HostFn, Machine, Result};

use super::eagl::{context_of, with_context};
use super::enums::*;
use super::program::Linked;
use super::{int, uint, with_gl, Attachment, AttribArray, Objects, Pending, State, MAX_ATTRIBS};
use crate::metal::command::{
    run_render, Bound, ColorAttachment, DepthAttachment, Draw, DrawState, Index, RenderPass, Stage,
};
use crate::metal::texture::{self as mtex, Texture};
use crate::metal::{
    Attribute, BufferMem, ColorTarget, DepthStencil, Layout, Pipeline, StencilFace,
};
use crate::objc::{self, Id};

/// What a framebuffer draws into.
pub(crate) struct Targets {
    pub color: Option<Arc<Texture>>,
    pub depth: Option<Arc<Texture>>,
    pub width: u32,
    pub height: u32,
}

fn attachment_image(o: &Objects, a: Attachment) -> Option<Arc<Texture>> {
    match a {
        Attachment::None => None,
        Attachment::Texture(n) => o.textures.get(&n)?.image.clone(),
        Attachment::Renderbuffer(n) => o.renderbuffers.get(&n)?.image.clone(),
    }
}

/// The images framebuffer `fb` draws into, or `None` when it has none
/// (framebuffer 0 has none on iOS).
pub(crate) fn targets(o: &Objects, fb: u32) -> Option<Targets> {
    let f = o.framebuffers.get(&fb)?;
    let color = attachment_image(o, f.color);
    let depth = attachment_image(o, f.depth).or_else(|| attachment_image(o, f.stencil));
    let (width, height) = color
        .as_ref()
        .or(depth.as_ref())
        .map(|t| (t.width, t.height))?;
    Some(Targets {
        color,
        depth,
        width,
        height,
    })
}

/// GL's framebuffer completeness status for `fb`.
pub(crate) fn status(o: &Objects, fb: u32) -> u32 {
    let Some(f) = o.framebuffers.get(&fb) else {
        return GL_FRAMEBUFFER_UNSUPPORTED;
    };
    let imgs: Vec<_> = [f.color, f.depth, f.stencil]
        .into_iter()
        .filter(|a| *a != Attachment::None)
        .map(|a| attachment_image(o, a))
        .collect();
    if imgs.is_empty() {
        return GL_FRAMEBUFFER_INCOMPLETE_MISSING_ATTACHMENT;
    }
    if imgs.iter().any(|i| i.is_none()) {
        return GL_FRAMEBUFFER_INCOMPLETE_ATTACHMENT;
    }
    let first = imgs[0].as_ref().unwrap();
    if imgs
        .iter()
        .flatten()
        .any(|i| i.width != first.width || i.height != first.height)
    {
        return GL_FRAMEBUFFER_INCOMPLETE_DIMENSIONS;
    }
    GL_FRAMEBUFFER_COMPLETE
}

fn same(a: &Option<Arc<Texture>>, b: &Option<Arc<Texture>>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        _ => false,
    }
}

fn pass_color(p: &RenderPass) -> Option<Arc<Texture>> {
    p.colors
        .first()
        .and_then(|c| c.as_ref())
        .map(|c| c.texture.clone())
}

fn pass_depth(p: &RenderPass) -> Option<Arc<Texture>> {
    p.depth.as_ref().map(|d| d.texture.clone())
}

/// Runs the gathered draws.
pub(crate) fn flush(st: &mut State, _o: &mut Objects) {
    if let Some(p) = st.pending.take() {
        run_render(&p.pass);
    }
}

/// Lets the scheduler charge for the CPU rasteriser's work. Call with no
/// GL locks held.
pub(crate) fn account() {
    crate::sched::gpu(crate::metal::raster::take_fragments());
}

/// Runs the gathered draws if they read or write `t`, before the app
/// changes it.
pub(crate) fn flush_if_uses(st: &mut State, o: &mut Objects, t: &Arc<Texture>) {
    let Some(p) = &st.pending else {
        return;
    };
    let pass = &p.pass;
    let uses = same(&pass_color(pass), &Some(t.clone()))
        || same(&pass_depth(pass), &Some(t.clone()))
        || pass.draws.iter().any(|d| {
            d.state
                .fragment
                .textures
                .iter()
                .chain(d.state.vertex.textures.iter())
                .flatten()
                .any(|x| Arc::ptr_eq(x, t))
        });
    if uses {
        flush(st, o);
    }
}

/// The pending pass for the draw framebuffer's targets, started if need
/// be.
fn pending_for<'a>(st: &'a mut State, o: &mut Objects, t: &Targets) -> &'a mut RenderPass {
    let matches = st.pending.as_ref().is_some_and(|p| {
        same(&pass_color(&p.pass), &t.color) && same(&pass_depth(&p.pass), &t.depth)
    });
    if !matches {
        flush(st, o);
        let pass = RenderPass {
            label: format!("OpenGL ES framebuffer {}", st.draw_framebuffer),
            colors: match &t.color {
                Some(c) => vec![Some(ColorAttachment {
                    texture: c.clone(),
                    resolve: None,
                    load: 1,
                    store: 1,
                    clear: [0.0; 4],
                })],
                None => Vec::new(),
            },
            depth: t.depth.as_ref().map(|d| DepthAttachment {
                texture: d.clone(),
                load: 1,
                clear_depth: 1.0,
                clear_stencil: 0,
                stencil_load: 1,
            }),
            width: t.width as usize,
            height: t.height as usize,
            draws: Vec::new(),
        };
        st.pending = Some(Pending { pass });
    }
    &mut st.pending.as_mut().unwrap().pass
}

// ---- Clearing ------------------------------------------------------------------------

fn clear(st: &mut State, o: &mut Objects, mask: u32) {
    if mask & !(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT | GL_STENCIL_BUFFER_BIT) != 0 {
        return st.set_error(GL_INVALID_VALUE);
    }
    let Some(t) = targets(o, st.draw_framebuffer) else {
        return st.set_error(GL_INVALID_FRAMEBUFFER_OPERATION);
    };
    let (w, h) = (t.width as i32, t.height as i32);
    let rect = if st.enabled(GL_SCISSOR_TEST) {
        let [x, y, sw, sh] = st.scissor;
        [x.max(0), y.max(0), (x + sw).min(w), (y + sh).min(h)]
    } else {
        [0, 0, w, h]
    };
    let whole = rect == [0, 0, w, h];
    let color = mask & GL_COLOR_BUFFER_BIT != 0 && t.color.is_some();
    let depth = mask & GL_DEPTH_BUFFER_BIT != 0 && t.depth.as_ref().is_some_and(|d| d.has_depth());
    let stencil =
        mask & GL_STENCIL_BUFFER_BIT != 0 && t.depth.as_ref().is_some_and(|d| d.has_stencil());
    let full_color = st.color_mask == [true; 4];
    let full_depth = st.depth_mask;
    let full_stencil = st.stencil[0].writemask & 0xff == 0xff;
    let all_full =
        whole && (!color || full_color) && (!depth || full_depth) && (!stencil || full_stencil);
    let cc = st.clear_color.map(|c| c.clamp(0.0, 1.0));
    let cd = st.clear_depth.clamp(0.0, 1.0);
    let cs = st.clear_stencil as u8;
    if all_full {
        // As the pass's load actions, when nothing was drawn in it yet.
        if st
            .pending
            .as_ref()
            .is_some_and(|p| !p.pass.draws.is_empty())
        {
            flush(st, o);
        }
        let pass = pending_for(st, o, &t);
        if color {
            if let Some(Some(c)) = pass.colors.first_mut() {
                c.load = 2;
                c.clear = cc;
            }
        }
        if let Some(d) = &mut pass.depth {
            if depth {
                d.load = 2;
                d.clear_depth = cd;
            }
            if stencil {
                d.stencil_load = 2;
                d.clear_stencil = cs;
            }
        }
        return;
    }
    flush(st, o);
    let [x0, y0, x1, y1] = rect;
    if color {
        let c = t.color.as_ref().unwrap();
        let m = st.color_mask;
        for y in y0..y1 {
            for x in x0..x1 {
                let (x, y) = (x as usize, y as usize);
                let v = if m == [true; 4] {
                    cc
                } else {
                    let old = c.read(x, y);
                    std::array::from_fn(|i| if m[i] { cc[i] } else { old[i] })
                };
                c.write(x, y, v);
            }
        }
        c.changed();
    }
    if let Some(d) = &t.depth {
        let wm = st.stencil[0].writemask as u8;
        for y in y0..y1 {
            for x in x0..x1 {
                let (x, y) = (x as usize, y as usize);
                // SAFETY: inside the image.
                unsafe {
                    if depth && full_depth {
                        *d.depth_ptr(x, y) = cd;
                    }
                    if stencil {
                        let p = d.stencil_ptr(x, y);
                        *p = (*p & !wm) | (cs & wm);
                    }
                }
            }
        }
        d.changed();
    }
}

// ---- Drawing ------------------------------------------------------------------------

/// Reads indices from the element array buffer or app memory.
fn read_indices(st: &State, o: &Objects, ty: u32, count: usize, ptr: u64) -> Option<Vec<u32>> {
    let size = match ty {
        GL_UNSIGNED_BYTE => 1,
        GL_UNSIGNED_SHORT => 2,
        GL_UNSIGNED_INT => 4,
        _ => return None,
    };
    let vao = st.vao(o);
    let bytes: Vec<u8> = if vao.element_buffer != 0 {
        let b = o.buffers.get(&vao.element_buffer)?;
        let start = ptr as usize;
        let end = start + count * size;
        b.data.get(start..end.min(b.data.len()))?.to_vec()
    } else {
        super::read_slice(ptr, count * size)
    };
    Some(match size {
        1 => bytes.iter().map(|&b| b as u32).collect(),
        2 => bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| u16::from_le_bytes(c) as u32)
            .collect(),
        _ => bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&c| u32::from_le_bytes(c))
            .collect(),
    })
}

/// Vertex ids in Metal's primitive terms: the primitive type and ids.
fn assemble(mode: u32, ids: Vec<u32>) -> Option<(u64, Vec<u32>)> {
    Some(match mode {
        GL_POINTS => (0, ids),
        GL_LINES => (1, ids),
        GL_LINE_STRIP => (2, ids),
        GL_LINE_LOOP => {
            let mut v = ids;
            if let Some(&f) = v.first() {
                v.push(f);
            }
            (2, v)
        }
        GL_TRIANGLES => (3, ids),
        GL_TRIANGLE_STRIP => (4, ids),
        GL_TRIANGLE_FAN => {
            let mut v = Vec::with_capacity(ids.len().saturating_sub(2) * 3);
            for i in 1..ids.len().saturating_sub(1) {
                v.extend_from_slice(&[ids[0], ids[i], ids[i + 1]]);
            }
            (3, v)
        }
        _ => return None,
    })
}

fn component(ty: u32, normalized: bool, p: &[u8]) -> f32 {
    match ty {
        GL_FLOAT => f32::from_le_bytes(p[..4].try_into().unwrap()),
        GL_FIXED => i32::from_le_bytes(p[..4].try_into().unwrap()) as f32 / 65536.0,
        GL_HALF_FLOAT_OES | GL_HALF_FLOAT => mtex::half_to_f32(u16::from_le_bytes([p[0], p[1]])),
        GL_BYTE => {
            let v = p[0] as i8 as f32;
            if normalized {
                (v / 127.0).max(-1.0)
            } else {
                v
            }
        }
        GL_UNSIGNED_BYTE => {
            let v = p[0] as f32;
            if normalized {
                v / 255.0
            } else {
                v
            }
        }
        GL_SHORT => {
            let v = i16::from_le_bytes([p[0], p[1]]) as f32;
            if normalized {
                (v / 32767.0).max(-1.0)
            } else {
                v
            }
        }
        GL_UNSIGNED_SHORT => {
            let v = u16::from_le_bytes([p[0], p[1]]) as f32;
            if normalized {
                v / 65535.0
            } else {
                v
            }
        }
        GL_INT => {
            let v = i32::from_le_bytes(p[..4].try_into().unwrap()) as f32;
            if normalized {
                (v / i32::MAX as f32).max(-1.0)
            } else {
                v
            }
        }
        GL_UNSIGNED_INT => {
            let v = u32::from_le_bytes(p[..4].try_into().unwrap()) as f32;
            if normalized {
                v / u32::MAX as f32
            } else {
                v
            }
        }
        _ => 0.0,
    }
}

fn type_size(ty: u32) -> usize {
    match ty {
        GL_BYTE | GL_UNSIGNED_BYTE => 1,
        GL_SHORT | GL_UNSIGNED_SHORT | GL_HALF_FLOAT_OES | GL_HALF_FLOAT => 2,
        _ => 4,
    }
}

/// An attribute array's values for vertices `first..first + n`, as
/// float4s; `None` when it reads outside its buffer.
fn fetch(o: &Objects, a: &AttribArray, first: u32, n: usize) -> Option<Vec<[f32; 4]>> {
    let size = a.size.clamp(1, 4) as usize;
    let elem = type_size(a.ty);
    let stride = if a.stride > 0 {
        a.stride as usize
    } else {
        size * elem
    };
    let need = (first as usize + n.saturating_sub(1)) * stride + size * elem;
    let data: &[u8] = if a.buffer != 0 {
        let b = o.buffers.get(&a.buffer)?;
        let start = a.pointer as usize;
        if start + need > b.data.len() {
            return None;
        }
        &b.data[start..start + need]
    } else {
        if a.pointer == 0 {
            return None;
        }
        // SAFETY: the app's client-side array holds the vertices drawn.
        unsafe { std::slice::from_raw_parts(a.pointer as *const u8, need) }
    };
    let bgra = a.size == GL_BGRA_EXT as i32;
    let mut out = Vec::with_capacity(n);
    for v in 0..n {
        let base = (first as usize + v) * stride;
        let mut c = [0.0, 0.0, 0.0, 1.0];
        for (i, x) in c.iter_mut().enumerate().take(size) {
            let off = base + i * elem;
            *x = component(a.ty, a.normalized, &data[off..off + elem]);
        }
        if bgra {
            c.swap(0, 2);
        }
        out.push(c);
    }
    Some(out)
}

fn new_buffer<T: Copy>(items: &[T]) -> Arc<BufferMem> {
    let len = std::mem::size_of_val(items).max(16);
    let ptr = crate::mem::alloc(len);
    // SAFETY: a fresh allocation of `len` bytes.
    unsafe {
        std::ptr::write_bytes(ptr as *mut u8, 0, len);
        std::ptr::copy_nonoverlapping(
            items.as_ptr() as *const u8,
            ptr as *mut u8,
            std::mem::size_of_val(items),
        );
    }
    Arc::new(BufferMem {
        ptr,
        len,
        owned: true,
    })
}

fn blend_factor(f: u32) -> u64 {
    match f {
        GL_ZERO => 0,
        GL_ONE => 1,
        GL_SRC_COLOR => 2,
        GL_ONE_MINUS_SRC_COLOR => 3,
        GL_SRC_ALPHA => 4,
        GL_ONE_MINUS_SRC_ALPHA => 5,
        GL_DST_COLOR => 6,
        GL_ONE_MINUS_DST_COLOR => 7,
        GL_DST_ALPHA => 8,
        GL_ONE_MINUS_DST_ALPHA => 9,
        GL_SRC_ALPHA_SATURATE => 10,
        GL_CONSTANT_COLOR => 11,
        GL_ONE_MINUS_CONSTANT_COLOR => 12,
        GL_CONSTANT_ALPHA => 13,
        GL_ONE_MINUS_CONSTANT_ALPHA => 14,
        _ => 1,
    }
}

fn blend_op(e: u32) -> u64 {
    match e {
        GL_FUNC_SUBTRACT => 1,
        GL_FUNC_REVERSE_SUBTRACT => 2,
        GL_MIN_EXT => 3,
        GL_MAX_EXT => 4,
        _ => 0,
    }
}

fn compare(f: u32) -> u64 {
    (f.wrapping_sub(GL_NEVER) as u64).min(7)
}

fn stencil_op(op: u32) -> u64 {
    match op {
        GL_ZERO => 1,
        GL_REPLACE => 2,
        GL_INCR => 3,
        GL_DECR => 4,
        GL_INVERT => 5,
        GL_INCR_WRAP => 6,
        GL_DECR_WRAP => 7,
        _ => 0,
    }
}

fn depth_stencil(st: &State) -> DepthStencil {
    let depth_test = st.enabled(GL_DEPTH_TEST);
    let face = |s: &super::StencilState| {
        if st.enabled(GL_STENCIL_TEST) {
            StencilFace {
                compare: compare(s.func),
                fail: stencil_op(s.fail),
                depth_fail: stencil_op(s.zfail),
                pass: stencil_op(s.zpass),
                read_mask: s.mask & 0xff,
                write_mask: s.writemask & 0xff,
            }
        } else {
            StencilFace::default()
        }
    };
    DepthStencil {
        depth_compare: if depth_test {
            compare(st.depth_func)
        } else {
            7
        },
        depth_write: depth_test && st.depth_mask,
        front: face(&st.stencil[0]),
        back: face(&st.stencil[1]),
    }
}

/// The program a draw runs: its code, uniform values and sampler units.
pub(crate) struct DrawProgram {
    pub linked: Arc<Linked>,
    pub uniforms: Vec<u8>,
    pub sampler_units: Vec<i32>,
    /// Whether attribute `n` is generic array `n` (ES 2.0); otherwise the
    /// fixed-function arrays, with constants from the ES 1.1 state.
    pub es1: bool,
}

fn black_texture() -> Arc<Texture> {
    let t = super::pixels::new_texture(1, 1, mtex::RGBA8_UNORM);
    t.write(0, 0, [0.0, 0.0, 0.0, 1.0]);
    Arc::new(t)
}

/// Records a draw of `ids` (vertex numbers) as `mode`.
fn draw(st: &mut State, o: &mut Objects, mode: u32, ids: Vec<u32>, instances: usize) {
    if instances == 0 || ids.is_empty() {
        return;
    }
    let prog = if st.api == 1 {
        super::es1::program(st, o)
    } else {
        o.programs.get(&st.program).and_then(|p| {
            Some(DrawProgram {
                linked: p.linked.clone()?,
                uniforms: p.uniforms.clone(),
                sampler_units: p.sampler_units.clone(),
                es1: false,
            })
        })
    };
    let Some(prog) = prog else {
        return;
    };
    let Some(t) = targets(o, st.draw_framebuffer) else {
        return st.set_error(GL_INVALID_FRAMEBUFFER_OPERATION);
    };
    if st.enabled(GL_CULL_FACE) && st.cull_mode == GL_FRONT_AND_BACK && mode >= GL_TRIANGLES {
        return;
    }
    let Some((primitive, ids)) = assemble(mode, ids) else {
        return st.set_error(GL_INVALID_ENUM);
    };
    let min = *ids.iter().min().unwrap();
    let max = *ids.iter().max().unwrap();
    let n = (max - min) as usize + 1;
    if n > 1 << 24 {
        return st.set_error(GL_OUT_OF_MEMORY);
    }
    // GPUs draw points one pixel wide, so points become instanced quads:
    // each attribute steps once a point, and a corner attribute moves the
    // quad's six vertices out by the point size.
    let quads = if primitive == 0 && instances == 1 {
        prog.linked.point_quads()
    } else {
        None
    };
    let mut vertex = Stage::default();
    let mut attributes = [None; 31];
    let mut layouts = [Layout::default(); 31];
    let vao = st.vao(o).clone();
    for a in &prog.linked.info.attributes {
        let columns = match a.ty {
            cerise_air::glsl::Ty::Mat(c, _) => c as u32,
            _ => 1,
        };
        for c in 0..columns {
            let loc = (a.location + c) as usize;
            // ES 1.1's fixed-function shaders number the client arrays from 0.
            let slot = if prog.es1 {
                loc + super::ES1_VERTEX
            } else {
                loc
            };
            if slot >= super::ARRAYS {
                continue;
            }
            let array = vao.arrays[slot];
            let mut values = if array.enabled {
                match fetch(o, &array, min, n) {
                    Some(v) => v,
                    None => return st.set_error(GL_INVALID_OPERATION),
                }
            } else {
                let k = if prog.es1 {
                    super::es1::constant(st, slot)
                } else if loc < MAX_ATTRIBS {
                    st.current_attrib[loc]
                } else {
                    [0.0, 0.0, 0.0, 1.0]
                };
                vec![k; n]
            };
            if quads.is_some() {
                values = ids.iter().map(|&i| values[(i - min) as usize]).collect();
            }
            vertex.buffers[loc] = Some(Bound {
                mem: new_buffer(&values),
                offset: 0,
            });
            attributes[loc] = Some(Attribute {
                format: 31,
                offset: 0,
                buffer: loc as u64,
            });
            layouts[loc] = Layout {
                stride: 16,
                step: if quads.is_some() { 2 } else { 1 },
                rate: 1,
            };
        }
    }
    if let Some((_, corner)) = &quads {
        // A pixel, in clip space over w, is 2 / the viewport's size; the
        // corners are half the point size out.
        let (pw, ph) = (
            1.0 / st.viewport[2].max(1) as f32,
            1.0 / st.viewport[3].max(1) as f32,
        );
        let corners: Vec<[f32; 4]> = [
            [-1.0, -1.0],
            [1.0, -1.0],
            [-1.0, 1.0],
            [-1.0, 1.0],
            [1.0, -1.0],
            [1.0, 1.0],
        ]
        .into_iter()
        .map(|[x, y]| [x, y, pw, ph])
        .collect();
        let loc = *corner as usize;
        vertex.buffers[loc] = Some(Bound {
            mem: new_buffer(&corners),
            offset: 0,
        });
        attributes[loc] = Some(Attribute {
            format: 31,
            offset: 0,
            buffer: loc as u64,
        });
        layouts[loc] = Layout {
            stride: 16,
            step: 1,
            rate: 1,
        };
    }
    let uniforms = Bound {
        mem: new_buffer(&prog.uniforms),
        offset: 0,
    };
    let slot = cerise_air::glsl::UNIFORM_SLOT as usize;
    vertex.buffers[slot] = Some(uniforms.clone());
    let mut fragment = Stage::default();
    fragment.buffers[slot] = Some(uniforms);
    for (k, &unit) in prog.sampler_units.iter().enumerate().take(16) {
        let tex = st
            .units
            .get(unit.max(0) as usize)
            .and_then(|u| o.textures.get(&u.texture_2d));
        let (image, sampler) =
            match tex.and_then(|t| Some((t.image.clone()?, super::pixels::sampler(t)))) {
                Some(x) => x,
                None => (
                    black_texture(),
                    crate::metal::Sampler {
                        min_linear: false,
                        mag_linear: false,
                        address: [0, 0],
                        normalized: true,
                    },
                ),
            };
        for s in [&mut vertex, &mut fragment] {
            s.textures[k] = Some(image.clone());
            s.samplers[k] = Some(sampler);
        }
    }
    let rebased: Vec<u32> = ids.iter().map(|&i| i - min).collect();
    let index = Index {
        kind: 1,
        mem: new_buffer(&rebased),
        offset: 0,
    };
    let blending = st.enabled(GL_BLEND);
    let m = st.color_mask;
    let color = ColorTarget {
        blending,
        src_rgb: blend_factor(st.blend_src[0]),
        dst_rgb: blend_factor(st.blend_dst[0]),
        op_rgb: blend_op(st.blend_eq[0]),
        src_alpha: blend_factor(st.blend_src[1]),
        dst_alpha: blend_factor(st.blend_dst[1]),
        op_alpha: blend_op(st.blend_eq[1]),
        write_mask: (m[0] as u64) << 3 | (m[1] as u64) << 2 | (m[2] as u64) << 1 | m[3] as u64,
    };
    let mut colors = [ColorTarget::default(); 8];
    colors[0] = color;
    let linked = quads.as_ref().map_or(&prog.linked, |q| &q.0);
    let pipeline = Arc::new(Pipeline {
        label: "OpenGL ES".into(),
        vertex: Some(linked.vertex.clone()),
        fragment: Some(linked.fragment.clone()),
        vertex_name: linked.info.vertex.clone(),
        fragment_name: linked.info.fragment.clone(),
        colors,
        attributes,
        layouts,
    });
    let [vx, vy, vw, vh] = st.viewport;
    let scissor = st.enabled(GL_SCISSOR_TEST).then(|| {
        let [x, y, w, h] = st.scissor;
        let x0 = x.clamp(0, t.width as i32) as usize;
        let y0 = y.clamp(0, t.height as i32) as usize;
        let x1 = (x + w.max(0)).clamp(0, t.width as i32) as usize;
        let y1 = (y + h.max(0)).clamp(0, t.height as i32) as usize;
        [x0, y0, x1 - x0, y1 - y0]
    });
    if scissor.is_some_and(|s| s[2] == 0 || s[3] == 0) {
        return;
    }
    let cull = if st.enabled(GL_CULL_FACE) {
        if st.cull_mode == GL_FRONT {
            1
        } else {
            2
        }
    } else {
        0
    };
    // Rows are stored bottom-up, so what GL sees as counter-clockwise is
    // clockwise to Metal.
    let winding = if st.front_face == GL_CCW { 0 } else { 1 };
    let state = Arc::new(DrawState {
        pipeline: Some(pipeline),
        depth_stencil: depth_stencil(st),
        vertex,
        fragment,
        viewport: [
            vx as f64,
            vy as f64,
            vw as f64,
            vh as f64,
            st.depth_range[0] as f64,
            st.depth_range[1] as f64,
        ],
        scissor,
        stencil_ref: [
            st.stencil[0].reference as u32 & 0xff,
            st.stencil[1].reference as u32 & 0xff,
        ],
        cull,
        winding,
        blend_color: st.blend_color,
    });
    let pass = pending_for(st, o, &t);
    pass.draws.push(if quads.is_some() {
        Draw {
            state,
            primitive: 3,
            start: 0,
            count: 6,
            instances: rebased.len(),
            base_instance: 0,
            base_vertex: 0,
            index: None,
        }
    } else {
        Draw {
            state,
            primitive,
            start: 0,
            count: rebased.len(),
            instances,
            base_instance: 0,
            base_vertex: 0,
            index: Some(index),
        }
    });
}

/// Records a draw of vertices `ids` (for `glDrawTexOES`).
pub(crate) fn draw_ids(st: &mut State, o: &mut Objects, mode: u32, ids: Vec<u32>) {
    draw(st, o, mode, ids, 1);
}

fn draw_arrays(m: &mut dyn Machine) -> Result<()> {
    let (mode, first, count) = (uint(m, 0), int(m, 1), int(m, 2));
    draw_arrays_n(mode, first, count, 1);
    Ok(())
}

fn draw_arrays_n(mode: u32, first: i32, count: i32, instances: i32) {
    with_gl((), |st, o| {
        if first < 0 || count < 0 || instances < 0 {
            return st.set_error(GL_INVALID_VALUE);
        }
        let ids = (first as u32..(first + count) as u32).collect();
        draw(st, o, mode, ids, instances as usize);
    });
}

fn draw_elements(m: &mut dyn Machine) -> Result<()> {
    let (mode, count, ty, ptr) = (uint(m, 0), int(m, 1), uint(m, 2), m.x(3));
    draw_elements_n(mode, count, ty, ptr, 1);
    Ok(())
}

fn draw_elements_n(mode: u32, count: i32, ty: u32, ptr: u64, instances: i32) {
    with_gl((), |st, o| {
        if count < 0 || instances < 0 {
            return st.set_error(GL_INVALID_VALUE);
        }
        let Some(ids) = read_indices(st, o, ty, count as usize, ptr) else {
            return st.set_error(GL_INVALID_ENUM);
        };
        draw(st, o, mode, ids, instances as usize);
    });
}

// ---- Presentation ----------------------------------------------------------------------

/// `-[EAGLContext renderbufferStorage:fromDrawable:]`: storage the size of
/// the layer, in pixels.
pub(crate) fn storage_from_layer(
    m: &mut dyn Machine,
    ctx: Id,
    target: u32,
    layer: Id,
) -> Result<bool> {
    let Some(ctx) = context_of(ctx) else {
        return Ok(false);
    };
    if target != GL_RENDERBUFFER {
        return Ok(false);
    }
    let (w, h) = if layer != 0 {
        let (w, h) = crate::quartzcore::layer::bounds_size(layer);
        let scale = crate::foundation::props::get_f64(layer, "contentsScale").max(1.0);
        ((w * scale).round() as u32, (h * scale).round() as u32)
    } else {
        (0, 0)
    };
    let old = with_context(&ctx, |st, o| {
        let rb = st.renderbuffer;
        let r = o.renderbuffers.get_mut(&rb)?;
        r.image = (layer != 0).then(|| {
            Arc::new(super::pixels::new_texture(
                w.max(1),
                h.max(1),
                mtex::RGBA8_UNORM,
            ))
        });
        r.internal_format = GL_RGBA8_OES;
        r.samples = 0;
        r.layer = layer;
        Some(std::mem::take(&mut r.surface))
    });
    match old {
        Some(s) => {
            if s != 0 {
                objc::release(m, s)?;
            }
            Ok(true)
        }
        None => Ok(false),
    }
}

/// `-[EAGLContext presentRenderbuffer:]`: shows the bound renderbuffer on
/// its layer, the right way up.
pub(crate) fn present(m: &mut dyn Machine, ctx: Id) -> Result<bool> {
    let Some(ctx) = context_of(ctx) else {
        return Ok(false);
    };
    let shown = with_context(&ctx, |st, o| {
        flush(st, o);
        let rb = st.renderbuffer;
        let r = o.renderbuffers.get_mut(&rb)?;
        let image = r.image.clone()?;
        if r.layer == 0 {
            return None;
        }
        let (w, h) = (image.width, image.height);
        let mut old = 0;
        let fits = crate::metal::surface::backing_of(r.surface)
            .is_some_and(|(_, bpr)| bpr == w as usize * 4)
            && crate::objc::is_live(r.surface);
        if r.surface == 0 || !fits {
            old = r.surface;
            r.surface = crate::metal::surface::new_surface(
                w,
                h,
                w as usize * 4,
                u32::from_be_bytes(*b"RGBA"),
                0,
            );
        }
        let (backing, bpr) = crate::metal::surface::backing_of(r.surface)?;
        // An opaque layer shows colour only: alpha that blending left
        // below 1 doesn't let what's behind it through.
        let opaque = crate::foundation::props::get(r.layer, "isOpaque") != 0;
        for y in 0..h as usize {
            // SAFETY: rows of the image and of the surface, which is as big.
            unsafe {
                let src = image.row(y);
                let dst = std::slice::from_raw_parts_mut(
                    (backing.ptr as usize + (h as usize - 1 - y) * bpr) as *mut u8,
                    w as usize * 4,
                );
                dst.copy_from_slice(&src[..w as usize * 4]);
                if opaque {
                    for px in dst.as_chunks_mut::<4>().0 {
                        px[3] = 255;
                    }
                }
            }
        }
        backing.changed();
        crate::metal::surface::touched(r.surface);
        Some((r.layer, r.surface, old))
    });
    account();
    let Some((layer, surface, old)) = shown else {
        return Ok(false);
    };
    objc::send(m, layer, "setContents:", &[surface])?;
    if old != 0 {
        objc::release(m, old)?;
    }
    Ok(true)
}

fn resolve_multisample(_: &mut dyn Machine) -> Result<()> {
    with_gl((), |st, o| {
        flush(st, o);
        let (Some(src), Some(dst)) = (
            targets(o, st.read_framebuffer).and_then(|t| t.color),
            targets(o, st.draw_framebuffer).and_then(|t| t.color),
        ) else {
            return st.set_error(GL_INVALID_OPERATION);
        };
        if !Arc::ptr_eq(&src, &dst) {
            super::pixels::copy_rect(&src, 0, 0, &dst, 0, 0, src.width as i32, src.height as i32);
        }
    });
    Ok(())
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_glClear", |m| {
            let mask = uint(m, 0);
            with_gl((), |st, o| clear(st, o, mask));
            Ok(())
        }),
        ("_glDrawArrays", |m| {
            draw_arrays(m)?;
            Ok(())
        }),
        ("_glDrawElements", draw_elements),
        ("_glDrawArraysInstancedEXT", |m| {
            let (mode, first, count, n) = (uint(m, 0), int(m, 1), int(m, 2), int(m, 3));
            draw_arrays_n(mode, first, count, n);
            Ok(())
        }),
        ("_glDrawElementsInstancedEXT", |m| {
            let (mode, count, ty, ptr, n) = (uint(m, 0), int(m, 1), uint(m, 2), m.x(3), int(m, 4));
            draw_elements_n(mode, count, ty, ptr, n);
            Ok(())
        }),
        ("_glFlush", |_| {
            super::eagl::flush_current();
            Ok(())
        }),
        ("_glFinish", |_| {
            super::eagl::flush_current();
            Ok(())
        }),
        ("_glResolveMultisampleFramebufferAPPLE", resolve_multisample),
        ("_glDiscardFramebufferEXT", |_| Ok(())),
    ]
}
