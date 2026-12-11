//! OpenGL ES 1.1 and 2.0, on the same drawing machinery as Metal.
//!
//! An `EAGLContext` holds GL state; its sharegroup holds the objects
//! (buffers, textures, renderbuffers, framebuffers, shaders, programs)
//! that contexts sharing it see. Each thread has a current context, as
//! `+[EAGLContext setCurrentContext:]` sets.
//!
//! Draws become Metal draws. GLSL programs are compiled by
//! [`cerise_air::glsl`] into the same form as an app's Metal shaders, so
//! they run on the CPU interpreter or a host GPU like any Metal pipeline.
//! OpenGL ES 1.1's fixed-function pipeline is a GLSL program made for the
//! state it draws with ([`es1`]). Vertex arrays are read when a draw is
//! made and widened to floats, so later changes to the app's memory or
//! buffers don't reach draws already made.
//!
//! GL keeps images bottom-up: row 0 is the bottom. Programs are linked
//! with [`cerise_air::glsl::LinkOptions::flip_y`], so render targets and
//! textures are stored that way too, and viewports, scissor boxes and
//! `glReadPixels` need no flipping. A renderbuffer is turned the right
//! way up when it is presented to its `CAEAGLLayer`.
//!
//! Draws to the same targets gather into one render pass, run when the
//! targets change, pixels are read, or a renderbuffer is presented.

#![allow(clippy::too_many_arguments)]

mod draw;
mod eagl;
mod enums;
mod es1;
mod gl;
mod glkit;
mod glkmath;
mod pixels;
mod program;
mod pvrtc;

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use cerise_abi::{HostFn, Machine, Result};

use crate::metal::command::RenderPass;
use crate::metal::Texture;
use crate::objc::Id;
use enums::*;

pub(crate) use glkit::display_view as display_glk_view;

/// Defines the EAGL and GLKit classes; after UIKit's.
pub(crate) fn setup() {
    eagl::setup();
    glkit::setup();
}

/// GLKit's constants.
pub(crate) fn data() -> Vec<(&'static str, u64)> {
    glkmath::data()
}

// ---- Objects shared by a sharegroup ----------------------------------------------------

#[derive(Default)]
pub(crate) struct Buffer {
    pub data: Vec<u8>,
    pub usage: u32,
    /// Memory handed out by `glMapBufferOES`, copied back on unmap.
    pub mapped: Option<u64>,
}

#[derive(Clone)]
pub(crate) struct Tex {
    pub target: u32,
    /// Level 0, stored as RGBA8 (or a depth format).
    pub image: Option<Arc<Texture>>,
    pub internal_format: u32,
    pub min_filter: u32,
    pub mag_filter: u32,
    pub wrap_s: u32,
    pub wrap_t: u32,
    /// Cube faces, for `GL_TEXTURE_CUBE_MAP` (kept, but not sampled yet).
    pub faces: Vec<Option<Arc<Texture>>>,
    pub generate_mipmap: bool,
    pub max_anisotropy: f32,
    /// `GL_TEXTURE_CROP_RECT_OES`, for `glDrawTexOES`.
    pub crop: Option<[f32; 4]>,
}

impl Default for Tex {
    fn default() -> Self {
        Tex {
            target: 0,
            image: None,
            internal_format: 0,
            min_filter: GL_NEAREST_MIPMAP_LINEAR,
            mag_filter: GL_LINEAR,
            wrap_s: GL_REPEAT,
            wrap_t: GL_REPEAT,
            faces: Vec::new(),
            generate_mipmap: false,
            max_anisotropy: 1.0,
            crop: None,
        }
    }
}

#[derive(Default)]
pub(crate) struct Renderbuffer {
    pub image: Option<Arc<Texture>>,
    pub internal_format: u32,
    pub samples: u32,
    /// The `CAEAGLLayer` its storage came from.
    pub layer: Id,
    /// The surface it was last presented through.
    pub surface: Id,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Attachment {
    #[default]
    None,
    Texture(u32),
    Renderbuffer(u32),
}

#[derive(Default, Clone)]
pub(crate) struct Framebuffer {
    pub color: Attachment,
    pub depth: Attachment,
    pub stencil: Attachment,
}

pub(crate) struct ShaderObj {
    pub kind: u32,
    pub source: String,
    pub compiled: Option<cerise_air::glsl::Shader>,
    pub compile_status: bool,
    pub log: String,
    pub delete_pending: bool,
}

pub(crate) struct ProgramObj {
    pub shaders: Vec<u32>,
    pub bindings: HashMap<String, u32>,
    pub linked: Option<Arc<program::Linked>>,
    /// Uniform values, laid out as the linked program says.
    pub uniforms: Vec<u8>,
    /// The texture unit each sampler slot reads.
    pub sampler_units: Vec<i32>,
    pub link_status: bool,
    pub validate_status: bool,
    pub log: String,
    pub delete_pending: bool,
}

/// What contexts in one sharegroup share.
#[derive(Default)]
pub(crate) struct Objects {
    next: u32,
    pub buffers: HashMap<u32, Buffer>,
    pub textures: HashMap<u32, Tex>,
    pub renderbuffers: HashMap<u32, Renderbuffer>,
    pub framebuffers: HashMap<u32, Framebuffer>,
    pub shaders: HashMap<u32, ShaderObj>,
    pub programs: HashMap<u32, ProgramObj>,
    pub vaos: HashMap<u32, Vao>,
}

impl Objects {
    /// A name no object of any kind has.
    pub fn name(&mut self) -> u32 {
        self.next += 1;
        self.next
    }
}

pub(crate) type Group = Arc<Mutex<Objects>>;

// ---- Per-context state -------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub(crate) struct AttribArray {
    pub enabled: bool,
    pub size: i32,
    pub ty: u32,
    pub normalized: bool,
    pub stride: i32,
    /// An offset into `buffer`, or a pointer when `buffer` is 0.
    pub pointer: u64,
    pub buffer: u32,
}

