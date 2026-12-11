//! OpenGL ES 1.1's fixed-function pipeline.
//!
//! Each draw runs a GLSL program written for the state it is made with:
//! which lights are on, which texture units are on and how they combine,
//! fog and the alpha test. Programs are kept by that [`Key`], and the
//! values (matrices, colours, light positions) go in as uniforms, so
//! changing a colour or a matrix needs no new program.

use std::collections::HashMap;
use std::fmt::Write;
use std::sync::Arc;

use cerise_abi::{HostFn, Machine, Result};

use super::draw::DrawProgram;
use super::enums::*;
use super::program::{set_uniform, Linked, Values};
use super::{
    fixed, float, int, read_slice, uint, with_gl, Objects, ProgramObj, State, ES1_COLOR,
    ES1_NORMAL, ES1_POINT_SIZE, ES1_TEXCOORD, ES1_VERTEX,
};

pub(crate) const UNITS: usize = 4;
const LIGHTS: usize = 8;

pub(crate) type Mat = [f32; 16];

pub(crate) const IDENTITY: Mat = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

pub(crate) fn mul(a: &Mat, b: &Mat) -> Mat {
    let mut r = [0.0; 16];
    for c in 0..4 {
        for row in 0..4 {
            r[c * 4 + row] = (0..4).map(|k| a[k * 4 + row] * b[c * 4 + k]).sum();
        }
    }
    r
}

pub(crate) fn transform(m: &Mat, v: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|row| (0..4).map(|k| m[k * 4 + row] * v[k]).sum())
}

/// The inverse transpose of the upper 3x3, column-major.
pub(crate) fn normal_matrix(m: &Mat) -> [f32; 9] {
    let a = |r: usize, c: usize| m[c * 4 + r];
    let det = a(0, 0) * (a(1, 1) * a(2, 2) - a(2, 1) * a(1, 2))
        - a(0, 1) * (a(1, 0) * a(2, 2) - a(1, 2) * a(2, 0))
        + a(0, 2) * (a(1, 0) * a(2, 1) - a(1, 1) * a(2, 0));
    let inv = if det.abs() < 1e-20 { 0.0 } else { 1.0 / det };
    // Inverse (row r, column c), then transposed: the cofactor matrix.
    let cof = |r: usize, c: usize| {
        let (r1, r2) = ((r + 1) % 3, (r + 2) % 3);
        let (c1, c2) = ((c + 1) % 3, (c + 2) % 3);
        (a(r1, c1) * a(r2, c2) - a(r1, c2) * a(r2, c1)) * inv
    };
    let mut out = [0.0; 9];
    for c in 0..3 {
        for r in 0..3 {
            out[c * 3 + r] = cof(r, c);
        }
    }
    out
}

#[derive(Clone, Copy)]
pub(crate) struct Light {
    pub(crate) ambient: [f32; 4],
    pub(crate) diffuse: [f32; 4],
    pub(crate) specular: [f32; 4],
    /// In eye space.
    pub(crate) position: [f32; 4],
    pub(crate) spot_direction: [f32; 3],
    pub(crate) spot_exponent: f32,
    pub(crate) spot_cutoff: f32,
    pub(crate) attenuation: [f32; 3],
}

#[derive(Clone, Copy)]
pub(crate) struct TexEnv {
    pub(crate) mode: u32,
    pub(crate) color: [f32; 4],
    pub(crate) combine: [u32; 2],
    pub(crate) src: [[u32; 3]; 2],
    pub(crate) operand: [[u32; 3]; 2],
    pub(crate) scale: [f32; 2],
    pub(crate) coord_replace: bool,
}

impl Default for TexEnv {
    fn default() -> Self {
        TexEnv {
            mode: GL_MODULATE,
            color: [0.0; 4],
            combine: [GL_MODULATE; 2],
            src: [
                [GL_TEXTURE, GL_PREVIOUS, GL_CONSTANT],
                [GL_TEXTURE, GL_PREVIOUS, GL_CONSTANT],
            ],
            operand: [
                [GL_SRC_COLOR, GL_SRC_COLOR, GL_SRC_ALPHA],
                [GL_SRC_ALPHA, GL_SRC_ALPHA, GL_SRC_ALPHA],
            ],
            scale: [1.0; 2],
            coord_replace: false,
        }
    }
}

pub(crate) struct Es1 {
    pub(crate) matrix_mode: u32,
    pub(crate) modelview: Vec<Mat>,
    pub(crate) projection: Vec<Mat>,
    pub(crate) texture: [Vec<Mat>; UNITS],
    pub(crate) color: [f32; 4],
    pub(crate) normal: [f32; 3],
    pub(crate) texcoord: [[f32; 4]; UNITS],
    pub(crate) point_size: f32,
    pub(crate) point_attenuation: [f32; 3],
    pub(crate) point_size_range: [f32; 2],
    pub(crate) lights: [Light; LIGHTS],
    pub(crate) model_ambient: [f32; 4],
    pub(crate) two_side: bool,
    pub(crate) material: [[f32; 4]; 4],
    pub(crate) shininess: f32,
    pub(crate) env: [TexEnv; UNITS],
    pub(crate) texture_enabled: [bool; UNITS],
    pub(crate) fog: [f32; 3],
    pub(crate) fog_mode: u32,
    pub(crate) fog_color: [f32; 4],
    pub(crate) alpha_func: u32,
    pub(crate) alpha_ref: f32,
    pub(crate) shade_model: u32,
    pub(crate) client_texture: usize,
    pub(crate) clip_planes: [[f32; 4]; 6],
}

// Material slots.
const AMBIENT: usize = 0;
const DIFFUSE: usize = 1;
const SPECULAR: usize = 2;
const EMISSION: usize = 3;

