//! CPU versions of shader functions, found by the function's name.
//!
//! A vertex function reads its stage's buffers and vertex attributes and
//! writes a clip-space position and up to [`MAX_VARYINGS`] floats for the
//! fragment function, which returns a colour or `None` to discard.
//! Buffer and texture indices are the ones the shader's compiled form
//! binds, so each function here reads its uniforms where the app puts them.

use super::command::Stage;
use super::texture::Texture;
use super::{Pipeline, Sampler};

pub(crate) const MAX_VARYINGS: usize = 24;

#[derive(Clone, Default)]
pub(crate) struct VertexOut {
    pub position: [f32; 4],
    pub v: [f32; MAX_VARYINGS],
    /// How many of `v` are used.
    pub count: usize,
}

pub(crate) struct VertexIn<'a> {
    pub stage: &'a Stage,
    pub pipeline: &'a Pipeline,
    pub vertex_id: usize,
    pub instance_id: usize,
}

pub(crate) struct FragmentIn<'a> {
    pub stage: &'a Stage,
    pub pipeline: &'a Pipeline,
    pub v: &'a [f32],
}

pub(crate) type Vertex = fn(&VertexIn, &mut VertexOut);
pub(crate) type Fragment = fn(&FragmentIn) -> Option<[f32; 4]>;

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

/// A column-major 4x4 matrix.
pub(crate) fn mat4(stage: &Stage, index: usize, offset: usize) -> [[f32; 4]; 4] {
    std::array::from_fn(|c| floats::<4>(stage, index, offset + 16 * c))
}

pub(crate) fn mul(m: &[[f32; 4]; 4], v: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|r| m[0][r] * v[0] + m[1][r] * v[1] + m[2][r] * v[2] + m[3][r] * v[3])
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

    pub fn mat4(&self, index: usize, offset: usize) -> [[f32; 4]; 4] {
        mat4(self.stage, index, offset)
    }
}

/// `N` half floats from buffer `index` at byte `offset`.
pub(crate) fn halves<const N: usize>(stage: &Stage, index: usize, offset: usize) -> [f32; N] {
    std::array::from_fn(|i| {
        let at = offset + 2 * i;
        let w = read_u32(stage, index, at & !3);
        super::texture::half_to_f32((w >> (8 * (at & 3))) as u16)
    })
}

impl FragmentIn<'_> {
    pub fn floats<const N: usize>(&self, index: usize, offset: usize) -> [f32; N] {
        floats(self.stage, index, offset)
    }

    pub fn halves<const N: usize>(&self, index: usize, offset: usize) -> [f32; N] {
        halves(self.stage, index, offset)
    }

    /// A specialisation constant's value.
    pub fn constant(&self, index: u64, default: f32) -> f32 {
        self.pipeline
            .fragment_constants
            .iter()
            .find(|c| c.index == index)
            .map_or(default, |c| c.value)
    }

    /// Samples texture `index` with its sampler at normalised `uv`.
    pub fn sample(&self, index: usize, uv: [f32; 2]) -> [f32; 4] {
        let Some(Some(t)) = self.stage.textures.get(index) else {
            return [0.0; 4];
        };
        let s = self
            .stage
            .samplers
            .get(index)
            .copied()
            .flatten()
            .unwrap_or(Sampler {
                min_linear: false,
                mag_linear: false,
                address: [0, 0],
                normalized: true,
            });
        sample(t, &s, uv)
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

// ---- The table ----------------------------------------------------------------------

pub(crate) fn vertex(name: &str) -> Option<Vertex> {
    super::impeller::vertex(name)
}

pub(crate) fn fragment(name: &str) -> Option<Fragment> {
    super::impeller::fragment(name)
}
