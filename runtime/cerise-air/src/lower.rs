//! Lowers one AIR entry point, and the functions it calls, to a naga
//! module.
//!
//! - Memory (buffers, module globals, `alloca`s) is modelled as arrays of
//!   32-bit words, and every load and store is lowered to word accesses at
//!   byte offsets computed from LLVM's type layout. So buffers hold exactly
//!   the bytes a Metal app writes, whatever their layout.
//! - Half-precision values are computed in 32-bit floats, and converted
//!   only where they meet memory.
//! - LLVM's branches are turned back into structured `if`s, `switch`es
//!   and loops using dominators and post-dominators. Values that cross
//!   blocks, and phis, live in local variables.
//!
//! Resources are bound at fixed places: bind group 0 for vertex and
//! compute shaders and 1 for fragment shaders, buffer `n` at binding `n`,
//! texture `n` at [`TEXTURE_BINDING`] + `n` and sampler `n` at
//! [`SAMPLER_BINDING`] + `n`.
//!
//! Kernels also read the grid's size in threads from a uniform `vec4<u32>`
//! at [`DISPATCH_BINDING`], since Metal's grids needn't be a whole number
//! of threadgroups: threads past the grid's edge return at once, and
//! threadgroup sizes and indices are those of Apple's smaller edge
//! threadgroups. Metal fixes a kernel's threadgroup size, threadgroup
//! memory lengths and written textures' formats only when it dispatches,
//! so a kernel is translated for a [`KernelLayout`].

use std::collections::{HashMap, HashSet};

use naga::{
    AddressSpace, ArraySize, BinaryOperator as Bo, Block, Expression as E, Function, Handle,
    Literal, LocalVariable, MathFunction as Mf, Scalar, ScalarKind, Span, Statement as S,
    StructMember, Type as NType, TypeInner as Ti, VectorSize,
};

use crate::air::{self, Arg, Output, Stage};
use crate::cfg::Cfg;
use crate::ir::{self, BinOp, BlockId, Body, CastOp, Const, Inst, Type, TypeId, Value, ValueId};

pub const TEXTURE_BINDING: u32 = 32;
pub const SAMPLER_BINDING: u32 = 160;
/// Where a kernel finds the grid's size: Metal's buffer indices stop at 30.
pub const DISPATCH_BINDING: u32 = 31;

/// What a kernel's translation depends on beyond its function: what Metal
/// gives it only when it dispatches.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct KernelLayout {
    /// Threads in a threadgroup.
    pub group: [u32; 3],
    /// Lengths of threadgroup memory, by index, in bytes.
    pub threadgroup: Vec<(u32, u32)>,
    /// The format of each texture it writes, by texture index.
    pub storage: Vec<(u32, naga::StorageFormat)>,
    /// Whether the grid is a whole number of threadgroups, so no thread
    /// is past its edge. When it isn't, threads past the edge return at
    /// once, so a kernel with threadgroup barriers can't be translated:
    /// a GPU needs every thread of a group to reach them.
    pub uniform: bool,
}

#[derive(Debug)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

type R<T> = Result<T, Error>;

fn fail<T>(msg: impl Into<String>) -> R<T> {
    Err(Error(msg.into()))
}

/// A value a pipeline gives a function constant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConstantValue {
    Bool(bool),
    Int(i64),
    Float(f64),
}

/// A resource the shader uses, and where it is bound.
#[derive(Clone, Debug, PartialEq)]
pub struct Resource {
    pub kind: ResourceKind,
    /// The Metal index (`[[buffer(n)]]` and so on).
    pub slot: u32,
    pub group: u32,
    pub binding: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ResourceKind {
    Buffer {
        writable: bool,
    },
    /// A texture; `storage` when the shader writes it, with its format.
    Texture {
        ty: String,
        storage: Option<naga::StorageFormat>,
    },
    Sampler,
    /// A kernel's grid size in threads, as a uniform `vec4<u32>`.
    Dispatch,
}

pub struct Lowered {
    pub module: naga::Module,
    pub entry_point: String,
    pub stage: Stage,
    pub resources: Vec<Resource>,
}

/// How a value is held while lowering.
#[derive(Clone, Copy, Debug)]
enum V {
    /// An ordinary value.
    E(Handle<E>),
    /// A pointer: a byte offset (u32) into the memory its base names.
    Ptr(Handle<E>),
    Texture(Handle<E>),
    Sampler(Handle<E>),
}

/// What memory a pointer points into.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Base {
    Global(Handle<naga::GlobalVariable>),
    Local(Handle<LocalVariable>),
    FunctionConstant(usize),
    Texture,
    Sampler,
    Null,
}

/// The size and alignment of an LLVM type in AIR's data layout.
pub(crate) fn layout_of(types: &[Type], t: TypeId) -> (u64, u64) {
    layout(types, t)
}

pub(crate) fn field_offset_of(types: &[Type], t: TypeId, i: usize) -> u64 {
    field_offset(types, t, i)
}

fn layout(types: &[Type], t: TypeId) -> (u64, u64) {
    match &types[t] {
        Type::Int(1) | Type::Int(8) => (1, 1),
        Type::Int(16) | Type::Half => (2, 2),
        Type::Int(32) | Type::Float => (4, 4),
        Type::Int(64) | Type::Double | Type::Ptr(_) => (8, 8),
        Type::Int(n) => {
            let b = (*n as u64).div_ceil(8).next_power_of_two();
            (b, b)
        }
        Type::Vector(n, e) => {
            let (es, _) = layout(types, *e);
            let size = es * *n as u64;
            let align = size.next_power_of_two();
            (align, align)
        }
        Type::Array(n, e) => {
            let (es, ea) = layout(types, *e);
            (es.div_ceil(ea) * ea * n, ea)
        }
        Type::Struct { packed, fields, .. } => {
            let mut off = 0u64;
            let mut align = 1u64;
            for &f in fields {
                let (s, a) = layout(types, f);
                let a = if *packed { 1 } else { a };
                off = off.div_ceil(a) * a + s;
                align = align.max(a);
            }
            (off.div_ceil(align) * align, align)
        }
        _ => (0, 1),
    }
}

fn alloc_size(types: &[Type], t: TypeId) -> u64 {
    let (s, a) = layout(types, t);
    s.div_ceil(a) * a
}

fn field_offset(types: &[Type], t: TypeId, index: usize) -> u64 {
    let Type::Struct { packed, fields, .. } = &types[t] else {
        return 0;
    };
    let mut off = 0u64;
    for (i, &f) in fields.iter().enumerate() {
        let (s, a) = layout(types, f);
        let a = if *packed { 1 } else { a };
        off = off.div_ceil(a) * a;
        if i == index {
            return off;
        }
        off += s;
    }
    off
}

fn half_to_f32(bits: u16) -> f32 {
    let sign = ((bits >> 15) & 1) as u32;
    let exp = ((bits >> 10) & 0x1f) as u32;
    let frac = (bits & 0x3ff) as u32;
    let v = if exp == 0 {
        (frac as f32) * 2f32.powi(-24)
    } else if exp == 31 {
        if frac == 0 {
            f32::INFINITY
        } else {
            f32::NAN
        }
    } else {
        f32::from_bits(((exp + 112) << 23) | (frac << 13))
    };
    if sign == 1 {
        -v
    } else {
        v
    }
}

pub struct Lower<'a> {
    m: &'a ir::Module,
    out: naga::Module,
    constants: &'a HashMap<u32, ConstantValue>,
    /// Function constants by global.
    fcs: HashMap<usize, u32>,
    types: HashMap<TypeId, Handle<NType>>,
    globals: HashMap<usize, Handle<naga::GlobalVariable>>,
    functions: HashMap<usize, Handle<Function>>,
    resources: Vec<Resource>,
    stage: Stage,
    layouter: naga::proc::Layouter,
    kernel: Option<&'a KernelLayout>,
    /// Memory atomics touch, which must be made of atomic words.
    atomics: HashSet<Handle<naga::GlobalVariable>>,
}

impl<'a> Lower<'a> {
    pub fn new(m: &'a ir::Module, constants: &'a HashMap<u32, ConstantValue>) -> Self {
        let fcs = air::function_constants(m)
            .into_iter()
            .map(|f| (f.global, f.index))
            .collect();
        Lower {
            m,
            out: naga::Module::default(),
            constants,
            fcs,
            types: HashMap::new(),
            globals: HashMap::new(),
            functions: HashMap::new(),
            resources: Vec::new(),
            stage: Stage::Vertex,
            layouter: Default::default(),
            kernel: None,
            atomics: HashSet::new(),
        }
    }

    /// For a kernel: the layout its dispatches use.
    pub fn with_kernel(mut self, kernel: &'a KernelLayout) -> Self {
        self.kernel = Some(kernel);
        self
    }

    fn ty(&mut self, inner: Ti) -> Handle<NType> {
        self.out
            .types
            .insert(NType { name: None, inner }, Span::UNDEFINED)
    }

    fn scalar_ty(&mut self, s: Scalar) -> Handle<NType> {
        self.ty(Ti::Scalar(s))
    }

    fn word_array(&mut self, words: Option<u32>) -> Handle<NType> {
        let base = self.scalar_ty(Scalar::U32);
        let size = match words.and_then(std::num::NonZeroU32::new) {
            Some(n) => ArraySize::Constant(n),
            None => ArraySize::Dynamic,
        };
        self.ty(Ti::Array {
            base,
            size,
            stride: 4,
        })
    }

    fn size_of(&mut self, t: Handle<NType>) -> R<naga::proc::TypeLayout> {
        self.layouter
            .update(self.out.to_ctx())
            .map_err(|e| Error(format!("layout: {e:?}")))?;
        Ok(self.layouter[t])
    }

    /// The naga type values of an LLVM type are held in.
    fn value_type(&mut self, t: TypeId) -> R<Handle<NType>> {
        if let Some(&h) = self.types.get(&t) {
            return Ok(h);
        }
        let types = &self.m.types;
        let h = match &types[t] {
            Type::Half | Type::Float | Type::Double => self.scalar_ty(Scalar::F32),
            Type::Int(1) => self.scalar_ty(Scalar::BOOL),
            Type::Int(_) => self.scalar_ty(Scalar::U32),
            Type::Vector(n, e) => {
                let size = match n {
                    2 => VectorSize::Bi,
                    3 => VectorSize::Tri,
                    4 => VectorSize::Quad,
                    _ => return fail(format!("vector of {n}")),
                };
                let scalar = match &types[*e] {
                    Type::Half | Type::Float | Type::Double => Scalar::F32,
                    Type::Int(1) => Scalar::BOOL,
                    Type::Int(_) => Scalar::U32,
                    other => return fail(format!("vector of {other:?}")),
                };
                self.ty(Ti::Vector { size, scalar })
            }
            Type::Array(n, e) => {
                let base = self.value_type(*e)?;
                let l = self.size_of(base)?;
                let stride = l.alignment.round_up(l.size);
                let n = std::num::NonZeroU32::new(*n as u32).ok_or(Error("empty array".into()))?;
                self.ty(Ti::Array {
                    base,
                    size: ArraySize::Constant(n),
                    stride,
                })
            }
            Type::Struct { fields, .. } => {
                let fields = fields.clone();
                let mut members = Vec::new();
                let mut offset = 0u32;
                let mut align = naga::proc::Alignment::ONE;
                for (i, f) in fields.iter().enumerate() {
                    let ty = self.value_type(*f)?;
                    let l = self.size_of(ty)?;
                    offset = l.alignment.round_up(offset);
                    align = align.max(l.alignment);
                    members.push(StructMember {
                        name: Some(format!("f{i}")),
                        ty,
                        binding: None,
                        offset,
                    });
                    offset += l.size;
                }
                let span = align.round_up(offset.max(1));
                self.ty(Ti::Struct { members, span })
            }
            other => return fail(format!("no value type for {other:?}")),
        };
        self.types.insert(t, h);
        Ok(h)
    }

    /// The bytes of a constant, as memory holds it.
    fn const_bytes(&self, values: &[Value], v: ValueId, out: &mut Vec<u8>) -> R<()> {
        let types = &self.m.types;
        let Some(Value::Const(t, c)) = values.get(v) else {
            return fail("non-constant initialiser");
        };
        let t = *t;
        let size = alloc_size(types, t) as usize;
        let start = out.len();
        match c {
            Const::Null | Const::Undef | Const::Poison => {}
            Const::Int(i) => {
                let b = i.to_le_bytes();
                out.extend_from_slice(&b[..size.min(16)]);
            }
            Const::Float(bits) => {
                let b = bits.to_le_bytes();
                out.extend_from_slice(&b[..size.min(8)]);
            }
            Const::Data(items) => {
                let elem = match &types[t] {
                    Type::Vector(_, e) | Type::Array(_, e) => *e,
                    _ => t,
                };
                let es = alloc_size(types, elem) as usize;
                for item in items {
                    out.extend_from_slice(&item.to_le_bytes()[..es.min(8)]);
                }
            }
            Const::Aggregate(items) => match &types[t] {
                Type::Struct { .. } => {
                    for (i, &item) in items.iter().enumerate() {
                        let off = field_offset(types, t, i) as usize;
                        out.resize(start + off, 0);
                        self.const_bytes(values, item, out)?;
                    }
                }
                _ => {
                    let elem = match &types[t] {
                        Type::Vector(_, e) | Type::Array(_, e) => *e,
                        _ => t,
                    };
                    let es = alloc_size(types, elem) as usize;
                    for (i, &item) in items.iter().enumerate() {
                        out.resize(start + i * es, 0);
                        self.const_bytes(values, item, out)?;
                    }
                }
            },
            other => return fail(format!("constant initialiser {other:?}")),
        }
        out.resize(start + size, 0);
        Ok(())
    }

    /// The word array a module global lives in.
    fn global(&mut self, g: usize) -> R<Handle<naga::GlobalVariable>> {
        if let Some(&h) = self.globals.get(&g) {
            return Ok(h);
        }
        let global = &self.m.globals[g];
        let size = alloc_size(&self.m.types, global.value_type).max(4);
        let words = size.div_ceil(4) as u32;
        let ty = self.word_array(Some(words));
        if global.address_space == 3 {
            // Threadgroup memory, which starts out zeroed.
            let h = self.out.global_variables.append(
                naga::GlobalVariable {
                    name: Some(sanitize(&global.name)),
                    space: AddressSpace::WorkGroup,
                    binding: None,
                    ty,
                    init: None,
                    memory_decorations: Default::default(),
                },
                Span::UNDEFINED,
            );
            self.globals.insert(g, h);
            return Ok(h);
        }
        let mut bytes = Vec::new();
        if let Some(init) = global.init {
            self.const_bytes(&self.m.values, init, &mut bytes)?;
        }
        bytes.resize(words as usize * 4, 0);
        let init = if bytes.iter().all(|&b| b == 0) {
            None
        } else {
            let comps = bytes
                .chunks(4)
                .map(|w| {
                    self.out.global_expressions.append(
                        E::Literal(Literal::U32(u32::from_le_bytes([w[0], w[1], w[2], w[3]]))),
                        Span::UNDEFINED,
                    )
                })
                .collect();
            Some(self.out.global_expressions.append(
                E::Compose {
                    ty,
                    components: comps,
                },
                Span::UNDEFINED,
            ))
        };
        let h = self.out.global_variables.append(
            naga::GlobalVariable {
                name: Some(sanitize(&global.name)),
                space: AddressSpace::Private,
                binding: None,
                ty,
                init,
                memory_decorations: Default::default(),
            },
            Span::UNDEFINED,
        );
        self.globals.insert(g, h);
        Ok(h)
    }

