//! Runs AIR functions directly on the CPU, one invocation at a time.
//!
//! This is the always-available way to run a shader, and an independent
//! check of the GPU translation: the two share only the bitcode reader.
//! Floats are 32-bit throughout (halves too), as in the GPU translation.
//! Derivatives are zero, since one invocation has no neighbours.

use std::collections::HashMap;

use crate::air::{self, Arg};
use crate::ir::{BinOp, CastOp, Const, Inst, Module, Type, TypeId, Value, ValueId};
use crate::lower::ConstantValue;

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    F(f32),
    /// An integer, masked to its type's width; booleans are 0 or 1.
    I(u64),
    Agg(Vec<Val>),
    /// A byte offset into a memory region.
    Ptr(usize, u64),
    Texture(u32),
    Sampler(u32),
}

impl Val {
    pub fn f(&self) -> f32 {
        match self {
            Val::F(f) => *f,
            Val::I(i) => *i as f32,
            _ => 0.0,
        }
    }

    pub fn i(&self) -> u64 {
        match self {
            Val::I(i) => *i,
            Val::F(f) => f.to_bits() as u64,
            _ => 0,
        }
    }

    fn parts(&self) -> &[Val] {
        match self {
            Val::Agg(v) => v,
            other => std::slice::from_ref(other),
        }
    }
}

/// How a sample picks its mip level.
#[derive(Clone, Copy, Debug)]
pub enum Level {
    Auto,
    Bias(f32),
    Exact(f32),
}

/// What the shader samples.
pub trait Textures {
    fn sample(&self, texture: u32, sampler: u32, coord: [f32; 2], level: Level) -> [f32; 4];
}

#[derive(Debug)]
pub struct Error(pub String);

type R<T> = Result<T, Error>;

fn fail<T>(m: impl Into<String>) -> R<T> {
    Err(Error(m.into()))
}

fn mask(bits: u32, v: u64) -> u64 {
    if bits >= 64 {
        v
    } else {
        v & ((1u64 << bits) - 1)
    }
}

fn sext(bits: u32, v: u64) -> i64 {
    if bits >= 64 {
        v as i64
    } else {
        ((v << (64 - bits)) as i64) >> (64 - bits)
    }
}

fn f16_to_f32(b: u16) -> f32 {
    let sign = if b >> 15 == 1 { -1.0 } else { 1.0 };
    let e = ((b >> 10) & 31) as i32;
    let f = (b & 1023) as f32;
    sign * if e == 0 {
        f * 2f32.powi(-24)
    } else if e == 31 {
        if f == 0.0 {
            f32::INFINITY
        } else {
            f32::NAN
        }
    } else {
        (1.0 + f / 1024.0) * 2f32.powi(e - 15)
    }
}

fn f32_to_f16(x: f32) -> u16 {
    let bits = x.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let e = ((bits >> 23) & 0xff) as i32 - 127 + 15;
    let m = bits & 0x7f_ffff;
    if (bits >> 23) & 0xff == 0xff {
        return sign | 0x7c00 | if m != 0 { 0x200 } else { 0 };
    }
    if e >= 31 {
        return sign | 0x7c00;
    }
    if e <= 0 {
        if e < -10 {
            return sign;
        }
        let m = (m | 0x80_0000) >> (1 - e);
        return sign | ((m + 0x1000) >> 13) as u16;
    }
    let h = sign as u32 | ((e as u32) << 10) | (m >> 13);
    // Round to nearest.
    (h + ((m >> 12) & 1)) as u16
}

/// Where derivatives come from. One invocation has no neighbours, so to
/// get real derivatives, run the horizontal and vertical neighbours first
/// with [`Derivatives::Record`], then this one with [`Derivatives::Use`].
#[derive(Clone, Debug, Default)]
pub enum Derivatives {
    /// Every derivative is zero.
    #[default]
    Zero,
    /// Remember what each derivative is taken of, in order.
    Record(Vec<Val>),
    /// Take derivatives against the neighbours' recorded values: `sx` is
    /// 1 when the horizontal neighbour is to the right, -1 when to the
    /// left; `sy` likewise for below and above.
    Use {
        dx: Vec<Val>,
        dy: Vec<Val>,
        sx: f32,
        sy: f32,
        next: usize,
    },
}

pub struct Machine<'a> {
    m: &'a Module,
    pub derivatives: Derivatives,
    pub memory: Vec<Vec<u8>>,
    globals: HashMap<usize, usize>,
    fcs: HashMap<usize, u32>,
    constants: &'a HashMap<u32, ConstantValue>,
    textures: &'a dyn Textures,
    steps: u64,
    /// The bound buffers' arguments, by argument number.
    bound: Vec<(usize, Val)>,
    /// Memory regions below this outlive a run.
    base: usize,
    discarded: bool,
}

impl<'a> Machine<'a> {
    pub fn new(
        m: &'a Module,
        constants: &'a HashMap<u32, ConstantValue>,
        textures: &'a dyn Textures,
    ) -> Self {
        let fcs = air::function_constants(m)
            .into_iter()
            .map(|f| (f.global, f.index))
            .collect();
        let mut machine = Machine {
            m,
            memory: Vec::new(),
            globals: HashMap::new(),
            fcs,
            constants,
            textures,
            steps: 0,
            derivatives: Derivatives::Zero,
            bound: Vec::new(),
            base: 0,
            discarded: false,
        };
        machine.init_globals();
        machine
    }

