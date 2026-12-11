//! Command queues, command buffers and encoders.
//!
//! Encoders record; nothing runs until the command buffer is committed.
//! Then its passes run in order on the committing thread, its handlers are
//! called, and its drawables are presented, so by the time `commit`
//! returns the buffer is complete.

use std::sync::Arc;

use cerise_abi::{HostFn, Machine, Result};
use cerise_air::interp::Grid;

use super::texture::Texture;
use super::{
    buffer_of, new_object, ret, texture_of, trace, with_obj, BufferMem, ComputePipeline,
    DepthStencil, Obj, Pipeline, Sampler,
};
use crate::foundation::props;
use crate::mem;
use crate::objc::{self, Id};

// ---- Recorded work ------------------------------------------------------------------

#[derive(Clone)]
pub(crate) struct Bound {
    pub mem: Arc<BufferMem>,
    pub offset: usize,
}

impl Bound {
    pub fn ptr(&self) -> u64 {
        self.mem.ptr + self.offset as u64
    }
}

/// What one shader stage can see.
#[derive(Clone, Default)]
pub(crate) struct Stage {
    pub buffers: [Option<Bound>; 31],
    pub textures: [Option<Arc<Texture>>; 16],
    pub samplers: [Option<Sampler>; 16],
}

/// The state a draw runs with.
#[derive(Clone)]
pub(crate) struct DrawState {
    pub pipeline: Option<Arc<Pipeline>>,
    pub depth_stencil: DepthStencil,
    pub vertex: Stage,
    pub fragment: Stage,
    /// x, y, width, height, znear, zfar.
    pub viewport: [f64; 6],
    /// x, y, width, height.
    pub scissor: Option<[usize; 4]>,
    pub stencil_ref: [u32; 2],
    /// `MTLCullMode`: none, front, back.
    pub cull: u64,
    /// `MTLWinding`: clockwise, counterclockwise.
    pub winding: u64,
    pub blend_color: [f32; 4],
}

pub(crate) struct Index {
    /// `MTLIndexType`: 0 is 16-bit, 1 is 32-bit.
    pub kind: u64,
    pub mem: Arc<BufferMem>,
    pub offset: usize,
}

pub(crate) struct Draw {
    pub state: Arc<DrawState>,
    /// `MTLPrimitiveType`.
    pub primitive: u64,
    pub start: usize,
    pub count: usize,
    pub instances: usize,
    pub base_instance: usize,
    pub base_vertex: i64,
    pub index: Option<Index>,
}

pub(crate) struct ColorAttachment {
    pub texture: Arc<Texture>,
    pub resolve: Option<Arc<Texture>>,
    pub load: u64,
    pub store: u64,
    pub clear: [f32; 4],
}

pub(crate) struct DepthAttachment {
    pub texture: Arc<Texture>,
    pub load: u64,
    pub clear_depth: f32,
    pub clear_stencil: u8,
    pub stencil_load: u64,
}

pub(crate) struct RenderPass {
    pub label: String,
    pub colors: Vec<Option<ColorAttachment>>,
    pub depth: Option<DepthAttachment>,
    pub width: usize,
    pub height: usize,
    pub draws: Vec<Draw>,
}

pub(crate) enum BlitOp {
    CopyTexture {
        src: Arc<Texture>,
        dst: Arc<Texture>,
        from: (usize, usize),
        size: (usize, usize),
        to: (usize, usize),
    },
    BufferToTexture {
        src: Arc<BufferMem>,
        offset: usize,
        bytes_per_row: usize,
        size: (usize, usize),
        dst: Arc<Texture>,
        to: (usize, usize),
    },
    TextureToBuffer {
        src: Arc<Texture>,
        from: (usize, usize),
        size: (usize, usize),
        dst: Arc<BufferMem>,
        offset: usize,
        bytes_per_row: usize,
    },
    BufferToBuffer {
        src: Arc<BufferMem>,
        src_offset: usize,
        dst: Arc<BufferMem>,
        dst_offset: usize,
        len: usize,
    },
    Fill {
        dst: Arc<BufferMem>,
        start: usize,
        len: usize,
        value: u8,
    },
}

/// One compute dispatch, with the state it runs with.
pub(crate) struct Dispatch {
    pub pipeline: Arc<ComputePipeline>,
    pub stage: Arc<Stage>,
    /// Threadgroup memory lengths, by index.
    pub threadgroup: Vec<(u32, u32)>,
    pub grid: Grid,
}

pub(crate) struct ComputePass {
    pub label: String,
    pub dispatches: Vec<Dispatch>,
}

pub(crate) enum Pass {
    Render(RenderPass),
    Blit(Vec<BlitOp>),
    Compute(ComputePass),
}

pub(crate) struct CommandBuffer {
    queue: Id,
    passes: Vec<Pass>,
    scheduled: Vec<Id>,
    completed: Vec<Id>,
    drawables: Vec<Id>,
    /// `MTLCommandBufferStatus`.
    status: u64,
}

impl CommandBuffer {
    pub fn references(&self) -> Vec<Id> {
        self.scheduled
            .iter()
            .chain(&self.completed)
            .chain(&self.drawables)
            .copied()
            .collect()
    }
}

pub(crate) struct RenderEncoder {
    command_buffer: Id,
    pass: Option<RenderPass>,
    state: DrawState,
    /// The state shared by draws since it last changed.
    shared: Option<Arc<DrawState>>,
}