    fn resource(
        &mut self,
        kind: ResourceKind,
        slot: u32,
        ty: Handle<NType>,
    ) -> Handle<naga::GlobalVariable> {
        let group = if self.stage == Stage::Fragment { 1 } else { 0 };
        let binding = match kind {
            ResourceKind::Buffer { .. } => slot,
            ResourceKind::Texture { .. } => TEXTURE_BINDING + slot,
            ResourceKind::Sampler => SAMPLER_BINDING + slot,
            ResourceKind::Dispatch => DISPATCH_BINDING,
        };
        if let Some(r) = self
            .resources
            .iter()
            .position(|r| r.group == group && r.binding == binding)
        {
            let name = format!("r{group}_{binding}");
            if let Some((h, _)) = self
                .out
                .global_variables
                .iter()
                .find(|(_, g)| g.name.as_deref() == Some(&name))
            {
                if let ResourceKind::Buffer { writable: true } = kind {
                    self.resources[r].kind = kind;
                }
                return h;
            }
        }
        let space = match kind {
            ResourceKind::Buffer { writable } => AddressSpace::Storage {
                access: if writable {
                    naga::StorageAccess::LOAD | naga::StorageAccess::STORE
                } else {
                    naga::StorageAccess::LOAD
                },
            },
            ResourceKind::Dispatch => AddressSpace::Uniform,
            _ => AddressSpace::Handle,
        };
        let h = self.out.global_variables.append(
            naga::GlobalVariable {
                name: Some(format!("r{group}_{binding}")),
                space,
                binding: Some(naga::ResourceBinding { group, binding }),
                ty,
                init: None,
                memory_decorations: Default::default(),
            },
            Span::UNDEFINED,
        );
        self.resources.push(Resource {
            kind,
            slot,
            group,
            binding,
        });
        h
    }

    /// Lowers the entry point that function `entry` is.
    pub fn entry(mut self, entry: &air::EntryPoint) -> R<Lowered> {
        self.stage = entry.stage;
        // Static initialisers (`llvm.global_ctors`) run first.
        let mut inits = Vec::new();
        if let Some(g) = self
            .m
            .globals
            .iter()
            .position(|g| g.name == "llvm.global_ctors")
        {
            if let Some(init) = self.m.globals[g].init {
                if let Some(Value::Const(_, Const::Aggregate(items))) = self.m.values.get(init) {
                    for &item in items {
                        if let Some(Value::Const(_, Const::Aggregate(parts))) =
                            self.m.values.get(item)
                        {
                            if let Some(Value::Function(f)) =
                                parts.get(1).and_then(|&p| self.m.values.get(p))
                            {
                                inits.push(*f);
                            }
                        }
                    }
                }
            }
        }
        let mut init_handles = Vec::new();
        for f in inits {
            init_handles.push(self.function(f, None)?);
        }
        let function = self.lower_function(entry.function, Some((entry, &init_handles)))?;
        let stage = match entry.stage {
            Stage::Vertex => naga::ShaderStage::Vertex,
            Stage::Fragment => naga::ShaderStage::Fragment,
            Stage::Kernel => naga::ShaderStage::Compute,
        };
        // Memory atomics touch holds atomic words.
        let atomic_word = self.ty(Ti::Atomic(Scalar::U32));
        for g in std::mem::take(&mut self.atomics) {
            let ty = self.out.global_variables[g].ty;
            if let Ti::Array { size, stride, .. } = self.out.types[ty].inner {
                self.out.global_variables[g].ty = self.ty(Ti::Array {
                    base: atomic_word,
                    size,
                    stride,
                });
            }
        }
        let name = sanitize(&entry.name);
        self.out.entry_points.push(naga::EntryPoint {
            name: name.clone(),
            stage,
            early_depth_test: None,
            workgroup_size: if entry.stage == Stage::Kernel {
                self.kernel.map_or([1, 1, 1], |k| k.group.map(|n| n.max(1)))
            } else {
                [0, 0, 0]
            },
            workgroup_size_overrides: None,
            function,
            mesh_info: None,
            task_payload: None,
            incoming_ray_payload: None,
        });
        Ok(Lowered {
            module: self.out,
            entry_point: name,
            stage: entry.stage,
            resources: self.resources,
        })
    }

    /// A function the entry point calls.
    fn function(&mut self, f: usize, _: Option<()>) -> R<Handle<Function>> {
        if let Some(&h) = self.functions.get(&f) {
            return Ok(h);
        }
        let func = self.lower_function(f, None)?;
        let h = self.out.functions.append(func, Span::UNDEFINED);
        self.functions.insert(f, h);
        Ok(h)
    }

    fn lower_function(
        &mut self,
        f: usize,
        entry: Option<(&air::EntryPoint, &[Handle<Function>])>,
    ) -> R<Function> {
        let m = self.m;
        let func = &m.functions[f];
        let Some(body) = &func.body else {
            return fail(format!("call to undefined function {}", func.name));
        };
        let Type::Function { ret, params, .. } = m.types[func.ty].clone() else {
            return fail("function without a function type");
        };
        let mut nf = Function {
            name: Some(sanitize(&func.name)),
            ..Default::default()
        };
        let mut args: Vec<Option<V>> = vec![None; params.len()];
        let mut bases: HashMap<usize, Base> = HashMap::new();
        let mut arg_exprs = Vec::new();
        let mut out_struct = None;
        let mut kernel_inputs = None;
        if let Some((ep, _)) = entry.filter(|(ep, _)| ep.stage == Stage::Kernel) {
            // Every kernel takes these, to place itself in the grid.
            let uvec3 = self.ty(Ti::Vector {
                size: VectorSize::Tri,
                scalar: Scalar::U32,
            });
            let u32t = self.scalar_ty(Scalar::U32);
            let builtin = |nf: &mut Function, name: &str, ty, b| {
                nf.arguments.push(naga::FunctionArgument {
                    name: Some(name.into()),
                    ty,
                    binding: Some(naga::Binding::BuiltIn(b)),
                });
                nf.arguments.len() as u32 - 1
            };
            let mut k = KernelInputs {
                gid: builtin(&mut nf, "gid", uvec3, naga::BuiltIn::GlobalInvocationId),
                lid: builtin(&mut nf, "lid", uvec3, naga::BuiltIn::LocalInvocationId),
                wgid: builtin(&mut nf, "wgid", uvec3, naga::BuiltIn::WorkGroupId),
                groups: builtin(&mut nf, "groups", uvec3, naga::BuiltIn::NumWorkGroups),
                lane: None,
                width: None,
                simd_group: None,
                simd_groups: None,
                args: Vec::new(),
            };
            for (i, a) in ep.args.iter().enumerate() {
                match a {
                    Arg::ThreadIndexInSimdgroup if k.lane.is_none() => {
                        k.lane = Some(builtin(
                            &mut nf,
                            "lane",
                            u32t,
                            naga::BuiltIn::SubgroupInvocationId,
                        ))
                    }
                    Arg::ThreadsPerSimdgroup if k.width.is_none() => {
                        k.width = Some(builtin(&mut nf, "width", u32t, naga::BuiltIn::SubgroupSize))
                    }
                    Arg::SimdgroupIndexInThreadgroup if k.simd_group.is_none() => {
                        k.simd_group = Some(builtin(
                            &mut nf,
                            "simd_group",
                            u32t,
                            naga::BuiltIn::SubgroupId,
                        ))
                    }
                    Arg::SimdgroupsPerThreadgroup if k.simd_groups.is_none() => {
                        k.simd_groups = Some(builtin(
                            &mut nf,
                            "simd_groups",
                            u32t,
                            naga::BuiltIn::NumSubgroups,
                        ))
                    }
                    _ => {}
                }
                if is_kernel_input(a) {
                    k.args
                        .push((i, a.clone(), params.get(i).copied().unwrap_or(0)));
                }
            }
            kernel_inputs = Some(k);
        }
        if let Some((ep, _)) = entry {
            for (i, &p) in params.iter().enumerate() {
                let kind = ep.args.get(i).cloned().unwrap_or(Arg::Other(String::new()));
                if ep.stage == Stage::Kernel && is_kernel_input(&kind) {
                    continue;
                }
                let binding = match &kind {
                    Arg::VertexInput { location } => Some(naga::Binding::Location {
                        location: *location,
                        interpolation: None,
                        sampling: None,
                        blend_src: None,
                        per_primitive: false,
                    }),
                    Arg::Varying {
                        location,
                        interpolation,
                        sampling,
                    } => Some(location_binding(*location, *interpolation, *sampling)),
                    Arg::Position => Some(naga::Binding::BuiltIn(naga::BuiltIn::Position {
                        invariant: false,
                    })),
                    Arg::FrontFacing => Some(naga::Binding::BuiltIn(naga::BuiltIn::FrontFacing)),
                    Arg::VertexId => Some(naga::Binding::BuiltIn(naga::BuiltIn::VertexIndex)),
                    Arg::InstanceId => Some(naga::Binding::BuiltIn(naga::BuiltIn::InstanceIndex)),
                    Arg::SampleId => Some(naga::Binding::BuiltIn(naga::BuiltIn::SampleIndex)),
                    Arg::ThreadPositionInGrid => {
                        Some(naga::Binding::BuiltIn(naga::BuiltIn::GlobalInvocationId))
                    }
                    Arg::ThreadPositionInThreadgroup => {
                        Some(naga::Binding::BuiltIn(naga::BuiltIn::LocalInvocationId))
                    }
                    Arg::ThreadgroupPositionInGrid => {
                        Some(naga::Binding::BuiltIn(naga::BuiltIn::WorkGroupId))
                    }
                    _ => None,
                };
                match kind {
                    Arg::Buffer { slot, space: 3, .. } => {
                        // Threadgroup memory the encoder sizes.
                        let len = self
                            .kernel
                            .and_then(|k| k.threadgroup.iter().find(|(n, _)| *n == slot))
                            .map(|&(_, len)| len)
                            .unwrap_or(0);
                        if len == 0 {
                            return fail(format!("threadgroup memory {slot} has no length"));
                        }
                        let ty = self.word_array(Some(len.div_ceil(4)));
                        let g = self.out.global_variables.append(
                            naga::GlobalVariable {
                                name: Some(format!("threadgroup{slot}")),
                                space: AddressSpace::WorkGroup,
                                binding: None,
                                ty,
                                init: None,
                                memory_decorations: Default::default(),
                            },
                            Span::UNDEFINED,
                        );
                        bases.insert(i, Base::Global(g));
                    }
                    Arg::Buffer { slot, writable, .. } => {
                        let ty = self.word_array(None);
                        let g = self.resource(ResourceKind::Buffer { writable }, slot, ty);
                        bases.insert(i, Base::Global(g));
                    }
                    Arg::Texture {
                        slot, ty, access, ..
                    } if matches!(access, air::Access::Write | air::Access::ReadWrite) => {
                        let Some(format) = self
                            .kernel
                            .and_then(|k| k.storage.iter().find(|(n, _)| *n == slot))
                            .map(|&(_, f)| f)
                        else {
                            return fail(format!("written texture {slot} has no format"));
                        };
                        if !ty.starts_with("texture2d<") {
                            return fail(format!("written texture type {ty}"));
                        }
                        let image = self.ty(Ti::Image {
                            dim: naga::ImageDimension::D2,
                            arrayed: false,
                            class: naga::ImageClass::Storage {
                                format,
                                access: if access == air::Access::ReadWrite {
                                    naga::StorageAccess::LOAD | naga::StorageAccess::STORE
                                } else {
                                    naga::StorageAccess::STORE
                                },
                            },
                        });
                        let g = self.resource(
                            ResourceKind::Texture {
                                ty,
                                storage: Some(format),
                            },
                            slot,
                            image,
                        );
                        bases.insert(i, Base::Texture);
                        args[i] = Some(V::Texture(
                            nf.expressions.append(E::GlobalVariable(g), Span::UNDEFINED),
                        ));
                    }
                    Arg::Texture { slot, ty, .. } => {
                        let image = self.ty(Ti::Image {
                            dim: naga::ImageDimension::D2,
                            arrayed: false,
                            class: if ty.starts_with("depth") {
                                naga::ImageClass::Depth { multi: false }
                            } else {
                                naga::ImageClass::Sampled {
                                    kind: if ty.contains("<uint") || ty.contains("<ushort") {
                                        ScalarKind::Uint
                                    } else if ty.contains("<int") || ty.contains("<short") {
                                        ScalarKind::Sint
                                    } else {
                                        ScalarKind::Float
                                    },
                                    multi: false,
                                }
                            },
                        });
                        if !ty.starts_with("texture2d") && !ty.starts_with("depth2d") {
                            return fail(format!("texture type {ty}"));
                        }
                        let g =
                            self.resource(ResourceKind::Texture { ty, storage: None }, slot, image);
                        bases.insert(i, Base::Texture);
                        args[i] = Some(V::Texture(
                            nf.expressions.append(E::GlobalVariable(g), Span::UNDEFINED),
                        ));
                    }
                    Arg::Sampler { slot } => {
                        let st = self.ty(Ti::Sampler { comparison: false });
                        let g = self.resource(ResourceKind::Sampler, slot, st);
                        bases.insert(i, Base::Sampler);
                        args[i] = Some(V::Sampler(
                            nf.expressions.append(E::GlobalVariable(g), Span::UNDEFINED),
                        ));
                    }
                    Arg::RenderTargetInput { .. } => {
                        return fail("framebuffer fetch");
                    }
                    other => {
                        if binding.is_none() {
                            return fail(format!("entry argument {other:?}"));
                        }
                        let ty = self.value_type(p)?;
                        let flag = is_bool(&self.out.types[ty].inner)
                            && matches!(other, Arg::Varying { .. });
                        let (ty, binding) = match (&other, self.out.types[ty].inner.clone()) {
                            // Position is always a float4.
                            (Arg::Position, _) => (
                                self.ty(Ti::Vector {
                                    size: VectorSize::Quad,
                                    scalar: Scalar::F32,
                                }),
                                binding,
                            ),
                            // A bool can't cross between stages: it goes
                            // as a flat u32.
                            _ if flag => (self.scalar_ty(Scalar::U32), binding.map(flat)),
                            _ => (ty, binding),
                        };
                        let idx = nf.arguments.len() as u32;
                        nf.arguments.push(naga::FunctionArgument {
                            name: Some(format!("a{i}")),
                            ty,
                            binding,
                        });
                        arg_exprs.push((i, idx, flag));
                    }
                }
            }
            // Outputs.
            let ret_ty = &m.types[ret];
            if !matches!(ret_ty, Type::Void) {
                let fields: Vec<TypeId> = match ret_ty {
                    Type::Struct { fields, .. } => fields.clone(),
                    _ => vec![ret],
                };
                let mut members = Vec::new();
                let mut kept = Vec::new();
                let mut offset = 0;
                for (k, &ft) in fields.iter().enumerate() {
                    // WGSL has no point size: points are one pixel there,
                    // so the output is left out.
                    if matches!(ep.outputs.get(k), Some(Output::PointSize)) {
                        continue;
                    }
                    let ty = self.value_type(ft)?;
                    let flag = is_bool(&self.out.types[ty].inner)
                        && matches!(ep.outputs.get(k), Some(Output::Varying { .. }));
                    kept.push((k as u32, flag));
                    let ty = if flag {
                        self.scalar_ty(Scalar::U32)
                    } else {
                        ty
                    };
                    let binding = match ep.outputs.get(k) {
                        Some(Output::Position) => {
                            naga::Binding::BuiltIn(naga::BuiltIn::Position { invariant: false })
                        }
                        Some(Output::Varying {
                            location,
                            interpolation,
                            sampling,
                        }) => {
                            let b = location_binding(*location, *interpolation, *sampling);
                            if flag {
                                flat(b)
                            } else {
                                b
                            }
                        }
                        Some(Output::RenderTarget { index }) => naga::Binding::Location {
                            location: *index,
                            interpolation: None,
                            sampling: None,
                            blend_src: None,
                            per_primitive: false,
                        },
                        Some(Output::Depth) => naga::Binding::BuiltIn(naga::BuiltIn::FragDepth),
                        other => return fail(format!("output {other:?}")),
                    };
                    let l = self.size_of(ty)?;
                    offset = l.alignment.round_up(offset);
                    members.push(StructMember {
                        name: Some(format!("o{k}")),
                        ty,
                        binding: Some(binding),
                        offset,
                    });
                    offset += l.size;
                }
                let span = naga::proc::Alignment::SIXTEEN.round_up(offset.max(1));
                let ty = self.ty(Ti::Struct { members, span });
                nf.result = Some(naga::FunctionResult { ty, binding: None });
                out_struct = Some((ty, kept, matches!(ret_ty, Type::Struct { .. })));
            }
        } else {
            for (i, &p) in params.iter().enumerate() {
                if matches!(m.types[p], Type::Ptr(_)) {
                    return fail(format!("pointer argument to {}", func.name));
                }
                let ty = self.value_type(p)?;
                nf.arguments.push(naga::FunctionArgument {
                    name: Some(format!("a{i}")),
                    ty,
                    binding: None,
                });
                arg_exprs.push((i, i as u32, false));
            }
            if !matches!(m.types[ret], Type::Void) {
                let ty = self.value_type(ret)?;
                nf.result = Some(naga::FunctionResult { ty, binding: None });
            }
        }
        let mut flags = Vec::new();
        for (i, idx, flag) in arg_exprs {
            let mut e = nf
                .expressions
                .append(E::FunctionArgument(idx), Span::UNDEFINED);
            if flag {
                let zero = nf
                    .expressions
                    .append(E::Literal(naga::Literal::U32(0)), Span::UNDEFINED);
                e = nf.expressions.append(
                    E::Binary {
                        op: naga::BinaryOperator::NotEqual,
                        left: e,
                        right: zero,
                    },
                    Span::UNDEFINED,
                );
                flags.push(e);
            }
            args[i] = Some(V::E(e));
        }
        // A struct position argument is a float4 already.
        let inits = entry.map(|(_, i)| i.to_vec()).unwrap_or_default();
        let mut fx = Fx::new(self, body, nf, args, bases, out_struct);
        fx.kernel_inputs = kernel_inputs;
        let mut block = Block::new();
        for e in flags {
            block.push(S::Emit(naga::Range::new_from_bounds(e, e)), Span::UNDEFINED);
        }
        for init in inits {
            block.push(
                S::Call {
                    function: init,
                    arguments: Vec::new(),
                    result: None,
                },
                Span::UNDEFINED,
            );
        }
        fx.stack.push(block);
        fx.emit_start = fx.f.expressions.len();
        fx.kernel_prologue()?;
        fx.make_homes()?;
        fx.region(0, None, false)?;
        let body_block = fx.close_block();
        let mut f = fx.f;
        f.body = body_block;
        Ok(f)
    }
}

