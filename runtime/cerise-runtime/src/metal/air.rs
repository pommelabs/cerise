//! Running an app's own compiled shaders.
//!
//! An app's Metal libraries hold its shaders compiled to AIR.
//! [`cerise_air`]'s interpreter runs those functions themselves, once per
//! vertex and once per covered pixel, so whatever shaders an app ships
//! draw, with no per-app code.
//!
//! Varyings travel between the stages by location: location `n` takes
//! `v[4 * n..4 * n + 4]` of [`VertexOut::v`].

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use cerise_air::air::{Access, Arg, EntryPoint, Output};
use cerise_air::interp::{Derivatives, Grid, Level, Machine, Textures, Val};
use cerise_air::ir::{Module, Type};
use cerise_air::naga::StorageFormat;
use cerise_air::{ConstantValue, KernelLayout, Library, Shader};

use super::command::Stage;
use super::shaders::{FragmentIn, VertexIn, VertexOut, MAX_VARYINGS};
use super::{trace, Constant, Sampler};

/// A compiled shader library, read the first time a pipeline needs it.
pub(crate) struct AirLibrary {
    bytes: Vec<u8>,
    parsed: OnceLock<Option<Library>>,
}

impl AirLibrary {
    pub fn new(bytes: Vec<u8>) -> AirLibrary {
        AirLibrary {
            bytes,
            parsed: OnceLock::new(),
        }
    }

    fn get(&self) -> Option<&Library> {
        self.parsed
            .get_or_init(|| match Library::parse(&self.bytes) {
                Ok(l) => Some(l),
                Err(e) => {
                    trace!("can't read shader library: {e}");
                    None
                }
            })
            .as_ref()
    }

    /// The stage of the function called `name`: 1 vertex, 2 fragment,
    /// 3 kernel, as `MTLFunctionType`.
    pub fn function_type(&self, name: &str) -> Option<u64> {
        let (_, entry) = self.get()?.entry(name)?;
        Some(match entry.stage {
            cerise_air::Stage::Vertex => 1,
            cerise_air::Stage::Fragment => 2,
            _ => 3,
        })
    }
}

/// One shader function, ready to run.
pub(crate) struct Program {
    library: Arc<AirLibrary>,
    module: usize,
    entry: EntryPoint,
    constants: HashMap<u32, ConstantValue>,
    /// Each argument's component count and whether they are integers.
    params: Vec<(usize, bool)>,
    /// Whether it takes derivatives, so needs its neighbours run too.
    pub derivatives: bool,
    /// Its translation for a host GPU, made the first time one asks.
    shader: OnceLock<Option<cerise_air::Shader>>,
    /// A kernel's translations, one for each layout it was dispatched
    /// with.
    kernels: Mutex<HashMap<KernelLayout, Option<Arc<Shader>>>>,
}

impl Program {
    pub fn new(library: &Arc<AirLibrary>, name: &str, constants: &[Constant]) -> Option<Program> {
        let lib = library.get()?;
        let Some((m, entry)) = lib.entry(name) else {
            trace!("no function {name} in its library ({:?})", lib.functions());
            return None;
        };
        let module = lib.modules.iter().position(|x| std::ptr::eq(x, m))?;
        let Some(Type::Function { params, .. }) = m.types.get(m.functions[entry.function].ty)
        else {
            return None;
        };
        let params = params.iter().map(|&t| shape(m, t)).collect();
        let derivatives = m
            .functions
            .iter()
            .any(|f| f.name.starts_with("air.dfd") || f.name.starts_with("air.fwidth"));
        Some(Program {
            library: library.clone(),
            module,
            entry,
            constants: constants
                .iter()
                .map(|c| (c.index as u32, ConstantValue::Float(c.value as f64)))
                .collect(),
            params,
            derivatives,
            shader: OnceLock::new(),
            kernels: Mutex::new(HashMap::new()),
        })
    }

    /// The function translated for a GPU, or `None` when it can't be.
    pub fn shader(&self) -> Option<&cerise_air::Shader> {
        self.shader
            .get_or_init(|| {
                let lib = self.library.get()?;
                match lib.translate(&self.entry.name, &self.constants) {
                    Ok(s) => Some(s),
                    Err(e) => {
                        trace!("can't translate {}: {e}", self.entry.name);
                        None
                    }
                }
            })
            .as_ref()
    }

