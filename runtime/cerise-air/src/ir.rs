//! The parts of an LLVM module that AIR shaders use: types, constants,
//! functions made of basic blocks, and metadata. Values are numbered as
//! LLVM numbers them, so a function's value table is the module's global
//! values and constants followed by its arguments, its own constants and
//! its instructions' results.

use std::collections::HashMap;

pub type TypeId = usize;
pub type ValueId = usize;
pub type BlockId = usize;
pub type MdId = usize;

#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    Void,
    Half,
    Float,
    Double,
    Int(u32),
    /// A pointer in an address space (opaque: pointee types come from the
    /// instructions that use it).
    Ptr(u32),
    Vector(u32, TypeId),
    Array(u64, TypeId),
    Struct {
        name: Option<String>,
        packed: bool,
        fields: Vec<TypeId>,
    },
    Function {
        ret: TypeId,
        params: Vec<TypeId>,
        vararg: bool,
    },
    Label,
    Metadata,
    Other,
}

#[derive(Clone, Debug)]
pub enum Const {
    Int(i128),
    /// The value's bits, at the width of its type.
    Float(u64),
    Null,
    Undef,
    Poison,
    /// Elements, as value ids.
    Aggregate(Vec<ValueId>),
    /// Elements of a constant vector or array of numbers, as raw bits.
    Data(Vec<u64>),
    Cast(CastOp, ValueId),
    Gep {
        source: TypeId,
        pointer: ValueId,
        indices: Vec<ValueId>,
    },
    Unsupported(u64),
}

#[derive(Clone, Debug)]
pub enum Value {
    Function(usize),
    Global(usize),
    Const(TypeId, Const),
    Arg(usize),
    Inst(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    UDiv,
    SDiv,
    URem,
    SRem,
    Shl,
    LShr,
    AShr,
    And,
    Or,
    Xor,
    FAdd,
    FSub,
    FMul,
    FDiv,
    FRem,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastOp {
    Trunc,
    ZExt,
    SExt,
    FpToUi,
    FpToSi,
    UiToFp,
    SiToFp,
    FpTrunc,
    FpExt,
    PtrToInt,
    IntToPtr,
    Bitcast,
    AddrSpaceCast,
}

/// Comparison predicates, numbered as LLVM numbers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pred(pub u32);

impl Pred {
    pub fn is_float(self) -> bool {
        self.0 <= 15
    }
}

#[derive(Clone, Debug)]
pub enum Inst {
    Bin {
        op: BinOp,
        lhs: ValueId,
        rhs: ValueId,
    },
    FNeg(ValueId),
    Cast {
        op: CastOp,
        value: ValueId,
        to: TypeId,
    },
    Cmp {
        pred: Pred,
        lhs: ValueId,
        rhs: ValueId,
    },
    Select {
        cond: ValueId,
        then: ValueId,
        other: ValueId,
    },
    ExtractElement {
        vector: ValueId,
        index: ValueId,
    },
    InsertElement {
        vector: ValueId,
        element: ValueId,
        index: ValueId,
    },
    Shuffle {
        a: ValueId,
        b: ValueId,
        mask: ValueId,
    },
    ExtractValue {
        aggregate: ValueId,
        indices: Vec<u32>,
    },
    InsertValue {
        aggregate: ValueId,
        value: ValueId,
        indices: Vec<u32>,
    },
    Gep {
        source: TypeId,
        pointer: ValueId,
        indices: Vec<ValueId>,
    },
    Load {
        pointer: ValueId,
    },
    Store {
        pointer: ValueId,
        value: ValueId,
    },
    Alloca {
        allocated: TypeId,
    },
    Call {
        callee: ValueId,
        args: Vec<ValueId>,
    },
    Phi {
        incoming: Vec<(ValueId, BlockId)>,
    },
    Freeze(ValueId),
    Br(BlockId),
    CondBr {
        cond: ValueId,
        then: BlockId,
        other: BlockId,
    },
    Switch {
        cond: ValueId,
        default: BlockId,
        cases: Vec<(i128, BlockId)>,
    },
    Ret(Option<ValueId>),
    Unreachable,
}

impl Inst {
    pub fn is_terminator(&self) -> bool {
        matches!(
            self,
            Inst::Br(_)
                | Inst::CondBr { .. }
                | Inst::Switch { .. }
                | Inst::Ret(_)
                | Inst::Unreachable
        )
    }

    /// The blocks a terminator can go to.
    pub fn successors(&self) -> Vec<BlockId> {
        match self {
            Inst::Br(b) => vec![*b],
            Inst::CondBr { then, other, .. } => vec![*then, *other],
            Inst::Switch { default, cases, .. } => {
                let mut out = vec![*default];
                for (_, b) in cases {
                    if !out.contains(b) {
                        out.push(*b);
                    }
                }
                out
            }
            _ => Vec::new(),
        }
    }
}

/// An instruction with the value id of its result (if it has one) and its
/// result type.
#[derive(Clone, Debug)]
pub struct Instruction {
    pub inst: Inst,
    pub ty: TypeId,
    pub result: Option<ValueId>,
}

#[derive(Clone, Debug, Default)]
pub struct Block {
    pub insts: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Function {
    pub name: String,
    pub ty: TypeId,
    pub declaration: bool,
    pub body: Option<Body>,
}

#[derive(Clone, Debug)]
pub struct Body {
    /// Every value visible in the function, indexed by value id.
    pub values: Vec<Value>,
    /// The type of each value.
    pub types: Vec<TypeId>,
    pub insts: Vec<Instruction>,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug)]
pub struct Global {
    pub name: String,
    /// The type of what it points to.
    pub value_type: TypeId,
    pub address_space: u32,
    pub constant: bool,
    pub init: Option<ValueId>,
}

#[derive(Clone, Debug)]
pub enum Md {
    String(String),
    Value(TypeId, ValueId),
    Node(Vec<Option<MdId>>),
    Other,
}

#[derive(Clone, Debug, Default)]
pub struct Module {
    pub types: Vec<Type>,
    pub globals: Vec<Global>,
    pub functions: Vec<Function>,
    /// Module-level values: global values then constants.
    pub values: Vec<Value>,
    pub value_types: Vec<TypeId>,
    pub metadata: Vec<Md>,
    pub named_metadata: HashMap<String, Vec<MdId>>,
    pub source_filename: String,
}

impl Module {
    pub fn function_named(&self, name: &str) -> Option<usize> {
        self.functions.iter().position(|f| f.name == name)
    }

    pub fn md_string(&self, id: Option<MdId>) -> Option<&str> {
        match self.metadata.get(id?)? {
            Md::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn md_node(&self, id: Option<MdId>) -> Option<&[Option<MdId>]> {
        match self.metadata.get(id?)? {
            Md::Node(n) => Some(n),
            _ => None,
        }
    }

    /// The integer constant a metadata value holds.
    pub fn md_int(&self, id: Option<MdId>) -> Option<i128> {
        match self.metadata.get(id?)? {
            Md::Value(_, v) => match self.values.get(*v)? {
                Value::Const(_, Const::Int(i)) => Some(*i),
                // Zero is written as a null constant.
                Value::Const(t, Const::Null)
                    if matches!(self.types.get(*t), Some(Type::Int(_))) =>
                {
                    Some(0)
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// The function a metadata value refers to.
    pub fn md_function(&self, id: Option<MdId>) -> Option<usize> {
        match self.metadata.get(id?)? {
            Md::Value(_, v) => match self.values.get(*v)? {
                Value::Function(f) => Some(*f),
                _ => None,
            },
            _ => None,
        }
    }
}