pub(crate) struct ComputeEncoder {
    command_buffer: Id,
    pipeline: Option<Arc<ComputePipeline>>,
    stage: Stage,
    /// The stage as dispatches since it last changed share it.
    shared: Option<Arc<Stage>>,
    threadgroup: [u32; 31],
    dispatches: Vec<Dispatch>,
}

pub(crate) struct BlitEncoder {
    command_buffer: Id,
    ops: Vec<BlitOp>,
}

fn with_cb<R>(id: Id, f: impl FnOnce(&mut CommandBuffer) -> R) -> Option<R> {
    with_obj(id, |o| match o {
        Obj::CommandBuffer(c) => Some(f(c)),
        _ => None,
    })
    .flatten()
}

fn with_render<R>(id: Id, f: impl FnOnce(&mut RenderEncoder) -> R) -> Option<R> {
    with_obj(id, |o| match o {
        Obj::RenderEncoder(e) => Some(f(e)),
        _ => None,
    })
    .flatten()
}

fn with_blit<R>(id: Id, f: impl FnOnce(&mut BlitEncoder) -> R) -> Option<R> {
    with_obj(id, |o| match o {
        Obj::BlitEncoder(e) => Some(f(e)),
        _ => None,
    })
    .flatten()
}

/// Changes the encoder's state for the draws that follow.
fn change(id: Id, f: impl FnOnce(&mut DrawState)) {
    with_render(id, |e| {
        e.shared = None;
        f(&mut e.state);
    });
}

// ---- Queues ---------------------------------------------------------------------------

fn new_command_buffer(m: &mut dyn Machine) -> Result<()> {
    let queue = m.x(0);
    let cb = new_object(Obj::CommandBuffer(CommandBuffer {
        queue,
        passes: Vec::new(),
        scheduled: Vec::new(),
        completed: Vec::new(),
        drawables: Vec::new(),
        status: 0,
    }));
    ret(m, objc::autorelease(cb))
}

pub(crate) fn queue_methods() -> Vec<(&'static str, HostFn)> {
    vec![
        ("commandBuffer", new_command_buffer),
        ("commandBufferWithDescriptor:", new_command_buffer),
        ("commandBufferWithUnretainedReferences", new_command_buffer),
        ("insertDebugCaptureBoundary", |_| Ok(())),
    ]
}

// ---- Command buffers -------------------------------------------------------------------

fn attachment_texture(m: &mut dyn Machine, a: Id) -> Result<Option<Arc<Texture>>> {
    let t = objc::send(m, a, "texture", &[])?;
    Ok(texture_of(t))
}

fn render_pass_of(m: &mut dyn Machine, desc: Id) -> Result<RenderPass> {
    let colors_array = objc::send(m, desc, "colorAttachments", &[])?;
    let mut colors = Vec::new();
    let (mut width, mut height) = (0, 0);
    for i in 0..8 {
        let a = super::descriptors::element(colors_array, i);
        let texture = if a == 0 {
            None
        } else {
            attachment_texture(m, a)?
        };
        let Some(texture) = texture else {
            colors.push(None);
            continue;
        };
        width = texture.width as usize;
        height = texture.height as usize;
        let resolve = texture_of(props::get(a, "resolveTexture"));
        colors.push(Some(ColorAttachment {
            texture,
            resolve,
            load: props::get(a, "loadAction"),
            store: props::get(a, "storeAction"),
            clear: super::descriptors::clear_color_of(a),
        }));
    }
    while matches!(colors.last(), Some(None)) {
        colors.pop();
    }
    let depth_desc = objc::send(m, desc, "depthAttachment", &[])?;
    let stencil_desc = objc::send(m, desc, "stencilAttachment", &[])?;
    let depth_tex = attachment_texture(m, depth_desc)?;
    let stencil_tex = attachment_texture(m, stencil_desc)?;
    let depth = depth_tex.clone().or(stencil_tex).map(|texture| {
        if width == 0 {
            width = texture.width as usize;
            height = texture.height as usize;
        }
        DepthAttachment {
            texture,
            load: if depth_tex.is_some() {
                props::get(depth_desc, "loadAction")
            } else {
                0
            },
            clear_depth: props::get_f64(depth_desc, "clearDepth") as f32,
            clear_stencil: props::get(stencil_desc, "clearStencil") as u8,
            stencil_load: props::get(stencil_desc, "loadAction"),
        }
    });
    let label = crate::foundation::string_value(props::get(desc, "label")).unwrap_or_default();
    Ok(RenderPass {
        label,
        colors,
        depth,
        width,
        height,
        draws: Vec::new(),
    })
}

fn render_encoder(m: &mut dyn Machine) -> Result<()> {
    let (cb, desc) = (m.x(0), m.x(2));
    let pass = render_pass_of(m, desc)?;
    let (w, h) = (pass.width as f64, pass.height as f64);
    trace!(
        "render pass {}x{} ({} colours)",
        pass.width,
        pass.height,
        pass.colors.len()
    );
    let e = new_object(Obj::RenderEncoder(Box::new(RenderEncoder {
        command_buffer: cb,
        pass: Some(pass),
        state: DrawState {
            pipeline: None,
            depth_stencil: DepthStencil::default(),
            vertex: Stage::default(),
            fragment: Stage::default(),
            viewport: [0.0, 0.0, w, h, 0.0, 1.0],
            scissor: None,
            stencil_ref: [0, 0],
            cull: 0,
            winding: 0,
            blend_color: [0.0; 4],
        },
        shared: None,
    })));
    ret(m, objc::autorelease(e))
}

