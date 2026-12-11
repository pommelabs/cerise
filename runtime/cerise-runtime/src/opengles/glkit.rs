//! GLKit's classes: `GLKView`, `GLKViewController`, `GLKBaseEffect` and
//! its property objects, and `GLKTextureLoader`. Written from Apple's GLKit
//! documentation.
//!
//! A `GLKView` keeps a framebuffer whose colour renderbuffer takes its
//! storage from the view's `CAEAGLLayer`, draws into it when it is
//! displayed and presents it, as an app using EAGL directly would.
//! `GLKBaseEffect` is OpenGL ES 1.1's fixed function made from the
//! effect's properties ([`super::es1`]), as a program bound with the
//! attribute numbers `GLKVertexAttrib` names.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use cerise_abi::{HostFn, Machine, Result};

use super::eagl::{context_of, with_context};
use super::enums::*;
use super::es1::{self, transform, Bindings, Es1, Light, Mat, IDENTITY};
use super::glkmath::{read_f32s, ret_hfa, ret_indirect};
use super::{ret, with_gl, Attachment, Framebuffer, ProgramObj, Renderbuffer, Tex};
use crate::foundation::{self, props, runloop};
use crate::metal::texture as mtex;
use crate::objc::{self, Class, Id, Sel};

// ---- Stored float properties -----------------------------------------------------

/// How a property is passed.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// `float`, `GLKVector2`..`GLKVector4`: in `s0`..`s3`.
    Floats(usize),
    /// `GLKMatrix4`: by reference, returned through `x8`.
    Matrix,
    /// `GLboolean`.
    Bool,
    /// `GLint`, `GLuint`, `GLenum`.
    Int,
}

#[derive(Clone)]
struct Field {
    kind: Kind,
    default: Vec<f32>,
}

#[derive(Default)]
struct Fields(HashMap<Sel, Vec<f32>>);

impl objc::Payload for Fields {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default)]
struct Declared {
    fields: HashMap<(Class, Sel), Field>,
    setters: HashMap<Sel, Sel>,
}

crate::process_local! {
    static DECLARED: Mutex<Declared> = Mutex::new(Declared::default());
}

fn declared(obj: Id, getter: Sel) -> Option<Field> {
    let mut cls = objc::isa(obj);
    while cls != 0 {
        let f = DECLARED.with(|d| d.lock().unwrap().fields.get(&(cls, getter)).cloned());
        if f.is_some() {
            return f;
        }
        cls = objc::superclass(cls);
    }
    None
}

/// A property's value, or its default.
fn value(obj: Id, name: &str) -> Vec<f32> {
    let sel = objc::sel(name);
    let stored = objc::try_payload(obj, |f: &mut Fields| f.0.get(&sel).cloned()).flatten();
    stored
        .or_else(|| declared(obj, sel).map(|f| f.default))
        .unwrap_or_default()
}

fn v4(v: &[f32]) -> [f32; 4] {
    std::array::from_fn(|i| v.get(i).copied().unwrap_or(0.0))
}

fn flag(obj: Id, name: &str) -> bool {
    value(obj, name).first().is_some_and(|&v| v != 0.0)
}

fn int_value(obj: Id, name: &str) -> i64 {
    value(obj, name).first().map_or(0, |&v| v as i64)
}

fn matrix(obj: Id, name: &str) -> Mat {
    if obj == 0 {
        return IDENTITY;
    }
    let v = value(obj, name);
    if v.len() == 16 {
        std::array::from_fn(|i| v[i])
    } else {
        IDENTITY
    }
}

fn get_field(m: &mut dyn Machine) -> Result<()> {
    let (obj, sel) = (m.x(0), m.x(1));
    let Some(f) = declared(obj, sel) else {
        return ret(m, 0);
    };
    let v = objc::try_payload(obj, |p: &mut Fields| p.0.get(&sel).cloned())
        .flatten()
        .unwrap_or(f.default);
    match f.kind {
        Kind::Floats(_) => ret_hfa(m, &v),
        Kind::Matrix => ret_indirect(m, &v),
        Kind::Bool | Kind::Int => ret(m, v[0] as i64 as u64),
    }
}

fn set_field(m: &mut dyn Machine) -> Result<()> {
    let (obj, sel) = (m.x(0), m.x(1));
    let Some(getter) = DECLARED.with(|d| d.lock().unwrap().setters.get(&sel).copied()) else {
        return Ok(());
    };
    let Some(f) = declared(obj, getter) else {
        return Ok(());
    };
    let v = match f.kind {
        Kind::Floats(n) => (0..n).map(|i| super::float(m, i)).collect(),
        Kind::Matrix => read_f32s::<16>(m.x(2)).to_vec(),
        Kind::Bool => vec![(m.x(2) & 0xff != 0) as u8 as f32],
        Kind::Int => vec![m.x(2) as u32 as i32 as f32],
    };
    objc::payload(obj, |p: &mut Fields| p.0.insert(getter, v));
    Ok(())
}

fn declare(cls: Class, name: &str, kind: Kind, default: &[f32]) {
    let getter = objc::sel(name);
    let mut c = name.chars();
    let first = c.next().map(|f| f.to_ascii_uppercase()).unwrap_or_default();
    let setter_name = format!("set{first}{}:", c.as_str());
    let setter = objc::sel(&setter_name);
    DECLARED.with(|d| {
        let mut d = d.lock().unwrap();
        d.fields.insert(
            (cls, getter),
            Field {
                kind,
                default: default.to_vec(),
            },
        );
        d.setters.insert(setter, getter);
    });
    objc::add_method(cls, name, get_field as HostFn);
    objc::add_method(cls, &setter_name, set_field as HostFn);
}