    fn init_globals(&mut self) {
        for (g, global) in self.m.globals.iter().enumerate() {
            let size = alloc_size(&self.m.types, global.value_type) as usize;
            let mut bytes = vec![0u8; size];
            if let Some(init) = global.init {
                let mut b = Vec::new();
                if const_bytes(self.m, &self.m.values, init, &mut b).is_ok() {
                    let n = b.len().min(size);
                    bytes[..n].copy_from_slice(&b[..n]);
                }
            }
            self.globals.insert(g, self.memory.len());
            self.memory.push(bytes);
        }
    }

    /// Runs `llvm.global_ctors`.
    fn static_init(&mut self) -> R<()> {
        let Some(g) = self
            .m
            .globals
            .iter()
            .position(|g| g.name == "llvm.global_ctors")
        else {
            return Ok(());
        };
        let Some(init) = self.m.globals[g].init else {
            return Ok(());
        };
        let Some(Value::Const(_, Const::Aggregate(items))) = self.m.values.get(init) else {
            return Ok(());
        };
        for &item in items {
            if let Some(Value::Const(_, Const::Aggregate(parts))) = self.m.values.get(item) {
                if let Some(Value::Function(f)) = parts.get(1).and_then(|&p| self.m.values.get(p)) {
                    self.call(*f, Vec::new())?;
                }
            }
        }
        Ok(())
    }

    /// Runs an entry point. `inputs` are its stage inputs by argument
    /// number; `buffers` its buffers by Metal index. Returns the returned
    /// value's fields.
    pub fn run_entry(
        &mut self,
        entry: &air::EntryPoint,
        inputs: &HashMap<usize, Val>,
        buffers: &HashMap<u32, Vec<u8>>,
    ) -> R<Vec<Val>> {
        self.bind(entry, |slot| {
            buffers.get(&slot).cloned().unwrap_or_default()
        })?;
        self.run(entry, inputs)
    }

    /// Gets ready to [`run`](Self::run) `entry` many times: runs the static
    /// initialisers and copies in its buffers, each from `buffer(slot)`.
    /// What runs write to buffers is kept from one run to the next.
    pub fn bind(
        &mut self,
        entry: &air::EntryPoint,
        mut buffer: impl FnMut(u32) -> Vec<u8>,
    ) -> R<()> {
        self.memory.truncate(self.m.globals.len());
        self.steps = 0;
        self.static_init()?;
        self.bound.clear();
        for (i, kind) in entry.args.iter().enumerate() {
            if let Arg::Buffer { slot, .. } = kind {
                self.bound.push((i, Val::Ptr(self.memory.len(), 0)));
                self.memory.push(buffer(*slot));
            }
        }
        self.base = self.memory.len();
        Ok(())
    }

    /// Runs the entry point last [`bind`](Self::bind)-ed with these stage
    /// inputs, by argument number. Returns the returned value's fields.
    pub fn run(&mut self, entry: &air::EntryPoint, inputs: &HashMap<usize, Val>) -> R<Vec<Val>> {
        self.memory.truncate(self.base);
        self.steps = 0;
        self.discarded = false;
        let mut args = Vec::with_capacity(entry.args.len());
        for (i, kind) in entry.args.iter().enumerate() {
            args.push(match kind {
                Arg::Buffer { .. } => self
                    .bound
                    .iter()
                    .find(|(n, _)| *n == i)
                    .map_or(Val::Ptr(0, 0), |(_, v)| v.clone()),
                Arg::Texture { slot, .. } => Val::Texture(*slot),
                Arg::Sampler { slot } => Val::Sampler(*slot),
                _ => inputs.get(&i).cloned().unwrap_or(Val::I(0)),
            });
        }
        let r = self.call(entry.function, args)?;
        Ok(match r {
            Val::Agg(v) if matches!(self.ret_type(entry.function), Some(Type::Struct { .. })) => v,
            other => vec![other],
        })
    }

    /// Whether the last run discarded its fragment.
    pub fn discarded(&self) -> bool {
        self.discarded
    }

    fn ret_type(&self, f: usize) -> Option<&Type> {
        match &self.m.types[self.m.functions[f].ty] {
            Type::Function { ret, .. } => self.m.types.get(*ret),
            _ => None,
        }
    }

    fn constant(&self, t: TypeId, c: &Const, frame: &[Option<Val>]) -> R<Val> {
        let types = &self.m.types;
        Ok(match c {
            Const::Null | Const::Undef | Const::Poison => zero(types, t),
            Const::Int(i) => Val::I(mask(int_bits(types, t), *i as u64)),
            Const::Float(bits) => Val::F(match types[t] {
                Type::Half => f16_to_f32(*bits as u16),
                Type::Double => f64::from_bits(*bits) as f32,
                _ => f32::from_bits(*bits as u32),
            }),
            Const::Data(items) => {
                let e = elem(types, t);
                Val::Agg(
                    items
                        .iter()
                        .map(|&x| match types[e] {
                            Type::Half => Val::F(f16_to_f32(x as u16)),
                            Type::Float => Val::F(f32::from_bits(x as u32)),
                            Type::Double => Val::F(f64::from_bits(x) as f32),
                            _ => Val::I(x),
                        })
                        .collect(),
                )
            }
            Const::Aggregate(items) => Val::Agg(
                items
                    .iter()
                    .map(|&v| self.get(v, frame))
                    .collect::<R<_>>()?,
            ),
            Const::Cast(_, v) => self.get(*v, frame)?,
            Const::Gep { .. } | Const::Unsupported(_) => return fail(format!("constant {c:?}")),
        })
    }

