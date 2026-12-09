//! Runs the kernels in `fixtures/compute` and compares what they leave in
//! their buffers and textures with what an Apple GPU left there
//! (`fixtures/compute/reference`, recorded by `make.sh` on a Mac): on the
//! CPU with the interpreter, and on a GPU (a software one is fine) with
//! the translation. Without a GPU adapter the GPU half says so and passes.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use cerise_air::interp::{Grid, Level, Machine, Textures};
use cerise_air::Library;

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/compute")
}

fn read(name: &str) -> Vec<u8> {
    std::fs::read(dir().join("reference").join(name)).unwrap()
}

#[derive(Clone, Debug)]
struct BufferCase {
    slot: u32,
    input: Vec<u8>,
    output: Vec<u8>,
    compare: String,
    /// Set with setBytes: read-only, not compared.
    constant: bool,
}

#[derive(Clone, Debug)]
struct TextureCase {
    slot: u32,
    format: String,
    width: u32,
    height: u32,
    input: Option<Vec<u8>>,
    output: Vec<u8>,
    compare: String,
}

#[derive(Clone, Debug)]
struct Case {
    name: String,
    kernel: String,
    grid: Grid,
    buffers: Vec<BufferCase>,
    textures: Vec<TextureCase>,
    sampler: bool,
    threadgroup: HashMap<u32, usize>,
}

fn cases() -> Vec<Case> {
    let text = String::from_utf8(read("cases.txt")).unwrap();
    let mut out = Vec::new();
    let mut case: Option<Case> = None;
    for line in text.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        let n = |i: usize| w[i].parse::<u32>().unwrap();
        match w.first().copied() {
            Some("case") => {
                let size = [n(4), n(5), n(6)];
                let group = [n(7), n(8), n(9)];
                let threads = if w[3] == "groups" {
                    std::array::from_fn(|k| size[k] * group[k])
                } else {
                    size
                };
                case = Some(Case {
                    name: w[1].into(),
                    kernel: w[2].into(),
                    grid: Grid { threads, group },
                    buffers: Vec::new(),
                    textures: Vec::new(),
                    sampler: false,
                    threadgroup: HashMap::new(),
                });
            }
            Some("buffer") => case.as_mut().unwrap().buffers.push(BufferCase {
                slot: n(1),
                input: read(w[2]),
                output: read(w[3]),
                compare: w[4].into(),
                constant: false,
            }),
            Some("bytes") => {
                let input = read(w[2]);
                case.as_mut().unwrap().buffers.push(BufferCase {
                    slot: n(1),
                    output: input.clone(),
                    input,
                    compare: "any".into(),
                    constant: true,
                })
            }
            Some("texture") => case.as_mut().unwrap().textures.push(TextureCase {
                slot: n(1),
                format: w[2].into(),
                width: n(3),
                height: n(4),
                input: (w[5] != "-").then(|| read(w[5])),
                output: read(w[6]),
                compare: w[7].into(),
            }),
            Some("sampler") => case.as_mut().unwrap().sampler = true,
            Some("threadgroup") => {
                case.as_mut()
                    .unwrap()
                    .threadgroup
                    .insert(n(1), n(2) as usize);
            }
            Some("end") => out.push(case.take().unwrap()),
            _ => {}
        }
    }
    out
}

fn bpp(format: &str) -> usize {
    match format {
        "rgba8unorm" | "rgba8uint" | "r32float" => 4,
        other => panic!("format {other}"),
    }
}

/// Textures in memory, for the interpreter.
struct CpuTextures {
    textures: RefCell<HashMap<u32, (TextureCase, Vec<u8>)>>,
}

impl CpuTextures {
    fn texel(&self, t: &TextureCase, data: &[u8], x: u32, y: u32) -> [u32; 4] {
        let at = (y * t.width + x) as usize * bpp(&t.format);
        let b = &data[at..at + 4];
        match t.format.as_str() {
            "rgba8unorm" => std::array::from_fn(|k| (b[k] as f32 / 255.0).to_bits()),
            "rgba8uint" => std::array::from_fn(|k| b[k] as u32),
            "r32float" => [
                u32::from_le_bytes(b.try_into().unwrap()),
                0,
                0,
                1f32.to_bits(),
            ],
            _ => unreachable!(),
        }
    }
}

