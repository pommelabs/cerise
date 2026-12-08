//! Fonts and text layout.
//!
//! The system font is a stand-in: Inter (SIL Open Font License, see
//! `fonts/Inter-LICENSE.txt`), because Apple's San Francisco fonts cannot be
//! used. Inter was chosen by measuring open-licence sans serifs against the
//! widths iOS reports for the system font; it was the closest before any
//! adjustment. To get closer:
//!
//! - Like San Francisco, text under 20 points uses the text optical size
//!   and larger text the display one (Inter's `opsz` 14 and 32).
//! - Four weights ship: regular, medium, semibold and bold, instanced
//!   from Inter's variable font, with its pair kerning flattened into a
//!   `kern` table for the Latin range.
//! - Each size and weight gets the tracking that brings Inter's string
//!   widths closest to the system font's, from [`TRACKING`].
//! - Line metrics (ascender, descender, line height, cap and x heights)
//!   use the system font's proportions.
//!
//! What remains are glyph shape differences: string widths are within
//! about 1% on average of a device's, a few percent at worst (digits).

pub mod layout;

use std::sync::OnceLock;

use fontdue::{Font, FontSettings};
use serde::Serialize;

use crate::graphics::{Glyph, Size};

/// A weight that ships as its own font file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Weight {
    Regular,
    Medium,
    Semibold,
    Bold,
}

impl Weight {
    fn index(self) -> usize {
        self as usize
    }

    /// The weight drawn for a `UIFontWeight` value. Lighter weights than
    /// regular and heavier than bold use the nearest that ships.
    pub fn for_value(weight: f64) -> Weight {
        if weight < 0.115 {
            Weight::Regular
        } else if weight < 0.265 {
            Weight::Medium
        } else if weight < 0.35 {
            Weight::Semibold
        } else {
            Weight::Bold
        }
    }
}

/// One font file: a weight of the system font at the text or display
/// optical size, upright or italic, or of the monospaced font.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct Face {
    pub weight: Weight,
    /// The display optical size, used from [`DISPLAY_SIZE`] points up.
    /// Italics have only the text optical size.
    pub display: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub italic: bool,
    /// The monospaced font standing in for Menlo and the system's
    /// monospaced design: DejaVu Sans Mono, which Menlo derives from, in
    /// regular and bold, and upright only.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub mono: bool,
}

/// The size from which the system font uses its display optical size.
pub const DISPLAY_SIZE: f64 = 20.0;

impl Face {
    pub const REGULAR: Face = Face {
        weight: Weight::Regular,
        display: false,
        italic: false,
        mono: false,
    };
    pub const BOLD: Face = Face {
        weight: Weight::Bold,
        display: false,
        italic: false,
        mono: false,
    };

    /// The face the system font draws with at a weight and size.
    pub fn system(weight: Weight, size: f64) -> Face {
        Face {
            weight,
            display: size >= DISPLAY_SIZE,
            italic: false,
            mono: false,
        }
    }

    /// The system font's italic at a weight.
    pub fn italic(weight: Weight) -> Face {
        Face {
            weight,
            display: false,
            italic: true,
            mono: false,
        }
    }

    /// The monospaced font at a weight: bold from semibold up.
    pub fn mono(weight: Weight) -> Face {
        Face {
            weight: if matches!(weight, Weight::Semibold | Weight::Bold) {
                Weight::Bold
            } else {
                Weight::Regular
            },
            display: false,
            italic: false,
            mono: true,
        }
    }

    /// Every face that ships, in [`font_data`]'s order.
    pub fn all() -> impl Iterator<Item = Face> {
        const W: [Weight; 4] = [
            Weight::Regular,
            Weight::Medium,
            Weight::Semibold,
            Weight::Bold,
        ];
        let upright = [false, true].into_iter().flat_map(|display| {
            W.into_iter().map(move |weight| Face {
                weight,
                display,
                italic: false,
                mono: false,
            })
        });
        upright
            .chain(W.into_iter().map(Face::italic))
            .chain([Weight::Regular, Weight::Bold].into_iter().map(Face::mono))
    }

