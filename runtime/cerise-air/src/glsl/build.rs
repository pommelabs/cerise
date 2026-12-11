//! Builds an [`ir::Module`](crate::ir::Module) the way an AIR module read
//! from bitcode looks, so the interpreter and the GPU translation run it
//! as they run an app's own Metal shaders.
//!
//! While a function is built its values are tagged references
//! ([`V`]); [`ModuleBuilder::finish`] numbers them as LLVM would.

use std::collections::HashMap;

use crate::ir::{
    Block, Body, BlockId, Const, Function, Inst, Instruction, Md, MdId, Module, Type, TypeId,
    Value, ValueId,
};

const SHIFT: u32 = 56;
const FUNC: usize = 1 << SHIFT;
const CONST: usize = 2 << SHIFT;
const ARG: usize = 3 << SHIFT;
const INST: usize = 4 << SHIFT;
const MASK: usize = (1 << SHIFT) - 1;

/// A value while its function is being built.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct V(pub usize);

impl V {
    fn index(self) -> usize {
        self.0 & MASK
    }
    fn tag(self) -> usize {
        self.0 & !MASK
    }
}

#[derive(Default)]
pub struct FnBuilder {
    pub params: Vec<TypeId>,
    insts: Vec<Instruction>,
    blocks: Vec<Block>,
    pub cur: BlockId,
    /// Whether each block has its terminator.
    done: Vec<bool>,
}

impl FnBuilder {
    /// A function whose block 0 is a prologue for allocas and values
    /// every block may use; code starts in block 1.
    pub fn new(params: Vec<TypeId>) -> FnBuilder {
        let mut f = FnBuilder {
            params,
            ..Default::default()
        };
        f.new_block();
        let b = f.new_block();
        f.cur = b;
        f
    }

    pub fn arg(&self, i: usize) -> V {
        V(ARG | i)
    }

    pub fn new_block(&mut self) -> BlockId {
        self.blocks.push(Block::default());
        self.done.push(false);
        self.blocks.len() - 1
    }

    pub fn terminated(&self) -> bool {
        self.done[self.cur]
    }

    fn push_in(&mut self, block: BlockId, inst: Inst, ty: TypeId, has_result: bool) -> V {
        let index = self.insts.len();
        let terminator = inst.is_terminator();
        self.insts.push(Instruction {
            inst,
            ty,
            result: has_result.then_some(INST | index),
        });
        self.blocks[block].insts.push(index);
        if terminator {
            self.done[block] = true;
        }
        V(INST | index)
    }

    /// Adds an instruction to the current block. After a terminator, the
    /// rest goes to a fresh block nothing reaches.
    pub fn push(&mut self, inst: Inst, ty: TypeId, has_result: bool) -> V {
        if self.done[self.cur] {
            self.cur = self.new_block();
        }
        let b = self.cur;
        self.push_in(b, inst, ty, has_result)
    }

    /// Adds an instruction to the prologue.
    pub fn push_prologue(&mut self, inst: Inst, ty: TypeId) -> V {
        self.push_in(0, inst, ty, true)
    }

    pub fn br(&mut self, to: BlockId, void: TypeId) {
        if !self.done[self.cur] {
            self.push(Inst::Br(to), void, false);
        }
    }

    pub fn cond_br(&mut self, cond: V, then: BlockId, other: BlockId, void: TypeId) {
        if !self.done[self.cur] {
            self.push(
                Inst::CondBr {
                    cond: cond.0,
                    then,
                    other,
                },
                void,
                false,
            );
        }
    }

    pub fn switch_to(&mut self, b: BlockId) {
        self.cur = b;
    }
}

#[derive(Default)]
pub struct ModuleBuilder {
    pub types: Vec<Type>,
    consts: Vec<(TypeId, Const)>,
    const_map: HashMap<(TypeId, String), usize>,
    functions: Vec<Function>,
    bodies: Vec<Option<FnBuilder>>,
    metadata: Vec<Md>,
    /// `Md::Value`s, by index into `metadata`, holding tagged values.
    named: HashMap<String, Vec<MdId>>,
}