    fn get(&self, v: ValueId, frame: &[Option<Val>]) -> R<Val> {
        if let Some(Some(x)) = frame.get(v) {
            return Ok(x.clone());
        }
        match self.m.values.get(v) {
            Some(Value::Const(t, c)) => self.constant(*t, c, frame),
            Some(Value::Global(g)) => Ok(Val::Ptr(self.globals[g], 0)),
            _ => fail(format!("value %{v} has no value")),
        }
    }

    pub fn call(&mut self, f: usize, args: Vec<Val>) -> R<Val> {
        let m = self.m;
        let func = &m.functions[f];
        let Some(body) = &func.body else {
            return fail(format!("call to {}", func.name));
        };
        let mut frame: Vec<Option<Val>> = vec![None; body.values.len()];
        // Function-level constants and arguments.
        for (v, value) in body.values.iter().enumerate() {
            match value {
                Value::Arg(i) => frame[v] = args.get(*i).cloned(),
                Value::Const(t, c) if v >= m.values.len() => {
                    frame[v] = Some(self.constant(*t, c, &frame)?);
                }
                _ => {}
            }
        }
        let mut block = 0usize;
        let mut prev = usize::MAX;
        loop {
            // Phis, all read before any is written.
            let insts = &body.blocks[block].insts;
            let mut phis = Vec::new();
            for &i in insts {
                let ins = &body.insts[i];
                let Inst::Phi { incoming } = &ins.inst else {
                    break;
                };
                let v = incoming
                    .iter()
                    .find(|(_, b)| *b == prev)
                    .map(|(v, _)| *v)
                    .ok_or(Error("phi without an incoming value".into()))?;
                phis.push((ins.result.unwrap(), self.get(v, &frame)?));
            }
            for (r, v) in phis {
                frame[r] = Some(v);
            }
            for &i in insts {
                let ins = &body.insts[i];
                self.steps += 1;
                if self.steps > 5_000_000 {
                    return fail("too many steps");
                }
                match &ins.inst {
                    Inst::Phi { .. } => continue,
                    Inst::Ret(v) => {
                        return match v {
                            Some(v) => self.get(*v, &frame),
                            None => Ok(Val::I(0)),
                        };
                    }
                    Inst::Unreachable => return Ok(zero(&m.types, self.ret_ty(f))),
                    Inst::Br(t) => {
                        prev = block;
                        block = *t;
                        break;
                    }
                    Inst::CondBr { cond, then, other } => {
                        prev = block;
                        block = if self.get(*cond, &frame)?.i() & 1 != 0 {
                            *then
                        } else {
                            *other
                        };
                        break;
                    }
                    Inst::Switch {
                        cond,
                        default,
                        cases,
                    } => {
                        let c = self.get(*cond, &frame)?.i();
                        prev = block;
                        block = *default;
                        for (v, b) in cases {
                            if self.get(*v as usize, &frame)?.i() == c {
                                block = *b;
                                break;
                            }
                        }
                        break;
                    }
                    inst => {
                        let r = self.exec(inst, ins.ty, &frame, body)?;
                        if let (Some(res), Some(r)) = (ins.result, r) {
                            frame[res] = Some(r);
                        }
                    }
                }
            }
        }
    }

    fn ret_ty(&self, f: usize) -> TypeId {
        match &self.m.types[self.m.functions[f].ty] {
            Type::Function { ret, .. } => *ret,
            _ => 0,
        }
    }

