//! Handing render and compute passes to the host's GPU
//! ([`crate::host::gpu`]).

use std::sync::Arc;

use super::command::{
    Bound, ComputePass as CommandComputePass, Draw as CommandDraw, RenderPass as CommandPass, Stage,
};
use crate::host::gpu::{
    Attribute, Blend, Bytes, ColorAttachment, ComputePass, DepthAttachment, DepthStencil, Dispatch,
    Draw, Image, Layout, RenderPass, Resources, Sampler, Shader, StencilFace,
};

/// Runs `pass` on the host's GPU, if it has one that takes it. Returns
/// false when the pass is still to be run.
pub(crate) fn compute(pass: &CommandComputePass) -> bool {
    compute_on(crate::host::current().gpu(), pass)
}

pub(crate) fn compute_on(gpu: &dyn crate::host::gpu::Gpu, pass: &CommandComputePass) -> bool {
    if !gpu.available() {
        return false;
    }
    let simd = gpu.subgroup_width() == Some(32);
    // The translations, kept alive while the host sees the pass.
    let mut kernels: Vec<(u64, Arc<Shader>)> = Vec::new();
    for d in &pass.dispatches {
        let Some(program) = d.pipeline.program.as_ref() else {
            continue;
        };
        if !simd && program.uses_simd() {
            return false;
        }
        let Some(layout) = program.layout(&d.stage, d.grid.group, &d.threadgroup) else {
            return false;
        };
        let Some(kernel) = program.kernel(&layout) else {
            return false;
        };
        kernels.push(kernel);
    }
    let mut k = kernels.iter();
    let dispatches = pass
        .dispatches
        .iter()
        .filter(|d| d.pipeline.program.is_some())
        .map(|d| {
            let (key, kernel) = k.next().expect("one translation a dispatch");
            Dispatch {
                kernel,
                kernel_key: *key,
                resources: resources(&d.stage),
                threads: d.grid.threads,
                group: d.grid.group,
                stage: &d.stage,
            }
        })
        .collect();
    let host_pass = ComputePass {
        label: &pass.label,
        dispatches,
    };
    if !gpu.compute(&host_pass) {
        return false;
    }
    for d in &pass.dispatches {
        if let Some(p) = &d.pipeline.program {
            for t in super::air::written_textures(p.entry(), &d.stage) {
                super::surface::touched(t.iosurface);
            }
        }
    }
    true
}

/// Draws `pass` on the host's GPU, if it has one that takes it. Returns
/// false when the pass is still to be drawn.
pub(crate) fn render(pass: &CommandPass) -> bool {
    let gpu = crate::host::current().gpu();
    if !gpu.available() {
        return false;
    }
    let Some(host_pass) = describe(pass) else {
        return false;
    };
    gpu.render(&host_pass)
}

fn bytes(mem: &super::BufferMem, offset: usize) -> Bytes<'_> {
    let len = mem.len.saturating_sub(offset);
    let data = if len == 0 {
        &[][..]
    } else {
        // SAFETY: the buffer's memory is `len` bytes from `offset`. The
        // app may write it meanwhile, as Metal allows.
        unsafe { std::slice::from_raw_parts((mem.ptr + offset as u64) as *const u8, len) }
    };
    Bytes {
        key: mem.ptr,
        offset,
        data,
    }
}

fn bound(b: &Bound) -> Bytes<'_> {
    bytes(&b.mem, b.offset)
}

fn resources(stage: &Stage) -> Resources<'_> {
    Resources {
        buffers: stage
            .buffers
            .iter()
            .enumerate()
            .filter_map(|(i, b)| Some((i as u32, bound(b.as_ref()?))))
            .collect(),
        textures: stage
            .textures
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                Some((
                    i as u32,
                    Image {
                        texture: t.as_ref()?,
                    },
                ))
            })
            .collect(),
        samplers: stage
            .samplers
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                let s = s.as_ref()?;
                Some((
                    i as u32,
                    Sampler {
                        min_linear: s.min_linear,
                        mag_linear: s.mag_linear,
                        address: s.address,
                        normalized: s.normalized,
                    },
                ))
            })
            .collect(),
    }
}

fn face(f: &super::StencilFace) -> StencilFace {
    StencilFace {
        compare: f.compare,
        fail: f.fail,
        depth_fail: f.depth_fail,
        pass: f.pass,
        read_mask: f.read_mask,
        write_mask: f.write_mask,
    }
}

