//! Turns a GLSL ES shader's syntax tree into an AIR-shaped entry point.
//!
//! Every variable lives in memory (an alloca, or the uniform buffer), so
//! assignment through swizzles, indices and `out` parameters is a store.
//! User functions are inlined at each call: GLSL ES has no recursion.

use std::collections::HashMap;

use super::build::{FnBuilder, ModuleBuilder, V};
use super::parse::{Decl, Expr, External, Function, Stmt, Storage, TypeSpec};
use super::ty::{Base, SamplerKind, StructInfo, Ty, SLOT};
use super::{Attribute, Stage, UniformVar, Varying};
use crate::ir::{BinOp, CastOp, Inst, Pred, Type, TypeId};

type R<T> = Result<T, String>;

fn err<T>(s: impl Into<String>) -> R<T> {
    Err(s.into())
}

/// Where the uniform buffer is bound in both stages: above the vertex
/// buffers' indices, which Metal shares with a vertex function's buffers.
pub const UNIFORM_SLOT: u32 = 30;

/// LLVM's comparison predicates.
mod pred {
    pub const OEQ: u32 = 1;
    pub const OGT: u32 = 2;
    pub const OGE: u32 = 3;
    pub const OLT: u32 = 4;
    pub const OLE: u32 = 5;
    pub const UNE: u32 = 14;
    pub const EQ: u32 = 32;
    pub const NE: u32 = 33;
    pub const UGT: u32 = 34;
    pub const UGE: u32 = 35;
    pub const ULT: u32 = 36;
    pub const ULE: u32 = 37;
    pub const SGT: u32 = 38;
    pub const SGE: u32 = 39;
    pub const SLT: u32 = 40;
    pub const SLE: u32 = 41;
}

#[derive(Clone, Debug)]
enum Val {
    /// A scalar or vector.
    S(V),
    /// A matrix's columns.
    M(Vec<V>),
    /// A struct's fields or an array's elements.
    C(Vec<Val>),
    /// A sampler: its first texture and sampler slot.
    Sampler(u32),
}

#[derive(Clone, Debug)]
struct TV {
    ty: Ty,
    v: Val,
}

#[derive(Clone, Debug)]
enum Place {
    Mem {
        base: V,
        off: u32,
        /// A byte offset to add, as an i64.
        dynamic: Option<V>,
        ty: Ty,
        writable: bool,
        uniform: bool,
    },
    Swizzle(Box<Place>, Vec<u8>, Ty),
    Lane(Box<Place>, V, Ty),
    Val(TV),
}

impl Place {
    fn ty(&self) -> &Ty {
        match self {
            Place::Mem { ty, .. } | Place::Swizzle(_, _, ty) | Place::Lane(_, _, ty) => ty,
            Place::Val(tv) => &tv.ty,
        }
    }
}

#[derive(Clone, Debug)]
enum Sym {
    Mem {
        base: V,
        off: u32,
        ty: Ty,
        writable: bool,
        uniform: bool,
        konst: Option<i64>,
    },
    Val(TV),
}

/// What one stage sees of the program's interface.
pub struct StageIface<'a> {
    pub attributes: &'a [Attribute],
    pub varyings: &'a [Varying],
    pub uniforms: &'a [UniformVar],
    /// Sampler slots in all.
    pub sampler_slots: u32,
    pub flip_y: bool,
    /// The varying `gl_PointCoord` is read from, when points are drawn
    /// as quads.
    pub point_coord: Option<&'a str>,
}

pub struct Gen<'a> {
    b: &'a mut ModuleBuilder,
    f: FnBuilder,
    stage: Stage,
    structs: Vec<StructInfo>,
    funcs: Vec<&'a Function>,
    scopes: Vec<HashMap<String, Sym>>,
    loops: Vec<(usize, usize)>,
    rets: Vec<(usize, Option<(V, Ty)>)>,
    exit: usize,
    depth: u32,
    uniform_cache: HashMap<(u32, String), Val>,
    konsts: HashMap<String, i64>,
    uniform_vars: Vec<UniformVar>,
    uniform_arg: V,
    void: TypeId,
    /// Outputs: name, place, and what they are.
    outputs: Vec<(String, V, Ty)>,
    pub writes_point_size: bool,
    pub writes_depth: bool,
}

/// Identifiers the shader mentions, to know which builtin inputs it
/// needs.
pub fn mentions(ast: &[External], name: &str) -> bool {
    format!("{ast:?}").contains(&format!("\"{name}\""))
}

impl<'a> Gen<'a> {
    pub fn stage(
        b: &'a mut ModuleBuilder,
        stage: Stage,
        ast: &'a [External],
        iface: &StageIface,
    ) -> R<(usize, bool, bool)> {
        let void = b.void();
        let float = b.float();
        let i32t = b.int(32);
        let i1 = b.int(1);
        let v4 = b.vector(4, float);
        let v2 = b.vector(2, float);
        let cptr = b.ptr(2);
        let tptr = b.ptr(1);
        // Parameters, and what each is in the metadata.
        let mut params: Vec<TypeId> = Vec::new();
        let mut arg_md: Vec<Vec<MdItem>> = Vec::new();
        let mut inputs: Vec<(String, usize, Ty)> = Vec::new();
        let mut gen_structs = Vec::new();
        // Structs first, so interface types can name them.
        for e in ast {
            if let External::Decl(d) = e {
                register_struct(&d.ty, &mut gen_structs)?;
            }
        }
        let mk_ir = |b: &mut ModuleBuilder, t: &Ty| -> TypeId { ir_ty(b, t) };
        match stage {
            Stage::Vertex => {
                for a in iface.attributes {
                    let cols = match &a.ty {
                        Ty::Mat(c, r) => Some((*c, *r)),
                        _ => None,
                    };
                    match cols {
                        Some((c, r)) => {
                            let t = b.vector(r as u32, float);
                            for k in 0..c {
                                params.push(t);
                                arg_md.push(vec![
                                    MdItem::S("air.vertex_input"),
                                    MdItem::S("air.location_index"),
                                    MdItem::I((a.location + k as u32) as i32),
                                    MdItem::I(1),
                                ]);
                            }
                            inputs.push((a.name.clone(), params.len() - c as usize, a.ty.clone()));
                        }
                        None => {
                            let t = mk_ir(b, &a.ty);
                            params.push(t);
                            arg_md.push(vec![
                                MdItem::S("air.vertex_input"),
                                MdItem::S("air.location_index"),
                                MdItem::I(a.location as i32),
                                MdItem::I(1),
                            ]);
                            inputs.push((a.name.clone(), params.len() - 1, a.ty.clone()));
                        }
                    }
                }
                if mentions(ast, "gl_VertexID") {
                    params.push(i32t);
                    arg_md.push(vec![MdItem::S("air.vertex_id")]);
                    inputs.push(("gl_VertexID".into(), params.len() - 1, Ty::INT));
                }
                if mentions(ast, "gl_InstanceID") {
                    params.push(i32t);
                    arg_md.push(vec![MdItem::S("air.instance_id")]);
                    inputs.push(("gl_InstanceID".into(), params.len() - 1, Ty::INT));
                }
            }
            Stage::Fragment => {
                params.push(v4);
                arg_md.push(vec![
                    MdItem::S("air.position"),
                    MdItem::S("air.center"),
                    MdItem::S("air.no_perspective"),
                ]);
                inputs.push(("gl_FragCoord".into(), 0, Ty::vec(4)));
                for v in iface.varyings {
                    let (n, elem) = varying_shape(&v.ty);
                    let t = mk_ir(b, &elem);
                    let first = params.len();
                    for k in 0..n {
                        params.push(t);
                        arg_md.push(vec![
                            MdItem::S("air.fragment_input"),
                            MdItem::Own(format!("user(locn{})", v.location + k)),
                            MdItem::S(if v.flat {
                                "air.flat"
                            } else {
                                "air.perspective"
                            }),
                            MdItem::S("air.center"),
                        ]);
                    }
                    inputs.push((v.name.clone(), first, v.ty.clone()));
                }
                if mentions(ast, "gl_FrontFacing") {
                    params.push(i1);
                    arg_md.push(vec![MdItem::S("air.front_facing")]);
                    inputs.push(("gl_FrontFacing".into(), params.len() - 1, Ty::BOOL));
                }
                let from_varying = iface
                    .point_coord
                    .and_then(|name| inputs.iter().find(|i| i.0 == name).map(|i| i.1));
                if let (true, Some(at)) = (mentions(ast, "gl_PointCoord"), from_varying) {
                    inputs.push(("gl_PointCoord".into(), at, Ty::vec(2)));
                } else if mentions(ast, "gl_PointCoord") {
                    params.push(v2);
                    arg_md.push(vec![MdItem::S("air.point_coord")]);
                    inputs.push(("gl_PointCoord".into(), params.len() - 1, Ty::vec(2)));
                }
            }
        }
        let uniform_index = params.len();
        params.push(cptr);
        arg_md.push(vec![
            MdItem::S("air.buffer"),
            MdItem::S("air.location_index"),
            MdItem::I(UNIFORM_SLOT as i32),
            MdItem::I(1),
            MdItem::S("air.read"),
            MdItem::S("air.address_space"),
            MdItem::I(2),
            MdItem::S("air.arg_type_name"),
            MdItem::S("uniforms"),
        ]);
        for s in 0..iface.sampler_slots {
            params.push(tptr);
            arg_md.push(vec![
                MdItem::S("air.texture"),
                MdItem::S("air.location_index"),
                MdItem::I(s as i32),
                MdItem::I(1),
                MdItem::S("air.sample"),
                MdItem::S("air.arg_type_name"),
                MdItem::S("texture2d<float, sample>"),
            ]);
        }
        for s in 0..iface.sampler_slots {
            params.push(cptr);
            arg_md.push(vec![
                MdItem::S("air.sampler"),
                MdItem::S("air.location_index"),
                MdItem::I(s as i32),
                MdItem::I(1),
            ]);
        }
        let f = FnBuilder::new(params.clone());
        let uniform_arg = f.arg(uniform_index);
        let mut g = Gen {
            b,
            f,
            stage,
            structs: gen_structs,
            funcs: Vec::new(),
            scopes: vec![HashMap::new()],
            loops: Vec::new(),
            rets: Vec::new(),
            exit: 0,
            depth: 0,
            uniform_cache: HashMap::new(),
            konsts: HashMap::new(),
            uniform_vars: iface.uniforms.to_vec(),
            uniform_arg,
            void,
            outputs: Vec::new(),
            writes_point_size: false,
            writes_depth: false,
        };
        g.exit = g.f.new_block();
        // Built-in constants.
        for (n, v) in [
            ("gl_MaxVertexAttribs", 16),
            ("gl_MaxVertexUniformVectors", 256),
            ("gl_MaxVaryingVectors", 15),
            ("gl_MaxVertexTextureImageUnits", 16),
            ("gl_MaxCombinedTextureImageUnits", 32),
            ("gl_MaxTextureImageUnits", 16),
            ("gl_MaxFragmentUniformVectors", 256),
            ("gl_MaxDrawBuffers", 1),
            ("gl_MaxVertexOutputVectors", 16),
            ("gl_MaxFragmentInputVectors", 15),
            ("gl_MinProgramTexelOffset", -8),
            ("gl_MaxProgramTexelOffset", 7),
        ] {
            let c = g.b.i32(v);
            g.define(
                n,
                Sym::Val(TV {
                    ty: Ty::INT,
                    v: Val::S(c),
                }),
            );
            g.set_konst(n, v as i64);
        }
        // Inputs.
        for (name, first, ty) in inputs {
            let v = match &ty {
                Ty::Mat(c, _) => Val::M((0..*c as usize).map(|k| g.f.arg(first + k)).collect()),
                Ty::Array(t, n) => {
                    let mut items = Vec::new();
                    let per = varying_shape(t).0 as usize;
                    for k in 0..*n as usize {
                        let at = first + k * per;
                        items.push(match &**t {
                            Ty::Mat(c, _) => {
                                Val::M((0..*c as usize).map(|j| g.f.arg(at + j)).collect())
                            }
                            _ => Val::S(g.f.arg(at)),
                        });
                    }
                    Val::C(items)
                }
                _ => Val::S(g.f.arg(first)),
            };
            let mut tv = TV { ty, v };
            if name == "gl_PointCoord" {
                // GL's point coordinates start at the top; the picture is
                // drawn upside down, so flip t.
                if let Val::S(pc) = tv.v {
                    let t = g.ext(pc, 1);
                    let one = g.b.f32(1.0);
                    let float = g.b.float();
                    let ft = g.inst(
                        Inst::Bin {
                            op: BinOp::FSub,
                            lhs: one.0,
                            rhs: t.0,
                        },
                        float,
                    );
                    tv.v = Val::S(g.ins(pc, ft, 1, v2));
                }
            }
            g.define(&name, Sym::Val(tv));
        }
        // Outputs.
        match stage {
            Stage::Vertex => {
                g.output("gl_Position", Ty::vec(4));
                g.output("gl_PointSize", Ty::FLOAT);
                for v in iface.varyings {
                    g.output(&v.name, v.ty.clone());
                }
            }
            Stage::Fragment => {
                g.output("gl_FragColor", Ty::vec(4));
                g.output("gl_FragData", Ty::Array(Box::new(Ty::vec(4)), 1));
                g.output("gl_FragDepth", Ty::FLOAT);
                g.output("gl_FragDepthEXT", Ty::FLOAT);
            }
        }
        // Globals, in order, and the functions.
        let mut main = None;
        for e in ast {
            match e {
                External::Function(func) => {
                    if func.body.is_some() {
                        if func.name == "main" {
                            main = Some(func);
                        }
                        g.funcs.push(func);
                    }
                }
                External::Decl(d) => g.global_decl(d)?,
            }
        }
        let main = main.ok_or("no main function")?;
        g.scopes.push(HashMap::new());
        let exit = g.exit;
        g.rets.push((exit, None));
        g.block(main.body.as_ref().unwrap())?;
        g.rets.pop();
        g.f.br(exit, void);
        g.f.switch_to(exit);
        // The epilogue: gather the outputs.
        let mut out_md: Vec<Vec<MdItem>> = Vec::new();
        let ret_ty;
        let ret;
        match stage {
            Stage::Vertex => {
                let pos = g.load_output("gl_Position")?;
                let Val::S(mut pos) = pos.v else {
                    return err("gl_Position");
                };
                if iface.flip_y {
                    // GL's clip space has y up and z from -w to w;
                    // Metal draws rows from the top with z from 0 to w.
                    let y = g.ext(pos, 1);
                    let z = g.ext(pos, 2);
                    let w = g.ext(pos, 3);
                    let ny = g.inst(Inst::FNeg(y.0), float);
                    let zw = g.inst(
                        Inst::Bin {
                            op: BinOp::FAdd,
                            lhs: z.0,
                            rhs: w.0,
                        },
                        float,
                    );
                    let half = g.b.f32(0.5);
                    let nz = g.inst(
                        Inst::Bin {
                            op: BinOp::FMul,
                            lhs: zw.0,
                            rhs: half.0,
                        },
                        float,
                    );
                    pos = g.ins(pos, ny, 1, v4);
                    pos = g.ins(pos, nz, 2, v4);
                }
                let mut fields = vec![(pos, v4)];
                out_md.push(vec![
                    MdItem::S("air.position"),
                    MdItem::S("air.arg_type_name"),
                    MdItem::S("float4"),
                    MdItem::S("air.arg_name"),
                    MdItem::S("position"),
                ]);
                for v in iface.varyings {
                    let tv = g.load_output(&v.name)?;
                    let (n, elem) = varying_shape(&v.ty);
                    let et = ir_ty(g.b, &elem);
                    let parts = flatten_varying(&tv.v);
                    for k in 0..n {
                        fields.push((parts[k as usize], et));
                        out_md.push(vec![
                            MdItem::S("air.vertex_output"),
                            MdItem::Own(format!("user(locn{})", v.location + k)),
                            MdItem::S(if v.flat {
                                "air.flat"
                            } else {
                                "air.perspective"
                            }),
                            MdItem::S("air.center"),
                        ]);
                    }
                }
                if g.writes_point_size {
                    let ps = g.load_output("gl_PointSize")?;
                    let Val::S(ps) = ps.v else {
                        return err("gl_PointSize");
                    };
                    fields.push((ps, float));
                    out_md.push(vec![MdItem::S("air.point_size")]);
                }
                let st = g.b.ty(Type::Struct {
                    name: Some("VertexOut".into()),
                    packed: false,
                    fields: fields.iter().map(|f| f.1).collect(),
                });
                let mut agg = g.b.undef(st);
                for (k, (v, _)) in fields.iter().enumerate() {
                    agg = g.inst(
                        Inst::InsertValue {
                            aggregate: agg.0,
                            value: v.0,
                            indices: vec![k as u32],
                        },
                        st,
                    );
                }
                ret = agg;
                ret_ty = st;
            }
            Stage::Fragment => {
                // gl_FragData[0] when written instead, or an ES 3.00
                // `out` variable.
                let color_name = g
                    .outputs
                    .iter()
                    .find(|o| o.0 == "__color_out")
                    .map(|o| o.0.clone())
                    .unwrap_or_else(|| {
                        if mentions(ast, "gl_FragData") {
                            "gl_FragData".into()
                        } else {
                            "gl_FragColor".into()
                        }
                    });
                let c = g.load_output(&color_name)?;
                let color = match c.v {
                    Val::S(v) => v,
                    Val::C(items) => match items.first() {
                        Some(Val::S(v)) => *v,
                        _ => return err("fragment output"),
                    },
                    _ => return err("fragment output"),
                };
                // Widen a smaller output to a float4.
                let color = match c.ty {
                    Ty::V(Base::Float, 4) => color,
                    Ty::Array(..) => color,
                    ref t => {
                        let tv = TV {
                            ty: t.clone(),
                            v: Val::S(color),
                        };
                        let mut comps = g.scalars(&tv)?;
                        while comps.len() < 4 {
                            let z = g.b.f32(if comps.len() == 3 { 1.0 } else { 0.0 });
                            comps.push((z, Base::Float));
                        }
                        g.build_vec(Base::Float, &comps[..4])
                    }
                };
                out_md.push(vec![
                    MdItem::S("air.render_target"),
                    MdItem::I(0),
                    MdItem::I(0),
                    MdItem::S("air.arg_type_name"),
                    MdItem::S("float4"),
                ]);
                if g.writes_depth {
                    let name = if mentions(ast, "gl_FragDepthEXT") {
                        "gl_FragDepthEXT"
                    } else {
                        "gl_FragDepth"
                    };
                    let d = g.load_output(name)?;
                    let Val::S(d) = d.v else {
                        return err("gl_FragDepth");
                    };
                    out_md.push(vec![
                        MdItem::S("air.depth"),
                        MdItem::S("air.depth_qualifier"),
                        MdItem::S("air.any"),
                    ]);
                    let st = g.b.ty(Type::Struct {
                        name: Some("FragmentOut".into()),
                        packed: false,
                        fields: vec![v4, float],
                    });
                    let u = g.b.undef(st);
                    let a = g.inst(
                        Inst::InsertValue {
                            aggregate: u.0,
                            value: color.0,
                            indices: vec![0],
                        },
                        st,
                    );
                    ret = g.inst(
                        Inst::InsertValue {
                            aggregate: a.0,
                            value: d.0,
                            indices: vec![1],
                        },
                        st,
                    );
                    ret_ty = st;
                } else {
                    ret = color;
                    ret_ty = v4;
                }
            }
        }
        g.f.push(Inst::Ret(Some(ret.0)), void, false);
        let writes_point_size = g.writes_point_size;
        let writes_depth = g.writes_depth;
        let name = match stage {
            Stage::Vertex => "glsl_vertex",
            Stage::Fragment => "glsl_fragment",
        };
        let f = std::mem::take(&mut g.f);
        let b = g.b;
        let fi = b.define(name, ret_ty, f);
        // Metadata, as air::entry_points reads it.
        let mut outs = Vec::new();
        for items in out_md {
            let n = md_items(b, None, items);
            outs.push(n);
        }
        let outs = b.md_node(outs);
        let mut args = Vec::new();
        for (i, items) in arg_md.into_iter().enumerate() {
            args.push(md_items(b, Some(i as i32), items));
        }
        let args = b.md_node(args);
        let fmd = b.md_function(fi);
        let node = b.md_node(vec![fmd, outs, args]);
        b.named(
            match stage {
                Stage::Vertex => "air.vertex",
                Stage::Fragment => "air.fragment",
            },
            node,
        );
        Ok((fi, writes_point_size, writes_depth))
    }