fn colors(cls: Class, list: &[(&str, [f32; 4])]) {
    for (n, d) in list {
        declare(cls, n, Kind::Floats(4), d);
    }
}

fn floats(cls: Class, list: &[(&str, f32)]) {
    for (n, d) in list {
        declare(cls, n, Kind::Floats(1), &[*d]);
    }
}

/// Makes `cls`'s instance and stores it as `obj`'s object property `name`.
fn child(m: &mut dyn Machine, obj: Id, name: &str, cls: &str) -> Result<Id> {
    let cls = objc::class_named(cls).unwrap_or(0);
    let c = objc::send(m, cls, "new", &[])?;
    props::set_object(m, obj, name, c)?;
    objc::release(m, c)?;
    Ok(c)
}

// ---- GLKBaseEffect ------------------------------------------------------------------

const TEXTURES: [&str; 2] = ["texture2d0", "texture2d1"];

fn effect_init(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    child(m, obj, "transform", "GLKEffectPropertyTransform")?;
    for i in 0..3 {
        child(m, obj, &format!("light{i}"), "GLKEffectPropertyLight")?;
    }
    child(m, obj, "material", "GLKEffectPropertyMaterial")?;
    let t0 = child(m, obj, TEXTURES[0], "GLKEffectPropertyTexture")?;
    let t1 = child(m, obj, TEXTURES[1], "GLKEffectPropertyTexture")?;
    child(m, obj, "fog", "GLKEffectPropertyFog")?;
    let order = foundation::array(&[t0, t1]);
    props::set_object(m, obj, "textureOrder", order)?;
    ret(m, obj)
}

/// The fixed-function state an effect stands for.
struct EffectState {
    e: Es1,
    lights: [bool; 3],
    color_material: bool,
    fog: bool,
    constant_color: bool,
    textures: [u32; es1::UNITS],
}

fn effect_state(fx: Id) -> EffectState {
    let mut e = Es1::default();
    let tr = props::get(fx, "transform");
    e.modelview = vec![matrix(tr, "modelviewMatrix")];
    e.projection = vec![matrix(tr, "projectionMatrix")];
    let mut lights = [false; 3];
    for (i, on) in lights.iter_mut().enumerate() {
        let l = props::get(fx, &format!("light{i}"));
        if l == 0 {
            continue;
        }
        *on = flag(l, "enabled");
        // The light's transform places it, as `glLight` uses the
        // modelview matrix current when the position is set.
        let lt = matrix(props::get(l, "transform"), "modelviewMatrix");
        let d = v4(&value(l, "spotDirection"));
        let d = transform(&lt, [d[0], d[1], d[2], 0.0]);
        let one = |n: &str| value(l, n).first().copied().unwrap_or(0.0);
        e.lights[i] = Light {
            ambient: v4(&value(l, "ambientColor")),
            diffuse: v4(&value(l, "diffuseColor")),
            specular: v4(&value(l, "specularColor")),
            position: transform(&lt, v4(&value(l, "position"))),
            spot_direction: [d[0], d[1], d[2]],
            spot_exponent: one("spotExponent"),
            spot_cutoff: one("spotCutoff"),
            attenuation: [
                one("constantAttenuation"),
                one("linearAttenuation"),
                one("quadraticAttenuation"),
            ],
        };
    }
    e.model_ambient = v4(&value(fx, "lightModelAmbientColor"));
    e.two_side = flag(fx, "lightModelTwoSided");
    let mat = props::get(fx, "material");
    if mat != 0 {
        e.material = [
            v4(&value(mat, "ambientColor")),
            v4(&value(mat, "diffuseColor")),
            v4(&value(mat, "specularColor")),
            v4(&value(mat, "emissiveColor")),
        ];
        e.shininess = value(mat, "shininess").first().copied().unwrap_or(0.0);
    }
    let mut textures = [0; es1::UNITS];
    for (u, name) in TEXTURES.iter().enumerate() {
        let t = props::get(fx, name);
        if t == 0 || !flag(t, "enabled") {
            continue;
        }
        let tex = int_value(t, "name") as u32;
        if tex == 0 || int_value(t, "target") as u32 != GL_TEXTURE_2D {
            continue;
        }
        textures[u] = tex;
        e.texture_enabled[u] = true;
        e.env[u].mode = match int_value(t, "envMode") {
            0 => GL_REPLACE,
            2 => GL_DECAL,
            _ => GL_MODULATE,
        };
    }
    let fog = props::get(fx, "fog");
    let fog_on = fog != 0 && flag(fog, "enabled");
    if fog_on {
        let one = |n: &str| value(fog, n).first().copied().unwrap_or(0.0);
        e.fog = [one("density"), one("start"), one("end")];
        e.fog_mode = match int_value(fog, "mode") {
            1 => GL_EXP2,
            2 => GL_LINEAR,
            _ => GL_EXP,
        };
        e.fog_color = v4(&value(fog, "color"));
    }
    e.color = v4(&value(fx, "constantColor"));
    EffectState {
        e,
        lights,
        color_material: flag(fx, "colorMaterialEnabled"),
        fog: fog_on,
        constant_color: flag(fx, "useConstantColor"),
        textures,
    }
}

/// Marks the programs effects make, so one is never taken for an app's.
const EFFECT_PROGRAM: &str = "GLKBaseEffect";

