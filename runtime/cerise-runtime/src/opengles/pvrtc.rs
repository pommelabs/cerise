//! PVRTC (version 1) texture decoding, for
//! `GL_IMG_texture_compression_pvrtc`.
//!
//! Written from the format's public description (Simon Fenney, "Texture
//! Compression using Low-Frequency Signal Modulation", Graphics Hardware
//! 2003, and Imagination's published PVRTC format notes): each 64-bit block
//! holds two low-resolution colours, A and B, and a modulation value for
//! each of its pixels. A and B are upscaled bilinearly across blocks and
//! each pixel is a blend of the two. Colours are decoded in floating
//! point, so results can differ from hardware's by a step of rounding.

use super::enums::*;
use crate::metal::texture::Texture;

pub(crate) const FORMATS: [u32; 4] = [
    GL_COMPRESSED_RGB_PVRTC_4BPPV1_IMG,
    GL_COMPRESSED_RGB_PVRTC_2BPPV1_IMG,
    GL_COMPRESSED_RGBA_PVRTC_4BPPV1_IMG,
    GL_COMPRESSED_RGBA_PVRTC_2BPPV1_IMG,
];

/// The block for block coordinates `x`, `y`: blocks are stored in Morton
/// order, y's bits first, with the longer side's extra bits on top.
fn twiddle(x: usize, y: usize, bw: usize, bh: usize) -> usize {
    let min = bw.min(bh);
    let mut out = 0;
    let mut bit = 1;
    let mut shift = 0;
    while bit < min {
        if y & bit != 0 {
            out |= 1 << (2 * shift);
        }
        if x & bit != 0 {
            out |= 1 << (2 * shift + 1);
        }
        bit <<= 1;
        shift += 1;
    }
    let rest = if bw < bh { y } else { x } >> shift;
    out | rest << (2 * shift)
}

/// Colours A and B of a block, as RGBA in 0..1.
fn colours(word: u32) -> ([f32; 4], [f32; 4]) {
    let b = (word >> 16) as u16;
    let a = word as u16;
    let colour_b = if b & 0x8000 != 0 {
        [
            ((b >> 10) & 31) as f32 / 31.0,
            ((b >> 5) & 31) as f32 / 31.0,
            (b & 31) as f32 / 31.0,
            1.0,
        ]
    } else {
        [
            ((b >> 8) & 15) as f32 / 15.0,
            ((b >> 4) & 15) as f32 / 15.0,
            (b & 15) as f32 / 15.0,
            ((b >> 12) & 7) as f32 / 7.0,
        ]
    };
    let colour_a = if a & 0x8000 != 0 {
        [
            ((a >> 10) & 31) as f32 / 31.0,
            ((a >> 5) & 31) as f32 / 31.0,
            ((a >> 1) & 15) as f32 / 15.0,
            1.0,
        ]
    } else {
        [
            ((a >> 8) & 15) as f32 / 15.0,
            ((a >> 4) & 15) as f32 / 15.0,
            ((a >> 1) & 7) as f32 / 7.0,
            ((a >> 12) & 7) as f32 / 7.0,
        ]
    };
    (colour_a, colour_b)
}