    fn exec(
        &mut self,
        inst: &Inst,
        t: TypeId,
        frame: &[Option<Val>],
        body: &crate::ir::Body,
    ) -> R<Option<Val>> {
        let types = &self.m.types;
        let g = |v: ValueId| self.get(v, frame);
        Ok(Some(match inst {
            Inst::Bin { op, lhs, rhs } => {
                let bits = int_bits(types, t);
                let (a, b) = (g(*lhs)?, g(*rhs)?);
                zip(&a, &b, &mut |x, y| bin(*op, bits, x, y))?
            }
            Inst::FNeg(v) => map(&g(*v)?, &mut |x| Ok(Val::F(-x.f())))?,
            Inst::Cast { op, value, to } => {
                let from = body.types[*value];
                let x = g(*value)?;
                if matches!(types[*to], Type::Ptr(_)) {
                    return Ok(Some(x));
                }
                if *op == CastOp::Bitcast {
                    let mut bytes = Vec::new();
                    to_bytes(types, from, &x, &mut bytes);
                    from_bytes(types, *to, &bytes)
                } else {
                    let fb = int_bits(types, from);
                    let tb = int_bits(types, *to);
                    map(&x, &mut |x| cast(*op, fb, tb, x))?
                }
            }
            Inst::Cmp { pred, lhs, rhs } => {
                let bits = int_bits(types, body.types[*lhs]);
                let (a, b) = (g(*lhs)?, g(*rhs)?);
                zip(&a, &b, &mut |x, y| {
                    Ok(Val::I(cmp(pred.0, bits, x, y) as u64))
                })?
            }
            Inst::Select { cond, then, other } => {
                let c = g(*cond)?;
                let (a, b) = (g(*then)?, g(*other)?);
                match (&c, &a, &b) {
                    (Val::Agg(c), Val::Agg(a), Val::Agg(b)) => Val::Agg(
                        c.iter()
                            .zip(a.iter().zip(b))
                            .map(|(c, (a, b))| if c.i() & 1 != 0 { a.clone() } else { b.clone() })
                            .collect(),
                    ),
                    _ => {
                        if c.i() & 1 != 0 {
                            a
                        } else {
                            b
                        }
                    }
                }
            }
            Inst::ExtractElement { vector, index } => {
                let v = g(*vector)?;
                let i = g(*index)?.i() as usize;
                v.parts().get(i).cloned().unwrap_or(Val::I(0))
            }
            Inst::InsertElement {
                vector,
                element,
                index,
            } => {
                let mut v = g(*vector)?.parts().to_vec();
                let i = g(*index)?.i() as usize;
                if i < v.len() {
                    v[i] = g(*element)?;
                }
                Val::Agg(v)
            }
            Inst::Shuffle { a, b, mask } => {
                let a = g(*a)?.parts().to_vec();
                let b = g(*b)?.parts().to_vec();
                let n = match types[t] {
                    Type::Vector(n, _) => n as usize,
                    _ => 1,
                };
                let m: Vec<Option<u64>> = match self.m.values.get(*mask).or(body.values.get(*mask))
                {
                    Some(Value::Const(_, Const::Undef | Const::Poison)) => vec![None; n],
                    _ => g(*mask)?.parts().iter().map(|x| Some(x.i())).collect(),
                };
                let m = if m.len() < n { vec![Some(0); n] } else { m };
                Val::Agg(
                    m.iter()
                        .map(|k| {
                            let k = k.unwrap_or(0) as usize;
                            if k < a.len() {
                                a[k].clone()
                            } else {
                                b.get(k - a.len()).cloned().unwrap_or(Val::I(0))
                            }
                        })
                        .collect(),
                )
            }
            Inst::ExtractValue { aggregate, indices } => {
                let mut v = g(*aggregate)?;
                for &i in indices {
                    v = v.parts()[i as usize].clone();
                }
                v
            }
            Inst::InsertValue {
                aggregate,
                value,
                indices,
            } => {
                let mut agg = g(*aggregate)?;
                insert(&mut agg, indices, g(*value)?);
                agg
            }
            Inst::Gep {
                source,
                pointer,
                indices,
            } => {
                let p = g(*pointer)?;
                let Val::Ptr(region, mut off) = p else {
                    return Ok(Some(p));
                };
                let mut ty = *source;
                for (k, &idx) in indices.iter().enumerate() {
                    let i = sext(int_bits(types, body.types[idx]), g(idx)?.i());
                    if k == 0 {
                        off = off.wrapping_add((i * alloc_size(types, ty) as i64) as u64);
                        continue;
                    }
                    match &types[ty] {
                        Type::Struct { fields, .. } => {
                            off += field_offset(types, ty, i as usize);
                            ty = fields[i as usize];
                        }
                        Type::Array(_, e) => {
                            off = off.wrapping_add((i * alloc_size(types, *e) as i64) as u64);
                            ty = *e;
                        }
                        Type::Vector(_, e) => {
                            off = off.wrapping_add((i * layout(types, *e).0 as i64) as u64);
                            ty = *e;
                        }
                        _ => return fail("GEP into a scalar"),
                    }
                }
                Val::Ptr(region, off)
            }
            Inst::Load { pointer } => {
                if let Some(g) = self.function_constant(*pointer, body) {
                    return Ok(Some(self.fc_value(g, t)));
                }
                let Val::Ptr(region, off) = g(*pointer)? else {
                    return fail("load through a non-pointer");
                };
                let size = alloc_size(types, t) as usize;
                let mem = &self.memory[region];
                let mut bytes = vec![0u8; size];
                let start = off as usize;
                if start < mem.len() {
                    let n = size.min(mem.len() - start);
                    bytes[..n].copy_from_slice(&mem[start..start + n]);
                }
                from_bytes(types, t, &bytes)
            }
            Inst::Store { pointer, value } => {
                if self.function_constant(*pointer, body).is_some() {
                    return Ok(None);
                }
                let Val::Ptr(region, off) = g(*pointer)? else {
                    return fail("store through a non-pointer");
                };
                let mut bytes = Vec::new();
                to_bytes(types, body.types[*value], &g(*value)?, &mut bytes);
                let mem = &mut self.memory[region];
                let start = off as usize;
                if start + bytes.len() > mem.len() {
                    mem.resize(start + bytes.len(), 0);
                }
                mem[start..start + bytes.len()].copy_from_slice(&bytes);
                return Ok(None);
            }
            Inst::Alloca { allocated } => {
                let region = self.memory.len();
                self.memory
                    .push(vec![0u8; alloc_size(types, *allocated).max(4) as usize]);
                Val::Ptr(region, 0)
            }
            Inst::Call { callee, args } => {
                let Some(Value::Function(f)) = body.values.get(*callee) else {
                    return fail("indirect call");
                };
                let name = &self.m.functions[*f].name;
                let mut a = Vec::new();
                for &x in args {
                    a.push(g(x)?);
                }
                if let Some(n) = name.strip_prefix("air.") {
                    return self.intrinsic(n, args, &a, t, body);
                }
                if let Some(n) = name.strip_prefix("llvm.") {
                    if n.starts_with("lifetime.") {
                        return Ok(None);
                    }
                    return self.intrinsic(n, args, &a, t, body);
                }
                let f = *f;
                let r = self.call(f, a)?;
                if matches!(types[t], Type::Void) {
                    return Ok(None);
                }
                r
            }
            Inst::Freeze(v) => g(*v)?,
            other => return fail(format!("instruction {other:?}")),
        }))
    }