    /// The face used for a `UIFontWeight` value at a size.
    pub fn for_weight(weight: f64, size: f64) -> Face {
        Face::system(Weight::for_value(weight), size)
    }

    pub fn is_bold(self) -> bool {
        matches!(self.weight, Weight::Semibold | Weight::Bold)
    }

    fn index(self) -> usize {
        if self.mono {
            12 + usize::from(self.weight == Weight::Bold)
        } else if self.italic {
            8 + self.weight.index()
        } else {
            self.weight.index() + if self.display { 4 } else { 0 }
        }
    }
}

static FILES: [&[u8]; 14] = [
    include_bytes!("../fonts/Inter-Regular.ttf"),
    include_bytes!("../fonts/Inter-Medium.ttf"),
    include_bytes!("../fonts/Inter-SemiBold.ttf"),
    include_bytes!("../fonts/Inter-Bold.ttf"),
    include_bytes!("../fonts/InterDisplay-Regular.ttf"),
    include_bytes!("../fonts/InterDisplay-Medium.ttf"),
    include_bytes!("../fonts/InterDisplay-SemiBold.ttf"),
    include_bytes!("../fonts/InterDisplay-Bold.ttf"),
    include_bytes!("../fonts/Inter-Italic.ttf"),
    include_bytes!("../fonts/Inter-MediumItalic.ttf"),
    include_bytes!("../fonts/Inter-SemiBoldItalic.ttf"),
    include_bytes!("../fonts/Inter-BoldItalic.ttf"),
    include_bytes!("../fonts/DejaVuSansMono.ttf"),
    include_bytes!("../fonts/DejaVuSansMono-Bold.ttf"),
];

/// The font file for a face, for hosts that rasterise glyphs.
pub fn font_data(face: Face) -> &'static [u8] {
    FILES[face.index()]
}

/// The parsed font for a face.
pub fn font(face: Face) -> &'static Font {
    static FONTS: OnceLock<Vec<Font>> = OnceLock::new();
    let fonts = FONTS.get_or_init(|| {
        FILES
            .iter()
            .map(|data| Font::from_bytes(*data, FontSettings::default()).expect("bundled font"))
            .collect()
    });
    &fonts[face.index()]
}

/// Tracking in ems, by size, for regular, medium, semibold and bold:
/// what brings Inter's widths (with its kerning) closest to the system
/// font's, fitted to widths measured on iOS 27.2.
const TRACKING: [(f64, [f64; 4]); 9] = [
    (11.0, [0.0031, 0.0102, 0.0141, 0.0213]),
    (12.0, [-0.0028, 0.0044, 0.0082, 0.0154]),
    (13.0, [-0.0086, -0.0015, 0.0024, 0.0096]),
    (15.0, [-0.0184, -0.0113, -0.0074, -0.0002]),
    (17.0, [-0.0281, -0.0210, -0.0171, -0.0100]),
    (20.0, [0.0011, 0.0045, 0.0045, 0.0079]),
    (22.0, [-0.0042, -0.0006, -0.0003, 0.0033]),
    (28.0, [-0.0050, -0.0009, -0.0002, 0.0039]),
    (34.0, [-0.0074, -0.0033, -0.0027, 0.0015]),
];

/// The tracking added after each glyph of `face` at `size`, in points.
/// Interpolated between measured sizes within one optical size, and held
/// at the nearest measured size beyond them.
pub fn tracking(face: Face, size: f64) -> f64 {
    if face.mono {
        return 0.0;
    }
    let w = face.weight.index();
    let rows: Vec<(f64, f64)> = TRACKING
        .iter()
        .filter(|(s, _)| (*s >= DISPLAY_SIZE) == face.display)
        .map(|(s, t)| (*s, t[w]))
        .collect();
    let em = match rows.iter().position(|&(s, _)| s >= size) {
        Some(0) => rows[0].1,
        None => rows[rows.len() - 1].1,
        Some(i) => {
            let ((s0, t0), (s1, t1)) = (rows[i - 1], rows[i]);
            t0 + (t1 - t0) * (size - s0) / (s1 - s0)
        }
    };
    em * size
}