/// The element type of a vector type, or the type itself.
fn elem_type(types: &[Type], t: TypeId) -> TypeId {
    match &types[t] {
        Type::Vector(_, e) => *e,
        _ => t,
    }
}

/// What a kernel's own builtin arguments are, by argument number.
struct KernelInputs {
    gid: u32,
    lid: u32,
    wgid: u32,
    groups: u32,
    lane: Option<u32>,
    width: Option<u32>,
    simd_group: Option<u32>,
    simd_groups: Option<u32>,
    /// The kernel's position arguments: argument number, kind and type.
    args: Vec<(usize, Arg, TypeId)>,
}

/// Whether a kernel argument is computed from its place in the grid.
fn is_kernel_input(a: &Arg) -> bool {
    matches!(
        a,
        Arg::ThreadPositionInGrid
            | Arg::ThreadPositionInThreadgroup
            | Arg::ThreadgroupPositionInGrid
            | Arg::ThreadsPerGrid
            | Arg::ThreadsPerThreadgroup
            | Arg::ThreadgroupsPerGrid
            | Arg::ThreadIndexInThreadgroup
            | Arg::ThreadIndexInSimdgroup
            | Arg::ThreadsPerSimdgroup
            | Arg::SimdgroupIndexInThreadgroup
            | Arg::SimdgroupsPerThreadgroup
    )
}

fn sanitize(name: &str) -> String {
    let mut s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    if s.is_empty() || s.starts_with(|c: char| c.is_ascii_digit()) || s.starts_with("__") {
        s = format!("m{s}");
    }
    s
}

fn is_bool(t: &Ti) -> bool {
    matches!(
        t,
        Ti::Scalar(Scalar {
            kind: naga::ScalarKind::Bool,
            ..
        })
    )
}

/// A location binding made flat, as integers must be.
fn flat(b: naga::Binding) -> naga::Binding {
    match b {
        naga::Binding::Location {
            location,
            blend_src,
            per_primitive,
            ..
        } => naga::Binding::Location {
            location,
            interpolation: Some(naga::Interpolation::Flat),
            sampling: Some(naga::Sampling::First),
            blend_src,
            per_primitive,
        },
        other => other,
    }
}

fn location_binding(
    location: u32,
    interpolation: air::Interpolation,
    sampling: air::Sampling,
) -> naga::Binding {
    naga::Binding::Location {
        location,
        interpolation: Some(match interpolation {
            air::Interpolation::Perspective => naga::Interpolation::Perspective,
            air::Interpolation::Linear => naga::Interpolation::Linear,
            air::Interpolation::Flat => naga::Interpolation::Flat,
        }),
        sampling: Some(match (interpolation, sampling) {
            (air::Interpolation::Flat, _) => naga::Sampling::First,
            (_, air::Sampling::Center) => naga::Sampling::Center,
            (_, air::Sampling::Centroid) => naga::Sampling::Centroid,
            (_, air::Sampling::Sample) => naga::Sampling::Sample,
        }),
        blend_src: None,
        per_primitive: false,
    }
}

/// An entry point's output struct type, the source fields it keeps (each
/// flagged when it is a bool sent as a u32), and whether LLVM returns a
/// struct.
type OutStruct = (Handle<NType>, Vec<(u32, bool)>, bool);

struct LoopCtx {
    header: BlockId,
    exits: Vec<BlockId>,
    selector: Option<Handle<LocalVariable>>,
}

/// Lowering state for one function.
struct Fx<'l, 'a> {
    l: &'l mut Lower<'a>,
    body: &'a Body,
    cfg: Cfg,
    f: Function,
    stack: Vec<Block>,
    emit_start: usize,
    args: Vec<Option<V>>,
    /// Bases of argument pointers, by argument number.
    arg_bases: HashMap<usize, Base>,
    base_memo: HashMap<ValueId, Base>,
    /// Values of the block being lowered.
    cache: HashMap<ValueId, V>,
    /// Where values used outside their block live.
    homes: HashMap<ValueId, Handle<LocalVariable>>,
    /// Which block defines each instruction's result.
    def_block: HashMap<ValueId, BlockId>,
    allocas: HashMap<ValueId, Handle<LocalVariable>>,
    loops: Vec<LoopCtx>,
    /// The entry point's output struct type, the source fields it keeps
    /// (all but a point size), and whether LLVM returns a struct.
    out: Option<OutStruct>,
    kernel_inputs: Option<KernelInputs>,
}

impl<'l, 'a> Fx<'l, 'a> {
    fn new(
        l: &'l mut Lower<'a>,
        body: &'a Body,
        f: Function,
        args: Vec<Option<V>>,
        arg_bases: HashMap<usize, Base>,
        out: Option<OutStruct>,
    ) -> Self {
        let cfg = Cfg::new(body);
        let mut def_block = HashMap::new();
        for (b, block) in body.blocks.iter().enumerate() {
            for &i in &block.insts {
                if let Some(r) = body.insts[i].result {
                    def_block.insert(r, b);
                }
            }
        }
        Fx {
            l,
            body,
            cfg,
            f,
            stack: Vec::new(),
            emit_start: 0,
            args,
            arg_bases,
            base_memo: HashMap::new(),
            cache: HashMap::new(),
            homes: HashMap::new(),
            def_block,
            allocas: HashMap::new(),
            loops: Vec::new(),
            out,
            kernel_inputs: None,
        }
    }

    /// A kernel's start: works out its place in the grid, and returns at
    /// once when that is past the grid's edge.
    fn kernel_prologue(&mut self) -> R<()> {
        let Some(k) = self.kernel_inputs.take() else {
            return Ok(());
        };
        let arg = |s: &mut Self, i: u32| s.e(E::FunctionArgument(i));
        let (gid, lid, wgid, groups) = (
            arg(self, k.gid),
            arg(self, k.lid),
            arg(self, k.wgid),
            arg(self, k.groups),
        );
        let uvec4 = self.l.ty(Ti::Vector {
            size: VectorSize::Quad,
            scalar: Scalar::U32,
        });
        let uvec3 = self.l.ty(Ti::Vector {
            size: VectorSize::Tri,
            scalar: Scalar::U32,
        });
        let g = self.l.resource(ResourceKind::Dispatch, 0, uvec4);
        let gp = self.e(E::GlobalVariable(g));
        let grid4 = self.e(E::Load { pointer: gp });
        let threads = self.e(E::Swizzle {
            size: VectorSize::Tri,
            vector: grid4,
            pattern: [
                naga::SwizzleComponent::X,
                naga::SwizzleComponent::Y,
                naga::SwizzleComponent::Z,
                naga::SwizzleComponent::X,
            ],
        });
        let group = self
            .l
            .kernel
            .map_or([1, 1, 1], |k| k.group.map(|n| n.max(1)));
        let comps = group.iter().map(|&n| self.u32(n)).collect();
        let group = self.e(E::Compose {
            ty: uvec3,
            components: comps,
        });
        // Edge threadgroups are smaller, as on Apple GPUs.
        let start = self.bin(Bo::Multiply, wgid, group);
        let rest = self.bin(Bo::Subtract, threads, start);
        let size = self.math(Mf::Min, &[group, rest]);
        let c = |s: &mut Self, v: Handle<E>, i: u32| s.e(E::AccessIndex { base: v, index: i });
        let (lx, ly, lz) = (c(self, lid, 0), c(self, lid, 1), c(self, lid, 2));
        let (sx, sy) = (c(self, size, 0), c(self, size, 1));
        let row = self.bin(Bo::Multiply, ly, sx);
        let plane = self.bin(Bo::Multiply, sx, sy);
        let depth = self.bin(Bo::Multiply, lz, plane);
        let index = self.bin(Bo::Add, lx, row);
        let index = self.bin(Bo::Add, index, depth);
        if !self.l.kernel.is_some_and(|k| k.uniform) {
            let past = self.bin(Bo::GreaterEqual, gid, threads);
            let past = self.e(E::Relational {
                fun: naga::RelationalFunction::Any,
                argument: past,
            });
            self.stmt(S::If {
                condition: past,
                accept: Block::from_vec(vec![S::Return { value: None }]),
                reject: Block::new(),
            });
        }
        let simd = |s: &mut Self, i: Option<u32>| -> R<Handle<E>> {
            match i {
                Some(i) => Ok(s.e(E::FunctionArgument(i))),
                None => fail("SIMD-group builtin"),
            }
        };
        for (i, a, t) in k.args {
            let v = match a {
                Arg::ThreadPositionInGrid => gid,
                Arg::ThreadPositionInThreadgroup => lid,
                Arg::ThreadgroupPositionInGrid => wgid,
                Arg::ThreadsPerGrid => threads,
                Arg::ThreadsPerThreadgroup => size,
                Arg::ThreadgroupsPerGrid => groups,
                Arg::ThreadIndexInThreadgroup => index,
                Arg::ThreadIndexInSimdgroup => simd(self, k.lane)?,
                Arg::ThreadsPerSimdgroup => simd(self, k.width)?,
                Arg::SimdgroupIndexInThreadgroup => simd(self, k.simd_group)?,
                Arg::SimdgroupsPerThreadgroup => simd(self, k.simd_groups)?,
                _ => continue,
            };
            let scalar_source = matches!(
                a,
                Arg::ThreadIndexInThreadgroup
                    | Arg::ThreadIndexInSimdgroup
                    | Arg::ThreadsPerSimdgroup
                    | Arg::SimdgroupIndexInThreadgroup
                    | Arg::SimdgroupsPerThreadgroup
            );
            let v = match self.types()[t] {
                Type::Vector(2, _) if !scalar_source => self.e(E::Swizzle {
                    size: VectorSize::Bi,
                    vector: v,
                    pattern: [
                        naga::SwizzleComponent::X,
                        naga::SwizzleComponent::Y,
                        naga::SwizzleComponent::X,
                        naga::SwizzleComponent::X,
                    ],
                }),
                Type::Vector(3, _) if !scalar_source => v,
                Type::Vector(..) => return fail(format!("{a:?} as a vector")),
                _ if scalar_source => v,
                _ => c(self, v, 0),
            };
            let v = match self.types()[t] {
                Type::Int(n) if n < 32 => self.mask(v, n, t),
                _ => v,
            };
            self.args[i] = Some(V::E(v));
        }
        Ok(())
    }

    // --- Emitting -----------------------------------------------------

    fn flush(&mut self) {
        let len = self.f.expressions.len();
        if len > self.emit_start {
            let range = self.f.expressions.range_from(self.emit_start);
            self.stack
                .last_mut()
                .expect("a block")
                .push(S::Emit(range), Span::UNDEFINED);
        }
        self.emit_start = len;
    }

    fn e(&mut self, e: E) -> Handle<E> {
        let pre = matches!(
            e,
            E::Literal(_)
                | E::Constant(_)
                | E::ZeroValue(_)
                | E::FunctionArgument(_)
                | E::GlobalVariable(_)
                | E::LocalVariable(_)
                | E::CallResult(_)
                | E::AtomicResult { .. }
                | E::SubgroupOperationResult { .. }
                | E::SubgroupBallotResult
        );
        if pre {
            self.flush();
            let h = self.f.expressions.append(e, Span::UNDEFINED);
            self.emit_start = self.f.expressions.len();
            h
        } else {
            self.f.expressions.append(e, Span::UNDEFINED)
        }
    }

    fn stmt(&mut self, s: S) {
        self.flush();
        self.stack
            .last_mut()
            .expect("a block")
            .push(s, Span::UNDEFINED);
    }

    fn open_block(&mut self) {
        self.flush();
        self.stack.push(Block::new());
    }

    fn close_block(&mut self) -> Block {
        self.flush();
        self.stack.pop().expect("a block")
    }

    fn u32(&mut self, v: u32) -> Handle<E> {
        self.e(E::Literal(Literal::U32(v)))
    }

    fn f32(&mut self, v: f32) -> Handle<E> {
        self.e(E::Literal(Literal::F32(v)))
    }

