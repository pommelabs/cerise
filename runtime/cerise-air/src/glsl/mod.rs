//! Compiles OpenGL ES shaders (GLSL ES 1.00, and the common parts of
//! 3.00) into the same form as an app's Metal shaders, so OpenGL ES draws
//! run through the interpreter on the CPU and [`crate::Library`]'s
//! translation on a GPU like any Metal draw.
//!
//! [`compile`] checks one shader, as `glCompileShader` does; [`link`]
//! makes a program from a vertex and a fragment shader. The program is
//! a module with two entry points, `glsl_vertex` and `glsl_fragment`,
//! described by AIR metadata:
//!
//! - attribute `n` is vertex input `n` (a matrix takes one a column);
//! - every uniform lives in one constant buffer at index
//!   [`UNIFORM_SLOT`], laid out as [`Uniform`] says: a 16-byte slot for
//!   each scalar or vector, one a column for matrices, arrays one after
//!   another;
//! - sampler `k` is texture `k` and sampler `k` in both stages;
//! - varyings take user locations, matched by name.
//!
//! Positions come out as Metal expects them when [`LinkOptions::flip_y`]
//! is set: y negated, so rows are stored bottom-up as GL keeps them, and
//! z mapped from GL's -w..w to 0..w.

mod build;
mod gen;
mod lex;
mod parse;
mod pp;
pub mod ty;

use std::collections::HashMap;

use crate::ir::Module;
pub use gen::UNIFORM_SLOT;
use parse::{External, Storage, TypeSpec};
use ty::StructInfo;
pub use ty::{Base, Ty};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Vertex,
    Fragment,
}

/// A compiled shader.
#[derive(Clone, Debug)]
pub struct Shader {
    pub stage: Stage,
    ast: Vec<External>,
    pub version: u32,
}

/// An attribute and its location.
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub ty: Ty,
    pub location: u32,
}

/// A varying and its first location.
#[derive(Clone, Debug, PartialEq)]
pub struct Varying {
    pub name: String,
    pub ty: Ty,
    pub location: u32,
    pub flat: bool,
}

/// One uniform the app can set: a basic type or an array of one.
#[derive(Clone, Debug, PartialEq)]
pub struct Uniform {
    /// Its full name (`light.color`, `bones[0]` for arrays).
    pub name: String,
    /// The element type.
    pub ty: Ty,
    /// Elements: 1 unless it is an array.
    pub count: u32,
    pub array: bool,
    /// Where element 0 is in the uniform buffer.
    pub offset: u32,
    /// Bytes from one element to the next.
    pub stride: u32,
    /// For samplers, the first slot.
    pub sampler: Option<u32>,
}