/// The horizontal advance of glyph `id` of `face` at `size`, tracking
/// included.
pub fn advance(face: Face, size: f64, id: u16) -> f64 {
    let own = if is_digit(face, id) {
        digit_width(face) * size
    } else {
        font(face).metrics_indexed(id, size as f32).advance_width as f64
    };
    own + tracking(face, size)
}

/// The system font's digits are tabular: every digit has one width, in
/// ems before tracking, for regular, medium, semibold and bold at the
/// text and display optical sizes. Fitted to widths measured on iOS 27.2
/// (medium and regular display interpolated); italics use the text
/// widths, within half a percent of iOS.
const DIGIT_WIDTH: [[f64; 4]; 2] = [
    [0.6080, 0.6170, 0.6260, 0.6356],
    [0.5990, 0.6080, 0.6170, 0.6262],
];

fn digit_width(face: Face) -> f64 {
    DIGIT_WIDTH[(face.display && !face.italic) as usize][face.weight.index()]
}

/// Whether glyph `id` is one of `face`'s digits 0 to 9 (not the
/// monospaced font's, which are already as wide as the rest).
fn is_digit(face: Face, id: u16) -> bool {
    if face.mono {
        return false;
    }
    static DIGITS: OnceLock<Vec<[u16; 10]>> = OnceLock::new();
    let digits = DIGITS.get_or_init(|| {
        Face::all()
            .map(|f| {
                std::array::from_fn(|i| font(f).lookup_glyph_index(char::from(b'0' + i as u8)))
            })
            .collect()
    });
    digits[face.index()].contains(&id)
}

/// Vertical metrics of a face at a size, in points.
#[derive(Debug, Clone, Copy)]
pub struct LineMetrics {
    pub ascent: f64,
    pub descent: f64,
    pub line_height: f64,
}

/// The system font's ascender, descender, cap height and, per weight, its
/// x-height for the text and display optical sizes, in ems.
const ASCENDER: f64 = 0.9522;
const DESCENDER: f64 = 0.2412;
const CAP_HEIGHT: f64 = 0.7046;
/// Menlo's ascender, descender, cap height and x-height, in ems.
const MENLO_ASCENDER: f64 = 0.9282;
const MENLO_DESCENDER: f64 = 0.2358;
const MENLO_CAP_HEIGHT: f64 = 0.7290;
const MENLO_X_HEIGHT: f64 = 0.5469;
const X_HEIGHT: [[f64; 4]; 2] = [
    [0.5264, 0.5303, 0.5337, 0.5376],
    [0.5078, 0.5137, 0.5176, 0.5234],
];

/// The system font's line metrics: no leading, so the line height is the
/// ascender plus the descender.
pub fn line_metrics(face: Face, size: f64) -> LineMetrics {
    let (ascent, descent) = if face.mono {
        (MENLO_ASCENDER * size, MENLO_DESCENDER * size)
    } else {
        (ASCENDER * size, DESCENDER * size)
    };
    LineMetrics {
        ascent,
        descent,
        line_height: ascent + descent,
    }
}

pub fn cap_height(face: Face, size: f64) -> f64 {
    if face.mono {
        MENLO_CAP_HEIGHT * size
    } else {
        CAP_HEIGHT * size
    }
}

pub fn x_height(face: Face, size: f64) -> f64 {
    if face.mono {
        MENLO_X_HEIGHT * size
    } else {
        X_HEIGHT[face.display as usize][face.weight.index()] * size
    }
}

/// A line of laid-out text, with glyph x positions from 0 and y = 0 on the baseline.
#[derive(Debug, Clone)]
pub struct Line {
    pub glyphs: Vec<Glyph>,
    pub width: f64,
}

/// Text laid out so far, by face, size, text and (for wrapping) width and
/// line limit. Labels lay their text out every frame they're drawn and
/// whenever they're measured, and the result only depends on these, so it
/// is worked out once, as a text system's layout cache does.
#[derive(PartialEq, Eq, Hash)]
struct LayoutKey {
    face: Face,
    size: u64,
    text: String,
    width: Option<u64>,
    max_lines: usize,
}

static LAID_OUT: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<LayoutKey, Vec<Line>>>,
> = std::sync::LazyLock::new(Default::default);