fn prepare_to_draw(m: &mut dyn Machine) -> Result<()> {
    let fx = m.x(0);
    let s = effect_state(fx);
    let lighting = s.lights.iter().any(|&l| l);
    let enabled = |cap: u32| match cap {
        GL_LIGHTING => lighting,
        c if (GL_LIGHT0..GL_LIGHT0 + 3).contains(&c) => s.lights[(c - GL_LIGHT0) as usize],
        GL_COLOR_MATERIAL => s.color_material,
        GL_NORMALIZE => true,
        GL_FOG => s.fog,
        _ => false,
    };
    let old = props::get(fx, "_program") as u32;
    let name = with_gl(0, |st, o| {
        let k = es1::key_for(&s.e, &enabled, o, &s.textures, false, s.constant_color);
        let Some(linked) = es1::linked_for(&k, Bindings::GLKit) else {
            return 0;
        };
        let (uniforms, sampler_units) = es1::uniforms_for(&s.e, &k, &linked);
        let ours = o
            .programs
            .get(&old)
            .is_some_and(|p| p.log == EFFECT_PROGRAM && p.shaders.is_empty());
        let name = if ours { old } else { o.name() };
        o.programs.insert(
            name,
            ProgramObj {
                shaders: Vec::new(),
                bindings: HashMap::new(),
                linked: Some(linked),
                uniforms,
                sampler_units,
                link_status: true,
                validate_status: true,
                log: EFFECT_PROGRAM.into(),
                delete_pending: false,
            },
        );
        st.program = name;
        for (u, &t) in s.textures.iter().enumerate() {
            if t != 0 {
                st.units[u].texture_2d = t;
            }
        }
        name
    });
    if name != 0 {
        props::set_raw(fx, "_program", name as u64);
    }
    Ok(())
}

fn setup_effects() {
    use objc::{add_method as im, define_class};
    let nsobject = foundation::nsobject();
    let base = define_class("GLKEffectProperty", Some(nsobject), true);

    let tr = define_class("GLKEffectPropertyTransform", Some(base), true);
    declare(tr, "modelviewMatrix", Kind::Matrix, &IDENTITY);
    declare(tr, "projectionMatrix", Kind::Matrix, &IDENTITY);
    im(tr, "normalMatrix", |m| {
        let mv = matrix(m.x(0), "modelviewMatrix");
        let n = es1::normal_matrix(&mv);
        ret_indirect(m, &n)
    });

    let light = define_class("GLKEffectPropertyLight", Some(base), true);
    declare(light, "enabled", Kind::Bool, &[0.0]);
    colors(
        light,
        &[
            ("position", [0.0, 0.0, 1.0, 0.0]),
            ("ambientColor", [0.0, 0.0, 0.0, 1.0]),
            ("diffuseColor", [1.0; 4]),
            ("specularColor", [1.0; 4]),
        ],
    );
    declare(light, "spotDirection", Kind::Floats(3), &[0.0, 0.0, -1.0]);
    floats(
        light,
        &[
            ("spotExponent", 0.0),
            ("spotCutoff", 180.0),
            ("constantAttenuation", 1.0),
            ("linearAttenuation", 0.0),
            ("quadraticAttenuation", 0.0),
        ],
    );
    props::objects(light, &["transform"]);
    im(light, "init", |m| {
        let obj = m.x(0);
        child(m, obj, "transform", "GLKEffectPropertyTransform")?;
        ret(m, obj)
    });

    let material = define_class("GLKEffectPropertyMaterial", Some(base), true);
    colors(
        material,
        &[
            ("ambientColor", [0.2, 0.2, 0.2, 1.0]),
            ("diffuseColor", [0.8, 0.8, 0.8, 1.0]),
            ("specularColor", [0.0, 0.0, 0.0, 1.0]),
            ("emissiveColor", [0.0, 0.0, 0.0, 1.0]),
        ],
    );
    floats(material, &[("shininess", 0.0)]);

    let texture = define_class("GLKEffectPropertyTexture", Some(base), true);
    declare(texture, "enabled", Kind::Bool, &[1.0]);
    declare(texture, "name", Kind::Int, &[0.0]);
    declare(texture, "target", Kind::Int, &[GL_TEXTURE_2D as f32]);
    // GLKTextureEnvModeModulate.
    declare(texture, "envMode", Kind::Int, &[1.0]);

    let fog = define_class("GLKEffectPropertyFog", Some(base), true);
    declare(fog, "enabled", Kind::Bool, &[0.0]);
    declare(fog, "mode", Kind::Int, &[0.0]);
    colors(fog, &[("color", [0.0; 4])]);
    floats(fog, &[("density", 1.0), ("start", 0.0), ("end", 1.0)]);

    let fx = define_class("GLKBaseEffect", Some(nsobject), true);
    declare(fx, "colorMaterialEnabled", Kind::Bool, &[0.0]);
    declare(fx, "lightModelTwoSided", Kind::Bool, &[0.0]);
    declare(fx, "useConstantColor", Kind::Bool, &[0.0]);
    declare(fx, "lightingType", Kind::Int, &[0.0]);
    colors(
        fx,
        &[
            ("lightModelAmbientColor", [0.2, 0.2, 0.2, 1.0]),
            ("constantColor", [1.0; 4]),
        ],
    );
    let mut owned = vec!["transform", "light0", "light1", "light2", "material", "fog"];
    owned.extend(TEXTURES);
    props::objects(fx, &owned);
    props::copies(fx, &["textureOrder", "label"]);
    im(fx, "init", effect_init);
    im(fx, "prepareToDraw", prepare_to_draw);
}

// ---- GLKView -------------------------------------------------------------------------

/// A view's drawable: its framebuffer, renderbuffers and size in pixels.
#[derive(Clone, Copy, Default)]
struct Drawable {
    context: Id,
    framebuffer: u32,
    color: u32,
    depth: u32,
    width: u32,
    height: u32,
}

crate::process_local! {
    static DRAWABLES: Mutex<HashMap<Id, Drawable>> = Mutex::new(HashMap::new());
}

fn drawable(view: Id) -> Option<Drawable> {
    DRAWABLES.with(|d| d.lock().unwrap().get(&view).copied())
}