    fn bin(&mut self, op: Bo, left: Handle<E>, right: Handle<E>) -> Handle<E> {
        self.e(E::Binary { op, left, right })
    }

    fn math(&mut self, fun: Mf, args: &[Handle<E>]) -> Handle<E> {
        self.e(E::Math {
            fun,
            arg: args[0],
            arg1: args.get(1).copied(),
            arg2: args.get(2).copied(),
            arg3: None,
        })
    }

    fn local(&mut self, name: String, ty: Handle<NType>) -> Handle<LocalVariable> {
        self.f.local_variables.append(
            LocalVariable {
                name: Some(name),
                ty,
                init: None,
            },
            Span::UNDEFINED,
        )
    }

    fn types(&self) -> &'a [Type] {
        &self.l.m.types
    }

    fn vty(&self, v: ValueId) -> TypeId {
        self.body.types[v]
    }

    fn bitcast(&mut self, e: Handle<E>, like: TypeId, scalar: Scalar) -> R<Handle<E>> {
        let ty = match &self.types()[like] {
            Type::Vector(n, _) => {
                let size = match n {
                    2 => VectorSize::Bi,
                    3 => VectorSize::Tri,
                    _ => VectorSize::Quad,
                };
                self.l.ty(Ti::Vector { size, scalar })
            }
            _ => self.l.scalar_ty(scalar),
        };
        Ok(self.e(E::Bitcast { expr: e, ty }))
    }

    /// A scalar broadcast to the shape of `like`.
    fn splat_like(&mut self, s: Handle<E>, like: TypeId) -> Handle<E> {
        match &self.types()[like] {
            Type::Vector(n, _) => {
                let size = match n {
                    2 => VectorSize::Bi,
                    3 => VectorSize::Tri,
                    _ => VectorSize::Quad,
                };
                self.e(E::Splat { size, value: s })
            }
            _ => s,
        }
    }

    fn int_bits(&self, t: TypeId) -> u32 {
        let t = match &self.types()[t] {
            Type::Vector(_, e) => *e,
            _ => t,
        };
        match self.types()[t] {
            Type::Int(n) => n,
            _ => 32,
        }
    }

    // --- Values -------------------------------------------------------

    fn constant(&mut self, t: TypeId, c: &Const) -> R<V> {
        let types = self.types();
        match c {
            Const::Null | Const::Undef | Const::Poison => {
                if matches!(types[t], Type::Ptr(_)) {
                    let z = self.u32(0);
                    return Ok(V::Ptr(z));
                }
                let ty = self.l.value_type(t)?;
                Ok(V::E(self.e(E::ZeroValue(ty))))
            }
            Const::Int(i) => Ok(V::E(match types[t] {
                Type::Int(1) => self.e(E::Literal(Literal::Bool(*i & 1 != 0))),
                _ => self.u32(*i as u32),
            })),
            Const::Float(bits) => Ok(V::E(match types[t] {
                Type::Half => self.f32(half_to_f32(*bits as u16)),
                Type::Double => self.f32(f64::from_bits(*bits) as f32),
                _ => self.f32(f32::from_bits(*bits as u32)),
            })),
            Const::Data(items) => {
                let elem = match &types[t] {
                    Type::Vector(_, e) | Type::Array(_, e) => *e,
                    _ => return fail("data constant of a scalar"),
                };
                let mut comps = Vec::new();
                for &item in items {
                    let c = match types[elem] {
                        Type::Half | Type::Float | Type::Double => Const::Float(item),
                        _ => Const::Int(item as i128),
                    };
                    let V::E(e) = self.constant(elem, &c)? else {
                        unreachable!()
                    };
                    comps.push(e);
                }
                let ty = self.l.value_type(t)?;
                Ok(V::E(self.e(E::Compose {
                    ty,
                    components: comps,
                })))
            }
            Const::Aggregate(items) => {
                let mut comps = Vec::new();
                for &item in items {
                    comps.push(self.value(item)?);
                }
                let ty = self.l.value_type(t)?;
                Ok(V::E(self.e(E::Compose {
                    ty,
                    components: comps,
                })))
            }
            Const::Cast(CastOp::Bitcast | CastOp::AddrSpaceCast, v) => self.val(*v),
            Const::Gep {
                source,
                pointer,
                indices,
            } => {
                // A constant GEP from a global: compute its offset.
                let start = self.value(*pointer)?;
                let off = self.gep_offset(start, *source, indices)?;
                Ok(V::Ptr(off))
            }
            other => fail(format!("constant {other:?}")),
        }
    }

    fn val(&mut self, v: ValueId) -> R<V> {
        if let Some(&x) = self.cache.get(&v) {
            return Ok(x);
        }
        let x = match self.body.values.get(v) {
            Some(Value::Const(t, c)) => {
                let (t, c) = (*t, c.clone());
                self.constant(t, &c)?
            }
            Some(Value::Arg(i)) => match self.args.get(*i).copied().flatten() {
                Some(a) => a,
                None => {
                    // A buffer argument: a pointer to its start.
                    let z = self.u32(0);
                    V::Ptr(z)
                }
            },
            Some(Value::Global(_)) => {
                let z = self.u32(0);
                V::Ptr(z)
            }
            Some(Value::Function(_)) => return fail("function used as a value"),
            Some(Value::Inst(_)) => {
                let Some(&home) = self.homes.get(&v) else {
                    return fail(format!("value %{v} used before it is defined"));
                };
                let p = self.e(E::LocalVariable(home));
                let e = self.e(E::Load { pointer: p });
                if matches!(self.types()[self.vty(v)], Type::Ptr(_)) {
                    V::Ptr(e)
                } else {
                    V::E(e)
                }
            }
            None => return fail(format!("no value %{v}")),
        };
        self.cache.insert(v, x);
        Ok(x)
    }

    /// An ordinary value's expression.
    fn value(&mut self, v: ValueId) -> R<Handle<E>> {
        match self.val(v)? {
            V::E(e) | V::Ptr(e) => Ok(e),
            other => fail(format!("{other:?} used as a value")),
        }
    }

    /// The memory a pointer value points into.
    fn base(&mut self, v: ValueId) -> R<Base> {
        if let Some(&b) = self.base_memo.get(&v) {
            return Ok(b);
        }
        let b = match self.body.values.get(v) {
            Some(Value::Arg(i)) => self
                .arg_bases
                .get(i)
                .copied()
                .ok_or(Error(format!("argument {i} is not memory")))?,
            Some(Value::Global(g)) => {
                if self.l.fcs.contains_key(g) {
                    Base::FunctionConstant(*g)
                } else {
                    Base::Global(self.l.global(*g)?)
                }
            }
            Some(Value::Const(_, Const::Null | Const::Undef | Const::Poison)) => Base::Null,
            Some(Value::Const(_, Const::Cast(_, p))) => self.base(*p)?,
            Some(Value::Const(_, Const::Gep { pointer, .. })) => self.base(*pointer)?,
            Some(Value::Inst(i)) => {
                let inst = self.body.insts[*i].inst.clone();
                match inst {
                    Inst::Gep { pointer, .. } => self.base(pointer)?,
                    Inst::Cast { value, .. } => self.base(value)?,
                    Inst::Freeze(p) => self.base(p)?,
                    Inst::Alloca { .. } => Base::Local(
                        *self
                            .allocas
                            .get(&v)
                            .ok_or(Error("alloca used before it is made".into()))?,
                    ),
                    Inst::Phi { incoming } => {
                        // Guard against cycles.
                        self.base_memo.insert(v, Base::Null);
                        let mut found = Base::Null;
                        for (iv, _) in incoming {
                            let b = self.base(iv)?;
                            if b == Base::Null {
                                continue;
                            }
                            if found != Base::Null && found != b {
                                return fail("pointer phi over different memory");
                            }
                            found = b;
                        }
                        found
                    }
                    Inst::Select { then, other, .. } => {
                        let a = self.base(then)?;
                        let b = self.base(other)?;
                        if a != b && a != Base::Null && b != Base::Null {
                            return fail("pointer select over different memory");
                        }
                        if a == Base::Null {
                            b
                        } else {
                            a
                        }
                    }
                    other => return fail(format!("pointer from {other:?}")),
                }
            }
            other => return fail(format!("pointer {other:?}")),
        };
        self.base_memo.insert(v, b);
        Ok(b)
    }

    fn gep_offset(
        &mut self,
        mut off: Handle<E>,
        source: TypeId,
        indices: &[ValueId],
    ) -> R<Handle<E>> {
        let types = self.types();
        let mut ty = source;
        for (k, &idx) in indices.iter().enumerate() {
            let constant = match self.body.values.get(idx) {
                Some(Value::Const(_, Const::Int(i))) => Some(*i as i64),
                Some(Value::Const(_, Const::Null)) => Some(0),
                _ => None,
            };
            let (stride, next) = if k == 0 {
                (alloc_size(types, ty), ty)
            } else {
                match &types[ty] {
                    Type::Struct { fields, .. } => {
                        let Some(i) = constant else {
                            return fail("dynamic struct index");
                        };
                        let fo = field_offset(types, ty, i as usize) as u32;
                        if fo != 0 {
                            let c = self.u32(fo);
                            off = self.bin(Bo::Add, off, c);
                        }
                        ty = fields[i as usize];
                        continue;
                    }
                    Type::Array(_, e) => (alloc_size(types, *e), *e),
                    Type::Vector(_, e) => (layout(types, *e).0, *e),
                    other => return fail(format!("GEP into {other:?}")),
                }
            };
            ty = next;
            match constant {
                Some(0) => {}
                Some(i) => {
                    let c = self.u32((i * stride as i64) as u32);
                    off = self.bin(Bo::Add, off, c);
                }
                None => {
                    let i = self.value(idx)?;
                    let s = self.u32(stride as u32);
                    let scaled = self.bin(Bo::Multiply, i, s);
                    off = self.bin(Bo::Add, off, scaled);
                }
            }
        }
        Ok(off)
    }

    // --- Memory -------------------------------------------------------

    fn mem_ptr(&mut self, base: Base) -> R<Handle<E>> {
        Ok(match base {
            Base::Global(g) => self.e(E::GlobalVariable(g)),
            Base::Local(l) => self.e(E::LocalVariable(l)),
            other => return fail(format!("memory access to {other:?}")),
        })
    }

    fn word_ptr(&mut self, base: Base, byte: Handle<E>) -> R<Handle<E>> {
        let mem = self.mem_ptr(base)?;
        let two = self.u32(2);
        let index = self.bin(Bo::ShiftRight, byte, two);
        Ok(self.e(E::Access { base: mem, index }))
    }

    fn load_word(&mut self, base: Base, byte: Handle<E>) -> R<Handle<E>> {
        let p = self.word_ptr(base, byte)?;
        Ok(self.e(E::Load { pointer: p }))
    }

    fn add_offset(&mut self, off: Handle<E>, by: u64) -> Handle<E> {
        if by == 0 {
            return off;
        }
        let c = self.u32(by as u32);
        self.bin(Bo::Add, off, c)
    }

    /// The bit shift of the byte at `off` within its word.
    fn byte_shift(&mut self, off: Handle<E>, mask: u32) -> Handle<E> {
        let m = self.u32(mask);
        let within = self.bin(Bo::And, off, m);
        let eight = self.u32(8);
        self.bin(Bo::Multiply, within, eight)
    }

    fn read(&mut self, base: Base, off: Handle<E>, t: TypeId) -> R<Handle<E>> {
        let types = self.types();
        Ok(match &types[t] {
            Type::Float => {
                let w = self.load_word(base, off)?;
                let f32t = self.l.scalar_ty(Scalar::F32);
                self.e(E::Bitcast { expr: w, ty: f32t })
            }
            Type::Int(32) | Type::Int(64) => self.load_word(base, off)?,
            Type::Half => {
                let w = self.load_word(base, off)?;
                let pair = self.math(Mf::Unpack2x16float, &[w]);
                let lo = self.e(E::AccessIndex {
                    base: pair,
                    index: 0,
                });
                let hi = self.e(E::AccessIndex {
                    base: pair,
                    index: 1,
                });
                let two = self.u32(2);
                let bit = self.bin(Bo::And, off, two);
                let zero = self.u32(0);
                let upper = self.bin(Bo::NotEqual, bit, zero);
                self.e(E::Select {
                    condition: upper,
                    accept: hi,
                    reject: lo,
                })
            }
            Type::Int(n @ (1 | 8 | 16)) => {
                let n = *n;
                let w = self.load_word(base, off)?;
                let shift = self.byte_shift(off, if n == 16 { 2 } else { 3 });
                let s = self.bin(Bo::ShiftRight, w, shift);
                let mask = self.u32(if n == 16 { 0xffff } else { 0xff });
                let v = self.bin(Bo::And, s, mask);
                if n == 1 {
                    let zero = self.u32(0);
                    self.bin(Bo::NotEqual, v, zero)
                } else {
                    v
                }
            }
            Type::Vector(n, e) => {
                let (n, e) = (*n, *e);
                let es = layout(types, e).0;
                let mut comps = Vec::new();
                for i in 0..n {
                    let o = self.add_offset(off, es * i as u64);
                    comps.push(self.read(base, o, e)?);
                }
                let ty = self.l.value_type(t)?;
                self.e(E::Compose {
                    ty,
                    components: comps,
                })
            }
            Type::Array(n, e) => {
                let (n, e) = (*n, *e);
                if n > 64 {
                    return fail("load of a large array");
                }
                let es = alloc_size(types, e);
                let mut comps = Vec::new();
                for i in 0..n {
                    let o = self.add_offset(off, es * i);
                    comps.push(self.read(base, o, e)?);
                }
                let ty = self.l.value_type(t)?;
                self.e(E::Compose {
                    ty,
                    components: comps,
                })
            }
            Type::Struct { fields, .. } => {
                let fields = fields.clone();
                let mut comps = Vec::new();
                for (i, &f) in fields.iter().enumerate() {
                    let o = self.add_offset(off, field_offset(types, t, i));
                    comps.push(self.read(base, o, f)?);
                }
                let ty = self.l.value_type(t)?;
                self.e(E::Compose {
                    ty,
                    components: comps,
                })
            }
            other => return fail(format!("load of {other:?}")),
        })
    }

    fn write(&mut self, base: Base, off: Handle<E>, t: TypeId, v: Handle<E>) -> R<()> {
        let types = self.types();
        match &types[t] {
            Type::Float => {
                let u = self.l.scalar_ty(Scalar::U32);
                let w = self.e(E::Bitcast { expr: v, ty: u });
                let p = self.word_ptr(base, off)?;
                self.stmt(S::Store {
                    pointer: p,
                    value: w,
                });
            }
            Type::Int(32) | Type::Int(64) => {
                let p = self.word_ptr(base, off)?;
                self.stmt(S::Store {
                    pointer: p,
                    value: v,
                });
            }
            Type::Half => {
                let old = self.load_word(base, off)?;
                let pair = self.math(Mf::Unpack2x16float, &[old]);
                let lo = self.e(E::AccessIndex {
                    base: pair,
                    index: 0,
                });
                let hi = self.e(E::AccessIndex {
                    base: pair,
                    index: 1,
                });
                let two = self.u32(2);
                let bit = self.bin(Bo::And, off, two);
                let zero = self.u32(0);
                let upper = self.bin(Bo::NotEqual, bit, zero);
                let nlo = self.e(E::Select {
                    condition: upper,
                    accept: lo,
                    reject: v,
                });
                let nhi = self.e(E::Select {
                    condition: upper,
                    accept: v,
                    reject: hi,
                });
                let v2 = self.l.ty(Ti::Vector {
                    size: VectorSize::Bi,
                    scalar: Scalar::F32,
                });
                let pair = self.e(E::Compose {
                    ty: v2,
                    components: vec![nlo, nhi],
                });
                let w = self.math(Mf::Pack2x16float, &[pair]);
                let p = self.word_ptr(base, off)?;
                self.stmt(S::Store {
                    pointer: p,
                    value: w,
                });
            }
            Type::Int(n @ (1 | 8 | 16)) => {
                let n = *n;
                let v = if n == 1 {
                    let one = self.u32(1);
                    let zero = self.u32(0);
                    self.e(E::Select {
                        condition: v,
                        accept: one,
                        reject: zero,
                    })
                } else {
                    v
                };
                let old = self.load_word(base, off)?;
                let shift = self.byte_shift(off, if n == 16 { 2 } else { 3 });
                let mask = self.u32(if n == 16 { 0xffff } else { 0xff });
                let placed_mask = self.bin(Bo::ShiftLeft, mask, shift);
                let inv = self.e(E::Unary {
                    op: naga::UnaryOperator::BitwiseNot,
                    expr: placed_mask,
                });
                let kept = self.bin(Bo::And, old, inv);
                let masked = self.bin(Bo::And, v, mask);
                let placed = self.bin(Bo::ShiftLeft, masked, shift);
                let w = self.bin(Bo::InclusiveOr, kept, placed);
                let p = self.word_ptr(base, off)?;
                self.stmt(S::Store {
                    pointer: p,
                    value: w,
                });
            }
            Type::Vector(n, e) => {
                let (n, e) = (*n, *e);
                let es = layout(types, e).0;
                for i in 0..n {
                    let c = self.e(E::AccessIndex { base: v, index: i });
                    let o = self.add_offset(off, es * i as u64);
                    self.write(base, o, e, c)?;
                }
            }
            Type::Array(n, e) => {
                let (n, e) = (*n, *e);
                let es = alloc_size(types, e);
                for i in 0..n {
                    let c = self.e(E::AccessIndex {
                        base: v,
                        index: i as u32,
                    });
                    let o = self.add_offset(off, es * i);
                    self.write(base, o, e, c)?;
                }
            }
            Type::Struct { fields, .. } => {
                let fields = fields.clone();
                for (i, &f) in fields.iter().enumerate() {
                    let c = self.e(E::AccessIndex {
                        base: v,
                        index: i as u32,
                    });
                    let o = self.add_offset(off, field_offset(types, t, i));
                    self.write(base, o, f, c)?;
                }
            }
            other => return fail(format!("store of {other:?}")),
        }
        Ok(())
    }

    fn function_constant(&mut self, g: usize, t: TypeId) -> R<Handle<E>> {
        let index = self.l.fcs[&g];
        let value = self.l.constants.get(&index).copied();
        Ok(match (&self.types()[t], value) {
            (Type::Int(1), v) => self.e(E::Literal(Literal::Bool(match v {
                Some(ConstantValue::Bool(b)) => b,
                Some(ConstantValue::Int(i)) => i != 0,
                Some(ConstantValue::Float(f)) => f != 0.0,
                None => false,
            }))),
            (Type::Int(_), v) => self.u32(match v {
                Some(ConstantValue::Bool(b)) => b as u32,
                Some(ConstantValue::Int(i)) => i as u32,
                Some(ConstantValue::Float(f)) => f as u32,
                None => 0,
            }),
            (Type::Half | Type::Float | Type::Double, v) => self.f32(match v {
                Some(ConstantValue::Bool(b)) => b as u32 as f32,
                Some(ConstantValue::Int(i)) => i as f32,
                Some(ConstantValue::Float(f)) => f as f32,
                None => 0.0,
            }),
            (other, _) => return fail(format!("function constant of {other:?}")),
        })
    }

    // --- Instructions -------------------------------------------------

    /// Lowers a block's instructions, other than its terminator.
    fn block(&mut self, b: BlockId) -> R<()> {
        self.cache.clear();
        let insts = self.body.blocks[b].insts.clone();
        for &i in &insts {
            let inst = &self.body.insts[i];
            if inst.inst.is_terminator() {
                break;
            }
            // Phis are read from their homes.
            if matches!(inst.inst, Inst::Phi { .. }) {
                continue;
            }
            let v = self.inst(i)?;
            if let (Some(r), Some(v)) = (inst.result, v) {
                self.cache.insert(r, v);
                if let Some(&home) = self.homes.get(&r) {
                    if let V::E(e) | V::Ptr(e) = v {
                        let p = self.e(E::LocalVariable(home));
                        self.stmt(S::Store {
                            pointer: p,
                            value: e,
                        });
                    }
                }
            }
        }
        Ok(())
    }

    /// Gives every value used outside its defining block a home.
    fn make_homes(&mut self) -> R<()> {
        // Memory for allocas, first, so pointers into it have a base.
        for block in &self.body.blocks {
            for &i in &block.insts {
                let ins = &self.body.insts[i];
                if let (Inst::Alloca { allocated }, Some(r)) = (&ins.inst, ins.result) {
                    let size = alloc_size(self.types(), *allocated).max(4);
                    let ty = self.l.word_array(Some(size.div_ceil(4) as u32));
                    let local = self.local(format!("mem{r}"), ty);
                    self.allocas.insert(r, local);
                }
            }
        }
        let mut needs = Vec::new();
        for (b, block) in self.body.blocks.iter().enumerate() {
            for &i in &block.insts {
                let inst = &self.body.insts[i].inst;
                if let Inst::Phi { incoming } = inst {
                    if let Some(r) = self.body.insts[i].result {
                        needs.push(r);
                    }
                    for &(v, from) in incoming {
                        if self.def_block.get(&v).is_some_and(|&d| d != from) {
                            needs.push(v);
                        }
                    }
                    continue;
                }
                for v in operands(inst) {
                    if self.def_block.get(&v).is_some_and(|&d| d != b) {
                        needs.push(v);
                    }
                }
            }
        }
        needs.sort_unstable();
        needs.dedup();
        for v in needs {
            let t = self.vty(v);
            let ty = if matches!(self.types()[t], Type::Ptr(_)) {
                // Textures and samplers don't need homes.
                if matches!(
                    self.base(v)?,
                    Base::Texture | Base::Sampler | Base::FunctionConstant(_)
                ) {
                    continue;
                }
                self.l.scalar_ty(Scalar::U32)
            } else {
                self.l.value_type(t)?
            };
            let h = self.local(format!("v{v}"), ty);
            self.homes.insert(v, h);
        }
        Ok(())
    }

    fn inst(&mut self, i: usize) -> R<Option<V>> {
        let ins = self.body.insts[i].clone();
        let t = ins.ty;
        let types = self.types();
        Ok(Some(match ins.inst {
            Inst::Bin { op, lhs, rhs } => {
                let a = self.value(lhs)?;
                let b = self.value(rhs)?;
                V::E(self.binop(op, a, b, t)?)
            }
            Inst::FNeg(v) => {
                let a = self.value(v)?;
                V::E(self.e(E::Unary {
                    op: naga::UnaryOperator::Negate,
                    expr: a,
                }))
            }
            Inst::Cast { op, value, to } => {
                if matches!(types[to], Type::Ptr(_)) {
                    return Ok(Some(self.val(value)?));
                }
                let a = self.value(value)?;
                V::E(self.cast(op, a, self.vty(value), to)?)
            }
            Inst::Cmp { pred, lhs, rhs } => {
                let a = self.value(lhs)?;
                let b = self.value(rhs)?;
                V::E(self.cmp(pred.0, a, b, self.vty(lhs))?)
            }
            Inst::Select { cond, then, other } => {
                if matches!(types[t], Type::Ptr(_)) {
                    let c = self.value(cond)?;
                    let a = self.value(then)?;
                    let b = self.value(other)?;
                    return Ok(Some(V::Ptr(self.e(E::Select {
                        condition: c,
                        accept: a,
                        reject: b,
                    }))));
                }
                let c = self.value(cond)?;
                let a = self.value(then)?;
                let b = self.value(other)?;
                V::E(self.e(E::Select {
                    condition: c,
                    accept: a,
                    reject: b,
                }))
            }
            Inst::ExtractElement { vector, index } => {
                let v = self.value(vector)?;
                match self.body.values.get(index) {
                    Some(Value::Const(_, Const::Int(k))) => {
                        let k = *k as u32;
                        V::E(self.e(E::AccessIndex { base: v, index: k }))
                    }
                    Some(Value::Const(_, Const::Null)) => {
                        V::E(self.e(E::AccessIndex { base: v, index: 0 }))
                    }
                    _ => {
                        let k = self.value(index)?;
                        V::E(self.e(E::Access { base: v, index: k }))
                    }
                }
            }
            Inst::InsertElement {
                vector,
                element,
                index,
            } => {
                let v = self.value(vector)?;
                let x = self.value(element)?;
                let n = match types[t] {
                    Type::Vector(n, _) => n,
                    _ => return fail("insertelement into a scalar"),
                };
                let constant = match self.body.values.get(index) {
                    Some(Value::Const(_, Const::Int(k))) => Some(*k as u32),
                    Some(Value::Const(_, Const::Null)) => Some(0),
                    _ => None,
                };
                let dynamic = match constant {
                    Some(_) => None,
                    None => Some(self.value(index)?),
                };
                let mut comps = Vec::new();
                for k in 0..n {
                    let old = self.e(E::AccessIndex { base: v, index: k });
                    comps.push(match (constant, dynamic) {
                        (Some(c), _) if c == k => x,
                        (Some(_), _) => old,
                        (None, Some(d)) => {
                            let kk = self.u32(k);
                            let here = self.bin(Bo::Equal, d, kk);
                            self.e(E::Select {
                                condition: here,
                                accept: x,
                                reject: old,
                            })
                        }
                        (None, None) => unreachable!(),
                    });
                }
                let ty = self.l.value_type(t)?;
                V::E(self.e(E::Compose {
                    ty,
                    components: comps,
                }))
            }
            Inst::Shuffle { a, b, mask } => V::E(self.shuffle(a, b, mask, t)?),
            Inst::ExtractValue { aggregate, indices } => {
                let mut v = self.value(aggregate)?;
                for k in indices {
                    v = self.e(E::AccessIndex { base: v, index: k });
                }
                V::E(v)
            }
            Inst::InsertValue {
                aggregate,
                value,
                indices,
            } => {
                let agg = self.value(aggregate)?;
                let x = self.value(value)?;
                V::E(self.insert_value(agg, self.vty(aggregate), &indices, x)?)
            }
            Inst::Gep {
                source,
                pointer,
                indices,
            } => {
                let base = self.base(pointer)?;
                if matches!(base, Base::Texture | Base::Sampler) {
                    return Ok(Some(self.val(pointer)?));
                }
                let off = self.value(pointer)?;
                V::Ptr(self.gep_offset(off, source, &indices)?)
            }
            Inst::Load { pointer } => {
                let base = self.base(pointer)?;
                match base {
                    Base::FunctionConstant(g) => V::E(self.function_constant(g, t)?),
                    Base::Null => {
                        let ty = self.l.value_type(t)?;
                        V::E(self.e(E::ZeroValue(ty)))
                    }
                    _ => {
                        if matches!(types[t], Type::Ptr(_)) {
                            return fail("load of a pointer");
                        }
                        let off = self.value(pointer)?;
                        V::E(self.read(base, off, t)?)
                    }
                }
            }
            Inst::Store { pointer, value } => {
                let base = self.base(pointer)?;
                if matches!(base, Base::Null | Base::FunctionConstant(_)) {
                    return Ok(None);
                }
                let off = self.value(pointer)?;
                let v = self.value(value)?;
                self.write(base, off, self.vty(value), v)?;
                return Ok(None);
            }
            Inst::Alloca { .. } => V::Ptr(self.u32(0)),
            Inst::Call { callee, args } => return self.call(callee, &args, t),
            Inst::Freeze(v) => self.val(v)?,
            Inst::Phi { .. } => return fail("phi lowered as an instruction"),
            other => return fail(format!("instruction {other:?}")),
        }))
    }

    fn binop(&mut self, op: BinOp, a: Handle<E>, b: Handle<E>, t: TypeId) -> R<Handle<E>> {
        let types = self.types();
        let elem = match &types[t] {
            Type::Vector(_, e) => *e,
            _ => t,
        };
        let is_bool = types[elem] == Type::Int(1);
        let bits = self.int_bits(t);
        let narrow = !is_bool
            && bits < 32
            && !matches!(types[elem], Type::Half | Type::Float | Type::Double);
        let signed = |s: &mut Self, x: Handle<E>| -> R<Handle<E>> {
            let x = if narrow { s.sext(x, bits, t)? } else { x };
            s.bitcast(x, t, Scalar::I32)
        };
        let r = match op {
            BinOp::Add | BinOp::FAdd => self.bin(Bo::Add, a, b),
            BinOp::Sub | BinOp::FSub => self.bin(Bo::Subtract, a, b),
            BinOp::Mul | BinOp::FMul => self.bin(Bo::Multiply, a, b),
            BinOp::FDiv => self.bin(Bo::Divide, a, b),
            BinOp::FRem => self.bin(Bo::Modulo, a, b),
            BinOp::UDiv => self.bin(Bo::Divide, a, b),
            BinOp::URem => self.bin(Bo::Modulo, a, b),
            BinOp::SDiv | BinOp::SRem => {
                let x = signed(self, a)?;
                let y = signed(self, b)?;
                let r = self.bin(
                    if op == BinOp::SDiv {
                        Bo::Divide
                    } else {
                        Bo::Modulo
                    },
                    x,
                    y,
                );
                self.bitcast(r, t, Scalar::U32)?
            }
            BinOp::Shl => self.bin(Bo::ShiftLeft, a, b),
            BinOp::LShr => self.bin(Bo::ShiftRight, a, b),
            BinOp::AShr => {
                let x = signed(self, a)?;
                let r = self.bin(Bo::ShiftRight, x, b);
                self.bitcast(r, t, Scalar::U32)?
            }
            BinOp::And => self.bin(Bo::And, a, b),
            BinOp::Or => self.bin(Bo::InclusiveOr, a, b),
            BinOp::Xor => {
                if is_bool {
                    self.bin(Bo::NotEqual, a, b)
                } else {
                    self.bin(Bo::ExclusiveOr, a, b)
                }
            }
        };
        Ok(
            if narrow
                && matches!(
                    op,
                    BinOp::Add
                        | BinOp::Sub
                        | BinOp::Mul
                        | BinOp::Shl
                        | BinOp::SDiv
                        | BinOp::SRem
                        | BinOp::AShr
                )
            {
                self.mask(r, bits, t)
            } else {
                r
            },
        )
    }

    fn mask(&mut self, x: Handle<E>, bits: u32, like: TypeId) -> Handle<E> {
        if bits >= 32 {
            return x;
        }
        let m = self.u32((1u32 << bits) - 1);
        let m = self.splat_like(m, like);
        self.bin(Bo::And, x, m)
    }

    /// Sign-extends the low `bits` of `x` to 32 bits.
    fn sext(&mut self, x: Handle<E>, bits: u32, like: TypeId) -> R<Handle<E>> {
        if bits >= 32 {
            return Ok(x);
        }
        let s = self.u32(32 - bits);
        let s = self.splat_like(s, like);
        let up = self.bin(Bo::ShiftLeft, x, s);
        let i = self.bitcast(up, like, Scalar::I32)?;
        let down = self.bin(Bo::ShiftRight, i, s);
        self.bitcast(down, like, Scalar::U32)
    }

    fn cast(&mut self, op: CastOp, a: Handle<E>, from: TypeId, to: TypeId) -> R<Handle<E>> {
        let types = self.types();
        let from_bits = self.int_bits(from);
        let to_bits = self.int_bits(to);
        let to_elem = match &types[to] {
            Type::Vector(_, e) => *e,
            _ => to,
        };
        let from_elem = match &types[from] {
            Type::Vector(_, e) => *e,
            _ => from,
        };
        Ok(match op {
            CastOp::Trunc => {
                if types[to_elem] == Type::Int(1) {
                    let one = self.u32(1);
                    let one = self.splat_like(one, to);
                    let low = self.bin(Bo::And, a, one);
                    let zero = self.u32(0);
                    let zero = self.splat_like(zero, to);
                    self.bin(Bo::NotEqual, low, zero)
                } else {
                    self.mask(a, to_bits, to)
                }
            }
            CastOp::ZExt | CastOp::SExt => {
                if types[from_elem] == Type::Int(1) {
                    let on = self.u32(if op == CastOp::ZExt {
                        1
                    } else if to_bits >= 32 {
                        u32::MAX
                    } else {
                        (1 << to_bits) - 1
                    });
                    let on = self.splat_like(on, to);
                    let off = self.u32(0);
                    let off = self.splat_like(off, to);
                    self.e(E::Select {
                        condition: a,
                        accept: on,
                        reject: off,
                    })
                } else if op == CastOp::SExt && from_bits < 32 {
                    let x = self.sext(a, from_bits, from)?;
                    self.mask(x, to_bits, to)
                } else {
                    a
                }
            }
            CastOp::FpToUi => self.e(E::As {
                expr: a,
                target: Scalar::U32,
            }),
            CastOp::FpToSi => {
                let i = self.e(E::As {
                    expr: a,
                    target: Scalar::I32,
                });
                let u = self.bitcast(i, to, Scalar::U32)?;
                self.mask(u, to_bits, to)
            }
            CastOp::UiToFp => {
                if types[from_elem] == Type::Int(1) {
                    let one = self.f32(1.0);
                    let one = self.splat_like(one, to);
                    let zero = self.f32(0.0);
                    let zero = self.splat_like(zero, to);
                    self.e(E::Select {
                        condition: a,
                        accept: one,
                        reject: zero,
                    })
                } else {
                    self.e(E::As {
                        expr: a,
                        target: Scalar::F32,
                    })
                }
            }
            CastOp::SiToFp => {
                let x = self.sext(a, from_bits, from)?;
                let i = self.bitcast(x, from, Scalar::I32)?;
                self.e(E::As {
                    expr: i,
                    target: Scalar::F32,
                })
            }
            CastOp::FpTrunc | CastOp::FpExt => a,
            CastOp::Bitcast => self.reinterpret(a, from, to)?,
            other => return fail(format!("cast {other:?}")),
        })
    }

    /// Reinterprets bits between LLVM types of the same size.
    fn reinterpret(&mut self, a: Handle<E>, from: TypeId, to: TypeId) -> R<Handle<E>> {
        let types = self.types();
        if types[from] == types[to] {
            return Ok(a);
        }
        // Into and out of 32-bit words, then between words and the target.
        let words = self.words_of(a, from)?;
        self.value_of_words(&words, to)
    }

    /// The 32-bit words a value's bits make up (half words padded).
    fn words_of(&mut self, a: Handle<E>, t: TypeId) -> R<Vec<Handle<E>>> {
        let types = self.types();
        Ok(match &types[t] {
            Type::Float => {
                let u = self.l.scalar_ty(Scalar::U32);
                vec![self.e(E::Bitcast { expr: a, ty: u })]
            }
            Type::Int(32) => vec![a],
            Type::Half | Type::Int(16) => {
                // One half word, as the low bits of a word.
                let h = if types[t] == Type::Half {
                    let zero = self.f32(0.0);
                    let v2 = self.l.ty(Ti::Vector {
                        size: VectorSize::Bi,
                        scalar: Scalar::F32,
                    });
                    let pair = self.e(E::Compose {
                        ty: v2,
                        components: vec![a, zero],
                    });
                    self.math(Mf::Pack2x16float, &[pair])
                } else {
                    a
                };
                vec![h]
            }
            Type::Vector(n, e) => {
                let (n, e) = (*n, *e);
                match &types[e] {
                    Type::Half | Type::Int(16) => {
                        let mut out = Vec::new();
                        for k in (0..n).step_by(2) {
                            let lo = self.e(E::AccessIndex { base: a, index: k });
                            let lo = self.words_of(lo, e)?[0];
                            let hi = if k + 1 < n {
                                let hi = self.e(E::AccessIndex {
                                    base: a,
                                    index: k + 1,
                                });
                                let hi = self.words_of(hi, e)?[0];
                                let sixteen = self.u32(16);
                                self.bin(Bo::ShiftLeft, hi, sixteen)
                            } else {
                                self.u32(0)
                            };
                            let m = self.u32(0xffff);
                            let lo = self.bin(Bo::And, lo, m);
                            out.push(self.bin(Bo::InclusiveOr, lo, hi));
                        }
                        out
                    }
                    _ => {
                        let mut out = Vec::new();
                        for k in 0..n {
                            let c = self.e(E::AccessIndex { base: a, index: k });
                            out.extend(self.words_of(c, e)?);
                        }
                        out
                    }
                }
            }
            other => return fail(format!("bitcast from {other:?}")),
        })
    }

    fn value_of_words(&mut self, w: &[Handle<E>], t: TypeId) -> R<Handle<E>> {
        let types = self.types();
        Ok(match &types[t] {
            Type::Float => {
                let f = self.l.scalar_ty(Scalar::F32);
                self.e(E::Bitcast { expr: w[0], ty: f })
            }
            Type::Int(32) => w[0],
            Type::Int(16) => self.mask(w[0], 16, t),
            Type::Half => {
                let pair = self.math(Mf::Unpack2x16float, &[w[0]]);
                self.e(E::AccessIndex {
                    base: pair,
                    index: 0,
                })
            }
            Type::Vector(n, e) => {
                let (n, e) = (*n, *e);
                let mut comps = Vec::new();
                match &types[e] {
                    Type::Half | Type::Int(16) => {
                        for k in 0..n {
                            let word = w[(k / 2) as usize];
                            let part = if k % 2 == 1 {
                                let sixteen = self.u32(16);
                                self.bin(Bo::ShiftRight, word, sixteen)
                            } else {
                                word
                            };
                            comps.push(self.value_of_words(&[part], e)?);
                        }
                    }
                    _ => {
                        for k in 0..n {
                            comps.push(self.value_of_words(&w[k as usize..], e)?);
                        }
                    }
                }
                let ty = self.l.value_type(t)?;
                self.e(E::Compose {
                    ty,
                    components: comps,
                })
            }
            other => return fail(format!("bitcast to {other:?}")),
        })
    }

    fn cmp(&mut self, pred: u32, a: Handle<E>, b: Handle<E>, t: TypeId) -> R<Handle<E>> {
        let types = self.types();
        let i1 = types.iter().position(|x| *x == Type::Int(1));
        let result_like = match (&types[t], i1) {
            (Type::Vector(n, _), Some(i1)) => types
                .iter()
                .position(|x| *x == Type::Vector(*n, i1))
                .unwrap_or(t),
            (_, Some(i1)) => i1,
            _ => t,
        };
        let constant = |s: &mut Self, v: bool| {
            let c = s.e(E::Literal(Literal::Bool(v)));
            s.splat_like(c, result_like)
        };
        let bits = self.int_bits(t);
        let (a, b) = if (38..=41).contains(&pred) {
            let a = self.sext(a, bits, t)?;
            let b = self.sext(b, bits, t)?;
            (
                self.bitcast(a, t, Scalar::I32)?,
                self.bitcast(b, t, Scalar::I32)?,
            )
        } else {
            (a, b)
        };
        let op = match pred {
            0 => return Ok(constant(self, false)),
            15 => return Ok(constant(self, true)),
            1 | 9 | 32 => Bo::Equal,
            2 | 10 | 34 | 38 => Bo::Greater,
            3 | 11 | 35 | 39 => Bo::GreaterEqual,
            4 | 12 | 36 | 40 => Bo::Less,
            5 | 13 | 37 | 41 => Bo::LessEqual,
            6 | 14 | 33 => Bo::NotEqual,
            7 => {
                // Ordered: neither is NaN.
                let x = self.bin(Bo::Equal, a, a);
                let y = self.bin(Bo::Equal, b, b);
                return Ok(self.bin(Bo::And, x, y));
            }
            8 => {
                let x = self.bin(Bo::NotEqual, a, a);
                let y = self.bin(Bo::NotEqual, b, b);
                return Ok(self.bin(Bo::InclusiveOr, x, y));
            }
            other => return fail(format!("comparison {other}")),
        };
        Ok(self.bin(op, a, b))
    }

    fn mask_elements(&self, mask: ValueId) -> R<Vec<Option<u32>>> {
        let types = self.types();
        Ok(match self.body.values.get(mask) {
            Some(Value::Const(t, c)) => {
                let n = match types[*t] {
                    Type::Vector(n, _) => n as usize,
                    _ => return fail("shuffle mask not a vector"),
                };
                match c {
                    Const::Null => vec![Some(0); n],
                    Const::Undef | Const::Poison => vec![None; n],
                    Const::Data(d) => d.iter().map(|&x| Some(x as u32)).collect(),
                    Const::Aggregate(items) => items
                        .iter()
                        .map(|&i| match self.body.values.get(i) {
                            Some(Value::Const(_, Const::Int(k))) => Some(*k as u32),
                            Some(Value::Const(_, Const::Null)) => Some(0),
                            _ => None,
                        })
                        .collect(),
                    other => return fail(format!("shuffle mask {other:?}")),
                }
            }
            _ => return fail("dynamic shuffle mask"),
        })
    }

    fn shuffle(&mut self, a: ValueId, b: ValueId, mask: ValueId, t: TypeId) -> R<Handle<E>> {
        let types = self.types();
        let na = match types[self.vty(a)] {
            Type::Vector(n, _) => n,
            _ => return fail("shuffle of a scalar"),
        };
        let elems = self.mask_elements(mask)?;
        let ea = self.value(a)?;
        let only_a = elems.iter().all(|e| e.is_none_or(|k| k < na));
        if only_a && (2..=4).contains(&elems.len()) {
            let size = match elems.len() {
                2 => VectorSize::Bi,
                3 => VectorSize::Tri,
                _ => VectorSize::Quad,
            };
            let mut pattern = [naga::SwizzleComponent::X; 4];
            for (k, e) in elems.iter().enumerate() {
                pattern[k] = naga::SwizzleComponent::XYZW[e.unwrap_or(0) as usize];
            }
            return Ok(self.e(E::Swizzle {
                size,
                vector: ea,
                pattern,
            }));
        }
        let eb = self.value(b)?;
        let mut comps = Vec::new();
        for e in elems {
            let k = e.unwrap_or(0);
            comps.push(if k < na {
                self.e(E::AccessIndex { base: ea, index: k })
            } else {
                self.e(E::AccessIndex {
                    base: eb,
                    index: k - na,
                })
            });
        }
        if comps.len() == 1 {
            return Ok(comps[0]);
        }
        let ty = self.l.value_type(t)?;
        Ok(self.e(E::Compose {
            ty,
            components: comps,
        }))
    }

    fn insert_value(
        &mut self,
        agg: Handle<E>,
        t: TypeId,
        path: &[u32],
        x: Handle<E>,
    ) -> R<Handle<E>> {
        let Some((&first, rest)) = path.split_first() else {
            return Ok(x);
        };
        let types = self.types();
        let (n, child): (u32, Box<dyn Fn(u32) -> TypeId>) = match &types[t] {
            Type::Struct { fields, .. } => {
                let fields = fields.clone();
                (fields.len() as u32, Box::new(move |k| fields[k as usize]))
            }
            Type::Array(n, e) => {
                let e = *e;
                (*n as u32, Box::new(move |_| e))
            }
            other => return fail(format!("insertvalue into {other:?}")),
        };
        let mut comps = Vec::new();
        for k in 0..n {
            let old = self.e(E::AccessIndex {
                base: agg,
                index: k,
            });
            comps.push(if k == first {
                self.insert_value(old, child(k), rest, x)?
            } else {
                old
            });
        }
        let ty = self.l.value_type(t)?;
        Ok(self.e(E::Compose {
            ty,
            components: comps,
        }))
    }

    fn call(&mut self, callee: ValueId, args: &[ValueId], t: TypeId) -> R<Option<V>> {
        let Some(Value::Function(f)) = self.body.values.get(callee) else {
            return fail("indirect call");
        };
        let f = *f;
        let name = self.l.m.functions[f].name.clone();
        if let Some(intrinsic) = name.strip_prefix("air.") {
            return self.intrinsic(intrinsic, args, t);
        }
        if let Some(intrinsic) = name.strip_prefix("llvm.") {
            if intrinsic.starts_with("lifetime.") || intrinsic.starts_with("experimental.noalias") {
                return Ok(None);
            }
            return self.intrinsic(intrinsic, args, t);
        }
        let function = self.l.function(f, None)?;
        let mut arguments = Vec::new();
        for &a in args {
            arguments.push(self.value(a)?);
        }
        let result = if matches!(self.types()[t], Type::Void) {
            None
        } else {
            Some(self.e(E::CallResult(function)))
        };
        self.stmt(S::Call {
            function,
            arguments,
            result,
        });
        Ok(result.map(V::E))
    }

    fn intrinsic(&mut self, name: &str, args: &[ValueId], t: TypeId) -> R<Option<V>> {
        let base = name.split('.').next().unwrap_or(name);
        let base = base.strip_prefix("fast_").unwrap_or(base);
        match base {
            "atomic" => return self.atomic(name, args, t),
            "wg" | "simdgroup" if name.ends_with(".barrier") => {
                // (memory flags, scope, ?): flags 1 device, 2 threadgroup,
                // 4 texture memory.
                let flags = match self.body.values.get(args[0]) {
                    Some(Value::Const(_, Const::Int(f))) => *f as u32,
                    _ => 7,
                };
                if self.l.kernel.is_some_and(|k| !k.uniform) {
                    return fail("a barrier in a grid of partial threadgroups");
                }
                let mut b = if base == "wg" {
                    naga::Barrier::WORK_GROUP
                } else {
                    naga::Barrier::SUB_GROUP
                };
                if flags & 5 != 0 {
                    b |= naga::Barrier::STORAGE;
                }
                self.stmt(S::ControlBarrier(b));
                return Ok(None);
            }
            "get_read_sampler" => return Ok(Some(V::E(self.u32(0)))),
            "read_texture_2d" => return self.read_texture(args, t).map(Some),
            "write_texture_2d" => {
                self.write_texture(args)?;
                return Ok(None);
            }
            _ if base.starts_with("simd_") || base.starts_with("quad_") => {
                return self.simd(name, base, args, t).map(Some);
            }
            _ => {}
        }
        let mut a = Vec::new();
        let value_args = matches!(
            base,
            "sample_texture_2d"
                | "get_width_texture_2d"
                | "get_height_texture_2d"
                | "is_function_constant_defined"
        );
        if !value_args {
            for &x in args {
                a.push(self.value(x)?);
            }
        }
        let unary = |s: &mut Self, f: Mf, a: &[Handle<E>]| s.math(f, &a[..1]);
        let e = match base {
            "fabs" | "abs" => unary(self, Mf::Abs, &a),
            "sqrt" => unary(self, Mf::Sqrt, &a),
            "rsqrt" => unary(self, Mf::InverseSqrt, &a),
            "floor" => unary(self, Mf::Floor, &a),
            "ceil" => unary(self, Mf::Ceil, &a),
            "trunc" => unary(self, Mf::Trunc, &a),
            "rint" | "round" => unary(self, Mf::Round, &a),
            "fract" => unary(self, Mf::Fract, &a),
            "sin" => unary(self, Mf::Sin, &a),
            "cos" => unary(self, Mf::Cos, &a),
            "tan" => unary(self, Mf::Tan, &a),
            "asin" => unary(self, Mf::Asin, &a),
            "acos" => unary(self, Mf::Acos, &a),
            "atan" => unary(self, Mf::Atan, &a),
            "sinh" => unary(self, Mf::Sinh, &a),
            "cosh" => unary(self, Mf::Cosh, &a),
            "tanh" => unary(self, Mf::Tanh, &a),
            "exp" => unary(self, Mf::Exp, &a),
            "exp2" => unary(self, Mf::Exp2, &a),
            "log" => unary(self, Mf::Log, &a),
            "log2" => unary(self, Mf::Log2, &a),
            "sign" => unary(self, Mf::Sign, &a),
            "saturate" => unary(self, Mf::Saturate, &a),
            "length" => unary(self, Mf::Length, &a),
            "normalize" => unary(self, Mf::Normalize, &a),
            "fmax" | "maxnum" => self.math(Mf::Max, &a),
            "fmin" | "minnum" => self.math(Mf::Min, &a),
            "pow" | "powr" => self.math(Mf::Pow, &a),
            "atan2" => self.math(Mf::Atan2, &a),
            "dot" => self.math(Mf::Dot, &a),
            "distance" => self.math(Mf::Distance, &a),
            "step" => self.math(Mf::Step, &a),
            "cross" => self.math(Mf::Cross, &a),
            "fmod" => self.bin(Bo::Modulo, a[0], a[1]),
            "mix" => self.math(Mf::Mix, &a),
            "clamp" => self.math(Mf::Clamp, &a),
            "fma" | "fmuladd" | "fmad" => self.math(Mf::Fma, &a),
            "smoothstep" => self.math(Mf::SmoothStep, &a),
            "copysign" => {
                let m = self.math(Mf::Abs, &a[..1]);
                let s = self.math(Mf::Sign, &a[1..2]);
                // sign() is 0 at 0; copysign treats +0 as positive.
                let zero = self.f32(0.0);
                let zero = self.splat_like(zero, t);
                let neg = self.bin(Bo::Less, a[1], zero);
                let neg_m = self.e(E::Unary {
                    op: naga::UnaryOperator::Negate,
                    expr: m,
                });
                let _ = s;
                self.e(E::Select {
                    condition: neg,
                    accept: neg_m,
                    reject: m,
                })
            }
            "max" | "min" => {
                let signed = name.contains(".s.");
                let fun = if base == "max" { Mf::Max } else { Mf::Min };
                if signed {
                    let x = self.bitcast(a[0], t, Scalar::I32)?;
                    let y = self.bitcast(a[1], t, Scalar::I32)?;
                    let r = self.math(fun, &[x, y]);
                    self.bitcast(r, t, Scalar::U32)?
                } else {
                    self.math(fun, &a)
                }
            }
            // Fine: each pixel's own neighbours, as Apple GPUs and the
            // interpreter take them, not one value per 2x2 quad.
            "dfdx" | "dfdy" | "fwidth" => self.e(E::Derivative {
                axis: match base {
                    "dfdx" => naga::DerivativeAxis::X,
                    "dfdy" => naga::DerivativeAxis::Y,
                    _ => naga::DerivativeAxis::Width,
                },
                ctrl: naga::DerivativeControl::Fine,
                expr: a[0],
            }),
            "any" | "all" => self.e(E::Relational {
                fun: if base == "any" {
                    naga::RelationalFunction::Any
                } else {
                    naga::RelationalFunction::All
                },
                argument: a[0],
            }),
            "convert" => {
                // air.convert.<to kind>.<to type>.<from kind>.<from type>
                let parts: Vec<&str> = name.split('.').collect();
                let to_kind = parts.get(1).copied().unwrap_or("f");
                let from_kind = parts.get(3).copied().unwrap_or("f");
                let from = self.vty(args[0]);
                match (to_kind, from_kind) {
                    ("f", "f") => a[0],
                    ("f", "u") => self.cast(CastOp::UiToFp, a[0], from, t)?,
                    ("f", "s") => self.cast(CastOp::SiToFp, a[0], from, t)?,
                    ("u", "f") => self.cast(CastOp::FpToUi, a[0], from, t)?,
                    ("s", "f") => self.cast(CastOp::FpToSi, a[0], from, t)?,
                    (_, "s") => {
                        let bits = self.int_bits(from);
                        let x = self.sext(a[0], bits, from)?;
                        let to_bits = self.int_bits(t);
                        self.mask(x, to_bits, t)
                    }
                    _ => {
                        let to_bits = self.int_bits(t);
                        self.mask(a[0], to_bits, t)
                    }
                }
            }
            "is_function_constant_defined" => {
                let g = match self.base(args[0])? {
                    Base::FunctionConstant(g) => g,
                    _ => return fail("function constant query on a non-constant"),
                };
                let index = self.l.fcs[&g];
                let defined = self.l.constants.contains_key(&index);
                self.e(E::Literal(Literal::Bool(defined)))
            }
            "sample_texture_2d" => {
                // (texture, sampler, coord, ?, offset, explicit lod?, lod or
                // bias, ?)
                let V::Texture(image) = self.val(args[0])? else {
                    return fail("sample of a non-texture");
                };
                let V::Sampler(sampler) = self.val(args[1])? else {
                    return fail("sample with a non-sampler");
                };
                let coordinate = self.value(args[2])?;
                let explicit = matches!(
                    self.body.values.get(args[5]),
                    Some(Value::Const(_, Const::Int(1)))
                );
                let lod_zero = matches!(
                    self.body.values.get(args[6]),
                    Some(Value::Const(_, Const::Null)) | Some(Value::Const(_, Const::Float(0)))
                );
                let offset_zero = matches!(
                    self.body.values.get(args[4]),
                    Some(Value::Const(_, Const::Null))
                );
                if !offset_zero {
                    return fail("texture sample with an offset");
                }
                let level = if self.l.stage != Stage::Fragment {
                    if explicit {
                        naga::SampleLevel::Exact(self.value(args[6])?)
                    } else {
                        naga::SampleLevel::Zero
                    }
                } else if explicit {
                    naga::SampleLevel::Exact(self.value(args[6])?)
                } else if lod_zero {
                    naga::SampleLevel::Auto
                } else {
                    naga::SampleLevel::Bias(self.value(args[6])?)
                };
                let texel = self.e(E::ImageSample {
                    image,
                    sampler,
                    gather: None,
                    coordinate,
                    array_index: None,
                    offset: None,
                    level,
                    depth_ref: None,
                    clamp_to_edge: false,
                });
                self.with_residency(texel, t)?
            }
            "get_width_texture_2d" | "get_height_texture_2d" => {
                let V::Texture(image) = self.val(args[0])? else {
                    return fail("size of a non-texture");
                };
                let level = if self.is_storage(image) {
                    None
                } else {
                    Some(self.value(args[1])?)
                };
                let size = self.e(E::ImageQuery {
                    image,
                    query: naga::ImageQuery::Size { level },
                });
                let index = (base == "get_height_texture_2d") as u32;
                self.e(E::AccessIndex { base: size, index })
            }
            "discard_fragment" => {
                self.stmt(S::Kill);
                return Ok(None);
            }
            other => return fail(format!("intrinsic air.{other} ({name})")),
        };
        Ok(Some(V::E(e)))
    }

    // --- Kernels ------------------------------------------------------

    /// Whether `image` is a storage texture (one the shader writes).
    fn is_storage(&self, image: Handle<E>) -> bool {
        let E::GlobalVariable(g) = self.f.expressions[image] else {
            return false;
        };
        let ty = self.l.out.global_variables[g].ty;
        matches!(
            self.l.out.types[ty].inner,
            Ti::Image {
                class: naga::ImageClass::Storage { .. },
                ..
            }
        )
    }

    /// `v`, paired with a residency flag when the call returns
    /// `{texel, i8}`, as newer compilers' texture functions do.
    fn with_residency(&mut self, v: Handle<E>, t: TypeId) -> R<Handle<E>> {
        let Type::Struct { fields, .. } = self.types()[t].clone() else {
            return Ok(v);
        };
        let ty = self.l.value_type(t)?;
        let mut components = vec![v];
        for &f in &fields[1..] {
            let fty = self.l.value_type(f)?;
            components.push(self.e(E::ZeroValue(fty)));
        }
        Ok(self.e(E::Compose { ty, components }))
    }

    /// `air.read_texture_2d(texture, sampler, coord, offset, lod, access)`.
    fn read_texture(&mut self, args: &[ValueId], t: TypeId) -> R<V> {
        let V::Texture(image) = self.val(args[0])? else {
            return fail("read of a non-texture");
        };
        let coordinate = self.value(args[2])?;
        let level = if self.is_storage(image) {
            None
        } else {
            Some(self.value(args[4])?)
        };
        let texel = self.e(E::ImageLoad {
            image,
            coordinate,
            array_index: None,
            sample: None,
            level,
        });
        // The texel's type is the image's; the call's may be the same
        // numbers with another signedness.
        let want = match &self.types()[t] {
            Type::Struct { fields, .. } => fields[0],
            _ => t,
        };
        let texel = match self.types()[elem_type(self.types(), want)] {
            Type::Int(_) if self.image_kind(image) == Some(ScalarKind::Sint) => {
                self.bitcast(texel, want, Scalar::U32)?
            }
            _ => texel,
        };
        Ok(V::E(self.with_residency(texel, t)?))
    }

    /// The scalar kind of an image's texels.
    fn image_kind(&self, image: Handle<E>) -> Option<ScalarKind> {
        let E::GlobalVariable(g) = self.f.expressions[image] else {
            return None;
        };
        let ty = self.l.out.global_variables[g].ty;
        match self.l.out.types[ty].inner {
            Ti::Image {
                class: naga::ImageClass::Sampled { kind, .. },
                ..
            } => Some(kind),
            Ti::Image {
                class: naga::ImageClass::Storage { format, .. },
                ..
            } => Some(Scalar::from(format).kind),
            Ti::Image {
                class: naga::ImageClass::Depth { .. },
                ..
            } => Some(ScalarKind::Float),
            _ => None,
        }
    }

    /// `air.write_texture_2d(texture, coord, texel, lod, access)`.
    fn write_texture(&mut self, args: &[ValueId]) -> R<()> {
        let V::Texture(image) = self.val(args[0])? else {
            return fail("write to a non-texture");
        };
        if !self.is_storage(image) {
            return fail("write to a texture not declared for writing");
        }
        let coordinate = self.value(args[1])?;
        let mut value = self.value(args[2])?;
        let vt = self.vty(args[2]);
        if self.image_kind(image) == Some(ScalarKind::Sint) {
            value = self.bitcast(value, vt, Scalar::I32)?;
        }
        self.stmt(S::ImageStore {
            image,
            coordinate,
            array_index: None,
            value,
        });
        Ok(())
    }

    /// `air.atomic.<global|local>.<op>[.<s|u|f>].<type>(pointer, ...)`.
    fn atomic(&mut self, name: &str, args: &[ValueId], t: TypeId) -> R<Option<V>> {
        let parts: Vec<&str> = name.split('.').collect();
        let op = parts.get(2).copied().unwrap_or("");
        let base = self.base(args[0])?;
        let Base::Global(g) = base else {
            return fail(format!("atomic on {base:?}"));
        };
        let space = self.l.out.global_variables[g].space;
        if !matches!(
            space,
            AddressSpace::Storage { .. } | AddressSpace::WorkGroup
        ) {
            return fail("atomic on private memory");
        }
        self.l.atomics.insert(g);
        let ty = if op == "store" { self.vty(args[1]) } else { t };
        let float = match self.types()[ty] {
            Type::Int(32) => false,
            Type::Float => true,
            ref other => return fail(format!("atomic on {other:?}")),
        };
        let signed = parts.contains(&"s");
        let off = self.value(args[0])?;
        let pointer = self.word_ptr(base, off)?;
        let u32t = self.l.scalar_ty(Scalar::U32);
        let f32t = self.l.scalar_ty(Scalar::F32);
        let bits = |s: &mut Self, v: Handle<E>| {
            if float {
                s.e(E::Bitcast { expr: v, ty: u32t })
            } else {
                v
            }
        };
        let unbits = |s: &mut Self, v: Handle<E>| {
            if float {
                s.e(E::Bitcast { expr: v, ty: f32t })
            } else {
                v
            }
        };
        use naga::AtomicFunction as Af;
        let simple = match op {
            "add" if !float => Some(Af::Add),
            "sub" if !float => Some(Af::Subtract),
            "and" => Some(Af::And),
            "or" => Some(Af::InclusiveOr),
            "xor" => Some(Af::ExclusiveOr),
            "xchg" => Some(Af::Exchange { compare: None }),
            "max" if !float && !signed => Some(Af::Max),
            "min" if !float && !signed => Some(Af::Min),
            _ => None,
        };
        Ok(Some(V::E(match op {
            "load" => {
                let w = self.e(E::Load { pointer });
                unbits(self, w)
            }
            "store" => {
                let v = self.value(args[1])?;
                let value = bits(self, v);
                self.stmt(S::Store { pointer, value });
                return Ok(None);
            }
            "cmpxchg" => {
                // (pointer, pointer to expected, desired, ...): writes back
                // what memory held when it differs, and returns whether
                // it swapped.
                let eb = self.base(args[1])?;
                let eoff = self.value(args[1])?;
                let expected = self.read(eb, eoff, ty)?;
                let expected_bits = bits(self, expected);
                let d = self.value(args[2])?;
                let desired = bits(self, d);
                let rty = self.l.out.generate_predeclared_type(
                    naga::PredeclaredType::AtomicCompareExchangeWeakResult(Scalar::U32),
                );
                let result = self.e(E::AtomicResult {
                    ty: rty,
                    comparison: true,
                });
                self.stmt(S::Atomic {
                    pointer,
                    fun: Af::Exchange {
                        compare: Some(expected_bits),
                    },
                    value: desired,
                    result: Some(result),
                });
                let old = self.e(E::AccessIndex {
                    base: result,
                    index: 0,
                });
                let swapped = self.e(E::AccessIndex {
                    base: result,
                    index: 1,
                });
                let missed = self.e(E::Unary {
                    op: naga::UnaryOperator::LogicalNot,
                    expr: swapped,
                });
                let old = unbits(self, old);
                self.open_block();
                self.write(eb, eoff, ty, old)?;
                let accept = self.close_block();
                self.stmt(S::If {
                    condition: missed,
                    accept,
                    reject: Block::new(),
                });
                let (one, zero) = (self.u32(1), self.u32(0));
                self.e(E::Select {
                    condition: swapped,
                    accept: one,
                    reject: zero,
                })
            }
            _ if simple.is_some() => {
                let v = self.value(args[1])?;
                let result = self.e(E::AtomicResult {
                    ty: u32t,
                    comparison: false,
                });
                self.stmt(S::Atomic {
                    pointer,
                    fun: simple.unwrap(),
                    value: v,
                    result: Some(result),
                });
                result
            }
            "add" | "sub" | "max" | "min" => {
                // Signed min and max, and float arithmetic: swap in a new
                // value until no other thread got there first.
                let v = self.value(args[1])?;
                let held = self.local(format!("atomic{}", self.f.local_variables.len()), u32t);
                let rty = self.l.out.generate_predeclared_type(
                    naga::PredeclaredType::AtomicCompareExchangeWeakResult(Scalar::U32),
                );
                self.open_block();
                let old_bits = self.e(E::Load { pointer });
                let new = if float {
                    let old = unbits(self, old_bits);
                    match op {
                        "add" => self.bin(Bo::Add, old, v),
                        "sub" => self.bin(Bo::Subtract, old, v),
                        "max" => self.math(Mf::Max, &[old, v]),
                        _ => self.math(Mf::Min, &[old, v]),
                    }
                } else {
                    let i32t = self.l.scalar_ty(Scalar::I32);
                    let old = self.e(E::Bitcast {
                        expr: old_bits,
                        ty: i32t,
                    });
                    let x = self.e(E::Bitcast { expr: v, ty: i32t });
                    let r = match op {
                        "max" => self.math(Mf::Max, &[old, x]),
                        "min" => self.math(Mf::Min, &[old, x]),
                        "add" => self.bin(Bo::Add, old, x),
                        _ => self.bin(Bo::Subtract, old, x),
                    };
                    self.e(E::Bitcast { expr: r, ty: u32t })
                };
                let new_bits = bits(self, new);
                let result = self.e(E::AtomicResult {
                    ty: rty,
                    comparison: true,
                });
                self.stmt(S::Atomic {
                    pointer,
                    fun: Af::Exchange {
                        compare: Some(old_bits),
                    },
                    value: new_bits,
                    result: Some(result),
                });
                let old = self.e(E::AccessIndex {
                    base: result,
                    index: 0,
                });
                let hp = self.e(E::LocalVariable(held));
                self.stmt(S::Store {
                    pointer: hp,
                    value: old,
                });
                let swapped = self.e(E::AccessIndex {
                    base: result,
                    index: 1,
                });
                self.stmt(S::If {
                    condition: swapped,
                    accept: Block::from_vec(vec![S::Break]),
                    reject: Block::new(),
                });
                let body = self.close_block();
                self.stmt(S::Loop {
                    body,
                    continuing: Block::new(),
                    break_if: None,
                });
                let hp = self.e(E::LocalVariable(held));
                let w = self.e(E::Load { pointer: hp });
                unbits(self, w)
            }
            other => return fail(format!("atomic {other} ({name})")),
        })))
    }

    /// `air.simd_*` and `air.quad_*`: functions of a SIMD group's values.
    fn simd(&mut self, name: &str, base: &str, args: &[ValueId], t: TypeId) -> R<V> {
        let (op, quad) = match base.strip_prefix("quad_") {
            Some(op) => (op, true),
            None => (base.strip_prefix("simd_").unwrap_or(base), false),
        };
        let signed = name.contains(".s.");
        let x = self.value(args[0])?;
        let x = if signed {
            self.bitcast(x, t, Scalar::I32)?
        } else {
            x
        };
        let ty = if signed {
            match &self.types()[t] {
                Type::Vector(n, _) => {
                    let size = match n {
                        2 => VectorSize::Bi,
                        3 => VectorSize::Tri,
                        _ => VectorSize::Quad,
                    };
                    self.l.ty(Ti::Vector {
                        size,
                        scalar: Scalar::I32,
                    })
                }
                _ => self.l.scalar_ty(Scalar::I32),
            }
        } else {
            self.l.value_type(t)?
        };
        let result = self.e(E::SubgroupOperationResult { ty });
        use naga::{CollectiveOperation as Co, GatherMode as G, SubgroupOperation as So};
        let collective = |op: &str| -> Option<(So, Co)> {
            let (kind, rest) = if let Some(r) = op.strip_prefix("prefix_exclusive_") {
                (Co::ExclusiveScan, r)
            } else if let Some(r) = op.strip_prefix("prefix_inclusive_") {
                (Co::InclusiveScan, r)
            } else {
                (Co::Reduce, op)
            };
            Some((
                match rest {
                    "sum" => So::Add,
                    "product" => So::Mul,
                    "max" => So::Max,
                    "min" => So::Min,
                    "and" => So::And,
                    "or" => So::Or,
                    "xor" => So::Xor,
                    _ => return None,
                },
                kind,
            ))
        };
        if let (Some((op, collective_op)), false) = (collective(op), quad) {
            self.stmt(S::SubgroupCollectiveOperation {
                op,
                collective_op,
                argument: x,
                result,
            });
        } else {
            let index = |s: &mut Self| -> R<Handle<E>> {
                let i = s.value(args[1])?;
                Ok(i)
            };
            let mode = match (op, quad) {
                ("shuffle", false) => G::Shuffle(index(self)?),
                ("broadcast", false) => G::Broadcast(index(self)?),
                ("shuffle_up", false) => G::ShuffleUp(index(self)?),
                ("shuffle_down", false) => G::ShuffleDown(index(self)?),
                ("shuffle_xor", false) => G::ShuffleXor(index(self)?),
                ("broadcast_first", false) => G::BroadcastFirst,
                ("broadcast", true) => G::QuadBroadcast(index(self)?),
                _ => return fail(format!("SIMD-group function air.{name}")),
            };
            self.stmt(S::SubgroupGather {
                mode,
                argument: x,
                result,
            });
        }
        Ok(V::E(if signed {
            self.bitcast(result, t, Scalar::U32)?
        } else {
            result
        }))
    }

    // --- Control flow -------------------------------------------------

    fn terminator(&self, b: BlockId) -> &'a Inst {
        let last = *self.body.blocks[b].insts.last().expect("a terminator");
        &self.body.insts[last].inst
    }

    /// Stores the values a branch from `from` to `to` gives `to`'s phis.
    fn edge(&mut self, from: BlockId, to: BlockId) -> R<()> {
        let mut pending = Vec::new();
        for &i in &self.body.blocks[to].insts {
            let ins = &self.body.insts[i];
            let Inst::Phi { incoming } = &ins.inst else {
                break;
            };
            let Some(&(v, _)) = incoming.iter().find(|(_, b)| *b == from) else {
                continue;
            };
            let r = ins.result.expect("phi result");
            let Some(&home) = self.homes.get(&r) else {
                continue;
            };
            let x = match self.val(v)? {
                V::E(e) | V::Ptr(e) => e,
                _ => continue,
            };
            pending.push((home, x));
        }
        for (home, x) in pending {
            let p = self.e(E::LocalVariable(home));
            self.stmt(S::Store {
                pointer: p,
                value: x,
            });
        }
        Ok(())
    }

    /// Where the two sides of a branch in `b` meet again, if inside the
    /// current loop.
    fn merge(&self, b: BlockId) -> Option<BlockId> {
        let m = self.cfg.ipdom[b]?;
        match self.loops.last() {
            Some(ctx) => {
                let body = self.cfg.loops[ctx.header].as_ref()?;
                (body.contains(&m) && m != ctx.header).then_some(m)
            }
            None => Some(m),
        }
    }

    fn arm(
        &mut self,
        from: BlockId,
        to: BlockId,
        merge: Option<BlockId>,
        saved: &HashMap<ValueId, V>,
    ) -> R<Block> {
        self.open_block();
        self.cache = saved.clone();
        self.edge(from, to)?;
        if Some(to) != merge {
            self.region(to, merge, false)?;
        }
        Ok(self.close_block())
    }

    fn region(&mut self, mut cur: BlockId, stop: Option<BlockId>, mut entering: bool) -> R<()> {
        loop {
            if Some(cur) == stop {
                return Ok(());
            }
            if !entering {
                if let Some(ctx) = self.loops.last() {
                    if cur == ctx.header {
                        self.stmt(S::Continue);
                        return Ok(());
                    }
                    if let Some(k) = ctx.exits.iter().position(|&e| e == cur) {
                        if let Some(sel) = ctx.selector {
                            let p = self.e(E::LocalVariable(sel));
                            let v = self.u32(k as u32);
                            self.stmt(S::Store {
                                pointer: p,
                                value: v,
                            });
                        }
                        self.stmt(S::Break);
                        return Ok(());
                    }
                }
            }
            let is_header = self.cfg.loops[cur].is_some();
            let entering_this = entering && self.loops.last().map(|c| c.header) == Some(cur);
            if is_header && !entering_this {
                let body = self.cfg.loops[cur].clone().unwrap();
                let mut exits = Vec::new();
                for &b in &body {
                    for &s in &self.cfg.succs[b] {
                        if !body.contains(&s) && !exits.contains(&s) {
                            exits.push(s);
                        }
                    }
                }
                exits.sort_unstable();
                let selector = if exits.len() > 1 {
                    let u = self.l.scalar_ty(Scalar::U32);
                    Some(self.local(format!("exit{cur}"), u))
                } else {
                    None
                };
                self.loops.push(LoopCtx {
                    header: cur,
                    exits: exits.clone(),
                    selector,
                });
                self.open_block();
                self.region(cur, None, true)?;
                let lb = self.close_block();
                self.loops.pop();
                self.stmt(S::Loop {
                    body: lb,
                    continuing: Block::new(),
                    break_if: None,
                });
                match exits.len() {
                    0 => return Ok(()),
                    1 => {
                        cur = exits[0];
                        entering = false;
                        continue;
                    }
                    _ => {
                        let sel = selector.unwrap();
                        let p = self.e(E::LocalVariable(sel));
                        let selv = self.e(E::Load { pointer: p });
                        let mut cases = Vec::new();
                        for (k, &e) in exits.iter().enumerate() {
                            self.open_block();
                            self.cache.clear();
                            self.region(e, stop, false)?;
                            let body = self.close_block();
                            cases.push(naga::SwitchCase {
                                value: naga::SwitchValue::U32(k as u32),
                                body,
                                fall_through: false,
                            });
                        }
                        cases.push(naga::SwitchCase {
                            value: naga::SwitchValue::Default,
                            body: Block::new(),
                            fall_through: false,
                        });
                        self.stmt(S::Switch {
                            selector: selv,
                            cases,
                        });
                        return Ok(());
                    }
                }
            }
            entering = false;
            self.block(cur)?;
            match self.terminator(cur).clone() {
                Inst::Ret(v) => {
                    let value = match v {
                        Some(v) => Some(self.ret_value(v)?),
                        None => None,
                    };
                    self.stmt(S::Return { value });
                    return Ok(());
                }
                Inst::Unreachable => {
                    let value = match self.out {
                        Some((ty, _, _)) => Some(self.e(E::ZeroValue(ty))),
                        None => self
                            .f
                            .result
                            .as_ref()
                            .map(|r| r.ty)
                            .map(|ty| self.e(E::ZeroValue(ty))),
                    };
                    self.stmt(S::Return { value });
                    return Ok(());
                }
                Inst::Br(t) => {
                    self.edge(cur, t)?;
                    cur = t;
                }
                Inst::CondBr { cond, then, other } => {
                    let merge = self.merge(cur);
                    let c = self.value(cond)?;
                    let saved = self.cache.clone();
                    let accept = self.arm(cur, then, merge, &saved)?;
                    let reject = self.arm(cur, other, merge, &saved)?;
                    self.stmt(S::If {
                        condition: c,
                        accept,
                        reject,
                    });
                    match merge {
                        Some(m) => cur = m,
                        None => return Ok(()),
                    }
                }
                Inst::Switch {
                    cond,
                    default,
                    cases,
                } => {
                    let merge = self.merge(cur);
                    let selector = self.value(cond)?;
                    let saved = self.cache.clone();
                    let mut out = Vec::new();
                    let mut targets: Vec<BlockId> = Vec::new();
                    for &(_, b) in &cases {
                        if !targets.contains(&b) && b != default {
                            targets.push(b);
                        }
                    }
                    for target in targets {
                        let values: Vec<u32> = cases
                            .iter()
                            .filter(|(_, b)| *b == target)
                            .map(|(v, _)| match self.body.values.get(*v as usize) {
                                Some(Value::Const(_, Const::Int(i))) => *i as u32,
                                _ => 0,
                            })
                            .collect();
                        let body = self.arm(cur, target, merge, &saved)?;
                        for (k, v) in values.iter().enumerate() {
                            let last = k + 1 == values.len();
                            out.push(naga::SwitchCase {
                                value: naga::SwitchValue::U32(*v),
                                body: if last { body.clone() } else { Block::new() },
                                fall_through: !last,
                            });
                        }
                    }
                    let body = self.arm(cur, default, merge, &saved)?;
                    out.push(naga::SwitchCase {
                        value: naga::SwitchValue::Default,
                        body,
                        fall_through: false,
                    });
                    self.stmt(S::Switch {
                        selector,
                        cases: out,
                    });
                    match merge {
                        Some(m) => cur = m,
                        None => return Ok(()),
                    }
                }
                other => return fail(format!("terminator {other:?}")),
            }
        }
    }

    fn ret_value(&mut self, v: ValueId) -> R<Handle<E>> {
        let x = self.value(v)?;
        let Some((ty, kept, is_struct)) = self.out.clone() else {
            return Ok(x);
        };
        let mut comps = Vec::new();
        for (k, flag) in kept {
            let c = if is_struct {
                self.e(E::AccessIndex { base: x, index: k })
            } else {
                x
            };
            comps.push(if flag {
                let one = self.e(E::Literal(naga::Literal::U32(1)));
                let zero = self.e(E::Literal(naga::Literal::U32(0)));
                self.e(E::Select {
                    condition: c,
                    accept: one,
                    reject: zero,
                })
            } else {
                c
            });
        }
        Ok(self.e(E::Compose {
            ty,
            components: comps,
        }))
    }
}

