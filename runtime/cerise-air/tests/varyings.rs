//! Varyings without numbered locations meet by name.

use std::collections::HashMap;

use cerise_air::air::{Arg, Output};
use cerise_air::interp::{Level, Machine, Textures, Val};
use cerise_air::Library;

/// A texture whose texels are their coordinates.
struct Coordinates;

impl Textures for Coordinates {
    fn sample(&self, _t: u32, _s: u32, coord: [f32; 2], _l: Level) -> [f32; 4] {
        [coord[0], coord[1], 0.25, 1.0]
    }
}

fn fixture(name: &str) -> Library {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    Library::parse(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn generated_varyings_link_vertex_outputs_to_fragment_inputs() {
    let lib = fixture("cocoaspice.metallib");
    let (_, vertex) = lib.entry("vertexShader").unwrap();
    let (_, fragment) = lib.entry("samplingShader").unwrap();
    // RasterizerData: clipSpacePosition [[position]], textureCoordinate,
    // hasAlpha.
    let outputs: Vec<u32> = vertex
        .outputs
        .iter()
        .filter_map(|o| match o {
            Output::Varying { location, .. } => Some(*location),
            _ => None,
        })
        .collect();
    let inputs: Vec<u32> = fragment
        .args
        .iter()
        .filter_map(|a| match a {
            Arg::Varying { location, .. } => Some(*location),
            _ => None,
        })
        .collect();
    assert_eq!(outputs.len(), 2);
    assert_eq!(inputs, outputs);
    assert_ne!(outputs[0], outputs[1]);
    assert!(matches!(fragment.args[0], Arg::Position));
}

#[test]
fn a_fragment_shader_samples_at_its_varying_coordinate() {
    let lib = fixture("cocoaspice.metallib");
    let (module, entry) = lib.entry("samplingShader").unwrap();
    let mut inputs = HashMap::new();
    inputs.insert(0, Val::Agg(vec![Val::F(0.5); 4]));
    // textureCoordinate, then hasAlpha.
    inputs.insert(1, Val::Agg(vec![Val::F(0.25), Val::F(0.75)]));
    inputs.insert(2, Val::I(1));
    // isInverted: false.
    let buffers = HashMap::from([(0, vec![0u8; 16])]);
    let constants = HashMap::new();
    let out = Machine::new(module, &constants, &Coordinates)
        .run_entry(&entry, &inputs, &buffers)
        .unwrap();
    let Val::Agg(c) = &out[0] else {
        panic!("not a colour: {out:?}");
    };
    let rgba: Vec<f32> = c.iter().map(Val::f).collect();
    assert_eq!(rgba, [0.25, 0.75, 0.25, 1.0]);
}

#[test]
fn bool_varyings_cross_to_the_gpu_as_flat_integers() {
    let lib = fixture("cocoaspice.metallib");
    for name in ["vertexShader", "samplingShader"] {
        let shader = lib.translate(name, &HashMap::new()).unwrap();
        shader.validate().unwrap();
        let wgsl = shader.wgsl().unwrap();
        assert!(
            wgsl.contains("@location(1) @interpolate(flat, first)"),
            "{name}: {wgsl}"
        );
    }
}