/// The view's size in pixels.
fn pixel_size(m: &mut dyn Machine, view: Id) -> Result<(u32, u32, Id)> {
    let layer = crate::quartzcore::layer::layer_of(m, view)?;
    // A GLKView draws at the screen's scale unless the app chose another.
    let set = props::get(view, "_contentScaleFactor");
    let scale = if set != 0 {
        f64::from_bits(set)
    } else {
        crate::env::scale()
    };
    props::set_raw(layer, "contentsScale", scale.to_bits());
    let (w, h) = crate::quartzcore::layer::bounds_size(layer);
    Ok((
        (w * scale).round().max(0.0) as u32,
        (h * scale).round().max(0.0) as u32,
        layer,
    ))
}

fn delete_drawable(m: &mut dyn Machine, view: Id) -> Result<()> {
    let Some(d) = DRAWABLES.with(|t| t.lock().unwrap().remove(&view)) else {
        return Ok(());
    };
    let Some(ctx) = context_of(d.context) else {
        return Ok(());
    };
    let surfaces = with_context(&ctx, |st, o| {
        super::draw::flush(st, o);
        o.framebuffers.remove(&d.framebuffer);
        let mut s = Vec::new();
        for rb in [d.color, d.depth] {
            if let Some(r) = o.renderbuffers.remove(&rb) {
                s.push(r.surface);
            }
        }
        if st.draw_framebuffer == d.framebuffer {
            st.draw_framebuffer = 0;
        }
        if st.read_framebuffer == d.framebuffer {
            st.read_framebuffer = 0;
        }
        s
    });
    for s in surfaces {
        if s != 0 {
            objc::release(m, s)?;
        }
    }
    Ok(())
}

/// The view's drawable, made (again) for its context and size.
fn ensure_drawable(m: &mut dyn Machine, view: Id) -> Result<Option<Drawable>> {
    let context = props::get(view, "context");
    let Some(ctx) = context_of(context) else {
        return Ok(None);
    };
    let (w, h, layer) = pixel_size(m, view)?;
    if let Some(d) = drawable(view) {
        if d.context == context && d.width == w && d.height == h {
            return Ok(Some(d));
        }
        delete_drawable(m, view)?;
    }
    if w == 0 || h == 0 {
        return Ok(None);
    }
    let depth_format = props::get(view, "drawableDepthFormat");
    let stencil = props::get(view, "drawableStencilFormat") != 0;
    let d = with_context(&ctx, |_, o| {
        let color = o.name();
        o.renderbuffers.insert(
            color,
            Renderbuffer {
                image: Some(Arc::new(super::pixels::new_texture(
                    w,
                    h,
                    mtex::RGBA8_UNORM,
                ))),
                internal_format: GL_RGBA8_OES,
                samples: 0,
                layer,
                surface: 0,
            },
        );
        let depth = if depth_format != 0 || stencil {
            let name = o.name();
            let (format, internal) = if stencil {
                (mtex::DEPTH32_FLOAT_STENCIL8, GL_DEPTH24_STENCIL8_OES)
            } else {
                (mtex::DEPTH32_FLOAT, GL_DEPTH_COMPONENT24_OES)
            };
            o.renderbuffers.insert(
                name,
                Renderbuffer {
                    image: Some(Arc::new(super::pixels::new_texture(w, h, format))),
                    internal_format: internal,
                    ..Default::default()
                },
            );
            name
        } else {
            0
        };
        let framebuffer = o.name();
        let rb = |n: u32, on: bool| {
            if on {
                Attachment::Renderbuffer(n)
            } else {
                Attachment::None
            }
        };
        o.framebuffers.insert(
            framebuffer,
            Framebuffer {
                color: Attachment::Renderbuffer(color),
                depth: rb(depth, depth_format != 0 || stencil),
                stencil: rb(depth, stencil),
            },
        );
        Drawable {
            context,
            framebuffer,
            color,
            depth,
            width: w,
            height: h,
        }
    });
    DRAWABLES.with(|t| t.lock().unwrap().insert(view, d));
    Ok(Some(d))
}

fn bind_drawable(m: &mut dyn Machine, view: Id) -> Result<Option<Drawable>> {
    let Some(d) = ensure_drawable(m, view)? else {
        return Ok(None);
    };
    if let Some(ctx) = context_of(d.context) {
        with_context(&ctx, |st, _| {
            st.draw_framebuffer = d.framebuffer;
            st.read_framebuffer = d.framebuffer;
            st.viewport = [0, 0, d.width as i32, d.height as i32];
        });
    }
    Ok(Some(d))
}

fn bounds(m: &mut dyn Machine, view: Id) -> Result<[f64; 4]> {
    let layer = crate::quartzcore::layer::layer_of(m, view)?;
    let (w, h) = crate::quartzcore::layer::bounds_size(layer);
    Ok([0.0, 0.0, w, h])
}

/// Draws the view's contents and presents them.
fn display(m: &mut dyn Machine, view: Id) -> Result<()> {
    let context = props::get(view, "context");
    if context == 0 {
        return Ok(());
    }
    let eagl = objc::class_named("EAGLContext").unwrap_or(0);
    objc::send(m, eagl, "setCurrentContext:", &[context])?;
    let Some(d) = bind_drawable(m, view)? else {
        return Ok(());
    };
    let rect = bounds(m, view)?;
    let delegate = props::get(view, "delegate");
    if delegate != 0 && objc::responds_to(delegate, objc::sel("glkView:drawInRect:")) {
        objc::send_f(m, delegate, "glkView:drawInRect:", &[view], &rect)?;
    } else {
        objc::send_f(m, view, "drawRect:", &[], &rect)?;
    }
    if let Some(ctx) = context_of(context) {
        with_context(&ctx, |st, _| st.renderbuffer = d.color);
    }
    super::draw::present(m, context)?;
    Ok(())
}

