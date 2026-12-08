//! The system font for web views.
//!
//! On iOS, WebKit draws `system-ui` and `-apple-system` text in San
//! Francisco, whose `trak` table tightens or loosens its spacing by size.
//! A web view in pomme draws with WPE WebKit, which finds fonts through
//! fontconfig and shapes with HarfBuzz; HarfBuzz applies a font's `trak`
//! table too. So the system font's text faces are handed to the web view
//! with a `trak` table holding the tracking [`super::tracking`] gives the
//! rest of the system, and web text then sets about as wide as it does in
//! iOS's WebKit.
//!
//! WebKit can't change faces with the size, as the system font changes
//! to its display optical size from [`super::DISPLAY_SIZE`] points up, so
//! from there the text face gets the tracking that makes it as wide as the
//! display face draws.

use super::{advance, font, font_data, tracking, Face, Weight, DISPLAY_SIZE, TRACKING};

/// Letters the display sizes' tracking is fitted over: the text face
/// sets them with it as wide as the display face does.
const SAMPLE: &str =
    "The quick brown fox jumps over the lazy dog. SPHINX OF BLACK QUARTZ, JUDGE MY VOW";

/// The family the web fonts are named, so they can't be mistaken for an
/// Inter the machine has installed.
pub const FAMILY: &str = "Pomme System";

/// The system font's upright and italic text faces, each as a file name
/// and the font with its `trak` table, named [`FAMILY`], for a fontconfig
/// folder a web view reads; and Inter's licence, which goes with them.
pub fn web_fonts() -> Vec<(String, Vec<u8>)> {
    const WEIGHTS: [(Weight, &str); 4] = [
        (Weight::Regular, "Regular"),
        (Weight::Medium, "Medium"),
        (Weight::Semibold, "SemiBold"),
        (Weight::Bold, "Bold"),
    ];
    let mut out = Vec::new();
    for italic in [false, true] {
        for (weight, name) in WEIGHTS {
            let face = if italic {
                Face::italic(weight)
            } else {
                Face::system(weight, 0.0)
            };
            let file = match (italic, weight) {
                (true, Weight::Regular) => "PommeSystem-Italic.ttf".to_owned(),
                (true, _) => format!("PommeSystem-{name}Italic.ttf"),
                (false, _) => format!("PommeSystem-{name}.ttf"),
            };
            let rows = track_rows(face);
            let units = upem(font_data(face));
            let values: Vec<(f64, i16)> = rows
                .iter()
                .map(|&(size, em)| (size, (em * units).round() as i16))
                .collect();
            let named = add_table(font_data(face), *b"name", &renamed(font_data(face)));
            out.push((file, add_table(&named, *b"trak", &trak(&values))));
        }
    }
    out.push((
        "Inter-LICENSE.txt".to_owned(),
        crate::system::file(&format!("{}/Inter-LICENSE.txt", crate::system::FONTS)).to_vec(),
    ));
    out
}

/// Tracking in ems by size for `face`: the measured text sizes, then the
/// display sizes, where an upright face is fitted to the display face's
/// widths (an italic keeps its own, as the system draws italics with the
/// text face at every size). The first and last rows are repeated far
/// out, so that a shaper extrapolating past the ends holds them instead.
fn track_rows(face: Face) -> Vec<(f64, f64)> {
    let mut rows: Vec<(f64, f64)> = Vec::new();
    for &(size, _) in TRACKING.iter() {
        let em = if size < DISPLAY_SIZE || face.italic {
            tracking(face, size) / size
        } else {
            display_equivalent(face, size)
        };
        rows.push((size, em));
    }
    let first = rows[0].1;
    let last = rows[rows.len() - 1].1;
    rows.insert(0, (1.0, first));
    rows.push((1000.0, last));
    rows
}

/// The tracking, in ems, that sets [`SAMPLE`] in the text face `face` at
/// `size` as wide as the display face of its weight draws it.
fn display_equivalent(face: Face, size: f64) -> f64 {
    let display = Face::system(face.weight, size);
    let (mut target, mut own, mut n) = (0.0, 0.0, 0.0);
    for c in SAMPLE.chars() {
        let d = font(display).lookup_glyph_index(c);
        let t = font(face).lookup_glyph_index(c);
        target += advance(display, size, d);
        own += font(face).metrics_indexed(t, size as f32).advance_width as f64;
        n += 1.0;
    }
    (target - own) / n / size
}

fn be16(d: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([d[at], d[at + 1]])
}

fn be32(d: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([d[at], d[at + 1], d[at + 2], d[at + 3]])
}

