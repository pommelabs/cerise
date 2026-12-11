//! Shaders, programs and uniforms.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use cerise_abi::mem::cstr;
use cerise_abi::{HostFn, Machine, Result};
use cerise_air::glsl::{self, Base, Ty};
use cerise_air::Library;

use super::enums::*;
use super::{
    float, int, read_slice, ret, uint, with_gl, write_slice, Objects, ProgramObj, ShaderObj, State,
};
use crate::metal::air::{AirLibrary, Program as AirProgram};

/// A linked program, ready to draw with.
pub(crate) struct Linked {
    pub info: glsl::Program,
    pub vertex: Arc<AirProgram>,
    pub fragment: Arc<AirProgram>,
    /// Each uniform location: the uniform and the array element.
    pub locations: Vec<(usize, u32)>,
    shaders: (glsl::Shader, glsl::Shader),
    /// The same program drawing points as quads, made when first needed.
    quads: OnceLock<Option<(Arc<Linked>, u32)>>,
}

impl Linked {
    /// Links GLSL sources, as OpenGL ES 1.1's generated programs are.
    pub fn from_sources(
        vs: &str,
        fs: &str,
        bindings: &HashMap<String, u32>,
    ) -> std::result::Result<Linked, String> {
        let vs = glsl::compile(glsl::Stage::Vertex, vs)?;
        let fs = glsl::compile(glsl::Stage::Fragment, fs)?;
        Linked::link(&vs, &fs, bindings)
    }

    fn link(
        vs: &glsl::Shader,
        fs: &glsl::Shader,
        bindings: &HashMap<String, u32>,
    ) -> std::result::Result<Linked, String> {
        let options = glsl::LinkOptions {
            attribute_bindings: bindings.clone(),
            flip_y: true,
            point_quads: None,
        };
        Linked::build(vs, fs, &options)
    }

    fn build(
        vs: &glsl::Shader,
        fs: &glsl::Shader,
        options: &glsl::LinkOptions,
    ) -> std::result::Result<Linked, String> {
        let mut info = glsl::link(vs, fs, options)?;
        let module = std::mem::take(&mut info.module);
        let library = Arc::new(AirLibrary::from_library(Library {
            modules: vec![module],
        }));
        let vertex =
            AirProgram::new(&library, &info.vertex, &[]).ok_or("the vertex shader can't run")?;
        let fragment = AirProgram::new(&library, &info.fragment, &[])
            .ok_or("the fragment shader can't run")?;
        let mut locations = Vec::new();
        for (i, u) in info.uniforms.iter().enumerate() {
            for e in 0..u.count {
                locations.push((i, e));
            }
        }
        Ok(Linked {
            info,
            vertex: Arc::new(vertex),
            fragment: Arc::new(fragment),
            locations,
            shaders: (vs.clone(), fs.clone()),
            quads: OnceLock::new(),
        })
    }

    /// This program with points drawn as quads (see
    /// [`glsl::LinkOptions::point_quads`]), and the corner attribute's
    /// location: the first one the program leaves free. `None` when no
    /// location is free or the program doesn't link that way.
    pub fn point_quads(&self) -> Option<(Arc<Linked>, u32)> {
        self.quads
            .get_or_init(|| {
                let mut used = [false; super::MAX_ATTRIBS];
                let mut bindings = HashMap::new();
                for a in &self.info.attributes {
                    let columns = match a.ty {
                        Ty::Mat(c, _) => c as u32,
                        _ => 1,
                    };
                    for c in 0..columns {
                        if let Some(u) = used.get_mut((a.location + c) as usize) {
                            *u = true;
                        }
                    }
                    bindings.insert(a.name.clone(), a.location);
                }
                let corner = used.iter().position(|&u| !u)? as u32;
                let options = glsl::LinkOptions {
                    attribute_bindings: bindings,
                    flip_y: true,
                    point_quads: Some(corner),
                };
                let (vs, fs) = &self.shaders;
                let linked = Linked::build(vs, fs, &options).ok()?;
                Some((Arc::new(linked), corner))
            })
            .clone()
    }