    // ---- Symbols ------------------------------------------------------

    fn define(&mut self, name: &str, s: Sym) {
        self.scopes.last_mut().unwrap().insert(name.to_string(), s);
    }

    fn set_konst(&mut self, name: &str, k: i64) {
        self.konsts.insert(name.to_string(), k);
    }

    fn konsts_insert(&mut self, name: &str, k: i64) {
        self.konsts.insert(name.to_string(), k);
    }

    fn lookup(&self, name: &str) -> Option<&Sym> {
        self.scopes.iter().rev().find_map(|s| s.get(name))
    }

    /// The value of a constant integer variable, if it is one.
    fn konst_of(&self, name: &str) -> Option<i64> {
        if let Some(Sym::Mem { konst: Some(k), .. }) = self.lookup(name) {
            return Some(*k);
        }
        self.konsts.get(name).copied()
    }

    fn output(&mut self, name: &str, ty: Ty) {
        let ptr = self.alloca(&ty);
        self.outputs.push((name.to_string(), ptr, ty.clone()));
        self.define(
            name,
            Sym::Mem {
                base: ptr,
                off: 0,
                ty,
                writable: true,
                uniform: false,
                konst: None,
            },
        );
    }

    fn load_output(&mut self, name: &str) -> R<TV> {
        let (_, ptr, ty) = self
            .outputs
            .iter()
            .find(|o| o.0 == name)
            .cloned()
            .ok_or(format!("no output {name}"))?;
        let v = self.load_mem(ptr, 0, None, &ty)?;
        Ok(TV { ty, v })
    }

    fn resolve_type(&mut self, ts: &TypeSpec) -> R<Ty> {
        match ts {
            TypeSpec::Named(n) => {
                if let Some(t) = Ty::from_name(n) {
                    return Ok(t);
                }
                self.structs
                    .iter()
                    .position(|s| &s.name == n)
                    .map(Ty::Struct)
                    .ok_or(format!("unknown type {n}"))
            }
            TypeSpec::Struct(def) => {
                let idx = register_struct(ts, &mut self.structs)?;
                let _ = def;
                Ok(Ty::Struct(idx.unwrap()))
            }
        }
    }

    fn array_of(&mut self, t: Ty, size: Option<&Expr>) -> R<Ty> {
        match size {
            None => Ok(t),
            Some(e) => {
                let n = self.const_int(e)?;
                if n <= 0 {
                    return err("array size must be positive");
                }
                Ok(Ty::Array(Box::new(t), n as u32))
            }
        }
    }

    /// Evaluates an integer constant expression.
    fn const_int(&self, e: &Expr) -> R<i64> {
        Ok(match e {
            Expr::Int(i) => *i,
            Expr::UInt(i) => *i as i64,
            Expr::Float(f) => *f as i64,
            Expr::Ident(n) => self
                .konst_of(n)
                .ok_or(format!("{n} is not a constant integer"))?,
            Expr::Unary("-", x) => -self.const_int(x)?,
            Expr::Unary("+", x) => self.const_int(x)?,
            Expr::Binary(op, a, b) => {
                let (a, b) = (self.const_int(a)?, self.const_int(b)?);
                match *op {
                    "+" => a + b,
                    "-" => a - b,
                    "*" => a * b,
                    "/" if b != 0 => a / b,
                    "%" if b != 0 => a % b,
                    "<<" => a << b,
                    ">>" => a >> b,
                    _ => return err("not a constant expression"),
                }
            }
            Expr::Call { name, args, .. }
                if (name == "int" || name == "uint") && args.len() == 1 =>
            {
                self.const_int(&args[0])?
            }
            _ => return err("not a constant expression"),
        })
    }

    // ---- Instructions --------------------------------------------------

    fn inst(&mut self, inst: Inst, ty: TypeId) -> V {
        self.f.push(inst, ty, true)
    }

    fn ext(&mut self, v: V, lane: u32) -> V {
        let i = self.b.i32(lane as i32);
        let float = self.b.float();
        // The element type is fixed up below by the caller's knowledge;
        // extracting from an unknown vector type, assume float.
        self.inst(
            Inst::ExtractElement {
                vector: v.0,
                index: i.0,
            },
            float,
        )
    }

    fn ext_ty(&mut self, v: V, lane: u32, elem: TypeId) -> V {
        let i = self.b.i32(lane as i32);
        self.inst(
            Inst::ExtractElement {
                vector: v.0,
                index: i.0,
            },
            elem,
        )
    }

    fn ins(&mut self, v: V, e: V, lane: u32, vt: TypeId) -> V {
        let i = self.b.i32(lane as i32);
        self.inst(
            Inst::InsertElement {
                vector: v.0,
                element: e.0,
                index: i.0,
            },
            vt,
        )
    }

    fn ir(&mut self, t: &Ty) -> TypeId {
        ir_ty(self.b, t)
    }

    fn scalar_ir(&mut self, b: Base) -> TypeId {
        match b {
            Base::Float => self.b.float(),
            Base::Bool => self.b.int(1),
            _ => self.b.int(32),
        }
    }

    /// The lanes of a scalar or vector value.
    fn lanes(&mut self, tv: &TV) -> R<Vec<V>> {
        let Ty::V(b, n) = tv.ty else {
            return err(format!(
                "expected a scalar or vector, not {}",
                self.tn(&tv.ty)
            ));
        };
        let Val::S(v) = tv.v else {
            return err("bad value");
        };
        if n == 1 {
            return Ok(vec![v]);
        }
        let et = self.scalar_ir(b);
        Ok((0..n as u32).map(|k| self.ext_ty(v, k, et)).collect())
    }

    /// Every scalar of a value, in order (columns for matrices).
    fn scalars(&mut self, tv: &TV) -> R<Vec<(V, Base)>> {
        Ok(match (&tv.ty, &tv.v) {
            (Ty::V(b, _), _) => {
                let b = *b;
                self.lanes(tv)?.into_iter().map(|v| (v, b)).collect()
            }
            (Ty::Mat(_, r), Val::M(cols)) => {
                let mut out = Vec::new();
                for c in cols.clone() {
                    let lanes = self.lanes(&TV {
                        ty: Ty::vec(*r),
                        v: Val::S(c),
                    })?;
                    out.extend(lanes.into_iter().map(|v| (v, Base::Float)));
                }
                out
            }
            (Ty::Array(..), Val::C(items)) | (Ty::Struct(_), Val::C(items)) => {
                let tys: Vec<Ty> = match &tv.ty {
                    Ty::Array(t2, n) => vec![(**t2).clone(); *n as usize],
                    Ty::Struct(s) => self.structs[*s]
                        .fields
                        .iter()
                        .map(|f| f.1.clone())
                        .collect(),
                    _ => unreachable!(),
                };
                let mut out = Vec::new();
                for (ty, v) in tys.into_iter().zip(items.clone()) {
                    out.extend(self.scalars(&TV { ty, v })?);
                }
                out
            }
            _ => return err("value has no components"),
        })
    }

    fn build_vec(&mut self, b: Base, comps: &[(V, Base)]) -> V {
        let comps: Vec<V> = comps
            .iter()
            .map(|&(v, from)| self.convert_scalar(v, from, b))
            .collect();
        if comps.len() == 1 {
            return comps[0];
        }
        let et = self.scalar_ir(b);
        let vt = self.b.vector(comps.len() as u32, et);
        let mut acc = self.b.undef(vt);
        for (k, c) in comps.iter().enumerate() {
            acc = self.ins(acc, *c, k as u32, vt);
        }
        acc
    }

    fn splat(&mut self, v: V, b: Base, n: u8) -> V {
        if n == 1 {
            return v;
        }
        let et = self.scalar_ir(b);
        let vt = self.b.vector(n as u32, et);
        let mut acc = self.b.undef(vt);
        for k in 0..n {
            acc = self.ins(acc, v, k as u32, vt);
        }
        acc
    }

    fn shuffle(&mut self, v: V, b: Base, lanes: &[u8]) -> V {
        let et = self.scalar_ir(b);
        if lanes.len() == 1 {
            return self.ext_ty(v, lanes[0] as u32, et);
        }
        let vt = self.b.vector(lanes.len() as u32, et);
        let i32t = self.b.int(32);
        let mt = self.b.vector(lanes.len() as u32, i32t);
        let mask = self.b.data(mt, lanes.iter().map(|&l| l as u64).collect());
        self.inst(
            Inst::Shuffle {
                a: v.0,
                b: v.0,
                mask: mask.0,
            },
            vt,
        )
    }