/// The font's units per em, from its `head` table.
fn upem(font: &[u8]) -> f64 {
    tables(font)
        .into_iter()
        .find(|t| &t.0 == b"head")
        .map_or(2048.0, |(_, off, _)| be16(font, off + 18) as f64)
}

/// Each table's tag, offset and length.
fn tables(font: &[u8]) -> Vec<([u8; 4], usize, usize)> {
    let n = be16(font, 4) as usize;
    (0..n)
        .map(|i| {
            let r = 12 + 16 * i;
            let tag = [font[r], font[r + 1], font[r + 2], font[r + 3]];
            (tag, be32(font, r + 8) as usize, be32(font, r + 12) as usize)
        })
        .collect()
}

/// A `trak` table with one horizontal track, the normal one, holding
/// `values` (size in points, tracking in font units).
/// <https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6trak.html>
fn trak(values: &[(f64, i16)]) -> Vec<u8> {
    let n = values.len();
    let mut t = Vec::new();
    t.extend_from_slice(&0x0001_0000u32.to_be_bytes()); // version 1.0
    t.extend_from_slice(&0u16.to_be_bytes()); // format
    t.extend_from_slice(&12u16.to_be_bytes()); // horizOffset
    t.extend_from_slice(&0u16.to_be_bytes()); // vertOffset: none
    t.extend_from_slice(&0u16.to_be_bytes()); // reserved
                                              // Track data, then its one entry, the size table and the values.
    let sizes_at = 12 + 8 + 8;
    let values_at = sizes_at + 4 * n;
    t.extend_from_slice(&1u16.to_be_bytes()); // nTracks
    t.extend_from_slice(&(n as u16).to_be_bytes()); // nSizes
    t.extend_from_slice(&(sizes_at as u32).to_be_bytes());
    t.extend_from_slice(&0i32.to_be_bytes()); // track 0.0: normal
    t.extend_from_slice(&256u16.to_be_bytes()); // nameIndex
    t.extend_from_slice(&(values_at as u16).to_be_bytes());
    for &(size, _) in values {
        t.extend_from_slice(&((size * 65536.0).round() as i32).to_be_bytes());
    }
    for &(_, v) in values {
        t.extend_from_slice(&v.to_be_bytes());
    }
    t
}

/// The font's `name` table with Inter renamed [`FAMILY`] in its family,
/// full and PostScript names, and its unique ID.
fn renamed(font: &[u8]) -> Vec<u8> {
    let (_, off, len) = tables(font)
        .into_iter()
        .find(|t| &t.0 == b"name")
        .expect("name table");
    let t = &font[off..off + len];
    let count = be16(t, 2) as usize;
    let storage = be16(t, 4) as usize;
    let mut records = Vec::new();
    let mut strings: Vec<u8> = Vec::new();
    for i in 0..count {
        let r = 6 + 12 * i;
        let (platform, id) = (be16(t, r), be16(t, r + 6));
        let (l, o) = (be16(t, r + 8) as usize, be16(t, r + 10) as usize);
        let raw = &t[storage + o..storage + o + l];
        let wide = platform == 0 || platform == 3;
        let text = if wide {
            String::from_utf16_lossy(
                &raw.chunks(2)
                    .map(|c| u16::from_be_bytes([c[0], c[1]]))
                    .collect::<Vec<_>>(),
            )
        } else {
            raw.iter().map(|&b| b as char).collect()
        };
        let text = match id {
            1 | 3 | 4 | 16 | 21 => text.replace("Inter", FAMILY),
            6 => text.replace("Inter", &FAMILY.replace(' ', "")),
            _ => text,
        };
        let bytes: Vec<u8> = if wide {
            text.encode_utf16().flat_map(u16::to_be_bytes).collect()
        } else {
            text.chars().map(|c| c as u8).collect()
        };
        let mut rec = t[r..r + 8].to_vec();
        rec.extend_from_slice(&(bytes.len() as u16).to_be_bytes());
        rec.extend_from_slice(&(strings.len() as u16).to_be_bytes());
        records.push(rec);
        strings.extend_from_slice(&bytes);
    }
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_be_bytes()); // format 0
    out.extend_from_slice(&(count as u16).to_be_bytes());
    out.extend_from_slice(&((6 + 12 * count) as u16).to_be_bytes());
    for r in records {
        out.extend_from_slice(&r);
    }
    out.extend_from_slice(&strings);
    out
}

fn checksum(d: &[u8]) -> u32 {
    d.chunks(4).fold(0u32, |sum, c| {
        let mut w = [0u8; 4];
        w[..c.len()].copy_from_slice(c);
        sum.wrapping_add(u32::from_be_bytes(w))
    })
}