    /// The location of a uniform called `name` (`a`, `a[2]`, `s.f`).
    pub fn location(&self, name: &str) -> i32 {
        let (base, index) = match name.strip_suffix(']').and_then(|s| s.rsplit_once('[')) {
            Some((b, i)) => match i.trim().parse::<u32>() {
                Ok(i) => (b, i),
                Err(_) => return -1,
            },
            None => (name, 0),
        };
        for (loc, &(ui, e)) in self.locations.iter().enumerate() {
            let u = &self.info.uniforms[ui];
            let uname = u.name.strip_suffix("[0]").unwrap_or(&u.name);
            if uname == base && e == index && (index == 0 || u.array) {
                return loc as i32;
            }
        }
        -1
    }
}

pub(crate) enum Values {
    F(Vec<f32>),
    I(Vec<i32>),
}

impl Values {
    fn f(&self, i: usize) -> f32 {
        match self {
            Values::F(v) => v.get(i).copied().unwrap_or(0.0),
            Values::I(v) => v.get(i).copied().unwrap_or(0) as f32,
        }
    }
    fn i(&self, i: usize) -> i32 {
        match self {
            Values::F(v) => v.get(i).copied().unwrap_or(0.0) as i32,
            Values::I(v) => v.get(i).copied().unwrap_or(0),
        }
    }
    fn is_float(&self) -> bool {
        matches!(self, Values::F(_))
    }
}