    fn convert_scalar(&mut self, v: V, from: Base, to: Base) -> V {
        self.convert_v(v, from, to, 1)
    }

    /// Converts a scalar or vector of `n` lanes between bases.
    fn convert_v(&mut self, v: V, from: Base, to: Base, n: u8) -> V {
        if from == to
            || matches!(
                (from, to),
                (Base::Int, Base::UInt) | (Base::UInt, Base::Int)
            )
        {
            return v;
        }
        let to_et = self.scalar_ir(to);
        let tt = self.b.vector(n as u32, to_et);
        let cast = |s: &mut Self, op| {
            s.inst(
                Inst::Cast {
                    op,
                    value: v.0,
                    to: tt,
                },
                tt,
            )
        };
        match (from, to) {
            (Base::Float, Base::Int) => cast(self, CastOp::FpToSi),
            (Base::Float, Base::UInt) => cast(self, CastOp::FpToUi),
            (Base::Int, Base::Float) => cast(self, CastOp::SiToFp),
            (Base::UInt, Base::Float) => cast(self, CastOp::UiToFp),
            (Base::Bool, _) => {
                let one = if to == Base::Float {
                    self.b.f32(1.0)
                } else {
                    self.b.i32(1)
                };
                let zero = if to == Base::Float {
                    self.b.f32(0.0)
                } else {
                    self.b.i32(0)
                };
                let one = self.splat(one, to, n);
                let zero = self.splat(zero, to, n);
                self.inst(
                    Inst::Select {
                        cond: v.0,
                        then: one.0,
                        other: zero.0,
                    },
                    tt,
                )
            }
            (_, Base::Bool) => {
                let zero = if from == Base::Float {
                    self.b.f32(0.0)
                } else {
                    self.b.i32(0)
                };
                let zero = self.splat(zero, from, n);
                let p = if from == Base::Float {
                    pred::UNE
                } else {
                    pred::NE
                };
                self.inst(
                    Inst::Cmp {
                        pred: Pred(p),
                        lhs: v.0,
                        rhs: zero.0,
                    },
                    tt,
                )
            }
            _ => v,
        }
    }

    fn convert(&mut self, tv: TV, to: Base) -> R<TV> {
        match tv.ty {
            Ty::V(b, n) => {
                let Val::S(v) = tv.v else {
                    return err("bad value");
                };
                Ok(TV {
                    ty: Ty::V(to, n),
                    v: Val::S(self.convert_v(v, b, to, n)),
                })
            }
            _ if to == Base::Float && matches!(tv.ty, Ty::Mat(..)) => Ok(tv),
            _ => err("can't convert this value"),
        }
    }

    /// Makes `tv` the type `want` where GLSL implementations let it:
    /// integer literals and values become floats.
    fn coerce(&mut self, tv: TV, want: &Ty) -> R<TV> {
        if &tv.ty == want {
            return Ok(tv);
        }
        match (&tv.ty, want) {
            (Ty::V(b, n), Ty::V(wb, wn)) if n == wn && b != wb => self.convert(tv, *wb),
            (Ty::V(b, 1), Ty::V(wb, wn)) if *wn > 1 => {
                let tv = if b != wb { self.convert(tv, *wb)? } else { tv };
                let Val::S(v) = tv.v else {
                    return err("bad value");
                };
                Ok(TV {
                    ty: want.clone(),
                    v: Val::S(self.splat(v, *wb, *wn)),
                })
            }
            _ => err(format!(
                "can't use a {} as a {}",
                self.tn(&tv.ty),
                self.tn(want)
            )),
        }
    }

    fn tn(&self, t: &Ty) -> String {
        t.name(&self.structs)
    }

    fn call_intrinsic(&mut self, name: &str, ret: TypeId, args: &[V], arg_tys: Vec<TypeId>) -> V {
        let f = self.b.declare(name, ret, arg_tys);
        let void = self.void;
        let has = ret != void;
        self.f.push(
            Inst::Call {
                callee: f.0,
                args: args.iter().map(|a| a.0).collect(),
            },
            ret,
            has,
        )
    }

    // ---- Memory --------------------------------------------------------

    fn alloca(&mut self, ty: &Ty) -> V {
        let words = (ty.size(&self.structs) / 4).max(1);
        let i32t = self.b.int(32);
        let at = self.b.ty(Type::Array(words as u64, i32t));
        let p = self.b.ptr(0);
        self.f.push_prologue(Inst::Alloca { allocated: at }, p)
    }

    fn addr(&mut self, base: V, off: u32, dynamic: Option<V>) -> V {
        if off == 0 && dynamic.is_none() {
            return base;
        }
        let i64t = self.b.int(64);
        let mut o = self.b.i64(off as i64);
        if let Some(d) = dynamic {
            o = if off == 0 {
                d
            } else {
                self.inst(
                    Inst::Bin {
                        op: BinOp::Add,
                        lhs: d.0,
                        rhs: o.0,
                    },
                    i64t,
                )
            };
        }
        let i8t = self.b.int(8);
        let p = self.b.ptr(0);
        self.inst(
            Inst::Gep {
                source: i8t,
                pointer: base.0,
                indices: vec![o.0],
            },
            p,
        )
    }

    fn load_mem(&mut self, base: V, off: u32, dynamic: Option<V>, ty: &Ty) -> R<Val> {
        Ok(match ty {
            Ty::V(b, n) => {
                let p = self.addr(base, off, dynamic);
                let mt = mem_ty(self.b, *b, *n);
                let v = self.inst(Inst::Load { pointer: p.0 }, mt);
                if *b == Base::Bool {
                    Val::S(self.convert_v(v, Base::Int, Base::Bool, *n))
                } else {
                    Val::S(v)
                }
            }
            Ty::Mat(c, r) => {
                let mut cols = Vec::new();
                for k in 0..*c as u32 {
                    let Val::S(col) = self.load_mem(base, off + k * SLOT, dynamic, &Ty::vec(*r))?
                    else {
                        unreachable!()
                    };
                    cols.push(col);
                }
                Val::M(cols)
            }
            Ty::Array(t, n) => {
                let es = t.size(&self.structs);
                let mut items = Vec::new();
                for k in 0..*n {
                    items.push(self.load_mem(base, off + k * es, dynamic, t)?);
                }
                Val::C(items)
            }
            Ty::Struct(s) => {
                let fields = self.structs[*s].fields.clone();
                let mut items = Vec::new();
                let mut o = off;
                for (_, ft) in fields {
                    items.push(self.load_mem(base, o, dynamic, &ft)?);
                    o += ft.size(&self.structs);
                }
                Val::C(items)
            }
            other => return err(format!("can't load a {}", self.tn(other))),
        })
    }

    fn store_mem(&mut self, base: V, off: u32, dynamic: Option<V>, ty: &Ty, v: &Val) -> R<()> {
        match (ty, v) {
            (Ty::V(b, n), Val::S(x)) => {
                let x = if *b == Base::Bool {
                    self.convert_v(*x, Base::Bool, Base::Int, *n)
                } else {
                    *x
                };
                let p = self.addr(base, off, dynamic);
                let void = self.void;
                self.f.push(
                    Inst::Store {
                        pointer: p.0,
                        value: x.0,
                    },
                    void,
                    false,
                );
            }
            (Ty::Mat(_, r), Val::M(cols)) => {
                for (k, c) in cols.iter().enumerate() {
                    self.store_mem(
                        base,
                        off + k as u32 * SLOT,
                        dynamic,
                        &Ty::vec(*r),
                        &Val::S(*c),
                    )?;
                }
            }
            (Ty::Array(t, _), Val::C(items)) => {
                let es = t.size(&self.structs);
                for (k, it) in items.iter().enumerate() {
                    self.store_mem(base, off + k as u32 * es, dynamic, t, it)?;
                }
            }
            (Ty::Struct(s), Val::C(items)) => {
                let fields = self.structs[*s].fields.clone();
                let mut o = off;
                for ((_, ft), it) in fields.iter().zip(items) {
                    self.store_mem(base, o, dynamic, ft, it)?;
                    o += ft.size(&self.structs);
                }
            }
            _ => return err("can't store this value"),
        }
        Ok(())
    }

    fn load(&mut self, p: &Place) -> R<TV> {
        Ok(match p {
            Place::Mem {
                base,
                off,
                dynamic,
                ty,
                uniform,
                ..
            } => {
                if *uniform && dynamic.is_none() && !matches!(ty, Ty::Array(..) | Ty::Struct(_)) {
                    let key = (*off, format!("{ty:?}"));
                    if let Some(v) = self.uniform_cache.get(&key) {
                        return Ok(TV {
                            ty: ty.clone(),
                            v: v.clone(),
                        });
                    }
                    // Load it once, in the prologue, for every block.
                    let saved = self.f.cur;
                    let saved_done = self.f.terminated();
                    let _ = saved_done;
                    let v = self.load_prologue(*base, *off, ty)?;
                    self.f.cur = saved;
                    self.uniform_cache.insert(key, v.clone());
                    return Ok(TV { ty: ty.clone(), v });
                }
                TV {
                    ty: ty.clone(),
                    v: self.load_mem(*base, *off, *dynamic, ty)?,
                }
            }
            Place::Swizzle(inner, lanes, ty) => {
                let base = self.load(inner)?;
                let Val::S(v) = base.v else {
                    return err("swizzle of a non-vector");
                };
                let b = base.ty.base().unwrap();
                TV {
                    ty: ty.clone(),
                    v: Val::S(self.shuffle(v, b, lanes)),
                }
            }
            Place::Lane(inner, index, ty) => {
                let base = self.load(inner)?;
                let Val::S(v) = base.v else {
                    return err("index of a non-vector");
                };
                let et = self.ir(ty);
                TV {
                    ty: ty.clone(),
                    v: Val::S(self.inst(
                        Inst::ExtractElement {
                            vector: v.0,
                            index: index.0,
                        },
                        et,
                    )),
                }
            }
            Place::Val(tv) => tv.clone(),
        })
    }

    /// Loads a uniform in the prologue block.
    fn load_prologue(&mut self, base: V, off: u32, ty: &Ty) -> R<Val> {
        match ty {
            Ty::V(b, n) => {
                let p = if off == 0 {
                    base
                } else {
                    let o = self.b.i64(off as i64);
                    let i8t = self.b.int(8);
                    let pt = self.b.ptr(0);
                    self.f.push_prologue(
                        Inst::Gep {
                            source: i8t,
                            pointer: base.0,
                            indices: vec![o.0],
                        },
                        pt,
                    )
                };
                let mt = mem_ty(self.b, *b, *n);
                let v = self.f.push_prologue(Inst::Load { pointer: p.0 }, mt);
                if *b == Base::Bool {
                    let zero = self.b.i32(0);
                    let zero = self.splat_prologue(zero, *n);
                    let bt = mem_bool(self.b, *n);
                    Ok(Val::S(self.f.push_prologue(
                        Inst::Cmp {
                            pred: Pred(pred::NE),
                            lhs: v.0,
                            rhs: zero.0,
                        },
                        bt,
                    )))
                } else {
                    Ok(Val::S(v))
                }
            }
            Ty::Mat(c, r) => {
                let mut cols = Vec::new();
                for k in 0..*c as u32 {
                    let Val::S(v) = self.load_prologue(base, off + k * SLOT, &Ty::vec(*r))? else {
                        unreachable!()
                    };
                    cols.push(v);
                }
                Ok(Val::M(cols))
            }
            _ => err("prologue load"),
        }
    }

    fn splat_prologue(&mut self, v: V, n: u8) -> V {
        if n == 1 {
            return v;
        }
        let i32t = self.b.int(32);
        let vt = self.b.vector(n as u32, i32t);
        let bits = vec![0u64; n as usize];
        let _ = v;
        self.b.data(vt, bits)
    }

    fn store(&mut self, p: &Place, tv: TV) -> R<()> {
        let tv = self.coerce(tv, p.ty())?;
        match p {
            Place::Mem {
                base,
                off,
                dynamic,
                ty,
                writable,
                ..
            } => {
                if !writable {
                    return err("assignment to a read-only variable");
                }
                self.store_mem(*base, *off, *dynamic, ty, &tv.v)
            }
            Place::Swizzle(inner, lanes, _) => {
                let cur = self.load(inner)?;
                let Ty::V(b, n) = cur.ty else {
                    return err("swizzle");
                };
                let Val::S(mut v) = cur.v else {
                    return err("swizzle");
                };
                let src = self.lanes(&tv)?;
                let et = self.scalar_ir(b);
                let vt = self.b.vector(n as u32, et);
                for (k, &l) in lanes.iter().enumerate() {
                    v = self.ins(v, src[k], l as u32, vt);
                }
                self.store(
                    inner,
                    TV {
                        ty: cur.ty,
                        v: Val::S(v),
                    },
                )
            }
            Place::Lane(inner, index, _) => {
                let cur = self.load(inner)?;
                let Val::S(v) = cur.v else {
                    return err("index");
                };
                let Val::S(x) = tv.v else {
                    return err("index");
                };
                let vt = self.ir(&cur.ty);
                let nv = self.inst(
                    Inst::InsertElement {
                        vector: v.0,
                        element: x.0,
                        index: index.0,
                    },
                    vt,
                );
                self.store(
                    inner,
                    TV {
                        ty: cur.ty,
                        v: Val::S(nv),
                    },
                )
            }
            Place::Val(_) => err("assignment to something that isn't a variable"),
        }
    }

    /// Puts a value in a fresh variable, so it can be indexed.
    fn spill(&mut self, tv: &TV) -> R<Place> {
        let p = self.alloca(&tv.ty);
        self.store_mem(p, 0, None, &tv.ty, &tv.v)?;
        Ok(Place::Mem {
            base: p,
            off: 0,
            dynamic: None,
            ty: tv.ty.clone(),
            writable: true,
            uniform: false,
        })
    }

    // ---- Declarations --------------------------------------------------