fn draw<'a>(pass: &CommandPass, d: &'a CommandDraw) -> Option<Draw<'a>> {
    let state = &*d.state;
    let pipeline = state.pipeline.as_deref()?;
    let (vs, fs) = (pipeline.vertex.as_ref()?, pipeline.fragment.as_ref()?);
    let colors = pass.colors.len().max(1);
    let attributes: Vec<Attribute> = pipeline
        .attributes
        .iter()
        .enumerate()
        .filter_map(|(i, a)| {
            let a = a.as_ref()?;
            Some(Attribute {
                location: i as u32,
                format: a.format,
                offset: a.offset,
                buffer: a.buffer,
            })
        })
        .collect();
    let mut layouts: Vec<(u32, Layout)> = Vec::new();
    for a in &attributes {
        let b = a.buffer as u32;
        if !layouts.iter().any(|(i, _)| *i == b) {
            let l = pipeline
                .layouts
                .get(b as usize)
                .copied()
                .unwrap_or_default();
            layouts.push((
                b,
                Layout {
                    stride: l.stride,
                    step: l.step,
                    rate: l.rate,
                },
            ));
        }
    }
    let ds = &state.depth_stencil;
    Some(Draw {
        vertex: vs.shader()?,
        vertex_key: vs.id,
        fragment: fs.shader()?,
        fragment_key: fs.id,
        blend: pipeline.colors[..colors.min(8)]
            .iter()
            .map(|c| Blend {
                enabled: c.blending,
                src_rgb: c.src_rgb,
                dst_rgb: c.dst_rgb,
                op_rgb: c.op_rgb,
                src_alpha: c.src_alpha,
                dst_alpha: c.dst_alpha,
                op_alpha: c.op_alpha,
                write_mask: c.write_mask,
            })
            .collect(),
        attributes,
        layouts,
        vertex_resources: resources(&state.vertex),
        fragment_resources: resources(&state.fragment),
        depth_stencil: DepthStencil {
            depth_compare: ds.depth_compare,
            depth_write: ds.depth_write,
            front: face(&ds.front),
            back: face(&ds.back),
        },
        primitive: d.primitive,
        start: d.start as u32,
        count: d.count as u32,
        instances: d.instances as u32,
        base_instance: d.base_instance as u32,
        base_vertex: d.base_vertex as i32,
        index: d
            .index
            .as_ref()
            .map(|ix| (bytes(&ix.mem, ix.offset), ix.kind == 1)),
        viewport: state.viewport,
        scissor: state
            .scissor
            .map(|[x, y, w, h]| [x as u32, y as u32, w as u32, h as u32]),
        stencil_ref: state.stencil_ref,
        cull: state.cull,
        winding: state.winding,
        blend_color: state.blend_color,
    })
}

/// The pass as the host sees it, or `None` when one of its draws can't go
/// to a GPU.
fn describe(pass: &CommandPass) -> Option<RenderPass<'_>> {
    let colors = pass
        .colors
        .iter()
        .map(|c| {
            c.as_ref().map(|c| ColorAttachment {
                image: Image {
                    texture: &c.texture,
                },
                // Load action 2 is clear.
                clear: (c.load == 2).then(|| c.clear.map(f64::from)),
                // Store actions: 1 store, 2 resolve, 3 store and resolve.
                store: matches!(c.store, 1 | 3) || c.resolve.is_none(),
                resolve: match c.store {
                    2 | 3 => c.resolve.as_deref().map(|texture| Image { texture }),
                    _ => None,
                },
            })
        })
        .collect();
    let depth = pass.depth.as_ref().map(|d| DepthAttachment {
        image: Image {
            texture: &d.texture,
        },
        clear_depth: (d.load == 2).then_some(d.clear_depth),
        clear_stencil: (d.stencil_load == 2).then_some(d.clear_stencil),
    });
    let draws = pass
        .draws
        .iter()
        .filter(|d| d.state.pipeline.is_some())
        .map(|d| draw(pass, d))
        .collect::<Option<Vec<_>>>()?;
    Some(RenderPass {
        label: &pass.label,
        width: pass.width as u32,
        height: pass.height as u32,
        colors,
        depth,
        draws,
    })
}
