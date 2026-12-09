//! Reads an LLVM bitcode module (the form AIR takes) into [`ir::Module`].
//!
//! The record layouts follow LLVM's open-source bitcode reader and writer
//! (Apache-2.0 with LLVM exceptions) and its documentation of the format,
//! <https://llvm.org/docs/BitCodeFormat.html>. Only what shaders use is
//! read: no debug info, exception handling or atomics.

use llvm_bitcode::bitcode::{BitcodeElement, Payload, Record};
use llvm_bitcode::Bitcode;

use crate::ir::*;

const MODULE_BLOCK: u32 = 8;
const CONSTANTS_BLOCK: u32 = 11;
const FUNCTION_BLOCK: u32 = 12;
const METADATA_BLOCK: u32 = 15;
const TYPE_BLOCK: u32 = 17;
const STRTAB_BLOCK: u32 = 23;
const VALUE_SYMTAB_BLOCK: u32 = 14;

#[derive(Debug)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

fn err<T>(msg: impl Into<String>) -> Result<T, Error> {
    Err(Error(msg.into()))
}

/// A record's operands: its fields followed by an array payload's
/// elements, or a char6 string's characters.
fn ops(r: &Record) -> (Vec<u64>, Option<Vec<u8>>) {
    let mut ops = r.fields().to_vec();
    let mut blob = None;
    let mut r = r.clone();
    match r.take_payload() {
        Some(Payload::Array(a)) => ops.extend(a),
        Some(Payload::Char6String(s)) => ops.extend(s.bytes().map(u64::from)),
        Some(Payload::Blob(b)) => blob = Some(b),
        None => {}
    }
    (ops, blob)
}

fn text(ops: &[u64]) -> String {
    ops.iter().map(|&c| c as u8 as char).collect()
}

fn sign_rotated(v: u64) -> i64 {
    if v & 1 == 0 {
        (v >> 1) as i64
    } else if v != 1 {
        -((v >> 1) as i64)
    } else {
        i64::MIN
    }
}

/// Reads a module from a bitcode file, with or without the wrapper header
/// metallibs put around each one.
pub fn read(bytes: &[u8]) -> Result<Module, Error> {
    let bc = Bitcode::new(bytes).map_err(|e| Error(format!("bitcode: {e:?}")))?;
    let mut strtab = Vec::new();
    for e in &bc.elements {
        if let BitcodeElement::Block(b) = e {
            if b.id == STRTAB_BLOCK {
                for e in &b.elements {
                    if let BitcodeElement::Record(r) = e {
                        if let (_, Some(blob)) = ops(r) {
                            strtab = blob;
                        }
                    }
                }
            }
        }
    }
    let module = bc
        .elements
        .iter()
        .find_map(|e| match e {
            BitcodeElement::Block(b) if b.id == MODULE_BLOCK => Some(b),
            _ => None,
        })
        .ok_or(Error("no module block".into()))?;
    let mut reader = Reader {
        m: Module::default(),
        strtab,
        bodies: Vec::new(),
        version: 0,
    };
    reader.module(&module.elements)?;
    Ok(reader.m)
}

struct Reader {
    m: Module,
    strtab: Vec<u8>,
    /// Functions with bodies, in the order their bodies appear.
    bodies: Vec<usize>,
    version: u64,
}

impl Reader {
    /// A global value record's name and its other operands: version 2
    /// records start with the name's place in the string table.
    fn named(&self, o: &[u64]) -> (String, Vec<u64>) {
        if self.version >= 2 {
            (self.name(o[0], o[1]), o[2..].to_vec())
        } else {
            (String::new(), o.to_vec())
        }
    }

    fn name(&self, offset: u64, size: u64) -> String {
        let (o, s) = (offset as usize, size as usize);
        self.strtab
            .get(o..o + s)
            .map(|b| String::from_utf8_lossy(b).into_owned())
            .unwrap_or_default()
    }