    /// The function constant a pointer points at, if it does.
    fn function_constant(&self, v: ValueId, body: &crate::ir::Body) -> Option<usize> {
        match body.values.get(v)? {
            Value::Global(g) if self.fcs.contains_key(g) => Some(*g),
            Value::Const(_, Const::Cast(_, p)) => self.function_constant(*p, body),
            _ => None,
        }
    }

    fn fc_value(&self, g: usize, t: TypeId) -> Val {
        let v = self.constants.get(&self.fcs[&g]).copied();
        let n = match v {
            Some(ConstantValue::Bool(b)) => b as u8 as f64,
            Some(ConstantValue::Int(i)) => i as f64,
            Some(ConstantValue::Float(f)) => f,
            None => 0.0,
        };
        match self.m.types[t] {
            Type::Half | Type::Float | Type::Double => Val::F(n as f32),
            Type::Int(1) => Val::I((n != 0.0) as u64),
            _ => Val::I(n as i64 as u64),
        }
    }

    fn intrinsic(
        &mut self,
        name: &str,
        args: &[ValueId],
        a: &[Val],
        t: TypeId,
        body: &crate::ir::Body,
    ) -> R<Option<Val>> {
        let base = name.split('.').next().unwrap_or(name);
        let base = base.strip_prefix("fast_").unwrap_or(base);
        let types = &self.m.types;
        let un = |f: fn(f32) -> f32| map(&a[0], &mut |x| Ok(Val::F(f(x.f()))));
        let bi =
            |f: fn(f32, f32) -> f32| zip(&a[0], &a[1], &mut |x, y| Ok(Val::F(f(x.f(), y.f()))));
        let tri = |f: fn(f32, f32, f32) -> f32| {
            let n = a.iter().map(|v| v.parts().len()).max().unwrap_or(1);
            let pick = |v: &Val, i: usize| {
                v.parts()
                    .get(i)
                    .or(v.parts().first())
                    .map(|x| x.f())
                    .unwrap_or(0.0)
            };
            let out: Vec<Val> = (0..n)
                .map(|i| Val::F(f(pick(&a[0], i), pick(&a[1], i), pick(&a[2], i))))
                .collect();
            Ok::<Val, Error>(if matches!(a[0], Val::Agg(_)) || n > 1 {
                Val::Agg(out)
            } else {
                out[0].clone()
            })
        };
        let r = match base {
            "fabs" | "abs" => un(f32::abs)?,
            "sqrt" => un(f32::sqrt)?,
            "rsqrt" => un(|x| 1.0 / x.sqrt())?,
            "floor" => un(f32::floor)?,
            "ceil" => un(f32::ceil)?,
            "trunc" => un(f32::trunc)?,
            "rint" | "round" => un(f32::round_ties_even)?,
            "fract" => un(|x| x - x.floor())?,
            "sin" => un(f32::sin)?,
            "cos" => un(f32::cos)?,
            "tan" => un(f32::tan)?,
            "asin" => un(f32::asin)?,
            "acos" => un(f32::acos)?,
            "atan" => un(f32::atan)?,
            "sinh" => un(f32::sinh)?,
            "cosh" => un(f32::cosh)?,
            "tanh" => un(f32::tanh)?,
            "exp" => un(f32::exp)?,
            "exp2" => un(f32::exp2)?,
            "log" => un(f32::ln)?,
            "log2" => un(f32::log2)?,
            "sign" => un(|x| {
                if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    0.0
                }
            })?,
            "saturate" => un(|x| x.clamp(0.0, 1.0))?,
            "fmax" | "maxnum" => bi(f32::max)?,
            "fmin" | "minnum" => bi(f32::min)?,
            "pow" | "powr" => bi(f32::powf)?,
            "atan2" => bi(f32::atan2)?,
            "fmod" => bi(|x, y| x % y)?,
            "step" => bi(|e, x| if x < e { 0.0 } else { 1.0 })?,
            "copysign" => bi(f32::copysign)?,
            "mix" => tri(|x, y, t| x * (1.0 - t) + y * t)?,
            "clamp" => tri(|x, lo, hi| x.max(lo).min(hi))?,
            "fma" | "fmuladd" | "fmad" => tri(|x, y, z| x * y + z)?,
            "smoothstep" => tri(|e0, e1, x| {
                let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            })?,
            "dot" => Val::F(
                a[0].parts()
                    .iter()
                    .zip(a[1].parts())
                    .map(|(x, y)| x.f() * y.f())
                    .sum(),
            ),
            "length" => Val::F(
                a[0].parts()
                    .iter()
                    .map(|x| x.f() * x.f())
                    .sum::<f32>()
                    .sqrt(),
            ),
            "distance" => Val::F(
                a[0].parts()
                    .iter()
                    .zip(a[1].parts())
                    .map(|(x, y)| (x.f() - y.f()).powi(2))
                    .sum::<f32>()
                    .sqrt(),
            ),
            "normalize" => {
                let l = a[0]
                    .parts()
                    .iter()
                    .map(|x| x.f() * x.f())
                    .sum::<f32>()
                    .sqrt();
                map(&a[0], &mut |x| Ok(Val::F(x.f() / l)))?
            }
            "max" | "min" => {
                let signed = name.contains(".s.");
                let bits = int_bits(types, t);
                let is_max = base == "max";
                zip(&a[0], &a[1], &mut |x, y| {
                    let gt = if signed {
                        sext(bits, x.i()) > sext(bits, y.i())
                    } else {
                        x.i() > y.i()
                    };
                    Ok(if gt == is_max { x.clone() } else { y.clone() })
                })?
            }
            "dfdx" | "dfdy" | "fwidth" => self.derivative(base, &a[0])?,
            "any" => Val::I(a[0].parts().iter().any(|x| x.i() & 1 != 0) as u64),
            "all" => Val::I(a[0].parts().iter().all(|x| x.i() & 1 != 0) as u64),
            "convert" => {
                let parts: Vec<&str> = name.split('.').collect();
                let to_kind = parts.get(1).copied().unwrap_or("f");
                let from_kind = parts.get(3).copied().unwrap_or("f");
                let fb = int_bits(types, body.types[args[0]]);
                let tb = int_bits(types, t);
                map(&a[0], &mut |x| {
                    Ok(match (to_kind, from_kind) {
                        ("f", "f") => Val::F(x.f()),
                        ("f", "u") => Val::F(x.i() as f32),
                        ("f", "s") => Val::F(sext(fb, x.i()) as f32),
                        ("u", "f") => Val::I(mask(tb, x.f().max(0.0) as u64)),
                        ("s", "f") => Val::I(mask(tb, x.f() as i64 as u64)),
                        (_, "s") => Val::I(mask(tb, sext(fb, x.i()) as u64)),
                        _ => Val::I(mask(tb, x.i())),
                    })
                })?
            }
            "discard_fragment" => {
                self.discarded = true;
                return Ok(None);
            }
            "is_function_constant_defined" => {
                let g = self
                    .function_constant(args[0], body)
                    .ok_or(Error("query on a non-constant".into()))?;
                Val::I(self.constants.contains_key(&self.fcs[&g]) as u64)
            }
            "sample_texture_2d" => {
                let (Val::Texture(tex), Val::Sampler(smp)) = (&a[0], &a[1]) else {
                    return fail("sample without a texture and sampler");
                };
                let c = a[2].parts();
                let explicit = a[5].i() & 1 != 0;
                let lod = a[6].f();
                let level = if explicit {
                    Level::Exact(lod)
                } else if lod == 0.0 {
                    Level::Auto
                } else {
                    Level::Bias(lod)
                };
                let s = self
                    .textures
                    .sample(*tex, *smp, [c[0].f(), c[1].f()], level);
                Val::Agg(s.iter().map(|&x| Val::F(x)).collect())
            }
            other => return fail(format!("intrinsic {other} ({name})")),
        };
        Ok(Some(r))
    }
}