impl ModuleBuilder {
    pub fn ty(&mut self, t: Type) -> TypeId {
        if let Some(i) = self.types.iter().position(|x| *x == t) {
            return i;
        }
        self.types.push(t);
        self.types.len() - 1
    }

    pub fn void(&mut self) -> TypeId {
        self.ty(Type::Void)
    }
    pub fn float(&mut self) -> TypeId {
        self.ty(Type::Float)
    }
    pub fn int(&mut self, bits: u32) -> TypeId {
        self.ty(Type::Int(bits))
    }
    pub fn vector(&mut self, n: u32, e: TypeId) -> TypeId {
        if n == 1 {
            return e;
        }
        self.ty(Type::Vector(n, e))
    }
    pub fn ptr(&mut self, space: u32) -> TypeId {
        self.ty(Type::Ptr(space))
    }

    fn constant(&mut self, t: TypeId, c: Const) -> V {
        let key = (t, format!("{c:?}"));
        if let Some(&i) = self.const_map.get(&key) {
            return V(CONST | i);
        }
        self.consts.push((t, c));
        let i = self.consts.len() - 1;
        self.const_map.insert(key, i);
        V(CONST | i)
    }

    pub fn f32(&mut self, v: f32) -> V {
        let t = self.float();
        self.constant(t, Const::Float(v.to_bits() as u64))
    }

    pub fn i32(&mut self, v: i32) -> V {
        let t = self.int(32);
        self.constant(t, Const::Int(v as i128))
    }

    pub fn i64(&mut self, v: i64) -> V {
        let t = self.int(64);
        self.constant(t, Const::Int(v as i128))
    }

    pub fn bool(&mut self, v: bool) -> V {
        let t = self.int(1);
        self.constant(t, Const::Int(v as i128))
    }

    pub fn i8(&mut self, v: i8) -> V {
        let t = self.int(8);
        self.constant(t, Const::Int(v as i128))
    }

    /// A constant vector (or scalar) of type `t` with these lanes' bits.
    pub fn data(&mut self, t: TypeId, bits: Vec<u64>) -> V {
        self.constant(t, Const::Data(bits))
    }

    pub fn undef(&mut self, t: TypeId) -> V {
        self.constant(t, Const::Undef)
    }

    pub fn null(&mut self, t: TypeId) -> V {
        self.constant(t, Const::Null)
    }

    /// A function with no body (an intrinsic), made once per name.
    pub fn declare(&mut self, name: &str, ret: TypeId, params: Vec<TypeId>) -> V {
        if let Some(i) = self.functions.iter().position(|f| f.name == name) {
            return V(FUNC | i);
        }
        let ty = self.ty(Type::Function {
            ret,
            params,
            vararg: false,
        });
        self.functions.push(Function {
            name: name.to_string(),
            ty,
            declaration: true,
            body: None,
        });
        self.bodies.push(None);
        V(FUNC | (self.functions.len() - 1))
    }

    /// Adds a function with a body; returns its index.
    pub fn define(&mut self, name: &str, ret: TypeId, f: FnBuilder) -> usize {
        let ty = self.ty(Type::Function {
            ret,
            params: f.params.clone(),
            vararg: false,
        });
        self.functions.push(Function {
            name: name.to_string(),
            ty,
            declaration: false,
            body: None,
        });
        self.bodies.push(Some(f));
        self.functions.len() - 1
    }

    pub fn md_str(&mut self, s: &str) -> Option<MdId> {
        self.metadata.push(Md::String(s.to_string()));
        Some(self.metadata.len() - 1)
    }

    pub fn md_int(&mut self, i: i32) -> Option<MdId> {
        let t = self.int(32);
        let v = self.i32(i);
        self.metadata.push(Md::Value(t, v.0));
        Some(self.metadata.len() - 1)
    }