/// A top-level uniform variable and where it went.
#[derive(Clone, Debug)]
pub(crate) struct UniformVar {
    pub name: String,
    pub offset: u32,
    pub sampler: Option<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct LinkOptions {
    /// Locations the app chose with `glBindAttribLocation`.
    pub attribute_bindings: HashMap<String, u32>,
    /// Make positions Metal's, keeping GL's bottom-up rows (see above).
    pub flip_y: bool,
    /// Draw points as quads, for GPUs whose points are one pixel: each
    /// point is an instance of two triangles. The attribute at this
    /// location gives the corner (xy, each -1 or 1) and the size of a
    /// pixel in clip space over w (zw), and moves `gl_Position` out by
    /// `gl_PointSize`; `gl_PointCoord` comes from the corner too.
    pub point_quads: Option<u32>,
}

/// The attribute a point-quad program takes its corner from.
pub const POINT_CORNER: &str = "_cerise_corner";
const POINT_COORD: &str = "_cerise_pointcoord";

/// Parses `source` without checking it alone.
fn parse_only(stage: Stage, source: &str) -> Result<Vec<External>, String> {
    let tokens = lex::lex(source)?;
    let out = pp::preprocess(tokens, &defines(stage))?;
    parse::parse(&out.tokens)
}

/// `vs` with its `main` run by a new one that moves the vertex to a
/// corner of its point's quad (see [`LinkOptions::point_quads`]).
fn with_point_quad(vs: &Shader) -> Result<Shader, String> {
    let mut ast = vs.ast.clone();
    for e in &mut ast {
        if let External::Function(f) = e {
            if f.name == "main" {
                f.name = "_cerise_main".into();
            }
        }
    }
    let (input, output) = if vs.version >= 300 {
        ("#version 300 es\nin", "out")
    } else {
        ("attribute", "varying")
    };
    let source = format!(
        "{input} vec4 {POINT_CORNER};
{output} vec2 {POINT_COORD};
void _cerise_main();
void main() {{
    _cerise_main();
    gl_Position = vec4(gl_Position.xy + {POINT_CORNER}.xy * {POINT_CORNER}.zw * gl_PointSize * gl_Position.w, gl_Position.zw);
    // As a Metal point coordinate: from the top of the stored picture,
    // which is GL's bottom.
    {POINT_COORD} = 0.5 + 0.5 * {POINT_CORNER}.xy;
}}
"
    );
    ast.extend(parse_only(Stage::Vertex, &source)?);
    Ok(Shader {
        stage: Stage::Vertex,
        ast,
        version: vs.version,
    })
}

/// A linked program.
pub struct Program {
    pub module: Module,
    pub vertex: String,
    pub fragment: String,
    pub attributes: Vec<Attribute>,
    pub uniforms: Vec<Uniform>,
    pub varyings: Vec<Varying>,
    /// Bytes of uniform buffer.
    pub uniform_size: u32,
    /// Texture and sampler slots used.
    pub sampler_slots: u32,
    pub writes_point_size: bool,
    pub writes_depth: bool,
}

fn defines(stage: Stage) -> Vec<(&'static str, &'static str)> {
    let mut d = vec![
        ("GL_ES", "1"),
        ("GL_FRAGMENT_PRECISION_HIGH", "1"),
        ("GL_OES_standard_derivatives", "1"),
        ("GL_EXT_shader_texture_lod", "1"),
        ("GL_EXT_frag_depth", "1"),
        ("GL_OES_EGL_image_external", "1"),
    ];
    if stage == Stage::Fragment {
        d.push(("GL_EXT_shader_framebuffer_fetch", "0"));
    }
    d
}

/// Compiles one shader, checking it as far as it can be alone. The error
/// is the info log.
pub fn compile(stage: Stage, source: &str) -> Result<Shader, String> {
    let tokens = lex::lex(source)?;
    let mut defs = defines(stage);
    let out = pp::preprocess(tokens.clone(), &defs)?;
    let version = out.version;
    let ver = format!("{}", version);
    defs.push(("__VERSION__", Box::leak(ver.into_boxed_str())));
    let out = pp::preprocess(tokens, &defs)?;
    let ast = parse::parse(&out.tokens)?;
    let shader = Shader {
        stage,
        ast,
        version,
    };
    // Generate it alone, to find its errors now.
    let (vs, fs) = match stage {
        Stage::Vertex => (Some(&shader), None),
        Stage::Fragment => (None, Some(&shader)),
    };
    build(vs, fs, &LinkOptions::default())?;
    Ok(shader)
}

/// Links a vertex and a fragment shader. The error is the info log.
pub fn link(vs: &Shader, fs: &Shader, options: &LinkOptions) -> Result<Program, String> {
    if vs.stage != Stage::Vertex || fs.stage != Stage::Fragment {
        return Err("a program needs a vertex and a fragment shader".into());
    }
    if let Some(corner) = options.point_quads {
        let vs = with_point_quad(vs)?;
        let mut options = options.clone();
        options
            .attribute_bindings
            .insert(POINT_CORNER.into(), corner);
        return build(Some(&vs), Some(fs), &options);
    }
    build(Some(vs), Some(fs), options)
}

fn build(
    vs: Option<&Shader>,
    fs: Option<&Shader>,
    options: &LinkOptions,
) -> Result<Program, String> {
    let mut iface = Iface::default();
    if let Some(vs) = vs {
        iface.collect(vs, options)?;
    }
    if let Some(fs) = fs {
        iface.collect(fs, options)?;
    }
    iface.place_attributes(options);
    let mut b = build::ModuleBuilder::default();
    let mut writes_point_size = false;
    let mut writes_depth = false;
    let stage_iface = gen::StageIface {
        attributes: &iface.attributes,
        varyings: &iface.varyings,
        uniforms: &iface.vars,
        sampler_slots: iface.sampler_slots,
        flip_y: options.flip_y,
        point_coord: options.point_quads.is_some().then_some(POINT_COORD),
    };
    if let Some(vs) = vs {
        let (_, ps, _) = gen::Gen::stage(&mut b, Stage::Vertex, &vs.ast, &stage_iface)
            .map_err(|e| format!("vertex shader: {e}"))?;
        writes_point_size = ps;
    }
    if let Some(fs) = fs {
        let (_, _, d) = gen::Gen::stage(&mut b, Stage::Fragment, &fs.ast, &stage_iface)
            .map_err(|e| format!("fragment shader: {e}"))?;
        writes_depth = d;
    }
    let module = b.finish();
    Ok(Program {
        module,
        vertex: "glsl_vertex".into(),
        fragment: "glsl_fragment".into(),
        attributes: iface.attributes,
        uniforms: iface.uniforms,
        varyings: iface.varyings,
        uniform_size: iface.uniform_size,
        sampler_slots: iface.sampler_slots,
        writes_point_size,
        writes_depth,
    })
}

#[derive(Default)]
struct Iface {
    attributes: Vec<Attribute>,
    /// Attributes before their locations are chosen.
    pending: Vec<(String, Ty, Option<u32>)>,
    varyings: Vec<Varying>,
    next_location: u32,
    vars: Vec<UniformVar>,
    uniforms: Vec<Uniform>,
    uniform_size: u32,
    sampler_slots: u32,
}

impl Iface {
    fn collect(&mut self, s: &Shader, _options: &LinkOptions) -> Result<(), String> {
        let mut structs: Vec<StructInfo> = Vec::new();
        let mut konsts: HashMap<String, i64> = HashMap::new();
        for e in &s.ast {
            let External::Decl(d) = e else { continue };
            gen::register_struct(&d.ty, &mut structs)?;
            let base = match &d.ty {
                TypeSpec::Named(n) => match Ty::from_name(n) {
                    Some(t) => t,
                    None => structs
                        .iter()
                        .position(|s| &s.name == n)
                        .map(Ty::Struct)
                        .ok_or(format!("unknown type {n}"))?,
                },
                TypeSpec::Struct(_) => Ty::Struct(structs.len() - 1),
            };
            let base = match &d.ty_array {
                Some(e) => Ty::Array(Box::new(base), const_int(e, &konsts)? as u32),
                None => base,
            };
            for v in &d.vars {
                let ty = match &v.array {
                    None => base.clone(),
                    Some(Some(e)) => {
                        Ty::Array(Box::new(base.clone()), const_int(e, &konsts)? as u32)
                    }
                    Some(None) => continue,
                };
                if d.storage == Storage::Const {
                    if let Some(init) = &v.init {
                        if let Ok(k) = const_int(init, &konsts) {
                            konsts.insert(v.name.clone(), k);
                        }
                    }
                    continue;
                }
                match (s.stage, d.storage) {
                    (_, Storage::Uniform) => self.uniform(&v.name, &ty, &structs)?,
                    (Stage::Vertex, Storage::Attribute | Storage::In) => {
                        if !self.pending.iter().any(|a| a.0 == v.name) {
                            self.pending
                                .push((v.name.clone(), ty, d.location.map(|l| l as u32)));
                        }
                    }
                    (Stage::Vertex, Storage::Varying | Storage::Out)
                    | (Stage::Fragment, Storage::Varying | Storage::In) => {
                        if let Ty::Struct(_) = ty {
                            return Err(format!("varying {} is a struct", v.name));
                        }
                        if !self.varyings.iter().any(|x| x.name == v.name) {
                            let n = gen::varying_shape(&ty).0;
                            self.varyings.push(Varying {
                                name: v.name.clone(),
                                ty,
                                location: self.next_location,
                                flat: d.flat,
                            });
                            self.next_location += n;
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn uniform(&mut self, name: &str, ty: &Ty, structs: &[StructInfo]) -> Result<(), String> {
        if self.vars.iter().any(|v| v.name == name) {
            return Ok(());
        }
        let is_sampler = matches!(ty, Ty::Sampler(_))
            || matches!(ty, Ty::Array(e, _) if matches!(**e, Ty::Sampler(_)));
        if is_sampler {
            let n = match ty {
                Ty::Array(_, n) => *n,
                _ => 1,
            };
            let slot = self.sampler_slots;
            self.sampler_slots += n;
            self.vars.push(UniformVar {
                name: name.into(),
                offset: 0,
                sampler: Some(slot),
            });
            let elem = match ty {
                Ty::Array(e, _) => (**e).clone(),
                t => t.clone(),
            };
            self.uniforms.push(Uniform {
                name: if n > 1 || matches!(ty, Ty::Array(..)) {
                    format!("{name}[0]")
                } else {
                    name.into()
                },
                ty: elem,
                count: n,
                array: matches!(ty, Ty::Array(..)),
                offset: 0,
                stride: 0,
                sampler: Some(slot),
            });
            return Ok(());
        }
        let offset = self.uniform_size;
        self.uniform_size += ty.size(structs);
        self.vars.push(UniformVar {
            name: name.into(),
            offset,
            sampler: None,
        });
        self.leaves(name, ty, offset, structs)
    }

    fn leaves(
        &mut self,
        name: &str,
        ty: &Ty,
        offset: u32,
        structs: &[StructInfo],
    ) -> Result<(), String> {
        match ty {
            Ty::Struct(s) => {
                let mut o = offset;
                for (f, ft) in &structs[*s].fields {
                    if matches!(ft, Ty::Sampler(_)) {
                        return Err("samplers in structs aren't supported".into());
                    }
                    self.leaves(&format!("{name}.{f}"), ft, o, structs)?;
                    o += ft.size(structs);
                }
            }
            Ty::Array(e, n) if matches!(**e, Ty::Struct(_)) => {
                let es = e.size(structs);
                for k in 0..*n {
                    self.leaves(&format!("{name}[{k}]"), e, offset + k * es, structs)?;
                }
            }
            Ty::Array(e, n) => self.uniforms.push(Uniform {
                name: format!("{name}[0]"),
                ty: (**e).clone(),
                count: *n,
                array: true,
                offset,
                stride: e.size(structs),
                sampler: None,
            }),
            t => self.uniforms.push(Uniform {
                name: name.into(),
                ty: t.clone(),
                count: 1,
                array: false,
                offset,
                stride: t.size(structs),
                sampler: None,
            }),
        }
        Ok(())
    }

    fn place_attributes(&mut self, options: &LinkOptions) {
        let width = |t: &Ty| match t {
            Ty::Mat(c, _) => *c as u32,
            _ => 1,
        };
        let mut used = [false; 32];
        let mut placed: Vec<(usize, u32)> = Vec::new();
        for (i, (name, ty, loc)) in self.pending.iter().enumerate() {
            if let Some(l) = loc.or_else(|| options.attribute_bindings.get(name).copied()) {
                for k in 0..width(ty) {
                    if let Some(u) = used.get_mut((l + k) as usize) {
                        *u = true;
                    }
                }
                placed.push((i, l));
            }
        }
        for (i, (_, ty, _)) in self.pending.iter().enumerate() {
            if placed.iter().any(|p| p.0 == i) {
                continue;
            }
            let w = width(ty) as usize;
            let l = (0..used.len() - w)
                .find(|&l| used[l..l + w].iter().all(|u| !u))
                .unwrap_or(0);
            for u in &mut used[l..l + w] {
                *u = true;
            }
            placed.push((i, l as u32));
        }
        placed.sort_by_key(|p| p.1);
        self.attributes = placed
            .into_iter()
            .map(|(i, l)| Attribute {
                name: self.pending[i].0.clone(),
                ty: self.pending[i].1.clone(),
                location: l,
            })
            .collect();
    }
}

fn const_int(e: &parse::Expr, konsts: &HashMap<String, i64>) -> Result<i64, String> {
    use parse::Expr;
    Ok(match e {
        Expr::Int(i) => *i,
        Expr::UInt(i) => *i as i64,
        Expr::Ident(n) => *konsts.get(n).ok_or(format!("{n} is not a constant"))?,
        Expr::Unary("-", x) => -const_int(x, konsts)?,
        Expr::Binary(op, a, b) => {
            let (a, b) = (const_int(a, konsts)?, const_int(b, konsts)?);
            match *op {
                "+" => a + b,
                "-" => a - b,
                "*" => a * b,
                "/" if b != 0 => a / b,
                _ => return Err("not a constant expression".into()),
            }
        }
        _ => return Err("not a constant expression".into()),
    })
}

impl Program {
    /// Translates one of the program's entry points for a GPU.
    pub fn translate(&self, name: &str) -> Result<crate::Shader, crate::Error> {
        let lib = crate::Library {
            modules: vec![self.module.clone()],
        };
        lib.translate(name, &HashMap::new())
    }
}
