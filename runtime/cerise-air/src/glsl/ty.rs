//! GLSL types, and how they are laid out in memory.
//!
//! Uniforms and local variables share one simple layout: every scalar and
//! vector takes a 16-byte slot, a matrix one slot a column, an array its
//! elements' slots one after another and a struct its fields'. Booleans
//! are 32-bit integers in memory.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Base {
    Bool,
    Int,
    UInt,
    Float,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SamplerKind {
    D2,
    Cube,
    D3,
    D2Shadow,
    D2Array,
    External,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Ty {
    Void,
    /// A scalar (1) or vector (2 to 4).
    V(Base, u8),
    /// Columns, rows.
    Mat(u8, u8),
    Sampler(SamplerKind),
    Array(Box<Ty>, u32),
    /// An index into the program's structs.
    Struct(usize),
}

/// A struct's name and fields.
#[derive(Clone, Debug, PartialEq)]
pub struct StructInfo {
    pub name: String,
    pub fields: Vec<(String, Ty)>,
}

pub const SLOT: u32 = 16;

impl Ty {
    pub const FLOAT: Ty = Ty::V(Base::Float, 1);
    pub const INT: Ty = Ty::V(Base::Int, 1);
    pub const BOOL: Ty = Ty::V(Base::Bool, 1);

    pub fn vec(n: u8) -> Ty {
        Ty::V(Base::Float, n)
    }

    pub fn from_name(name: &str) -> Option<Ty> {
        use Base::*;
        let v = |b, n| Some(Ty::V(b, n));
        match name {
            "void" => Some(Ty::Void),
            "bool" => v(Bool, 1),
            "int" => v(Int, 1),
            "uint" => v(UInt, 1),
            "float" => v(Float, 1),
            "vec2" => v(Float, 2),
            "vec3" => v(Float, 3),
            "vec4" => v(Float, 4),
            "bvec2" => v(Bool, 2),
            "bvec3" => v(Bool, 3),
            "bvec4" => v(Bool, 4),
            "ivec2" => v(Int, 2),
            "ivec3" => v(Int, 3),
            "ivec4" => v(Int, 4),
            "uvec2" => v(UInt, 2),
            "uvec3" => v(UInt, 3),
            "uvec4" => v(UInt, 4),
            "mat2" | "mat2x2" => Some(Ty::Mat(2, 2)),
            "mat3" | "mat3x3" => Some(Ty::Mat(3, 3)),
            "mat4" | "mat4x4" => Some(Ty::Mat(4, 4)),
            "mat2x3" => Some(Ty::Mat(2, 3)),
            "mat2x4" => Some(Ty::Mat(2, 4)),
            "mat3x2" => Some(Ty::Mat(3, 2)),
            "mat3x4" => Some(Ty::Mat(3, 4)),
            "mat4x2" => Some(Ty::Mat(4, 2)),
            "mat4x3" => Some(Ty::Mat(4, 3)),
            "sampler2D" | "isampler2D" | "usampler2D" => Some(Ty::Sampler(SamplerKind::D2)),
            "samplerCube" => Some(Ty::Sampler(SamplerKind::Cube)),
            "sampler3D" => Some(Ty::Sampler(SamplerKind::D3)),
            "sampler2DShadow" => Some(Ty::Sampler(SamplerKind::D2Shadow)),
            "sampler2DArray" => Some(Ty::Sampler(SamplerKind::D2Array)),
            "samplerExternalOES" => Some(Ty::Sampler(SamplerKind::External)),
            _ => None,
        }
    }

    pub fn base(&self) -> Option<Base> {
        match self {
            Ty::V(b, _) => Some(*b),
            Ty::Mat(..) => Some(Base::Float),
            _ => None,
        }
    }

    /// Lanes of a scalar or vector.
    pub fn lanes(&self) -> u8 {
        match self {
            Ty::V(_, n) => *n,
            _ => 0,
        }
    }

    pub fn is_scalar(&self) -> bool {
        matches!(self, Ty::V(_, 1))
    }

    pub fn is_numeric(&self) -> bool {
        matches!(self, Ty::V(b, _) if *b != Base::Bool) || matches!(self, Ty::Mat(..))
    }

    /// Scalar components in total.
    pub fn components(&self, structs: &[StructInfo]) -> u32 {
        match self {
            Ty::V(_, n) => *n as u32,
            Ty::Mat(c, r) => (*c * *r) as u32,
            Ty::Array(t, n) => t.components(structs) * n,
            Ty::Struct(s) => structs[*s]
                .fields
                .iter()
                .map(|(_, t)| t.components(structs))
                .sum(),
            _ => 0,
        }
    }

    /// Bytes in memory.
    pub fn size(&self, structs: &[StructInfo]) -> u32 {
        match self {
            Ty::V(..) => SLOT,
            Ty::Mat(c, _) => SLOT * *c as u32,
            Ty::Array(t, n) => t.size(structs) * n,
            Ty::Struct(s) => structs[*s]
                .fields
                .iter()
                .map(|(_, t)| t.size(structs))
                .sum(),
            _ => 0,
        }
    }

    /// 16-byte slots: uniform vectors in GL's terms.
    pub fn slots(&self, structs: &[StructInfo]) -> u32 {
        self.size(structs) / SLOT
    }

    pub fn field_offset(&self, structs: &[StructInfo], index: usize) -> u32 {
        match self {
            Ty::Struct(s) => structs[*s].fields[..index]
                .iter()
                .map(|(_, t)| t.size(structs))
                .sum(),
            _ => 0,
        }
    }

    /// The GL enum glGetActiveUniform and glGetActiveAttrib report.
    pub fn gl_type(&self) -> u32 {
        match self {
            Ty::V(Base::Float, 1) => 0x1406,
            Ty::V(Base::Float, 2) => 0x8B50,
            Ty::V(Base::Float, 3) => 0x8B51,
            Ty::V(Base::Float, 4) => 0x8B52,
            Ty::V(Base::Int, 1) => 0x1404,
            Ty::V(Base::Int, 2) => 0x8B53,
            Ty::V(Base::Int, 3) => 0x8B54,
            Ty::V(Base::Int, 4) => 0x8B55,
            Ty::V(Base::UInt, 1) => 0x1405,
            Ty::V(Base::UInt, 2) => 0x8DC6,
            Ty::V(Base::UInt, 3) => 0x8DC7,
            Ty::V(Base::UInt, 4) => 0x8DC8,
            Ty::V(Base::Bool, 1) => 0x8B56,
            Ty::V(Base::Bool, 2) => 0x8B57,
            Ty::V(Base::Bool, 3) => 0x8B58,
            Ty::V(Base::Bool, 4) => 0x8B59,
            Ty::Mat(2, 2) => 0x8B5A,
            Ty::Mat(3, 3) => 0x8B5B,
            Ty::Mat(4, 4) => 0x8B5C,
            Ty::Mat(2, 3) => 0x8B65,
            Ty::Mat(2, 4) => 0x8B66,
            Ty::Mat(3, 2) => 0x8B67,
            Ty::Mat(3, 4) => 0x8B68,
            Ty::Mat(4, 2) => 0x8B69,
            Ty::Mat(4, 3) => 0x8B6A,
            Ty::Sampler(SamplerKind::D2) => 0x8B5E,
            Ty::Sampler(SamplerKind::Cube) => 0x8B60,
            Ty::Sampler(SamplerKind::D3) => 0x8B5F,
            Ty::Sampler(SamplerKind::D2Shadow) => 0x8B62,
            Ty::Sampler(SamplerKind::D2Array) => 0x8DC1,
            Ty::Sampler(SamplerKind::External) => 0x8D66,
            Ty::Array(t, _) => t.gl_type(),
            _ => 0,
        }
    }

    pub fn name(&self, structs: &[StructInfo]) -> String {
        match self {
            Ty::Void => "void".into(),
            Ty::V(b, n) => {
                let p = match b {
                    Base::Bool => "b",
                    Base::Int => "i",
                    Base::UInt => "u",
                    Base::Float => "",
                };
                if *n == 1 {
                    match b {
                        Base::Bool => "bool".into(),
                        Base::Int => "int".into(),
                        Base::UInt => "uint".into(),
                        Base::Float => "float".into(),
                    }
                } else {
                    format!("{p}vec{n}")
                }
            }
            Ty::Mat(c, r) if c == r => format!("mat{c}"),
            Ty::Mat(c, r) => format!("mat{c}x{r}"),
            Ty::Sampler(_) => "sampler".into(),
            Ty::Array(t, n) => format!("{}[{n}]", t.name(structs)),
            Ty::Struct(s) => structs[*s].name.clone(),
        }
    }
}