impl Default for AttribArray {
    fn default() -> Self {
        AttribArray {
            enabled: false,
            size: 4,
            ty: GL_FLOAT,
            normalized: false,
            stride: 0,
            pointer: 0,
            buffer: 0,
        }
    }
}

/// Generic attributes 0..16; OpenGL ES 1.1's client arrays after them.
pub(crate) const MAX_ATTRIBS: usize = 16;
pub(crate) const ES1_VERTEX: usize = 16;
pub(crate) const ES1_NORMAL: usize = 17;
pub(crate) const ES1_COLOR: usize = 18;
pub(crate) const ES1_POINT_SIZE: usize = 19;
/// Texture coordinates for units 0..4.
pub(crate) const ES1_TEXCOORD: usize = 20;
pub(crate) const ARRAYS: usize = 24;

#[derive(Clone, Default)]
pub(crate) struct Vao {
    pub arrays: [AttribArray; ARRAYS],
    pub element_buffer: u32,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Unit {
    pub texture_2d: u32,
    pub texture_cube: u32,
}

#[derive(Clone, Copy)]
pub(crate) struct StencilState {
    pub func: u32,
    pub reference: i32,
    pub mask: u32,
    pub fail: u32,
    pub zfail: u32,
    pub zpass: u32,
    pub writemask: u32,
}

impl Default for StencilState {
    fn default() -> Self {
        StencilState {
            func: GL_ALWAYS,
            reference: 0,
            mask: !0,
            fail: GL_KEEP,
            zfail: GL_KEEP,
            zpass: GL_KEEP,
            writemask: !0,
        }
    }
}

/// Render pass being gathered.
pub(crate) struct Pending {
    pub pass: RenderPass,
}

pub(crate) struct State {
    pub api: u32,
    pub group: Group,
    pub error: u32,
    pub array_buffer: u32,
    pub vao: u32,
    pub default_vao: Vao,
    pub program: u32,
    pub active_texture: u32,
    pub units: [Unit; 16],
    pub draw_framebuffer: u32,
    pub read_framebuffer: u32,
    pub renderbuffer: u32,
    pub viewport: [i32; 4],
    pub scissor: [i32; 4],
    pub depth_range: [f32; 2],
    pub clear_color: [f32; 4],
    pub clear_depth: f32,
    pub clear_stencil: i32,
    pub caps: HashMap<u32, bool>,
    pub blend_src: [u32; 2],
    pub blend_dst: [u32; 2],
    pub blend_eq: [u32; 2],
    pub blend_color: [f32; 4],
    pub color_mask: [bool; 4],
    pub depth_mask: bool,
    pub depth_func: u32,
    pub stencil: [StencilState; 2],
    pub cull_mode: u32,
    pub front_face: u32,
    pub line_width: f32,
    pub polygon_offset: [f32; 2],
    pub pack_alignment: i32,
    pub unpack_alignment: i32,
    pub current_attrib: [[f32; 4]; MAX_ATTRIBS],
    pub hints: HashMap<u32, u32>,
    pub pending: Option<Pending>,
    pub es1: es1::Es1,
}

impl State {
    fn new(api: u32, group: Group) -> State {
        let caps = [(GL_DITHER, true)].into_iter().collect();
        State {
            api,
            group,
            error: 0,
            array_buffer: 0,
            vao: 0,
            default_vao: Vao::default(),
            program: 0,
            active_texture: 0,
            units: [Unit::default(); 16],
            draw_framebuffer: 0,
            read_framebuffer: 0,
            renderbuffer: 0,
            viewport: [0; 4],
            scissor: [0; 4],
            depth_range: [0.0, 1.0],
            clear_color: [0.0; 4],
            clear_depth: 1.0,
            clear_stencil: 0,
            caps,
            blend_src: [GL_ONE, GL_ONE],
            blend_dst: [GL_ZERO, GL_ZERO],
            blend_eq: [GL_FUNC_ADD, GL_FUNC_ADD],
            blend_color: [0.0; 4],
            color_mask: [true; 4],
            depth_mask: true,
            depth_func: GL_LESS,
            stencil: [StencilState::default(); 2],
            cull_mode: GL_BACK,
            front_face: GL_CCW,
            line_width: 1.0,
            polygon_offset: [0.0; 2],
            pack_alignment: 4,
            unpack_alignment: 4,
            current_attrib: [[0.0, 0.0, 0.0, 1.0]; MAX_ATTRIBS],
            hints: HashMap::new(),
            pending: None,
            es1: es1::Es1::default(),
        }
    }