impl Default for Es1 {
    fn default() -> Self {
        let light = |i: usize| Light {
            ambient: [0.0, 0.0, 0.0, 1.0],
            diffuse: if i == 0 {
                [1.0; 4]
            } else {
                [0.0, 0.0, 0.0, 1.0]
            },
            specular: if i == 0 {
                [1.0; 4]
            } else {
                [0.0, 0.0, 0.0, 1.0]
            },
            position: [0.0, 0.0, 1.0, 0.0],
            spot_direction: [0.0, 0.0, -1.0],
            spot_exponent: 0.0,
            spot_cutoff: 180.0,
            attenuation: [1.0, 0.0, 0.0],
        };
        Es1 {
            matrix_mode: GL_MODELVIEW,
            modelview: vec![IDENTITY],
            projection: vec![IDENTITY],
            texture: std::array::from_fn(|_| vec![IDENTITY]),
            color: [1.0; 4],
            normal: [0.0, 0.0, 1.0],
            texcoord: [[0.0, 0.0, 0.0, 1.0]; UNITS],
            point_size: 1.0,
            point_attenuation: [1.0, 0.0, 0.0],
            point_size_range: [0.0, 511.0],
            lights: std::array::from_fn(light),
            model_ambient: [0.2, 0.2, 0.2, 1.0],
            two_side: false,
            material: [
                [0.2, 0.2, 0.2, 1.0],
                [0.8, 0.8, 0.8, 1.0],
                [0.0, 0.0, 0.0, 1.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
            shininess: 0.0,
            env: [TexEnv::default(); UNITS],
            texture_enabled: [false; UNITS],
            fog: [1.0, 0.0, 1.0],
            fog_mode: GL_EXP,
            fog_color: [0.0; 4],
            alpha_func: GL_ALWAYS,
            alpha_ref: 0.0,
            shade_model: GL_SMOOTH,
            client_texture: 0,
            clip_planes: [[0.0; 4]; 6],
        }
    }
}

impl Es1 {
    fn stack(&mut self, active_texture: u32) -> &mut Vec<Mat> {
        match self.matrix_mode {
            GL_PROJECTION => &mut self.projection,
            GL_TEXTURE => &mut self.texture[(active_texture as usize).min(UNITS - 1)],
            _ => &mut self.modelview,
        }
    }
    fn top(&self, s: &[Mat]) -> Mat {
        *s.last().unwrap()
    }
}

const ES1_CAPS: &[u32] = &[
    GL_LIGHTING,
    GL_COLOR_MATERIAL,
    GL_NORMALIZE,
    GL_RESCALE_NORMAL,
    GL_FOG,
    GL_ALPHA_TEST,
    GL_POINT_SMOOTH,
    GL_LINE_SMOOTH,
    GL_MULTISAMPLE,
    GL_SAMPLE_ALPHA_TO_ONE,
    GL_COLOR_LOGIC_OP,
    GL_POINT_SPRITE_OES,
    GL_TEXTURE_2D,
    GL_LIGHT0,
    GL_LIGHT1,
    GL_LIGHT2,
    GL_LIGHT3,
    GL_LIGHT4,
    GL_LIGHT5,
    GL_LIGHT6,
    GL_LIGHT7,
    GL_CLIP_PLANE0,
    GL_CLIP_PLANE1,
    GL_CLIP_PLANE2,
    GL_CLIP_PLANE3,
    GL_CLIP_PLANE4,
    GL_CLIP_PLANE5,
];

pub(crate) fn is_cap(cap: u32) -> bool {
    ES1_CAPS.contains(&cap)
}

// ---- Programs -----------------------------------------------------------------------

/// Whether a texture's base format has colour and alpha.
fn channels(internal: u32) -> (bool, bool) {
    match internal {
        GL_ALPHA => (false, true),
        GL_LUMINANCE
        | GL_RGB
        | GL_RGB565
        | GL_RGB8_OES
        | GL_COMPRESSED_RGB_PVRTC_2BPPV1_IMG
        | GL_COMPRESSED_RGB_PVRTC_4BPPV1_IMG => (true, false),
        _ => (true, true),
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct UnitKey {
    mode: u32,
    combine: [u32; 2],
    src: [[u32; 3]; 2],
    operand: [[u32; 3]; 2],
    channels: (bool, bool),
    sprite: bool,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) struct Key {
    lighting: bool,
    /// For each light on: whether it is positional and a spot light.
    lights: Vec<(usize, bool, bool)>,
    color_material: bool,
    normalize: bool,
    units: Vec<Option<UnitKey>>,
    fog: Option<u32>,
    alpha: Option<u32>,
    point_size_array: bool,
    /// Colour from `u_color` instead of the colour attribute
    /// (`GLKBaseEffect.useConstantColor`).
    constant_color: bool,
}

fn key(st: &State, o: &Objects) -> Key {
    let units = std::array::from_fn(|u| st.units[u].texture_2d);
    let point_sizes = st.default_vao.arrays[ES1_POINT_SIZE].enabled;
    key_for(&st.es1, &|c| st.enabled(c), o, &units, point_sizes, false)
}

/// The program key for fixed-function state `e`, with capabilities
/// `enabled` and textures `units` (by unit).
pub(crate) fn key_for(
    e: &Es1,
    enabled: &dyn Fn(u32) -> bool,
    o: &Objects,
    textures: &[u32; UNITS],
    point_size_array: bool,
    constant_color: bool,
) -> Key {
    let lighting = enabled(GL_LIGHTING);
    let lights = if lighting {
        (0..LIGHTS)
            .filter(|&i| enabled(GL_LIGHT0 + i as u32))
            .map(|i| {
                let l = &e.lights[i];
                (i, l.position[3] != 0.0, l.spot_cutoff != 180.0)
            })
            .collect()
    } else {
        Vec::new()
    };
    let sprite = enabled(GL_POINT_SPRITE_OES);
    let units = (0..UNITS)
        .map(|u| {
            if !e.texture_enabled[u] {
                return None;
            }
            let tex = o.textures.get(&textures[u])?;
            tex.image.as_ref()?;
            let env = &e.env[u];
            Some(UnitKey {
                mode: env.mode,
                combine: env.combine,
                src: env.src,
                operand: env.operand,
                channels: channels(tex.internal_format),
                sprite: sprite && env.coord_replace,
            })
        })
        .collect();
    Key {
        lighting,
        lights,
        color_material: enabled(GL_COLOR_MATERIAL),
        normalize: enabled(GL_NORMALIZE) || enabled(GL_RESCALE_NORMAL),
        units,
        fog: enabled(GL_FOG).then_some(e.fog_mode),
        alpha: (enabled(GL_ALPHA_TEST) && e.alpha_func != GL_ALWAYS).then_some(e.alpha_func),
        point_size_array,
        constant_color,
    }
}

fn vertex_source(k: &Key) -> String {
    let mut s = String::new();
    s.push_str("attribute vec4 a_position;\nattribute vec3 a_normal;\n");
    if k.constant_color {
        s.push_str("uniform vec4 u_color;\n#define a_color u_color\n");
    } else {
        s.push_str("attribute vec4 a_color;\n");
    }
    s.push_str("attribute float a_pointsize;\n");
    s.push_str("uniform mat4 u_mvp;\nuniform mat4 u_modelview;\nuniform mat3 u_normalmatrix;\n");
    s.push_str("uniform float u_pointsize;\n");
    s.push_str("varying vec4 v_color;\nvarying float v_fogz;\n");
    for (i, u) in k.units.iter().enumerate() {
        if u.is_some() {
            let _ = writeln!(s, "attribute vec4 a_texcoord{i};\nuniform mat4 u_texmatrix{i};\nvarying vec4 v_tex{i};");
        }
    }
    if k.lighting {
        s.push_str(concat!(
            "uniform vec4 u_lamb[8];\nuniform vec4 u_ldif[8];\nuniform vec4 u_lspec[8];\n",
            "uniform vec4 u_lpos[8];\nuniform vec4 u_lspot[8];\nuniform vec4 u_latt[8];\n",
            "uniform vec4 u_mamb;\nuniform vec4 u_mdif;\nuniform vec4 u_mspec;\nuniform vec4 u_memi;\n",
            "uniform float u_shininess;\nuniform vec4 u_modelambient;\n",
        ));
    }
    s.push_str("void main() {\n");
    s.push_str("  vec4 ecpos = u_modelview * a_position;\n");
    s.push_str("  gl_Position = u_mvp * a_position;\n");
    s.push_str("  v_fogz = abs(ecpos.z / ecpos.w);\n");
    if k.point_size_array {
        s.push_str("  gl_PointSize = a_pointsize;\n");
    } else {
        s.push_str("  gl_PointSize = u_pointsize;\n");
    }
    for (i, u) in k.units.iter().enumerate() {
        if u.is_some() {
            let _ = writeln!(s, "  v_tex{i} = u_texmatrix{i} * a_texcoord{i};");
        }
    }
    if k.lighting {
        s.push_str("  vec3 n = u_normalmatrix * a_normal;\n");
        if k.normalize {
            s.push_str("  n = normalize(n);\n");
        }
        if k.color_material {
            s.push_str("  vec4 mamb = a_color;\n  vec4 mdif = a_color;\n");
        } else {
            s.push_str("  vec4 mamb = u_mamb;\n  vec4 mdif = u_mdif;\n");
        }
        s.push_str("  vec3 c = u_memi.rgb + mamb.rgb * u_modelambient.rgb;\n");
        s.push_str("  vec3 L; float att; float ndl; float ndh;\n");
        for &(i, positional, spot) in &k.lights {
            if positional {
                let _ = writeln!(s, "  L = u_lpos[{i}].xyz - ecpos.xyz / ecpos.w;");
                s.push_str("  { float d = length(L); L = L / max(d, 1e-6);\n");
                let _ = writeln!(
                    s,
                    "    att = 1.0 / max(u_latt[{i}].x + u_latt[{i}].y * d + u_latt[{i}].z * d * d, 1e-6); }}"
                );
                if spot {
                    let _ = writeln!(
                        s,
                        "  {{ float sd = dot(-L, normalize(u_lspot[{i}].xyz));\n    att = sd < u_lspot[{i}].w ? 0.0 : att * pow(max(sd, 0.0), u_latt[{i}].w); }}"
                    );
                }
            } else {
                let _ = writeln!(s, "  L = normalize(u_lpos[{i}].xyz);\n  att = 1.0;");
            }
            s.push_str("  ndl = max(dot(n, L), 0.0);\n");
            s.push_str("  ndh = max(dot(n, normalize(L + vec3(0.0, 0.0, 1.0))), 0.0);\n");
            let _ = writeln!(
                s,
                "  c += att * (mamb.rgb * u_lamb[{i}].rgb + ndl * mdif.rgb * u_ldif[{i}].rgb\n      + (ndl > 0.0 ? pow(ndh, u_shininess) : 0.0) * u_mspec.rgb * u_lspec[{i}].rgb);"
            );
        }
        s.push_str("  v_color = vec4(clamp(c, 0.0, 1.0), clamp(mdif.a, 0.0, 1.0));\n");
    } else {
        s.push_str("  v_color = a_color;\n");
    }
    s.push_str("}\n");
    s
}

fn combine_source(u: &UnitKey, i: usize, s: &mut String) {
    let arg = |src: u32, op: u32, alpha: bool| -> String {
        let v = match src {
            GL_TEXTURE => "t".to_string(),
            GL_CONSTANT => format!("u_envcolor{i}"),
            GL_PRIMARY_COLOR => "v_color".to_string(),
            _ => "c".to_string(),
        };
        match (op, alpha) {
            (GL_ONE_MINUS_SRC_COLOR, false) => format!("(vec3(1.0) - {v}.rgb)"),
            (GL_SRC_ALPHA, false) => format!("vec3({v}.a)"),
            (GL_ONE_MINUS_SRC_ALPHA, false) => format!("vec3(1.0 - {v}.a)"),
            (_, false) => format!("{v}.rgb"),
            (GL_ONE_MINUS_SRC_ALPHA, true) => format!("(1.0 - {v}.a)"),
            (_, true) => format!("{v}.a"),
        }
    };
    let func = |f: u32, a: [String; 3], one: &str| -> String {
        match f {
            GL_REPLACE => a[0].clone(),
            GL_ADD => format!("{} + {}", a[0], a[1]),
            GL_ADD_SIGNED => format!("{} + {} - {one}(0.5)", a[0], a[1]),
            GL_INTERPOLATE => format!("mix({1}, {0}, {2})", a[0], a[1], a[2]),
            GL_SUBTRACT => format!("{} - {}", a[0], a[1]),
            GL_DOT3_RGB | GL_DOT3_RGBA => format!(
                "{one}(4.0 * dot({} - vec3(0.5), {} - vec3(0.5)))",
                a[0], a[1]
            ),
            _ => format!("{} * {}", a[0], a[1]),
        }
    };
    let rgb: [String; 3] = std::array::from_fn(|k| arg(u.src[0][k], u.operand[0][k], false));
    let alpha: [String; 3] = std::array::from_fn(|k| arg(u.src[1][k], u.operand[1][k], true));
    let _ = writeln!(
        s,
        "    vec3 rgb = ({}) * u_envscale{i}.x;",
        func(u.combine[0], rgb, "vec3")
    );
    if u.combine[0] == GL_DOT3_RGBA {
        s.push_str("    c = clamp(vec4(rgb, rgb.r), 0.0, 1.0);\n");
    } else {
        let _ = writeln!(
            s,
            "    float al = ({}) * u_envscale{i}.y;",
            func(u.combine[1], alpha, "float")
        );
        s.push_str("    c = clamp(vec4(rgb, al), 0.0, 1.0);\n");
    }
}

fn fragment_source(k: &Key) -> String {
    let mut s = String::new();
    s.push_str("precision highp float;\nvarying vec4 v_color;\nvarying float v_fogz;\n");
    for (i, u) in k.units.iter().enumerate() {
        if u.is_some() {
            let _ = writeln!(
                s,
                "varying vec4 v_tex{i};\nuniform sampler2D u_sampler{i};\nuniform vec4 u_envcolor{i};\nuniform vec2 u_envscale{i};"
            );
        }
    }
    s.push_str("uniform float u_alpharef;\nuniform vec4 u_fogcolor;\nuniform vec3 u_fog;\n");
    s.push_str("void main() {\n  vec4 c = v_color;\n");
    for (i, u) in k.units.iter().enumerate() {
        let Some(u) = u else { continue };
        let coord = if u.sprite {
            // Sprite coordinates run like gl_PointCoord: t from the top.
            "gl_PointCoord".to_string()
        } else {
            format!("v_tex{i}.xy / v_tex{i}.w")
        };
        let _ = writeln!(s, "  {{\n    vec4 t = texture2D(u_sampler{i}, {coord});");
        let (rgb, alpha) = u.channels;
        let cc = format!("u_envcolor{i}");
        let (crgb, ca) = match u.mode {
            GL_REPLACE => (
                if rgb { "t.rgb".into() } else { "c.rgb".into() },
                if alpha { "t.a" } else { "c.a" }.to_string(),
            ),
            GL_DECAL => (
                if rgb && alpha {
                    "mix(c.rgb, t.rgb, t.a)".into()
                } else if rgb {
                    "t.rgb".into()
                } else {
                    "c.rgb".into()
                },
                "c.a".into(),
            ),
            GL_BLEND => (
                if rgb {
                    format!("mix(c.rgb, {cc}.rgb, t.rgb)")
                } else {
                    "c.rgb".into()
                },
                if alpha { "c.a * t.a" } else { "c.a" }.to_string(),
            ),
            GL_ADD => (
                if rgb {
                    "c.rgb + t.rgb".into()
                } else {
                    "c.rgb".into()
                },
                if alpha { "c.a * t.a" } else { "c.a" }.to_string(),
            ),
            GL_COMBINE => {
                combine_source(u, i, &mut s);
                s.push_str("  }\n");
                continue;
            }
            _ => (
                if rgb {
                    "c.rgb * t.rgb".into()
                } else {
                    "c.rgb".into()
                },
                if alpha { "c.a * t.a" } else { "c.a" }.to_string(),
            ),
        };
        let _ = writeln!(s, "    c = clamp(vec4({crgb}, {ca}), 0.0, 1.0);\n  }}");
    }
    if let Some(mode) = k.fog {
        let f = match mode {
            GL_LINEAR => "(u_fog.z - v_fogz) / (u_fog.z - u_fog.y)",
            GL_EXP2 => "exp(-(u_fog.x * v_fogz) * (u_fog.x * v_fogz))",
            _ => "exp(-u_fog.x * v_fogz)",
        };
        let _ = writeln!(
            s,
            "  c.rgb = mix(u_fogcolor.rgb, c.rgb, clamp({f}, 0.0, 1.0));"
        );
    }
    if let Some(func) = k.alpha {
        let pass = match func {
            GL_NEVER => "false",
            GL_LESS => "c.a < u_alpharef",
            GL_EQUAL => "c.a == u_alpharef",
            GL_LEQUAL => "c.a <= u_alpharef",
            GL_GREATER => "c.a > u_alpharef",
            GL_NOTEQUAL => "c.a != u_alpharef",
            GL_GEQUAL => "c.a >= u_alpharef",
            _ => "true",
        };
        let _ = writeln!(s, "  if (!({pass})) discard;");
    }
    s.push_str("  gl_FragColor = c;\n}\n");
    s
}

/// Attribute locations: OpenGL ES 1.1's arrays, or GLKit's
/// `GLKVertexAttrib` numbers.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Bindings {
    Es1,
    GLKit,
}

crate::process_local! {
    static PROGRAMS: std::sync::Mutex<HashMap<(Key, Bindings), Arc<Linked>>> =
        std::sync::Mutex::new(HashMap::new());
}

/// The program for `k`, made the first time it is needed.
pub(crate) fn linked_for(k: &Key, bindings: Bindings) -> Option<Arc<Linked>> {
    let cached = PROGRAMS.with(|p| p.lock().unwrap().get(&(k.clone(), bindings)).cloned());
    if let Some(l) = cached {
        return Some(l);
    }
    let names: HashMap<String, u32> = match bindings {
        // The shader numbers the client arrays from 0, since GPUs take 16
        // attributes at most; `draw` adds `ES1_VERTEX` back.
        Bindings::Es1 => [
            ("a_position".to_string(), ES1_VERTEX),
            ("a_normal".to_string(), ES1_NORMAL),
            ("a_color".to_string(), ES1_COLOR),
            ("a_pointsize".to_string(), ES1_POINT_SIZE),
        ]
        .into_iter()
        .chain((0..UNITS).map(|u| (format!("a_texcoord{u}"), ES1_TEXCOORD + u)))
        .map(|(n, l)| (n, (l - ES1_VERTEX) as u32))
        .collect(),
        Bindings::GLKit => [
            ("a_position", 0),
            ("a_normal", 1),
            ("a_color", 2),
            ("a_texcoord0", 3),
            ("a_texcoord1", 4),
            ("a_pointsize", 5),
        ]
        .into_iter()
        .map(|(n, l)| (n.to_string(), l))
        .collect(),
    };
    let (vs, fs) = (vertex_source(k), fragment_source(k));
    match Linked::from_sources(&vs, &fs, &names) {
        Ok(l) => {
            let l = Arc::new(l);
            PROGRAMS.with(|p| p.lock().unwrap().insert((k.clone(), bindings), l.clone()));
            Some(l)
        }
        Err(e) => {
            crate::host::current()
                .environment()
                .log(&format!("cerise: fixed-function program: {e}\n{vs}\n{fs}"));
            None
        }
    }
}

/// The program and uniforms for a draw with the current state.
pub(crate) fn program(st: &mut State, o: &mut Objects) -> Option<DrawProgram> {
    let k = key(st, o);
    let linked = linked_for(&k, Bindings::Es1)?;
    let (uniforms, sampler_units) = uniforms_for(&st.es1, &k, &linked);
    Some(DrawProgram {
        linked,
        uniforms,
        sampler_units,
        es1: true,
    })
}

/// Uniform values for drawing state `e` with program `linked`.
pub(crate) fn uniforms_for(e: &Es1, k: &Key, linked: &Arc<Linked>) -> (Vec<u8>, Vec<i32>) {
    let mut p = ProgramObj {
        shaders: Vec::new(),
        bindings: HashMap::new(),
        uniforms: vec![0; linked.info.uniform_size as usize],
        sampler_units: vec![0; linked.info.sampler_slots as usize],
        linked: Some(linked.clone()),
        link_status: true,
        validate_status: true,
        log: String::new(),
        delete_pending: false,
    };
    let mut set = |name: &str, per: usize, matrix: bool, v: Vec<f32>| {
        let loc = linked.location(name);
        if loc >= 0 {
            let count = v.len() / per;
            let _ = set_uniform(&mut p, loc, count, per, matrix, false, &Values::F(v));
        }
    };
    let mv = e.top(&e.modelview);
    let pr = e.top(&e.projection);
    set("u_mvp", 16, true, mul(&pr, &mv).to_vec());
    set("u_modelview", 16, true, mv.to_vec());
    set("u_normalmatrix", 9, true, normal_matrix(&mv).to_vec());
    set("u_pointsize", 1, false, vec![e.point_size]);
    for u in 0..UNITS {
        if k.units.get(u).is_some_and(|x| x.is_some()) {
            set(
                &format!("u_texmatrix{u}"),
                16,
                true,
                e.top(&e.texture[u]).to_vec(),
            );
            set(&format!("u_envcolor{u}"), 4, false, e.env[u].color.to_vec());
            set(&format!("u_envscale{u}"), 2, false, e.env[u].scale.to_vec());
        }
    }
    if k.lighting {
        let flat =
            |f: fn(&Light) -> [f32; 4]| -> Vec<f32> { e.lights.iter().flat_map(f).collect() };
        set("u_lamb[0]", 4, false, flat(|l| l.ambient));
        set("u_ldif[0]", 4, false, flat(|l| l.diffuse));
        set("u_lspec[0]", 4, false, flat(|l| l.specular));
        set("u_lpos[0]", 4, false, flat(|l| l.position));
        set(
            "u_lspot[0]",
            4,
            false,
            flat(|l| {
                let d = l.spot_direction;
                [d[0], d[1], d[2], l.spot_cutoff.to_radians().cos()]
            }),
        );
        set(
            "u_latt[0]",
            4,
            false,
            flat(|l| {
                let a = l.attenuation;
                [a[0], a[1], a[2], l.spot_exponent]
            }),
        );
        set("u_mamb", 4, false, e.material[AMBIENT].to_vec());
        set("u_mdif", 4, false, e.material[DIFFUSE].to_vec());
        set("u_mspec", 4, false, e.material[SPECULAR].to_vec());
        set("u_memi", 4, false, e.material[EMISSION].to_vec());
        set("u_shininess", 1, false, vec![e.shininess]);
        set("u_modelambient", 4, false, e.model_ambient.to_vec());
    }
    set("u_color", 4, false, e.color.to_vec());
    set("u_alpharef", 1, false, vec![e.alpha_ref.clamp(0.0, 1.0)]);
    set("u_fogcolor", 4, false, e.fog_color.to_vec());
    set("u_fog", 3, false, e.fog.to_vec());
    // Sampler `u_samplerN` reads texture unit N.
    for (u, x) in k.units.iter().enumerate() {
        if x.is_some() {
            let loc = linked.location(&format!("u_sampler{u}"));
            if loc >= 0 {
                let _ = set_uniform(&mut p, loc, 1, 1, false, false, &Values::I(vec![u as i32]));
            }
        }
    }
    (p.uniforms, p.sampler_units)
}

/// The value a disabled fixed-function array reads.
pub(crate) fn constant(st: &State, loc: usize) -> [f32; 4] {
    let e = &st.es1;
    match loc {
        ES1_COLOR => e.color,
        ES1_NORMAL => [e.normal[0], e.normal[1], e.normal[2], 1.0],
        ES1_POINT_SIZE => [e.point_size, 0.0, 0.0, 1.0],
        l if (ES1_TEXCOORD..ES1_TEXCOORD + UNITS).contains(&l) => e.texcoord[l - ES1_TEXCOORD],
        _ => [0.0, 0.0, 0.0, 1.0],
    }
}

/// ES 1.1 state for `glGet*`, or `None` when it isn't ES 1.1's.
pub(crate) fn get(st: &State, pname: u32) -> Option<Vec<f64>> {
    if st.api != 1 {
        return None;
    }
    let e = &st.es1;
    let v = |x: &[f32]| x.iter().map(|&f| f as f64).collect::<Vec<_>>();
    let unit = (st.active_texture as usize).min(UNITS - 1);
    Some(match pname {
        GL_MATRIX_MODE => vec![e.matrix_mode as f64],
        GL_MODELVIEW_MATRIX => v(&e.top(&e.modelview)),
        GL_PROJECTION_MATRIX => v(&e.top(&e.projection)),
        GL_TEXTURE_MATRIX => v(&e.top(&e.texture[unit])),
        GL_MODELVIEW_STACK_DEPTH => vec![e.modelview.len() as f64],
        GL_PROJECTION_STACK_DEPTH => vec![e.projection.len() as f64],
        GL_TEXTURE_STACK_DEPTH => vec![e.texture[unit].len() as f64],
        GL_MAX_MODELVIEW_STACK_DEPTH => vec![16.0],
        GL_MAX_PROJECTION_STACK_DEPTH | GL_MAX_TEXTURE_STACK_DEPTH => vec![4.0],
        GL_MAX_LIGHTS => vec![LIGHTS as f64],
        GL_MAX_CLIP_PLANES => vec![6.0],
        GL_MAX_TEXTURE_UNITS => vec![UNITS as f64],
        GL_CURRENT_COLOR => v(&e.color),
        GL_CURRENT_NORMAL => v(&e.normal),
        GL_CURRENT_TEXTURE_COORDS => v(&e.texcoord[unit]),
        GL_POINT_SIZE => vec![e.point_size as f64],
        GL_POINT_SIZE_MIN => vec![e.point_size_range[0] as f64],
        GL_POINT_SIZE_MAX => vec![e.point_size_range[1] as f64],
        GL_POINT_DISTANCE_ATTENUATION => v(&e.point_attenuation),
        GL_SMOOTH_POINT_SIZE_RANGE | GL_SMOOTH_LINE_WIDTH_RANGE => vec![1.0, 64.0],
        GL_LIGHT_MODEL_AMBIENT => v(&e.model_ambient),
        GL_LIGHT_MODEL_TWO_SIDE => vec![e.two_side as u32 as f64],
        GL_FOG_COLOR => v(&e.fog_color),
        GL_FOG_DENSITY => vec![e.fog[0] as f64],
        GL_FOG_START => vec![e.fog[1] as f64],
        GL_FOG_END => vec![e.fog[2] as f64],
        GL_FOG_MODE => vec![e.fog_mode as f64],
        GL_ALPHA_TEST_FUNC => vec![e.alpha_func as f64],
        GL_ALPHA_TEST_REF => vec![e.alpha_ref as f64],
        GL_SHADE_MODEL => vec![e.shade_model as f64],
        GL_CLIENT_ACTIVE_TEXTURE => vec![(GL_TEXTURE0 + e.client_texture as u32) as f64],
        GL_TEXTURE_2D => vec![e.texture_enabled[unit] as u32 as f64],
        GL_VERTEX_ARRAY => vec![st.default_vao.arrays[ES1_VERTEX].enabled as u32 as f64],
        GL_NORMAL_ARRAY => vec![st.default_vao.arrays[ES1_NORMAL].enabled as u32 as f64],
        GL_COLOR_ARRAY => vec![st.default_vao.arrays[ES1_COLOR].enabled as u32 as f64],
        GL_TEXTURE_COORD_ARRAY => {
            vec![st.default_vao.arrays[ES1_TEXCOORD + e.client_texture].enabled as u32 as f64]
        }
        _ => return None,
    })
}

// ---- Entry points ---------------------------------------------------------------------

fn es1<R: Default>(f: impl FnOnce(&mut State, &mut Objects) -> R) -> R {
    with_gl(R::default(), f)
}

fn matrix_op(f: impl FnOnce(&mut Mat)) {
    es1(|st, _| {
        let unit = st.active_texture;
        let s = st.es1.stack(unit);
        f(s.last_mut().unwrap());
    });
}

fn mult(m: Mat) {
    matrix_op(|top| *top = mul(top, &m));
}

fn rotate(angle: f32, x: f32, y: f32, z: f32) {
    let len = (x * x + y * y + z * z).sqrt();
    if len == 0.0 {
        return;
    }
    let (x, y, z) = (x / len, y / len, z / len);
    let (s, c) = angle.to_radians().sin_cos();
    let t = 1.0 - c;
    mult([
        x * x * t + c,
        y * x * t + z * s,
        x * z * t - y * s,
        0.0,
        x * y * t - z * s,
        y * y * t + c,
        y * z * t + x * s,
        0.0,
        x * z * t + y * s,
        y * z * t - x * s,
        z * z * t + c,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
    ]);
}

fn frustum(l: f32, r: f32, b: f32, t: f32, n: f32, f: f32) {
    mult([
        2.0 * n / (r - l),
        0.0,
        0.0,
        0.0,
        0.0,
        2.0 * n / (t - b),
        0.0,
        0.0,
        (r + l) / (r - l),
        (t + b) / (t - b),
        -(f + n) / (f - n),
        -1.0,
        0.0,
        0.0,
        -2.0 * f * n / (f - n),
        0.0,
    ]);
}

fn ortho(l: f32, r: f32, b: f32, t: f32, n: f32, f: f32) {
    mult([
        2.0 / (r - l),
        0.0,
        0.0,
        0.0,
        0.0,
        2.0 / (t - b),
        0.0,
        0.0,
        0.0,
        0.0,
        -2.0 / (f - n),
        0.0,
        -(r + l) / (r - l),
        -(t + b) / (t - b),
        -(f + n) / (f - n),
        1.0,
    ]);
}

fn floats6(m: &dyn Machine) -> [f32; 6] {
    std::array::from_fn(|i| float(m, i))
}

fn fixed6(m: &dyn Machine) -> [f32; 6] {
    std::array::from_fn(|i| fixed(int(m, i)))
}

fn light(index: u32, pname: u32, v: &[f32]) {
    es1(|st, _| {
        let i = index.wrapping_sub(GL_LIGHT0) as usize;
        if i >= LIGHTS {
            return st.set_error(GL_INVALID_ENUM);
        }
        let mv = st.es1.top(&st.es1.modelview);
        let l = &mut st.es1.lights[i];
        let v4 =
            |v: &[f32]| -> [f32; 4] { std::array::from_fn(|k| v.get(k).copied().unwrap_or(0.0)) };
        match pname {
            GL_AMBIENT => l.ambient = v4(v),
            GL_DIFFUSE => l.diffuse = v4(v),
            GL_SPECULAR => l.specular = v4(v),
            GL_POSITION => l.position = transform(&mv, v4(v)),
            GL_SPOT_DIRECTION => {
                let d = transform(&mv, [v[0], v[1], v[2], 0.0]);
                l.spot_direction = [d[0], d[1], d[2]];
            }
            GL_SPOT_EXPONENT => l.spot_exponent = v[0],
            GL_SPOT_CUTOFF => l.spot_cutoff = v[0],
            GL_CONSTANT_ATTENUATION => l.attenuation[0] = v[0],
            GL_LINEAR_ATTENUATION => l.attenuation[1] = v[0],
            GL_QUADRATIC_ATTENUATION => l.attenuation[2] = v[0],
            _ => st.set_error(GL_INVALID_ENUM),
        }
    });
}

fn get_light(index: u32, pname: u32) -> Vec<f32> {
    es1(|st, _| {
        let i = index.wrapping_sub(GL_LIGHT0) as usize;
        let Some(l) = st.es1.lights.get(i) else {
            return Vec::new();
        };
        match pname {
            GL_AMBIENT => l.ambient.to_vec(),
            GL_DIFFUSE => l.diffuse.to_vec(),
            GL_SPECULAR => l.specular.to_vec(),
            GL_POSITION => l.position.to_vec(),
            GL_SPOT_DIRECTION => l.spot_direction.to_vec(),
            GL_SPOT_EXPONENT => vec![l.spot_exponent],
            GL_SPOT_CUTOFF => vec![l.spot_cutoff],
            GL_CONSTANT_ATTENUATION => vec![l.attenuation[0]],
            GL_LINEAR_ATTENUATION => vec![l.attenuation[1]],
            GL_QUADRATIC_ATTENUATION => vec![l.attenuation[2]],
            _ => Vec::new(),
        }
    })
}

fn light_model(pname: u32, v: &[f32]) {
    es1(|st, _| match pname {
        GL_LIGHT_MODEL_AMBIENT => {
            st.es1.model_ambient = std::array::from_fn(|k| v.get(k).copied().unwrap_or(0.0))
        }
        GL_LIGHT_MODEL_TWO_SIDE => st.es1.two_side = v[0] != 0.0,
        _ => st.set_error(GL_INVALID_ENUM),
    });
}

fn material(pname: u32, v: &[f32]) {
    es1(|st, _| {
        let v4: [f32; 4] = std::array::from_fn(|k| v.get(k).copied().unwrap_or(0.0));
        let m = &mut st.es1.material;
        match pname {
            GL_AMBIENT => m[AMBIENT] = v4,
            GL_DIFFUSE => m[DIFFUSE] = v4,
            GL_SPECULAR => m[SPECULAR] = v4,
            GL_EMISSION => m[EMISSION] = v4,
            GL_AMBIENT_AND_DIFFUSE => {
                m[AMBIENT] = v4;
                m[DIFFUSE] = v4;
            }
            GL_SHININESS => st.es1.shininess = v[0],
            _ => st.set_error(GL_INVALID_ENUM),
        }
    });
}

fn get_material(pname: u32) -> Vec<f32> {
    es1(|st, _| {
        let m = &st.es1.material;
        match pname {
            GL_AMBIENT => m[AMBIENT].to_vec(),
            GL_DIFFUSE => m[DIFFUSE].to_vec(),
            GL_SPECULAR => m[SPECULAR].to_vec(),
            GL_EMISSION => m[EMISSION].to_vec(),
            GL_SHININESS => vec![st.es1.shininess],
            _ => Vec::new(),
        }
    })
}

fn tex_env(target: u32, pname: u32, v: &[f32]) {
    es1(|st, _| {
        let unit = (st.active_texture as usize).min(UNITS - 1);
        let e = &mut st.es1.env[unit];
        let x = v.first().copied().unwrap_or(0.0);
        let k = x as u32;
        match (target, pname) {
            (GL_POINT_SPRITE_OES, GL_COORD_REPLACE_OES) => e.coord_replace = x != 0.0,
            (_, GL_TEXTURE_ENV_MODE) => e.mode = k,
            (_, GL_TEXTURE_ENV_COLOR) => {
                e.color = std::array::from_fn(|i| v.get(i).copied().unwrap_or(0.0))
            }
            (_, GL_COMBINE_RGB) => e.combine[0] = k,
            (_, GL_COMBINE_ALPHA) => e.combine[1] = k,
            (_, GL_SRC0_RGB) => e.src[0][0] = k,
            (_, GL_SRC1_RGB) => e.src[0][1] = k,
            (_, GL_SRC2_RGB) => e.src[0][2] = k,
            (_, GL_SRC0_ALPHA) => e.src[1][0] = k,
            (_, GL_SRC1_ALPHA) => e.src[1][1] = k,
            (_, GL_SRC2_ALPHA) => e.src[1][2] = k,
            (_, GL_OPERAND0_RGB) => e.operand[0][0] = k,
            (_, GL_OPERAND1_RGB) => e.operand[0][1] = k,
            (_, GL_OPERAND2_RGB) => e.operand[0][2] = k,
            (_, GL_OPERAND0_ALPHA) => e.operand[1][0] = k,
            (_, GL_OPERAND1_ALPHA) => e.operand[1][1] = k,
            (_, GL_OPERAND2_ALPHA) => e.operand[1][2] = k,
            (_, GL_RGB_SCALE) => e.scale[0] = x,
            (_, GL_ALPHA_SCALE) => e.scale[1] = x,
            (_, GL_TEXTURE_LOD_BIAS_EXT) => {}
            _ => st.set_error(GL_INVALID_ENUM),
        }
    });
}

fn get_tex_env(pname: u32) -> Vec<f32> {
    es1(|st, _| {
        let unit = (st.active_texture as usize).min(UNITS - 1);
        let e = &st.es1.env[unit];
        match pname {
            GL_TEXTURE_ENV_MODE => vec![e.mode as f32],
            GL_TEXTURE_ENV_COLOR => e.color.to_vec(),
            GL_COMBINE_RGB => vec![e.combine[0] as f32],
            GL_COMBINE_ALPHA => vec![e.combine[1] as f32],
            GL_RGB_SCALE => vec![e.scale[0]],
            GL_ALPHA_SCALE => vec![e.scale[1]],
            GL_COORD_REPLACE_OES => vec![e.coord_replace as u32 as f32],
            _ => vec![0.0],
        }
    })
}

fn fog(pname: u32, v: &[f32]) {
    es1(|st, _| {
        let x = v.first().copied().unwrap_or(0.0);
        match pname {
            GL_FOG_MODE => st.es1.fog_mode = x as u32,
            GL_FOG_DENSITY => st.es1.fog[0] = x,
            GL_FOG_START => st.es1.fog[1] = x,
            GL_FOG_END => st.es1.fog[2] = x,
            GL_FOG_COLOR => {
                st.es1.fog_color = std::array::from_fn(|i| v.get(i).copied().unwrap_or(0.0))
            }
            _ => st.set_error(GL_INVALID_ENUM),
        }
    });
}

fn point_parameter(pname: u32, v: &[f32]) {
    es1(|st, _| match pname {
        GL_POINT_SIZE_MIN => st.es1.point_size_range[0] = v[0],
        GL_POINT_SIZE_MAX => st.es1.point_size_range[1] = v[0],
        GL_POINT_DISTANCE_ATTENUATION => {
            st.es1.point_attenuation = std::array::from_fn(|i| v.get(i).copied().unwrap_or(0.0))
        }
        GL_POINT_FADE_THRESHOLD_SIZE => {}
        _ => st.set_error(GL_INVALID_ENUM),
    });
}

/// Which array a client state names.
fn client_array(st: &State, array: u32) -> Option<usize> {
    Some(match array {
        GL_VERTEX_ARRAY => ES1_VERTEX,
        GL_NORMAL_ARRAY => ES1_NORMAL,
        GL_COLOR_ARRAY => ES1_COLOR,
        GL_POINT_SIZE_ARRAY_OES => ES1_POINT_SIZE,
        GL_TEXTURE_COORD_ARRAY => ES1_TEXCOORD + st.es1.client_texture,
        _ => return None,
    })
}

fn client_state(m: &mut dyn Machine, on: bool) -> Result<()> {
    let array = uint(m, 0);
    es1(|st, o| match client_array(st, array) {
        Some(i) => st.vao_mut(o).arrays[i].enabled = on,
        None => st.set_error(GL_INVALID_ENUM),
    });
    Ok(())
}

/// `glEnable`/`glDisable` of ES 1.1 state that isn't a plain flag.
pub(crate) fn set_cap(st: &mut State, cap: u32, on: bool) -> bool {
    if st.api != 1 {
        return false;
    }
    if cap == GL_TEXTURE_2D {
        let unit = (st.active_texture as usize).min(UNITS - 1);
        st.es1.texture_enabled[unit] = on;
        return true;
    }
    false
}

macro_rules! fv {
    ($f:expr, $n:expr) => {
        |m: &mut dyn Machine| {
            let (a, ptr) = (uint(m, 0), m.x(1));
            let v: Vec<f32> = read_slice(ptr, $n);
            $f(a, &v);
            Ok(())
        }
    };
}

macro_rules! xv {
    ($f:expr, $n:expr) => {
        |m: &mut dyn Machine| {
            let (a, ptr) = (uint(m, 0), m.x(1));
            let v: Vec<f32> = read_slice::<i32>(ptr, $n).into_iter().map(fixed).collect();
            $f(a, &v);
            Ok(())
        }
    };
}

fn color(c: [f32; 4]) {
    es1(|st, _| st.es1.color = c);
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_glMatrixMode", |m| {
            let mode = uint(m, 0);
            es1(|st, _| st.es1.matrix_mode = mode);
            Ok(())
        }),
        ("_glLoadIdentity", |_| {
            matrix_op(|t| *t = IDENTITY);
            Ok(())
        }),
        ("_glLoadMatrixf", |m| {
            let v: Vec<f32> = read_slice(m.x(0), 16);
            matrix_op(|t| t.copy_from_slice(&v));
            Ok(())
        }),
        ("_glLoadMatrixx", |m| {
            let v: Vec<f32> = read_slice::<i32>(m.x(0), 16)
                .into_iter()
                .map(fixed)
                .collect();
            matrix_op(|t| t.copy_from_slice(&v));
            Ok(())
        }),
        ("_glMultMatrixf", |m| {
            let v: Vec<f32> = read_slice(m.x(0), 16);
            mult(v.try_into().unwrap_or(IDENTITY));
            Ok(())
        }),
        ("_glMultMatrixx", |m| {
            let v: Vec<f32> = read_slice::<i32>(m.x(0), 16)
                .into_iter()
                .map(fixed)
                .collect();
            mult(v.try_into().unwrap_or(IDENTITY));
            Ok(())
        }),
        ("_glPushMatrix", |_| {
            es1(|st, _| {
                let unit = st.active_texture;
                let s = st.es1.stack(unit);
                if s.len() >= 32 {
                    return st.set_error(GL_STACK_OVERFLOW);
                }
                let top = *s.last().unwrap();
                s.push(top);
            });
            Ok(())
        }),
        ("_glPopMatrix", |_| {
            es1(|st, _| {
                let unit = st.active_texture;
                let s = st.es1.stack(unit);
                if s.len() <= 1 {
                    return st.set_error(GL_STACK_UNDERFLOW);
                }
                s.pop();
            });
            Ok(())
        }),
        ("_glTranslatef", |m| {
            let (x, y, z) = (float(m, 0), float(m, 1), float(m, 2));
            mult(translation(x, y, z));
            Ok(())
        }),
        ("_glTranslatex", |m| {
            let (x, y, z) = (fixed(int(m, 0)), fixed(int(m, 1)), fixed(int(m, 2)));
            mult(translation(x, y, z));
            Ok(())
        }),
        ("_glScalef", |m| {
            let (x, y, z) = (float(m, 0), float(m, 1), float(m, 2));
            mult(scaling(x, y, z));
            Ok(())
        }),
        ("_glScalex", |m| {
            let (x, y, z) = (fixed(int(m, 0)), fixed(int(m, 1)), fixed(int(m, 2)));
            mult(scaling(x, y, z));
            Ok(())
        }),
        ("_glRotatef", |m| {
            rotate(float(m, 0), float(m, 1), float(m, 2), float(m, 3));
            Ok(())
        }),
        ("_glRotatex", |m| {
            rotate(
                fixed(int(m, 0)),
                fixed(int(m, 1)),
                fixed(int(m, 2)),
                fixed(int(m, 3)),
            );
            Ok(())
        }),
        ("_glFrustumf", |m| {
            let [l, r, b, t, n, f] = floats6(m);
            frustum(l, r, b, t, n, f);
            Ok(())
        }),
        ("_glFrustumx", |m| {
            let [l, r, b, t, n, f] = fixed6(m);
            frustum(l, r, b, t, n, f);
            Ok(())
        }),
        ("_glOrthof", |m| {
            let [l, r, b, t, n, f] = floats6(m);
            ortho(l, r, b, t, n, f);
            Ok(())
        }),
        ("_glOrthox", |m| {
            let [l, r, b, t, n, f] = fixed6(m);
            ortho(l, r, b, t, n, f);
            Ok(())
        }),
        ("_glColor4f", |m| {
            color([float(m, 0), float(m, 1), float(m, 2), float(m, 3)]);
            Ok(())
        }),
        ("_glColor4ub", |m| {
            color(std::array::from_fn(|i| (m.x(i) & 0xff) as f32 / 255.0));
            Ok(())
        }),
        ("_glColor4x", |m| {
            color(std::array::from_fn(|i| fixed(int(m, i))));
            Ok(())
        }),
        ("_glNormal3f", |m| {
            let n = [float(m, 0), float(m, 1), float(m, 2)];
            es1(|st, _| st.es1.normal = n);
            Ok(())
        }),
        ("_glNormal3x", |m| {
            let n = [fixed(int(m, 0)), fixed(int(m, 1)), fixed(int(m, 2))];
            es1(|st, _| st.es1.normal = n);
            Ok(())
        }),
        ("_glMultiTexCoord4f", |m| {
            let (u, t) = (
                uint(m, 0),
                [float(m, 0), float(m, 1), float(m, 2), float(m, 3)],
            );
            es1(|st, _| {
                if let Some(x) = st
                    .es1
                    .texcoord
                    .get_mut(u.wrapping_sub(GL_TEXTURE0) as usize)
                {
                    *x = t;
                }
            });
            Ok(())
        }),
        ("_glMultiTexCoord4x", |m| {
            let u = uint(m, 0);
            let t = [
                fixed(int(m, 1)),
                fixed(int(m, 2)),
                fixed(int(m, 3)),
                fixed(int(m, 4)),
            ];
            es1(|st, _| {
                if let Some(x) = st
                    .es1
                    .texcoord
                    .get_mut(u.wrapping_sub(GL_TEXTURE0) as usize)
                {
                    *x = t;
                }
            });
            Ok(())
        }),
        ("_glVertexPointer", |m| {
            let s = int(m, 0);
            let (ty, stride, ptr) = (uint(m, 1), int(m, 2), m.x(3));
            es1(|st, o| super::gl::set_pointer(st, o, ES1_VERTEX, s, ty, false, stride, ptr));
            Ok(())
        }),
        ("_glColorPointer", |m| {
            let s = int(m, 0);
            let (ty, stride, ptr) = (uint(m, 1), int(m, 2), m.x(3));
            es1(|st, o| {
                let norm = ty == GL_UNSIGNED_BYTE;
                super::gl::set_pointer(st, o, ES1_COLOR, s, ty, norm, stride, ptr)
            });
            Ok(())
        }),
        ("_glNormalPointer", |m| {
            let (ty, stride, ptr) = (uint(m, 0), int(m, 1), m.x(2));
            es1(|st, o| {
                let norm = matches!(ty, GL_BYTE | GL_SHORT);
                super::gl::set_pointer(st, o, ES1_NORMAL, 3, ty, norm, stride, ptr)
            });
            Ok(())
        }),
        ("_glTexCoordPointer", |m| {
            let s = int(m, 0);
            let (ty, stride, ptr) = (uint(m, 1), int(m, 2), m.x(3));
            es1(|st, o| {
                let i = ES1_TEXCOORD + st.es1.client_texture;
                super::gl::set_pointer(st, o, i, s, ty, false, stride, ptr)
            });
            Ok(())
        }),
        ("_glPointSizePointerOES", |m| {
            let (ty, stride, ptr) = (uint(m, 0), int(m, 1), m.x(2));
            es1(|st, o| super::gl::set_pointer(st, o, ES1_POINT_SIZE, 1, ty, false, stride, ptr));
            Ok(())
        }),
        ("_glEnableClientState", |m| client_state(m, true)),
        ("_glDisableClientState", |m| client_state(m, false)),
        ("_glClientActiveTexture", |m| {
            let u = uint(m, 0).wrapping_sub(GL_TEXTURE0) as usize;
            es1(|st, _| {
                if u < UNITS {
                    st.es1.client_texture = u;
                } else {
                    st.set_error(GL_INVALID_ENUM);
                }
            });
            Ok(())
        }),
        ("_glLightf", |m| {
            light(uint(m, 0), uint(m, 1), &[float(m, 0)]);
            Ok(())
        }),
        ("_glLightx", |m| {
            light(uint(m, 0), uint(m, 1), &[fixed(int(m, 2))]);
            Ok(())
        }),
        ("_glLightfv", |m| {
            let v: Vec<f32> = read_slice(m.x(2), 4);
            light(uint(m, 0), uint(m, 1), &v);
            Ok(())
        }),
        ("_glLightxv", |m| {
            let v: Vec<f32> = read_slice::<i32>(m.x(2), 4)
                .into_iter()
                .map(fixed)
                .collect();
            light(uint(m, 0), uint(m, 1), &v);
            Ok(())
        }),
        ("_glGetLightfv", |m| {
            let v = get_light(uint(m, 0), uint(m, 1));
            super::write_slice(m.x(2), &v);
            Ok(())
        }),
        ("_glGetLightxv", |m| {
            let v: Vec<i32> = get_light(uint(m, 0), uint(m, 1))
                .iter()
                .map(|x| (x * 65536.0) as i32)
                .collect();
            super::write_slice(m.x(2), &v);
            Ok(())
        }),
        ("_glLightModelf", |m| {
            light_model(uint(m, 0), &[float(m, 0)]);
            Ok(())
        }),
        ("_glLightModelx", |m| {
            light_model(uint(m, 0), &[fixed(int(m, 1))]);
            Ok(())
        }),
        ("_glLightModelfv", fv!(light_model, 4)),
        ("_glLightModelxv", xv!(light_model, 4)),
        ("_glMaterialf", |m| {
            material(uint(m, 1), &[float(m, 0)]);
            Ok(())
        }),
        ("_glMaterialx", |m| {
            material(uint(m, 1), &[fixed(int(m, 2))]);
            Ok(())
        }),
        ("_glMaterialfv", |m| {
            let v: Vec<f32> = read_slice(m.x(2), 4);
            material(uint(m, 1), &v);
            Ok(())
        }),
        ("_glMaterialxv", |m| {
            let v: Vec<f32> = read_slice::<i32>(m.x(2), 4)
                .into_iter()
                .map(fixed)
                .collect();
            material(uint(m, 1), &v);
            Ok(())
        }),
        ("_glGetMaterialfv", |m| {
            let v = get_material(uint(m, 1));
            super::write_slice(m.x(2), &v);
            Ok(())
        }),
        ("_glTexEnvf", |m| {
            tex_env(uint(m, 0), uint(m, 1), &[float(m, 0)]);
            Ok(())
        }),
        ("_glTexEnvi", |m| {
            tex_env(uint(m, 0), uint(m, 1), &[int(m, 2) as f32]);
            Ok(())
        }),
        ("_glTexEnvx", |m| {
            // Enums passed as fixed are passed as their value.
            let (t, p, v) = (uint(m, 0), uint(m, 1), int(m, 2));
            let x = if matches!(p, GL_RGB_SCALE | GL_ALPHA_SCALE) {
                fixed(v)
            } else {
                v as f32
            };
            tex_env(t, p, &[x]);
            Ok(())
        }),
        ("_glTexEnvfv", |m| {
            let (t, p) = (uint(m, 0), uint(m, 1));
            let v: Vec<f32> = read_slice(m.x(2), if p == GL_TEXTURE_ENV_COLOR { 4 } else { 1 });
            tex_env(t, p, &v);
            Ok(())
        }),
        ("_glTexEnviv", |m| {
            let (t, p) = (uint(m, 0), uint(m, 1));
            let n = if p == GL_TEXTURE_ENV_COLOR { 4 } else { 1 };
            let v: Vec<f32> = read_slice::<i32>(m.x(2), n)
                .into_iter()
                .map(|x| {
                    if n == 4 {
                        x as f32 / i32::MAX as f32
                    } else {
                        x as f32
                    }
                })
                .collect();
            tex_env(t, p, &v);
            Ok(())
        }),
        ("_glTexEnvxv", |m| {
            let (t, p) = (uint(m, 0), uint(m, 1));
            let n = if p == GL_TEXTURE_ENV_COLOR { 4 } else { 1 };
            let v: Vec<f32> = read_slice::<i32>(m.x(2), n)
                .into_iter()
                .map(|x| if n == 4 { fixed(x) } else { x as f32 })
                .collect();
            tex_env(t, p, &v);
            Ok(())
        }),
        ("_glGetTexEnvfv", |m| {
            let v = get_tex_env(uint(m, 1));
            super::write_slice(m.x(2), &v);
            Ok(())
        }),
        ("_glGetTexEnviv", |m| {
            let v: Vec<i32> = get_tex_env(uint(m, 1)).iter().map(|&x| x as i32).collect();
            super::write_slice(m.x(2), &v);
            Ok(())
        }),
        ("_glFogf", |m| {
            fog(uint(m, 0), &[float(m, 0)]);
            Ok(())
        }),
        ("_glFogx", |m| {
            let (p, v) = (uint(m, 0), int(m, 1));
            let x = if p == GL_FOG_MODE { v as f32 } else { fixed(v) };
            fog(p, &[x]);
            Ok(())
        }),
        ("_glFogfv", |m| {
            let p = uint(m, 0);
            let v: Vec<f32> = read_slice(m.x(1), if p == GL_FOG_COLOR { 4 } else { 1 });
            fog(p, &v);
            Ok(())
        }),
        ("_glFogxv", |m| {
            let p = uint(m, 0);
            let v: Vec<f32> = read_slice::<i32>(m.x(1), if p == GL_FOG_COLOR { 4 } else { 1 })
                .into_iter()
                .map(|x| if p == GL_FOG_MODE { x as f32 } else { fixed(x) })
                .collect();
            fog(p, &v);
            Ok(())
        }),
        ("_glAlphaFunc", |m| {
            let (f, r) = (uint(m, 0), float(m, 0));
            es1(|st, _| {
                st.es1.alpha_func = f;
                st.es1.alpha_ref = r;
            });
            Ok(())
        }),
        ("_glAlphaFuncx", |m| {
            let (f, r) = (uint(m, 0), fixed(int(m, 1)));
            es1(|st, _| {
                st.es1.alpha_func = f;
                st.es1.alpha_ref = r;
            });
            Ok(())
        }),
        ("_glPointSize", |m| {
            let s = float(m, 0);
            es1(|st, _| st.es1.point_size = s);
            Ok(())
        }),
        ("_glPointSizex", |m| {
            let s = fixed(int(m, 0));
            es1(|st, _| st.es1.point_size = s);
            Ok(())
        }),
        ("_glPointParameterf", |m| {
            point_parameter(uint(m, 0), &[float(m, 0)]);
            Ok(())
        }),
        ("_glPointParameterx", |m| {
            point_parameter(uint(m, 0), &[fixed(int(m, 1))]);
            Ok(())
        }),
        ("_glPointParameterfv", fv!(point_parameter, 3)),
        ("_glPointParameterxv", xv!(point_parameter, 3)),
        ("_glShadeModel", |m| {
            let v = uint(m, 0);
            es1(|st, _| st.es1.shade_model = v);
            Ok(())
        }),
        ("_glLogicOp", |_| Ok(())),
        ("_glClipPlanef", |m| {
            let (p, v) = (uint(m, 0), read_slice::<f32>(m.x(1), 4));
            es1(|st, _| {
                if let Some(c) = st
                    .es1
                    .clip_planes
                    .get_mut(p.wrapping_sub(GL_CLIP_PLANE0) as usize)
                {
                    c.copy_from_slice(&v);
                }
            });
            Ok(())
        }),
        ("_glClipPlanex", |_| Ok(())),
        ("_glGetClipPlanef", |m| {
            let p = uint(m, 0);
            let v = es1(|st, _| {
                st.es1
                    .clip_planes
                    .get(p.wrapping_sub(GL_CLIP_PLANE0) as usize)
                    .copied()
            });
            if let Some(v) = v {
                super::write_slice(m.x(1), &v);
            }
            Ok(())
        }),
        ("_glDrawTexfOES", |m| {
            let v = [
                float(m, 0),
                float(m, 1),
                float(m, 2),
                float(m, 3),
                float(m, 4),
            ];
            draw_tex(v);
            Ok(())
        }),
        ("_glDrawTexiOES", |m| {
            let v: [f32; 5] = std::array::from_fn(|i| int(m, i) as f32);
            draw_tex(v);
            Ok(())
        }),
        ("_glDrawTexsOES", |m| {
            let v: [f32; 5] = std::array::from_fn(|i| m.x(i) as i16 as f32);
            draw_tex(v);
            Ok(())
        }),
        ("_glDrawTexxOES", |m| {
            let v: [f32; 5] = std::array::from_fn(|i| fixed(int(m, i)));
            draw_tex(v);
            Ok(())
        }),
        ("_glDrawTexfvOES", |m| {
            let v: Vec<f32> = read_slice(m.x(0), 5);
            draw_tex(v.try_into().unwrap_or([0.0; 5]));
            Ok(())
        }),
        ("_glDrawTexivOES", |m| {
            let v: Vec<f32> = read_slice::<i32>(m.x(0), 5)
                .into_iter()
                .map(|x| x as f32)
                .collect();
            draw_tex(v.try_into().unwrap_or([0.0; 5]));
            Ok(())
        }),
        ("_glCurrentPaletteMatrixOES", |_| Ok(())),
        ("_glLoadPaletteFromModelViewMatrixOES", |_| Ok(())),
        ("_glMatrixIndexPointerOES", |_| Ok(())),
        ("_glWeightPointerOES", |_| Ok(())),
    ]
}

