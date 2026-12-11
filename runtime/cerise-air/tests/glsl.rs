//! GLSL ES shaders compiled to AIR form: each runs in the interpreter
//! with known inputs, and translates to a valid naga module.

use std::collections::HashMap;

use cerise_air::air::{self, Arg};
use cerise_air::glsl::{self, LinkOptions, Stage, UNIFORM_SLOT};
use cerise_air::interp::{Level, Machine, Textures, Val};

struct Checker;

impl Textures for Checker {
    fn sample(&self, _t: u32, _s: u32, c: [f32; 2], _l: Level) -> [f32; 4] {
        // A 2x2 checkerboard over the unit square.
        let on = ((c[0] * 2.0).floor() as i32 + (c[1] * 2.0).floor() as i32) & 1 == 1;
        if on {
            [1.0, 1.0, 1.0, 1.0]
        } else {
            [0.0, 0.0, 0.0, 1.0]
        }
    }
}

fn floats(v: &Val) -> Vec<f32> {
    match v {
        Val::Agg(x) => x.iter().flat_map(floats).collect(),
        x => vec![x.f()],
    }
}

fn link(vs: &str, fs: &str, flip: bool) -> glsl::Program {
    let v = glsl::compile(Stage::Vertex, vs).unwrap_or_else(|e| panic!("vs: {e}"));
    let f = glsl::compile(Stage::Fragment, fs).unwrap_or_else(|e| panic!("fs: {e}"));
    let p = glsl::link(
        &v,
        &f,
        &LinkOptions {
            flip_y: flip,
            ..Default::default()
        },
    )
    .unwrap_or_else(|e| panic!("link: {e}"));
    for name in [&p.vertex, &p.fragment] {
        let s = p
            .translate(name)
            .unwrap_or_else(|e| panic!("translate {name}: {e}"));
        s.wgsl().unwrap_or_else(|e| panic!("wgsl {name}: {e}"));
    }
    p
}

/// Writes uniform `name` (floats, packed into the program's layout).
fn set(p: &glsl::Program, buf: &mut Vec<u8>, name: &str, values: &[f32]) {
    let u = p
        .uniforms
        .iter()
        .find(|u| u.name == name || u.name == format!("{name}[0]"))
        .unwrap_or_else(|| panic!("no uniform {name}"));
    let (cols, rows) = match u.ty {
        glsl::Ty::Mat(c, r) => (c as usize, r as usize),
        glsl::Ty::V(_, n) => (1, n as usize),
        _ => (1, 1),
    };
    let per = cols * rows;
    for (e, chunk) in values.chunks(per).enumerate() {
        for c in 0..cols {
            for r in 0..rows {
                let at = u.offset as usize + e * u.stride as usize + c * 16 + r * 4;
                if buf.len() < at + 4 {
                    buf.resize(at + 4, 0);
                }
                let v = chunk.get(c * rows + r).copied().unwrap_or(0.0);
                let bytes = if matches!(u.ty, glsl::Ty::V(glsl::Base::Int | glsl::Base::Bool, _)) {
                    (v as i32).to_le_bytes()
                } else {
                    v.to_le_bytes()
                };
                buf[at..at + 4].copy_from_slice(&bytes);
            }
        }
    }
}

fn entry(p: &glsl::Program, name: &str) -> air::EntryPoint {
    air::entry_points(&p.module)
        .into_iter()
        .find(|e| e.name == name)
        .unwrap()
}

/// Runs the vertex shader with `attrs` (by location); returns the outputs.
fn run_vertex(p: &glsl::Program, uniforms: &[u8], attrs: &[(u32, Vec<f32>)]) -> Vec<Vec<f32>> {
    let e = entry(p, &p.vertex);
    let consts = HashMap::new();
    let mut m = Machine::new(&p.module, &consts, &Checker);
    let mut inputs = HashMap::new();
    for (i, a) in e.args.iter().enumerate() {
        if let Arg::VertexInput { location } = a {
            let v = attrs
                .iter()
                .find(|x| x.0 == *location)
                .map(|x| x.1.clone())
                .unwrap_or_default();
            inputs.insert(i, Val::Agg(v.into_iter().map(Val::F).collect()));
        }
    }
    let mut buffers = HashMap::new();
    buffers.insert(UNIFORM_SLOT, uniforms.to_vec());
    let out = m.run_entry(&e, &inputs, &buffers).expect("vertex runs");
    out.iter().map(floats).collect()
}