/// How many layouts [`LAID_OUT`] keeps before starting over.
const KEEP_LAYOUTS: usize = 4096;

fn laid_out(key: LayoutKey, lay_out: impl FnOnce() -> Vec<Line>) -> Vec<Line> {
    if let Some(lines) = LAID_OUT.lock().unwrap().get(&key) {
        return lines.clone();
    }
    let lines = lay_out();
    let mut all = LAID_OUT.lock().unwrap();
    if all.len() >= KEEP_LAYOUTS {
        all.clear();
    }
    all.insert(key, lines.clone());
    lines
}

/// Lays `text` out on one line.
pub fn shape_line(face: Face, size: f64, text: &str) -> Line {
    let key = LayoutKey {
        face,
        size: size.to_bits(),
        text: text.to_owned(),
        width: None,
        max_lines: 1,
    };
    laid_out(key, || vec![shape_line_uncached(face, size, text)])
        .pop()
        .expect("one line")
}

fn shape_line_uncached(face: Face, size: f64, text: &str) -> Line {
    let font = font(face);
    let px = size as f32;
    let mut x = 0.0f64;
    let mut glyphs = Vec::new();
    let mut prev: Option<u16> = None;
    for c in text.chars() {
        let id = font.lookup_glyph_index(c);
        if let Some(p) = prev {
            x += font.horizontal_kern_indexed(p, id, px).unwrap_or(0.0) as f64;
        }
        glyphs.push(Glyph { id, x, y: 0.0 });
        x += advance(face, size, id);
        prev = Some(id);
    }
    Line { glyphs, width: x }
}

/// Breaks `text` into lines no wider than `max_width` (at spaces where
/// possible), up to `max_lines` lines (0 means no limit).
pub fn wrap(face: Face, size: f64, text: &str, max_width: f64, max_lines: usize) -> Vec<Line> {
    let key = LayoutKey {
        face,
        size: size.to_bits(),
        text: text.to_owned(),
        width: Some(max_width.to_bits()),
        max_lines,
    };
    laid_out(key, || {
        wrap_uncached(face, size, text, max_width, max_lines)
    })
}

fn wrap_uncached(face: Face, size: f64, text: &str, max_width: f64, max_lines: usize) -> Vec<Line> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let start = lines.len();
        let mut current = String::new();
        for word in paragraph.split(' ') {
            let candidate = if current.is_empty() {
                word.to_owned()
            } else {
                format!("{current} {word}")
            };
            if !current.is_empty() && shape_line_uncached(face, size, &candidate).width > max_width
            {
                lines.push(std::mem::take(&mut current));
                current = word.to_owned();
            } else {
                current = candidate;
            }
        }
        lines.push(current);
        push_out_orphan(face, size, &mut lines[start..], max_width);
    }
    if max_lines > 0 && lines.len() > max_lines {
        lines.truncate(max_lines);
    }
    lines
        .iter()
        .map(|l| shape_line_uncached(face, size, l))
        .collect()
}

/// Moves the word before a paragraph's last line down when that line
/// holds a single word, like UIKit's standard line break strategy, which
/// "pushes out individual lines to avoid an orphan word on the last line
/// of the paragraph" (NSParagraphStyle.LineBreakStrategy.pushOut).
fn push_out_orphan(face: Face, size: f64, lines: &mut [String], max_width: f64) {
    let n = lines.len();
    if n < 2 || lines[n - 1].contains(' ') || lines[n - 1].is_empty() {
        return;
    }
    let Some((head, word)) = lines[n - 2].rsplit_once(' ') else {
        return;
    };
    if head.is_empty() {
        return;
    }
    let last = format!("{word} {}", lines[n - 1]);
    if shape_line(face, size, &last).width <= max_width {
        let head = head.to_owned();
        lines[n - 2] = head;
        lines[n - 1] = last;
    }
}

/// Size of `text` laid out within `max_width`, rounded up to whole points.
pub fn measure(face: Face, size: f64, text: &str, max_width: f64, max_lines: usize) -> Size {
    let s = measure_exact(face, size, text, max_width, max_lines);
    Size {
        width: s.width.ceil(),
        height: s.height.ceil(),
    }
}