/// Decodes `data` in `format` into `out` (RGBA8, `w` x `h`). `None` when
/// the format isn't PVRTC or the data is too short.
pub(crate) fn decode(format: u32, w: usize, h: usize, data: &[u8], out: &Texture) -> Option<()> {
    let two_bpp = match format {
        GL_COMPRESSED_RGB_PVRTC_4BPPV1_IMG | GL_COMPRESSED_RGBA_PVRTC_4BPPV1_IMG => false,
        GL_COMPRESSED_RGB_PVRTC_2BPPV1_IMG | GL_COMPRESSED_RGBA_PVRTC_2BPPV1_IMG => true,
        _ => return None,
    };
    let opaque = matches!(
        format,
        GL_COMPRESSED_RGB_PVRTC_4BPPV1_IMG | GL_COMPRESSED_RGB_PVRTC_2BPPV1_IMG
    );
    let (block_w, block_h) = if two_bpp { (8, 4) } else { (4, 4) };
    let bw = w.div_ceil(block_w).max(2).next_power_of_two();
    let bh = h.div_ceil(block_h).max(2).next_power_of_two();
    if data.len() < bw * bh * 8 {
        return None;
    }
    let block = |x: isize, y: isize| -> (u32, u32) {
        let x = x.rem_euclid(bw as isize) as usize;
        let y = y.rem_euclid(bh as isize) as usize;
        let i = twiddle(x, y, bw, bh) * 8;
        let modulation = u32::from_le_bytes(data[i..i + 4].try_into().unwrap());
        let colour = u32::from_le_bytes(data[i + 4..i + 8].try_into().unwrap());
        (modulation, colour)
    };
    // The modulation weight (out of 8) of pixel `px`, `py` in its block,
    // and whether it is punched through.
    let weight = |px: usize, py: usize| -> (u32, bool) {
        let (bx, by) = (px / block_w, py / block_h);
        let (m, c) = block(bx as isize, by as isize);
        let (lx, ly) = (px % block_w, py % block_h);
        let mode = c & 1 != 0;
        if !two_bpp {
            let v = (m >> (2 * (ly * 4 + lx))) & 3;
            return if mode {
                match v {
                    0 => (0, false),
                    1 => (4, false),
                    2 => (4, true),
                    _ => (8, false),
                }
            } else {
                ([0, 3, 5, 8][v as usize], false)
            };
        }
        if !mode {
            return (if (m >> (ly * 8 + lx)) & 1 != 0 { 8 } else { 0 }, false);
        }
        // 2 bits for every other pixel in a checkerboard; the rest take
        // their stored neighbours' average.
        let stored = |lx: usize, ly: usize| -> u32 {
            let idx = (ly * 8 + lx) / 2;
            [0, 3, 5, 8][((m >> (2 * idx)) & 3) as usize]
        };
        if (lx + ly) % 2 == 0 {
            (stored(lx, ly), false)
        } else {
            let left = if lx > 0 {
                stored(lx - 1, ly)
            } else {
                stored(lx + 1, ly)
            };
            let right = if lx + 1 < 8 {
                stored(lx + 1, ly)
            } else {
                stored(lx - 1, ly)
            };
            ((left + right) / 2, false)
        }
    };
    let (cx, cy) = (block_w as f32 / 2.0, block_h as f32 / 2.0);
    for py in 0..h.min(out.height as usize) {
        for px in 0..w.min(out.width as usize) {
            // The four blocks whose centres surround the pixel.
            let fx = (px as f32 + 0.5 - cx) / block_w as f32;
            let fy = (py as f32 + 0.5 - cy) / block_h as f32;
            let (x0, y0) = (fx.floor(), fy.floor());
            let (tx, ty) = (fx - x0, fy - y0);
            let (x0, y0) = (x0 as isize, y0 as isize);
            let mut a = [0.0f32; 4];
            let mut b = [0.0f32; 4];
            for (dx, dy, wgt) in [
                (0, 0, (1.0 - tx) * (1.0 - ty)),
                (1, 0, tx * (1.0 - ty)),
                (0, 1, (1.0 - tx) * ty),
                (1, 1, tx * ty),
            ] {
                let (ca, cb) = colours(block(x0 + dx, y0 + dy).1);
                for i in 0..4 {
                    a[i] += ca[i] * wgt;
                    b[i] += cb[i] * wgt;
                }
            }
            let (wgt, punch) = weight(px, py);
            let t = wgt as f32 / 8.0;
            let mut c: [f32; 4] = std::array::from_fn(|i| a[i] * (1.0 - t) + b[i] * t);
            if punch {
                c[3] = 0.0;
            }
            if opaque {
                c[3] = 1.0;
            }
            out.write(px, py, c);
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twiddles_square_and_wide() {
        assert_eq!(twiddle(0, 0, 4, 4), 0);
        assert_eq!(twiddle(0, 1, 4, 4), 1);
        assert_eq!(twiddle(1, 0, 4, 4), 2);
        assert_eq!(twiddle(1, 1, 4, 4), 3);
        assert_eq!(twiddle(2, 0, 4, 4), 8);
        // 4 x 2 blocks: one interleaved bit, then x's high bit.
        assert_eq!(twiddle(2, 0, 4, 2), 4);
        assert_eq!(twiddle(3, 1, 4, 2), 7);
    }

    #[test]
    fn decodes_a_flat_block() {
        // Every block: A = B = opaque white, modulation 0.
        let colour: u32 = 0xffff_fffe;
        let mut data = Vec::new();
        for _ in 0..4 {
            data.extend_from_slice(&0u32.to_le_bytes());
            data.extend_from_slice(&colour.to_le_bytes());
        }
        let t = Texture::new(8, 8, crate::metal::texture::RGBA8_UNORM);
        decode(GL_COMPRESSED_RGBA_PVRTC_4BPPV1_IMG, 8, 8, &data, &t).unwrap();
        let c = t.read(3, 5);
        assert!(c.iter().all(|&x| (x - 1.0).abs() < 0.01), "{c:?}");
    }
}