    /// The kernel translated for a GPU to run with `layout`, or `None`
    /// when it can't be.
    pub fn kernel(&self, layout: &KernelLayout) -> Option<Arc<Shader>> {
        let mut kernels = self.kernels.lock().unwrap_or_else(|e| e.into_inner());
        kernels
            .entry(layout.clone())
            .or_insert_with(|| {
                let lib = self.library.get()?;
                match lib.translate_kernel(&self.entry.name, &self.constants, layout) {
                    Ok(s) => Some(Arc::new(s)),
                    Err(e) => {
                        trace!("can't translate {}: {e}", self.entry.name);
                        None
                    }
                }
            })
            .clone()
    }

    /// Whether it uses SIMD-group functions, whose results depend on how
    /// many threads a SIMD group has.
    pub fn uses_simd(&self) -> bool {
        self.module()
            .functions
            .iter()
            .any(|f| f.name.starts_with("air.simd"))
            || self.entry.args.iter().any(|a| {
                matches!(
                    a,
                    Arg::ThreadIndexInSimdgroup
                        | Arg::ThreadsPerSimdgroup
                        | Arg::SimdgroupIndexInThreadgroup
                        | Arg::SimdgroupsPerThreadgroup
                )
            })
    }

    pub fn entry(&self) -> &EntryPoint {
        &self.entry
    }

    /// Runs the kernel over `grid` on the CPU. `threadgroup` gives the
    /// lengths the encoder set for threadgroup memory, by index.
    pub fn dispatch(&self, stage: &Stage, grid: &Grid, threadgroup: &[(u32, u32)]) {
        let textures = StageTextures(stage);
        let mut machine = Machine::new(self.module(), &self.constants, &textures);
        let entry = &self.entry;
        if let Err(e) = machine.bind(entry, |slot| buffer_bytes(stage, slot)) {
            trace!("{}: {}", entry.name, e.0);
            return;
        }
        let length = |n: u32| {
            threadgroup
                .iter()
                .find(|(i, _)| *i == n)
                .map_or(0, |(_, l)| *l as usize)
        };
        if let Err(e) = machine.dispatch(entry, grid, &length, SIMD_WIDTH) {
            trace!("{}: {}", entry.name, e.0);
        }
        // Write back what the kernel could write. A buffer it only reads
        // is left alone, so the CPU's writes meanwhile stay.
        for a in &entry.args {
            let Arg::Buffer {
                slot,
                writable: true,
                ..
            } = a
            else {
                continue;
            };
            let (Some(bytes), Some(Some(b))) = (
                machine.buffer(entry, *slot),
                stage.buffers.get(*slot as usize),
            ) else {
                continue;
            };
            let len = bytes.len().min(b.mem.len.saturating_sub(b.offset));
            // SAFETY: the buffer's memory is `len` bytes from its offset.
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), b.ptr() as *mut u8, len) };
        }
        for t in written_textures(entry, stage) {
            t.changed();
            super::surface::touched(t.iosurface);
        }
    }

    /// The layout a GPU translation of the kernel needs for a dispatch
    /// with `stage`'s textures, or `None` when a texture it writes has a
    /// format a GPU can't write.
    pub fn layout(
        &self,
        stage: &Stage,
        group: [u32; 3],
        threadgroup: &[(u32, u32)],
    ) -> Option<KernelLayout> {
        let mut storage = Vec::new();
        for a in &self.entry.args {
            if let Arg::Texture {
                slot,
                access: Access::Write | Access::ReadWrite,
                ..
            } = a
            {
                let t = stage.textures.get(*slot as usize)?.as_ref()?;
                storage.push((*slot, storage_format(t.format)?));
            }
        }
        Some(KernelLayout {
            group,
            threadgroup: threadgroup.to_vec(),
            storage,
        })
    }

    fn module(&self) -> &Module {
        &self.library.get().expect("parsed").modules[self.module]
    }

    fn value(&self, arg: usize, comps: &[f32]) -> Val {
        let (n, int) = self.params.get(arg).copied().unwrap_or((1, false));
        let one = |k: usize| {
            let x = comps.get(k).copied().unwrap_or(0.0);
            if int {
                Val::I(x as i64 as u64)
            } else {
                Val::F(x)
            }
        };
        if n == 1 {
            one(0)
        } else {
            Val::Agg((0..n).map(one).collect())
        }
    }
}