/// The values an instruction reads.
fn operands(inst: &Inst) -> Vec<ValueId> {
    match inst {
        Inst::Bin { lhs, rhs, .. } | Inst::Cmp { lhs, rhs, .. } => vec![*lhs, *rhs],
        Inst::FNeg(v) | Inst::Freeze(v) | Inst::Load { pointer: v } => vec![*v],
        Inst::Cast { value, .. } => vec![*value],
        Inst::Select { cond, then, other } => vec![*cond, *then, *other],
        Inst::ExtractElement { vector, index } => vec![*vector, *index],
        Inst::InsertElement {
            vector,
            element,
            index,
        } => vec![*vector, *element, *index],
        Inst::Shuffle { a, b, mask } => vec![*a, *b, *mask],
        Inst::ExtractValue { aggregate, .. } => vec![*aggregate],
        Inst::InsertValue {
            aggregate, value, ..
        } => vec![*aggregate, *value],
        Inst::Gep {
            pointer, indices, ..
        } => {
            let mut v = vec![*pointer];
            v.extend(indices);
            v
        }
        Inst::Store { pointer, value } => vec![*pointer, *value],
        Inst::Call { args, .. } => args.clone(),
        Inst::CondBr { cond, .. } => vec![*cond],
        Inst::Switch { cond, .. } => vec![*cond],
        Inst::Ret(Some(v)) => vec![*v],
        _ => Vec::new(),
    }
}