/// `snapshot`: draws the view and returns its pixels as a `UIImage`.
fn snapshot(m: &mut dyn Machine) -> Result<()> {
    let view = m.x(0);
    display(m, view)?;
    let image = drawable(view).and_then(|d| {
        let ctx = context_of(d.context)?;
        with_context(&ctx, |_, o| {
            o.renderbuffers.get(&d.color).and_then(|r| r.image.clone())
        })
    });
    let Some(t) = image else {
        return ret(m, 0);
    };
    let (w, h) = (t.width as usize, t.height as usize);
    let mut rgba = Vec::with_capacity(w * h * 4);
    // GL rows are bottom-up.
    for y in (0..h).rev() {
        for x in 0..w {
            let c = t.read(x, y);
            rgba.extend(c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8));
        }
    }
    let bitmap = crate::graphics::Bitmap {
        width: w as u32,
        height: h as u32,
        rgba,
    };
    let scale = crate::env::scale();
    let img = crate::uikit::image::new_bitmap_image(Arc::new(bitmap), scale, None);
    ret(m, objc::autorelease(img))
}

/// Whether a `GLKView`'s pending display should draw now; called as
/// UIKit displays views before a frame.
pub(crate) fn display_view(m: &mut dyn Machine, view: Id, invalidated: bool) -> Result<()> {
    if !invalidated || props::get(view, "enableSetNeedsDisplay") != 0 {
        objc::send(m, view, "display", &[])?;
    }
    Ok(())
}

fn setup_view() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let Some(uiview) = objc::class_named("UIView") else {
        return;
    };
    let view = define_class("GLKView", Some(uiview), false);
    props::objects(view, &["context"]);
    props::scalars(
        view,
        &[
            ("delegate", 0),
            ("drawableColorFormat", 0),
            ("drawableDepthFormat", 0),
            ("drawableStencilFormat", 0),
            ("drawableMultisample", 0),
            ("enableSetNeedsDisplay", 1),
        ],
    );
    cm(view, "layerClass", |m| {
        let cls = objc::class_named("CAEAGLLayer").unwrap_or(0);
        ret(m, cls)
    });
    im(view, "initWithFrame:context:", |m| {
        let (obj, context) = (m.x(0), m.x(2));
        let r = [m.d(0), m.d(1), m.d(2), m.d(3)];
        let uiview = objc::class_named("UIView").unwrap_or(0);
        let obj = objc::send_super(m, obj, uiview, "initWithFrame:", &[], &r)?;
        if obj != 0 {
            props::set_object(m, obj, "context", context)?;
        }
        ret(m, obj)
    });
    im(view, "setContext:", |m| {
        let (obj, context) = (m.x(0), m.x(2));
        if props::get(obj, "context") != context {
            delete_drawable(m, obj)?;
        }
        props::set_object(m, obj, "context", context)
    });
    for name in [
        "setDrawableColorFormat:",
        "setDrawableDepthFormat:",
        "setDrawableStencilFormat:",
        "setDrawableMultisample:",
    ] {
        im(view, name, |m| {
            let (obj, v) = (m.x(0), m.x(2) as u32 as u64);
            let sel = objc::sel_name(m.x(1));
            let prop = sel.trim_start_matches("set").trim_end_matches(':');
            let mut c = prop.chars();
            let first = c.next().map(|f| f.to_ascii_lowercase()).unwrap_or_default();
            let key = format!("{first}{}", c.as_str());
            if props::get(obj, &key) != v {
                delete_drawable(m, obj)?;
            }
            props::set_raw(obj, &key, v);
            Ok(())
        });
    }
    im(view, "bindDrawable", |m| {
        let obj = m.x(0);
        bind_drawable(m, obj).map(drop)
    });
    im(view, "deleteDrawable", |m| {
        let obj = m.x(0);
        delete_drawable(m, obj)
    });
    im(view, "display", |m| {
        let obj = m.x(0);
        display(m, obj)
    });
    im(view, "snapshot", snapshot);
    im(view, "drawableWidth", |m| {
        let obj = m.x(0);
        let w = match drawable(obj) {
            Some(d) => d.width,
            None => pixel_size(m, obj)?.0,
        };
        ret(m, w as u64)
    });
    im(view, "drawableHeight", |m| {
        let obj = m.x(0);
        let h = match drawable(obj) {
            Some(d) => d.height,
            None => pixel_size(m, obj)?.1,
        };
        ret(m, h as u64)
    });
    im(view, "dealloc", |m| {
        let obj = m.x(0);
        delete_drawable(m, obj)?;
        let uiview = objc::class_named("UIView").unwrap_or(0);
        objc::send_super(m, obj, uiview, "dealloc", &[], &[]).map(drop)
    });
}

// ---- GLKViewController ---------------------------------------------------------------

fn frames_per_second(obj: Id) -> u64 {
    let preferred = props::get(obj, "preferredFramesPerSecond") as i64;
    if preferred <= 0 {
        return 60;
    }
    // A factor of the screen's 60 Hz.
    let interval = (60.0 / preferred as f64).ceil().max(1.0);
    (60.0 / interval) as u64
}

fn start_timer(obj: Id) -> Result<()> {
    if props::get(obj, "_timer") != 0 {
        return Ok(());
    }
    let fps = frames_per_second(obj) as f64;
    let timer = runloop::repeating_timer(
        runloop::main_loop(),
        runloop::COMMON_MODES,
        1.0 / fps,
        obj,
        objc::sel("_cerise_glkFrame:"),
    )?;
    props::set_raw(obj, "_timer", timer);
    let now = crate::libsystem::uptime_seconds();
    if props::get(obj, "_firstResume") == 0 {
        props::set_raw(obj, "_firstResume", now.to_bits());
    }
    props::set_raw(obj, "_lastResume", now.to_bits());
    Ok(())
}