fn blit_encoder(m: &mut dyn Machine) -> Result<()> {
    let cb = m.x(0);
    let e = new_object(Obj::BlitEncoder(BlitEncoder {
        command_buffer: cb,
        ops: Vec::new(),
    }));
    ret(m, objc::autorelease(e))
}

fn add_handler(m: &mut dyn Machine, completed: bool) -> Result<()> {
    let (cb, block) = (m.x(0), m.x(2));
    let b = crate::blocks::copy(m, block)?;
    // A handler added after the buffer completed runs at once.
    let done = with_cb(cb, |c| c.status >= 4).unwrap_or(true);
    if done {
        crate::blocks::invoke(m, b, &[cb])?;
        return objc::release(m, b);
    }
    with_cb(cb, |c| {
        if completed {
            c.completed.push(b)
        } else {
            c.scheduled.push(b)
        }
    });
    Ok(())
}

/// Draws a render pass: on the host's GPU when it takes it, else on the
/// CPU.
pub(crate) fn run_render(p: &RenderPass) {
    if super::gpu::render(p) {
        for c in p.colors.iter().flatten() {
            super::surface::touched(c.texture.iosurface);
            if let Some(r) = &c.resolve {
                super::surface::touched(r.iosurface);
            }
        }
    } else {
        super::raster::run(p);
    }
}

fn commit(m: &mut dyn Machine) -> Result<()> {
    let cb = m.x(0);
    let Some(passes) = with_cb(cb, |c| {
        c.status = 2;
        std::mem::take(&mut c.passes)
    }) else {
        return Ok(());
    };
    // Keep the buffer alive while its handlers run.
    objc::retain(cb);
    for pass in passes {
        match pass {
            Pass::Render(p) => run_render(&p),
            Pass::Blit(ops) => run_blit(ops),
            Pass::Compute(p) => run_compute(&p),
        }
    }
    // The software rasteriser is far slower than a GPU. In a
    // deterministic run, the time the GPU takes is virtual too: the
    // committing thread waits for it, so the app drops frames as it would
    // on a slow GPU instead of drawing every one.
    crate::sched::gpu(super::raster::take_fragments());
    let scheduled = with_cb(cb, |c| {
        c.status = 3;
        std::mem::take(&mut c.scheduled)
    })
    .unwrap_or_default();
    for b in scheduled {
        crate::blocks::invoke(m, b, &[cb])?;
        objc::release(m, b)?;
    }
    let drawables = with_cb(cb, |c| std::mem::take(&mut c.drawables)).unwrap_or_default();
    for d in drawables {
        super::surface::present_drawable(m, d)?;
        objc::release(m, d)?;
    }
    let completed = with_cb(cb, |c| {
        c.status = 4;
        std::mem::take(&mut c.completed)
    })
    .unwrap_or_default();
    for b in completed {
        crate::blocks::invoke(m, b, &[cb])?;
        objc::release(m, b)?;
    }
    objc::release(m, cb)
}

pub(crate) fn buffer_methods() -> Vec<(&'static str, HostFn)> {
    vec![
        ("renderCommandEncoderWithDescriptor:", render_encoder),
        ("parallelRenderCommandEncoderWithDescriptor:", |m| ret(m, 0)),
        ("blitCommandEncoder", blit_encoder),
        ("blitCommandEncoderWithDescriptor:", blit_encoder),
        ("computeCommandEncoder", compute_encoder),
        // Concurrent dispatches may run in any order, so in order too.
        ("computeCommandEncoderWithDispatchType:", compute_encoder),
        ("computeCommandEncoderWithDescriptor:", compute_encoder),
        ("addScheduledHandler:", |m| add_handler(m, false)),
        ("addCompletedHandler:", |m| add_handler(m, true)),
        ("presentDrawable:", |m| {
            let (cb, d) = (m.x(0), m.x(2));
            objc::retain(d);
            with_cb(cb, |c| c.drawables.push(d));
            Ok(())
        }),
        ("presentDrawable:atTime:", |m| {
            let (cb, d) = (m.x(0), m.x(2));
            objc::retain(d);
            with_cb(cb, |c| c.drawables.push(d));
            Ok(())
        }),
        ("enqueue", |m| {
            let cb = m.x(0);
            with_cb(cb, |c| c.status = c.status.max(1));
            Ok(())
        }),
        ("commit", commit),
        ("waitUntilScheduled", |_| Ok(())),
        ("waitUntilCompleted", |_| Ok(())),
        ("status", |m| {
            let s = with_cb(m.x(0), |c| c.status).unwrap_or(0);
            ret(m, s)
        }),
        ("error", |m| ret(m, 0)),
        ("commandQueue", |m| {
            let q = with_cb(m.x(0), |c| c.queue).unwrap_or(0);
            ret(m, q)
        }),
        ("pushDebugGroup:", |_| Ok(())),
        ("popDebugGroup", |_| Ok(())),
        ("encodeSignalEvent:value:", |_| Ok(())),
        ("encodeWaitForEvent:value:", |_| Ok(())),
        ("GPUStartTime", |m| {
            m.set_d(0, 0.0);
            Ok(())
        }),
        ("GPUEndTime", |m| {
            m.set_d(0, 0.0);
            Ok(())
        }),
        ("kernelStartTime", |m| {
            m.set_d(0, 0.0);
            Ok(())
        }),
        ("kernelEndTime", |m| {
            m.set_d(0, 0.0);
            Ok(())
        }),
        ("retainedReferences", |m| ret(m, 1)),
        ("errorOptions", |m| ret(m, 0)),
        ("logs", |m| ret(m, crate::foundation::empty_array())),
    ]
}