/// The component count of a value of type `t`, and whether it is an
/// integer.
fn shape(m: &Module, t: usize) -> (usize, bool) {
    let scalar_int = |t: usize| matches!(m.types.get(t), Some(Type::Int(_)));
    match m.types.get(t) {
        Some(Type::Vector(n, e)) => (*n as usize, scalar_int(*e)),
        Some(Type::Int(_)) => (1, true),
        _ => (1, false),
    }
}

/// Threads in a SIMD group on the CPU, as on Apple GPUs.
const SIMD_WIDTH: u32 = 32;

/// The textures a kernel can write.
pub(crate) fn written_textures<'a>(
    entry: &'a EntryPoint,
    stage: &'a Stage,
) -> impl Iterator<Item = &'a Arc<super::texture::Texture>> + 'a {
    entry.args.iter().filter_map(move |a| match a {
        Arg::Texture {
            slot,
            access: Access::Write | Access::ReadWrite,
            ..
        } => stage.textures.get(*slot as usize)?.as_ref(),
        _ => None,
    })
}

/// How a GPU sees a texture a kernel writes.
fn storage_format(format: u64) -> Option<StorageFormat> {
    use super::texture as t;
    Some(match format {
        t::R8_UNORM => StorageFormat::R8Unorm,
        t::RG8_UNORM => StorageFormat::Rg8Unorm,
        t::R16_FLOAT => StorageFormat::R16Float,
        t::RG16_FLOAT => StorageFormat::Rg16Float,
        t::R32_FLOAT => StorageFormat::R32Float,
        t::R32_UINT => StorageFormat::R32Uint,
        t::R32_SINT => StorageFormat::R32Sint,
        t::RGBA8_UNORM => StorageFormat::Rgba8Unorm,
        t::RGBA8_UINT => StorageFormat::Rgba8Uint,
        t::RGBA8_SINT => StorageFormat::Rgba8Sint,
        t::BGRA8_UNORM => StorageFormat::Bgra8Unorm,
        t::RGBA16_FLOAT => StorageFormat::Rgba16Float,
        t::RGBA16_UINT => StorageFormat::Rgba16Uint,
        t::RGBA16_SINT => StorageFormat::Rgba16Sint,
        t::RGBA32_FLOAT => StorageFormat::Rgba32Float,
        t::RGBA32_UINT => StorageFormat::Rgba32Uint,
        t::RGBA32_SINT => StorageFormat::Rgba32Sint,
        _ => return None,
    })
}

/// What a stage's textures and samplers look like to the interpreter.
pub(crate) struct StageTextures<'a>(pub &'a Stage);

impl StageTextures<'_> {
    /// Texture `n`, if `coord` is in its base level. Other levels aren't
    /// kept.
    fn at(&self, n: u32, coord: [u32; 2], lod: u32) -> Option<&super::texture::Texture> {
        let t = self.0.textures.get(n as usize)?.as_deref()?;
        (lod == 0 && coord[0] < t.width && coord[1] < t.height).then_some(t)
    }
}

impl Textures for StageTextures<'_> {
    fn read(&self, texture: u32, coord: [u32; 2], lod: u32) -> [u32; 4] {
        match self.at(texture, coord, lod) {
            Some(t) => t.read_texel(coord[0] as usize, coord[1] as usize),
            None => [0; 4],
        }
    }

    fn write(&self, texture: u32, coord: [u32; 2], lod: u32, texel: [u32; 4]) {
        if let Some(t) = self.at(texture, coord, lod) {
            t.write_texel(coord[0] as usize, coord[1] as usize, texel);
        }
    }

    fn size(&self, texture: u32, lod: u32) -> [u32; 2] {
        match self
            .0
            .textures
            .get(texture as usize)
            .and_then(|t| t.as_deref())
        {
            Some(t) => [(t.width >> lod).max(1), (t.height >> lod).max(1)],
            None => [0; 2],
        }
    }

    fn sample(&self, texture: u32, sampler: u32, coord: [f32; 2], _level: Level) -> [f32; 4] {
        let Some(Some(t)) = self.0.textures.get(texture as usize) else {
            return [0.0; 4];
        };
        let s = self
            .0
            .samplers
            .get(sampler as usize)
            .copied()
            .flatten()
            .unwrap_or(Sampler {
                min_linear: false,
                mag_linear: false,
                address: [0, 0],
                normalized: true,
            });
        super::shaders::sample(t, &s, coord)
    }
}

