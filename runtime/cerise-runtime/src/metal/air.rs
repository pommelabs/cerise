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
use std::sync::{Arc, OnceLock};

use cerise_air::air::{Arg, EntryPoint, Output};
use cerise_air::interp::{Derivatives, Level, Machine, Textures, Val};
use cerise_air::ir::{Module, Type};
use cerise_air::{ConstantValue, Library};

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

/// What a stage's textures and samplers look like to the interpreter.
pub(crate) struct StageTextures<'a>(pub &'a Stage);

impl Textures for StageTextures<'_> {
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