impl Machine<'_> {
    fn derivative(&mut self, kind: &str, v: &Val) -> R<Val> {
        match &mut self.derivatives {
            Derivatives::Zero => map(v, &mut |_| Ok(Val::F(0.0))),
            Derivatives::Record(list) => {
                list.push(v.clone());
                map(v, &mut |_| Ok(Val::F(0.0)))
            }
            Derivatives::Use {
                dx,
                dy,
                sx,
                sy,
                next,
            } => {
                let k = *next;
                *next += 1;
                let (sx, sy) = (*sx, *sy);
                let ex = dx.get(k).cloned().unwrap_or_else(|| v.clone());
                let ey = dy.get(k).cloned().unwrap_or_else(|| v.clone());
                let ddx = zip(&ex, v, &mut |n, o| Ok(Val::F((n.f() - o.f()) * sx)))?;
                let ddy = zip(&ey, v, &mut |n, o| Ok(Val::F((n.f() - o.f()) * sy)))?;
                match kind {
                    "dfdx" => Ok(ddx),
                    "dfdy" => Ok(ddy),
                    _ => zip(&ddx, &ddy, &mut |a, b| {
                        Ok(Val::F(a.f().abs() + b.f().abs()))
                    }),
                }
            }
        }
    }
}

fn insert(agg: &mut Val, path: &[u32], v: Val) {
    match path.split_first() {
        None => *agg = v,
        Some((&i, rest)) => {
            if !matches!(agg, Val::Agg(_)) {
                *agg = Val::Agg(Vec::new());
            }
            if let Val::Agg(items) = agg {
                if items.len() <= i as usize {
                    items.resize(i as usize + 1, Val::I(0));
                }
                insert(&mut items[i as usize], rest, v);
            }
        }
    }
}