    fn global_decl(&mut self, d: &'a Decl) -> R<()> {
        let base = self.resolve_type(&d.ty)?;
        let base = self.array_of(base, d.ty_array.as_ref())?;
        match d.storage {
            Storage::Uniform => {
                // Where the program put this stage's own declarations.
                for var in &d.vars {
                    let ty = self.var_type(&base, var)?;
                    let Some(u) = self
                        .uniform_vars
                        .iter()
                        .find(|u| u.name == var.name)
                        .cloned()
                    else {
                        return err(format!("uniform {} has no place", var.name));
                    };
                    if let Some(slot) = u.sampler {
                        let v = match &ty {
                            Ty::Array(_, n) => {
                                Val::C((0..*n).map(|k| Val::Sampler(slot + k)).collect())
                            }
                            _ => Val::Sampler(slot),
                        };
                        self.define(&var.name, Sym::Val(TV { ty, v }));
                    } else {
                        let base = self.uniform_arg;
                        self.define(
                            &var.name,
                            Sym::Mem {
                                base,
                                off: u.offset,
                                ty,
                                writable: false,
                                uniform: true,
                                konst: None,
                            },
                        );
                    }
                }
                return Ok(());
            }
            Storage::Attribute | Storage::Varying => return Ok(()),
            Storage::In => return Ok(()),
            Storage::Out => {
                // ES 3.00 outputs: vertex varyings were made from the
                // interface; a fragment shader's goes to the render target.
                if self.stage == Stage::Fragment {
                    for v in &d.vars {
                        let ty = self.var_type(&base, v)?;
                        let ptr = self.alloca(&ty);
                        self.outputs.push(("__color_out".into(), ptr, ty.clone()));
                        self.define(
                            &v.name,
                            Sym::Mem {
                                base: ptr,
                                off: 0,
                                ty,
                                writable: true,
                                uniform: false,
                                konst: None,
                            },
                        );
                    }
                }
                return Ok(());
            }
            _ => {}
        }
        self.local_decl(d)
    }

    fn var_type(&mut self, base: &Ty, v: &super::parse::Declarator) -> R<Ty> {
        Ok(match &v.array {
            None => base.clone(),
            Some(Some(e)) => self.array_of(base.clone(), Some(e))?,
            Some(None) => match &v.init {
                Some(Expr::Call { args, .. }) => {
                    Ty::Array(Box::new(base.clone()), args.len() as u32)
                }
                _ => return err("unsized array"),
            },
        })
    }

    fn local_decl(&mut self, d: &Decl) -> R<()> {
        let base = self.resolve_type(&d.ty)?;
        let base = self.array_of(base, d.ty_array.as_ref())?;
        for v in &d.vars {
            let ty = self.var_type(&base, v)?;
            let init = match &v.init {
                Some(e) => Some(self.expr(e)?),
                None => None,
            };
            let konst = if d.storage == Storage::Const && matches!(ty, Ty::V(_, 1)) {
                v.init.as_ref().and_then(|e| self.const_int(e).ok())
            } else {
                None
            };
            // A constant that is a single value needs no memory.
            if d.storage == Storage::Const {
                if let Some(tv) = &init {
                    let tv = self.coerce(tv.clone(), &ty)?;
                    if !matches!(ty, Ty::Array(..) | Ty::Struct(_)) {
                        self.define(&v.name, Sym::Val(tv));
                        if let Some(k) = konst {
                            self.konsts_insert(&v.name, k);
                        }
                        continue;
                    }
                }
            }
            let p = self.alloca(&ty);
            if let Some(tv) = init {
                let place = Place::Mem {
                    base: p,
                    off: 0,
                    dynamic: None,
                    ty: ty.clone(),
                    writable: true,
                    uniform: false,
                };
                self.store(&place, tv)?;
            }
            self.define(
                &v.name,
                Sym::Mem {
                    base: p,
                    off: 0,
                    ty,
                    writable: true,
                    uniform: false,
                    konst,
                },
            );
        }
        Ok(())
    }

    // ---- Statements ----------------------------------------------------

    fn block(&mut self, stmts: &[Stmt]) -> R<()> {
        self.scopes.push(HashMap::new());
        let r = stmts.iter().try_for_each(|s| self.stmt(s));
        self.scopes.pop();
        r
    }

    fn stmt(&mut self, s: &Stmt) -> R<()> {
        let void = self.void;
        match s {
            Stmt::Empty | Stmt::Case(_) | Stmt::Default => {}
            Stmt::Decl(d) => {
                if matches!(d.ty, TypeSpec::Struct(_)) {
                    register_struct(&d.ty, &mut self.structs)?;
                }
                self.local_decl(d).map_err(|e| format!("{}: {e}", d.line))?
            }
            Stmt::Expr(e, line) => {
                self.expr(e).map_err(|x| format!("{line}: {x}"))?;
            }
            Stmt::Block(b) => self.block(b)?,
            Stmt::If(c, t, e) => {
                let c = self.cond(c)?;
                let then = self.f.new_block();
                let other = self.f.new_block();
                let merge = if e.is_some() {
                    self.f.new_block()
                } else {
                    other
                };
                self.f.cond_br(c, then, other, void);
                self.f.switch_to(then);
                self.scoped(t)?;
                self.f.br(merge, void);
                if let Some(e) = e {
                    self.f.switch_to(other);
                    self.scoped(e)?;
                    self.f.br(merge, void);
                }
                self.f.switch_to(merge);
            }
            Stmt::For(init, cond, step, body) => {
                self.scopes.push(HashMap::new());
                if let Some(i) = init {
                    self.stmt(i)?;
                }
                let header = self.f.new_block();
                let body_b = self.f.new_block();
                let cont = self.f.new_block();
                let exit = self.f.new_block();
                self.f.br(header, void);
                self.f.switch_to(header);
                match cond {
                    Some(c) => {
                        let c = self.cond(c)?;
                        self.f.cond_br(c, body_b, exit, void);
                    }
                    None => self.f.br(body_b, void),
                }
                self.f.switch_to(body_b);
                self.loops.push((cont, exit));
                self.scoped(body)?;
                self.loops.pop();
                self.f.br(cont, void);
                self.f.switch_to(cont);
                if let Some(st) = step {
                    self.expr(st)?;
                }
                self.f.br(header, void);
                self.f.switch_to(exit);
                self.scopes.pop();
            }
            Stmt::While(c, body) => {
                let header = self.f.new_block();
                let body_b = self.f.new_block();
                let exit = self.f.new_block();
                self.f.br(header, void);
                self.f.switch_to(header);
                let c = self.cond(c)?;
                self.f.cond_br(c, body_b, exit, void);
                self.f.switch_to(body_b);
                self.loops.push((header, exit));
                self.scoped(body)?;
                self.loops.pop();
                self.f.br(header, void);
                self.f.switch_to(exit);
            }
            Stmt::DoWhile(body, c) => {
                let body_b = self.f.new_block();
                let cont = self.f.new_block();
                let exit = self.f.new_block();
                self.f.br(body_b, void);
                self.f.switch_to(body_b);
                self.loops.push((cont, exit));
                self.scoped(body)?;
                self.loops.pop();
                self.f.br(cont, void);
                self.f.switch_to(cont);
                let c = self.cond(c)?;
                self.f.cond_br(c, body_b, exit, void);
                self.f.switch_to(exit);
            }
            Stmt::Switch(sel, body) => self.switch(sel, body)?,
            Stmt::Break => {
                let (_, exit) = *self.loops.last().ok_or("break outside a loop")?;
                self.f.br(exit, void);
            }
            Stmt::Continue => {
                let (cont, _) = *self.loops.last().ok_or("continue outside a loop")?;
                if cont == usize::MAX {
                    return err("continue in a switch");
                }
                self.f.br(cont, void);
            }
            Stmt::Return(e, line) => {
                let (exit, slot) = self
                    .rets
                    .last()
                    .cloned()
                    .ok_or("return outside a function")?;
                if let (Some(e), Some((p, ty))) = (e, slot) {
                    let v = self.expr(e).map_err(|x| format!("{line}: {x}"))?;
                    let place = Place::Mem {
                        base: p,
                        off: 0,
                        dynamic: None,
                        ty,
                        writable: true,
                        uniform: false,
                    };
                    self.store(&place, v)?;
                } else if let Some(e) = e {
                    self.expr(e)?;
                }
                self.f.br(exit, void);
            }
            Stmt::Discard => {
                if self.stage != Stage::Fragment {
                    return err("discard outside a fragment shader");
                }
                self.call_intrinsic("air.discard_fragment", void, &[], vec![]);
                let exit = self.exit;
                self.f.br(exit, void);
            }
        }
        Ok(())
    }

    fn scoped(&mut self, s: &Stmt) -> R<()> {
        self.scopes.push(HashMap::new());
        let r = self.stmt(s);
        self.scopes.pop();
        r
    }

    fn switch(&mut self, sel: &Expr, body: &[Stmt]) -> R<()> {
        let void = self.void;
        let sel = self.expr(sel)?;
        let Val::S(sv) = sel.v else {
            return err("switch needs an integer");
        };
        // A block for each label, in order; bodies fall through.
        let exit = self.f.new_block();
        let mut labels: Vec<(Option<i64>, usize)> = Vec::new();
        for s in body {
            match s {
                Stmt::Case(e) => {
                    let v = self.const_int(e)?;
                    labels.push((Some(v), self.f.new_block()));
                }
                Stmt::Default => labels.push((None, self.f.new_block())),
                _ => {}
            }
        }
        let default = labels
            .iter()
            .find(|l| l.0.is_none())
            .map(|l| l.1)
            .unwrap_or(exit);
        // Dispatch with a chain of comparisons.
        let i1 = self.b.int(1);
        for (v, b) in labels.iter().filter(|l| l.0.is_some()) {
            let c = self.b.i32(v.unwrap() as i32);
            let eq = self.inst(
                Inst::Cmp {
                    pred: Pred(pred::EQ),
                    lhs: sv.0,
                    rhs: c.0,
                },
                i1,
            );
            let next = self.f.new_block();
            self.f.cond_br(eq, *b, next, void);
            self.f.switch_to(next);
        }
        self.f.br(default, void);
        let outer_cont = self.loops.last().map(|l| l.0).unwrap_or(usize::MAX);
        self.loops.push((outer_cont, exit));
        self.scopes.push(HashMap::new());
        let mut li = 0;
        // Nothing reaches code before the first label.
        let dead = self.f.new_block();
        self.f.switch_to(dead);
        for s in body {
            match s {
                Stmt::Case(_) | Stmt::Default => {
                    let b = labels[li].1;
                    li += 1;
                    self.f.br(b, void);
                    self.f.switch_to(b);
                }
                other => self.stmt(other)?,
            }
        }
        self.scopes.pop();
        self.loops.pop();
        self.f.br(exit, void);
        self.f.switch_to(exit);
        Ok(())
    }

    fn cond(&mut self, e: &Expr) -> R<V> {
        let tv = self.expr(e)?;
        let tv = if tv.ty == Ty::BOOL {
            tv
        } else {
            self.convert(tv, Base::Bool)?
        };
        match tv.v {
            Val::S(v) => Ok(v),
            _ => err("condition must be a bool"),
        }
    }

    // ---- Expressions ---------------------------------------------------

    fn place(&mut self, e: &Expr) -> R<Place> {
        match e {
            Expr::Ident(n) => match self.lookup(n).cloned() {
                Some(Sym::Mem {
                    base,
                    off,
                    ty,
                    writable,
                    uniform,
                    ..
                }) => {
                    if self.stage == Stage::Vertex && n == "gl_PointSize" {
                        self.writes_point_size = true;
                    }
                    if n == "gl_FragDepth" || n == "gl_FragDepthEXT" {
                        self.writes_depth = true;
                    }
                    Ok(Place::Mem {
                        base,
                        off,
                        dynamic: None,
                        ty,
                        writable,
                        uniform,
                    })
                }
                Some(Sym::Val(tv)) => Ok(Place::Val(tv)),
                None => err(format!("undeclared identifier {n}")),
            },
            Expr::Field(b, field) => {
                let p = self.place(b)?;
                self.field(p, field)
            }
            Expr::Index(b, i) => {
                let p = self.place(b)?;
                self.index(p, i)
            }
            other => Ok(Place::Val(self.expr(other)?)),
        }
    }

    fn field(&mut self, p: Place, field: &str) -> R<Place> {
        let ty = p.ty().clone();
        match &ty {
            Ty::Struct(s) => {
                let idx = self.structs[*s]
                    .fields
                    .iter()
                    .position(|f| f.0 == field)
                    .ok_or(format!("no field {field}"))?;
                let fty = self.structs[*s].fields[idx].1.clone();
                let foff = ty.field_offset(&self.structs, idx);
                match p {
                    Place::Mem {
                        base,
                        off,
                        dynamic,
                        writable,
                        uniform,
                        ..
                    } => Ok(Place::Mem {
                        base,
                        off: off + foff,
                        dynamic,
                        ty: fty,
                        writable,
                        uniform,
                    }),
                    Place::Val(tv) => {
                        let Val::C(items) = tv.v else {
                            return err("bad struct");
                        };
                        Ok(Place::Val(TV {
                            ty: fty,
                            v: items[idx].clone(),
                        }))
                    }
                    _ => err("field of a swizzle"),
                }
            }
            Ty::V(b, n) => {
                let lanes = swizzle(field, *n)?;
                let rty = Ty::V(*b, lanes.len() as u8);
                match p {
                    Place::Swizzle(inner, prev, _) => {
                        let lanes = lanes.iter().map(|&l| prev[l as usize]).collect();
                        Ok(Place::Swizzle(inner, lanes, rty))
                    }
                    p => Ok(Place::Swizzle(Box::new(p), lanes, rty)),
                }
            }
            _ => err(format!("{} has no field {field}", self.tn(&ty))),
        }
    }

