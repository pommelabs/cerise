//! The rasterizer: runs a render pass's draws on the CPU.
//!
//! Each draw runs its vertex function on its vertices, assembles
//! triangles, and fills the pixels whose centres they cover (with the
//! usual top-left rule), interpolating the vertex outputs
//! perspective-correctly. Each covered pixel goes through the depth and
//! stencil tests, the fragment function and blending, as on a GPU. One
//! sample per pixel: multisample targets get no antialiasing.

use super::air::{FragmentRunner, StageTextures, VertexRunner};
use super::command::{Draw, DrawState, RenderPass};
use super::shaders::{FragmentIn, VertexIn, VertexOut, MAX_VARYINGS};
use super::texture::Texture;
use super::{trace, ColorTarget, StencilFace};

thread_local! {
    /// Fragments shaded on this thread, for [`take_fragments`].
    static FRAGMENTS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The fragments this thread has shaded since the last call.
pub(crate) fn take_fragments() -> u64 {
    FRAGMENTS.with(|f| f.replace(0))
}

pub(crate) fn run(pass: &RenderPass) {
    // Load actions: 2 is clear.
    for c in pass.colors.iter().flatten() {
        if c.load == 2 {
            clear(&c.texture, c.clear);
        }
    }
    if let Some(d) = &pass.depth {
        let t = &d.texture;
        let clear_depth = d.load == 2 && t.has_depth();
        let clear_stencil = d.stencil_load == 2 && t.has_stencil();
        if clear_depth || clear_stencil {
            for y in 0..t.height as usize {
                for x in 0..t.width as usize {
                    // SAFETY: (x, y) is inside the texture.
                    unsafe {
                        if clear_depth {
                            *t.depth_ptr(x, y) = d.clear_depth;
                        }
                        if clear_stencil {
                            *t.stencil_ptr(x, y) = d.clear_stencil;
                        }
                    }
                }
            }
        }
    }
    for draw in &pass.draws {
        run_draw(pass, draw);
    }
    // Store actions 2 and 3 resolve multisample attachments.
    for c in pass.colors.iter().flatten() {
        if let (Some(r), 2 | 3) = (&c.resolve, c.store) {
            r.copy_from(
                &c.texture,
                0,
                0,
                c.texture.width as usize,
                c.texture.height as usize,
                0,
                0,
            );
            r.changed();
            super::surface::touched(r.iosurface);
        }
        c.texture.changed();
        super::surface::touched(c.texture.iosurface);
    }
    if let Some(d) = &pass.depth {
        d.texture.changed();
    }
}

fn clear(t: &Texture, c: [f32; 4]) {
    let bpp = t.bpp();
    let mut px = vec![0u8; bpp];
    super::texture::store(t.format, c, &mut px);
    for y in 0..t.height as usize {
        // SAFETY: y is a row of the texture.
        let row = unsafe { t.row(y) };
        for p in row.chunks_exact_mut(bpp) {
            p.copy_from_slice(&px);
        }
    }
}

/// A vertex after the vertex function, in window coordinates.
#[derive(Clone)]
struct Vert {
    x: f32,
    y: f32,
    z: f32,
    /// 1 / w, for perspective-correct interpolation.
    inv_w: f32,
    out: VertexOut,
}

fn run_draw(pass: &RenderPass, draw: &Draw) {
    let state = &*draw.state;
    let Some(pipeline) = state.pipeline.as_deref() else {
        return;
    };
    trace!(
        "draw {:?} {} + {}: {} vertices x {} (primitive {})",
        pipeline.label,
        pipeline.vertex_name,
        pipeline.fragment_name,
        draw.count,
        draw.instances,
        draw.primitive
    );
    if super::tracing() {
        let bound = |st: &super::command::Stage| -> Vec<usize> {
            (0..st.buffers.len())
                .filter(|&i| st.buffers[i].is_some())
                .collect()
        };
        trace!(
            "  vertex buffers {:?}, fragment buffers {:?} {:?}, textures {:?}",
            bound(&state.vertex),
            bound(&state.fragment),
            super::shaders::floats::<8>(&state.fragment, 0, 0),
            (0..state.fragment.textures.len())
                .filter(|&i| state.fragment.textures[i].is_some())
                .collect::<Vec<_>>()
        );
    }
    let (Some(vs), Some(fs)) = (&pipeline.vertex, &pipeline.fragment) else {
        return;
    };
    // Points (0), lines (1), line strips (2), triangles (3) and
    // triangle strips (4).
    if draw.primitive > 4 {
        trace!("skipping primitive type {}", draw.primitive);
        return;
    }
    // Vertex indices, with strips' restart index splitting them.
    let ids: Vec<Option<usize>> = match &draw.index {
        None => (0..draw.count).map(|i| Some(draw.start + i)).collect(),
        Some(ix) => {
            let size = if ix.kind == 0 { 2 } else { 4 };
            let available = ix.mem.len.saturating_sub(ix.offset) / size;
            (0..draw.count.min(available))
                .map(|i| {
                    let p = ix.mem.ptr + (ix.offset + i * size) as u64;
                    // SAFETY: in bounds of the index buffer.
                    let (v, restart) = unsafe {
                        if size == 2 {
                            let v = crate::mem::read::<u16>(p);
                            (v as u64, v == 0xffff)
                        } else {
                            let v = crate::mem::read::<u32>(p);
                            (v as u64, v == 0xffff_ffff)
                        }
                    };
                    (!restart).then(|| (v as i64 + draw.base_vertex).max(0) as usize)
                })
                .collect()
        }
    };
    // The shaders keep their state, such as their buffers, for the draw.
    let (vertex_textures, fragment_textures) =
        (StageTextures(&state.vertex), StageTextures(&state.fragment));
    let Some(mut vertex_runner) = VertexRunner::new(vs, &state.vertex, &vertex_textures) else {
        return;
    };
    let Some(mut fragment_runner) = FragmentRunner::new(fs, &state.fragment, &fragment_textures)
    else {
        return;
    };
    let neighbours = fs.derivatives;
    let mut fragment_fn = |input: &FragmentIn| {
        FRAGMENTS.with(|f| f.set(f.get() + 1));
        fragment_runner.run(input)
    };
    let vp = state.viewport;
    for instance in draw.base_instance..draw.base_instance + draw.instances {
        let mut cache: std::collections::HashMap<usize, Option<Vert>> = Default::default();
        let mut shade = |id: usize| -> Option<Vert> {
            cache
                .entry(id)
                .or_insert_with(|| {
                    let input = VertexIn {
                        stage: &state.vertex,
                        pipeline,
                        vertex_id: id,
                        instance_id: instance,
                    };
                    let mut out = VertexOut::default();
                    vertex_runner.run(&input, &mut out);
                    let [x, y, z, w] = out.position;
                    if w <= 1e-6 {
                        return None;
                    }
                    let (nx, ny, nz) = (x / w, y / w, z / w);
                    Some(Vert {
                        x: ((nx + 1.0) * 0.5 * vp[2] as f32) + vp[0] as f32,
                        y: ((1.0 - ny) * 0.5 * vp[3] as f32) + vp[1] as f32,
                        z: nz * (vp[5] - vp[4]) as f32 + vp[4] as f32,
                        inv_w: 1.0 / w,
                        out,
                    })
                })
                .clone()
        };
        let mut fragment = |kind: Kind, v: [&Vert; 3]| {
            triangle(pass, state, &mut fragment_fn, neighbours, kind, v);
        };
        if draw.primitive == 0 {
            for id in ids.iter().flatten() {
                if let Some(a) = shade(*id) {
                    point(&a, &mut fragment);
                }
            }
            continue;
        }
        if draw.primitive <= 2 {
            let mut seg = |a: usize, b: usize| {
                if let (Some(a), Some(b)) = (shade(a), shade(b)) {
                    line(&a, &b, &mut fragment);
                }
            };
            if draw.primitive == 1 {
                for l in ids.as_chunks::<2>().0 {
                    if let [Some(a), Some(b)] = *l {
                        seg(a, b);
                    }
                }
            } else {
                for run in ids.split(|i| i.is_none()) {
                    for w in run.windows(2) {
                        seg(w[0].unwrap(), w[1].unwrap());
                    }
                }
            }
            continue;
        }
        let mut tri = |a: usize, b: usize, c: usize| {
            if let (Some(a), Some(b), Some(c)) = (shade(a), shade(b), shade(c)) {
                fragment(Kind::Triangle, [&a, &b, &c]);
            }
        };
        if draw.primitive == 3 {
            for t in ids.as_chunks::<3>().0 {
                if let [Some(a), Some(b), Some(c)] = *t {
                    tri(a, b, c);
                }
            }
        } else {
            // Strips: consecutive runs between restarts.
            for run in ids.split(|i| i.is_none()) {
                for i in 0..run.len().saturating_sub(2) {
                    let (a, b, c) = (run[i].unwrap(), run[i + 1].unwrap(), run[i + 2].unwrap());
                    if i % 2 == 0 {
                        tri(a, b, c);
                    } else {
                        tri(b, a, c);
                    }
                }
            }
        }
    }
}

fn compare(func: u64, a: f32, b: f32) -> bool {
    match func {
        0 => false,
        1 => a < b,
        2 => a == b,
        3 => a <= b,
        4 => a > b,
        5 => a != b,
        6 => a >= b,
        _ => true,
    }
}

fn stencil_op(op: u64, cur: u8, reference: u8) -> u8 {
    match op {
        1 => 0,
        2 => reference,
        3 => cur.saturating_add(1),
        4 => cur.saturating_sub(1),
        5 => !cur,
        6 => cur.wrapping_add(1),
        7 => cur.wrapping_sub(1),
        _ => cur,
    }
}

fn apply_stencil(ptr: *mut u8, face: &StencilFace, op: u64, reference: u8) {
    // SAFETY: the caller passes a pixel's stencil byte.
    unsafe {
        let cur = *ptr;
        let new = stencil_op(op, cur, reference);
        let mask = face.write_mask as u8;
        *ptr = (cur & !mask) | (new & mask);
    }
}

fn factor(f: u64, src: [f32; 4], dst: [f32; 4], k: [f32; 4], alpha: bool) -> [f32; 4] {
    let one = [1.0; 4];
    let sub = |v: [f32; 4]| v.map(|x| 1.0 - x);
    let splat = |x: f32| [x; 4];
    let r = match f {
        0 => [0.0; 4],
        1 => one,
        2 => src,
        3 => sub(src),
        4 => splat(src[3]),
        5 => splat(1.0 - src[3]),
        6 => dst,
        7 => sub(dst),
        8 => splat(dst[3]),
        9 => splat(1.0 - dst[3]),
        10 => {
            let s = src[3].min(1.0 - dst[3]);
            [s, s, s, 1.0]
        }
        11 => k,
        12 => sub(k),
        13 => splat(k[3]),
        14 => splat(1.0 - k[3]),
        _ => one,
    };
    if alpha {
        splat(r[3])
    } else {
        r
    }
}

fn blend(t: &ColorTarget, src: [f32; 4], dst: [f32; 4], k: [f32; 4]) -> [f32; 4] {
    if !t.blending {
        return src;
    }
    let sf = factor(t.src_rgb, src, dst, k, false);
    let df = factor(t.dst_rgb, src, dst, k, false);
    let sa = factor(t.src_alpha, src, dst, k, true)[3];
    let da = factor(t.dst_alpha, src, dst, k, true)[3];
    let op = |o: u64, s: f32, d: f32, fs: f32, fd: f32| match o {
        1 => s * fs - d * fd,
        2 => d * fd - s * fs,
        3 => s.min(d),
        4 => s.max(d),
        _ => s * fs + d * fd,
    };
    [
        op(t.op_rgb, src[0], dst[0], sf[0], df[0]),
        op(t.op_rgb, src[1], dst[1], sf[1], df[1]),
        op(t.op_rgb, src[2], dst[2], sf[2], df[2]),
        op(t.op_alpha, src[3], dst[3], sa, da),
    ]
}

/// What a triangle being rasterised is part of.
#[derive(Clone, Copy)]
enum Kind {
    Triangle,
    /// A point's square: its left and top edges and its size.
    Point([f32; 3]),
    /// A line's quad.
    Line,
}

/// A point: a square `[[point_size]]` pixels wide, as two triangles.
fn point(a: &Vert, fragment: &mut dyn FnMut(Kind, [&Vert; 3])) {
    let size = a.out.point_size.clamp(1.0, 511.0);
    let (left, top) = (a.x - size / 2.0, a.y - size / 2.0);
    let corner = |dx: f32, dy: f32| Vert {
        x: left + dx,
        y: top + dy,
        ..a.clone()
    };
    let (tl, tr, bl, br) = (
        corner(0.0, 0.0),
        corner(size, 0.0),
        corner(0.0, size),
        corner(size, size),
    );
    let kind = Kind::Point([left, top, size]);
    fragment(kind, [&tl, &tr, &bl]);
    fragment(kind, [&bl, &tr, &br]);
}

/// A line: a quad one pixel wide along it, as two triangles.
fn line(a: &Vert, b: &Vert, fragment: &mut dyn FnMut(Kind, [&Vert; 3])) {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len = (dx * dx + dy * dy).sqrt();
    if len == 0.0 {
        return;
    }
    let (nx, ny) = (-dy / len * 0.5, dx / len * 0.5);
    let at = |v: &Vert, s: f32| Vert {
        x: v.x + nx * s,
        y: v.y + ny * s,
        ..v.clone()
    };
    let (a0, a1, b0, b1) = (at(a, 1.0), at(a, -1.0), at(b, 1.0), at(b, -1.0));
    fragment(Kind::Line, [&a0, &a1, &b0]);
    fragment(Kind::Line, [&b0, &a1, &b1]);
}

fn triangle(
    pass: &RenderPass,
    state: &DrawState,
    fragment_fn: &mut dyn FnMut(&FragmentIn) -> Option<[f32; 4]>,
    neighbours: bool,
    kind: Kind,
    v: [&Vert; 3],
) {
    let pipeline = state.pipeline.as_deref().unwrap();
    let (x0, y0) = (v[0].x as f64, v[0].y as f64);
    let (x1, y1) = (v[1].x as f64, v[1].y as f64);
    let (x2, y2) = (v[2].x as f64, v[2].y as f64);
    // Twice the signed area in window coordinates (y down).
    let area = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0);
    if area == 0.0 || !area.is_finite() {
        return;
    }
    // With y down, a positive area is clockwise on screen.
    let clockwise = area > 0.0;
    let front = if state.winding == 0 {
        clockwise
    } else {
        !clockwise
    };
    // Points and lines face the front and aren't culled.
    let front = match kind {
        Kind::Triangle => {
            match state.cull {
                1 if front => return,
                2 if !front => return,
                _ => {}
            }
            front
        }
        _ => true,
    };
    // Bounds: the target, the scissor rectangle and the triangle.
    let (mut bx0, mut by0) = (0.0f64, 0.0f64);
    let (mut bx1, mut by1) = (pass.width as f64, pass.height as f64);
    if let Some([sx, sy, sw, sh]) = state.scissor {
        bx0 = bx0.max(sx as f64);
        by0 = by0.max(sy as f64);
        bx1 = bx1.min((sx + sw) as f64);
        by1 = by1.min((sy + sh) as f64);
    }
    let min_x = x0.min(x1).min(x2).floor().max(bx0) as i64;
    let max_x = x0.max(x1).max(x2).ceil().min(bx1) as i64;
    let min_y = y0.min(y1).min(y2).floor().max(by0) as i64;
    let max_y = y0.max(y1).max(y2).ceil().min(by1) as i64;
    if min_x >= max_x || min_y >= max_y {
        return;
    }
    // Edge functions, oriented so inside is positive.
    let s = if clockwise { 1.0 } else { -1.0 };
    let edge = |ax: f64, ay: f64, bx: f64, by: f64| {
        let (a, b) = (s * (ay - by), s * (bx - ax));
        let c = -(a * ax + b * ay);
        // Top-left rule: pixels exactly on a top or left edge are in.
        let top_left = a > 0.0 || (a == 0.0 && b > 0.0);
        (a, b, c, top_left)
    };
    let e0 = edge(x1, y1, x2, y2);
    let e1 = edge(x2, y2, x0, y0);
    let e2 = edge(x0, y0, x1, y1);
    let total = s * area;
    let n = v[0]
        .out
        .count
        .max(v[1].out.count)
        .max(v[2].out.count)
        .min(MAX_VARYINGS);
    let color = pass.colors.first().and_then(|c| c.as_ref());
    let target = pipeline.colors[0];
    let depth = pass.depth.as_ref().map(|d| &d.texture);
    let ds = &state.depth_stencil;
    let face = if front { &ds.front } else { &ds.back };
    let reference = state.stencil_ref[if front { 0 } else { 1 }] as u8;
    let use_stencil = depth.is_some_and(|d| d.has_stencil());
    let use_depth = depth.is_some_and(|d| d.has_depth());
    let mut varyings = [0.0f32; MAX_VARYINGS];
    let (mut right, mut below) = ([0.0f32; MAX_VARYINGS], [0.0f32; MAX_VARYINGS]);
    // The varyings at any point, perspective-correct.
    let interpolate = |cx: f64, cy: f64, out: &mut [f32]| {
        let w0 = e0.0 * cx + e0.1 * cy + e0.2;
        let w1 = e1.0 * cx + e1.1 * cy + e1.2;
        let w2 = e2.0 * cx + e2.1 * cy + e2.2;
        let (p0, p1, p2) = (
            (w0 / total) as f32 * v[0].inv_w,
            (w1 / total) as f32 * v[1].inv_w,
            (w2 / total) as f32 * v[2].inv_w,
        );
        let sum = p0 + p1 + p2;
        let (p0, p1, p2) = (p0 / sum, p1 / sum, p2 / sum);
        for (i, o) in out.iter_mut().enumerate().take(n) {
            *o = p0 * v[0].out.v[i] + p1 * v[1].out.v[i] + p2 * v[2].out.v[i];
        }
    };
    for py in min_y..max_y {
        let cy = py as f64 + 0.5;
        for px in min_x..max_x {
            let cx = px as f64 + 0.5;
            let w0 = e0.0 * cx + e0.1 * cy + e0.2;
            let w1 = e1.0 * cx + e1.1 * cy + e1.2;
            let w2 = e2.0 * cx + e2.1 * cy + e2.2;
            let inside = |w: f64, tl: bool| w > 0.0 || (w == 0.0 && tl);
            if !(inside(w0, e0.3) && inside(w1, e1.3) && inside(w2, e2.3)) {
                continue;
            }
            let (l0, l1, l2) = (
                (w0 / total) as f32,
                (w1 / total) as f32,
                (w2 / total) as f32,
            );
            let z = l0 * v[0].z + l1 * v[1].z + l2 * v[2].z;
            if !(0.0..=1.0).contains(&z) {
                continue;
            }
            let (x, y) = (px as usize, py as usize);
            // Depth and stencil tests.
            let mut stencil_ptr = std::ptr::null_mut();
            if use_stencil {
                let d = depth.unwrap();
                stencil_ptr = d.stencil_ptr(x, y);
                // SAFETY: (x, y) is inside the target.
                let cur = unsafe { *stencil_ptr };
                let mask = face.read_mask as u8;
                if !compare(face.compare, (reference & mask) as f32, (cur & mask) as f32) {
                    apply_stencil(stencil_ptr, face, face.fail, reference);
                    continue;
                }
            }
            let mut depth_ptr = std::ptr::null_mut();
            if use_depth {
                let d = depth.unwrap();
                depth_ptr = d.depth_ptr(x, y);
                // SAFETY: as above.
                let cur = unsafe { *depth_ptr };
                if !compare(ds.depth_compare, z, cur) {
                    if use_stencil {
                        apply_stencil(stencil_ptr, face, face.depth_fail, reference);
                    }
                    continue;
                }
            }
            // Perspective-correct weights.
            let (p0, p1, p2) = (l0 * v[0].inv_w, l1 * v[1].inv_w, l2 * v[2].inv_w);
            let sum = p0 + p1 + p2;
            let (p0, p1, p2) = (p0 / sum, p1 / sum, p2 / sum);
            for (i, out) in varyings.iter_mut().enumerate().take(n) {
                *out = p0 * v[0].out.v[i] + p1 * v[1].out.v[i] + p2 * v[2].out.v[i];
            }
            let dst = color.map_or([0.0; 4], |c| c.texture.read(x, y));
            if neighbours {
                interpolate(cx + 1.0, cy, &mut right);
                interpolate(cx, cy + 1.0, &mut below);
            }
            let input = FragmentIn {
                v: &varyings[..n],
                vx: if neighbours { &right[..n] } else { &[] },
                vy: if neighbours { &below[..n] } else { &[] },
                position: [cx as f32, cy as f32, z, sum],
                front,
                point_coord: match kind {
                    Kind::Point([left, top, size]) => {
                        [(cx as f32 - left) / size, (cy as f32 - top) / size]
                    }
                    _ => [0.0; 2],
                },
            };
            let Some(out) = fragment_fn(&input) else {
                continue;
            };
            if use_stencil {
                apply_stencil(stencil_ptr, face, face.pass, reference);
            }
            if use_depth && ds.depth_write {
                // SAFETY: as above.
                unsafe { *depth_ptr = z };
            }
            if let Some(c) = color {
                if target.write_mask == 0 {
                    continue;
                }
                let mut result = blend(&target, out, dst, state.blend_color);
                if target.write_mask != 15 {
                    // Red 8, green 4, blue 2, alpha 1.
                    for (i, bit) in [8, 4, 2, 1].into_iter().enumerate() {
                        if target.write_mask & bit == 0 {
                            result[i] = dst[i];
                        }
                    }
                }
                c.texture.write(x, y, result);
            }
        }
    }
}