/// `font` with the table `tag` added (or replaced) as `data`, its table
/// directory, checksums and `head` checksum adjustment rebuilt.
fn add_table(font: &[u8], tag: [u8; 4], data: &[u8]) -> Vec<u8> {
    let mut tabs: Vec<([u8; 4], Vec<u8>)> = tables(font)
        .into_iter()
        .filter(|t| t.0 != tag)
        .map(|(t, off, len)| (t, font[off..off + len].to_vec()))
        .collect();
    tabs.push((tag, data.to_vec()));
    tabs.sort_by_key(|a| a.0);
    let n = tabs.len();
    let pow = 1usize << (usize::BITS - 1 - n.leading_zeros());
    let mut out = Vec::new();
    out.extend_from_slice(&font[0..4]);
    out.extend_from_slice(&(n as u16).to_be_bytes());
    out.extend_from_slice(&((pow * 16) as u16).to_be_bytes());
    out.extend_from_slice(&(pow.trailing_zeros() as u16).to_be_bytes());
    out.extend_from_slice(&((n - pow) as u16 * 16).to_be_bytes());
    let mut at = 12 + 16 * n;
    let mut head_at = None;
    for (t, d) in &mut tabs {
        if t == b"head" {
            // checkSumAdjustment is summed as zero.
            d[8..12].copy_from_slice(&[0; 4]);
            head_at = Some(at);
        }
        out.extend_from_slice(t);
        out.extend_from_slice(&checksum(d).to_be_bytes());
        out.extend_from_slice(&(at as u32).to_be_bytes());
        out.extend_from_slice(&(d.len() as u32).to_be_bytes());
        at += d.len().div_ceil(4) * 4;
    }
    for (_, d) in &tabs {
        out.extend_from_slice(d);
        out.resize(out.len().div_ceil(4) * 4, 0);
    }
    if let Some(h) = head_at {
        let adjust = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
        out[h + 8..h + 12].copy_from_slice(&adjust.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The value a `trak` table gives at `size`, read back from the font.
    fn track_at(font: &[u8], size: f64) -> i16 {
        let (_, off, _) = tables(font)
            .into_iter()
            .find(|t| &t.0 == b"trak")
            .expect("trak");
        let t = &font[off..];
        let horiz = be16(t, 6) as usize;
        let n = be16(t, horiz + 2) as usize;
        let sizes = be32(t, horiz + 4) as usize;
        let values = be16(t, horiz + 8 + 6) as usize;
        let i = (0..n)
            .find(|&i| be32(t, sizes + 4 * i) as f64 / 65536.0 == size)
            .expect("size");
        be16(t, values + 2 * i) as i16
    }

    #[test]
    fn web_fonts_carry_the_system_tracking() {
        let fonts = web_fonts();
        assert_eq!(fonts.len(), 9);
        assert!(fonts.iter().any(|(n, _)| n == "Inter-LICENSE.txt"));
        let (name, regular) = &fonts[0];
        assert_eq!(name, "PommeSystem-Regular.ttf");
        // 17 points, regular: -0.0281 em of 2048 units.
        assert_eq!(track_at(regular, 17.0), -58);
        assert_eq!(track_at(regular, 11.0), 6);
        // Held beyond the measured sizes.
        assert_eq!(track_at(regular, 1.0), 6);
        // The font is otherwise whole: it still parses, and every table's
        // checksum and the file's add up.
        let parsed = fontdue::Font::from_bytes(regular.as_slice(), Default::default());
        assert!(parsed.is_ok());
        assert_eq!(checksum(regular), 0xB1B0_AFBA);
        for (tag, off, len) in tables(regular) {
            if &tag != b"head" {
                let i = tables(regular).iter().position(|t| t.0 == tag).unwrap();
                assert_eq!(
                    be32(regular, 12 + 16 * i + 4),
                    checksum(&regular[off..off + len])
                );
            }
        }
        assert!(fonts.iter().any(|(n, _)| n == "PommeSystem-BoldItalic.ttf"));
        // Renamed, so an installed Inter can't stand in for it.
        let face = ttf_parser::Face::parse(regular, 0).expect("parses");
        let family = face
            .names()
            .into_iter()
            .find(|n| n.name_id == ttf_parser::name_id::FAMILY && n.is_unicode())
            .and_then(|n| n.to_string());
        assert_eq!(family.as_deref(), Some(FAMILY));
    }

    #[test]
    fn large_web_text_is_as_wide_as_the_display_face() {
        // The text face is wider than the display face, so it tightens.
        let em = display_equivalent(Face::system(Weight::Regular, 0.0), 34.0);
        assert!(em < 0.0, "{em}");
    }
}
