//! Checks that compute kernels give what an Apple GPU gives, through the
//! runtime's own buffers and textures, on the CPU or on a host's GPU.
//!
//! The cases are cerise-air's (`tests/fixtures/compute`), recorded on a
//! Mac. A host crate calls [`check_compute`] with its [`Gpu`] to test
//! its compute passes the same way.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cerise_air::interp::Grid;

use super::air::{AirLibrary, Program};
use super::command::{Bound, ComputePass, Dispatch, Stage};
use super::texture::{self, Texture};
use super::{BufferMem, ComputePipeline, Sampler};
use crate::host::gpu::Gpu;

/// Where the cases are, in cerise's source.
pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../cerise-air/tests/fixtures/compute")
}

fn read(name: &str) -> Vec<u8> {
    std::fs::read(fixtures().join("reference").join(name)).unwrap_or_default()
}

fn buffer(bytes: &[u8]) -> Bound {
    let ptr = crate::mem::alloc(bytes.len().max(16));
    // SAFETY: the allocation holds `bytes.len()` bytes.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len()) };
    Bound {
        mem: Arc::new(BufferMem {
            ptr,
            len: bytes.len(),
            owned: true,
        }),
        offset: 0,
    }
}

fn contents(b: &Bound) -> Vec<u8> {
    // SAFETY: the buffer holds `len` bytes.
    unsafe { std::slice::from_raw_parts(b.ptr() as *const u8, b.mem.len) }.to_vec()
}

fn pixels(t: &Texture) -> Vec<u8> {
    (0..t.height as usize)
        // SAFETY: y is a row of the texture.
        .flat_map(|y| unsafe { t.row(y) }.to_vec())
        .collect()
}

fn close(got: &[u8], want: &[u8], compare: &str) -> bool {
    let f32s = |b: &[u8]| -> Vec<f32> {
        b.as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c))
            .collect()
    };
    let f16s = |b: &[u8]| -> Vec<f32> {
        b.as_chunks::<2>()
            .0
            .iter()
            .map(|c| texture::half_to_f32(u16::from_le_bytes(*c)))
            .collect()
    };
    let within = |a: Vec<f32>, b: Vec<f32>, tol: f32| {
        a.iter()
            .zip(&b)
            .all(|(a, b)| (a - b).abs() <= tol * b.abs().max(1.0))
    };
    if got.len() != want.len() {
        return false;
    }
    match compare.split_once(':') {
        Some(("u8", tol)) => {
            let tol: i32 = tol.parse().unwrap_or(0);
            got.iter()
                .zip(want)
                .all(|(a, b)| (*a as i32 - *b as i32).abs() <= tol)
        }
        Some(("f32", tol)) => within(f32s(got), f32s(want), tol.parse().unwrap_or(0.0)),
        Some(("f16", tol)) => within(f16s(got), f16s(want), tol.parse().unwrap_or(0.0)),
        _ => got == want,
    }
}

/// Runs every case whose results don't depend on the order threads run
/// in or on the SIMD-group width, on `gpu` (which must take every pass)
/// or, without one, on the CPU. Returns how many results matched, or
/// what didn't.
pub fn check_compute(gpu: Option<&dyn Gpu>) -> Result<usize, Vec<String>> {
    let bytes = std::fs::read(fixtures().join("compute.metallib"))
        .map_err(|e| vec![format!("compute.metallib: {e}")])?;
    let library = Arc::new(AirLibrary::new(bytes));
    let manifest = String::from_utf8(read("cases.txt")).unwrap_or_default();
    let mut checked = 0;
    let mut failures = Vec::new();
    for case in manifest.split("\nend").filter(|c| c.contains("case ")) {
        let lines: Vec<Vec<&str>> = case
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .map(|l| l.split_whitespace().collect())
            .collect();
        let head = &lines[0];
        let (name, kernel) = (head[1], head[2]);
        if matches!(name, "atomics" | "simd_ops") {
            continue;
        }
        let n: Vec<u32> = head[4..10].iter().map(|x| x.parse().unwrap_or(1)).collect();
        let group = [n[3], n[4], n[5]];
        let threads = if head[3] == "groups" {
            [n[0] * group[0], n[1] * group[1], n[2] * group[2]]
        } else {
            [n[0], n[1], n[2]]
        };
        let Some(program) = Program::new(&library, kernel, &[]) else {
            failures.push(format!("{name}: no kernel {kernel}"));
            continue;
        };
        let mut stage = Stage::default();
        let mut threadgroup = Vec::new();
        let mut expect = Vec::new();
        for l in &lines[1..] {
            let index = |i: usize| l[i].parse::<usize>().unwrap_or(0);
            match l[0] {
                "bytes" => stage.buffers[index(1)] = Some(buffer(&read(l[2]))),
                "buffer" => {
                    stage.buffers[index(1)] = Some(buffer(&read(l[2])));
                    expect.push((false, index(1), read(l[3]), l[4].to_string()));
                }
                "threadgroup" => threadgroup.push((index(1) as u32, index(2) as u32)),
                "texture" => {
                    let format = match l[2] {
                        "rgba8unorm" => texture::RGBA8_UNORM,
                        "rgba8uint" => texture::RGBA8_UINT,
                        "r32float" => texture::R32_FLOAT,
                        f => {
                            failures.push(format!("{name}: format {f}"));
                            continue;
                        }
                    };
                    let t = Texture::new(index(3) as u32, index(4) as u32, format);
                    if l[5] != "-" {
                        let row = t.width as usize * t.bpp();
                        for (y, r) in read(l[5]).chunks_exact(row).enumerate() {
                            // SAFETY: y is a row of the texture.
                            unsafe { t.row(y) }.copy_from_slice(r);
                        }
                    }
                    stage.textures[index(1)] = Some(Arc::new(t));
                    expect.push((true, index(1), read(l[6]), l[7].to_string()));
                }
                "sampler" => {
                    stage.samplers[index(1)] = Some(Sampler {
                        min_linear: true,
                        mag_linear: true,
                        address: [0, 0],
                        normalized: true,
                    })
                }
                _ => {}
            }
        }
        let grid = Grid { threads, group };
        match gpu {
            Some(gpu) => {
                let pass = ComputePass {
                    label: name.to_string(),
                    dispatches: vec![Dispatch {
                        pipeline: Arc::new(ComputePipeline {
                            name: kernel.to_string(),
                            program: Some(program),
                        }),
                        stage: Arc::new(stage.clone()),
                        threadgroup,
                        grid,
                    }],
                };
                if !super::gpu::compute_on(gpu, &pass) {
                    failures.push(format!("{name}: the GPU didn't take it"));
                    continue;
                }
            }
            None => program.dispatch(&stage, &grid, &threadgroup),
        }
        for (is_texture, slot, want, compare) in expect {
            let got = if is_texture {
                stage.textures[slot].as_deref().map(pixels)
            } else {
                stage.buffers[slot].as_ref().map(contents)
            };
            if !close(&got.unwrap_or_default(), &want, &compare) {
                let what = if is_texture { "texture" } else { "buffer" };
                failures.push(format!("{name}: {what} {slot}"));
            }
            checked += 1;
        }
    }
    if failures.is_empty() {
        Ok(checked)
    } else {
        Err(failures)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn kernels_match_apple_gpu_on_the_cpu() {
        let checked = super::check_compute(None).unwrap();
        assert!(checked >= 18, "checked {checked}");
    }
}