    pub fn md_function(&mut self, f: usize) -> Option<MdId> {
        let t = self.ptr(0);
        self.metadata.push(Md::Value(t, FUNC | f));
        Some(self.metadata.len() - 1)
    }

    pub fn md_node(&mut self, items: Vec<Option<MdId>>) -> Option<MdId> {
        self.metadata.push(Md::Node(items));
        Some(self.metadata.len() - 1)
    }

    pub fn named(&mut self, key: &str, node: Option<MdId>) {
        if let Some(n) = node {
            self.named.entry(key.to_string()).or_default().push(n);
        }
    }

    /// Numbers every value and makes the module.
    pub fn finish(mut self) -> Module {
        let nf = self.functions.len();
        let ptr = self.ptr(0);
        let mut values: Vec<Value> = (0..nf).map(Value::Function).collect();
        let mut value_types: Vec<TypeId> = vec![ptr; nf];
        for (t, c) in &self.consts {
            values.push(Value::Const(*t, c.clone()));
            value_types.push(*t);
        }
        let module_value = |v: usize| -> usize {
            match v & !MASK {
                FUNC => v & MASK,
                CONST => nf + (v & MASK),
                _ => panic!("not a module value"),
            }
        };
        let metadata = self
            .metadata
            .iter()
            .map(|m| match m {
                Md::Value(t, v) => Md::Value(*t, module_value(*v)),
                other => other.clone(),
            })
            .collect();
        let bodies = std::mem::take(&mut self.bodies);
        for (fi, body) in bodies.into_iter().enumerate() {
            let Some(mut f) = body else {
                continue;
            };
            // The prologue falls through to the first block of code.
            let void = self.types.iter().position(|t| *t == Type::Void).unwrap();
            f.push_in(0, Inst::Br(1), void, false);
            // Blocks reached from the prologue, in order.
            let mut live = vec![false; f.blocks.len()];
            let mut stack = vec![0];
            while let Some(b) = stack.pop() {
                if live[b] {
                    continue;
                }
                live[b] = true;
                if let Some(&last) = f.blocks[b].insts.last() {
                    stack.extend(f.insts[last].inst.successors());
                }
            }
            let mut block_map = vec![usize::MAX; f.blocks.len()];
            let mut n = 0;
            for (b, &l) in live.iter().enumerate() {
                if l {
                    block_map[b] = n;
                    n += 1;
                }
            }
            let mut vals = values.clone();
            let mut vtypes = value_types.clone();
            for (i, &p) in f.params.iter().enumerate() {
                vals.push(Value::Arg(i));
                vtypes.push(p);
            }
            let first_arg = values.len();
            // Number the results of live instructions.
            let mut inst_map: HashMap<usize, (usize, Option<usize>)> = HashMap::new();
            let mut order = Vec::new();
            for (b, block) in f.blocks.iter().enumerate() {
                if !live[b] {
                    continue;
                }
                for &i in &block.insts {
                    let new_index = order.len();
                    order.push(i);
                    let result = f.insts[i].result.map(|_| {
                        vals.push(Value::Inst(new_index));
                        vtypes.push(f.insts[i].ty);
                        vals.len() - 1
                    });
                    inst_map.insert(i, (new_index, result));
                }
            }
            let map = |v: usize| -> usize {
                match v & !MASK {
                    FUNC | CONST => module_value(v),
                    ARG => first_arg + (v & MASK),
                    INST => inst_map
                        .get(&(v & MASK))
                        .and_then(|x| x.1)
                        .expect("an instruction used where it isn't reached"),
                    _ => v,
                }
            };
            let mut insts = Vec::with_capacity(order.len());
            for &i in &order {
                let ins = &f.insts[i];
                insts.push(Instruction {
                    inst: remap(&ins.inst, &map, &block_map),
                    ty: ins.ty,
                    result: inst_map[&i].1,
                });
            }
            let mut blocks = Vec::with_capacity(n);
            for (b, block) in f.blocks.iter().enumerate() {
                if live[b] {
                    blocks.push(Block {
                        insts: block.insts.iter().map(|i| inst_map[i].0).collect(),
                    });
                }
            }
            self.functions[fi].body = Some(Body {
                values: vals,
                types: vtypes,
                insts,
                blocks,
            });
        }
        Module {
            types: self.types,
            globals: Vec::new(),
            functions: self.functions,
            values,
            value_types,
            metadata,
            named_metadata: self.named,
            source_filename: "glsl".into(),
        }
    }
}

