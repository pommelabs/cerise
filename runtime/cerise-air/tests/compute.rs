//! Runs the kernels in `fixtures/compute` and compares what they leave in
//! their buffers and textures with what an Apple GPU left there
//! (`fixtures/compute/reference`, recorded by `make.sh` on a Mac): on the
//! CPU with the interpreter, and on a GPU (a software one is fine) with
//! the translation. Without a GPU adapter the GPU half says so and passes.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use cerise_air::air::{Access, Arg};
use cerise_air::interp::{Grid, Level, Machine, Textures};
use cerise_air::{KernelLayout, Library, ResourceKind};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/compute")
}

fn read(name: &str) -> Vec<u8> {
    std::fs::read(dir().join("reference").join(name)).unwrap()
}

#[derive(Clone, Debug)]
struct BufferCase {
    slot: u32,
    input: Vec<u8>,
    output: Vec<u8>,
    compare: String,
    /// Set with setBytes: read-only, not compared.
    constant: bool,
}

#[derive(Clone, Debug)]
struct TextureCase {
    slot: u32,
    format: String,
    width: u32,
    height: u32,
    input: Option<Vec<u8>>,
    output: Vec<u8>,
    compare: String,
}

#[derive(Clone, Debug)]
struct Case {
    name: String,
    kernel: String,
    grid: Grid,
    buffers: Vec<BufferCase>,
    textures: Vec<TextureCase>,
    sampler: bool,
    threadgroup: HashMap<u32, usize>,
}

fn cases() -> Vec<Case> {
    let text = String::from_utf8(read("cases.txt")).unwrap();
    let mut out = Vec::new();
    let mut case: Option<Case> = None;
    for line in text.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        let n = |i: usize| w[i].parse::<u32>().unwrap();
        match w.first().copied() {
            Some("case") => {
                let size = [n(4), n(5), n(6)];
                let group = [n(7), n(8), n(9)];
                let threads = if w[3] == "groups" {
                    std::array::from_fn(|k| size[k] * group[k])
                } else {
                    size
                };
                case = Some(Case {
                    name: w[1].into(),
                    kernel: w[2].into(),
                    grid: Grid { threads, group },
                    buffers: Vec::new(),
                    textures: Vec::new(),
                    sampler: false,
                    threadgroup: HashMap::new(),
                });
            }
            Some("buffer") => case.as_mut().unwrap().buffers.push(BufferCase {
                slot: n(1),
                input: read(w[2]),
                output: read(w[3]),
                compare: w[4].into(),
                constant: false,
            }),
            Some("bytes") => {
                let input = read(w[2]);
                case.as_mut().unwrap().buffers.push(BufferCase {
                    slot: n(1),
                    output: input.clone(),
                    input,
                    compare: "any".into(),
                    constant: true,
                })
            }
            Some("texture") => case.as_mut().unwrap().textures.push(TextureCase {
                slot: n(1),
                format: w[2].into(),
                width: n(3),
                height: n(4),
                input: (w[5] != "-").then(|| read(w[5])),
                output: read(w[6]),
                compare: w[7].into(),
            }),
            Some("sampler") => case.as_mut().unwrap().sampler = true,
            Some("threadgroup") => {
                case.as_mut()
                    .unwrap()
                    .threadgroup
                    .insert(n(1), n(2) as usize);
            }
            Some("end") => out.push(case.take().unwrap()),
            _ => {}
        }
    }
    out
}

fn bpp(format: &str) -> usize {
    match format {
        "rgba8unorm" | "rgba8uint" | "r32float" => 4,
        other => panic!("format {other}"),
    }
}

/// Textures in memory, for the interpreter.
struct CpuTextures {
    textures: RefCell<HashMap<u32, (TextureCase, Vec<u8>)>>,
}

impl CpuTextures {
    fn texel(&self, t: &TextureCase, data: &[u8], x: u32, y: u32) -> [u32; 4] {
        let at = (y * t.width + x) as usize * bpp(&t.format);
        let b = &data[at..at + 4];
        match t.format.as_str() {
            "rgba8unorm" => std::array::from_fn(|k| (b[k] as f32 / 255.0).to_bits()),
            "rgba8uint" => std::array::from_fn(|k| b[k] as u32),
            "r32float" => [
                u32::from_le_bytes(b.try_into().unwrap()),
                0,
                0,
                1f32.to_bits(),
            ],
            _ => unreachable!(),
        }
    }
}