impl Textures for CpuTextures {
    fn sample(&self, texture: u32, _sampler: u32, coord: [f32; 2], _level: Level) -> [f32; 4] {
        // Bilinear, clamped to the edge: what the cases' sampler is.
        let map = self.textures.borrow();
        let Some((t, data)) = map.get(&texture) else {
            return [0.0; 4];
        };
        let fx = coord[0] * t.width as f32 - 0.5;
        let fy = coord[1] * t.height as f32 - 0.5;
        let (x0, y0) = (fx.floor(), fy.floor());
        let (ax, ay) = (fx - x0, fy - y0);
        let at = |x: f32, y: f32| {
            let x = (x as i64).clamp(0, t.width as i64 - 1) as u32;
            let y = (y as i64).clamp(0, t.height as i64 - 1) as u32;
            self.texel(t, data, x, y).map(f32::from_bits)
        };
        let (a, b, c, d) = (
            at(x0, y0),
            at(x0 + 1.0, y0),
            at(x0, y0 + 1.0),
            at(x0 + 1.0, y0 + 1.0),
        );
        std::array::from_fn(|k| {
            let top = a[k] + (b[k] - a[k]) * ax;
            let bottom = c[k] + (d[k] - c[k]) * ax;
            top + (bottom - top) * ay
        })
    }

    fn read(&self, texture: u32, coord: [u32; 2], _lod: u32) -> [u32; 4] {
        let map = self.textures.borrow();
        match map.get(&texture) {
            Some((t, data)) if coord[0] < t.width && coord[1] < t.height => {
                self.texel(t, data, coord[0], coord[1])
            }
            _ => [0; 4],
        }
    }

    fn write(&self, texture: u32, coord: [u32; 2], _lod: u32, texel: [u32; 4]) {
        let mut map = self.textures.borrow_mut();
        let Some((t, data)) = map.get_mut(&texture) else {
            return;
        };
        if coord[0] >= t.width || coord[1] >= t.height {
            return;
        }
        let at = (coord[1] * t.width + coord[0]) as usize * bpp(&t.format);
        let b = &mut data[at..at + 4];
        match t.format.as_str() {
            "rgba8unorm" => {
                for k in 0..4 {
                    let f = f32::from_bits(texel[k]).clamp(0.0, 1.0);
                    b[k] = (f * 255.0).round() as u8;
                }
            }
            "rgba8uint" => {
                for k in 0..4 {
                    b[k] = texel[k].min(255) as u8;
                }
            }
            "r32float" => b.copy_from_slice(&texel[0].to_le_bytes()),
            _ => unreachable!(),
        }
    }

    fn size(&self, texture: u32, _lod: u32) -> [u32; 2] {
        let map = self.textures.borrow();
        map.get(&texture)
            .map_or([0; 2], |(t, _)| [t.width, t.height])
    }
}

fn f16(bits: u16) -> f32 {
    let sign = if bits >> 15 == 1 { -1.0 } else { 1.0 };
    let e = ((bits >> 10) & 31) as i32;
    let f = (bits & 1023) as f32;
    sign * if e == 0 {
        f * 2f32.powi(-24)
    } else {
        (1.0 + f / 1024.0) * 2f32.powi(e - 15)
    }
}

fn words(b: &[u8]) -> Vec<u32> {
    b.chunks(4)
        .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
        .collect()
}