fn remap(inst: &Inst, v: &dyn Fn(usize) -> usize, b: &[usize]) -> Inst {
    let vs = |xs: &[ValueId]| xs.iter().map(|&x| v(x)).collect::<Vec<_>>();
    match inst {
        Inst::Bin { op, lhs, rhs } => Inst::Bin {
            op: *op,
            lhs: v(*lhs),
            rhs: v(*rhs),
        },
        Inst::FNeg(x) => Inst::FNeg(v(*x)),
        Inst::Cast { op, value, to } => Inst::Cast {
            op: *op,
            value: v(*value),
            to: *to,
        },
        Inst::Cmp { pred, lhs, rhs } => Inst::Cmp {
            pred: *pred,
            lhs: v(*lhs),
            rhs: v(*rhs),
        },
        Inst::Select { cond, then, other } => Inst::Select {
            cond: v(*cond),
            then: v(*then),
            other: v(*other),
        },
        Inst::ExtractElement { vector, index } => Inst::ExtractElement {
            vector: v(*vector),
            index: v(*index),
        },
        Inst::InsertElement {
            vector,
            element,
            index,
        } => Inst::InsertElement {
            vector: v(*vector),
            element: v(*element),
            index: v(*index),
        },
        Inst::Shuffle { a, b: bb, mask } => Inst::Shuffle {
            a: v(*a),
            b: v(*bb),
            mask: v(*mask),
        },
        Inst::ExtractValue { aggregate, indices } => Inst::ExtractValue {
            aggregate: v(*aggregate),
            indices: indices.clone(),
        },
        Inst::InsertValue {
            aggregate,
            value,
            indices,
        } => Inst::InsertValue {
            aggregate: v(*aggregate),
            value: v(*value),
            indices: indices.clone(),
        },
        Inst::Gep {
            source,
            pointer,
            indices,
        } => Inst::Gep {
            source: *source,
            pointer: v(*pointer),
            indices: vs(indices),
        },
        Inst::Load { pointer } => Inst::Load {
            pointer: v(*pointer),
        },
        Inst::Store { pointer, value } => Inst::Store {
            pointer: v(*pointer),
            value: v(*value),
        },
        Inst::Alloca { allocated } => Inst::Alloca {
            allocated: *allocated,
        },
        Inst::Call { callee, args } => Inst::Call {
            callee: v(*callee),
            args: vs(args),
        },
        Inst::Phi { incoming } => Inst::Phi {
            incoming: incoming.iter().map(|&(x, bb)| (v(x), b[bb])).collect(),
        },
        Inst::Freeze(x) => Inst::Freeze(v(*x)),
        Inst::Br(t) => Inst::Br(b[*t]),
        Inst::CondBr { cond, then, other } => Inst::CondBr {
            cond: v(*cond),
            then: b[*then],
            other: b[*other],
        },
        Inst::Switch {
            cond,
            default,
            cases,
        } => Inst::Switch {
            cond: v(*cond),
            default: b[*default],
            cases: cases.iter().map(|&(c, bb)| (c, b[bb])).collect(),
        },
        Inst::Ret(x) => Inst::Ret(x.map(v)),
        Inst::Unreachable => Inst::Unreachable,
    }
}

#[allow(dead_code)]
pub fn is_const(v: V) -> bool {
    v.tag() == CONST
}

#[allow(dead_code)]
pub fn const_index(v: V) -> Option<usize> {
    (v.tag() == CONST).then(|| v.index())
}