fn run_fragment(
    p: &glsl::Program,
    uniforms: &[u8],
    varyings: &[(u32, Vec<f32>)],
    pos: [f32; 4],
) -> Option<Vec<f32>> {
    let e = entry(p, &p.fragment);
    let consts = HashMap::new();
    let mut m = Machine::new(&p.module, &consts, &Checker);
    let mut inputs = HashMap::new();
    for (i, a) in e.args.iter().enumerate() {
        match a {
            Arg::Varying { location, .. } => {
                let v = varyings
                    .iter()
                    .find(|x| x.0 == *location)
                    .map(|x| x.1.clone())
                    .unwrap_or_default();
                let val = if v.len() == 1 {
                    Val::F(v[0])
                } else {
                    Val::Agg(v.into_iter().map(Val::F).collect())
                };
                inputs.insert(i, val);
            }
            Arg::Position => {
                inputs.insert(i, Val::Agg(pos.iter().map(|&x| Val::F(x)).collect()));
            }
            Arg::FrontFacing => {
                inputs.insert(i, Val::I(1));
            }
            _ => {}
        }
    }
    let mut buffers = HashMap::new();
    buffers.insert(UNIFORM_SLOT, uniforms.to_vec());
    let out = m.run_entry(&e, &inputs, &buffers).expect("fragment runs");
    if m.discarded() {
        return None;
    }
    Some(floats(&out[0]))
}

fn close(a: &[f32], b: &[f32]) {
    assert_eq!(a.len(), b.len(), "{a:?} vs {b:?}");
    for (x, y) in a.iter().zip(b) {
        assert!((x - y).abs() < 1e-4, "{a:?} vs {b:?}");
    }
}

const VS: &str = r#"
attribute vec4 position;
attribute vec2 texCoord;
uniform mat4 modelViewProjection;
varying vec2 vTex;
varying lowp vec4 vColor;
void main() {
    vTex = texCoord;
    vColor = vec4(texCoord, 0.5, 1.0);
    gl_Position = modelViewProjection * position;
}
"#;

const FS: &str = r#"
precision mediump float;
varying vec2 vTex;
varying lowp vec4 vColor;
uniform sampler2D tex;
uniform float mixAmount;
void main() {
    vec4 t = texture2D(tex, vTex);
    gl_FragColor = mix(vColor, t, mixAmount);
}
"#;

#[test]
fn textured_quad() {
    let p = link(VS, FS, false);
    assert_eq!(p.attributes.len(), 2);
    let mut u = Vec::new();
    // Scale x by 2, translate y by 1.
    #[rustfmt::skip]
    set(&p, &mut u, "modelViewProjection", &[
        2.0, 0.0, 0.0, 0.0,
        0.0, 1.0, 0.0, 0.0,
        0.0, 0.0, 1.0, 0.0,
        0.0, 1.0, 0.0, 1.0,
    ]);
    set(&p, &mut u, "mixAmount", &[0.25]);
    let pos = p
        .attributes
        .iter()
        .find(|a| a.name == "position")
        .unwrap()
        .location;
    let tc = p
        .attributes
        .iter()
        .find(|a| a.name == "texCoord")
        .unwrap()
        .location;
    let out = run_vertex(
        &p,
        &u,
        &[(pos, vec![0.5, 0.5, 0.0, 1.0]), (tc, vec![0.75, 0.25])],
    );
    close(&out[0], &[1.0, 1.5, 0.0, 1.0]);
    close(&out[1], &[0.75, 0.25]);
    close(&out[2], &[0.75, 0.25, 0.5, 1.0]);
    // (0.75, 0.25) is a white square of the checkerboard.
    let c = run_fragment(
        &p,
        &u,
        &[(0, vec![0.75, 0.25]), (1, vec![0.75, 0.25, 0.5, 1.0])],
        [0.0; 4],
    )
    .unwrap();
    close(&c, &[0.8125, 0.4375, 0.625, 1.0]);
}

