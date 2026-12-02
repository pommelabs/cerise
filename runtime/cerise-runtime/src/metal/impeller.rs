//! Flutter's Impeller shaders, written from Flutter's open-source GLSL
//! (`impeller/entity/shaders` and `impeller/compiler/shader_lib`).
//!
//! Uniform blocks are laid out as the Metal compiler lays out the GLSL
//! structs on iOS, where `f16vec4` is a `half4`: a `vec4` is 16 bytes, a
//! `vec3` takes 16, a `half4` 8. Each stage's first uniform block is at
//! buffer 0 and its first texture at index 0. Vertex attributes come in by
//! location, in declaration order.

use super::shaders::{mul, Fragment, FragmentIn, Vertex, VertexIn, VertexOut};

pub(crate) fn vertex(name: &str) -> Option<Vertex> {
    Some(match name {
        "imp_solid_fill_vertex_main" => solid_fill_vertex,
        "imp_glyph_atlas_vertex_main" => glyph_atlas_vertex,
        "imp_rrect_like_blur_vertex_main" => rrect_like_blur_vertex,
        _ => return None,
    })
}

pub(crate) fn fragment(name: &str) -> Option<Fragment> {
    Some(match name {
        "imp_solid_fill_fragment_main" => solid_fill_fragment,
        "imp_glyph_atlas_fragment_main" => glyph_atlas_fragment,
        "imp_rrect_blur_fragment_main" => rrect_blur_fragment,
        _ => return None,
    })
}

/// `gl_Position = frame_info.mvp * vec4(position, 0, 1)` with the mvp at
/// the start of buffer 0, for the position attribute at `location`.
fn transformed(input: &VertexIn, location: usize) -> ([f32; 4], [f32; 4]) {
    let p = input.attr(location);
    let mvp = input.mat4(0, 0);
    (mul(&mvp, [p[0], p[1], 0.0, 1.0]), p)
}

// ---- solid_fill -------------------------------------------------------------------

fn solid_fill_vertex(input: &VertexIn, out: &mut VertexOut) {
    out.position = transformed(input, 0).0;
}

/// `frag_color = frag_info.color`.
fn solid_fill_fragment(input: &FragmentIn) -> Option<[f32; 4]> {
    Some(input.floats::<4>(0, 0))
}

// ---- glyph_atlas ------------------------------------------------------------------

/// Inputs `uv` (location 0) and `position` (1); passes `uv` on.
fn glyph_atlas_vertex(input: &VertexIn, out: &mut VertexOut) {
    let uv = input.attr(0);
    out.position = transformed(input, 1).0;
    out.v[0] = uv[0];
    out.v[1] = uv[1];
    out.count = 2;
}

/// FragInfo: `float is_color_glyph` at 0, `float use_text_color` at 4,
/// `f16vec4 text_color` at 8, `float text_contrast` at 16. Specialisation
/// constant 0 is `use_alpha_color_channel`.
fn glyph_atlas_fragment(input: &FragmentIn) -> Option<[f32; 4]> {
    let value = input.sample(0, [input.v[0], input.v[1]]);
    let [is_color_glyph, use_text_color] = input.floats::<2>(0, 0);
    let text_color = input.halves::<4>(0, 8);
    let [text_contrast] = input.floats::<1>(0, 16);
    if is_color_glyph == 1.0 {
        return Some(if use_text_color == 1.0 {
            std::array::from_fn(|i| value[3] * text_color[i])
        } else {
            std::array::from_fn(|i| value[i] * text_color[3])
        });
    }
    let mut coverage = if input.constant(0, 1.0) == 1.0 {
        value[3]
    } else {
        value[0]
    };
    if text_contrast != 1.0 {
        coverage = 1.0 - (1.0 - coverage).powf(text_contrast);
    }
    Some(std::array::from_fn(|i| coverage * text_color[i]))
}

// ---- rrect_like_blur / rrect_blur ---------------------------------------------------

/// Passes the local position on for the fragment stage.
fn rrect_like_blur_vertex(input: &VertexIn, out: &mut VertexOut) {
    let (pos, p) = transformed(input, 0);
    out.position = pos;
    out.v[0] = p[0];
    out.v[1] = p[1];
    out.count = 2;
}

const TWO_OVER_SQRT_PI: f32 = 2.0 / 1.772_453_8;

fn erf7(x: f32) -> f32 {
    let x = x * TWO_OVER_SQRT_PI;
    let xx = x * x;
    let x = x + (0.24295 + (0.03395 + 0.0104 * xx) * xx) * (x * xx);
    x / (1.0 + x * x).sqrt()
}

fn power_distance(p: [f32; 2], exponent: f32, exponent_inv: f32) -> f32 {
    (p[0].powf(exponent) + p[1].powf(exponent)).powf(exponent_inv)
}

/// FragInfo: `vec4 color` at 0, `vec4 center_adjust` at 16,
/// `vec3 r1_exponent_exponentInv` at 32, `vec3 sInv_minEdge_scale` at 48.
fn rrect_blur_fragment(input: &FragmentIn) -> Option<[f32; 4]> {
    let color = input.floats::<4>(0, 0);
    let [cx, cy, ax, ay] = input.floats::<4>(0, 16);
    let [r1, exponent, exponent_inv] = input.floats::<3>(0, 32);
    let [s_inv, min_edge, scale] = input.floats::<3>(0, 48);
    let centered = [(input.v[0] - cx).abs(), (input.v[1] - cy).abs()];
    let adjusted = [centered[0] - ax, centered[1] - ay];
    let d_pos = power_distance(
        [adjusted[0].max(0.0), adjusted[1].max(0.0)],
        exponent,
        exponent_inv,
    );
    let d_neg = adjusted[0].max(adjusted[1]).min(0.0);
    let d = d_pos + d_neg - r1;
    let z = scale * (erf7(s_inv * (min_edge + d)) - erf7(s_inv * d));
    Some(color.map(|c| c * z))
}
