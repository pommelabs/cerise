//! The host's GPU, which can draw Metal render passes for the runtime.
//!
//! Without one, cerise draws every render pass on the CPU. A host with a
//! GPU (pomme's wgpu renderer) gets each pass as a [`RenderPass`]: its
//! attachments, and its draws with their shaders already translated from
//! the app's compiled Metal to [`naga`] modules by [`cerise_air`]. The
//! host draws the pass and writes the attachments it was asked to keep
//! back into their memory with [`Image::store`].
//!
//! Textures and buffers are memory the app can write at any time, so each
//! [`Image`] carries a key, the same for as long as its memory lives, and a
//! version that goes up whenever the CPU side changes. A host can keep a
//! GPU copy of an image and upload it again only when the version moved.

pub use cerise_air;
pub use cerise_air::Shader;

/// The host's GPU.
pub trait Gpu: Send + Sync {
    /// Whether to offer it render passes at all. When false, cerise
    /// doesn't translate shaders for it.
    fn available(&self) -> bool {
        false
    }

    /// Draws `pass`, and returns whether it did. When it returns false,
    /// cerise draws the pass on the CPU instead.
    fn render(&self, pass: &RenderPass) -> bool {
        let _ = pass;
        false
    }

    /// Runs `pass`'s dispatches in order, and returns whether it did.
    /// When it returns false, cerise runs them on the CPU instead.
    fn compute(&self, pass: &ComputePass) -> bool {
        let _ = pass;
        false
    }

    /// Threads in a subgroup, when the GPU always uses the same number.
    /// Kernels that use SIMD-group functions go to the GPU only when it is
    /// 32, as on the Apple GPUs apps are written for.
    fn subgroup_width(&self) -> Option<u32> {
        None
    }
}

/// No GPU: every pass is drawn on the CPU.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoGpu;

impl Gpu for NoGpu {}

/// How an image's pixels are laid out in memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    R8Unorm,
    Rg8Unorm,
    Rgba8Unorm,
    Rgba8UnormSrgb,
    Bgra8Unorm,
    Bgra8UnormSrgb,
    R16Float,
    Rg16Float,
    Rgba16Float,
    R32Float,
    Rgba32Float,
    R32Uint,
    R32Sint,
    Rgba8Uint,
    Rgba8Sint,
    Rgba16Uint,
    Rgba16Sint,
    Rgba32Uint,
    Rgba32Sint,
    /// Alpha only, one byte.
    A8Unorm,
    /// Metal's extended-range format: B, G, R, A in the top ten bits of
    /// 16-bit words. Use [`Image::load_rgba16f`] and
    /// [`Image::store_rgba16f`] to move it as `Rgba16Float`.
    Bgra10Xr,
    Bgra10XrSrgb,
    Depth32Float,
    /// A 32-bit float depth then an 8-bit stencil value, padded to eight
    /// bytes a pixel.
    Depth32FloatStencil8,
    Stencil8,
    /// Anything else; a host can't draw with these.
    Other(u64),
}

/// The images freed since the last call, by [`Image::key`]: a host GPU
/// drops its copies of them. Only images whose key was asked for are
/// listed.
pub fn freed_images() -> Vec<u64> {
    std::mem::take(&mut *FREED.lock().unwrap())
}

static FREED: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());

pub(crate) fn image_freed(key: u64) {
    FREED.lock().unwrap().push(key);
}

/// A texture's pixels: base level, first slice.
pub struct Image<'a> {
    pub(crate) texture: &'a crate::metal::Texture,
}