    fn index(&mut self, p: Place, i: &Expr) -> R<Place> {
        let ty = p.ty().clone();
        let konst = self.const_int(i).ok();
        let (elem, stride) = match &ty {
            Ty::Array(t, _) => ((**t).clone(), t.size(&self.structs)),
            Ty::Mat(_, r) => (Ty::vec(*r), SLOT),
            Ty::V(b, _) => {
                let et = Ty::V(*b, 1);
                return match konst {
                    Some(k) => match p {
                        Place::Swizzle(inner, prev, _) => {
                            Ok(Place::Swizzle(inner, vec![prev[k as usize]], et))
                        }
                        p => Ok(Place::Swizzle(Box::new(p), vec![k as u8], et)),
                    },
                    None => {
                        let iv = self.expr(i)?;
                        let iv = self.coerce(iv, &Ty::INT)?;
                        let Val::S(iv) = iv.v else {
                            return err("index");
                        };
                        Ok(Place::Lane(Box::new(p), iv, et))
                    }
                };
            }
            _ => return err(format!("can't index a {}", self.tn(&ty))),
        };
        // Samplers in arrays have fixed slots.
        if let (Place::Val(tv), Some(k)) = (&p, konst) {
            return match &tv.v {
                Val::C(items) => Ok(Place::Val(TV {
                    ty: elem,
                    v: items.get(k as usize).cloned().ok_or("index out of range")?,
                })),
                Val::M(cols) => Ok(Place::Val(TV {
                    ty: elem,
                    v: Val::S(*cols.get(k as usize).ok_or("index out of range")?),
                })),
                _ => err("bad index"),
            };
        }
        let p = match p {
            Place::Val(tv) => self.spill(&tv)?,
            p => p,
        };
        match p {
            Place::Mem {
                base,
                off,
                dynamic,
                writable,
                uniform,
                ..
            } => {
                if let Some(k) = konst {
                    return Ok(Place::Mem {
                        base,
                        off: off + k as u32 * stride,
                        dynamic,
                        ty: elem,
                        writable,
                        uniform,
                    });
                }
                let iv = self.expr(i)?;
                let iv = self.coerce(iv, &Ty::INT)?;
                let Val::S(iv) = iv.v else {
                    return err("index");
                };
                let i64t = self.b.int(64);
                let wide = self.inst(
                    Inst::Cast {
                        op: CastOp::SExt,
                        value: iv.0,
                        to: i64t,
                    },
                    i64t,
                );
                let s = self.b.i64(stride as i64);
                let mut d = self.inst(
                    Inst::Bin {
                        op: BinOp::Mul,
                        lhs: wide.0,
                        rhs: s.0,
                    },
                    i64t,
                );
                if let Some(prev) = dynamic {
                    d = self.inst(
                        Inst::Bin {
                            op: BinOp::Add,
                            lhs: prev.0,
                            rhs: d.0,
                        },
                        i64t,
                    );
                }
                Ok(Place::Mem {
                    base,
                    off,
                    dynamic: Some(d),
                    ty: elem,
                    writable,
                    uniform: false,
                })
            }
            _ => err("index of a swizzle"),
        }
    }

    fn expr(&mut self, e: &Expr) -> R<TV> {
        match e {
            Expr::Int(i) => Ok(TV {
                ty: Ty::INT,
                v: Val::S(self.b.i32(*i as i32)),
            }),
            Expr::UInt(i) => Ok(TV {
                ty: Ty::V(Base::UInt, 1),
                v: Val::S(self.b.i32(*i as i32)),
            }),
            Expr::Float(f) => Ok(TV {
                ty: Ty::FLOAT,
                v: Val::S(self.b.f32(*f)),
            }),
            Expr::Bool(b) => Ok(TV {
                ty: Ty::BOOL,
                v: Val::S(self.b.bool(*b)),
            }),
            Expr::Ident(_) | Expr::Field(..) | Expr::Index(..) => {
                let p = self.place(e)?;
                self.load(&p)
            }
            Expr::Comma(a, b) => {
                self.expr(a)?;
                self.expr(b)
            }
            Expr::Assign(op, l, r) => {
                let p = self.place(l)?;
                let rv = self.expr(r)?;
                let v = if *op == "=" {
                    rv
                } else {
                    let cur = self.load(&p)?;
                    let bop = &op[..op.len() - 1];
                    self.binary(bop, cur, rv)?
                };
                self.store(&p, v.clone())?;
                Ok(v)
            }
            Expr::PreInc(x, up) | Expr::PostInc(x, up) => {
                let p = self.place(x)?;
                let cur = self.load(&p)?;
                let one = match cur.ty.base() {
                    Some(Base::Float) => TV {
                        ty: Ty::FLOAT,
                        v: Val::S(self.b.f32(1.0)),
                    },
                    _ => TV {
                        ty: Ty::INT,
                        v: Val::S(self.b.i32(1)),
                    },
                };
                let nv = self.binary(if *up { "+" } else { "-" }, cur.clone(), one)?;
                self.store(&p, nv.clone())?;
                Ok(if matches!(e, Expr::PreInc(..)) {
                    nv
                } else {
                    cur
                })
            }
            Expr::Unary(op, x) => {
                let v = self.expr(x)?;
                self.unary(op, v)
            }
            Expr::Binary(op, a, b) => {
                if (*op == "&&" || *op == "||") && !pure(b) {
                    return self.short_circuit(op, a, b);
                }
                let a = self.expr(a)?;
                let b = self.expr(b)?;
                self.binary(op, a, b)
            }
            Expr::Ternary(c, a, b) => {
                if pure(a) && pure(b) {
                    let c = self.cond(c)?;
                    let a = self.expr(a)?;
                    let b = self.expr(b)?;
                    let b = self.coerce(b, &a.ty.clone())?;
                    return self.select(c, a, b);
                }
                let c = self.cond(c)?;
                let void = self.void;
                let tb = self.f.new_block();
                let eb = self.f.new_block();
                let mb = self.f.new_block();
                self.f.cond_br(c, tb, eb, void);
                self.f.switch_to(tb);
                let av = self.expr(a)?;
                let slot = self.alloca(&av.ty);
                let place = Place::Mem {
                    base: slot,
                    off: 0,
                    dynamic: None,
                    ty: av.ty.clone(),
                    writable: true,
                    uniform: false,
                };
                self.store(&place, av)?;
                self.f.br(mb, void);
                self.f.switch_to(eb);
                let bv = self.expr(b)?;
                self.store(&place, bv)?;
                self.f.br(mb, void);
                self.f.switch_to(mb);
                self.load(&place)
            }
            Expr::Call { name, array, args } => self.call(name, array.as_ref(), args),
        }
    }

    fn short_circuit(&mut self, op: &str, a: &Expr, b: &Expr) -> R<TV> {
        let void = self.void;
        let av = self.cond(a)?;
        let slot = self.alloca(&Ty::BOOL);
        let place = Place::Mem {
            base: slot,
            off: 0,
            dynamic: None,
            ty: Ty::BOOL,
            writable: true,
            uniform: false,
        };
        self.store(
            &place,
            TV {
                ty: Ty::BOOL,
                v: Val::S(av),
            },
        )?;
        let rb = self.f.new_block();
        let mb = self.f.new_block();
        if op == "&&" {
            self.f.cond_br(av, rb, mb, void);
        } else {
            self.f.cond_br(av, mb, rb, void);
        }
        self.f.switch_to(rb);
        let bv = self.cond(b)?;
        self.store(
            &place,
            TV {
                ty: Ty::BOOL,
                v: Val::S(bv),
            },
        )?;
        self.f.br(mb, void);
        self.f.switch_to(mb);
        self.load(&place)
    }

    fn select(&mut self, c: V, a: TV, b: TV) -> R<TV> {
        let ty = a.ty.clone();
        let v = self.select_val(c, &ty, a.v, b.v)?;
        Ok(TV { ty, v })
    }

    fn select_val(&mut self, c: V, ty: &Ty, a: Val, b: Val) -> R<Val> {
        Ok(match (a, b) {
            (Val::S(x), Val::S(y)) => {
                let t = self.ir(ty);
                Val::S(self.inst(
                    Inst::Select {
                        cond: c.0,
                        then: x.0,
                        other: y.0,
                    },
                    t,
                ))
            }
            (Val::M(x), Val::M(y)) => {
                let Ty::Mat(_, r) = ty else {
                    return err("select");
                };
                let t = self.ir(&Ty::vec(*r));
                Val::M(
                    x.iter()
                        .zip(&y)
                        .map(|(p, q)| {
                            self.inst(
                                Inst::Select {
                                    cond: c.0,
                                    then: p.0,
                                    other: q.0,
                                },
                                t,
                            )
                        })
                        .collect(),
                )
            }
            (Val::C(x), Val::C(y)) => {
                let tys: Vec<Ty> = match ty {
                    Ty::Array(t, n) => vec![(**t).clone(); *n as usize],
                    Ty::Struct(s) => self.structs[*s]
                        .fields
                        .iter()
                        .map(|f| f.1.clone())
                        .collect(),
                    _ => return err("select"),
                };
                let mut out = Vec::new();
                for ((t, p), q) in tys.iter().zip(x).zip(y) {
                    out.push(self.select_val(c, t, p, q)?);
                }
                Val::C(out)
            }
            _ => return err("can't choose between these values"),
        })
    }

    fn unary(&mut self, op: &str, v: TV) -> R<TV> {
        match op {
            "+" => Ok(v),
            "-" => match (&v.ty, &v.v) {
                (Ty::V(Base::Float, _), Val::S(x)) => {
                    let t = self.ir(&v.ty);
                    Ok(TV {
                        ty: v.ty.clone(),
                        v: Val::S(self.inst(Inst::FNeg(x.0), t)),
                    })
                }
                (Ty::V(b @ (Base::Int | Base::UInt), n), Val::S(x)) => {
                    let z = self.b.i32(0);
                    let z = self.splat(z, *b, *n);
                    let t = self.ir(&v.ty);
                    Ok(TV {
                        ty: v.ty.clone(),
                        v: Val::S(self.inst(
                            Inst::Bin {
                                op: BinOp::Sub,
                                lhs: z.0,
                                rhs: x.0,
                            },
                            t,
                        )),
                    })
                }
                (Ty::Mat(_, r), Val::M(cols)) => {
                    let t = self.ir(&Ty::vec(*r));
                    let cols = cols.iter().map(|c| self.inst(Inst::FNeg(c.0), t)).collect();
                    Ok(TV {
                        ty: v.ty.clone(),
                        v: Val::M(cols),
                    })
                }
                _ => err("can't negate this"),
            },
            "!" => {
                let Val::S(x) = v.v else {
                    return err("! needs a bool");
                };
                let t = self.b.bool(true);
                let i1 = self.b.int(1);
                Ok(TV {
                    ty: Ty::BOOL,
                    v: Val::S(self.inst(
                        Inst::Bin {
                            op: BinOp::Xor,
                            lhs: x.0,
                            rhs: t.0,
                        },
                        i1,
                    )),
                })
            }
            "~" => {
                let (Ty::V(b, n), Val::S(x)) = (&v.ty, &v.v) else {
                    return err("~ needs an integer");
                };
                let m = self.b.i32(-1);
                let m = self.splat(m, *b, *n);
                let t = self.ir(&v.ty);
                Ok(TV {
                    ty: v.ty.clone(),
                    v: Val::S(self.inst(
                        Inst::Bin {
                            op: BinOp::Xor,
                            lhs: x.0,
                            rhs: m.0,
                        },
                        t,
                    )),
                })
            }
            _ => err(format!("unknown operator {op}")),
        }
    }

    /// Two values of one base, with scalars widened to the other's lanes.
    fn match_operands(&mut self, a: TV, b: TV) -> R<(TV, TV)> {
        let (ab, bb) = (a.ty.base(), b.ty.base());
        let (mut a, mut b) = (a, b);
        // Mixed int and float: make both float, as many compilers allow.
        if let (Some(x), Some(y)) = (ab, bb) {
            if x != y {
                if x == Base::Float && matches!(b.ty, Ty::V(..)) {
                    b = self.convert(b, Base::Float)?;
                } else if y == Base::Float && matches!(a.ty, Ty::V(..)) {
                    a = self.convert(a, Base::Float)?;
                }
            }
        }
        match (&a.ty, &b.ty) {
            (Ty::V(bs, 1), Ty::V(_, n)) if *n > 1 => {
                let Val::S(x) = a.v else { unreachable!() };
                let bs = *bs;
                let n = *n;
                a = TV {
                    ty: Ty::V(bs, n),
                    v: Val::S(self.splat(x, bs, n)),
                };
            }
            (Ty::V(_, n), Ty::V(bs, 1)) if *n > 1 => {
                let Val::S(x) = b.v else { unreachable!() };
                let bs = *bs;
                let n = *n;
                b = TV {
                    ty: Ty::V(bs, n),
                    v: Val::S(self.splat(x, bs, n)),
                };
            }
            _ => {}
        }
        Ok((a, b))
    }

    fn vbin(&mut self, op: BinOp, ty: &Ty, x: V, y: V) -> V {
        let t = self.ir(ty);
        self.inst(
            Inst::Bin {
                op,
                lhs: x.0,
                rhs: y.0,
            },
            t,
        )
    }

    fn binary(&mut self, op: &str, a: TV, b: TV) -> R<TV> {
        // Matrices.
        if matches!(a.ty, Ty::Mat(..)) || matches!(b.ty, Ty::Mat(..)) {
            return self.mat_binary(op, a, b);
        }
        match op {
            "&&" | "||" | "^^" => {
                let (Val::S(x), Val::S(y)) = (&a.v, &b.v) else {
                    return err("logical operators need bools");
                };
                let bop = match op {
                    "&&" => BinOp::And,
                    "||" => BinOp::Or,
                    _ => BinOp::Xor,
                };
                let i1 = self.b.int(1);
                return Ok(TV {
                    ty: Ty::BOOL,
                    v: Val::S(self.inst(
                        Inst::Bin {
                            op: bop,
                            lhs: x.0,
                            rhs: y.0,
                        },
                        i1,
                    )),
                });
            }
            "==" | "!=" => return self.equality(op == "==", a, b),
            _ => {}
        }
        let (a, b) = self.match_operands(a, b)?;
        let (Ty::V(base, n), Val::S(x), Val::S(y)) = (&a.ty, &a.v, &b.v) else {
            return err(format!("can't use {op} on these"));
        };
        if a.ty != b.ty {
            return err(format!(
                "{op} on a {} and a {}",
                self.tn(&a.ty),
                self.tn(&b.ty)
            ));
        }
        let (base, n, x, y) = (*base, *n, *x, *y);
        let float = base == Base::Float;
        let signed = base == Base::Int;
        let cmp = |p_f: u32, p_s: u32, p_u: u32| {
            if float {
                p_f
            } else if signed {
                p_s
            } else {
                p_u
            }
        };
        let bop = match op {
            "+" => Some(if float { BinOp::FAdd } else { BinOp::Add }),
            "-" => Some(if float { BinOp::FSub } else { BinOp::Sub }),
            "*" => Some(if float { BinOp::FMul } else { BinOp::Mul }),
            "/" => Some(if float {
                BinOp::FDiv
            } else if signed {
                BinOp::SDiv
            } else {
                BinOp::UDiv
            }),
            "%" => Some(if signed { BinOp::SRem } else { BinOp::URem }),
            "<<" => Some(BinOp::Shl),
            ">>" => Some(if signed { BinOp::AShr } else { BinOp::LShr }),
            "&" => Some(BinOp::And),
            "|" => Some(BinOp::Or),
            "^" => Some(BinOp::Xor),
            _ => None,
        };
        if let Some(bop) = bop {
            let ty = a.ty.clone();
            return Ok(TV {
                v: Val::S(self.vbin(bop, &ty, x, y)),
                ty,
            });
        }
        let p = match op {
            "<" => cmp(pred::OLT, pred::SLT, pred::ULT),
            ">" => cmp(pred::OGT, pred::SGT, pred::UGT),
            "<=" => cmp(pred::OLE, pred::SLE, pred::ULE),
            ">=" => cmp(pred::OGE, pred::SGE, pred::UGE),
            _ => return err(format!("unknown operator {op}")),
        };
        let bt = mem_bool(self.b, n);
        Ok(TV {
            ty: Ty::V(Base::Bool, n),
            v: Val::S(self.inst(
                Inst::Cmp {
                    pred: Pred(p),
                    lhs: x.0,
                    rhs: y.0,
                },
                bt,
            )),
        })
    }