fn map(v: &Val, f: &mut dyn FnMut(&Val) -> R<Val>) -> R<Val> {
    match v {
        Val::Agg(items) => Ok(Val::Agg(items.iter().map(&mut *f).collect::<R<_>>()?)),
        x => f(x),
    }
}

fn zip(a: &Val, b: &Val, f: &mut dyn FnMut(&Val, &Val) -> R<Val>) -> R<Val> {
    match (a, b) {
        (Val::Agg(x), Val::Agg(y)) => Ok(Val::Agg(
            x.iter().zip(y).map(|(x, y)| f(x, y)).collect::<R<_>>()?,
        )),
        (Val::Agg(x), y) => Ok(Val::Agg(x.iter().map(|x| f(x, y)).collect::<R<_>>()?)),
        (x, Val::Agg(y)) => Ok(Val::Agg(y.iter().map(|y| f(x, y)).collect::<R<_>>()?)),
        (x, y) => f(x, y),
    }
}

fn bin(op: BinOp, bits: u32, x: &Val, y: &Val) -> R<Val> {
    let (a, b) = (x.i(), y.i());
    let (sa, sb) = (sext(bits, a), sext(bits, b));
    Ok(match op {
        BinOp::FAdd => Val::F(x.f() + y.f()),
        BinOp::FSub => Val::F(x.f() - y.f()),
        BinOp::FMul => Val::F(x.f() * y.f()),
        BinOp::FDiv => Val::F(x.f() / y.f()),
        BinOp::FRem => Val::F(x.f() % y.f()),
        BinOp::Add => Val::I(mask(bits, a.wrapping_add(b))),
        BinOp::Sub => Val::I(mask(bits, a.wrapping_sub(b))),
        BinOp::Mul => Val::I(mask(bits, a.wrapping_mul(b))),
        BinOp::UDiv => Val::I(a.checked_div(b).unwrap_or(0)),
        BinOp::URem => Val::I(a.checked_rem(b).unwrap_or(0)),
        BinOp::SDiv => Val::I(mask(
            bits,
            if sb == 0 {
                0
            } else {
                sa.wrapping_div(sb) as u64
            },
        )),
        BinOp::SRem => Val::I(mask(
            bits,
            if sb == 0 {
                0
            } else {
                sa.wrapping_rem(sb) as u64
            },
        )),
        BinOp::Shl => Val::I(mask(bits, a.wrapping_shl(b as u32))),
        BinOp::LShr => Val::I(a.wrapping_shr(b as u32)),
        BinOp::AShr => Val::I(mask(bits, sa.wrapping_shr(b as u32) as u64)),
        BinOp::And => Val::I(a & b),
        BinOp::Or => Val::I(a | b),
        BinOp::Xor => Val::I(a ^ b),
    })
}

fn cast(op: CastOp, fb: u32, tb: u32, x: &Val) -> R<Val> {
    Ok(match op {
        CastOp::Trunc => Val::I(mask(tb, x.i())),
        CastOp::ZExt => Val::I(x.i()),
        CastOp::SExt => Val::I(mask(tb, sext(fb, x.i()) as u64)),
        CastOp::FpToUi => Val::I(mask(tb, x.f().max(0.0) as u64)),
        CastOp::FpToSi => Val::I(mask(tb, x.f() as i64 as u64)),
        CastOp::UiToFp => Val::F(x.i() as f32),
        CastOp::SiToFp => Val::F(sext(fb, x.i()) as f32),
        CastOp::FpTrunc | CastOp::FpExt => Val::F(x.f()),
        other => return fail(format!("cast {other:?}")),
    })
}

fn cmp(pred: u32, bits: u32, x: &Val, y: &Val) -> bool {
    let (a, b) = (x.f(), y.f());
    let (ua, ub) = (x.i(), y.i());
    let (sa, sb) = (sext(bits, ua), sext(bits, ub));
    match pred {
        0 => false,
        15 => true,
        1 | 9 => a == b,
        2 | 10 => a > b,
        3 | 11 => a >= b,
        4 | 12 => a < b,
        5 | 13 => a <= b,
        6 | 14 => a != b,
        7 => !a.is_nan() && !b.is_nan(),
        8 => a.is_nan() || b.is_nan(),
        32 => ua == ub,
        33 => ua != ub,
        34 => ua > ub,
        35 => ua >= ub,
        36 => ua < ub,
        37 => ua <= ub,
        38 => sa > sb,
        39 => sa >= sb,
        40 => sa < sb,
        41 => sa <= sb,
        _ => false,
    }
}