impl Image<'_> {
    /// Stays the same while the image's memory lives, and is never given
    /// to another image, even one that later gets the same memory.
    pub fn key(&self) -> u64 {
        self.texture
            .backing
            .on_gpu
            .store(true, std::sync::atomic::Ordering::Relaxed);
        self.texture.backing.id
    }

    /// Goes up whenever the pixels change on the CPU side.
    pub fn version(&self) -> u64 {
        self.texture.backing.version()
    }

    pub fn width(&self) -> u32 {
        self.texture.width
    }

    pub fn height(&self) -> u32 {
        self.texture.height
    }

    pub fn format(&self) -> Format {
        crate::metal::texture::host_format(self.texture.format)
    }

    /// Bytes from one row to the next in [`load`](Self::load)'s result and
    /// [`store`](Self::store)'s argument: the pixels' own row length.
    pub fn bytes_per_row(&self) -> usize {
        self.texture.width as usize * self.texture.bpp()
    }

    /// A copy of the pixels, rows packed.
    pub fn load(&self) -> Vec<u8> {
        let row = self.bytes_per_row();
        let mut out = Vec::with_capacity(row * self.texture.height as usize);
        for y in 0..self.texture.height as usize {
            // SAFETY: y is a row of the texture.
            out.extend_from_slice(unsafe { self.texture.row(y) });
        }
        out
    }

    /// Writes all the pixels, rows packed, and returns the image's new
    /// version: the one the host's copy now matches.
    pub fn store(&self, pixels: &[u8]) -> u64 {
        let row = self.bytes_per_row();
        for (y, src) in pixels
            .chunks_exact(row)
            .take(self.texture.height as usize)
            .enumerate()
        {
            // SAFETY: y is a row of the texture.
            unsafe { self.texture.row(y) }.copy_from_slice(src);
        }
        self.texture.changed()
    }

    /// The pixels as `Rgba16Float`, for formats a GPU has no equal of
    /// ([`Format::Bgra10Xr`], [`Format::A8Unorm`]).
    pub fn load_rgba16f(&self) -> Vec<u8> {
        let t = self.texture;
        let mut out = Vec::with_capacity(t.width as usize * t.height as usize * 8);
        for y in 0..t.height as usize {
            for x in 0..t.width as usize {
                for c in t.read(x, y) {
                    out.extend_from_slice(&crate::metal::texture::f32_to_half(c).to_le_bytes());
                }
            }
        }
        out
    }

    /// Writes all the pixels from `Rgba16Float`, and returns the new
    /// version, as [`store`](Self::store).
    pub fn store_rgba16f(&self, pixels: &[u8]) -> u64 {
        let t = self.texture;
        let h = |i: usize| {
            crate::metal::texture::half_to_f32(u16::from_le_bytes([pixels[i], pixels[i + 1]]))
        };
        for y in 0..t.height as usize {
            for x in 0..t.width as usize {
                let i = (y * t.width as usize + x) * 8;
                if i + 8 <= pixels.len() {
                    t.write(x, y, [h(i), h(i + 2), h(i + 4), h(i + 6)]);
                }
            }
        }
        t.changed()
    }
}

/// Bytes of a buffer, from a draw's bound offset to the buffer's end.
pub struct Bytes<'a> {
    /// The buffer's identity, the same while it lives.
    pub key: u64,
    /// Where `data` starts in the buffer.
    pub offset: usize,
    pub data: &'a [u8],
}

pub struct ColorAttachment<'a> {
    pub image: Image<'a>,
    /// What to clear it to first, or `None` to keep what it has.
    pub clear: Option<[f64; 4]>,
    /// Whether to write it back afterwards.
    pub store: bool,
    /// Another image to write the result to afterwards (a multisample
    /// resolve; cerise keeps one sample a pixel, so it is a copy).
    pub resolve: Option<Image<'a>>,
}

pub struct DepthAttachment<'a> {
    pub image: Image<'a>,
    pub clear_depth: Option<f32>,
    pub clear_stencil: Option<u8>,
}

pub struct RenderPass<'a> {
    pub label: &'a str,
    pub width: u32,
    pub height: u32,
    pub colors: Vec<Option<ColorAttachment<'a>>>,
    pub depth: Option<DepthAttachment<'a>>,
    pub draws: Vec<Draw<'a>>,
}

/// `MTLBlendFactor` and `MTLBlendOperation` values, as Metal numbers them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Blend {
    pub enabled: bool,
    pub src_rgb: u64,
    pub dst_rgb: u64,
    pub op_rgb: u64,
    pub src_alpha: u64,
    pub dst_alpha: u64,
    pub op_alpha: u64,
    /// Red 8, green 4, blue 2, alpha 1.
    pub write_mask: u64,
}

/// One vertex attribute: `MTLVertexFormat`, byte offset, buffer index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Attribute {
    pub location: u32,
    pub format: u64,
    pub offset: u64,
    pub buffer: u64,
}

/// A vertex buffer layout: stride, `MTLVertexStepFunction`, step rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Layout {
    pub stride: u64,
    pub step: u64,
    pub rate: u64,
}

/// One face's stencil state, with Metal's `MTLCompareFunction` and
/// `MTLStencilOperation` numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct StencilFace {
    pub compare: u64,
    pub fail: u64,
    pub depth_fail: u64,
    pub pass: u64,
    pub read_mask: u32,
    pub write_mask: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct DepthStencil {
    pub depth_compare: u64,
    pub depth_write: bool,
    pub front: StencilFace,
    pub back: StencilFace,
}

/// A sampler's filtering and addressing, as Metal numbers them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sampler {
    pub min_linear: bool,
    pub mag_linear: bool,
    /// `MTLSamplerAddressMode` for s and t.
    pub address: [u64; 2],
    pub normalized: bool,
}