    fn equality(&mut self, eq: bool, a: TV, b: TV) -> R<TV> {
        let (a, b) = if matches!((&a.ty, &b.ty), (Ty::V(..), Ty::V(..))) {
            self.match_operands(a, b)?
        } else {
            (a, b)
        };
        let xs = self.scalars(&a)?;
        let ys = self.scalars(&b)?;
        if xs.len() != ys.len() {
            return err("== on different types");
        }
        let i1 = self.b.int(1);
        let mut acc: Option<V> = None;
        for ((x, bx), (y, _)) in xs.into_iter().zip(ys) {
            let p = match bx {
                Base::Float => pred::OEQ,
                _ => pred::EQ,
            };
            let c = self.inst(
                Inst::Cmp {
                    pred: Pred(p),
                    lhs: x.0,
                    rhs: y.0,
                },
                i1,
            );
            acc = Some(match acc {
                None => c,
                Some(p) => self.inst(
                    Inst::Bin {
                        op: BinOp::And,
                        lhs: p.0,
                        rhs: c.0,
                    },
                    i1,
                ),
            });
        }
        let mut r = acc.unwrap_or_else(|| self.b.bool(true));
        if !eq {
            let t = self.b.bool(true);
            r = self.inst(
                Inst::Bin {
                    op: BinOp::Xor,
                    lhs: r.0,
                    rhs: t.0,
                },
                i1,
            );
        }
        Ok(TV {
            ty: Ty::BOOL,
            v: Val::S(r),
        })
    }

    fn dot_lanes(&mut self, x: V, y: V, n: u8) -> V {
        let float = self.b.float();
        if n == 1 {
            return self.inst(
                Inst::Bin {
                    op: BinOp::FMul,
                    lhs: x.0,
                    rhs: y.0,
                },
                float,
            );
        }
        let vt = self.ir(&Ty::vec(n));
        self.call_intrinsic("air.dot.f32", float, &[x, y], vec![vt, vt])
    }

    fn mat_binary(&mut self, op: &str, a: TV, b: TV) -> R<TV> {
        match (op, &a.ty, &b.ty) {
            ("*", Ty::Mat(c, r), Ty::V(Base::Float, n)) if *c == *n => {
                // M * v: the columns weighted by v's lanes.
                let (c, r) = (*c, *r);
                let Val::M(cols) = a.v.clone() else {
                    unreachable!()
                };
                let lanes = self.lanes(&b)?;
                let vt = Ty::vec(r);
                let mut acc = None;
                for k in 0..c as usize {
                    let s = self.splat(lanes[k], Base::Float, r);
                    let term = self.vbin(BinOp::FMul, &vt, cols[k], s);
                    acc = Some(match acc {
                        None => term,
                        Some(p) => self.vbin(BinOp::FAdd, &vt, p, term),
                    });
                }
                Ok(TV {
                    ty: vt,
                    v: Val::S(acc.unwrap()),
                })
            }
            ("*", Ty::V(Base::Float, n), Ty::Mat(c, r)) if *r == *n => {
                // v * M: v dotted with each column.
                let (c, r) = (*c, *r);
                let Val::M(cols) = b.v.clone() else {
                    unreachable!()
                };
                let Val::S(x) = a.v else { unreachable!() };
                let mut out = Vec::new();
                for &col in cols.iter().take(c as usize) {
                    out.push((self.dot_lanes(x, col, r), Base::Float));
                }
                Ok(TV {
                    ty: Ty::vec(c),
                    v: Val::S(self.build_vec(Base::Float, &out)),
                })
            }
            ("*", Ty::Mat(ac, ar), Ty::Mat(bc, br)) if ac == br => {
                // A * B: A times each column of B.
                let (bc, ar) = (*bc, *ar);
                let _ = ac;
                let Val::M(bcols) = b.v.clone() else {
                    unreachable!()
                };
                let mut cols = Vec::new();
                for &bcol in bcols.iter().take(bc as usize) {
                    let col = self.mat_binary(
                        "*",
                        a.clone(),
                        TV {
                            ty: Ty::vec(*br),
                            v: Val::S(bcol),
                        },
                    )?;
                    let Val::S(c) = col.v else { unreachable!() };
                    cols.push(c);
                }
                Ok(TV {
                    ty: Ty::Mat(bc, ar),
                    v: Val::M(cols),
                })
            }
            (_, Ty::Mat(c, r), Ty::Mat(c2, r2)) if c == c2 && r == r2 => {
                // Componentwise.
                let bop = match op {
                    "+" => BinOp::FAdd,
                    "-" => BinOp::FSub,
                    "/" => BinOp::FDiv,
                    "==" | "!=" => return self.equality(op == "==", a, b),
                    _ => return err(format!("{op} on matrices")),
                };
                let (Val::M(x), Val::M(y)) = (a.v.clone(), b.v.clone()) else {
                    unreachable!()
                };
                let vt = Ty::vec(*r);
                let cols = x
                    .iter()
                    .zip(&y)
                    .map(|(p, q)| self.vbin(bop, &vt, *p, *q))
                    .collect();
                Ok(TV {
                    ty: a.ty.clone(),
                    v: Val::M(cols),
                })
            }
            (_, Ty::Mat(_, r), Ty::V(_, 1)) | (_, Ty::V(_, 1), Ty::Mat(_, r)) => {
                let r = *r;
                let (m, s, mat_first) = if matches!(a.ty, Ty::Mat(..)) {
                    (a, b, true)
                } else {
                    (b, a, false)
                };
                let s = self.convert(s, Base::Float)?;
                let Val::S(s) = s.v else { unreachable!() };
                let s = self.splat(s, Base::Float, r);
                let bop = match op {
                    "+" => BinOp::FAdd,
                    "-" => BinOp::FSub,
                    "*" => BinOp::FMul,
                    "/" => BinOp::FDiv,
                    _ => return err(format!("{op} on a matrix")),
                };
                let Val::M(cols) = m.v.clone() else {
                    unreachable!()
                };
                let vt = Ty::vec(r);
                let cols = cols
                    .iter()
                    .map(|c| {
                        if mat_first {
                            self.vbin(bop, &vt, *c, s)
                        } else {
                            self.vbin(bop, &vt, s, *c)
                        }
                    })
                    .collect();
                Ok(TV {
                    ty: m.ty.clone(),
                    v: Val::M(cols),
                })
            }
            _ => err(format!(
                "can't use {op} on a {} and a {}",
                self.tn(&a.ty),
                self.tn(&b.ty)
            )),
        }
    }

    // ---- Calls ---------------------------------------------------------

    fn call(&mut self, name: &str, array: Option<&Option<Box<Expr>>>, args: &[Expr]) -> R<TV> {
        if name == ".length" {
            let p = self.place(&args[0])?;
            return match p.ty() {
                Ty::Array(_, n) => Ok(TV {
                    ty: Ty::INT,
                    v: Val::S(self.b.i32(*n as i32)),
                }),
                Ty::V(_, n) => Ok(TV {
                    ty: Ty::INT,
                    v: Val::S(self.b.i32(*n as i32)),
                }),
                Ty::Mat(c, _) => Ok(TV {
                    ty: Ty::INT,
                    v: Val::S(self.b.i32(*c as i32)),
                }),
                _ => err("length() of a non-array"),
            };
        }
        // Constructors.
        let ctor_ty = Ty::from_name(name).or_else(|| {
            self.structs
                .iter()
                .position(|s| s.name == name)
                .map(Ty::Struct)
        });
        if let Some(t) = ctor_ty {
            let mut vals = Vec::new();
            for a in args {
                vals.push(self.expr(a)?);
            }
            if let Some(size) = array {
                let n = match size {
                    Some(e) => self.const_int(e)? as u32,
                    None => vals.len() as u32,
                };
                let mut items = Vec::new();
                for v in vals {
                    items.push(self.coerce(v, &t)?.v);
                }
                return Ok(TV {
                    ty: Ty::Array(Box::new(t), n),
                    v: Val::C(items),
                });
            }
            return self.construct(&t, vals);
        }
        // User functions (inlined).
        let candidates: Vec<&'a Function> = self
            .funcs
            .iter()
            .copied()
            .filter(|f| f.name == name)
            .collect();
        if !candidates.is_empty() {
            return self.inline(candidates, args);
        }
        let mut vals = Vec::new();
        for a in args {
            vals.push(self.expr(a)?);
        }
        self.builtin(name, vals)
    }

    fn construct(&mut self, t: &Ty, vals: Vec<TV>) -> R<TV> {
        match t {
            Ty::V(b, n) => {
                let (b, n) = (*b, *n);
                if vals.len() == 1 && vals[0].ty.is_scalar() {
                    let v = self.convert(vals[0].clone(), b)?;
                    let Val::S(x) = v.v else { unreachable!() };
                    return Ok(TV {
                        ty: t.clone(),
                        v: Val::S(self.splat(x, b, n)),
                    });
                }
                // Same shape: a conversion, or a vector as it is.
                if vals.len() == 1 {
                    if let Ty::V(_, m) = vals[0].ty {
                        if m == n {
                            return self.convert(vals[0].clone(), b);
                        }
                        if m > n {
                            let Val::S(x) = vals[0].v else { unreachable!() };
                            let vb = vals[0].ty.base().unwrap();
                            let lanes: Vec<u8> = (0..n).collect();
                            let s = self.shuffle(x, vb, &lanes);
                            return self.convert(
                                TV {
                                    ty: Ty::V(vb, n),
                                    v: Val::S(s),
                                },
                                b,
                            );
                        }
                    }
                }
                let mut comps = Vec::new();
                for v in &vals {
                    comps.extend(self.scalars(v)?);
                    if comps.len() >= n as usize {
                        break;
                    }
                }
                if comps.len() < n as usize {
                    return err(format!("not enough values to make a {}", self.tn(t)));
                }
                Ok(TV {
                    ty: t.clone(),
                    v: Val::S(self.build_vec(b, &comps[..n as usize])),
                })
            }
            Ty::Mat(c, r) => {
                let (c, r) = (*c, *r);
                let zero = self.b.f32(0.0);
                let one = self.b.f32(1.0);
                if vals.len() == 1 && vals[0].ty.is_scalar() {
                    let s = self.convert(vals[0].clone(), Base::Float)?;
                    let Val::S(s) = s.v else { unreachable!() };
                    let cols = (0..c)
                        .map(|k| {
                            let comps: Vec<(V, Base)> = (0..r)
                                .map(|j| (if j == k { s } else { zero }, Base::Float))
                                .collect();
                            self.build_vec(Base::Float, &comps)
                        })
                        .collect();
                    return Ok(TV {
                        ty: t.clone(),
                        v: Val::M(cols),
                    });
                }
                if vals.len() == 1 {
                    if let (Ty::Mat(sc, sr), Val::M(src)) = (&vals[0].ty, &vals[0].v) {
                        let (sc, sr, src) = (*sc, *sr, src.clone());
                        let mut cols = Vec::new();
                        for k in 0..c {
                            let mut comps = Vec::new();
                            for j in 0..r {
                                let v = if k < sc && j < sr {
                                    self.ext(src[k as usize], j as u32)
                                } else if j == k {
                                    one
                                } else {
                                    zero
                                };
                                comps.push((v, Base::Float));
                            }
                            cols.push(self.build_vec(Base::Float, &comps));
                        }
                        return Ok(TV {
                            ty: t.clone(),
                            v: Val::M(cols),
                        });
                    }
                }
                let mut comps = Vec::new();
                for v in &vals {
                    comps.extend(self.scalars(v)?);
                }
                if comps.len() < (c * r) as usize {
                    return err(format!("not enough values to make a {}", self.tn(t)));
                }
                let cols = (0..c as usize)
                    .map(|k| {
                        self.build_vec(Base::Float, &comps[k * r as usize..(k + 1) * r as usize])
                    })
                    .collect();
                Ok(TV {
                    ty: t.clone(),
                    v: Val::M(cols),
                })
            }
            Ty::Struct(s) => {
                let fields = self.structs[*s].fields.clone();
                if fields.len() != vals.len() {
                    return err("wrong number of values for a struct");
                }
                let mut items = Vec::new();
                for ((_, ft), v) in fields.iter().zip(vals) {
                    items.push(self.coerce(v, ft)?.v);
                }
                Ok(TV {
                    ty: t.clone(),
                    v: Val::C(items),
                })
            }
            _ => err(format!("can't construct a {}", self.tn(t))),
        }
    }