/// The bytes of a stage's buffer `slot`, from its bound offset on.
fn buffer_bytes(stage: &Stage, slot: u32) -> Vec<u8> {
    match stage.buffers.get(slot as usize).and_then(|b| b.as_ref()) {
        Some(b) if b.offset < b.mem.len => {
            let len = b.mem.len - b.offset;
            let mut bytes = vec![0u8; len];
            // SAFETY: the buffer's memory is `len` bytes from its offset.
            unsafe { std::ptr::copy_nonoverlapping(b.ptr() as *const u8, bytes.as_mut_ptr(), len) };
            bytes
        }
        _ => Vec::new(),
    }
}

fn floats(v: &Val) -> Vec<f32> {
    match v {
        Val::Agg(c) => c.iter().map(Val::f).collect(),
        x => vec![x.f()],
    }
}

/// Runs a vertex function for one draw.
pub(crate) struct VertexRunner<'a> {
    program: &'a Program,
    machine: Machine<'a>,
}

impl<'a> VertexRunner<'a> {
    pub fn new(
        program: &'a Program,
        stage: &'a Stage,
        textures: &'a StageTextures<'a>,
    ) -> Option<VertexRunner<'a>> {
        let mut machine = Machine::new(program.module(), &program.constants, textures);
        if let Err(e) = machine.bind(&program.entry, |slot| buffer_bytes(stage, slot)) {
            trace!("{}: {}", program.entry.name, e.0);
            return None;
        }
        Some(VertexRunner { program, machine })
    }

    pub fn run(&mut self, input: &VertexIn, out: &mut VertexOut) {
        let p = self.program;
        let mut inputs = HashMap::new();
        for (i, a) in p.entry.args.iter().enumerate() {
            let v = match a {
                Arg::VertexInput { location } => p.value(i, &input.attr(*location as usize)),
                Arg::VertexId => Val::I(input.vertex_id as u64),
                Arg::InstanceId => Val::I(input.instance_id as u64),
                _ => continue,
            };
            inputs.insert(i, v);
        }
        let result = match self.machine.run(&p.entry, &inputs) {
            Ok(r) => r,
            Err(e) => {
                trace!("{}: {}", p.entry.name, e.0);
                out.position = [0.0, 0.0, 0.0, 0.0];
                return;
            }
        };
        out.count = 0;
        for (o, v) in p.entry.outputs.iter().zip(&result) {
            match o {
                Output::Position => {
                    let f = floats(v);
                    out.position = std::array::from_fn(|k| f.get(k).copied().unwrap_or(0.0));
                }
                Output::Varying { location, .. } => {
                    let at = 4 * *location as usize;
                    for (k, x) in floats(v).into_iter().take(4).enumerate() {
                        if at + k < MAX_VARYINGS {
                            out.v[at + k] = x;
                        }
                    }
                    out.count = out.count.max((at + 4).min(MAX_VARYINGS));
                }
                _ => {}
            }
        }
    }
}

/// Runs a fragment function for one draw.
pub(crate) struct FragmentRunner<'a> {
    program: &'a Program,
    machine: Machine<'a>,
}

