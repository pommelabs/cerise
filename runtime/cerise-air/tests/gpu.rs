//! Runs every translated fragment shader in Flutter's Impeller library on
//! a GPU (a software one is fine) and compares each pixel with the CPU
//! interpreter running the original AIR. The two share only the bitcode
//! reader, so agreement checks the translation.
//!
//! Inputs are made up: varyings vary across the screen, buffers are
//! filled from each struct's field list, textures are a pattern. Without a
//! GPU adapter the test says so and passes.

use std::collections::HashMap;

use cerise_air::air::{Arg, Field};
use cerise_air::interp::{Derivatives, Level, Machine, Textures, Val};
use cerise_air::{Library, ResourceKind};

const W: u32 = 32;
const H: u32 = 32;
const TEX: u32 = 8;

fn hash(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9e37_79b9) ^ b.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    0.05 + 0.9 * (x % 1000) as f32 / 1000.0
}

fn f16(x: f32) -> u16 {
    // Round-to-nearest conversion for normal values in range.
    let bits = x.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let e = ((bits >> 23) & 0xff) as i32 - 112;
    if x == 0.0 || e <= 0 {
        return sign;
    }
    let m = bits & 0x7f_ffff;
    sign | ((((e as u32) << 10) | (m >> 13)) as u16 + ((m >> 12) & 1) as u16)
}

/// A buffer's bytes, filled field by field.
fn fill(slot: u32, fields: &[Field]) -> Vec<u8> {
    let end = fields.iter().map(|f| f.offset + f.size).max().unwrap_or(0);
    let mut out = vec![0u8; (end.max(256) as usize).div_ceil(16) * 16];
    if fields.is_empty() {
        for (i, w) in out.chunks_mut(4).enumerate() {
            w.copy_from_slice(&hash(slot, i as u32).to_le_bytes());
        }
        return out;
    }
    for f in fields {
        let half = f.ty.starts_with("half");
        let int = f.ty.starts_with("int") || f.ty.starts_with("uint") || f.ty.starts_with("short");
        let boolean = f.ty.starts_with("bool");
        let elem = if half {
            2
        } else if boolean {
            1
        } else {
            4
        };
        let n = (f.size / elem) as usize;
        for i in 0..n {
            let at = f.offset as usize + i * elem as usize;
            let v = hash(slot * 1000 + f.offset, i as u32);
            if boolean {
                out[at] = (v > 0.5) as u8;
            } else if int {
                out[at..at + 4].copy_from_slice(&2u32.to_le_bytes());
            } else if half {
                out[at..at + 2].copy_from_slice(&f16(v).to_le_bytes());
            } else {
                out[at..at + 4].copy_from_slice(&v.to_le_bytes());
            }
        }
    }
    out
}

fn texel(x: u32, y: u32, c: u32) -> u8 {
    let v = (x * 37 + y * 91 + c * 53) % 256;
    // Mostly opaque, so shaders that unpremultiply don't magnify
    // filtering differences.
    if c == 3 {
        (160 + v % 96) as u8
    } else {
        v as u8
    }
}

struct Pattern;

impl Textures for Pattern {
    fn sample(&self, _t: u32, _s: u32, coord: [f32; 2], _l: Level) -> [f32; 4] {
        // Bilinear, clamped to the edge, as the GPU sampler is set up.
        let px = coord[0] * TEX as f32 - 0.5;
        let py = coord[1] * TEX as f32 - 0.5;
        let (x0, y0) = (px.floor(), py.floor());
        let (fx, fy) = (px - x0, py - y0);
        let at = |x: f32, y: f32, c: u32| {
            let x = (x as i32).clamp(0, TEX as i32 - 1) as u32;
            let y = (y as i32).clamp(0, TEX as i32 - 1) as u32;
            texel(x, y, c) as f32 / 255.0
        };
        std::array::from_fn(|c| {
            let c = c as u32;
            let top = at(x0, y0, c) * (1.0 - fx) + at(x0 + 1.0, y0, c) * fx;
            let bottom = at(x0, y0 + 1.0, c) * (1.0 - fx) + at(x0 + 1.0, y0 + 1.0, c) * fx;
            top * (1.0 - fy) + bottom * fy
        })
    }
}