fn translation(x: f32, y: f32, z: f32) -> Mat {
    let mut m = IDENTITY;
    m[12] = x;
    m[13] = y;
    m[14] = z;
    m
}

fn scaling(x: f32, y: f32, z: f32) -> Mat {
    let mut m = IDENTITY;
    m[0] = x;
    m[5] = y;
    m[10] = z;
    m
}

/// `glDrawTexOES`: a window-aligned rectangle with each enabled texture's
/// crop rectangle on it. Drawn as a quad with the fixed-function program,
/// with the matrices swapped for the draw.
fn draw_tex([x, y, z, w, h]: [f32; 5]) {
    es1(|st, o| {
        let [vx, vy, vw, vh] = st.viewport;
        if vw <= 0 || vh <= 0 {
            return;
        }
        // Window position to clip space, depth from z (0..1).
        let ndc = |px: f32, py: f32| -> [f32; 4] {
            [
                (px - vx as f32) / vw as f32 * 2.0 - 1.0,
                (py - vy as f32) / vh as f32 * 2.0 - 1.0,
                z.clamp(0.0, 1.0) * 2.0 - 1.0,
                1.0,
            ]
        };
        let corners = [ndc(x, y), ndc(x + w, y), ndc(x, y + h), ndc(x + w, y + h)];
        let mut texcoords = Vec::new();
        for unit in &st.units[..UNITS] {
            let crop = o.textures.get(&unit.texture_2d).and_then(|t| {
                Some((
                    t.crop?,
                    t.image.as_ref()?.width as f32,
                    t.image.as_ref()?.height as f32,
                ))
            });
            let tc = match crop {
                Some(([cx, cy, cw, ch], tw, th)) => [
                    [cx / tw, cy / th],
                    [(cx + cw) / tw, cy / th],
                    [cx / tw, (cy + ch) / th],
                    [(cx + cw) / tw, (cy + ch) / th],
                ],
                None => [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]],
            };
            texcoords.push(tc);
        }
        // Save what the draw changes.
        let saved_vao = st.default_vao.clone();
        let saved_vao_name = std::mem::replace(&mut st.vao, 0);
        let saved_mv = std::mem::replace(&mut st.es1.modelview, vec![IDENTITY]);
        let saved_pr = std::mem::replace(&mut st.es1.projection, vec![IDENTITY]);
        let saved_tex = st.es1.texture.clone();
        let saved_lighting = st.caps.insert(GL_LIGHTING, false);
        let saved_fog = st.caps.insert(GL_FOG, false);
        for t in st.es1.texture.iter_mut() {
            *t = vec![IDENTITY];
        }
        // The arrays live in scratch memory for the draw.
        let positions: Vec<f32> = corners.iter().flatten().copied().collect();
        let pos_ptr = crate::mem::alloc(positions.len() * 4);
        super::write_slice(pos_ptr, &positions);
        let mut tex_ptrs = Vec::new();
        let arrays = &mut st.default_vao.arrays;
        for a in arrays.iter_mut() {
            a.enabled = false;
        }
        arrays[ES1_VERTEX] = super::AttribArray {
            enabled: true,
            size: 4,
            ty: GL_FLOAT,
            normalized: false,
            stride: 0,
            pointer: pos_ptr,
            buffer: 0,
        };
        for (u, tc) in texcoords.iter().enumerate() {
            let v: Vec<f32> = tc.iter().flatten().copied().collect();
            let p = crate::mem::alloc(v.len() * 4);
            super::write_slice(p, &v);
            tex_ptrs.push(p);
            arrays[ES1_TEXCOORD + u] = super::AttribArray {
                enabled: true,
                size: 2,
                ty: GL_FLOAT,
                normalized: false,
                stride: 0,
                pointer: p,
                buffer: 0,
            };
        }
        super::draw::draw_ids(st, o, GL_TRIANGLE_STRIP, vec![0, 1, 2, 3]);
        crate::mem::free(pos_ptr);
        for p in tex_ptrs {
            crate::mem::free(p);
        }
        st.default_vao = saved_vao;
        st.vao = saved_vao_name;
        st.es1.modelview = saved_mv;
        st.es1.projection = saved_pr;
        st.es1.texture = saved_tex;
        st.caps.insert(GL_LIGHTING, saved_lighting.unwrap_or(false));
        st.caps.insert(GL_FOG, saved_fog.unwrap_or(false));
    });
}