#[test]
fn flipped_positions() {
    let p = link(VS, FS, true);
    let mut u = Vec::new();
    #[rustfmt::skip]
    set(&p, &mut u, "modelViewProjection", &[
        1.0, 0.0, 0.0, 0.0,
        0.0, 1.0, 0.0, 0.0,
        0.0, 0.0, 1.0, 0.0,
        0.0, 0.0, 0.0, 1.0,
    ]);
    let out = run_vertex(&p, &u, &[(0, vec![0.25, 0.5, -0.5, 1.0])]);
    close(&out[0], &[0.25, -0.5, 0.25, 1.0]);
}

#[test]
fn control_flow_functions_and_discard() {
    let fs = r#"
precision highp float;
varying vec2 uv;
uniform vec3 colors[3];
uniform int count;
const int N = 3;
struct Light { vec3 dir; float power; };
uniform Light light;

float shade(vec3 n, out float spec) {
    float d = max(dot(n, normalize(light.dir)), 0.0);
    spec = pow(d, 4.0);
    if (d > 0.99) return 1.0;
    return d * light.power;
}

void main() {
    if (uv.x < 0.0) discard;
    vec3 sum = vec3(0.0);
    for (int i = 0; i < N; i++) {
        if (i >= count) break;
        sum += colors[i];
    }
    float s;
    float d = shade(vec3(0.0, 0.0, 1.0), s);
    int k = int(uv.y * 4.0);
    vec3 pick = colors[k];
    gl_FragColor = vec4(sum * d, s) + vec4(pick.r, 0.0, 0.0, 0.0) * 0.0 + vec4(0.0, 0.0, 0.0, uv.y > 0.5 ? 1.0 : 0.0);
}
"#;
    let vs = r#"
attribute vec4 p;
varying vec2 uv;
void main() { uv = p.xy; gl_Position = p; }
"#;
    let p = link(vs, fs, false);
    let mut u = Vec::new();
    set(
        &p,
        &mut u,
        "colors",
        &[0.1, 0.0, 0.0, 0.0, 0.2, 0.0, 0.0, 0.0, 0.3],
    );
    set(&p, &mut u, "count", &[2.0]);
    set(&p, &mut u, "light.dir", &[0.0, 0.0, 2.0]);
    set(&p, &mut u, "light.power", &[0.5]);
    let c = run_fragment(&p, &u, &[(0, vec![0.5, 0.25])], [0.0; 4]).unwrap();
    close(&c, &[0.1, 0.2, 0.0, 1.0]);
    let c = run_fragment(&p, &u, &[(0, vec![0.5, 0.75])], [0.0; 4]).unwrap();
    close(&c, &[0.1, 0.2, 0.0, 2.0]);
    assert!(run_fragment(&p, &u, &[(0, vec![-0.5, 0.25])], [0.0; 4]).is_none());
}

#[test]
fn builtins_and_matrices() {
    let fs = r#"
precision highp float;
varying vec4 v;
uniform mat3 m;
void main() {
    vec3 a = m * v.xyz;
    vec3 b = v.xyz * m;
    vec3 c = cross(vec3(1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0));
    float f = mod(-1.5, 1.0) + fract(2.25) + clamp(3.0, 0.0, 1.0) + step(0.5, 0.7);
    vec2 r = reflect(vec2(1.0, -1.0), vec2(0.0, 1.0));
    mat2 t = mat2(1.0, 2.0, 3.0, 4.0);
    vec2 tv = t * vec2(1.0, 1.0);
    gl_FragColor = vec4(a.x + b.y, c.z + f, r.y + tv.x + tv.y, length(vec2(3.0, 4.0)));
}
"#;
    let vs = r#"
attribute vec4 p;
varying vec4 v;
void main() { v = p; gl_Position = p; }
"#;
    let p = link(vs, fs, false);
    let mut u = Vec::new();
    // Columns (1,2,3), (4,5,6), (7,8,9).
    set(
        &p,
        &mut u,
        "m",
        &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0],
    );
    let c = run_fragment(&p, &u, &[(0, vec![1.0, 1.0, 1.0, 1.0])], [0.0; 4]).unwrap();
    // m * (1,1,1) = (12, 15, 18); (1,1,1) * m = (6, 15, 24).
    // f = 0.5 + 0.25 + 1 + 1; r = (1, 1); t * (1,1) = (4, 6).
    close(&c, &[27.0, 3.75, 11.0, 5.0]);
}