    fn inline(&mut self, candidates: Vec<&'a Function>, args: &[Expr]) -> R<TV> {
        if self.depth > 32 {
            return err("functions call each other too deeply (recursion?)");
        }
        // Arguments: places for out parameters, values for the rest.
        let mut vals: Vec<Option<TV>> = Vec::new();
        let mut places: Vec<Option<Place>> = Vec::new();
        let by_count: Vec<&&Function> = candidates
            .iter()
            .filter(|f| f.params.len() == args.len())
            .collect();
        let any_out = by_count
            .iter()
            .any(|f| f.params.iter().any(|p| p.storage != Storage::In));
        for (i, a) in args.iter().enumerate() {
            let is_out = any_out
                && by_count
                    .iter()
                    .any(|f| matches!(f.params[i].storage, Storage::Out | Storage::InOut));
            if is_out {
                let p = self.place(a)?;
                places.push(Some(p.clone()));
                vals.push(self.load(&p).ok());
            } else {
                places.push(None);
                vals.push(Some(self.expr(a)?));
            }
        }
        // The overload whose parameter types match.
        let mut chosen = None;
        let mut loose = None;
        for f in &by_count {
            let mut exact = true;
            for (p, v) in f.params.iter().zip(&vals) {
                let pt = self.resolve_type(&p.ty)?;
                let pt = self.array_of(pt, p.array.as_ref())?;
                if v.as_ref().map(|v| &v.ty) != Some(&pt) {
                    exact = false;
                }
            }
            if exact {
                chosen = Some(**f);
                break;
            }
            loose.get_or_insert(**f);
        }
        let f = chosen.or(loose).ok_or(format!(
            "no overload of {} takes these arguments",
            candidates[0].name
        ))?;
        let void = self.void;
        let ret_ty = self.resolve_type(&f.ret)?;
        let ret_slot = if ret_ty == Ty::Void {
            None
        } else {
            Some((self.alloca(&ret_ty), ret_ty.clone()))
        };
        let exit = self.f.new_block();
        // The function sees only globals and its parameters.
        let saved_scopes = self.scopes.split_off(1);
        self.scopes.push(HashMap::new());
        let saved_loops = std::mem::take(&mut self.loops);
        let mut copy_back = Vec::new();
        for (i, p) in f.params.iter().enumerate() {
            let pt = self.resolve_type(&p.ty)?;
            let pt = self.array_of(pt, p.array.as_ref())?;
            if let Ty::Sampler(_) = pt {
                if let (Some(name), Some(v)) = (&p.name, &vals[i]) {
                    self.define(name, Sym::Val(v.clone()));
                }
                continue;
            }
            let slot = self.alloca(&pt);
            let place = Place::Mem {
                base: slot,
                off: 0,
                dynamic: None,
                ty: pt.clone(),
                writable: true,
                uniform: false,
            };
            if p.storage != Storage::Out {
                if let Some(v) = vals[i].clone() {
                    self.store(&place, v)?;
                }
            }
            if let Some(dest) = &places[i] {
                if p.storage != Storage::In {
                    copy_back.push((place.clone(), dest.clone()));
                }
            }
            if let Some(name) = &p.name {
                self.define(
                    name,
                    Sym::Mem {
                        base: slot,
                        off: 0,
                        ty: pt,
                        writable: true,
                        uniform: false,
                        konst: None,
                    },
                );
            }
        }
        self.rets.push((exit, ret_slot.clone()));
        self.depth += 1;
        let r = self.block(f.body.as_ref().unwrap());
        self.depth -= 1;
        self.rets.pop();
        self.scopes.pop();
        self.scopes.extend(saved_scopes);
        self.loops = saved_loops;
        r.map_err(|e| format!("in {}: {e}", f.name))?;
        self.f.br(exit, void);
        self.f.switch_to(exit);
        for (from, to) in copy_back {
            let v = self.load(&from)?;
            self.store(&to, v)?;
        }
        match ret_slot {
            Some((p, ty)) => {
                let v = self.load_mem(p, 0, None, &ty)?;
                Ok(TV { ty, v })
            }
            None => Ok(TV {
                ty: Ty::Void,
                v: Val::C(vec![]),
            }),
        }
    }

    fn float_args(&mut self, args: Vec<TV>) -> R<Vec<TV>> {
        // Widen scalars to the widest argument, as genType functions with
        // a float parameter take.
        let n = args.iter().map(|a| a.ty.lanes()).max().unwrap_or(1);
        let mut out = Vec::new();
        for a in args {
            let a = if a.ty.base() != Some(Base::Float) && matches!(a.ty, Ty::V(..)) {
                self.convert(a, Base::Float)?
            } else {
                a
            };
            out.push(if a.ty.lanes() == 1 && n > 1 {
                self.coerce(a, &Ty::vec(n))?
            } else {
                a
            });
        }
        Ok(out)
    }

    fn intrinsic_tv(&mut self, name: &str, args: Vec<TV>) -> R<TV> {
        let args = self.float_args(args)?;
        let ty = args[0].ty.clone();
        let t = self.ir(&ty);
        let suffix = match ty.lanes() {
            1 => "f32".to_string(),
            n => format!("v{n}f32"),
        };
        let vs: Vec<V> = args
            .iter()
            .map(|a| match a.v {
                Val::S(v) => Ok(v),
                _ => err("expected a scalar or vector"),
            })
            .collect::<R<_>>()?;
        let tys = vec![t; vs.len()];
        let v = self.call_intrinsic(&format!("air.{name}.{suffix}"), t, &vs, tys);
        Ok(TV { ty, v: Val::S(v) })
    }

    fn fconst(&mut self, x: f32, n: u8) -> V {
        let c = self.b.f32(x);
        self.splat(c, Base::Float, n)
    }

    fn sv(tv: &TV) -> R<V> {
        match tv.v {
            Val::S(v) => Ok(v),
            _ => err("expected a scalar or vector"),
        }
    }

    fn builtin(&mut self, name: &str, args: Vec<TV>) -> R<TV> {
        let simple = |n: &str| -> Option<&'static str> {
            Some(match n {
                "sin" => "sin",
                "cos" => "cos",
                "tan" => "tan",
                "asin" => "asin",
                "acos" => "acos",
                "exp" => "exp",
                "log" => "log",
                "exp2" => "exp2",
                "log2" => "log2",
                "sqrt" => "sqrt",
                "inversesqrt" => "rsqrt",
                "floor" => "floor",
                "ceil" => "ceil",
                "fract" => "fract",
                "trunc" => "trunc",
                "round" | "roundEven" => "rint",
                "sinh" => "sinh",
                "cosh" => "cosh",
                "tanh" => "tanh",
                "pow" => "pow",
                "step" => "step",
                "smoothstep" => "smoothstep",
                "dFdx" => "dfdx",
                "dFdy" => "dfdy",
                "fwidth" => "fwidth",
                _ => return None,
            })
        };
        let n = args.len();
        if let Some(op) = simple(name) {
            if name == "dFdy" {
                // Rows run the other way, so y derivatives change sign.
                let d = self.intrinsic_tv(op, args)?;
                return self.unary("-", d);
            }
            if name == "step" && args[0].ty.lanes() == 1 && args[1].ty.lanes() > 1 {
                let args = self.float_args(args)?;
                return self.intrinsic_tv(op, args);
            }
            if name == "smoothstep" && args[2].ty.lanes() > 1 {
                let args = self.float_args(args)?;
                return self.intrinsic_tv(op, args);
            }
            return self.intrinsic_tv(op, args);
        }
        let float = self.b.float();
        match (name, n) {
            ("radians" | "degrees", 1) => {
                let k = if name == "radians" {
                    std::f32::consts::PI / 180.0
                } else {
                    180.0 / std::f32::consts::PI
                };
                let a = self.float_args(args)?;
                let l = a[0].ty.lanes();
                let c = self.fconst(k, l);
                let x = Self::sv(&a[0])?;
                let ty = a[0].ty.clone();
                Ok(TV {
                    v: Val::S(self.vbin(BinOp::FMul, &ty, x, c)),
                    ty,
                })
            }
            ("atan", 1) => self.intrinsic_tv("atan", args),
            ("atan", 2) => self.intrinsic_tv("atan2", args),
            ("abs" | "sign", 1) if args[0].ty.base() != Some(Base::Float) => {
                let ty = args[0].ty.clone();
                let Ty::V(b, l) = ty else {
                    return err("abs");
                };
                let x = Self::sv(&args[0])?;
                let z = self.b.i32(0);
                let z = self.splat(z, b, l);
                let bt = mem_bool(self.b, l);
                let neg = self.inst(
                    Inst::Cmp {
                        pred: Pred(pred::SLT),
                        lhs: x.0,
                        rhs: z.0,
                    },
                    bt,
                );
                let t = self.ir(&ty);
                if name == "abs" {
                    let nx = self.vbin(BinOp::Sub, &ty, z, x);
                    Ok(TV {
                        v: Val::S(self.inst(
                            Inst::Select {
                                cond: neg.0,
                                then: nx.0,
                                other: x.0,
                            },
                            t,
                        )),
                        ty,
                    })
                } else {
                    let one = self.b.i32(1);
                    let one = self.splat(one, b, l);
                    let m1 = self.b.i32(-1);
                    let m1 = self.splat(m1, b, l);
                    let pos = self.inst(
                        Inst::Cmp {
                            pred: Pred(pred::SGT),
                            lhs: x.0,
                            rhs: z.0,
                        },
                        bt,
                    );
                    let p = self.inst(
                        Inst::Select {
                            cond: pos.0,
                            then: one.0,
                            other: z.0,
                        },
                        t,
                    );
                    Ok(TV {
                        v: Val::S(self.inst(
                            Inst::Select {
                                cond: neg.0,
                                then: m1.0,
                                other: p.0,
                            },
                            t,
                        )),
                        ty,
                    })
                }
            }
            ("abs", 1) => self.intrinsic_tv("fabs", args),
            ("sign", 1) => self.intrinsic_tv("sign", args),
            ("min" | "max", 2) if args[0].ty.base() != Some(Base::Float) => {
                let (a, b) = self.match_operands(args[0].clone(), args[1].clone())?;
                let ty = a.ty.clone();
                let t = self.ir(&ty);
                let signed = ty.base() == Some(Base::Int);
                let nm = format!("air.{name}.{}.i32", if signed { "s" } else { "u" });
                let (x, y) = (Self::sv(&a)?, Self::sv(&b)?);
                let v = self.call_intrinsic(&nm, t, &[x, y], vec![t, t]);
                Ok(TV { ty, v: Val::S(v) })
            }
            ("min", 2) => self.intrinsic_tv("fmin", args),
            ("max", 2) => self.intrinsic_tv("fmax", args),
            ("clamp", 3) => {
                if args[0].ty.base() != Some(Base::Float) {
                    let lo = self.builtin("max", vec![args[0].clone(), args[1].clone()])?;
                    return self.builtin("min", vec![lo, args[2].clone()]);
                }
                self.intrinsic_tv("clamp", args)
            }
            ("mix", 3) => {
                if args[2].ty.base() == Some(Base::Bool) {
                    let a = self.float_args(vec![args[0].clone(), args[1].clone()])?;
                    let c = Self::sv(&args[2])?;
                    let ty = a[0].ty.clone();
                    let t = self.ir(&ty);
                    let (x, y) = (Self::sv(&a[0])?, Self::sv(&a[1])?);
                    return Ok(TV {
                        v: Val::S(self.inst(
                            Inst::Select {
                                cond: c.0,
                                then: y.0,
                                other: x.0,
                            },
                            t,
                        )),
                        ty,
                    });
                }
                self.intrinsic_tv("mix", args)
            }
            ("mod", 2) => {
                let a = self.float_args(args)?;
                let ty = a[0].ty.clone();
                let (x, y) = (Self::sv(&a[0])?, Self::sv(&a[1])?);
                let q = self.vbin(BinOp::FDiv, &ty, x, y);
                let f = self.intrinsic_tv(
                    "floor",
                    vec![TV {
                        ty: ty.clone(),
                        v: Val::S(q),
                    }],
                )?;
                let fy = self.vbin(BinOp::FMul, &ty, y, Self::sv(&f)?);
                Ok(TV {
                    v: Val::S(self.vbin(BinOp::FSub, &ty, x, fy)),
                    ty,
                })
            }
            ("length", 1) => {
                let a = self.float_args(args)?;
                if a[0].ty.lanes() == 1 {
                    return self.intrinsic_tv("fabs", a);
                }
                let t = self.ir(&a[0].ty);
                let x = Self::sv(&a[0])?;
                let v = self.call_intrinsic("air.length.f32", float, &[x], vec![t]);
                Ok(TV {
                    ty: Ty::FLOAT,
                    v: Val::S(v),
                })
            }
            ("distance", 2) => {
                let d = self.binary("-", args[0].clone(), args[1].clone())?;
                self.builtin("length", vec![d])
            }
            ("dot", 2) => {
                let a = self.float_args(args)?;
                let l = a[0].ty.lanes();
                let (x, y) = (Self::sv(&a[0])?, Self::sv(&a[1])?);
                Ok(TV {
                    ty: Ty::FLOAT,
                    v: Val::S(self.dot_lanes(x, y, l)),
                })
            }
            ("normalize", 1) => {
                let a = self.float_args(args)?;
                if a[0].ty.lanes() == 1 {
                    return self.intrinsic_tv("sign", a);
                }
                self.intrinsic_tv("normalize", a)
            }
            ("cross", 2) => {
                let (x, y) = (Self::sv(&args[0])?, Self::sv(&args[1])?);
                let ty = Ty::vec(3);
                let a1 = self.shuffle(x, Base::Float, &[1, 2, 0]);
                let b1 = self.shuffle(y, Base::Float, &[2, 0, 1]);
                let a2 = self.shuffle(x, Base::Float, &[2, 0, 1]);
                let b2 = self.shuffle(y, Base::Float, &[1, 2, 0]);
                let p = self.vbin(BinOp::FMul, &ty, a1, b1);
                let q = self.vbin(BinOp::FMul, &ty, a2, b2);
                Ok(TV {
                    v: Val::S(self.vbin(BinOp::FSub, &ty, p, q)),
                    ty,
                })
            }
            ("faceforward", 3) => {
                let d = self.builtin("dot", vec![args[2].clone(), args[1].clone()])?;
                let z = TV {
                    ty: Ty::FLOAT,
                    v: Val::S(self.b.f32(0.0)),
                };
                let lt = self.binary("<", d, z)?;
                let neg = self.unary("-", args[0].clone())?;
                self.select(Self::sv(&lt)?, args[0].clone(), neg)
            }
            ("reflect", 2) => {
                // I - 2 dot(N, I) N
                let d = self.builtin("dot", vec![args[1].clone(), args[0].clone()])?;
                let two = TV {
                    ty: Ty::FLOAT,
                    v: Val::S(self.b.f32(2.0)),
                };
                let k = self.binary("*", two, d)?;
                let kn = self.binary("*", k, args[1].clone())?;
                self.binary("-", args[0].clone(), kn)
            }
            ("refract", 3) => {
                // k = 1 - eta^2 (1 - dot(N,I)^2); k < 0 ? 0 : eta I - (eta dot(N,I) + sqrt k) N
                let (i, nn, eta) = (args[0].clone(), args[1].clone(), args[2].clone());
                let d = self.builtin("dot", vec![nn.clone(), i.clone()])?;
                let one = TV {
                    ty: Ty::FLOAT,
                    v: Val::S(self.b.f32(1.0)),
                };
                let dd = self.binary("*", d.clone(), d.clone())?;
                let omd = self.binary("-", one.clone(), dd)?;
                let ee = self.binary("*", eta.clone(), eta.clone())?;
                let t = self.binary("*", ee, omd)?;
                let k = self.binary("-", one, t)?;
                let zero = TV {
                    ty: Ty::FLOAT,
                    v: Val::S(self.b.f32(0.0)),
                };
                let neg = self.binary("<", k.clone(), zero)?;
                let z0 = TV {
                    ty: Ty::FLOAT,
                    v: Val::S(self.b.f32(0.0)),
                };
                let kc = self.builtin("max", vec![k, z0])?;
                let sk = self.builtin("sqrt", vec![kc])?;
                let ed = self.binary("*", eta.clone(), d)?;
                let s = self.binary("+", ed, sk)?;
                let sn = self.binary("*", s, nn)?;
                let ei = self.binary("*", eta, i.clone())?;
                let r = self.binary("-", ei, sn)?;
                let l = i.ty.lanes();
                let z = TV {
                    ty: i.ty.clone(),
                    v: Val::S(self.fconst(0.0, l)),
                };
                self.select(Self::sv(&neg)?, z, r)
            }
            ("matrixCompMult", 2) => {
                let (Val::M(x), Val::M(y), Ty::Mat(_, r)) = (&args[0].v, &args[1].v, &args[0].ty)
                else {
                    return err("matrixCompMult needs matrices");
                };
                let vt = Ty::vec(*r);
                let cols = x
                    .clone()
                    .iter()
                    .zip(y.clone())
                    .map(|(p, q)| self.vbin(BinOp::FMul, &vt, *p, q))
                    .collect();
                Ok(TV {
                    ty: args[0].ty.clone(),
                    v: Val::M(cols),
                })
            }
            ("transpose", 1) => {
                let (Ty::Mat(c, r), Val::M(cols)) = (&args[0].ty, &args[0].v) else {
                    return err("transpose needs a matrix");
                };
                let (c, r, cols) = (*c, *r, cols.clone());
                let mut out = Vec::new();
                for j in 0..r {
                    let comps: Vec<(V, Base)> = (0..c)
                        .map(|k| (self.ext(cols[k as usize], j as u32), Base::Float))
                        .collect();
                    out.push(self.build_vec(Base::Float, &comps));
                }
                Ok(TV {
                    ty: Ty::Mat(r, c),
                    v: Val::M(out),
                })
            }
            ("lessThan" | "lessThanEqual" | "greaterThan" | "greaterThanEqual", 2) => {
                let op = match name {
                    "lessThan" => "<",
                    "lessThanEqual" => "<=",
                    "greaterThan" => ">",
                    _ => ">=",
                };
                self.binary(op, args[0].clone(), args[1].clone())
            }
            ("equal" | "notEqual", 2) => {
                let Ty::V(b, l) = args[0].ty else {
                    return err("equal needs vectors");
                };
                let (x, y) = (Self::sv(&args[0])?, Self::sv(&args[1])?);
                let p = match (b, name) {
                    (Base::Float, "equal") => pred::OEQ,
                    (Base::Float, _) => pred::UNE,
                    (_, "equal") => pred::EQ,
                    _ => pred::NE,
                };
                let bt = mem_bool(self.b, l);
                Ok(TV {
                    ty: Ty::V(Base::Bool, l),
                    v: Val::S(self.inst(
                        Inst::Cmp {
                            pred: Pred(p),
                            lhs: x.0,
                            rhs: y.0,
                        },
                        bt,
                    )),
                })
            }
            ("any" | "all", 1) => {
                let i1 = self.b.int(1);
                let t = self.ir(&args[0].ty);
                let x = Self::sv(&args[0])?;
                let v = self.call_intrinsic(&format!("air.{name}.v"), i1, &[x], vec![t]);
                Ok(TV {
                    ty: Ty::BOOL,
                    v: Val::S(v),
                })
            }
            ("not", 1) => {
                let Ty::V(_, l) = args[0].ty else {
                    return err("not needs a bool vector");
                };
                let x = Self::sv(&args[0])?;
                let t = self.b.bool(true);
                let i1 = self.b.int(1);
                let tt = self.splat(t, Base::Bool, l);
                let ty = args[0].ty.clone();
                let _ = i1;
                Ok(TV {
                    v: Val::S(self.vbin(BinOp::Xor, &ty, x, tt)),
                    ty,
                })
            }
            (
                "texture2D"
                | "texture"
                | "texture2DProj"
                | "textureProj"
                | "texture2DLod"
                | "textureLod"
                | "texture2DLodEXT"
                | "texture2DProjLod"
                | "textureProjLod"
                | "texture2DProjLodEXT"
                | "texture2DGradEXT"
                | "textureGrad",
                _,
            ) => self.texture(name, args),
            ("textureCube" | "textureCubeLod", _) => err("cube map textures aren't supported yet"),
            ("textureSize", 2) => {
                let Val::Sampler(slot) = args[0].v else {
                    return err("textureSize needs a sampler");
                };
                let i32t = self.b.int(32);
                let tex = self.texture_arg(slot);
                let lod = Self::sv(&args[1])?;
                let tptr = self.b.ptr(1);
                let w = self.call_intrinsic(
                    "air.get_width_texture_2d",
                    i32t,
                    &[tex, lod],
                    vec![tptr, i32t],
                );
                let h = self.call_intrinsic(
                    "air.get_height_texture_2d",
                    i32t,
                    &[tex, lod],
                    vec![tptr, i32t],
                );
                Ok(TV {
                    ty: Ty::V(Base::Int, 2),
                    v: Val::S(self.build_vec(Base::Int, &[(w, Base::Int), (h, Base::Int)])),
                })
            }
            _ => err(format!("no function {name} taking {n} arguments")),
        }
    }

    /// The texture argument for sampler slot `slot`.
    fn texture_arg(&self, slot: u32) -> V {
        self.f
            .arg(self.f.params.len() - 2 * self.sampler_slots() as usize + slot as usize)
    }

    fn sampler_arg(&self, slot: u32) -> V {
        self.f
            .arg(self.f.params.len() - self.sampler_slots() as usize + slot as usize)
    }

    fn sampler_slots(&self) -> u32 {
        // Every parameter after the uniform buffer is a texture or a
        // sampler, half each.
        let after = self.f.params.len() - self.uniform_param() - 1;
        (after / 2) as u32
    }

    fn uniform_param(&self) -> usize {
        (0..self.f.params.len())
            .find(|&i| self.f.arg(i) == self.uniform_arg)
            .unwrap()
    }

    fn texture(&mut self, name: &str, args: Vec<TV>) -> R<TV> {
        let Some(TV {
            v: Val::Sampler(slot),
            ..
        }) = args.first()
        else {
            return err(format!("{name} needs a sampler"));
        };
        let slot = *slot;
        if args.len() < 2 {
            return err(format!("{name} needs coordinates"));
        }
        let float = self.b.float();
        let v2 = self.ir(&Ty::vec(2));
        let coord = args[1].clone();
        let proj = name.contains("Proj");
        let explicit_lod = name.contains("Lod");
        let grad = name.contains("Grad");
        let c = Self::sv(&coord)?;
        let uv = if proj {
            let l = coord.ty.lanes();
            let xy = self.shuffle(c, Base::Float, &[0, 1]);
            let q = self.ext(c, (l - 1) as u32);
            let q = self.splat(q, Base::Float, 2);
            self.vbin(BinOp::FDiv, &Ty::vec(2), xy, q)
        } else if coord.ty.lanes() > 2 {
            self.shuffle(c, Base::Float, &[0, 1])
        } else {
            c
        };
        let (explicit, lod) = if explicit_lod {
            let l = args.get(2).ok_or("missing level of detail")?;
            (true, Self::sv(&self.convert(l.clone(), Base::Float)?)?)
        } else if grad {
            (false, self.b.f32(0.0))
        } else if let Some(bias) = args.get(2) {
            (false, Self::sv(&self.convert(bias.clone(), Base::Float)?)?)
        } else {
            (false, self.b.f32(0.0))
        };
        let tex = self.texture_arg(slot);
        let smp = self.sampler_arg(slot);
        let tptr = self.b.ptr(1);
        let cptr = self.b.ptr(2);
        let i1 = self.b.int(1);
        let i32t = self.b.int(32);
        let iv2 = self.b.vector(2, i32t);
        let no = self.b.bool(false);
        let offset = self.b.null(iv2);
        let ex = self.b.bool(explicit);
        let zero = self.b.i32(0);
        let v4 = self.b.vector(4, float);
        let v = self.call_intrinsic(
            "air.sample_texture_2d.v4f32",
            v4,
            &[tex, smp, uv, no, offset, ex, lod, zero],
            vec![tptr, cptr, v2, i1, iv2, i1, float, i32t],
        );
        Ok(TV {
            ty: Ty::vec(4),
            v: Val::S(v),
        })
    }
}