/// The value of component `k` of the varying at `location` at a point in
/// clip space.
fn varying(location: u32, k: u32, x: f32, y: f32) -> f32 {
    let a = 0.2 + 0.1 * ((location * 4 + k) % 7) as f32;
    let b = 0.25 * ((location + k) % 3) as f32;
    let c = 0.25 * ((location + 2 * k) % 3) as f32;
    a + b * x + c * y
}

fn wgsl_type(module: &naga::Module, ty: naga::Handle<naga::Type>) -> (String, u32) {
    match &module.types[ty].inner {
        naga::TypeInner::Scalar(s) if s.kind == naga::ScalarKind::Float => ("f32".into(), 1),
        naga::TypeInner::Scalar(_) => ("u32".into(), 1),
        naga::TypeInner::Vector { size, scalar } => {
            let n = *size as u32;
            let s = if scalar.kind == naga::ScalarKind::Float {
                "f32"
            } else {
                "u32"
            };
            (format!("vec{n}<{s}>"), n)
        }
        other => panic!("varying of type {other:?}"),
    }
}

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    name: String,
}

fn gpu() -> Option<Gpu> {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
        apply_limit_buckets: false,
    }))
    .ok()?;
    let info = adapter.get_info();
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("cerise-air test"),
        required_limits: adapter.limits(),
        ..Default::default()
    }))
    .ok()?;
    Some(Gpu {
        device,
        queue,
        name: format!("{:?}: {}", info.backend, info.name),
    })
}