    pub fn enabled(&self, cap: u32) -> bool {
        self.caps.get(&cap).copied().unwrap_or(false)
    }

    pub fn set_error(&mut self, e: u32) {
        if self.error == 0 {
            self.error = e;
        }
    }

    pub fn vao<'a>(&'a self, o: &'a Objects) -> &'a Vao {
        if self.vao != 0 {
            if let Some(v) = o.vaos.get(&self.vao) {
                return v;
            }
        }
        &self.default_vao
    }

    pub fn vao_mut<'a>(&'a mut self, o: &'a mut Objects) -> &'a mut Vao {
        if self.vao != 0 {
            if let Some(v) = o.vaos.get_mut(&self.vao) {
                return v;
            }
        }
        &mut self.default_vao
    }

    /// The name bound to a texture target on the active unit.
    pub fn bound_texture(&self, target: u32) -> u32 {
        let u = &self.units[self.active_texture as usize];
        if target == GL_TEXTURE_CUBE_MAP
            || (GL_TEXTURE_CUBE_MAP_POSITIVE_X..=GL_TEXTURE_CUBE_MAP_NEGATIVE_Z).contains(&target)
        {
            u.texture_cube
        } else {
            u.texture_2d
        }
    }
}

/// A context: its API version and state.
pub(crate) struct Context {
    pub state: Mutex<State>,
}

thread_local! {
    /// This thread's current context, and the object it belongs to.
    static CURRENT: RefCell<Option<(Id, Arc<Context>)>> = const { RefCell::new(None) };
}

pub(crate) fn current() -> Option<Arc<Context>> {
    CURRENT.with(|c| c.borrow().as_ref().map(|(_, ctx)| ctx.clone()))
}

pub(crate) fn current_id() -> Id {
    CURRENT.with(|c| c.borrow().as_ref().map_or(0, |(id, _)| *id))
}

fn set_current(v: Option<(Id, Arc<Context>)>) {
    CURRENT.with(|c| *c.borrow_mut() = v);
}

/// Runs `f` with the current context's state and its sharegroup's
/// objects, or returns `default` when no context is current.
pub(crate) fn with_gl<R>(default: R, f: impl FnOnce(&mut State, &mut Objects) -> R) -> R {
    let Some(ctx) = current() else {
        return default;
    };
    let mut st = ctx.state.lock().unwrap_or_else(|e| e.into_inner());
    let group = st.group.clone();
    let mut o = group.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut st, &mut o)
}

// ---- Arguments ---------------------------------------------------------------------

pub(crate) fn int(m: &dyn Machine, i: usize) -> i32 {
    m.x(i) as u32 as i32
}

pub(crate) fn uint(m: &dyn Machine, i: usize) -> u32 {
    m.x(i) as u32
}

pub(crate) fn float(m: &dyn Machine, i: usize) -> f32 {
    f32::from_bits(m.d(i).to_bits() as u32)
}

/// GLfixed: 16.16.
pub(crate) fn fixed(v: i32) -> f32 {
    v as f32 / 65536.0
}

/// The `n`th argument passed on the stack (8-byte arguments).
pub(crate) fn stack(m: &dyn Machine, n: usize) -> u64 {
    // SAFETY: the caller's outgoing arguments are on its stack.
    unsafe { crate::mem::read::<u64>(m.sp() + 8 * n as u64) }
}

pub(crate) fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

/// Reads `n` items of `T` from app memory.
pub(crate) fn read_slice<T: Copy>(ptr: u64, n: usize) -> Vec<T> {
    if ptr == 0 || n == 0 {
        return Vec::new();
    }
    // SAFETY: the app passed `n` items at `ptr`.
    unsafe { std::slice::from_raw_parts(ptr as *const T, n).to_vec() }
}

/// Writes items to app memory.
pub(crate) fn write_slice<T: Copy>(ptr: u64, v: &[T]) {
    if ptr == 0 {
        return;
    }
    // SAFETY: the app passed room for them at `ptr`.
    unsafe { std::ptr::copy_nonoverlapping(v.as_ptr(), ptr as *mut T, v.len()) }
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    let mut f = gl::functions();
    f.extend(draw::functions());
    f.extend(program::functions());
    f.extend(pixels::functions());
    f.extend(es1::functions());
    f.extend(glkmath::functions());
    f
}