impl Textures for CpuTextures {
    fn sample(&self, texture: u32, _sampler: u32, coord: [f32; 2], _level: Level) -> [f32; 4] {
        // Bilinear, clamped to the edge: what the cases' sampler is.
        let map = self.textures.borrow();
        let Some((t, data)) = map.get(&texture) else {
            return [0.0; 4];
        };
        let fx = coord[0] * t.width as f32 - 0.5;
        let fy = coord[1] * t.height as f32 - 0.5;
        let (x0, y0) = (fx.floor(), fy.floor());
        let (ax, ay) = (fx - x0, fy - y0);
        let at = |x: f32, y: f32| {
            let x = (x as i64).clamp(0, t.width as i64 - 1) as u32;
            let y = (y as i64).clamp(0, t.height as i64 - 1) as u32;
            self.texel(t, data, x, y).map(f32::from_bits)
        };
        let (a, b, c, d) = (
            at(x0, y0),
            at(x0 + 1.0, y0),
            at(x0, y0 + 1.0),
            at(x0 + 1.0, y0 + 1.0),
        );
        std::array::from_fn(|k| {
            let top = a[k] + (b[k] - a[k]) * ax;
            let bottom = c[k] + (d[k] - c[k]) * ax;
            top + (bottom - top) * ay
        })
    }

    fn read(&self, texture: u32, coord: [u32; 2], _lod: u32) -> [u32; 4] {
        let map = self.textures.borrow();
        match map.get(&texture) {
            Some((t, data)) if coord[0] < t.width && coord[1] < t.height => {
                self.texel(t, data, coord[0], coord[1])
            }
            _ => [0; 4],
        }
    }

    fn write(&self, texture: u32, coord: [u32; 2], _lod: u32, texel: [u32; 4]) {
        let mut map = self.textures.borrow_mut();
        let Some((t, data)) = map.get_mut(&texture) else {
            return;
        };
        if coord[0] >= t.width || coord[1] >= t.height {
            return;
        }
        let at = (coord[1] * t.width + coord[0]) as usize * bpp(&t.format);
        let b = &mut data[at..at + 4];
        match t.format.as_str() {
            "rgba8unorm" => {
                for k in 0..4 {
                    let f = f32::from_bits(texel[k]).clamp(0.0, 1.0);
                    b[k] = (f * 255.0).round() as u8;
                }
            }
            "rgba8uint" => {
                for k in 0..4 {
                    b[k] = texel[k].min(255) as u8;
                }
            }
            "r32float" => b.copy_from_slice(&texel[0].to_le_bytes()),
            _ => unreachable!(),
        }
    }

    fn size(&self, texture: u32, _lod: u32) -> [u32; 2] {
        let map = self.textures.borrow();
        map.get(&texture)
            .map_or([0; 2], |(t, _)| [t.width, t.height])
    }
}

fn f16(bits: u16) -> f32 {
    let sign = if bits >> 15 == 1 { -1.0 } else { 1.0 };
    let e = ((bits >> 10) & 31) as i32;
    let f = (bits & 1023) as f32;
    sign * if e == 0 {
        f * 2f32.powi(-24)
    } else {
        (1.0 + f / 1024.0) * 2f32.powi(e - 15)
    }
}

fn words(b: &[u8]) -> Vec<u32> {
    b.chunks(4)
        .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
        .collect()
}