/// Draws a fragment shader over the whole target on the GPU and returns
/// each pixel of its first output.
fn draw(gpu: &Gpu, lib: &Library, name: &str) -> Result<Vec<[f32; 4]>, String> {
    let shader = lib
        .translate(name, &Default::default())
        .map_err(|e| e.to_string())?;
    let fragment_wgsl = shader.wgsl().map_err(|e| e.to_string())?;
    let module = &shader.module;
    let ep = &module.entry_points[0];
    // A vertex shader feeding the fragment shader's inputs.
    let mut fields = vec!["@builtin(position) p: vec4<f32>".to_string()];
    let mut sets = Vec::new();
    for arg in &ep.function.arguments {
        if let Some(naga::Binding::Location {
            location,
            interpolation,
            sampling,
            ..
        }) = &arg.binding
        {
            let (ty, n) = wgsl_type(module, arg.ty);
            let interp = match interpolation {
                Some(naga::Interpolation::Flat) => "flat",
                Some(naga::Interpolation::Linear) => "linear",
                _ => "perspective",
            };
            let samp = match sampling {
                Some(naga::Sampling::Centroid) => "centroid",
                Some(naga::Sampling::Sample) => "sample",
                Some(naga::Sampling::First) => "first",
                Some(naga::Sampling::Either) => "either",
                _ => "center",
            };
            fields.push(format!(
                "@location({location}) @interpolate({interp}, {samp}) v{location}: {ty}"
            ));
            let comps: Vec<String> = (0..n)
                .map(|k| {
                    let a = varying(*location, k, 0.0, 0.0);
                    let b = varying(*location, k, 1.0, 0.0) - a;
                    let c = varying(*location, k, 0.0, 1.0) - a;
                    format!("{a:?} + {b:?} * x + {c:?} * y")
                })
                .collect();
            let value = if n == 1 {
                comps[0].clone()
            } else {
                format!("{ty}({})", comps.join(", "))
            };
            let value = if ty.starts_with("u32") || ty.contains("<u32>") {
                format!("{ty}({value})")
            } else {
                value
            };
            sets.push(format!("o.v{location} = {value};"));
        }
    }
    let vertex_wgsl = format!(
        "struct O {{ {} }}\n@vertex fn vs(@builtin(vertex_index) i: u32) -> O {{\n var o: O;\n let x = select(-1.0, 3.0, i == 1u);\n let y = select(-1.0, 3.0, i == 2u);\n o.p = vec4<f32>(x, y, 0.0, 1.0);\n {}\n return o;\n}}\n",
        fields.join(", "),
        sets.join("\n ")
    );
    let device = &gpu.device;
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let vs = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("vs"),
        source: wgpu::ShaderSource::Wgsl(vertex_wgsl.clone().into()),
    });
    let fs = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(name),
        source: wgpu::ShaderSource::Wgsl(fragment_wgsl.into()),
    });
    // Resources.
    let (_, entry) = lib.entry(name).expect("entry");
    let mut layout_entries = Vec::new();
    let mut buffers = Vec::new();
    for r in &shader.resources {
        layout_entries.push(wgpu::BindGroupLayoutEntry {
            binding: r.binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: match &r.kind {
                ResourceKind::Buffer { writable } => wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage {
                        read_only: !writable,
                    },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                ResourceKind::Texture { .. } => wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                ResourceKind::Sampler => {
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)
                }
                ResourceKind::Dispatch => unreachable!("only kernels have a grid"),
            },
            count: None,
        });
        if let ResourceKind::Buffer { .. } = r.kind {
            let fields = entry
                .args
                .iter()
                .find_map(|a| match a {
                    Arg::Buffer { slot, fields, .. } if *slot == r.slot => Some(fields.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            buffers.push((r.slot, fill(r.slot, &fields)));
        }
    }
    let group1 = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &layout_entries,
    });
    let group0 = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(&group0), Some(&group1)],
        immediate_size: 0,
    });
    let outputs = match &ep.function.result {
        Some(r) => match &module.types[r.ty].inner {
            naga::TypeInner::Struct { members, .. } => members
                .iter()
                .filter(|m| matches!(m.binding, Some(naga::Binding::Location { .. })))
                .count(),
            _ => 1,
        },
        None => 0,
    };
    let targets: Vec<Option<wgpu::ColorTargetState>> = (0..outputs)
        .map(|_| {
            Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Rgba32Float,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })
        })
        .collect();
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(name),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &vs,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &fs,
            entry_point: Some(&shader.entry_point),
            compilation_options: Default::default(),
            targets: &targets,
        }),
        multiview_mask: None,
        cache: None,
    });
    // Bindings.
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: TEX,
            height: TEX,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let pixels: Vec<u8> = (0..TEX * TEX * 4)
        .map(|i| texel((i / 4) % TEX, (i / 4) / TEX, i % 4))
        .collect();
    gpu.queue.write_texture(
        texture.as_image_copy(),
        &pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(TEX * 4),
            rows_per_image: Some(TEX),
        },
        wgpu::Extent3d {
            width: TEX,
            height: TEX,
            depth_or_array_layers: 1,
        },
    );
    let view = texture.create_view(&Default::default());
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    let gpu_buffers: Vec<(u32, wgpu::Buffer)> = buffers
        .iter()
        .map(|(slot, bytes)| {
            let b = device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: bytes.len() as u64,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            gpu.queue.write_buffer(&b, 0, bytes);
            (*slot, b)
        })
        .collect();
    let entries: Vec<wgpu::BindGroupEntry> = shader
        .resources
        .iter()
        .map(|r| wgpu::BindGroupEntry {
            binding: r.binding,
            resource: match r.kind {
                ResourceKind::Buffer { .. } => gpu_buffers
                    .iter()
                    .find(|(s, _)| *s == r.slot)
                    .unwrap()
                    .1
                    .as_entire_binding(),
                ResourceKind::Texture { .. } => wgpu::BindingResource::TextureView(&view),
                ResourceKind::Sampler => wgpu::BindingResource::Sampler(&sampler),
                ResourceKind::Dispatch => unreachable!("only kernels have a grid"),
            },
        })
        .collect();
    let bind1 = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &group1,
        entries: &entries,
    });
    let bind0 = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &group0,
        entries: &[],
    });
    let target_textures: Vec<wgpu::Texture> = (0..outputs.max(1))
        .map(|_| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: W,
                    height: H,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        })
        .collect();
    let target_views: Vec<wgpu::TextureView> = target_textures
        .iter()
        .map(|t| t.create_view(&Default::default()))
        .collect();
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let attachments: Vec<Option<wgpu::RenderPassColorAttachment>> = target_views
            .iter()
            .take(outputs)
            .map(|v| {
                Some(wgpu::RenderPassColorAttachment {
                    view: v,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })
            })
            .collect();
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &attachments,
            ..Default::default()
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind0, &[]);
        pass.set_bind_group(1, &bind1, &[]);
        pass.draw(0..3, 0..1);
    }
    let row = W * 16;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (row * H) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        target_textures[0].as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(H),
            },
        },
        wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
    );
    gpu.queue.submit([encoder.finish()]);
    if let Some(e) = pollster::block_on(scope.pop()) {
        return Err(format!("{e}\nvertex shader:\n{vertex_wgsl}"));
    }
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let data = slice.get_mapped_range().expect("mapped").to_vec();
    Ok(data
        .chunks(16)
        .map(|p| {
            std::array::from_fn(|c| f32::from_le_bytes(p[c * 4..c * 4 + 4].try_into().unwrap()))
        })
        .collect())
}