/// Compares `got` with the reference `want`; returns what differs.
fn compare(mode: &str, got: &[u8], want: &[u8], simd_width: u32) -> Option<String> {
    if got.len() < want.len() {
        return Some(format!("{} bytes, expected {}", got.len(), want.len()));
    }
    let got = &got[..want.len()];
    let first = |bad: Vec<String>| {
        (!bad.is_empty()).then(|| {
            format!(
                "{} differ, first: {}",
                bad.len(),
                bad[..bad.len().min(4)].join("; ")
            )
        })
    };
    let (mode, arg) = mode.split_once(':').unwrap_or((mode, ""));
    match mode {
        "any" => None,
        "exact" => first(
            words(got)
                .iter()
                .zip(words(want))
                .enumerate()
                .filter(|(_, (g, w))| *g != w)
                .map(|(i, (g, w))| format!("word {i}: {g:#x} vs {w:#x}"))
                .collect(),
        ),
        "except" => {
            let skip: Vec<usize> = arg.split(',').map(|s| s.parse().unwrap()).collect();
            first(
                words(got)
                    .iter()
                    .zip(words(want))
                    .enumerate()
                    .filter(|(i, (g, w))| !skip.contains(i) && *g != w)
                    .map(|(i, (g, w))| format!("word {i}: {g:#x} vs {w:#x}"))
                    .collect(),
            )
        }
        "sorted32" => {
            let (mut g, mut w) = (words(got), words(want));
            g.sort();
            w.sort();
            (g != w).then(|| "different values".to_string())
        }
        "f32" | "f16" => {
            let tol: f32 = arg.parse().unwrap();
            let vals = |b: &[u8]| -> Vec<f32> {
                if mode == "f32" {
                    words(b).into_iter().map(f32::from_bits).collect()
                } else {
                    b.chunks(2)
                        .map(|c| f16(u16::from_le_bytes([c[0], c[1]])))
                        .collect()
                }
            };
            first(
                vals(got)
                    .iter()
                    .zip(vals(want))
                    .enumerate()
                    .filter(|(_, (g, w))| (*g - w).abs() > tol * w.abs().max(1.0))
                    .map(|(i, (g, w))| format!("{i}: {g} vs {w}"))
                    .collect(),
            )
        }
        "u8" => {
            let tol: i32 = arg.parse().unwrap();
            first(
                got.iter()
                    .zip(want)
                    .enumerate()
                    .filter(|(_, (g, w))| (**g as i32 - **w as i32).abs() > tol)
                    .map(|(i, (g, w))| format!("byte {i}: {g} vs {w}"))
                    .collect(),
            )
        }
        // SIMD-group results depend on the SIMD width; the reference's is
        // 32.
        "simd" => {
            if simd_width != 32 {
                return None;
            }
            let g: Vec<f32> = words(got).into_iter().map(f32::from_bits).collect();
            let w: Vec<f32> = words(want).into_iter().map(f32::from_bits).collect();
            first(
                g.iter()
                    .zip(&w)
                    .enumerate()
                    .filter(|(_, (g, w))| (**g - **w).abs() > 1e-4 * w.abs().max(1.0))
                    .map(|(i, (g, w))| format!("{i}: {g} vs {w}"))
                    .collect(),
            )
        }
        other => panic!("compare mode {other}"),
    }
}

fn library() -> Library {
    Library::parse(&std::fs::read(dir().join("compute.metallib")).unwrap()).unwrap()
}

#[test]
fn interpreter_matches_apple_gpu() {
    let lib = library();
    let constants = HashMap::new();
    let mut failures = Vec::new();
    for case in cases() {
        let Some((m, entry)) = lib.entry(&case.kernel) else {
            failures.push(format!(
                "{}: no kernel {} in {:?}",
                case.name,
                case.kernel,
                lib.functions()
            ));
            continue;
        };
        let textures = CpuTextures {
            textures: RefCell::new(
                case.textures
                    .iter()
                    .map(|t| {
                        let data = t.input.clone().unwrap_or_else(|| {
                            vec![0; (t.width * t.height) as usize * bpp(&t.format)]
                        });
                        (t.slot, (t.clone(), data))
                    })
                    .collect(),
            ),
        };
        let mut machine = Machine::new(m, &constants, &textures);
        machine
            .bind(&entry, |slot| {
                case.buffers
                    .iter()
                    .find(|b| b.slot == slot)
                    .map(|b| b.input.clone())
                    .unwrap_or_default()
            })
            .unwrap();
        if let Err(e) = machine.dispatch(
            &entry,
            &case.grid,
            &|n| case.threadgroup.get(&n).copied().unwrap_or(0),
            32,
        ) {
            failures.push(format!("{}: {}", case.name, e.0));
            continue;
        }
        for b in case.buffers.iter().filter(|b| !b.constant) {
            let got = machine.buffer(&entry, b.slot).unwrap_or(&[]);
            if let Some(d) = compare(&b.compare, got, &b.output, 32) {
                failures.push(format!("{} buffer {}: {d}", case.name, b.slot));
            }
        }
        for t in &case.textures {
            let map = textures.textures.borrow();
            let got = &map[&t.slot].1;
            if let Some(d) = compare(&t.compare, got, &t.output, 32) {
                failures.push(format!("{} texture {}: {d}", case.name, t.slot));
            }
        }
        println!("{}: ran", case.name);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