fn elem(types: &[Type], t: TypeId) -> TypeId {
    match &types[t] {
        Type::Vector(_, e) | Type::Array(_, e) => *e,
        _ => t,
    }
}

fn int_bits(types: &[Type], t: TypeId) -> u32 {
    match types[elem(types, t)] {
        Type::Int(n) => n,
        _ => 32,
    }
}

fn zero(types: &[Type], t: TypeId) -> Val {
    match &types[t] {
        Type::Half | Type::Float | Type::Double => Val::F(0.0),
        Type::Vector(n, e) => Val::Agg(vec![zero(types, *e); *n as usize]),
        Type::Array(n, e) => Val::Agg(vec![zero(types, *e); *n as usize]),
        Type::Struct { fields, .. } => Val::Agg(fields.iter().map(|&f| zero(types, f)).collect()),
        _ => Val::I(0),
    }
}

pub(crate) fn layout(types: &[Type], t: TypeId) -> (u64, u64) {
    crate::lower::layout_of(types, t)
}

fn alloc_size(types: &[Type], t: TypeId) -> u64 {
    let (s, a) = layout(types, t);
    s.div_ceil(a) * a
}

fn field_offset(types: &[Type], t: TypeId, i: usize) -> u64 {
    crate::lower::field_offset_of(types, t, i)
}

fn to_bytes(types: &[Type], t: TypeId, v: &Val, out: &mut Vec<u8>) {
    let start = out.len();
    let size = alloc_size(types, t) as usize;
    match &types[t] {
        Type::Float => out.extend(v.f().to_le_bytes()),
        Type::Double => out.extend((v.f() as f64).to_le_bytes()),
        Type::Half => out.extend(f32_to_f16(v.f()).to_le_bytes()),
        Type::Int(_) => out.extend(&v.i().to_le_bytes()[..size.min(8)]),
        Type::Vector(_, e) | Type::Array(_, e) => {
            let es = if matches!(types[t], Type::Vector(..)) {
                layout(types, *e).0 as usize
            } else {
                alloc_size(types, *e) as usize
            };
            for (i, x) in v.parts().iter().enumerate() {
                out.resize(start + i * es, 0);
                to_bytes(types, *e, x, out);
            }
        }
        Type::Struct { fields, .. } => {
            for (i, (&f, x)) in fields.iter().zip(v.parts()).enumerate() {
                out.resize(start + field_offset(types, t, i) as usize, 0);
                to_bytes(types, f, x, out);
            }
        }
        _ => {}
    }
    out.resize(start + size, 0);
}

fn from_bytes(types: &[Type], t: TypeId, b: &[u8]) -> Val {
    let word = |n: usize| {
        let mut x = [0u8; 8];
        let k = n.min(b.len());
        x[..k].copy_from_slice(&b[..k]);
        u64::from_le_bytes(x)
    };
    match &types[t] {
        Type::Float => Val::F(f32::from_bits(word(4) as u32)),
        Type::Double => Val::F(f64::from_bits(word(8)) as f32),
        Type::Half => Val::F(f16_to_f32(word(2) as u16)),
        Type::Int(n) => Val::I(mask(*n, word(8))),
        Type::Vector(n, e) => {
            let es = layout(types, *e).0 as usize;
            Val::Agg(
                (0..*n as usize)
                    .map(|i| from_bytes(types, *e, b.get(i * es..).unwrap_or(&[])))
                    .collect(),
            )
        }
        Type::Array(n, e) => {
            let es = alloc_size(types, *e) as usize;
            Val::Agg(
                (0..*n as usize)
                    .map(|i| from_bytes(types, *e, b.get(i * es..).unwrap_or(&[])))
                    .collect(),
            )
        }
        Type::Struct { fields, .. } => Val::Agg(
            fields
                .iter()
                .enumerate()
                .map(|(i, &f)| {
                    let o = field_offset(types, t, i) as usize;
                    from_bytes(types, f, b.get(o..).unwrap_or(&[]))
                })
                .collect(),
        ),
        _ => Val::I(0),
    }
}

fn const_bytes(m: &Module, values: &[Value], v: ValueId, out: &mut Vec<u8>) -> R<()> {
    let types = &m.types;
    let Some(Value::Const(t, c)) = values.get(v) else {
        return fail("non-constant");
    };
    let start = out.len();
    let size = alloc_size(types, *t) as usize;
    match c {
        Const::Int(i) => out.extend(&i.to_le_bytes()[..size.min(16)]),
        Const::Float(bits) => out.extend(&bits.to_le_bytes()[..size.min(8)]),
        Const::Data(items) => {
            let es = alloc_size(types, elem(types, *t)) as usize;
            for x in items {
                out.extend(&x.to_le_bytes()[..es.min(8)]);
            }
        }
        Const::Aggregate(items) => {
            let is_struct = matches!(types[*t], Type::Struct { .. });
            let es = alloc_size(types, elem(types, *t)) as usize;
            for (i, &x) in items.iter().enumerate() {
                let off = if is_struct {
                    field_offset(types, *t, i) as usize
                } else {
                    i * es
                };
                out.resize(start + off, 0);
                const_bytes(m, values, x, out)?;
            }
        }
        _ => {}
    }
    out.resize(start + size, 0);
    Ok(())
}