/// Compares `got` with the reference `want`; returns what differs.
fn compare(mode: &str, got: &[u8], want: &[u8], simd_width: u32) -> Option<String> {
    if got.len() < want.len() {
        return Some(format!("{} bytes, expected {}", got.len(), want.len()));
    }
    let got = &got[..want.len()];
    let first = |bad: Vec<String>| {
        (!bad.is_empty()).then(|| {
            format!(
                "{} differ, first: {}",
                bad.len(),
                bad[..bad.len().min(4)].join("; ")
            )
        })
    };
    let (mode, arg) = mode.split_once(':').unwrap_or((mode, ""));
    match mode {
        "any" => None,
        "exact" => first(
            words(got)
                .iter()
                .zip(words(want))
                .enumerate()
                .filter(|(_, (g, w))| *g != w)
                .map(|(i, (g, w))| format!("word {i}: {g:#x} vs {w:#x}"))
                .collect(),
        ),
        "except" => {
            let skip: Vec<usize> = arg.split(',').map(|s| s.parse().unwrap()).collect();
            first(
                words(got)
                    .iter()
                    .zip(words(want))
                    .enumerate()
                    .filter(|(i, (g, w))| !skip.contains(i) && *g != w)
                    .map(|(i, (g, w))| format!("word {i}: {g:#x} vs {w:#x}"))
                    .collect(),
            )
        }
        "sorted32" => {
            let (mut g, mut w) = (words(got), words(want));
            g.sort();
            w.sort();
            (g != w).then(|| "different values".to_string())
        }
        "f32" | "f16" => {
            let tol: f32 = arg.parse().unwrap();
            let vals = |b: &[u8]| -> Vec<f32> {
                if mode == "f32" {
                    words(b).into_iter().map(f32::from_bits).collect()
                } else {
                    b.chunks(2)
                        .map(|c| f16(u16::from_le_bytes([c[0], c[1]])))
                        .collect()
                }
            };
            first(
                vals(got)
                    .iter()
                    .zip(vals(want))
                    .enumerate()
                    .filter(|(_, (g, w))| (*g - w).abs() > tol * w.abs().max(1.0))
                    .map(|(i, (g, w))| format!("{i}: {g} vs {w}"))
                    .collect(),
            )
        }
        "u8" => {
            let tol: i32 = arg.parse().unwrap();
            first(
                got.iter()
                    .zip(want)
                    .enumerate()
                    .filter(|(_, (g, w))| (**g as i32 - **w as i32).abs() > tol)
                    .map(|(i, (g, w))| format!("byte {i}: {g} vs {w}"))
                    .collect(),
            )
        }
        // SIMD-group results depend on the SIMD width; the reference's is
        // 32.
        "simd" => {
            if simd_width != 32 {
                return None;
            }
            let g: Vec<f32> = words(got).into_iter().map(f32::from_bits).collect();
            let w: Vec<f32> = words(want).into_iter().map(f32::from_bits).collect();
            first(
                g.iter()
                    .zip(&w)
                    .enumerate()
                    .filter(|(_, (g, w))| (**g - **w).abs() > 1e-4 * w.abs().max(1.0))
                    .map(|(i, (g, w))| format!("{i}: {g} vs {w}"))
                    .collect(),
            )
        }
        other => panic!("compare mode {other}"),
    }
}

fn library() -> Library {
    Library::parse(&std::fs::read(dir().join("compute.metallib")).unwrap()).unwrap()
}

/// What a run left in each buffer and texture, by slot.
struct Outputs {
    buffers: HashMap<u32, Vec<u8>>,
    textures: HashMap<u32, Vec<u8>>,
}

fn run_cpu(lib: &Library, case: &Case, simd_width: u32) -> Result<Outputs, String> {
    let constants = HashMap::new();
    let (m, entry) = lib
        .entry(&case.kernel)
        .ok_or(format!("no kernel {}", case.kernel))?;
    let textures = CpuTextures {
        textures: RefCell::new(
            case.textures
                .iter()
                .map(|t| {
                    let data = t
                        .input
                        .clone()
                        .unwrap_or_else(|| vec![0; (t.width * t.height) as usize * bpp(&t.format)]);
                    (t.slot, (t.clone(), data))
                })
                .collect(),
        ),
    };
    let mut machine = Machine::new(m, &constants, &textures);
    machine
        .bind(&entry, |slot| {
            case.buffers
                .iter()
                .find(|b| b.slot == slot)
                .map(|b| b.input.clone())
                .unwrap_or_default()
        })
        .map_err(|e| e.0)?;
    machine
        .dispatch(
            &entry,
            &case.grid,
            &|n| case.threadgroup.get(&n).copied().unwrap_or(0),
            simd_width,
        )
        .map_err(|e| e.0)?;
    let buffers = case
        .buffers
        .iter()
        .map(|b| {
            (
                b.slot,
                machine.buffer(&entry, b.slot).unwrap_or(&[]).to_vec(),
            )
        })
        .collect();
    let textures = textures
        .textures
        .into_inner()
        .into_iter()
        .map(|(slot, (_, data))| (slot, data))
        .collect();
    Ok(Outputs { buffers, textures })
}