/// Size of `text` laid out within `max_width`, unrounded.
pub fn measure_exact(face: Face, size: f64, text: &str, max_width: f64, max_lines: usize) -> Size {
    let lines = if max_lines == 1 {
        vec![shape_line(face, size, text)]
    } else {
        wrap(face, size, text, max_width, max_lines)
    };
    let metrics = line_metrics(face, size);
    Size {
        width: lines.iter().map(|l| l.width).fold(0.0, f64::max),
        height: metrics.line_height * lines.len() as f64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bold_text_is_wider_than_regular() {
        let regular = shape_line(Face::REGULAR, 28.0, "Hello, world");
        let bold = shape_line(Face::BOLD, 28.0, "Hello, world");
        assert!(bold.width > regular.width);
        assert!(
            regular.width > 100.0 && regular.width < 250.0,
            "{}",
            regular.width
        );
    }

    #[test]
    fn keeps_the_last_word_company() {
        let text = "Sign in to sync tabs, bookmarks, passwords, and more.";
        let face = Face::system(Weight::Regular, 15.0);
        // Wide enough for everything but "more." on the first line.
        let width = shape_line(
            face,
            15.0,
            "Sign in to sync tabs, bookmarks, passwords, and",
        )
        .width
            + 1.0;
        let lines = wrap(face, 15.0, text, width, 0);
        assert_eq!(lines.len(), 2);
        // "and more." moves down together rather than leaving "more." alone.
        let one = shape_line(face, 15.0, "Sign in to sync tabs, bookmarks, passwords,").width;
        assert!(
            (lines[0].width - one).abs() < 0.01,
            "{} vs {one}",
            lines[0].width
        );
        // A last line of two words stays as it is.
        let lines = wrap(
            face,
            15.0,
            "one two three four",
            shape_line(face, 15.0, "one two").width + 1.0,
            0,
        );
        let two = shape_line(face, 15.0, "one two").width;
        assert!((lines[0].width - two).abs() < 0.01);
    }

    #[test]
    fn wraps_at_spaces() {
        let lines = wrap(Face::REGULAR, 17.0, "one two three four", 60.0, 0);
        assert!(lines.len() > 1);
    }

    /// Widths the system font gives on iOS, which the tracking table is
    /// fitted to.
    #[test]
    fn widths_follow_the_system_font() {
        let cases = [
            (
                Weight::Regular,
                17.0,
                "The quick brown fox jumps over the lazy dog",
                338.954,
            ),
            (Weight::Bold, 28.0, "Hello from Swift", 209.077),
            (Weight::Regular, 12.0, "WELCOME TO REACT NATIVE", 167.959),
            (Weight::Semibold, 22.0, "Hello, world", 116.848),
        ];
        for (w, size, text, want) in cases {
            let got = shape_line(Face::system(w, size), size, text).width;
            assert!(
                (got / want - 1.0).abs() < 0.025,
                "{text} at {size}: {got} vs {want}"
            );
        }
        let m = line_metrics(Face::REGULAR, 17.0);
        assert!((m.line_height - 20.287).abs() < 0.01);
    }

    #[test]
    fn digits_are_tabular_like_ios() {
        // Widths of "0123456789" measured on iOS 27.2.
        for (face, size, ios) in [
            (Face::system(Weight::Regular, 17.0), 17.0, 98.580),
            (Face::system(Weight::Regular, 14.0), 14.0, 83.234),
            (Face::system(Weight::Semibold, 12.0), 12.0, 76.104),
            (Face::system(Weight::Bold, 17.0), 17.0, 106.345),
            (Face::system(Weight::Bold, 30.0), 30.0, 188.789),
            (Face::italic(Weight::Regular), 16.0, 94.039),
        ] {
            let got = shape_line(face, size, "0123456789").width;
            assert!(
                (got - ios).abs() / ios < 0.006,
                "{face:?} {size}: {got} vs {ios}"
            );
        }
        // Menlo's stand-in has Menlo's advance: 1233/2048 em.
        let mono = shape_line(Face::mono(Weight::Regular), 14.0, "Hello, world").width;
        assert!((mono - 101.1445).abs() < 0.01, "{mono}");
    }
}