fn stop_timer(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let timer = props::get(obj, "_timer");
    if timer != 0 {
        props::set_raw(obj, "_timer", 0);
        runloop::stop_timer(m, timer)?;
    }
    Ok(())
}

fn set_paused(m: &mut dyn Machine, obj: Id, paused: bool) -> Result<()> {
    let was = props::get(obj, "_paused") != 0;
    if was == paused {
        return Ok(());
    }
    let delegate = props::get(obj, "delegate");
    if delegate != 0 {
        objc::send_if_responds(
            m,
            delegate,
            "glkViewController:willPause:",
            &[obj, paused as u64],
        )?;
    }
    props::set_raw(obj, "_paused", paused as u64);
    if paused {
        stop_timer(m, obj)
    } else if props::get(obj, "_appeared") != 0 {
        start_timer(obj)
    } else {
        Ok(())
    }
}

fn frame(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let now = crate::libsystem::uptime_seconds();
    let since = |key: &str| {
        let t = f64::from_bits(props::get(obj, key));
        if t == 0.0 {
            0.0
        } else {
            now - t
        }
    };
    props::set_raw(obj, "timeSinceLastUpdate", since("_lastUpdate").to_bits());
    props::set_raw(obj, "_lastUpdate", now.to_bits());
    let delegate = props::get(obj, "delegate");
    if delegate != 0 && objc::responds_to(delegate, objc::sel("glkViewControllerUpdate:")) {
        objc::send(m, delegate, "glkViewControllerUpdate:", &[obj])?;
    } else if objc::responds_to(obj, objc::sel("update")) {
        objc::send(m, obj, "update", &[])?;
    }
    let view = objc::send(m, obj, "viewIfLoaded", &[])?;
    if view != 0 && objc::is_kind_of(view, "GLKView") {
        if props::get(view, "delegate") == 0 {
            props::set_raw(view, "delegate", obj);
        }
        props::set_raw(view, "enableSetNeedsDisplay", 0);
        props::set_raw(obj, "timeSinceLastDraw", since("_lastDraw").to_bits());
        props::set_raw(obj, "_lastDraw", now.to_bits());
        objc::send(m, view, "display", &[])?;
        let n = props::get(obj, "framesDisplayed") + 1;
        props::set_raw(obj, "framesDisplayed", n);
    }
    Ok(())
}

fn setup_controller() {
    use objc::{add_method as im, define_class};
    let Some(uivc) = objc::class_named("UIViewController") else {
        return;
    };
    let vc = define_class("GLKViewController", Some(uivc), false);
    props::scalars(
        vc,
        &[
            ("delegate", 0),
            ("preferredFramesPerSecond", 30),
            ("framesDisplayed", 0),
            ("pauseOnWillResignActive", 1),
            ("resumeOnDidBecomeActive", 1),
        ],
    );
    props::doubles(
        vc,
        &[("timeSinceLastUpdate", 0.0), ("timeSinceLastDraw", 0.0)],
    );
    im(vc, "framesPerSecond", |m| {
        let v = frames_per_second(m.x(0));
        ret(m, v)
    });
    im(vc, "setPreferredFramesPerSecond:", |m| {
        let (obj, v) = (m.x(0), m.x(2));
        props::set_raw(obj, "preferredFramesPerSecond", v);
        if props::get(obj, "_timer") != 0 {
            stop_timer(m, obj)?;
            start_timer(obj)?;
        }
        Ok(())
    });
    im(vc, "isPaused", |m| {
        let v = props::get(m.x(0), "_paused");
        ret(m, v)
    });
    im(vc, "setPaused:", |m| {
        let (obj, v) = (m.x(0), m.x(2) & 0xff != 0);
        set_paused(m, obj, v)
    });
    im(vc, "timeSinceFirstResume", |m| {
        let t = f64::from_bits(props::get(m.x(0), "_firstResume"));
        let v = if t == 0.0 {
            0.0
        } else {
            crate::libsystem::uptime_seconds() - t
        };
        m.set_d(0, v);
        Ok(())
    });
    im(vc, "timeSinceLastResume", |m| {
        let t = f64::from_bits(props::get(m.x(0), "_lastResume"));
        let v = if t == 0.0 {
            0.0
        } else {
            crate::libsystem::uptime_seconds() - t
        };
        m.set_d(0, v);
        Ok(())
    });
    im(vc, "loadView", |m| {
        let obj = m.x(0);
        if crate::uikit::nib::load_controller_view(m, obj)?
            && objc::send(m, obj, "viewIfLoaded", &[])? != 0
        {
            return Ok(());
        }
        let b = crate::uikit::style::screen_bounds();
        let cls = objc::class_named("GLKView").unwrap_or(0);
        let v = objc::send(m, cls, "alloc", &[])?;
        let v = objc::send_f(m, v, "initWithFrame:", &[], &[b.x, b.y, b.width, b.height])?;
        objc::send(m, obj, "setView:", &[v])?;
        objc::release(m, v)
    });
    im(vc, "viewWillAppear:", |m| {
        let (obj, animated) = (m.x(0), m.x(2));
        let uivc = objc::class_named("UIViewController").unwrap_or(0);
        objc::send_super(m, obj, uivc, "viewWillAppear:", &[animated], &[])?;
        props::set_raw(obj, "_appeared", 1);
        if props::get(obj, "_paused") == 0 {
            start_timer(obj)?;
        }
        Ok(())
    });
    im(vc, "viewDidDisappear:", |m| {
        let (obj, animated) = (m.x(0), m.x(2));
        let uivc = objc::class_named("UIViewController").unwrap_or(0);
        objc::send_super(m, obj, uivc, "viewDidDisappear:", &[animated], &[])?;
        props::set_raw(obj, "_appeared", 0);
        stop_timer(m, obj)
    });
    im(vc, "_cerise_glkFrame:", frame);
}