/// What one shader stage sees, by Metal index.
#[derive(Default)]
pub struct Resources<'a> {
    pub buffers: Vec<(u32, Bytes<'a>)>,
    pub textures: Vec<(u32, Image<'a>)>,
    pub samplers: Vec<(u32, Sampler)>,
}

pub struct Draw<'a> {
    /// The vertex and fragment functions, and an identity for each that
    /// no other shader ever has.
    pub vertex: &'a Shader,
    pub vertex_key: u64,
    pub fragment: &'a Shader,
    pub fragment_key: u64,
    pub blend: Vec<Blend>,
    pub attributes: Vec<Attribute>,
    /// By buffer index.
    pub layouts: Vec<(u32, Layout)>,
    pub vertex_resources: Resources<'a>,
    pub fragment_resources: Resources<'a>,
    pub depth_stencil: DepthStencil,
    /// `MTLPrimitiveType`: 3 triangles, 4 triangle strip.
    pub primitive: u64,
    pub start: u32,
    pub count: u32,
    pub instances: u32,
    pub base_instance: u32,
    pub base_vertex: i32,
    /// The index buffer and whether its indices are 32-bit.
    pub index: Option<(Bytes<'a>, bool)>,
    /// x, y, width, height, znear, zfar.
    pub viewport: [f64; 6],
    /// x, y, width, height.
    pub scissor: Option<[u32; 4]>,
    pub stencil_ref: [u32; 2],
    /// `MTLCullMode`: none, front, back.
    pub cull: u64,
    /// `MTLWinding`: clockwise, counterclockwise.
    pub winding: u64,
    pub blend_color: [f32; 4],
}

/// A compute pass: dispatches that run in order, each seeing what the ones
/// before it wrote.
pub struct ComputePass<'a> {
    pub label: &'a str,
    pub dispatches: Vec<Dispatch<'a>>,
}

/// One compute dispatch.
///
/// The kernel's [`Shader::resources`] say where each resource goes, as for
/// draws, and [`crate::host::gpu::cerise_air::ResourceKind::Dispatch`] is a
/// uniform `vec4<u32>`: [`threads`](Self::threads), then 0. Textures the
/// kernel writes are storage textures of the format their [`Image`] has.
///
/// Afterwards the host writes back every buffer the kernel can write with
/// [`store_buffer`](Self::store_buffer), and every texture it can write
/// with [`Image::store`].
pub struct Dispatch<'a> {
    /// The kernel, translated for this dispatch's threadgroup size,
    /// threadgroup memory and texture formats, and an identity no other
    /// translation ever has.
    pub kernel: &'a Shader,
    pub kernel_key: u64,
    pub resources: Resources<'a>,
    /// Threads in the grid, in each dimension. It need not be a whole
    /// number of threadgroups: the kernel returns early in threads past
    /// its edge.
    pub threads: [u32; 3],
    /// Threads in a threadgroup, as the kernel was translated for.
    pub group: [u32; 3],
    pub(crate) stage: &'a crate::metal::command::Stage,
}

impl Dispatch<'_> {
    /// Threadgroups to dispatch in each dimension.
    pub fn groups(&self) -> [u32; 3] {
        std::array::from_fn(|k| self.threads[k].div_ceil(self.group[k].max(1)))
    }

    /// Writes `data` to buffer `index` from its bound offset on: what the
    /// kernel left in it.
    pub fn store_buffer(&self, index: u32, data: &[u8]) {
        let Some(Some(b)) = self.stage.buffers.get(index as usize) else {
            return;
        };
        let len = data.len().min(b.mem.len.saturating_sub(b.offset));
        // SAFETY: the buffer's memory is `len` bytes from its offset.
        unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), b.ptr() as *mut u8, len) };
    }
}

#[cfg(test)]
mod tests {
    use super::Image;
    use crate::metal::texture::{Texture, RGBA8_UNORM};

    /// A host GPU caches its copies of textures by key, so a texture
    /// that gets a freed texture's memory must not get its key too, or
    /// the host draws with the old texture's pixels.
    #[test]
    fn a_texture_in_freed_memory_gets_a_new_key() {
        let mut keys = Vec::new();
        for _ in 0..50 {
            let t = Texture::new(16, 12, RGBA8_UNORM);
            keys.push(Image { texture: &t }.key());
        }
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 50);
    }
}

#[cfg(test)]
mod freed_tests {
    #[test]
    fn images_a_gpu_was_given_are_listed_once_freed() {
        let texture = crate::metal::Texture::new(4, 4, crate::metal::texture::RGBA8_UNORM);
        let image = super::Image { texture: &texture };
        let key = image.key();
        let quiet = crate::metal::Texture::new(4, 4, crate::metal::texture::RGBA8_UNORM);
        let quiet_key = quiet.backing.id;
        drop(quiet);
        assert!(!super::freed_images().contains(&key));
        drop(texture);
        let freed = super::freed_images();
        assert!(freed.contains(&key));
        assert!(!freed.contains(&quiet_key));
    }
}