impl<'a> FragmentRunner<'a> {
    pub fn new(
        program: &'a Program,
        stage: &'a Stage,
        textures: &'a StageTextures<'a>,
    ) -> Option<FragmentRunner<'a>> {
        let mut machine = Machine::new(program.module(), &program.constants, textures);
        if let Err(e) = machine.bind(&program.entry, |slot| buffer_bytes(stage, slot)) {
            trace!("{}: {}", program.entry.name, e.0);
            return None;
        }
        Some(FragmentRunner { program, machine })
    }

    fn inputs(&self, input: &FragmentIn, v: &[f32], position: [f32; 4]) -> HashMap<usize, Val> {
        let p = self.program;
        let mut inputs = HashMap::new();
        for (i, a) in p.entry.args.iter().enumerate() {
            let val = match a {
                Arg::Varying { location, .. } => {
                    let at = 4 * *location as usize;
                    p.value(i, v.get(at..).unwrap_or(&[]))
                }
                Arg::Position => Val::Agg(position.iter().map(|&x| Val::F(x)).collect()),
                Arg::FrontFacing => Val::I(input.front as u64),
                Arg::SampleId => Val::I(0),
                _ => continue,
            };
            inputs.insert(i, val);
        }
        inputs
    }

    /// The colour for render target 0, or `None` when discarded.
    pub fn run(&mut self, input: &FragmentIn) -> Option<[f32; 4]> {
        let p = self.program;
        self.machine.derivatives = if p.derivatives {
            // Run the neighbours to the right and below first, as the
            // pixel's 2x2 quad would.
            let [x, y, z, w] = input.position;
            let mut record = |v: &[f32], pos: [f32; 4]| -> Vec<Val> {
                self.machine.derivatives = Derivatives::Record(Vec::new());
                let inputs = self.inputs(input, v, pos);
                let _ = self.machine.run(&p.entry, &inputs);
                match std::mem::take(&mut self.machine.derivatives) {
                    Derivatives::Record(r) => r,
                    _ => Vec::new(),
                }
            };
            let dx = record(input.vx, [x + 1.0, y, z, w]);
            let dy = record(input.vy, [x, y + 1.0, z, w]);
            Derivatives::Use {
                dx,
                dy,
                sx: 1.0,
                sy: 1.0,
                next: 0,
            }
        } else {
            Derivatives::Zero
        };
        let inputs = self.inputs(input, input.v, input.position);
        let result = match self.machine.run(&p.entry, &inputs) {
            Ok(r) => r,
            Err(e) => {
                trace!("{}: {}", p.entry.name, e.0);
                return None;
            }
        };
        if self.machine.discarded() {
            return None;
        }
        let color = p
            .entry
            .outputs
            .iter()
            .position(|o| matches!(o, Output::RenderTarget { index: 0 }))
            .and_then(|i| result.get(i))
            .or(result.first())?;
        let f = floats(color);
        Some(std::array::from_fn(|k| {
            f.get(k).copied().unwrap_or(if k == 3 { 1.0 } else { 0.0 })
        }))
    }
}

#[cfg(test)]
mod tests {
    //! Runs the kernels cerise-air checks against an Apple GPU through the
    //! runtime's own buffers and textures.

    use super::*;
    use crate::metal::command::Bound;
    use crate::metal::texture::{self, Texture};
    use crate::metal::BufferMem;
    use std::path::{Path, PathBuf};