// ---- GLKTextureLoader -----------------------------------------------------------------

enum Source {
    Bytes(Vec<u8>),
    Image(Id),
}

/// `GLKTextureLoaderError` codes.
const ERR_NOT_FOUND: i64 = 0;
const ERR_INVALID_DATA: i64 = 1;
const ERR_INVALID_IMAGE: i64 = 2;
const ERR_UNKNOWN_FILE_TYPE: i64 = 4;
const ERR_INVALID_CONTEXT: i64 = 17;

fn option(m: &mut dyn Machine, options: Id, key: &str) -> Result<bool> {
    if options == 0 {
        return Ok(false);
    }
    let k = foundation::string(key);
    let v = objc::send(m, options, "objectForKey:", &[k])?;
    if v == 0 {
        return Ok(false);
    }
    Ok(objc::send(m, v, "boolValue", &[])? & 0xff != 0)
}

/// Reads a file, URL or data object's bytes, or `Err` with an error code.
fn source_bytes(
    m: &mut dyn Machine,
    sel: &str,
    arg: Id,
) -> Result<std::result::Result<Source, i64>> {
    if arg == 0 {
        return Ok(Err(if sel.contains("CGImage") {
            ERR_INVALID_IMAGE
        } else {
            ERR_NOT_FOUND
        }));
    }
    let nsdata = objc::class_named("NSData").unwrap_or(0);
    let data = if sel.contains("ContentsOfFile") {
        objc::send(m, nsdata, "dataWithContentsOfFile:", &[arg])?
    } else if sel.contains("ContentsOfURL") {
        objc::send(m, nsdata, "dataWithContentsOfURL:", &[arg])?
    } else if sel.contains("ContentsOfData") {
        arg
    } else {
        return Ok(Ok(Source::Image(arg)));
    };
    if data == 0 {
        return Ok(Err(ERR_NOT_FOUND));
    }
    let bytes = foundation::data::bytes(m, data)?;
    if bytes.is_empty() {
        return Ok(Err(ERR_INVALID_DATA));
    }
    Ok(Ok(Source::Bytes(bytes)))
}

struct Loaded {
    name: u32,
    width: u32,
    height: u32,
    alpha_state: u64,
    bottom_left: bool,
    mipmaps: bool,
}

/// Uploads `source` as a new texture in `group`, returning its info.
fn load(
    m: &mut dyn Machine,
    source: Source,
    options: Id,
    group: &super::Group,
) -> Result<std::result::Result<Loaded, i64>> {
    let bitmap = match source {
        Source::Bytes(b) => crate::uikit::image::decode_image(&b).map(Arc::new),
        Source::Image(img) => crate::uikit::image::bitmap_of(img),
    };
    let Some(bitmap) = bitmap else {
        return Ok(Err(ERR_UNKNOWN_FILE_TYPE));
    };
    let bottom_left = option(m, options, "GLKTextureLoaderOriginBottomLeft")?;
    let premultiply = option(m, options, "GLKTextureLoaderApplyPremultiplication")?;
    let mipmaps = option(m, options, "GLKTextureLoaderGenerateMipmaps")?;
    let gray_alpha = option(m, options, "GLKTextureLoaderGrayscaleAsAlpha")?;
    let (w, h) = (bitmap.width, bitmap.height);
    let px = &bitmap.rgba;
    let gray = px
        .as_chunks::<4>()
        .0
        .iter()
        .all(|p| p[0] == p[1] && p[1] == p[2] && p[3] == 255);
    let as_alpha = gray_alpha && gray;
    let has_alpha = !as_alpha && px.as_chunks::<4>().0.iter().any(|p| p[3] != 255);
    let t = super::pixels::new_texture(w.max(1), h.max(1), mtex::RGBA8_UNORM);
    for y in 0..h as usize {
        let src_y = if bottom_left { h as usize - 1 - y } else { y };
        let row = &px[src_y * w as usize * 4..(src_y + 1) * w as usize * 4];
        // SAFETY: a row of the new texture.
        let dst = unsafe { t.row(y) };
        for (d, s) in dst
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(row.as_chunks::<4>().0)
        {
            if as_alpha {
                d.copy_from_slice(&[0, 0, 0, s[0]]);
            } else if premultiply && has_alpha {
                let a = s[3] as u32;
                let k = |c: u8| ((c as u32 * a + 127) / 255) as u8;
                d.copy_from_slice(&[k(s[0]), k(s[1]), k(s[2]), s[3]]);
            } else {
                d.copy_from_slice(s);
            }
        }
    }
    t.changed();
    let name = {
        let mut o = group.lock().unwrap_or_else(|e| e.into_inner());
        let name = o.name();
        o.textures.insert(
            name,
            Tex {
                target: GL_TEXTURE_2D,
                image: Some(Arc::new(t)),
                internal_format: if as_alpha { GL_ALPHA } else { GL_RGBA },
                min_filter: if mipmaps {
                    GL_LINEAR_MIPMAP_LINEAR
                } else {
                    GL_LINEAR
                },
                mag_filter: GL_LINEAR,
                wrap_s: GL_CLAMP_TO_EDGE,
                wrap_t: GL_CLAMP_TO_EDGE,
                ..Default::default()
            },
        );
        name
    };
    let alpha_state = match (has_alpha || as_alpha, premultiply) {
        (false, _) => 0,
        (true, false) => 1,
        (true, true) => 2,
    };
    Ok(Ok(Loaded {
        name,
        width: w,
        height: h,
        alpha_state,
        bottom_left,
        mipmaps,
    }))
}