/// Compares a run's outputs with the reference; `simd` is what to compare
/// SIMD-width-dependent results with instead, if anything.
fn check(case: &Case, out: &Outputs, simd: Option<&Outputs>, failures: &mut Vec<String>) {
    for b in case.buffers.iter().filter(|b| !b.constant) {
        let got = out.buffers.get(&b.slot).map_or(&[][..], |v| v.as_slice());
        let d = match (b.compare.as_str(), simd) {
            ("simd", Some(s)) => compare("exact", got, &s.buffers[&b.slot], 0),
            ("simd", None) => None,
            (mode, _) => compare(mode, got, &b.output, 0),
        };
        if let Some(d) = d {
            failures.push(format!("{} buffer {}: {d}", case.name, b.slot));
        }
    }
    for t in &case.textures {
        let got = out.textures.get(&t.slot).map_or(&[][..], |v| v.as_slice());
        if let Some(d) = compare(&t.compare, got, &t.output, 0) {
            failures.push(format!("{} texture {}: {d}", case.name, t.slot));
        }
    }
}

#[test]
fn interpreter_matches_apple_gpu() {
    let lib = library();
    let mut failures = Vec::new();
    for case in cases() {
        // Apple GPUs' SIMD groups are 32 wide.
        match run_cpu(&lib, &case, 32) {
            Ok(out) => {
                check(&case, &out, None, &mut failures);
                // SIMD-group results: the reference's, to rounding (sums
                // may add in another order).
                for b in case.buffers.iter().filter(|b| b.compare == "simd") {
                    if let Some(d) = compare("simd", &out.buffers[&b.slot], &b.output, 32) {
                        failures.push(format!("{} buffer {}: {d}", case.name, b.slot));
                    }
                }
            }
            Err(e) => failures.push(format!("{}: {e}", case.name)),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    name: String,
    /// The SIMD group (subgroup) width, when the GPU has just one.
    simd_width: Option<u32>,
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
    let optional =
        wgpu::Features::SUBGROUP | wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("cerise-air compute test"),
        required_features: adapter.features() & optional,
        required_limits: adapter.limits(),
        ..Default::default()
    }))
    .ok()?;
    Some(Gpu {
        device,
        queue,
        name: format!("{:?}: {}", info.backend, info.name),
        simd_width: (info.subgroup_min_size == info.subgroup_max_size)
            .then_some(info.subgroup_min_size),
    })
}

fn wgpu_format(f: &str) -> (wgpu::TextureFormat, naga::StorageFormat) {
    match f {
        "rgba8unorm" => (
            wgpu::TextureFormat::Rgba8Unorm,
            naga::StorageFormat::Rgba8Unorm,
        ),
        "rgba8uint" => (
            wgpu::TextureFormat::Rgba8Uint,
            naga::StorageFormat::Rgba8Uint,
        ),
        "r32float" => (wgpu::TextureFormat::R32Float, naga::StorageFormat::R32Float),
        other => panic!("format {other}"),
    }
}