// ---- Render encoders ---------------------------------------------------------------------

fn bind_buffer(m: &mut dyn Machine, fragment: bool) -> Result<()> {
    let (e, b, offset, index) = (m.x(0), m.x(2), m.x(3) as usize, m.x(4) as usize);
    let bound = buffer_of(b).map(|mem| Bound { mem, offset });
    change(e, |s| {
        let stage = if fragment {
            &mut s.fragment
        } else {
            &mut s.vertex
        };
        if let Some(slot) = stage.buffers.get_mut(index) {
            *slot = bound;
        }
    });
    Ok(())
}

/// A copy of `len` bytes the app passed by pointer, bound as a buffer.
fn copy_bytes(bytes: u64, len: usize) -> Bound {
    let ptr = mem::alloc(len.max(16));
    // SAFETY: the app passes `len` readable bytes.
    unsafe { std::ptr::copy_nonoverlapping(bytes as *const u8, ptr as *mut u8, len) };
    Bound {
        mem: Arc::new(BufferMem {
            ptr,
            len,
            owned: true,
        }),
        offset: 0,
    }
}

fn bind_bytes(m: &mut dyn Machine, fragment: bool) -> Result<()> {
    let (e, bytes, len, index) = (m.x(0), m.x(2), m.x(3) as usize, m.x(4) as usize);
    let bound = copy_bytes(bytes, len);
    change(e, |s| {
        let stage = if fragment {
            &mut s.fragment
        } else {
            &mut s.vertex
        };
        if let Some(slot) = stage.buffers.get_mut(index) {
            *slot = Some(bound);
        }
    });
    Ok(())
}

fn bind_offset(m: &mut dyn Machine, fragment: bool) -> Result<()> {
    let (e, offset, index) = (m.x(0), m.x(2) as usize, m.x(3) as usize);
    change(e, |s| {
        let stage = if fragment {
            &mut s.fragment
        } else {
            &mut s.vertex
        };
        if let Some(Some(b)) = stage.buffers.get_mut(index) {
            b.offset = offset;
        }
    });
    Ok(())
}

fn bind_texture(m: &mut dyn Machine, fragment: bool) -> Result<()> {
    let (e, t, index) = (m.x(0), m.x(2), m.x(3) as usize);
    let t = texture_of(t);
    change(e, |s| {
        let stage = if fragment {
            &mut s.fragment
        } else {
            &mut s.vertex
        };
        if let Some(slot) = stage.textures.get_mut(index) {
            *slot = t;
        }
    });
    Ok(())
}