    fn fixtures() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../cerise-air/tests/fixtures/compute")
    }

    fn read(name: &str) -> Vec<u8> {
        std::fs::read(fixtures().join("reference").join(name)).unwrap()
    }

    fn buffer(bytes: &[u8]) -> Bound {
        let ptr = crate::mem::alloc(bytes.len().max(16));
        // SAFETY: the allocation holds `bytes.len()` bytes.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len()) };
        Bound {
            mem: Arc::new(BufferMem {
                ptr,
                len: bytes.len(),
                owned: true,
            }),
            offset: 0,
        }
    }

    fn contents(b: &Bound) -> Vec<u8> {
        // SAFETY: the buffer holds `len` bytes.
        unsafe { std::slice::from_raw_parts(b.ptr() as *const u8, b.mem.len) }.to_vec()
    }

    fn pixels(t: &Texture) -> Vec<u8> {
        (0..t.height as usize)
            .flat_map(|y| unsafe { t.row(y) }.to_vec())
            .collect()
    }

    /// Checks every case whose results don't depend on thread order or
    /// SIMD width, within each comparison's tolerance.
    #[test]
    fn kernels_match_apple_gpu() {
        let bytes = std::fs::read(fixtures().join("compute.metallib")).unwrap();
        let library = Arc::new(AirLibrary::new(bytes));
        let manifest = String::from_utf8(read("cases.txt")).unwrap();
        let mut checked = 0;
        let mut failures = Vec::new();
        for case in manifest.split("\nend").filter(|c| c.contains("case ")) {
            let lines: Vec<Vec<&str>> = case
                .lines()
                .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
                .map(|l| l.split_whitespace().collect())
                .collect();
            let head = &lines[0];
            let (name, kernel) = (head[1], head[2]);
            if matches!(name, "atomics" | "simd_ops") {
                continue;
            }
            let n: Vec<u32> = head[4..10].iter().map(|x| x.parse().unwrap()).collect();
            let group = [n[3], n[4], n[5]];
            let threads = if head[3] == "groups" {
                [n[0] * group[0], n[1] * group[1], n[2] * group[2]]
            } else {
                [n[0], n[1], n[2]]
            };
            let program = Program::new(&library, kernel, &[]).unwrap();
            let mut stage = Stage::default();
            let mut threadgroup = Vec::new();
            let mut expect = Vec::new();
            for l in &lines[1..] {
                match l[0] {
                    "bytes" => {
                        stage.buffers[l[1].parse::<usize>().unwrap()] = Some(buffer(&read(l[2])))
                    }
                    "buffer" => {
                        let slot: usize = l[1].parse().unwrap();
                        stage.buffers[slot] = Some(buffer(&read(l[2])));
                        expect.push((false, slot, read(l[3]), l[4].to_string()));
                    }
                    "threadgroup" => {
                        threadgroup.push((l[1].parse().unwrap(), l[2].parse().unwrap()))
                    }
                    "texture" => {
                        let slot: usize = l[1].parse().unwrap();
                        let format = match l[2] {
                            "rgba8unorm" => texture::RGBA8_UNORM,
                            "rgba8uint" => texture::RGBA8_UINT,
                            "r32float" => texture::R32_FLOAT,
                            f => panic!("format {f}"),
                        };
                        let t = Texture::new(l[3].parse().unwrap(), l[4].parse().unwrap(), format);
                        if l[5] != "-" {
                            let src = read(l[5]);
                            let row = t.width as usize * t.bpp();
                            for (y, r) in src.chunks_exact(row).enumerate() {
                                unsafe { t.row(y) }.copy_from_slice(r);
                            }
                        }
                        stage.textures[slot] = Some(Arc::new(t));
                        expect.push((true, slot, read(l[6]), l[7].to_string()));
                    }
                    "sampler" => {
                        stage.samplers[0] = Some(Sampler {
                            min_linear: true,
                            mag_linear: true,
                            address: [0, 0],
                            normalized: true,
                        })
                    }
                    _ => {}
                }
            }
            program.dispatch(&stage, &Grid { threads, group }, &threadgroup);
            for (is_texture, slot, want, compare) in expect {
                let got = if is_texture {
                    pixels(stage.textures[slot].as_ref().unwrap())
                } else {
                    contents(stage.buffers[slot].as_ref().unwrap())
                };
                let ok = got.len() == want.len()
                    && match compare.split_once(':') {
                        Some(("u8", tol)) => {
                            let tol: i32 = tol.parse().unwrap();
                            got.iter()
                                .zip(&want)
                                .all(|(a, b)| (*a as i32 - *b as i32).abs() <= tol)
                        }
                        Some(("f32", tol)) => {
                            let tol: f32 = tol.parse().unwrap();
                            got.chunks_exact(4).zip(want.chunks_exact(4)).all(|(a, b)| {
                                let (a, b) = (
                                    f32::from_le_bytes(a.try_into().unwrap()),
                                    f32::from_le_bytes(b.try_into().unwrap()),
                                );
                                (a - b).abs() <= tol * b.abs().max(1.0)
                            })
                        }
                        Some(("f16", tol)) => {
                            let tol: f32 = tol.parse().unwrap();
                            got.chunks_exact(2).zip(want.chunks_exact(2)).all(|(a, b)| {
                                let (a, b) = (
                                    texture::half_to_f32(u16::from_le_bytes([a[0], a[1]])),
                                    texture::half_to_f32(u16::from_le_bytes([b[0], b[1]])),
                                );
                                (a - b).abs() <= tol * b.abs().max(1.0)
                            })
                        }
                        _ => got == want,
                    };
                if !ok {
                    failures.push(format!(
                        "{name}: {} {slot}",
                        if is_texture { "texture" } else { "buffer" }
                    ));
                }
                checked += 1;
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
        assert!(checked >= 15, "checked {checked}");
    }
}