fn run_gpu(gpu: &Gpu, lib: &Library, case: &Case) -> Result<Outputs, String> {
    let (_, entry) = lib.entry(&case.kernel).ok_or("no kernel")?;
    let layout = KernelLayout {
        group: case.grid.group,
        threadgroup: case
            .threadgroup
            .iter()
            .map(|(&n, &l)| (n, l as u32))
            .collect(),
        storage: entry
            .args
            .iter()
            .filter_map(|a| match a {
                Arg::Texture {
                    slot,
                    access: Access::Write | Access::ReadWrite,
                    ..
                } => {
                    let t = case.textures.iter().find(|t| t.slot == *slot)?;
                    Some((*slot, wgpu_format(&t.format).1))
                }
                _ => None,
            })
            .collect(),
        uniform: (0..3).all(|k| case.grid.threads[k].is_multiple_of(case.grid.group[k].max(1))),
    };
    let shader = lib
        .translate_kernel(&case.kernel, &HashMap::new(), &layout)
        .map_err(|e| e.to_string())?;
    let wgsl = shader.wgsl().map_err(|e| e.to_string())?;
    let device = &gpu.device;
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(&case.name),
        source: wgpu::ShaderSource::Wgsl(wgsl.clone().into()),
    });
    let mut entries = Vec::new();
    let mut resources = Vec::new();
    enum Res {
        Buffer(wgpu::Buffer, u32, usize),
        Texture(wgpu::Texture, wgpu::TextureView, u32),
        Sampler(wgpu::Sampler),
    }
    for r in &shader.resources {
        let ty = match &r.kind {
            ResourceKind::Buffer { writable } => {
                let data = case
                    .buffers
                    .iter()
                    .find(|b| b.slot == r.slot)
                    .map(|b| b.input.clone())
                    .unwrap_or_default();
                let len = data.len().max(16).div_ceil(4) * 4;
                let b = device.create_buffer(&wgpu::BufferDescriptor {
                    label: None,
                    size: len as u64,
                    usage: wgpu::BufferUsages::STORAGE
                        | wgpu::BufferUsages::COPY_DST
                        | wgpu::BufferUsages::COPY_SRC,
                    mapped_at_creation: false,
                });
                let mut padded = data.clone();
                padded.resize(len, 0);
                gpu.queue.write_buffer(&b, 0, &padded);
                resources.push(Res::Buffer(b, r.slot, data.len()));
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage {
                        read_only: !writable,
                    },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                }
            }
            ResourceKind::Dispatch => {
                let t = case.grid.threads;
                let bytes: Vec<u8> = [t[0], t[1], t[2], 0]
                    .iter()
                    .flat_map(|w| w.to_le_bytes())
                    .collect();
                let b = device.create_buffer(&wgpu::BufferDescriptor {
                    label: None,
                    size: 16,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                gpu.queue.write_buffer(&b, 0, &bytes);
                resources.push(Res::Buffer(b, u32::MAX, 0));
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                }
            }
            ResourceKind::Texture { storage, .. } => {
                let t = case
                    .textures
                    .iter()
                    .find(|t| t.slot == r.slot)
                    .ok_or("texture not in the case")?;
                let (format, _) = wgpu_format(&t.format);
                let tex = device.create_texture(&wgpu::TextureDescriptor {
                    label: None,
                    size: wgpu::Extent3d {
                        width: t.width,
                        height: t.height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING
                        | wgpu::TextureUsages::STORAGE_BINDING
                        | wgpu::TextureUsages::COPY_DST
                        | wgpu::TextureUsages::COPY_SRC,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                });
                let data = t
                    .input
                    .clone()
                    .unwrap_or_else(|| vec![0; (t.width * t.height) as usize * bpp(&t.format)]);
                gpu.queue.write_texture(
                    tex.as_image_copy(),
                    &data,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(t.width * bpp(&t.format) as u32),
                        rows_per_image: None,
                    },
                    tex.size(),
                );
                let view = tex.create_view(&Default::default());
                resources.push(Res::Texture(tex, view, r.slot));
                match storage {
                    Some(_) => wgpu::BindingType::StorageTexture {
                        access: match entry.args.iter().find_map(|a| match a {
                            Arg::Texture { slot, access, .. } if *slot == r.slot => Some(*access),
                            _ => None,
                        }) {
                            Some(Access::ReadWrite) => wgpu::StorageTextureAccess::ReadWrite,
                            _ => wgpu::StorageTextureAccess::WriteOnly,
                        },
                        format,
                        view_dimension: wgpu::TextureViewDimension::D2,
                    },
                    None => wgpu::BindingType::Texture {
                        sample_type: match t.format.as_str() {
                            "rgba8uint" => wgpu::TextureSampleType::Uint,
                            "r32float" => wgpu::TextureSampleType::Float { filterable: false },
                            _ => wgpu::TextureSampleType::Float { filterable: true },
                        },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                }
            }
            ResourceKind::Sampler => {
                resources.push(Res::Sampler(device.create_sampler(
                    &wgpu::SamplerDescriptor {
                        mag_filter: wgpu::FilterMode::Linear,
                        min_filter: wgpu::FilterMode::Linear,
                        ..Default::default()
                    },
                )));
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)
            }
        };
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: r.binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty,
            count: None,
        });
    }
    let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &entries,
    });
    let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(&bgl)],
        immediate_size: 0,
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(&case.name),
        layout: Some(&pl),
        module: &module,
        entry_point: Some(&shader.entry_point),
        compilation_options: Default::default(),
        cache: None,
    });
    let bind_entries: Vec<wgpu::BindGroupEntry> = shader
        .resources
        .iter()
        .zip(&resources)
        .map(|(r, res)| wgpu::BindGroupEntry {
            binding: r.binding,
            resource: match res {
                Res::Buffer(b, ..) => b.as_entire_binding(),
                Res::Texture(_, v, _) => wgpu::BindingResource::TextureView(v),
                Res::Sampler(s) => wgpu::BindingResource::Sampler(s),
            },
        })
        .collect();
    let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &bgl,
        entries: &bind_entries,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    {
        let mut pass = enc.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bg, &[]);
        let g = case.grid.groups();
        pass.dispatch_workgroups(g[0], g[1], g[2]);
    }
    // Read back.
    let mut reads = Vec::new();
    for res in &resources {
        match res {
            Res::Buffer(b, slot, len) if *slot != u32::MAX => {
                let size = b.size();
                let staging = device.create_buffer(&wgpu::BufferDescriptor {
                    label: None,
                    size,
                    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                enc.copy_buffer_to_buffer(b, 0, &staging, 0, size);
                reads.push((true, *slot, staging, *len, 0u32, 0u32));
            }
            Res::Texture(t, _, slot) => {
                let tc = case.textures.iter().find(|x| x.slot == *slot).unwrap();
                let row = tc.width * bpp(&tc.format) as u32;
                let padded = row.div_ceil(256) * 256;
                let staging = device.create_buffer(&wgpu::BufferDescriptor {
                    label: None,
                    size: (padded * tc.height) as u64,
                    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                enc.copy_texture_to_buffer(
                    t.as_image_copy(),
                    wgpu::TexelCopyBufferInfo {
                        buffer: &staging,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(padded),
                            rows_per_image: None,
                        },
                    },
                    t.size(),
                );
                reads.push((
                    false,
                    *slot,
                    staging,
                    (row * tc.height) as usize,
                    row,
                    padded,
                ));
            }
            _ => {}
        }
    }
    gpu.queue.submit([enc.finish()]);
    if let Some(e) = pollster::block_on(scope.pop()) {
        return Err(format!("{e}\n{wgsl}"));
    }
    let mut out = Outputs {
        buffers: HashMap::new(),
        textures: HashMap::new(),
    };
    for (is_buffer, slot, staging, len, row, padded) in reads {
        let slice = staging.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| e.to_string())?;
        let data = slice
            .get_mapped_range()
            .map_err(|e| e.to_string())?
            .to_vec();
        if is_buffer {
            out.buffers.insert(slot, data[..len].to_vec());
        } else {
            let rows: Vec<u8> = data
                .chunks(padded as usize)
                .flat_map(|r| r[..row as usize].to_vec())
                .collect();
            out.textures.insert(slot, rows);
        }
    }
    Ok(out)
}

#[test]
fn translation_matches_apple_gpu() {
    let Some(gpu) = gpu() else {
        println!("skipped: no GPU adapter");
        return;
    };
    println!("GPU: {} (SIMD width {:?})", gpu.name, gpu.simd_width);
    let lib = library();
    let mut failures = Vec::new();
    for case in cases() {
        let simd = case.buffers.iter().any(|b| b.compare == "simd");
        if simd && !gpu.device.features().contains(wgpu::Features::SUBGROUP) {
            println!("{}: skipped, no subgroups", case.name);
            continue;
        }
        let rw = case.name == "brighten"
            && !gpu
                .device
                .features()
                .contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES);
        if rw {
            println!("{}: skipped, no read-write rgba8unorm", case.name);
            continue;
        }
        match run_gpu(&gpu, &lib, &case) {
            Ok(out) => {
                println!("{}: ran", case.name);
                // SIMD-group results depend on the width: compare with the
                // interpreter at the GPU's.
                let cpu = match (simd, gpu.simd_width) {
                    (true, Some(w)) => run_cpu(&lib, &case, w).ok(),
                    _ => None,
                };
                check(&case, &out, cpu.as_ref(), &mut failures);
            }
            Err(e) => failures.push(format!("{}: {e}", case.name)),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