fn bind_sampler(m: &mut dyn Machine, fragment: bool) -> Result<()> {
    let (e, sampler, index) = (m.x(0), m.x(2), m.x(3) as usize);
    let sampler = with_obj(sampler, |o| match o {
        Obj::Sampler(s) => Some(*s),
        _ => None,
    })
    .flatten();
    change(e, |s| {
        let stage = if fragment {
            &mut s.fragment
        } else {
            &mut s.vertex
        };
        if let Some(slot) = stage.samplers.get_mut(index) {
            *slot = sampler;
        }
    });
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn draw(
    e: Id,
    primitive: u64,
    start: usize,
    count: usize,
    instances: usize,
    base_instance: usize,
    base_vertex: i64,
    index: Option<Index>,
) {
    if count == 0 || instances == 0 {
        return;
    }
    with_render(e, |enc| {
        let state = enc
            .shared
            .get_or_insert_with(|| Arc::new(enc.state.clone()))
            .clone();
        if let Some(pass) = enc.pass.as_mut() {
            pass.draws.push(Draw {
                state,
                primitive,
                start,
                count,
                instances,
                base_instance,
                base_vertex,
                index,
            });
        }
    });
}

fn draw_indexed(m: &mut dyn Machine, instances: usize, base_vertex: i64, base_instance: usize) {
    let (e, primitive, count, kind, buffer, offset) = (
        m.x(0),
        m.x(2),
        m.x(3) as usize,
        m.x(4),
        m.x(5),
        m.x(6) as usize,
    );
    let Some(mem) = buffer_of(buffer) else {
        return;
    };
    let index = Index { kind, mem, offset };
    draw(
        e,
        primitive,
        0,
        count,
        instances,
        base_instance,
        base_vertex,
        Some(index),
    );
}

fn end_render(m: &mut dyn Machine) -> Result<()> {
    let e = m.x(0);
    let Some((cb, pass)) = with_render(e, |enc| (enc.command_buffer, enc.pass.take())) else {
        return Ok(());
    };
    if let Some(pass) = pass {
        trace!("pass {:?}: {} draws", pass.label, pass.draws.len());
        with_cb(cb, |c| c.passes.push(Pass::Render(pass)));
    }
    Ok(())
}

fn stack(m: &dyn Machine, i: u64) -> u64 {
    // SAFETY: stack arguments are 8-byte slots from `sp`.
    unsafe { mem::read::<u64>(m.sp() + 8 * i) }
}

pub(crate) fn render_methods() -> Vec<(&'static str, HostFn)> {
    vec![
        ("setRenderPipelineState:", |m| {
            let (e, p) = (m.x(0), m.x(2));
            let p = with_obj(p, |o| match o {
                Obj::Pipeline(p) => Some(p.clone()),
                _ => None,
            })
            .flatten();
            change(e, |s| s.pipeline = p);
            Ok(())
        }),
        ("setDepthStencilState:", |m| {
            let (e, d) = (m.x(0), m.x(2));
            let d = with_obj(d, |o| match o {
                Obj::DepthStencil(d) => Some(*d),
                _ => None,
            })
            .flatten()
            .unwrap_or_default();
            change(e, |s| s.depth_stencil = d);
            Ok(())
        }),
        ("setVertexBuffer:offset:atIndex:", |m| bind_buffer(m, false)),
        ("setFragmentBuffer:offset:atIndex:", |m| bind_buffer(m, true)),
        ("setVertexBytes:length:atIndex:", |m| bind_bytes(m, false)),
        ("setFragmentBytes:length:atIndex:", |m| bind_bytes(m, true)),
        ("setVertexBufferOffset:atIndex:", |m| bind_offset(m, false)),
        ("setFragmentBufferOffset:atIndex:", |m| bind_offset(m, true)),
        ("setVertexTexture:atIndex:", |m| bind_texture(m, false)),
        ("setFragmentTexture:atIndex:", |m| bind_texture(m, true)),
        ("setVertexSamplerState:atIndex:", |m| bind_sampler(m, false)),
        ("setFragmentSamplerState:atIndex:", |m| bind_sampler(m, true)),
        ("setViewport:", |m| {
            let (e, p) = (m.x(0), m.x(2));
            let mut v = [0.0; 6];
            for (i, x) in v.iter_mut().enumerate() {
                // SAFETY: an MTLViewport is six doubles, passed by reference.
                *x = unsafe { mem::read::<f64>(p + 8 * i as u64) };
            }
            change(e, |s| s.viewport = v);
            Ok(())
        }),
        ("setScissorRect:", |m| {
            let (e, p) = (m.x(0), m.x(2));
            let mut r = [0usize; 4];
            for (i, x) in r.iter_mut().enumerate() {
                // SAFETY: an MTLScissorRect is four NSUIntegers, by reference.
                *x = unsafe { mem::read::<u64>(p + 8 * i as u64) } as usize;
            }
            change(e, |s| s.scissor = Some(r));
            Ok(())
        }),
        ("setStencilReferenceValue:", |m| {
            let (e, v) = (m.x(0), m.x(2) as u32);
            change(e, |s| s.stencil_ref = [v, v]);
            Ok(())
        }),
        ("setStencilFrontReferenceValue:backReferenceValue:", |m| {
            let (e, f, b) = (m.x(0), m.x(2) as u32, m.x(3) as u32);
            change(e, |s| s.stencil_ref = [f, b]);
            Ok(())
        }),
        ("setCullMode:", |m| {
            let (e, v) = (m.x(0), m.x(2));
            change(e, |s| s.cull = v);
            Ok(())
        }),
        ("setFrontFacingWinding:", |m| {
            let (e, v) = (m.x(0), m.x(2));
            change(e, |s| s.winding = v);
            Ok(())
        }),
        ("setBlendColorRed:green:blue:alpha:", |m| {
            let e = m.x(0);
            let c = [0, 1, 2, 3].map(|i| props::float_bits(m.d(i)) as f32);
            change(e, |s| s.blend_color = c);
            Ok(())
        }),
        ("setTriangleFillMode:", |_| Ok(())),
        ("setDepthClipMode:", |_| Ok(())),
        ("setDepthBias:slopeScale:clamp:", |_| Ok(())),
        ("setVisibilityResultMode:offset:", |_| Ok(())),
        ("useResource:usage:", |_| Ok(())),
        ("useResource:usage:stages:", |_| Ok(())),
        ("useHeap:", |_| Ok(())),
        ("memoryBarrierWithScope:afterStages:beforeStages:", |_| Ok(())),
        ("textureBarrier", |_| Ok(())),
        ("pushDebugGroup:", |_| Ok(())),
        ("popDebugGroup", |_| Ok(())),
        ("insertDebugSignpost:", |_| Ok(())),
        ("drawPrimitives:vertexStart:vertexCount:", |m| {
            draw(m.x(0), m.x(2), m.x(3) as usize, m.x(4) as usize, 1, 0, 0, None);
            Ok(())
        }),
        ("drawPrimitives:vertexStart:vertexCount:instanceCount:", |m| {
            draw(m.x(0), m.x(2), m.x(3) as usize, m.x(4) as usize, m.x(5) as usize, 0, 0, None);
            Ok(())
        }),
        ("drawPrimitives:vertexStart:vertexCount:instanceCount:baseInstance:", |m| {
            let (i, b) = (m.x(5) as usize, m.x(6) as usize);
            draw(m.x(0), m.x(2), m.x(3) as usize, m.x(4) as usize, i, b, 0, None);
            Ok(())
        }),
        ("drawIndexedPrimitives:indexCount:indexType:indexBuffer:indexBufferOffset:", |m| {
            draw_indexed(m, 1, 0, 0);
            Ok(())
        }),
        (
            "drawIndexedPrimitives:indexCount:indexType:indexBuffer:indexBufferOffset:instanceCount:",
            |m| {
                let i = m.x(7) as usize;
                draw_indexed(m, i, 0, 0);
                Ok(())
            },
        ),
        (
            "drawIndexedPrimitives:indexCount:indexType:indexBuffer:indexBufferOffset:instanceCount:baseVertex:baseInstance:",
            |m| {
                let (i, bv, bi) = (m.x(7) as usize, stack(m, 0) as i64, stack(m, 1) as usize);
                draw_indexed(m, i, bv, bi);
                Ok(())
            },
        ),
        ("endEncoding", end_render),
    ]
}

// ---- Blit encoders -----------------------------------------------------------------------

fn push_blit(e: Id, op: BlitOp) {
    with_blit(e, |b| b.ops.push(op));
}

fn end_blit(m: &mut dyn Machine) -> Result<()> {
    let e = m.x(0);
    let Some((cb, ops)) = with_blit(e, |b| (b.command_buffer, std::mem::take(&mut b.ops))) else {
        return Ok(());
    };
    with_cb(cb, |c| c.passes.push(Pass::Blit(ops)));
    Ok(())
}

pub(crate) fn blit_methods() -> Vec<(&'static str, HostFn)> {
    use super::texture::pair;
    vec![
        (
            "copyFromTexture:sourceSlice:sourceLevel:sourceOrigin:sourceSize:toTexture:destinationSlice:destinationLevel:destinationOrigin:",
            |m| {
                let (e, src, level, origin, size, dst) = (m.x(0), m.x(2), m.x(4), m.x(5), m.x(6), m.x(7));
                let (dlevel, dorigin) = (stack(m, 1), stack(m, 2));
                if let (Some(src), Some(dst), 0, 0) = (texture_of(src), texture_of(dst), level, dlevel) {
                    push_blit(e, BlitOp::CopyTexture { src, dst, from: pair(origin), size: pair(size), to: pair(dorigin) });
                }
                Ok(())
            },
        ),
        ("copyFromTexture:toTexture:", |m| {
            let (e, src, dst) = (m.x(0), m.x(2), m.x(3));
            if let (Some(src), Some(dst)) = (texture_of(src), texture_of(dst)) {
                let size = (src.width as usize, src.height as usize);
                push_blit(e, BlitOp::CopyTexture { src, dst, from: (0, 0), size, to: (0, 0) });
            }
            Ok(())
        }),
        (
            "copyFromBuffer:sourceOffset:sourceBytesPerRow:sourceBytesPerImage:sourceSize:toTexture:destinationSlice:destinationLevel:destinationOrigin:",
            buffer_to_texture,
        ),
        (
            "copyFromBuffer:sourceOffset:sourceBytesPerRow:sourceBytesPerImage:sourceSize:toTexture:destinationSlice:destinationLevel:destinationOrigin:options:",
            buffer_to_texture,
        ),
        (
            "copyFromTexture:sourceSlice:sourceLevel:sourceOrigin:sourceSize:toBuffer:destinationOffset:destinationBytesPerRow:destinationBytesPerImage:",
            |m| {
                let (e, src, level, origin, size, dst) = (m.x(0), m.x(2), m.x(4), m.x(5), m.x(6), m.x(7));
                let (offset, bpr) = (stack(m, 0) as usize, stack(m, 1) as usize);
                if let (Some(src), Some(dst), 0) = (texture_of(src), buffer_of(dst), level) {
                    push_blit(e, BlitOp::TextureToBuffer { src, from: pair(origin), size: pair(size), dst, offset, bytes_per_row: bpr });
                }
                Ok(())
            },
        ),
        ("copyFromBuffer:sourceOffset:toBuffer:destinationOffset:size:", |m| {
            let (e, src, so, dst, d_o, len) = (m.x(0), m.x(2), m.x(3) as usize, m.x(4), m.x(5) as usize, m.x(6) as usize);
            if let (Some(src), Some(dst)) = (buffer_of(src), buffer_of(dst)) {
                push_blit(e, BlitOp::BufferToBuffer { src, src_offset: so, dst, dst_offset: d_o, len });
            }
            Ok(())
        }),
        ("fillBuffer:range:value:", |m| {
            let (e, dst, start, len, value) = (m.x(0), m.x(2), m.x(3) as usize, m.x(4) as usize, m.x(5) as u8);
            if let Some(dst) = buffer_of(dst) {
                push_blit(e, BlitOp::Fill { dst, start, len, value });
            }
            Ok(())
        }),
        ("generateMipmapsForTexture:", |_| Ok(())),
        ("synchronizeResource:", |_| Ok(())),
        ("synchronizeTexture:slice:level:", |_| Ok(())),
        ("optimizeContentsForGPUAccess:", |_| Ok(())),
        ("optimizeContentsForCPUAccess:", |_| Ok(())),
        ("updateFence:", |_| Ok(())),
        ("waitForFence:", |_| Ok(())),
        ("pushDebugGroup:", |_| Ok(())),
        ("popDebugGroup", |_| Ok(())),
        ("insertDebugSignpost:", |_| Ok(())),
        ("endEncoding", end_blit),
    ]
}

fn buffer_to_texture(m: &mut dyn Machine) -> Result<()> {
    let (e, src, offset, bpr, size, dst) = (
        m.x(0),
        m.x(2),
        m.x(3) as usize,
        m.x(4) as usize,
        m.x(6),
        m.x(7),
    );
    let (level, origin) = (stack(m, 1), stack(m, 2));
    if let (Some(src), Some(dst), 0) = (buffer_of(src), texture_of(dst), level) {
        push_blit(
            e,
            BlitOp::BufferToTexture {
                src,
                offset,
                bytes_per_row: bpr,
                size: super::texture::pair(size),
                dst,
                to: super::texture::pair(origin),
            },
        );
    }
    Ok(())
}

fn run_blit(ops: Vec<BlitOp>) {
    use super::texture::Region;
    for op in ops {
        match op {
            BlitOp::CopyTexture {
                src,
                dst,
                from,
                size,
                to,
            } => {
                dst.copy_from(&src, from.0, from.1, size.0, size.1, to.0, to.1);
                super::surface::touched(dst.iosurface);
            }
            BlitOp::BufferToTexture {
                src,
                offset,
                bytes_per_row,
                size,
                dst,
                to,
            } => {
                let r = Region {
                    x: to.0,
                    y: to.1,
                    w: size.0,
                    h: size.1,
                };
                let rows = size.1.saturating_sub(1) * bytes_per_row + size.0 * dst.bpp();
                if offset + rows <= src.len {
                    dst.replace(r, src.ptr + offset as u64, bytes_per_row);
                }
            }
            BlitOp::TextureToBuffer {
                src,
                from,
                size,
                dst,
                offset,
                bytes_per_row,
            } => {
                let r = Region {
                    x: from.0,
                    y: from.1,
                    w: size.0,
                    h: size.1,
                };
                let rows = size.1.saturating_sub(1) * bytes_per_row + size.0 * src.bpp();
                if offset + rows <= dst.len {
                    src.read_into(r, dst.ptr + offset as u64, bytes_per_row);
                }
            }
            BlitOp::BufferToBuffer {
                src,
                src_offset,
                dst,
                dst_offset,
                len,
            } => {
                if src_offset + len <= src.len && dst_offset + len <= dst.len {
                    // SAFETY: both ranges are in bounds; they may overlap.
                    unsafe {
                        std::ptr::copy(
                            (src.ptr + src_offset as u64) as *const u8,
                            (dst.ptr + dst_offset as u64) as *mut u8,
                            len,
                        )
                    };
                }
            }
            BlitOp::Fill {
                dst,
                start,
                len,
                value,
            } => {
                if start + len <= dst.len {
                    // SAFETY: the range is in bounds.
                    unsafe {
                        std::ptr::write_bytes((dst.ptr + start as u64) as *mut u8, value, len)
                    };
                }
            }
        }
    }
}

// ---- Compute encoders ---------------------------------------------------------------------

fn compute_encoder(m: &mut dyn Machine) -> Result<()> {
    let cb = m.x(0);
    let e = new_object(Obj::ComputeEncoder(Box::new(ComputeEncoder {
        command_buffer: cb,
        pipeline: None,
        stage: Stage::default(),
        shared: None,
        threadgroup: [0; 31],
        dispatches: Vec::new(),
    })));
    ret(m, objc::autorelease(e))
}

fn with_compute<R>(id: Id, f: impl FnOnce(&mut ComputeEncoder) -> R) -> Option<R> {
    with_obj(id, |o| match o {
        Obj::ComputeEncoder(e) => Some(f(e)),
        _ => None,
    })
    .flatten()
}

/// Changes what the dispatches that follow see.
fn change_compute(id: Id, f: impl FnOnce(&mut Stage)) {
    with_compute(id, |e| {
        e.shared = None;
        f(&mut e.stage);
    });
}

/// An `MTLSize` passed by reference.
fn size(ptr: u64) -> [u32; 3] {
    // SAFETY: an MTLSize is three NSUIntegers.
    std::array::from_fn(|k| {
        unsafe { mem::read::<u64>(ptr + 8 * k as u64) }.min(u32::MAX as u64) as u32
    })
}

/// Records a dispatch of `threads` threads in groups of `group`.
fn dispatch(e: Id, threads: [u32; 3], group: [u32; 3]) {
    if threads.contains(&0) || group.contains(&0) {
        return;
    }
    with_compute(e, |enc| {
        let Some(pipeline) = enc.pipeline.clone() else {
            return;
        };
        let stage = enc
            .shared
            .get_or_insert_with(|| Arc::new(enc.stage.clone()))
            .clone();
        let threadgroup = enc
            .threadgroup
            .iter()
            .enumerate()
            .filter(|(_, l)| **l != 0)
            .map(|(i, l)| (i as u32, *l))
            .collect();
        enc.dispatches.push(Dispatch {
            pipeline,
            stage,
            threadgroup,
            grid: Grid { threads, group },
        });
    });
}

fn end_compute(m: &mut dyn Machine) -> Result<()> {
    let e = m.x(0);
    let label = crate::foundation::string_value(props::get(e, "label")).unwrap_or_default();
    let Some((cb, dispatches)) = with_compute(e, |enc| {
        (enc.command_buffer, std::mem::take(&mut enc.dispatches))
    }) else {
        return Ok(());
    };
    trace!("compute pass {label:?}: {} dispatches", dispatches.len());
    if !dispatches.is_empty() {
        with_cb(cb, |c| {
            c.passes
                .push(Pass::Compute(ComputePass { label, dispatches }))
        });
    }
    Ok(())
}

pub(crate) fn compute_methods() -> Vec<(&'static str, HostFn)> {
    let nothing: HostFn = |_| Ok(());
    let mut methods: Vec<(&'static str, HostFn)> = vec![
        ("setComputePipelineState:", |m| {
            let (e, p) = (m.x(0), m.x(2));
            let p = with_obj(p, |o| match o {
                Obj::ComputePipeline(p) => Some(p.clone()),
                _ => None,
            })
            .flatten();
            with_compute(e, |enc| enc.pipeline = p);
            Ok(())
        }),
        ("setBuffer:offset:atIndex:", |m| {
            let (e, b, offset, index) = (m.x(0), m.x(2), m.x(3) as usize, m.x(4) as usize);
            let bound = buffer_of(b).map(|mem| Bound { mem, offset });
            change_compute(e, |s| {
                if let Some(slot) = s.buffers.get_mut(index) {
                    *slot = bound;
                }
            });
            Ok(())
        }),
        ("setBuffers:offsets:withRange:", |m| {
            let (e, buffers, offsets, start, len) =
                (m.x(0), m.x(2), m.x(3), m.x(4) as usize, m.x(5) as usize);
            for i in 0..len {
                // SAFETY: the app passes `len` buffers and offsets.
                let (b, offset) = unsafe {
                    (
                        mem::read::<u64>(buffers + 8 * i as u64),
                        mem::read::<u64>(offsets + 8 * i as u64) as usize,
                    )
                };
                let bound = buffer_of(b).map(|mem| Bound { mem, offset });
                change_compute(e, |s| {
                    if let Some(slot) = s.buffers.get_mut(start + i) {
                        *slot = bound;
                    }
                });
            }
            Ok(())
        }),
        ("setBytes:length:atIndex:", |m| {
            let (e, bytes, len, index) = (m.x(0), m.x(2), m.x(3) as usize, m.x(4) as usize);
            let bound = copy_bytes(bytes, len);
            change_compute(e, |s| {
                if let Some(slot) = s.buffers.get_mut(index) {
                    *slot = Some(bound);
                }
            });
            Ok(())
        }),
        ("setBufferOffset:atIndex:", |m| {
            let (e, offset, index) = (m.x(0), m.x(2) as usize, m.x(3) as usize);
            change_compute(e, |s| {
                if let Some(Some(b)) = s.buffers.get_mut(index) {
                    b.offset = offset;
                }
            });
            Ok(())
        }),
        ("setTexture:atIndex:", |m| {
            let (e, t, index) = (m.x(0), m.x(2), m.x(3) as usize);
            let t = texture_of(t);
            change_compute(e, |s| {
                if let Some(slot) = s.textures.get_mut(index) {
                    *slot = t;
                }
            });
            Ok(())
        }),
        ("setSamplerState:atIndex:", |m| {
            let (e, sampler, index) = (m.x(0), m.x(2), m.x(3) as usize);
            let sampler = with_obj(sampler, |o| match o {
                Obj::Sampler(s) => Some(*s),
                _ => None,
            })
            .flatten();
            change_compute(e, |s| {
                if let Some(slot) = s.samplers.get_mut(index) {
                    *slot = sampler;
                }
            });
            Ok(())
        }),
        ("setThreadgroupMemoryLength:atIndex:", |m| {
            let (e, len, index) = (m.x(0), m.x(2), m.x(3) as usize);
            with_compute(e, |enc| {
                if let Some(l) = enc.threadgroup.get_mut(index) {
                    *l = len.min(u32::MAX as u64) as u32;
                }
            });
            Ok(())
        }),
        ("dispatchThreadgroups:threadsPerThreadgroup:", |m| {
            let (e, groups, group) = (m.x(0), size(m.x(2)), size(m.x(3)));
            let threads = std::array::from_fn(|k| groups[k].saturating_mul(group[k]));
            dispatch(e, threads, group);
            Ok(())
        }),
        ("dispatchThreads:threadsPerThreadgroup:", |m| {
            let (e, threads, group) = (m.x(0), size(m.x(2)), size(m.x(3)));
            dispatch(e, threads, group);
            Ok(())
        }),
        ("endEncoding", end_compute),
    ];
    for s in [
        "setImageblockWidth:height:",
        "memoryBarrierWithScope:",
        "memoryBarrierWithResources:count:",
        "useResource:usage:",
        "useResources:count:usage:",
        "useHeap:",
        "updateFence:",
        "waitForFence:",
        "pushDebugGroup:",
        "popDebugGroup",
        "insertDebugSignpost:",
    ] {
        methods.push((s, nothing));
    }
    methods
}

/// Runs a compute pass: on the host's GPU if it takes it, otherwise
/// dispatch by dispatch on the CPU.
fn run_compute(pass: &ComputePass) {
    if super::gpu::compute(pass) {
        return;
    }
    for d in &pass.dispatches {
        match &d.pipeline.program {
            Some(p) => p.dispatch(&d.stage, &d.grid, &d.threadgroup),
            None => trace!("skipped a dispatch of {}", d.pipeline.name),
        }
    }
}