/// The same pixels from the CPU interpreter.
fn interpret(lib: &Library, name: &str) -> Result<Vec<[f32; 4]>, String> {
    let (module, entry) = lib.entry(name).expect("entry");
    let constants = HashMap::new();
    let mut buffers = HashMap::new();
    for a in &entry.args {
        if let Arg::Buffer { slot, fields, .. } = a {
            buffers.insert(*slot, fill(*slot, fields));
        }
    }
    let uses_derivatives = module
        .functions
        .iter()
        .any(|f| f.name.starts_with("air.dfd") || f.name.starts_with("air.fwidth"));
    let run = |px: u32, py: u32, d: Derivatives| -> Result<(Vec<f32>, Derivatives), String> {
        {
            let x = (px as f32 + 0.5) / W as f32 * 2.0 - 1.0;
            let y = 1.0 - (py as f32 + 0.5) / H as f32 * 2.0;
            let mut inputs = HashMap::new();
            let Some(cerise_air::ir::Type::Function { params, .. }) =
                module.types.get(module.functions[entry.function].ty)
            else {
                return Err("no function type".into());
            };
            for (i, a) in entry.args.iter().enumerate() {
                let n = match module.types.get(params[i]) {
                    Some(cerise_air::ir::Type::Vector(n, _)) => *n,
                    _ => 1,
                };
                match a {
                    Arg::Varying { location, .. } => {
                        let comps: Vec<Val> = (0..n)
                            .map(|k| Val::F(varying(*location, k, x, y)))
                            .collect();
                        inputs.insert(
                            i,
                            if n == 1 {
                                comps[0].clone()
                            } else {
                                Val::Agg(comps)
                            },
                        );
                    }
                    Arg::Position => {
                        inputs.insert(
                            i,
                            Val::Agg(vec![
                                Val::F(px as f32 + 0.5),
                                Val::F(py as f32 + 0.5),
                                Val::F(0.0),
                                Val::F(1.0),
                            ]),
                        );
                    }
                    _ => {}
                }
            }
            let mut machine = Machine::new(module, &constants, &Pattern);
            machine.derivatives = d;
            let result = machine
                .run_entry(&entry, &inputs, &buffers)
                .map_err(|e| e.0)?;
            let first = result.first().cloned().unwrap_or(Val::I(0));
            let v: Vec<f32> = match first {
                Val::Agg(c) => c.iter().map(|x| x.f()).collect(),
                x => vec![x.f()],
            };
            Ok((v, machine.derivatives))
        }
    };
    let mut out = Vec::new();
    for py in 0..H {
        for px in 0..W {
            let d = if uses_derivatives {
                let record = |x, y| -> Result<Vec<Val>, String> {
                    match run(x, y, Derivatives::Record(Vec::new()))?.1 {
                        Derivatives::Record(v) => Ok(v),
                        _ => Ok(Vec::new()),
                    }
                };
                // The other pixel of this 2x2 quad's row and column.
                Derivatives::Use {
                    dx: record(px ^ 1, py)?,
                    dy: record(px, py ^ 1)?,
                    sx: if px % 2 == 0 { 1.0 } else { -1.0 },
                    sy: if py % 2 == 0 { 1.0 } else { -1.0 },
                    next: 0,
                }
            } else {
                Derivatives::Zero
            };
            let (v, _) = run(px, py, d)?;
            out.push(std::array::from_fn(|c| v.get(c).copied().unwrap_or(0.0)));
        }
    }
    Ok(out)
}