fn texture_info(l: &Loaded) -> Id {
    let cls = objc::class_named("GLKTextureInfo").unwrap_or(0);
    let obj = objc::create_instance(cls);
    for (k, v) in [
        ("name", l.name as u64),
        ("target", GL_TEXTURE_2D as u64),
        ("width", l.width as u64),
        ("height", l.height as u64),
        ("depth", 1),
        ("alphaState", l.alpha_state),
        // GLKTextureInfoOriginTopLeft, or BottomLeft.
        ("textureOrigin", if l.bottom_left { 2 } else { 1 }),
        ("containsMipmaps", l.mipmaps as u64),
        ("mimapLevelCount", 1),
        ("arrayLength", 1),
    ] {
        props::set_raw(obj, k, v);
    }
    obj
}

fn error(m: &mut dyn Machine, code: i64) -> Result<Id> {
    let what = match code {
        ERR_NOT_FOUND => "The file or URL couldn't be found.",
        ERR_INVALID_DATA => "The data is empty or invalid.",
        ERR_INVALID_IMAGE => "The image is invalid.",
        ERR_UNKNOWN_FILE_TYPE => "The image format isn't supported.",
        _ => "No OpenGL ES context is current.",
    };
    foundation::error::error(m, "GLKTextureLoaderErrorDomain", code, Some(what))
}

/// `+textureWith...:options:error:`, into the current context's sharegroup.
fn load_now(m: &mut dyn Machine) -> Result<()> {
    let (sel, arg, options, out_error) = (objc::sel_name(m.x(1)), m.x(2), m.x(3), m.x(4));
    let group = super::current().map(|c| {
        c.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .group
            .clone()
    });
    let loaded = match group {
        None => Err(ERR_INVALID_CONTEXT),
        Some(g) => match source_bytes(m, &sel, arg)? {
            Err(e) => Err(e),
            Ok(src) => load(m, src, options, &g)?,
        },
    };
    match loaded {
        Ok(l) => {
            // The new texture is left bound, as a texture made with GL is.
            with_gl((), |st, _| {
                let u = st.active_texture as usize;
                st.units[u].texture_2d = l.name;
            });
            let info = texture_info(&l);
            ret(m, objc::autorelease(info))
        }
        Err(code) => {
            if out_error != 0 {
                let e = error(m, code)?;
                // SAFETY: the app's NSError ** out parameter.
                unsafe { crate::mem::write(out_error, e) };
            }
            ret(m, 0)
        }
    }
}

/// `-textureWith...:options:queue:completionHandler:`, into the loader's
/// sharegroup; the handler runs on `queue` (the main queue when nil).
fn load_later(m: &mut dyn Machine) -> Result<()> {
    let (obj, sel, arg, options, queue, block) = (
        m.x(0),
        objc::sel_name(m.x(1)),
        m.x(2),
        m.x(3),
        m.x(4),
        m.x(5),
    );
    let sharegroup = props::get(obj, "_sharegroup");
    let group = super::eagl::group_of(sharegroup);
    let loaded = match group {
        None => Err(ERR_INVALID_CONTEXT),
        Some(g) => match source_bytes(m, &sel, arg)? {
            Err(e) => Err(e),
            Ok(src) => load(m, src, options, &g)?,
        },
    };
    let (info, err) = match loaded {
        Ok(l) => (texture_info(&l), 0),
        Err(code) => (0, objc::retain(error(m, code)?)),
    };
    if block == 0 {
        objc::release(m, info)?;
        return objc::release(m, err);
    }
    let block = crate::blocks::copy(m, block)?;
    let queue = if queue == 0 {
        crate::dispatch::main_queue()
    } else {
        queue
    };
    crate::dispatch::async_host(
        queue,
        Box::new(move |m: &mut dyn Machine| {
            crate::blocks::invoke(m, block, &[info, err])?;
            crate::blocks::release(m, block)?;
            objc::release(m, info)?;
            objc::release(m, err)
        }),
    )
}

fn setup_loader() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let nsobject = foundation::nsobject();
    let info = define_class("GLKTextureInfo", Some(nsobject), false);
    props::scalars(
        info,
        &[
            ("name", 0),
            ("target", GL_TEXTURE_2D as u64),
            ("width", 0),
            ("height", 0),
            ("depth", 1),
            ("alphaState", 0),
            ("textureOrigin", 0),
            ("containsMipmaps", 0),
            ("mimapLevelCount", 1),
            ("arrayLength", 1),
        ],
    );
    im(info, "copyWithZone:", |m| {
        let v = objc::retain(m.x(0));
        ret(m, v)
    });
    let loader = define_class("GLKTextureLoader", Some(nsobject), false);
    props::objects(loader, &["_sharegroup"]);
    for sel in [
        "textureWithContentsOfFile:options:error:",
        "textureWithContentsOfURL:options:error:",
        "textureWithContentsOfData:options:error:",
        "textureWithCGImage:options:error:",
    ] {
        cm(loader, sel, load_now);
    }
    for sel in [
        "textureWithContentsOfFile:options:queue:completionHandler:",
        "textureWithContentsOfURL:options:queue:completionHandler:",
        "textureWithContentsOfData:options:queue:completionHandler:",
        "textureWithCGImage:options:queue:completionHandler:",
    ] {
        im(loader, sel, load_later);
    }
    im(loader, "initWithSharegroup:", |m| {
        let (obj, g) = (m.x(0), m.x(2));
        props::set_object(m, obj, "_sharegroup", g)?;
        ret(m, obj)
    });
}

/// Defines GLKit's classes; after UIKit's and the EAGL classes.
pub(crate) fn setup() {
    super::glkmath::setup();
    setup_effects();
    setup_view();
    setup_controller();
    setup_loader();
}
