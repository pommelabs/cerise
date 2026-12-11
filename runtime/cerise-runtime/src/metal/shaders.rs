//! What shader functions see: a vertex's attributes, a fragment's
//! varyings, and texture sampling.
//!
//! A vertex function reads its stage's buffers and vertex attributes and
//! writes a clip-space position and up to [`MAX_VARYINGS`] floats for the
//! fragment function, which returns a colour or `None` to discard. The
//! functions themselves are the app's own, run by [`super::air`].

use super::command::Stage;
use super::texture::Texture;
use super::{Pipeline, Sampler};

pub(crate) const MAX_VARYINGS: usize = 64;

#[derive(Clone)]
pub(crate) struct VertexOut {
    pub position: [f32; 4],
    pub v: [f32; MAX_VARYINGS],
    /// How many of `v` are used.
    pub count: usize,
    /// `[[point_size]]`, for points.
    pub point_size: f32,
}

impl Default for VertexOut {
    fn default() -> Self {
        VertexOut {
            position: [0.0; 4],
            v: [0.0; MAX_VARYINGS],
            count: 0,
            point_size: 1.0,
        }
    }
}

pub(crate) struct VertexIn<'a> {
    pub stage: &'a Stage,
    pub pipeline: &'a Pipeline,
    pub vertex_id: usize,
    pub instance_id: usize,
}

pub(crate) struct FragmentIn<'a> {
    pub v: &'a [f32],
    /// The varyings at the next pixel to the right and the next below,
    /// when the fragment function takes derivatives (else empty).
    pub vx: &'a [f32],
    pub vy: &'a [f32],
    /// The pixel's centre, depth and 1/w, as `[[position]]`.
    pub position: [f32; 4],
    pub front: bool,
    /// Where the pixel is in the point being drawn, 0..1 from its
    /// top-left corner (`[[point_coord]]`).
    pub point_coord: [f32; 2],
}

// ---- Reading inputs ---------------------------------------------------------------

fn read_f32(stage: &Stage, index: usize, offset: usize) -> f32 {
    match stage.buffers.get(index).and_then(|b| b.as_ref()) {
        Some(b) if b.offset + offset + 4 <= b.mem.len => {
            // SAFETY: in bounds of the buffer.
            unsafe { crate::mem::read::<f32>(b.ptr() + offset as u64) }
        }
        _ => 0.0,
    }
}

fn read_u32(stage: &Stage, index: usize, offset: usize) -> u32 {
    match stage.buffers.get(index).and_then(|b| b.as_ref()) {
        Some(b) if b.offset + offset + 4 <= b.mem.len => {
            // SAFETY: in bounds of the buffer.
            unsafe { crate::mem::read::<u32>(b.ptr() + offset as u64) }
        }
        _ => 0,
    }
}

/// `N` floats from buffer `index` at byte `offset`.
pub(crate) fn floats<const N: usize>(stage: &Stage, index: usize, offset: usize) -> [f32; N] {
    std::array::from_fn(|i| read_f32(stage, index, offset + 4 * i))
}

impl VertexIn<'_> {
    /// Vertex attribute `location`, widened to four components (missing
    /// ones are 0, 0, 0, 1).
    pub fn attr(&self, location: usize) -> [f32; 4] {
        let Some(Some(a)) = self.pipeline.attributes.get(location) else {
            return [0.0, 0.0, 0.0, 1.0];
        };
        let layout = self.pipeline.layouts[a.buffer as usize];
        let index = match layout.step {
            0 => 0,
            2 => self.instance_id / layout.rate.max(1) as usize,
            _ => self.vertex_id,
        };
        let offset = index * layout.stride as usize + a.offset as usize;
        let b = a.buffer as usize;
        let f = |i: usize| read_f32(self.stage, b, offset + 4 * i);
        let u8n = |i: usize| (read_u32(self.stage, b, offset) >> (8 * i) & 0xff) as f32 / 255.0;
        let half = |i: usize| {
            let w = read_u32(self.stage, b, offset + (i / 2) * 4);
            super::texture::half_to_f32((w >> (16 * (i % 2))) as u16)
        };
        match a.format {
            28 => [f(0), 0.0, 0.0, 1.0],
            29 => [f(0), f(1), 0.0, 1.0],
            30 => [f(0), f(1), f(2), 1.0],
            31 => [f(0), f(1), f(2), f(3)],
            53 => [half(0), 0.0, 0.0, 1.0],
            25 => [half(0), half(1), 0.0, 1.0],
            26 => [half(0), half(1), half(2), 1.0],
            27 => [half(0), half(1), half(2), half(3)],
            9 => [u8n(0), u8n(1), u8n(2), u8n(3)],
            42 => [u8n(2), u8n(1), u8n(0), u8n(3)],
            32 | 36 => [read_u32(self.stage, b, offset) as f32, 0.0, 0.0, 1.0],
            _ => [f(0), f(1), 0.0, 1.0],
        }
    }
}

fn wrap(mode: u64, i: i64, size: i64) -> Option<i64> {
    match mode {
        // Repeat.
        2 => Some(i.rem_euclid(size)),
        // Mirrored repeat.
        3 => {
            let p = i.rem_euclid(2 * size);
            Some(if p < size { p } else { 2 * size - 1 - p })
        }
        // Clamp to zero or border colour (transparent black).
        4 | 5 => (0..size).contains(&i).then_some(i),
        // Clamp to edge, mirror clamp to edge.
        _ => Some(i.clamp(0, size - 1)),
    }
}

fn texel(t: &Texture, s: &Sampler, x: i64, y: i64) -> [f32; 4] {
    let (w, h) = (t.width as i64, t.height as i64);
    match (wrap(s.address[0], x, w), wrap(s.address[1], y, h)) {
        (Some(x), Some(y)) => t.read(x as usize, y as usize),
        _ => [0.0; 4],
    }
}

pub(crate) fn sample(t: &Texture, s: &Sampler, uv: [f32; 2]) -> [f32; 4] {
    let (w, h) = (t.width as f32, t.height as f32);
    let (u, v) = if s.normalized {
        (uv[0] * w, uv[1] * h)
    } else {
        (uv[0], uv[1])
    };
    if !(u.is_finite() && v.is_finite()) {
        return [0.0; 4];
    }
    if !(s.mag_linear || s.min_linear) {
        return texel(t, s, u.floor() as i64, v.floor() as i64);
    }
    let (u, v) = (u - 0.5, v - 0.5);
    let (x0, y0) = (u.floor(), v.floor());
    let (fx, fy) = (u - x0, v - y0);
    let (x0, y0) = (x0 as i64, y0 as i64);
    let a = texel(t, s, x0, y0);
    let b = texel(t, s, x0 + 1, y0);
    let c = texel(t, s, x0, y0 + 1);
    let d = texel(t, s, x0 + 1, y0 + 1);
    std::array::from_fn(|i| {
        let top = a[i] + (b[i] - a[i]) * fx;
        let bottom = c[i] + (d[i] - c[i]) * fx;
        top + (bottom - top) * fy
    })
}