    fn module(&mut self, elements: &[BitcodeElement]) -> Result<(), Error> {
        let mut next_body = 0;
        for e in elements {
            match e {
                BitcodeElement::Block(b) => match b.id {
                    TYPE_BLOCK => self.types(&b.elements)?,
                    CONSTANTS_BLOCK => {
                        let mut values = std::mem::take(&mut self.m.values);
                        let mut types = std::mem::take(&mut self.m.value_types);
                        constants(&self.m.types, &b.elements, &mut values, &mut types)?;
                        self.m.values = values;
                        self.m.value_types = types;
                    }
                    METADATA_BLOCK => self.metadata(&b.elements)?,
                    VALUE_SYMTAB_BLOCK => {
                        for e in &b.elements {
                            let BitcodeElement::Record(r) = e else {
                                continue;
                            };
                            let (o, _) = ops(r);
                            // ENTRY: [value id, name], FNENTRY: [value id,
                            // offset, name]
                            let (id, name) = match r.id {
                                1 => (o[0] as usize, text(&o[1..])),
                                3 => (o[0] as usize, text(&o[2..])),
                                _ => continue,
                            };
                            // With a string table (bitcode version 2), a
                            // function entry holds only its offset.
                            if name.is_empty() {
                                continue;
                            }
                            match self.m.values.get(id) {
                                Some(Value::Function(f)) => self.m.functions[*f].name = name,
                                Some(Value::Global(g)) => self.m.globals[*g].name = name,
                                _ => {}
                            }
                        }
                    }
                    FUNCTION_BLOCK => {
                        let Some(&f) = self.bodies.get(next_body) else {
                            return err("more function bodies than functions");
                        };
                        next_body += 1;
                        let body = self.function(f, &b.elements)?;
                        self.m.functions[f].body = Some(body);
                    }
                    _ => {}
                },
                BitcodeElement::Record(r) => {
                    let (o, _) = ops(r);
                    match r.id {
                        // VERSION
                        1 => {
                            self.version = o.first().copied().unwrap_or(0);
                            if self.version == 0 {
                                return err("bitcode with absolute value ids");
                            }
                        }
                        // GLOBALVAR: [strtab off, size, type, isconst|explicit<<1,
                        // initid, linkage, align, section, ...]
                        7 => {
                            let (name, o) = self.named(&o);
                            let explicit = o[1] & 2 != 0;
                            let ty = o[0] as usize;
                            let address_space = if explicit {
                                (o[1] >> 2) as u32
                            } else {
                                match self.m.types.get(ty) {
                                    Some(Type::Ptr(a)) => *a,
                                    _ => 0,
                                }
                            };
                            let init = (o[2] != 0).then(|| o[2] as usize - 1);
                            let g = self.m.globals.len();
                            self.m.globals.push(Global {
                                name,
                                value_type: ty,
                                address_space,
                                constant: o[1] & 1 != 0,
                                init,
                            });
                            let ptr = self.ptr_type(address_space);
                            self.m.values.push(Value::Global(g));
                            self.m.value_types.push(ptr);
                        }
                        // FUNCTION: [strtab off, size, type, cc, isproto, ...]
                        8 => {
                            let (name, o) = self.named(&o);
                            let f = self.m.functions.len();
                            let declaration = o[2] != 0;
                            self.m.functions.push(Function {
                                name,
                                ty: o[0] as usize,
                                declaration,
                                body: None,
                            });
                            if !declaration {
                                self.bodies.push(f);
                            }
                            let addr = o.get(14).copied().unwrap_or(0) as u32;
                            let ptr = self.ptr_type(addr);
                            self.m.values.push(Value::Function(f));
                            self.m.value_types.push(ptr);
                        }
                        // SOURCE_FILENAME
                        16 => self.m.source_filename = text(&o),
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }

    fn ptr_type(&mut self, space: u32) -> TypeId {
        if let Some(i) = self.m.types.iter().position(|t| *t == Type::Ptr(space)) {
            return i;
        }
        self.m.types.push(Type::Ptr(space));
        self.m.types.len() - 1
    }

    fn types(&mut self, elements: &[BitcodeElement]) -> Result<(), Error> {
        let mut name = None;
        for e in elements {
            let BitcodeElement::Record(r) = e else {
                continue;
            };
            let (o, _) = ops(r);
            let t = match r.id {
                1 => continue,
                2 => Type::Void,
                3 => Type::Float,
                4 => Type::Double,
                5 => Type::Label,
                7 => Type::Int(o[0] as u32),
                8 => Type::Ptr(o.get(1).copied().unwrap_or(0) as u32),
                10 => Type::Half,
                11 => Type::Array(o[0], o[1] as usize),
                12 => Type::Vector(o[0] as u32, o[1] as usize),
                16 => Type::Metadata,
                18 => Type::Struct {
                    name: None,
                    packed: o[0] != 0,
                    fields: o[1..].iter().map(|&t| t as usize).collect(),
                },
                19 => {
                    name = Some(text(&o));
                    continue;
                }
                20 => Type::Struct {
                    name: name.take(),
                    packed: o[0] != 0,
                    fields: o[1..].iter().map(|&t| t as usize).collect(),
                },
                6 => Type::Struct {
                    name: name.take(),
                    packed: false,
                    fields: Vec::new(),
                },
                21 => Type::Function {
                    vararg: o[0] != 0,
                    ret: o[1] as usize,
                    params: o[2..].iter().map(|&t| t as usize).collect(),
                },
                25 => Type::Ptr(o.first().copied().unwrap_or(0) as u32),
                _ => Type::Other,
            };
            self.m.types.push(t);
        }
        Ok(())
    }

    fn metadata(&mut self, elements: &[BitcodeElement]) -> Result<(), Error> {
        let mut name = None;
        for e in elements {
            let BitcodeElement::Record(r) = e else {
                continue;
            };
            let (o, blob) = ops(r);
            match r.id {
                // STRINGS: [count, offset to chars] + blob of vbr6 lengths
                // then the characters
                35 => {
                    let blob = blob.unwrap_or_default();
                    let (count, offset) = (o[0] as usize, o[1] as usize);
                    let lengths = vbr6_list(&blob[..offset.min(blob.len())], count);
                    let mut at = offset;
                    for len in lengths {
                        let s = blob.get(at..at + len).unwrap_or_default();
                        self.m
                            .metadata
                            .push(Md::String(String::from_utf8_lossy(s).into_owned()));
                        at += len;
                    }
                }
                1 => self.m.metadata.push(Md::String(text(&o))),
                2 => self
                    .m
                    .metadata
                    .push(Md::Value(o[0] as usize, o[1] as usize)),
                3 | 5 => self.m.metadata.push(Md::Node(
                    o.iter()
                        .map(|&v| (v != 0).then(|| v as usize - 1))
                        .collect(),
                )),
                4 => name = Some(text(&o)),
                10 => {
                    if let Some(n) = name.take() {
                        self.m
                            .named_metadata
                            .insert(n, o.iter().map(|&v| v as usize).collect());
                    }
                }
                6 | 11 | 36 | 38 | 39 => {}
                _ => self.m.metadata.push(Md::Other),
            }
        }
        Ok(())
    }

    fn function(&self, f: usize, elements: &[BitcodeElement]) -> Result<Body, Error> {
        let types = &self.m.types;
        let Some(Type::Function { params, .. }) = types.get(self.m.functions[f].ty) else {
            return err("function without a function type");
        };
        let mut values = self.m.values.clone();
        let mut vtypes = self.m.value_types.clone();
        for (i, &p) in params.iter().enumerate() {
            values.push(Value::Arg(i));
            vtypes.push(p);
        }
        let mut insts: Vec<Instruction> = Vec::new();
        let mut blocks: Vec<Block> = Vec::new();
        let mut current = 0usize;
        for e in elements {
            match e {
                BitcodeElement::Block(b) if b.id == CONSTANTS_BLOCK => {
                    constants(types, &b.elements, &mut values, &mut vtypes)?;
                }
                BitcodeElement::Block(_) => {}
                BitcodeElement::Record(r) => {
                    let (o, _) = ops(r);
                    if r.id == 1 {
                        blocks = vec![Block::default(); o[0] as usize];
                        continue;
                    }
                    // Debug locations.
                    if r.id == 33 || r.id == 35 {
                        continue;
                    }
                    let next = values.len();
                    let mut c = Cursor { o: &o, at: 0, next };
                    let (inst, ty) = decode(r.id, &mut c, types, &vtypes, &insts)?;
                    let has_result = !matches!(types.get(ty), Some(Type::Void) | None)
                        && !inst.is_terminator()
                        && !matches!(inst, Inst::Store { .. });
                    let result = has_result.then_some(next);
                    let index = insts.len();
                    if has_result {
                        values.push(Value::Inst(index));
                        vtypes.push(ty);
                    }
                    let terminator = inst.is_terminator();
                    insts.push(Instruction { inst, ty, result });
                    let Some(block) = blocks.get_mut(current) else {
                        return err("instruction outside any block");
                    };
                    block.insts.push(index);
                    if terminator {
                        current += 1;
                    }
                }
            }
        }
        Ok(Body {
            values,
            types: vtypes,
            insts,
            blocks,
        })
    }
}

fn vbr6_list(bytes: &[u8], count: usize) -> Vec<usize> {
    let mut out = Vec::with_capacity(count);
    let mut bit = 0usize;
    let read = |bit: &mut usize| -> u64 {
        let mut v = 0u64;
        for i in 0..6 {
            let byte = bytes.get(*bit / 8).copied().unwrap_or(0);
            v |= (((byte >> (*bit % 8)) & 1) as u64) << i;
            *bit += 1;
        }
        v
    };
    while out.len() < count {
        let mut value = 0u64;
        let mut shift = 0;
        loop {
            let chunk = read(&mut bit);
            value |= (chunk & 0x1f) << shift;
            shift += 5;
            if chunk & 0x20 == 0 {
                break;
            }
        }
        out.push(value as usize);
    }
    out
}

fn constants(
    types: &[Type],
    elements: &[BitcodeElement],
    values: &mut Vec<Value>,
    vtypes: &mut Vec<TypeId>,
) -> Result<(), Error> {
    let mut ty = 0usize;
    for e in elements {
        let BitcodeElement::Record(r) = e else {
            continue;
        };
        let (o, _) = ops(r);
        let c = match r.id {
            1 => {
                ty = o[0] as usize;
                continue;
            }
            2 => Const::Null,
            3 => Const::Undef,
            26 => Const::Poison,
            4 => Const::Int(sign_rotated(o[0]) as i128),
            5 => {
                let lo = sign_rotated(o[0]) as i128;
                Const::Int(lo)
            }
            6 => Const::Float(o[0]),
            7 => Const::Aggregate(o.iter().map(|&v| v as usize).collect()),
            8 | 9 => Const::Data(o.clone()),
            22 => Const::Data(o.clone()),
            // CE_CAST: [opcode, opty, opval]
            11 => match cast_op(o[0]) {
                Some(op) => Const::Cast(op, o[2] as usize),
                None => Const::Unsupported(r.id),
            },
            // CE_GEP variants. Old GEP (12) and inbounds GEP (20):
            // [pointee type when the count is odd, (ty, val)*]; GEP (32)
            // and old in-range GEP (24): [pointee type, flags, (ty, val)*].
            12 | 20 | 24 | 32 => {
                let (source, rest) = match r.id {
                    12 | 20 if o.len() % 2 == 1 => (o[0] as usize, &o[1..]),
                    12 | 20 => (ty, &o[..]),
                    _ => (o[0] as usize, &o[2..]),
                };
                let mut indices: Vec<ValueId> = rest
                    .chunks(2)
                    .filter_map(|p| p.get(1))
                    .map(|&v| v as usize)
                    .collect();
                // The first operand is the pointer.
                if indices.is_empty() {
                    Const::Unsupported(r.id)
                } else {
                    let pointer = indices.remove(0);
                    Const::Gep {
                        source,
                        pointer,
                        indices,
                    }
                }
            }
            other => Const::Unsupported(other),
        };
        let _ = types;
        values.push(Value::Const(ty, c));
        vtypes.push(ty);
    }
    Ok(())
}

fn cast_op(code: u64) -> Option<CastOp> {
    Some(match code {
        0 => CastOp::Trunc,
        1 => CastOp::ZExt,
        2 => CastOp::SExt,
        3 => CastOp::FpToUi,
        4 => CastOp::FpToSi,
        5 => CastOp::UiToFp,
        6 => CastOp::SiToFp,
        7 => CastOp::FpTrunc,
        8 => CastOp::FpExt,
        9 => CastOp::PtrToInt,
        10 => CastOp::IntToPtr,
        11 => CastOp::Bitcast,
        12 => CastOp::AddrSpaceCast,
        _ => return None,
    })
}

fn bin_op(code: u64, float: bool) -> Option<BinOp> {
    Some(match (code, float) {
        (0, false) => BinOp::Add,
        (0, true) => BinOp::FAdd,
        (1, false) => BinOp::Sub,
        (1, true) => BinOp::FSub,
        (2, false) => BinOp::Mul,
        (2, true) => BinOp::FMul,
        (3, _) => BinOp::UDiv,
        (4, false) => BinOp::SDiv,
        (4, true) => BinOp::FDiv,
        (5, _) => BinOp::URem,
        (6, false) => BinOp::SRem,
        (6, true) => BinOp::FRem,
        (7, _) => BinOp::Shl,
        (8, _) => BinOp::LShr,
        (9, _) => BinOp::AShr,
        (10, _) => BinOp::And,
        (11, _) => BinOp::Or,
        (12, _) => BinOp::Xor,
        _ => return None,
    })
}

struct Cursor<'a> {
    o: &'a [u64],
    at: usize,
    /// The id the next value will get.
    next: usize,
}

impl Cursor<'_> {
    fn raw(&mut self) -> Result<u64, Error> {
        let v = self
            .o
            .get(self.at)
            .copied()
            .ok_or(Error("short record".into()))?;
        self.at += 1;
        Ok(v)
    }

    fn more(&self) -> bool {
        self.at < self.o.len()
    }

    /// A relative value reference whose type is known.
    fn value(&mut self) -> Result<ValueId, Error> {
        let rel = self.raw()? as u32;
        Ok((self.next as u32).wrapping_sub(rel) as usize)
    }

    /// A relative value reference, followed by its type when it refers
    /// forward.
    fn value_type(&mut self) -> Result<(ValueId, Option<TypeId>), Error> {
        let v = self.value()?;
        if v >= self.next {
            let t = self.raw()? as usize;
            Ok((v, Some(t)))
        } else {
            Ok((v, None))
        }
    }
}

fn scalar_of(types: &[Type], t: TypeId) -> TypeId {
    match types.get(t) {
        Some(Type::Vector(_, e)) => *e,
        _ => t,
    }
}

fn decode(
    code: u64,
    c: &mut Cursor,
    types: &[Type],
    vtypes: &[TypeId],
    insts: &[Instruction],
) -> Result<(Inst, TypeId), Error> {
    let _ = insts;
    let ty_of = |v: ValueId, fwd: Option<TypeId>| -> TypeId {
        fwd.or_else(|| vtypes.get(v).copied()).unwrap_or(0)
    };
    let void = types.iter().position(|t| *t == Type::Void).unwrap_or(0);
    Ok(match code {
        // BINOP: [lhs+ty, rhs, opcode, flags?]
        2 => {
            let (lhs, f) = c.value_type()?;
            let ty = ty_of(lhs, f);
            let rhs = c.value()?;
            let float = matches!(
                types.get(scalar_of(types, ty)),
                Some(Type::Float | Type::Half | Type::Double)
            );
            let op = bin_op(c.raw()?, float).ok_or(Error("binop".into()))?;
            (Inst::Bin { op, lhs, rhs }, ty)
        }
        // CAST: [value+ty, destty, opcode, flags?]
        3 => {
            let (value, _) = c.value_type()?;
            let to = c.raw()? as usize;
            let op = cast_op(c.raw()?).ok_or(Error("cast".into()))?;
            (Inst::Cast { op, value, to }, to)
        }
        // EXTRACTELT: [vec+ty, idx+ty]
        6 => {
            let (vector, f) = c.value_type()?;
            let (index, _) = c.value_type()?;
            let ty = scalar_of(types, ty_of(vector, f));
            (Inst::ExtractElement { vector, index }, ty)
        }
        // INSERTELT: [vec+ty, elt, idx+ty]
        7 => {
            let (vector, f) = c.value_type()?;
            let element = c.value()?;
            let (index, _) = c.value_type()?;
            (
                Inst::InsertElement {
                    vector,
                    element,
                    index,
                },
                ty_of(vector, f),
            )
        }
        // SHUFFLEVEC: [a+ty, b, mask]
        8 => {
            let (a, f) = c.value_type()?;
            let b = c.value()?;
            let mask = c.value()?;
            let elem = scalar_of(types, ty_of(a, f));
            let n = match types.get(vtypes.get(mask).copied().unwrap_or(0)) {
                Some(Type::Vector(n, _)) => *n,
                _ => return err("shuffle mask without a vector type"),
            };
            let ty = types
                .iter()
                .position(|t| *t == Type::Vector(n, elem))
                .ok_or(Error(format!("no vector type of {n}")))?;
            (Inst::Shuffle { a, b, mask }, ty)
        }
        // CMP2: [lhs+ty, rhs, pred, flags?]
        9 | 28 => {
            let (lhs, f) = c.value_type()?;
            let rhs = c.value()?;
            let pred = Pred(c.raw()? as u32);
            let operand = ty_of(lhs, f);
            let i1 = types
                .iter()
                .position(|t| *t == Type::Int(1))
                .ok_or(Error("no i1".into()))?;
            let ty = match types.get(operand) {
                Some(Type::Vector(n, _)) => types
                    .iter()
                    .position(|t| *t == Type::Vector(*n, i1))
                    .ok_or(Error("no bool vector type".into()))?,
                _ => i1,
            };
            (Inst::Cmp { pred, lhs, rhs }, ty)
        }
        // RET: [] or [value+ty]
        10 => {
            if c.more() {
                let (v, _) = c.value_type()?;
                (Inst::Ret(Some(v)), void)
            } else {
                (Inst::Ret(None), void)
            }
        }
        // BR: [bb] or [then, else, cond]
        11 => {
            let then = c.raw()? as usize;
            if c.more() {
                let other = c.raw()? as usize;
                let cond = c.value()?;
                (Inst::CondBr { cond, then, other }, void)
            } else {
                (Inst::Br(then), void)
            }
        }
        // SWITCH: [opty, cond, default, (case value id, bb)*]
        12 => {
            let _ty = c.raw()?;
            let cond = c.value()?;
            let default = c.raw()? as usize;
            let mut cases = Vec::new();
            while c.more() {
                let v = c.raw()? as usize;
                let bb = c.raw()? as usize;
                cases.push((v as i128, bb));
            }
            // Case values are absolute value ids; resolve them later.
            (
                Inst::Switch {
                    cond,
                    default,
                    cases,
                },
                void,
            )
        }
        15 => (Inst::Unreachable, void),
        // PHI: [ty, (signed rel value, bb)*, flags?]
        16 => {
            let ty = c.raw()? as usize;
            let mut incoming = Vec::new();
            while c.at + 1 < c.o.len() {
                let rel = sign_rotated(c.raw()?);
                let v = (c.next as i64 - rel) as usize;
                let bb = c.raw()? as usize;
                incoming.push((v, bb));
            }
            (Inst::Phi { incoming }, ty)
        }
        // ALLOCA: [instty, opty, op, align]
        19 => {
            let allocated = c.raw()? as usize;
            let ptr = types.iter().position(|t| *t == Type::Ptr(0)).unwrap_or(0);
            (Inst::Alloca { allocated }, ptr)
        }
        // LOAD: [ptr+ty, ty, align, vol]
        20 => {
            let (pointer, _) = c.value_type()?;
            let ty = c.raw()? as usize;
            (Inst::Load { pointer }, ty)
        }
        // EXTRACTVAL: [agg+ty, idx...]
        26 => {
            let (aggregate, f) = c.value_type()?;
            let mut indices = Vec::new();
            while c.more() {
                indices.push(c.raw()? as u32);
            }
            let mut ty = ty_of(aggregate, f);
            for &i in &indices {
                ty = match types.get(ty) {
                    Some(Type::Struct { fields, .. }) => fields[i as usize],
                    Some(Type::Array(_, e)) | Some(Type::Vector(_, e)) => *e,
                    _ => return err("extractvalue into a scalar"),
                };
            }
            (Inst::ExtractValue { aggregate, indices }, ty)
        }
        // INSERTVAL: [agg+ty, val+ty, idx...]
        27 => {
            let (aggregate, f) = c.value_type()?;
            let (value, _) = c.value_type()?;
            let mut indices = Vec::new();
            while c.more() {
                indices.push(c.raw()? as u32);
            }
            (
                Inst::InsertValue {
                    aggregate,
                    value,
                    indices,
                },
                ty_of(aggregate, f),
            )
        }
        // VSELECT: [then+ty, else, cond+ty]
        29 => {
            let (then, f) = c.value_type()?;
            let other = c.value()?;
            let (cond, _) = c.value_type()?;
            (Inst::Select { cond, then, other }, ty_of(then, f))
        }
        // CALL: [attrs, cc, fmf?, fnty?, callee+ty, args...]
        34 => {
            let _attrs = c.raw()?;
            let cc = c.raw()?;
            if cc & (1 << 17) != 0 {
                let _fmf = c.raw()?;
            }
            let explicit = cc & (1 << 15) != 0;
            let fnty = if explicit {
                Some(c.raw()? as usize)
            } else {
                None
            };
            let (callee, _) = c.value_type()?;
            let fnty = fnty.ok_or(Error("call without an explicit type".into()))?;
            let Some(Type::Function { ret, params, .. }) = types.get(fnty) else {
                return err("call through a non-function type");
            };
            let mut args = Vec::new();
            for &p in params {
                if matches!(types.get(p), Some(Type::Label)) {
                    args.push(c.raw()? as usize);
                } else {
                    args.push(c.value()?);
                }
            }
            while c.more() {
                args.push(c.value_type()?.0);
            }
            (Inst::Call { callee, args }, *ret)
        }
        // GEP: [flags, source ty, ptr+ty, (idx+ty)*]
        43 => {
            let _flags = c.raw()?;
            let source = c.raw()? as usize;
            let (pointer, f) = c.value_type()?;
            let mut indices = Vec::new();
            while c.more() {
                indices.push(c.value_type()?.0);
            }
            (
                Inst::Gep {
                    source,
                    pointer,
                    indices,
                },
                ty_of(pointer, f),
            )
        }
        // STORE: [ptr+ty, val+ty, align, vol]
        44 => {
            let (pointer, _) = c.value_type()?;
            let (value, _) = c.value_type()?;
            (Inst::Store { pointer, value }, void)
        }
        // UNOP: [val+ty, opcode, flags?]
        56 => {
            let (v, f) = c.value_type()?;
            (Inst::FNeg(v), ty_of(v, f))
        }
        // FREEZE: [val+ty]
        58 => {
            let (v, f) = c.value_type()?;
            (Inst::Freeze(v), ty_of(v, f))
        }
        other => return err(format!("unsupported instruction record {other}")),
    })
}