#[test]
fn fragment_shaders_match_interpreter() {
    let Some(gpu) = gpu() else {
        eprintln!("skipped: no GPU adapter");
        return;
    };
    eprintln!("on {}", gpu.name);
    let only = std::env::var("AIR_ONLY").ok();
    let mut failures = Vec::new();
    for file in ["flutter-entity.metallib", "flutter-lib1.metallib"] {
        let bytes = std::fs::read(format!(
            "{}/tests/fixtures/{file}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let lib = Library::parse(&bytes).unwrap();
        for (name, stage) in lib.functions() {
            if stage != cerise_air::Stage::Fragment
                || only.as_ref().is_some_and(|o| !name.contains(o.as_str()))
            {
                continue;
            }
            // No output to compare, or framebuffer fetch.
            if name.contains("framebuffer_blend") || name.contains("imp_clip_fragment") {
                continue;
            }
            let g = draw(&gpu, &lib, &name);
            let c = interpret(&lib, &name);
            match (g, c) {
                (Ok(g), Ok(c)) => {
                    let mut bad = 0;
                    let mut worst = 0f32;
                    let mut example = None;
                    for (i, (a, b)) in g.iter().zip(&c).enumerate() {
                        let d = a
                            .iter()
                            .zip(b)
                            .map(|(x, y)| {
                                if x.is_nan() && y.is_nan() {
                                    0.0
                                } else {
                                    (x - y).abs() / (1.0 + y.abs())
                                }
                            })
                            .fold(
                                0f32,
                                |m, d| if d.is_nan() { f32::INFINITY } else { m.max(d) },
                            );
                        if d > 0.02 {
                            bad += 1;
                            if example.is_none() {
                                example = Some((i, *a, *b));
                            }
                        }
                        worst = worst.max(d);
                    }
                    eprintln!(
                        "{name}: {bad} of {} pixels differ, worst {worst:.4}",
                        g.len()
                    );
                    if bad > 0 {
                        let (i, a, b) = example.unwrap();
                        eprintln!(
                            "   at ({}, {}): gpu {a:?} cpu {b:?}",
                            i as u32 % W,
                            i as u32 / W
                        );
                        failures.push(name.clone());
                    }
                }
                (g, c) => {
                    eprintln!("{name}: gpu {:?} / cpu {:?}", g.err(), c.err());
                    failures.push(name.clone());
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} shaders differ: {failures:?}",
        failures.len()
    );
}

const VERTICES: u32 = 16;

fn strip_attributes(mut s: String) -> String {
    for pat in ["@location(", "@builtin(", "@interpolate("] {
        while let Some(at) = s.find(pat) {
            let close = s[at..].find(')').unwrap() + at;
            let end = if s[close + 1..].starts_with(' ') {
                close + 2
            } else {
                close + 1
            };
            s.replace_range(at..end, "");
        }
    }
    s.replace("@vertex\n", "")
}

/// Runs a vertex shader for [`VERTICES`] vertices on the GPU, as a compute
/// shader calling it, and returns each vertex's outputs flattened.
fn vertex_gpu(gpu: &Gpu, lib: &Library, name: &str) -> Result<Vec<Vec<f32>>, String> {
    let shader = lib
        .translate(name, &Default::default())
        .map_err(|e| e.to_string())?;
    let module = &shader.module;
    let ep = &module.entry_points[0];
    let mut text = strip_attributes(shader.wgsl().map_err(|e| e.to_string())?);
    let mut in_stride = 0;
    let mut args = Vec::new();
    for arg in &ep.function.arguments {
        let (ty, n) = wgsl_type(module, arg.ty);
        let comps: Vec<String> = (0..n)
            .map(|k| format!("vin[v * STRIDE + {}u]", in_stride + k))
            .collect();
        in_stride += n;
        args.push(if n == 1 {
            comps[0].clone()
        } else {
            format!("{ty}({})", comps.join(", "))
        });
    }
    let result = ep.function.result.as_ref().ok_or("no outputs")?;
    let naga::TypeInner::Struct { members, .. } = &module.types[result.ty].inner else {
        return Err("output not a struct".into());
    };
    let mut writes = Vec::new();
    let mut out_stride = 0;
    for m in members {
        let (_, n) = wgsl_type(module, m.ty);
        let field = format!("{}_", m.name.clone().unwrap());
        for k in 0..n {
            let comp = if n == 1 {
                format!("o.{field}")
            } else {
                format!("o.{field}[{k}]")
            };
            writes.push(format!(
                "vout[v * OUT + {}u] = f32({comp});",
                out_stride + k
            ));
        }
        out_stride += n;
    }
    text.push_str(&format!(
        "\nconst STRIDE: u32 = {}u;\nconst OUT: u32 = {out_stride}u;\n@group(1) @binding(0) var<storage, read> vin: array<f32>;\n@group(1) @binding(1) var<storage, read_write> vout: array<f32>;\n@compute @workgroup_size(1) fn test_main(@builtin(global_invocation_id) id: vec3<u32>) {{\n let v = id.x;\n let o = {}({});\n {}\n}}\n",
        in_stride.max(1),
        shader.entry_point,
        args.join(", "),
        writes.join("\n ")
    ));
    let device = &gpu.device;
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let cs = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(name),
        source: wgpu::ShaderSource::Wgsl(text.clone().into()),
    });
    let (_, entry) = lib.entry(name).expect("entry");
    let storage = |read_only| wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Storage { read_only },
        has_dynamic_offset: false,
        min_binding_size: None,
    };
    let mut res_entries = Vec::new();
    let mut res_buffers = Vec::new();
    for r in &shader.resources {
        let ResourceKind::Buffer { .. } = r.kind else {
            return Err("vertex shader with a texture".into());
        };
        res_entries.push(wgpu::BindGroupLayoutEntry {
            binding: r.binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: storage(true),
            count: None,
        });
        let fields = entry
            .args
            .iter()
            .find_map(|a| match a {
                Arg::Buffer { slot, fields, .. } if *slot == r.slot => Some(fields.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let bytes = fill(r.slot, &fields);
        let b = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: bytes.len() as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        gpu.queue.write_buffer(&b, 0, &bytes);
        res_buffers.push((r.binding, b));
    }
    let l0 = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &res_entries,
    });
    let l1 = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: storage(true),
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: storage(false),
                count: None,
            },
        ],
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(&l0), Some(&l1)],
        immediate_size: 0,
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(name),
        layout: Some(&layout),
        module: &cs,
        entry_point: Some("test_main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let vin: Vec<f32> = (0..VERTICES * in_stride.max(1))
        .map(|i| hash(7, i) * 2.0 - 1.0)
        .collect();
    let vin_b = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (vin.len() * 4) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    gpu.queue.write_buffer(
        &vin_b,
        0,
        &vin.iter()
            .flat_map(|f| f.to_le_bytes())
            .collect::<Vec<u8>>(),
    );
    let size = (VERTICES * out_stride * 4) as u64;
    let vout_b = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let read = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let g0 = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &l0,
        entries: &res_buffers
            .iter()
            .map(|(b, buf)| wgpu::BindGroupEntry {
                binding: *b,
                resource: buf.as_entire_binding(),
            })
            .collect::<Vec<_>>(),
    });
    let g1 = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &l1,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: vin_b.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: vout_b.as_entire_binding(),
            },
        ],
    });
    let mut enc = device.create_command_encoder(&Default::default());
    {
        let mut pass = enc.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &g0, &[]);
        pass.set_bind_group(1, &g1, &[]);
        pass.dispatch_workgroups(VERTICES, 1, 1);
    }
    enc.copy_buffer_to_buffer(&vout_b, 0, &read, 0, size);
    gpu.queue.submit([enc.finish()]);
    if let Some(e) = pollster::block_on(scope.pop()) {
        return Err(format!("{e}\n{text}"));
    }
    let slice = read.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let data = slice.get_mapped_range().expect("mapped").to_vec();
    let floats: Vec<f32> = data
        .chunks(4)
        .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
        .collect();
    // The CPU side, with the same inputs.
    let (m, entry) = lib.entry(name).unwrap();
    let mut buffers = HashMap::new();
    for a in &entry.args {
        if let Arg::Buffer { slot, fields, .. } = a {
            buffers.insert(*slot, fill(*slot, fields));
        }
    }
    let mut cpu = Vec::new();
    let constants = HashMap::new();
    for v in 0..VERTICES {
        let mut inputs = HashMap::new();
        let mut at = 0;
        let mut naga_arg = 0;
        for (i, a) in entry.args.iter().enumerate() {
            if let Arg::VertexInput { .. } | Arg::VertexId | Arg::InstanceId = a {
                let (_, n) = wgsl_type(module, ep.function.arguments[naga_arg].ty);
                naga_arg += 1;
                let comps: Vec<Val> = (0..n)
                    .map(|k| Val::F(vin[(v * in_stride + at + k) as usize]))
                    .collect();
                at += n;
                inputs.insert(
                    i,
                    if n == 1 {
                        comps[0].clone()
                    } else {
                        Val::Agg(comps)
                    },
                );
            }
        }
        let out = Machine::new(m, &constants, &Pattern)
            .run_entry(&entry, &inputs, &buffers)
            .map_err(|e| e.0)?;
        let flat: Vec<f32> = out
            .iter()
            .flat_map(|x| match x {
                Val::Agg(c) => c.iter().map(|y| y.f()).collect::<Vec<_>>(),
                y => vec![y.f()],
            })
            .collect();
        cpu.push(flat);
    }
    Ok((0..VERTICES as usize)
        .map(|v| {
            let g = floats[v * out_stride as usize..(v + 1) * out_stride as usize].to_vec();
            // Interleave: GPU then CPU, for the caller to compare.
            let mut both = g;
            both.extend(cpu[v].iter().copied());
            both
        })
        .collect())
}

#[test]
fn vertex_shaders_match_interpreter() {
    let Some(gpu) = gpu() else {
        eprintln!("skipped: no GPU adapter");
        return;
    };
    let mut failures = Vec::new();
    for file in ["flutter-entity.metallib", "flutter-lib1.metallib"] {
        let bytes = std::fs::read(format!(
            "{}/tests/fixtures/{file}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let lib = Library::parse(&bytes).unwrap();
        for (name, stage) in lib.functions() {
            if stage != cerise_air::Stage::Vertex {
                continue;
            }
            match vertex_gpu(&gpu, &lib, &name) {
                Ok(rows) => {
                    let mut worst = 0f32;
                    for row in &rows {
                        let n = row.len() / 2;
                        for k in 0..n {
                            let (g, c) = (row[k], row[n + k]);
                            worst = worst.max((g - c).abs() / (1.0 + c.abs()));
                        }
                    }
                    eprintln!("{name}: worst {worst:.5}");
                    if worst > 1e-3 {
                        eprintln!("   first vertex: {:?}", rows[0]);
                        failures.push(name.clone());
                    }
                }
                Err(e) => {
                    eprintln!("{name}: {e}");
                    failures.push(name.clone());
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