#[cfg(test)]
mod tests {
    use super::super::Tex;
    use super::*;

    /// Every fixed-function program can go to a GPU, not only the CPU.
    #[test]
    fn fixed_function_programs_translate_for_a_gpu() {
        let mut o = Objects::default();
        o.textures.insert(
            1,
            Tex {
                image: Some(Arc::new(super::super::pixels::new_texture(
                    1,
                    1,
                    crate::metal::texture::RGBA8_UNORM,
                ))),
                internal_format: GL_RGBA,
                ..Default::default()
            },
        );
        let mut e = Es1::default();
        e.texture_enabled[0] = true;
        let cases: Vec<(&[u32], [u32; UNITS], bool)> = vec![
            (&[], [0; UNITS], false),
            (&[], [0; UNITS], true),
            (&[GL_LIGHTING, GL_LIGHT0, GL_NORMALIZE], [0; UNITS], false),
            (
                &[GL_LIGHTING, GL_LIGHT0, GL_LIGHT1, GL_COLOR_MATERIAL],
                [0; UNITS],
                false,
            ),
            (&[], [1, 0, 0, 0], false),
            (&[GL_FOG, GL_ALPHA_TEST], [1, 0, 0, 0], false),
            (&[GL_POINT_SPRITE_OES], [1, 0, 0, 0], false),
        ];
        e.env[0].coord_replace = true;
        let mut failed = Vec::new();
        for (caps, textures, constant) in cases {
            e.alpha_func = GL_GREATER;
            let enabled = |c: u32| caps.contains(&c);
            let k = key_for(&e, &enabled, &o, &textures, false, constant);
            for b in [Bindings::Es1, Bindings::GLKit] {
                let l = linked_for(&k, b).expect("links");
                // Points are drawn as quads on a GPU.
                let Some((quads, corner)) = l.point_quads() else {
                    failed.push(format!("{k:?}: no point quads"));
                    continue;
                };
                assert!((corner as usize) < super::super::MAX_ATTRIBS);
                for p in [&quads.vertex, &quads.fragment] {
                    match p.shader().map(|s| s.wgsl()) {
                        Some(Ok(_)) => {}
                        Some(Err(e)) => failed.push(format!("{k:?} as quads: {e}")),
                        None => failed.push(format!("{k:?} as quads: no translation")),
                    }
                }
                // GPUs take attribute locations 0..16 only.
                for a in &l.info.attributes {
                    if a.location as usize >= super::super::MAX_ATTRIBS {
                        failed.push(format!("{k:?}: {} at location {}", a.name, a.location));
                    }
                }
                // Point sprites read point coordinates, which only the
                // quads above have on a GPU.
                let sprite = k.units.iter().flatten().any(|u| u.sprite);
                for p in [&l.vertex, &l.fragment] {
                    if sprite {
                        continue;
                    }
                    if let Err(e) = p.shader().map(|s| s.wgsl()).unwrap_or(Ok(String::new())) {
                        failed.push(format!("{k:?}: {e}"));
                    }
                    if p.shader().is_none() {
                        failed.push(format!("{k:?}: no translation"));
                    }
                }
            }
        }
        assert!(failed.is_empty(), "no GPU translation for {failed:#?}");
    }
}