/// Sets `count` elements of the uniform at `loc` in program `p`, each of
/// `per` values.
pub(crate) fn set_uniform(
    p: &mut ProgramObj,
    loc: i32,
    count: usize,
    per: usize,
    matrix: bool,
    transpose: bool,
    v: &Values,
) -> std::result::Result<(), u32> {
    if loc == -1 {
        return Ok(());
    }
    let Some(linked) = p.linked.clone() else {
        return Err(GL_INVALID_OPERATION);
    };
    let Some(&(ui, elem)) = linked.locations.get(loc as usize) else {
        return Err(GL_INVALID_OPERATION);
    };
    let u = &linked.info.uniforms[ui];
    if count > 1 && !u.array {
        return Err(GL_INVALID_OPERATION);
    }
    let n = count.min((u.count - elem) as usize);
    if let Some(slot) = u.sampler {
        if v.is_float() || per != 1 {
            return Err(GL_INVALID_OPERATION);
        }
        for i in 0..n {
            if let Some(s) = p.sampler_units.get_mut(slot as usize + elem as usize + i) {
                *s = v.i(i);
            }
        }
        return Ok(());
    }
    let (expect, is_matrix) = match u.ty {
        Ty::V(_, lanes) => (lanes as usize, false),
        Ty::Mat(c, r) => (c as usize * r as usize, true),
        _ => return Err(GL_INVALID_OPERATION),
    };
    if expect != per || is_matrix != matrix {
        return Err(GL_INVALID_OPERATION);
    }
    match u.ty.base() {
        Some(Base::Float) if !v.is_float() => return Err(GL_INVALID_OPERATION),
        Some(Base::Int | Base::UInt) if v.is_float() => return Err(GL_INVALID_OPERATION),
        _ => {}
    }
    let buf = &mut p.uniforms;
    let mut put = |off: usize, bytes: [u8; 4]| {
        if off + 4 <= buf.len() {
            buf[off..off + 4].copy_from_slice(&bytes);
        }
    };
    for i in 0..n {
        let base = (u.offset + (elem + i as u32) * u.stride) as usize;
        let src = i * per;
        match u.ty {
            Ty::V(b, lanes) => {
                for c in 0..lanes as usize {
                    let bytes = match b {
                        Base::Float => v.f(src + c).to_le_bytes(),
                        Base::Bool => ((v.f(src + c) != 0.0) as i32).to_le_bytes(),
                        _ => v.i(src + c).to_le_bytes(),
                    };
                    put(base + 4 * c, bytes);
                }
            }
            Ty::Mat(cols, rows) => {
                let (cols, rows) = (cols as usize, rows as usize);
                for c in 0..cols {
                    for r in 0..rows {
                        let k = if transpose {
                            r * cols + c
                        } else {
                            c * rows + r
                        };
                        put(base + 16 * c + 4 * r, v.f(src + k).to_le_bytes());
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// A uniform's value, as floats.
fn uniform_value(p: &ProgramObj, loc: i32) -> Option<Vec<f32>> {
    let linked = p.linked.as_ref()?;
    let &(ui, elem) = linked.locations.get(loc as usize)?;
    let u = &linked.info.uniforms[ui];
    if let Some(slot) = u.sampler {
        return Some(vec![*p.sampler_units.get((slot + elem) as usize)? as f32]);
    }
    let base = (u.offset + elem * u.stride) as usize;
    let word = |off: usize| -> [u8; 4] {
        p.uniforms
            .get(off..off + 4)
            .map(|s| s.try_into().unwrap())
            .unwrap_or([0; 4])
    };
    let mut out = Vec::new();
    match u.ty {
        Ty::V(b, lanes) => {
            for c in 0..lanes as usize {
                let w = word(base + 4 * c);
                out.push(match b {
                    Base::Float => f32::from_le_bytes(w),
                    _ => i32::from_le_bytes(w) as f32,
                });
            }
        }
        Ty::Mat(cols, rows) => {
            for c in 0..cols as usize {
                for r in 0..rows as usize {
                    out.push(f32::from_le_bytes(word(base + 16 * c + 4 * r)));
                }
            }
        }
        _ => {}
    }
    Some(out)
}

fn is_float_uniform(p: &ProgramObj, loc: i32) -> bool {
    p.linked
        .as_ref()
        .and_then(|l| {
            l.locations
                .get(loc as usize)
                .map(|&(ui, _)| &l.info.uniforms[ui])
        })
        .is_some_and(|u| u.ty.base() == Some(Base::Float))
}

fn copy_string(s: &str, bufsize: i32, length: u64, out: u64) {
    if bufsize <= 0 || out == 0 {
        if length != 0 {
            write_slice(length, &[0i32]);
        }
        return;
    }
    let bytes = s.as_bytes();
    let n = bytes.len().min(bufsize as usize - 1);
    write_slice(out, &bytes[..n]);
    write_slice(out + n as u64, &[0u8]);
    if length != 0 {
        write_slice(length, &[n as i32]);
    }
}

fn shader_mut<'a>(st: &mut State, o: &'a mut Objects, name: u32) -> Option<&'a mut ShaderObj> {
    if o.programs.contains_key(&name) {
        st.set_error(GL_INVALID_OPERATION);
        return None;
    }
    match o.shaders.get_mut(&name) {
        Some(s) => Some(s),
        None => {
            st.set_error(GL_INVALID_VALUE);
            None
        }
    }
}

fn program_mut<'a>(st: &mut State, o: &'a mut Objects, name: u32) -> Option<&'a mut ProgramObj> {
    if o.shaders.contains_key(&name) {
        st.set_error(GL_INVALID_OPERATION);
        return None;
    }
    match o.programs.get_mut(&name) {
        Some(p) => Some(p),
        None => {
            st.set_error(GL_INVALID_VALUE);
            None
        }
    }
}

fn create_shader(m: &mut dyn Machine) -> Result<()> {
    let kind = uint(m, 0);
    let name = with_gl(0, |st, o| {
        if kind != GL_VERTEX_SHADER && kind != GL_FRAGMENT_SHADER {
            st.set_error(GL_INVALID_ENUM);
            return 0;
        }
        let n = o.name();
        o.shaders.insert(
            n,
            ShaderObj {
                kind,
                source: String::new(),
                compiled: None,
                compile_status: false,
                log: String::new(),
                delete_pending: false,
            },
        );
        n
    });
    ret(m, name as u64)
}

fn shader_source(m: &mut dyn Machine) -> Result<()> {
    let (name, count, strings, lengths) = (uint(m, 0), int(m, 1), m.x(2), m.x(3));
    let mut src = String::new();
    let ptrs: Vec<u64> = read_slice(strings, count.max(0) as usize);
    let lens: Vec<i32> = read_slice(
        lengths,
        if lengths != 0 {
            count.max(0) as usize
        } else {
            0
        },
    );
    for (i, &p) in ptrs.iter().enumerate() {
        match lens.get(i) {
            Some(&l) if l >= 0 => {
                let b: Vec<u8> = read_slice(p, l as usize);
                src.push_str(&String::from_utf8_lossy(&b));
            }
            // SAFETY: a NUL-terminated string.
            _ => src.push_str(&unsafe { cstr(p) }),
        }
    }
    with_gl((), |st, o| {
        if let Some(s) = shader_mut(st, o, name) {
            s.source = src;
        }
    });
    Ok(())
}

fn compile_shader(m: &mut dyn Machine) -> Result<()> {
    let name = uint(m, 0);
    with_gl((), |st, o| {
        let Some(s) = shader_mut(st, o, name) else {
            return;
        };
        let stage = if s.kind == GL_VERTEX_SHADER {
            glsl::Stage::Vertex
        } else {
            glsl::Stage::Fragment
        };
        match glsl::compile(stage, &s.source) {
            Ok(c) => {
                s.compiled = Some(c);
                s.compile_status = true;
                s.log.clear();
            }
            Err(e) => {
                crate::host::current()
                    .environment()
                    .log(&format!("cerise: GLSL compile error: {e}"));
                s.compiled = None;
                s.compile_status = false;
                s.log = format!("ERROR: 0:0: {e}\n");
            }
        }
    });
    Ok(())
}

fn get_shader_iv(m: &mut dyn Machine) -> Result<()> {
    let (name, pname, out) = (uint(m, 0), uint(m, 1), m.x(2));
    let v = with_gl(None, |st, o| {
        let s = shader_mut(st, o, name)?;
        Some(match pname {
            GL_SHADER_TYPE => s.kind as i32,
            GL_DELETE_STATUS => s.delete_pending as i32,
            GL_COMPILE_STATUS => s.compile_status as i32,
            GL_INFO_LOG_LENGTH => {
                if s.log.is_empty() {
                    0
                } else {
                    s.log.len() as i32 + 1
                }
            }
            GL_SHADER_SOURCE_LENGTH => {
                if s.source.is_empty() {
                    0
                } else {
                    s.source.len() as i32 + 1
                }
            }
            _ => {
                st.set_error(GL_INVALID_ENUM);
                return None;
            }
        })
    });
    if let Some(v) = v {
        write_slice(out, &[v]);
    }
    Ok(())
}

fn get_shader_text(m: &mut dyn Machine, log: bool) -> Result<()> {
    let (name, bufsize, length, out) = (uint(m, 0), int(m, 1), m.x(2), m.x(3));
    let text = with_gl(None, |st, o| {
        let s = shader_mut(st, o, name)?;
        Some(if log { s.log.clone() } else { s.source.clone() })
    });
    if let Some(t) = text {
        copy_string(&t, bufsize, length, out);
    }
    Ok(())
}

fn delete_shader(m: &mut dyn Machine) -> Result<()> {
    let name = uint(m, 0);
    with_gl((), |st, o| {
        if name == 0 {
            return;
        }
        if shader_mut(st, o, name).is_none() {
            return;
        }
        let attached = o.programs.values().any(|p| p.shaders.contains(&name));
        if attached {
            o.shaders.get_mut(&name).unwrap().delete_pending = true;
        } else {
            o.shaders.remove(&name);
        }
    });
    Ok(())
}

fn create_program(m: &mut dyn Machine) -> Result<()> {
    let name = with_gl(0, |_, o| {
        let n = o.name();
        o.programs.insert(
            n,
            ProgramObj {
                shaders: Vec::new(),
                bindings: HashMap::new(),
                linked: None,
                uniforms: Vec::new(),
                sampler_units: Vec::new(),
                link_status: false,
                validate_status: false,
                log: String::new(),
                delete_pending: false,
            },
        );
        n
    });
    ret(m, name as u64)
}

fn attach_shader(m: &mut dyn Machine) -> Result<()> {
    let (p, s) = (uint(m, 0), uint(m, 1));
    with_gl((), |st, o| {
        if shader_mut(st, o, s).is_none() {
            return;
        }
        let kind = o.shaders[&s].kind;
        let same_kind = |o: &Objects, x: &u32| o.shaders.get(x).is_some_and(|y| y.kind == kind);
        let Some(prog) = o.programs.get(&p) else {
            st.set_error(GL_INVALID_VALUE);
            return;
        };
        if prog.shaders.contains(&s) || prog.shaders.iter().any(|x| same_kind(o, x)) {
            st.set_error(GL_INVALID_OPERATION);
            return;
        }
        o.programs.get_mut(&p).unwrap().shaders.push(s);
    });
    Ok(())
}

fn release_shader(o: &mut Objects, s: u32) {
    let still = o.programs.values().any(|p| p.shaders.contains(&s));
    if !still && o.shaders.get(&s).is_some_and(|x| x.delete_pending) {
        o.shaders.remove(&s);
    }
}

fn detach_shader(m: &mut dyn Machine) -> Result<()> {
    let (p, s) = (uint(m, 0), uint(m, 1));
    with_gl((), |st, o| {
        let Some(prog) = program_mut(st, o, p) else {
            return;
        };
        let before = prog.shaders.len();
        prog.shaders.retain(|&x| x != s);
        if prog.shaders.len() == before {
            st.set_error(GL_INVALID_OPERATION);
            return;
        }
        release_shader(o, s);
    });
    Ok(())
}

fn link_program(m: &mut dyn Machine) -> Result<()> {
    let p = uint(m, 0);
    with_gl((), |st, o| {
        if program_mut(st, o, p).is_none() {
            return;
        }
        let prog = &o.programs[&p];
        let find = |kind| {
            prog.shaders
                .iter()
                .filter_map(|s| o.shaders.get(s))
                .find(|s| s.kind == kind)
        };
        let result = match (find(GL_VERTEX_SHADER), find(GL_FRAGMENT_SHADER)) {
            (Some(vs), Some(fs)) => match (&vs.compiled, &fs.compiled) {
                (Some(v), Some(f)) => Linked::link(v, f, &prog.bindings),
                _ => Err("a shader didn't compile".to_string()),
            },
            _ => Err("a program needs a vertex and a fragment shader".to_string()),
        };
        let prog = o.programs.get_mut(&p).unwrap();
        match result {
            Ok(l) => {
                prog.uniforms = vec![0; l.info.uniform_size as usize];
                prog.sampler_units = vec![0; l.info.sampler_slots as usize];
                prog.linked = Some(Arc::new(l));
                prog.link_status = true;
                prog.log.clear();
            }
            Err(e) => {
                crate::host::current()
                    .environment()
                    .log(&format!("cerise: GLSL link error: {e}"));
                prog.link_status = false;
                prog.log = format!("ERROR: {e}\n");
                // A failed link leaves the program in use as it was.
                if st.program != p {
                    prog.linked = None;
                }
            }
        }
    });
    Ok(())
}

fn use_program(m: &mut dyn Machine) -> Result<()> {
    let p = uint(m, 0);
    with_gl((), |st, o| {
        if p != 0 {
            let Some(prog) = program_mut(st, o, p) else {
                return;
            };
            if !prog.link_status {
                st.set_error(GL_INVALID_OPERATION);
                return;
            }
        }
        let old = std::mem::replace(&mut st.program, p);
        if old != 0 && old != p {
            maybe_delete_program(o, old);
        }
    });
    Ok(())
}

fn maybe_delete_program(o: &mut Objects, p: u32) {
    if o.programs.get(&p).is_some_and(|x| x.delete_pending) {
        let shaders = o.programs.remove(&p).map(|x| x.shaders).unwrap_or_default();
        for s in shaders {
            release_shader(o, s);
        }
    }
}

fn delete_program(m: &mut dyn Machine) -> Result<()> {
    let p = uint(m, 0);
    with_gl((), |st, o| {
        if p == 0 || program_mut(st, o, p).is_none() {
            return;
        }
        o.programs.get_mut(&p).unwrap().delete_pending = true;
        if st.program != p {
            maybe_delete_program(o, p);
        }
    });
    Ok(())
}

fn get_program_iv(m: &mut dyn Machine) -> Result<()> {
    let (name, pname, out) = (uint(m, 0), uint(m, 1), m.x(2));
    let v = with_gl(None, |st, o| {
        let p = program_mut(st, o, name)?;
        let l = p.linked.clone();
        Some(match pname {
            GL_DELETE_STATUS => p.delete_pending as i32,
            GL_LINK_STATUS => p.link_status as i32,
            GL_VALIDATE_STATUS => p.validate_status as i32,
            GL_INFO_LOG_LENGTH => {
                if p.log.is_empty() {
                    0
                } else {
                    p.log.len() as i32 + 1
                }
            }
            GL_ATTACHED_SHADERS => p.shaders.len() as i32,
            GL_ACTIVE_ATTRIBUTES => l.map_or(0, |l| l.info.attributes.len() as i32),
            GL_ACTIVE_ATTRIBUTE_MAX_LENGTH => l.map_or(0, |l| {
                l.info
                    .attributes
                    .iter()
                    .map(|a| a.name.len() as i32 + 1)
                    .max()
                    .unwrap_or(0)
            }),
            GL_ACTIVE_UNIFORMS => l.map_or(0, |l| l.info.uniforms.len() as i32),
            GL_ACTIVE_UNIFORM_MAX_LENGTH => l.map_or(0, |l| {
                l.info
                    .uniforms
                    .iter()
                    .map(|a| a.name.len() as i32 + 1)
                    .max()
                    .unwrap_or(0)
            }),
            _ => {
                st.set_error(GL_INVALID_ENUM);
                return None;
            }
        })
    });
    if let Some(v) = v {
        write_slice(out, &[v]);
    }
    Ok(())
}

fn get_program_info_log(m: &mut dyn Machine) -> Result<()> {
    let (name, bufsize, length, out) = (uint(m, 0), int(m, 1), m.x(2), m.x(3));
    let text = with_gl(None, |st, o| Some(program_mut(st, o, name)?.log.clone()));
    if let Some(t) = text {
        copy_string(&t, bufsize, length, out);
    }
    Ok(())
}

fn get_attached_shaders(m: &mut dyn Machine) -> Result<()> {
    let (name, max, count, out) = (uint(m, 0), int(m, 1), m.x(2), m.x(3));
    let list = with_gl(None, |st, o| {
        Some(program_mut(st, o, name)?.shaders.clone())
    });
    if let Some(l) = list {
        let n = l.len().min(max.max(0) as usize);
        write_slice(out, &l[..n]);
        if count != 0 {
            write_slice(count, &[n as i32]);
        }
    }
    Ok(())
}

fn bind_attrib_location(m: &mut dyn Machine) -> Result<()> {
    let (p, index, name) = (uint(m, 0), uint(m, 1), m.x(2));
    // SAFETY: a NUL-terminated name.
    let name = unsafe { cstr(name) };
    with_gl((), |st, o| {
        if index as usize >= super::MAX_ATTRIBS {
            st.set_error(GL_INVALID_VALUE);
            return;
        }
        if name.starts_with("gl_") {
            st.set_error(GL_INVALID_OPERATION);
            return;
        }
        if let Some(prog) = program_mut(st, o, p) {
            prog.bindings.insert(name, index);
        }
    });
    Ok(())
}

fn linked_of(st: &mut State, o: &mut Objects, p: u32) -> Option<Arc<Linked>> {
    let prog = program_mut(st, o, p)?;
    match prog.linked.clone() {
        Some(l) => Some(l),
        None => {
            st.set_error(GL_INVALID_OPERATION);
            None
        }
    }
}

fn get_attrib_location(m: &mut dyn Machine) -> Result<()> {
    let (p, name) = (uint(m, 0), m.x(1));
    // SAFETY: a NUL-terminated name.
    let name = unsafe { cstr(name) };
    let loc = with_gl(-1, |st, o| {
        let Some(l) = linked_of(st, o, p) else {
            return -1;
        };
        l.info
            .attributes
            .iter()
            .find(|a| a.name == name)
            .map_or(-1, |a| a.location as i32)
    });
    ret(m, loc as i64 as u64)
}

fn get_uniform_location(m: &mut dyn Machine) -> Result<()> {
    let (p, name) = (uint(m, 0), m.x(1));
    // SAFETY: a NUL-terminated name.
    let name = unsafe { cstr(name) };
    let loc = with_gl(-1, |st, o| {
        linked_of(st, o, p).map_or(-1, |l| l.location(&name))
    });
    ret(m, loc as i64 as u64)
}

fn get_active(m: &mut dyn Machine, uniform: bool) -> Result<()> {
    let (p, index, bufsize, length, size, ty, name) = (
        uint(m, 0),
        uint(m, 1),
        int(m, 2),
        m.x(3),
        m.x(4),
        m.x(5),
        m.x(6),
    );
    let found = with_gl(None, |st, o| {
        let l = linked_of(st, o, p)?;
        let r = if uniform {
            l.info
                .uniforms
                .get(index as usize)
                .map(|u| (u.name.clone(), u.count as i32, u.ty.gl_type()))
        } else {
            l.info
                .attributes
                .get(index as usize)
                .map(|a| (a.name.clone(), 1, a.ty.gl_type()))
        };
        if r.is_none() {
            st.set_error(GL_INVALID_VALUE);
        }
        r
    });
    if let Some((n, count, t)) = found {
        copy_string(&n, bufsize, length, name);
        write_slice(size, &[count]);
        write_slice(ty, &[t]);
    }
    Ok(())
}

/// Sets a uniform of the current program.
fn uniform(
    st: &mut State,
    o: &mut Objects,
    loc: i32,
    count: usize,
    per: usize,
    matrix: bool,
    transpose: bool,
    v: Values,
) {
    if st.program == 0 {
        if loc != -1 {
            st.set_error(GL_INVALID_OPERATION);
        }
        return;
    }
    let Some(prog) = o.programs.get_mut(&st.program) else {
        return;
    };
    if let Err(e) = set_uniform(prog, loc, count, per, matrix, transpose, &v) {
        st.set_error(e);
    }
}

macro_rules! uniform_f {
    ($n:expr) => {
        |m: &mut dyn Machine| {
            let loc = int(m, 0);
            let v: Vec<f32> = (0..$n).map(|i| float(m, i)).collect();
            with_gl((), |st, o| {
                uniform(st, o, loc, 1, $n, false, false, Values::F(v))
            });
            Ok(())
        }
    };
}

macro_rules! uniform_i {
    ($n:expr) => {
        |m: &mut dyn Machine| {
            let loc = int(m, 0);
            let v: Vec<i32> = (0..$n).map(|i| int(m, 1 + i)).collect();
            with_gl((), |st, o| {
                uniform(st, o, loc, 1, $n, false, false, Values::I(v))
            });
            Ok(())
        }
    };
}

macro_rules! uniform_fv {
    ($n:expr) => {
        |m: &mut dyn Machine| {
            let (loc, count, ptr) = (int(m, 0), int(m, 1).max(0) as usize, m.x(2));
            let v: Vec<f32> = read_slice(ptr, count * $n);
            with_gl((), |st, o| {
                uniform(st, o, loc, count, $n, false, false, Values::F(v))
            });
            Ok(())
        }
    };
}

macro_rules! uniform_iv {
    ($n:expr) => {
        |m: &mut dyn Machine| {
            let (loc, count, ptr) = (int(m, 0), int(m, 1).max(0) as usize, m.x(2));
            let v: Vec<i32> = read_slice(ptr, count * $n);
            with_gl((), |st, o| {
                uniform(st, o, loc, count, $n, false, false, Values::I(v))
            });
            Ok(())
        }
    };
}

macro_rules! uniform_matrix {
    ($n:expr) => {
        |m: &mut dyn Machine| {
            let (loc, count, transpose, ptr) = (
                int(m, 0),
                int(m, 1).max(0) as usize,
                m.x(2) & 0xff != 0,
                m.x(3),
            );
            let v: Vec<f32> = read_slice(ptr, count * $n * $n);
            with_gl((), |st, o| {
                uniform(st, o, loc, count, $n * $n, true, transpose, Values::F(v))
            });
            Ok(())
        }
    };
}

fn get_uniform(m: &mut dyn Machine, as_float: bool) -> Result<()> {
    let (p, loc, out) = (uint(m, 0), int(m, 1), m.x(2));
    let v = with_gl(None, |st, o| {
        let prog = program_mut(st, o, p)?;
        let float = is_float_uniform(prog, loc);
        match uniform_value(prog, loc) {
            Some(v) => Some((v, float)),
            None => {
                st.set_error(GL_INVALID_OPERATION);
                None
            }
        }
    });
    if let Some((v, _)) = v {
        if as_float {
            write_slice(out, &v);
        } else {
            let ints: Vec<i32> = v.iter().map(|&x| x as i32).collect();
            write_slice(out, &ints);
        }
    }
    Ok(())
}

fn validate_program(m: &mut dyn Machine) -> Result<()> {
    let p = uint(m, 0);
    with_gl((), |st, o| {
        if let Some(prog) = program_mut(st, o, p) {
            prog.validate_status = prog.link_status;
        }
    });
    Ok(())
}

fn is_kind(m: &mut dyn Machine, program: bool) -> Result<()> {
    let n = uint(m, 0);
    let v = with_gl(false, |_, o| {
        if program {
            o.programs.contains_key(&n)
        } else {
            o.shaders.contains_key(&n)
        }
    });
    ret(m, v as u64)
}

fn precision_format(m: &mut dyn Machine) -> Result<()> {
    let (precision, range, out) = (uint(m, 1), m.x(2), m.x(3));
    let (r, p): ([i32; 2], i32) = match precision {
        GL_LOW_FLOAT | GL_MEDIUM_FLOAT | GL_HIGH_FLOAT => ([127, 127], 23),
        _ => ([31, 30], 0),
    };
    write_slice(range, &r);
    write_slice(out, &[p]);
    Ok(())
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_glCreateShader", create_shader),
        ("_glShaderSource", shader_source),
        ("_glCompileShader", compile_shader),
        ("_glGetShaderiv", get_shader_iv),
        ("_glGetShaderInfoLog", |m| get_shader_text(m, true)),
        ("_glGetShaderSource", |m| get_shader_text(m, false)),
        ("_glDeleteShader", delete_shader),
        ("_glIsShader", |m| is_kind(m, false)),
        ("_glReleaseShaderCompiler", |_| Ok(())),
        ("_glShaderBinary", |_| {
            with_gl((), |st, _| st.set_error(GL_INVALID_ENUM));
            Ok(())
        }),
        ("_glGetShaderPrecisionFormat", precision_format),
        ("_glCreateProgram", create_program),
        ("_glAttachShader", attach_shader),
        ("_glDetachShader", detach_shader),
        ("_glLinkProgram", link_program),
        ("_glUseProgram", use_program),
        ("_glDeleteProgram", delete_program),
        ("_glIsProgram", |m| is_kind(m, true)),
        ("_glValidateProgram", validate_program),
        ("_glGetProgramiv", get_program_iv),
        ("_glGetProgramInfoLog", get_program_info_log),
        ("_glGetAttachedShaders", get_attached_shaders),
        ("_glBindAttribLocation", bind_attrib_location),
        ("_glGetAttribLocation", get_attrib_location),
        ("_glGetUniformLocation", get_uniform_location),
        ("_glGetActiveAttrib", |m| get_active(m, false)),
        ("_glGetActiveUniform", |m| get_active(m, true)),
        ("_glGetUniformfv", |m| get_uniform(m, true)),
        ("_glGetUniformiv", |m| get_uniform(m, false)),
        ("_glUniform1f", uniform_f!(1)),
        ("_glUniform2f", uniform_f!(2)),
        ("_glUniform3f", uniform_f!(3)),
        ("_glUniform4f", uniform_f!(4)),
        ("_glUniform1i", uniform_i!(1)),
        ("_glUniform2i", uniform_i!(2)),
        ("_glUniform3i", uniform_i!(3)),
        ("_glUniform4i", uniform_i!(4)),
        ("_glUniform1fv", uniform_fv!(1)),
        ("_glUniform2fv", uniform_fv!(2)),
        ("_glUniform3fv", uniform_fv!(3)),
        ("_glUniform4fv", uniform_fv!(4)),
        ("_glUniform1iv", uniform_iv!(1)),
        ("_glUniform2iv", uniform_iv!(2)),
        ("_glUniform3iv", uniform_iv!(3)),
        ("_glUniform4iv", uniform_iv!(4)),
        ("_glUniformMatrix2fv", uniform_matrix!(2)),
        ("_glUniformMatrix3fv", uniform_matrix!(3)),
        ("_glUniformMatrix4fv", uniform_matrix!(4)),
    ]
}