/// An item of an argument's or output's metadata node.
enum MdItem {
    S(&'static str),
    Own(String),
    I(i32),
}

fn md_items(b: &mut ModuleBuilder, index: Option<i32>, items: Vec<MdItem>) -> Option<usize> {
    let mut out = Vec::new();
    if let Some(i) = index {
        out.push(b.md_int(i));
    }
    for it in items {
        out.push(match it {
            MdItem::S(s) => b.md_str(s),
            MdItem::Own(s) => b.md_str(&s),
            MdItem::I(i) => b.md_int(i),
        });
    }
    b.md_node(out)
}

/// The IR type of a value of type `t`.
pub fn ir_ty(b: &mut ModuleBuilder, t: &Ty) -> TypeId {
    match t {
        Ty::V(base, n) => {
            let e = match base {
                Base::Float => b.float(),
                Base::Bool => b.int(1),
                _ => b.int(32),
            };
            b.vector(*n as u32, e)
        }
        Ty::Mat(c, r) => {
            let f = b.float();
            let col = b.vector(*r as u32, f);
            b.ty(Type::Array(*c as u64, col))
        }
        _ => b.void(),
    }
}

fn mem_ty(b: &mut ModuleBuilder, base: Base, n: u8) -> TypeId {
    let e = match base {
        Base::Float => b.float(),
        _ => b.int(32),
    };
    b.vector(n as u32, e)
}

fn mem_bool(b: &mut ModuleBuilder, n: u8) -> TypeId {
    let e = b.int(1);
    b.vector(n as u32, e)
}

/// Locations a varying takes, and the type at each.
pub fn varying_shape(t: &Ty) -> (u32, Ty) {
    match t {
        Ty::Mat(c, r) => (*c as u32, Ty::vec(*r)),
        Ty::Array(e, n) => {
            let (k, et) = varying_shape(e);
            (k * n, et)
        }
        other => (1, other.clone()),
    }
}

fn flatten_varying(v: &Val) -> Vec<V> {
    match v {
        Val::S(x) => vec![*x],
        Val::M(cols) => cols.clone(),
        Val::C(items) => items.iter().flat_map(flatten_varying).collect(),
        Val::Sampler(_) => Vec::new(),
    }
}

fn swizzle(s: &str, n: u8) -> R<Vec<u8>> {
    let sets = ["xyzw", "rgba", "stpq"];
    let set = sets
        .iter()
        .find(|set| s.chars().all(|c| set.contains(c)))
        .ok_or(format!("bad swizzle .{s}"))?;
    if s.len() > 4 {
        return err(format!("bad swizzle .{s}"));
    }
    let lanes: Vec<u8> = s.chars().map(|c| set.find(c).unwrap() as u8).collect();
    if lanes.iter().any(|&l| l >= n) {
        return err(format!("swizzle .{s} past the vector's end"));
    }
    Ok(lanes)
}

/// Whether evaluating `e` can change anything.
fn pure(e: &Expr) -> bool {
    match e {
        Expr::Int(_) | Expr::UInt(_) | Expr::Float(_) | Expr::Bool(_) | Expr::Ident(_) => true,
        Expr::Assign(..) | Expr::PreInc(..) | Expr::PostInc(..) => false,
        Expr::Binary(_, a, b) => pure(a) && pure(b),
        Expr::Unary(_, a) | Expr::Field(a, _) => pure(a),
        Expr::Index(a, b) | Expr::Comma(a, b) => pure(a) && pure(b),
        Expr::Ternary(a, b, c) => pure(a) && pure(b) && pure(c),
        Expr::Call { name, args, .. } => {
            (Ty::from_name(name).is_some() || BUILTIN_PURE.contains(&name.as_str()))
                && args.iter().all(pure)
        }
    }
}

const BUILTIN_PURE: &[&str] = &[
    "sin",
    "cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "pow",
    "exp",
    "log",
    "exp2",
    "log2",
    "sqrt",
    "inversesqrt",
    "abs",
    "sign",
    "floor",
    "ceil",
    "fract",
    "mod",
    "min",
    "max",
    "clamp",
    "mix",
    "step",
    "smoothstep",
    "length",
    "distance",
    "dot",
    "cross",
    "normalize",
    "reflect",
    "refract",
    "faceforward",
    "radians",
    "degrees",
    "texture2D",
    "texture",
    "any",
    "all",
    "not",
];

/// Adds a struct type's definition (and its nested ones), returning its
/// index.
pub fn register_struct(ts: &TypeSpec, structs: &mut Vec<StructInfo>) -> R<Option<usize>> {
    let TypeSpec::Struct(def) = ts else {
        return Ok(None);
    };
    let mut fields = Vec::new();
    for (fts, name, arr) in &def.fields {
        let t = match fts {
            TypeSpec::Struct(_) => Ty::Struct(register_struct(fts, structs)?.unwrap()),
            TypeSpec::Named(n) => Ty::from_name(n)
                .or_else(|| structs.iter().position(|s| &s.name == n).map(Ty::Struct))
                .ok_or(format!("unknown type {n}"))?,
        };
        let t = match arr {
            Some(Expr::Int(k)) => Ty::Array(Box::new(t), *k as u32),
            Some(_) => return err("struct array sizes must be numbers"),
            None => t,
        };
        fields.push((name.clone(), t));
    }
    let name = def
        .name
        .clone()
        .unwrap_or_else(|| format!("__anon{}", structs.len()));
    if let Some(i) = structs.iter().position(|s| s.name == name) {
        return Ok(Some(i));
    }
    structs.push(StructInfo { name, fields });
    Ok(Some(structs.len() - 1))
}

#[allow(dead_code)]
fn unused(_: SamplerKind) {}