#[test]
fn preprocessor() {
    let fs = r#"
#version 100
#ifdef GL_ES
precision mediump float;
#endif
#define SCALE(x) ((x) * 2.0)
#define USE_RED 1
#if USE_RED && defined(GL_ES)
#define COLOR vec4(SCALE(0.25), 0.0, 0.0, 1.0)
#else
#define COLOR vec4(0.0)
#endif
void main() { gl_FragColor = COLOR; }
"#;
    let vs = "attribute vec4 p; void main() { gl_Position = p; }";
    let p = link(vs, fs, false);
    let c = run_fragment(&p, &[], &[], [0.0; 4]).unwrap();
    close(&c, &[0.5, 0.0, 0.0, 1.0]);
}

#[test]
fn compile_errors() {
    assert!(glsl::compile(Stage::Fragment, "void main() { gl_FragColor = vec4(x); }").is_err());
    assert!(glsl::compile(Stage::Fragment, "void main() { gl_FragColor = ").is_err());
    assert!(glsl::compile(Stage::Vertex, "void notmain() {}").is_err());
}

/// Points drawn as quads: the corner attribute moves each vertex out by
/// half the point size, and `gl_PointCoord` reads the corner's varying.
#[test]
fn point_quads() {
    let vs = "attribute vec4 pos; attribute vec4 color; varying vec4 c;
        void main() { gl_Position = pos; gl_PointSize = 4.0; c = color; }";
    let fs = "precision mediump float;
        varying vec4 c; void main() { gl_FragColor = vec4(gl_PointCoord, c.b, 1.0); }";
    let v = glsl::compile(Stage::Vertex, vs).unwrap();
    let f = glsl::compile(Stage::Fragment, fs).unwrap();
    let bindings = [("pos".to_string(), 0), ("color".to_string(), 1)];
    let p = glsl::link(
        &v,
        &f,
        &LinkOptions {
            attribute_bindings: bindings.into_iter().collect(),
            flip_y: false,
            point_quads: Some(2),
        },
    )
    .unwrap();
    let at = |name: &str| {
        p.attributes
            .iter()
            .find(|a| a.name == name)
            .unwrap()
            .location
    };
    assert_eq!((at("pos"), at("color"), at(glsl::POINT_CORNER)), (0, 1, 2));
    // A 4-pixel point at (0.5, 0.5, 0, 2), in a 100 x 50 viewport: a
    // pixel is 2/100 by 2/50 of clip space over w, so the top-right
    // corner moves out by 2 pixels: 0.04 and 0.08, times w = 2.
    let out = run_vertex(
        &p,
        &[],
        &[
            (0, vec![0.5, 0.5, 0.0, 2.0]),
            (1, vec![0.0, 0.0, 1.0, 1.0]),
            (2, vec![1.0, 1.0, 0.01, 0.02]),
        ],
    );
    close(&out[0], &[0.58, 0.66, 0.0, 2.0]);
    let coord = p
        .varyings
        .iter()
        .position(|v| v.name == "_cerise_pointcoord")
        .unwrap();
    close(&out[1 + coord], &[1.0, 1.0]);
    // Both stages translate for a GPU.
    for name in [&p.vertex, &p.fragment] {
        let e = entry(&p, name);
        assert!(!format!("{:?}", e.args).contains("PointCoord"), "{name}");
    }
}
