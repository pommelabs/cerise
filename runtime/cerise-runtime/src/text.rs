//! Fonts and text layout.
//!
//! The system font is a stand-in: Inter (SIL Open Font License), which
//! the OS provides in `/System/Library/Fonts` (see [`crate::system`]),
//! because Apple's San Francisco fonts cannot be used. Inter was chosen
//! by measuring open-licence sans serifs against the widths iOS reports
//! for the system font; it was the closest before any adjustment. To get closer:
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
//!
//! Characters the bundled faces lack (Chinese, Japanese, Korean) are drawn
//! in the system font Core Text falls back to for them (see
//! `coretext::fallback_for`): a [`Face`] with `fallback` set. Lines break
//! between Chinese, Japanese and Korean characters as well as at spaces.

pub mod layout;
pub mod web;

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
    /// A system font this text falls back to for characters the bundled
    /// faces lack, as an index into Core Text's fonts plus one; 0 for the
    /// bundled face the other fields name.
    #[serde(skip_serializing_if = "is_zero")]
    pub fallback: u16,
}

fn is_zero(v: &u16) -> bool {
    *v == 0
}

/// The size from which the system font uses its display optical size.
pub const DISPLAY_SIZE: f64 = 20.0;

impl Face {
    pub const REGULAR: Face = Face {
        weight: Weight::Regular,
        display: false,
        italic: false,
        mono: false,
        fallback: 0,
    };
    pub const BOLD: Face = Face {
        weight: Weight::Bold,
        display: false,
        italic: false,
        mono: false,
        fallback: 0,
    };

    /// The face the system font draws with at a weight and size.
    pub fn system(weight: Weight, size: f64) -> Face {
        Face {
            weight,
            display: size >= DISPLAY_SIZE,
            italic: false,
            mono: false,
            fallback: 0,
        }
    }

    /// The system font's italic at a weight.
    pub fn italic(weight: Weight) -> Face {
        Face {
            weight,
            display: false,
            italic: true,
            mono: false,
            fallback: 0,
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
            fallback: 0,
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
                fallback: 0,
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

/// The system font files, in [`Face::all`]'s order, from the OS's
/// `/System/Library/Fonts`.
const FILE_NAMES: [&str; 14] = [
    "Inter-Regular.ttf",
    "Inter-Medium.ttf",
    "Inter-SemiBold.ttf",
    "Inter-Bold.ttf",
    "InterDisplay-Regular.ttf",
    "InterDisplay-Medium.ttf",
    "InterDisplay-SemiBold.ttf",
    "InterDisplay-Bold.ttf",
    "Inter-Italic.ttf",
    "Inter-MediumItalic.ttf",
    "Inter-SemiBoldItalic.ttf",
    "Inter-BoldItalic.ttf",
    "DejaVuSansMono.ttf",
    "DejaVuSansMono-Bold.ttf",
];

/// Whether `name` in the OS's fonts folder is one of the system font's
/// own files, which Core Text lists first, rather than a fallback.
pub(crate) fn is_system_font_file(name: &str) -> bool {
    FILE_NAMES.contains(&name)
}

fn files() -> &'static [&'static [u8]; 14] {
    static FILES: OnceLock<[&'static [u8]; 14]> = OnceLock::new();
    FILES.get_or_init(|| {
        FILE_NAMES.map(|name| crate::system::file(&format!("{}/{name}", crate::system::FONTS)))
    })
}

/// The font file for a face, for hosts that rasterise glyphs.
pub fn font_data(face: Face) -> &'static [u8] {
    match face.fallback {
        0 => files()[face.index()],
        n => fallback(n).0,
    }
}

/// A fallback font's file and parsed font, loaded the first time text
/// needs it.
fn fallback(n: u16) -> &'static (&'static [u8], Font) {
    type Loaded = std::collections::HashMap<u16, &'static (&'static [u8], Font)>;
    static LOADED: std::sync::LazyLock<std::sync::Mutex<Loaded>> =
        std::sync::LazyLock::new(Default::default);
    let mut loaded = LOADED.lock().unwrap();
    loaded.entry(n).or_insert_with(|| {
        let data: &'static [u8] =
            Box::leak(crate::coretext::face_data(n as usize - 1).into_boxed_slice());
        let font = Font::from_bytes(data, FontSettings::default()).expect("a system font");
        Box::leak(Box::new((data, font)))
    })
}

/// The face to draw `c` in, in text set in `face`: `face` itself when it
/// has the character (or it takes no ink), else the system font Core Text
/// falls back to for it, at the same weight and size.
pub fn face_for_char(face: Face, c: char) -> Face {
    if face.fallback != 0
        || c.is_whitespace()
        || c.is_control()
        || font(face).lookup_glyph_index(c) != 0
    {
        return face;
    }
    match crate::coretext::fallback_for(face.index(), c) {
        Some(i) => Face {
            fallback: i as u16 + 1,
            ..face
        },
        None => face,
    }
}

/// Glyph `id` of `face` rasterised at `px` pixels per em. A fallback face
/// may be an instance of a variable font, or slanted, which its font file
/// alone doesn't draw, so it is drawn from Core Text's outline.
pub fn rasterize(face: Face, id: u16, px: f32) -> (fontdue::Metrics, Vec<u8>) {
    match face.fallback {
        0 => font(face).rasterize_indexed(id, px),
        n => crate::coretext::rasterize(n as usize - 1, id, px),
    }
}

/// The parsed font for a face.
pub fn font(face: Face) -> &'static Font {
    if face.fallback != 0 {
        return &fallback(face.fallback).1;
    }
    static FONTS: OnceLock<Vec<Font>> = OnceLock::new();
    let fonts = FONTS.get_or_init(|| {
        files()
            .iter()
            .map(|data| Font::from_bytes(*data, FontSettings::default()).expect("system font"))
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
    if face.mono || face.fallback != 0 {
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
        match face.fallback {
            0 => font(face).metrics_indexed(id, size as f32).advance_width as f64,
            n => crate::coretext::advance(n as usize - 1, id, size),
        }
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
    if face.mono || face.fallback != 0 {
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
    /// One glyph per character of the line's text.
    pub glyphs: Vec<Glyph>,
    /// The face each glyph is drawn in: the text's, or a fallback.
    pub faces: Vec<Face>,
    pub width: f64,
    /// The character the line starts at in the text that was wrapped.
    pub start: usize,
}

impl Line {
    /// The line drawn with its start at `x` and its baseline at
    /// `baseline`: a text op for each run of one face.
    pub fn ops(
        &self,
        size: f64,
        color: crate::graphics::Color,
        x: f64,
        baseline: f64,
        clip: Option<crate::graphics::Rect>,
    ) -> Vec<crate::graphics::DrawOp> {
        self.runs()
            .into_iter()
            .map(|(face, glyphs)| crate::graphics::DrawOp::Text {
                face,
                size,
                color,
                glyphs: glyphs
                    .into_iter()
                    .map(|g| Glyph {
                        id: g.id,
                        x: x + g.x,
                        y: baseline,
                    })
                    .collect(),
                clip,
            })
            .collect()
    }

    /// The glyphs in runs of one face each, in order.
    pub fn runs(&self) -> Vec<(Face, Vec<Glyph>)> {
        let mut out: Vec<(Face, Vec<Glyph>)> = Vec::new();
        for (g, &f) in self.glyphs.iter().zip(&self.faces) {
            match out.last_mut() {
                Some((face, run)) if *face == f => run.push(*g),
                _ => out.push((f, vec![*g])),
            }
        }
        out
    }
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
    let px = size as f32;
    let mut x = 0.0f64;
    let mut glyphs = Vec::new();
    let mut faces = Vec::new();
    let mut prev: Option<(u16, Face)> = None;
    for c in text.chars() {
        let f = face_for_char(face, c);
        let font = font(f);
        let id = font.lookup_glyph_index(c);
        if let Some((p, pf)) = prev {
            if pf == f {
                x += font.horizontal_kern_indexed(p, id, px).unwrap_or(0.0) as f64;
            }
        }
        glyphs.push(Glyph { id, x, y: 0.0 });
        faces.push(f);
        x += advance(f, size, id);
        prev = Some((id, f));
    }
    Line {
        glyphs,
        faces,
        width: x,
        start: 0,
    }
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

/// Whether `c` is a Chinese, Japanese or Korean character a line may break
/// before and after (UAX #14's ideographic class, roughly): Han, kana,
/// Hangul, and the CJK and full-width forms.
fn is_ideographic(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x11FF
        | 0x2E80..=0x303F
        | 0x3040..=0x30FF
        | 0x3100..=0x31FF
        | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF
        | 0xA960..=0xA97F
        | 0xAC00..=0xD7FF
        | 0xF900..=0xFAFF
        | 0xFF01..=0xFF60
        | 0x20000..=0x3FFFF)
}

/// Characters a line may not start with: closing brackets and punctuation,
/// and the small kana and prolonged sound mark (Japanese kinsoku).
fn no_break_before(c: char) -> bool {
    "、。，．：；？！）」』】〉》〕｝〙〗〛”’ー・ぁぃぅぇぉっゃゅょゎァィゥェォッャュョヮヵヶ,.:;?!)]}%"
        .contains(c)
}

/// Characters a line may not end with: opening brackets.
fn no_break_after(c: char) -> bool {
    "（「『【〈《〔｛〘〖〚“‘([{".contains(c)
}

/// Whether a line may break between `a` and `b` because one of them is a
/// Chinese, Japanese or Korean character, as TextKit breaks.
pub(crate) fn may_break_between(a: char, b: char) -> bool {
    (is_ideographic(a) || is_ideographic(b)) && !no_break_before(b) && !no_break_after(a)
}

fn is_hangul(c: char) -> bool {
    matches!(c as u32, 0x1100..=0x11FF | 0x3130..=0x318F | 0xA960..=0xA97F | 0xAC00..=0xD7FF)
}

/// A paragraph cut where a label's line may break: after spaces, and
/// between Chinese and Japanese characters, keeping closing punctuation
/// with what comes before it and opening punctuation with what follows.
/// Korean breaks at spaces, as UILabel's standard line break strategy
/// gives Hangul words priority (TextKit breaks between syllables). Each
/// piece keeps its trailing spaces.
fn break_pieces(paragraph: &str) -> Vec<&str> {
    let chars: Vec<(usize, char)> = paragraph.char_indices().collect();
    let mut pieces = Vec::new();
    let mut start = 0;
    for k in 1..chars.len() {
        let (a, b) = (chars[k - 1].1, chars[k].1);
        let may = if b == ' ' {
            false
        } else if a == ' ' {
            true
        } else {
            may_break_between(a, b) && !(is_hangul(a) && is_hangul(b))
        };
        if may {
            pieces.push(&paragraph[start..chars[k].0]);
            start = chars[k].0;
        }
    }
    if start < paragraph.len() || pieces.is_empty() {
        pieces.push(&paragraph[start..]);
    }
    pieces
}

fn wrap_uncached(face: Face, size: f64, text: &str, max_width: f64, max_lines: usize) -> Vec<Line> {
    // Each line's text and the character it starts at.
    let mut lines: Vec<(String, usize)> = Vec::new();
    let mut at = 0;
    for paragraph in text.split('\n') {
        let first = lines.len();
        let mut current = String::new();
        let mut current_start = at;
        for piece in break_pieces(paragraph).into_iter().flat_map(|p| {
            // A word wider than a line breaks between its characters.
            if shape_line_uncached(face, size, p.trim_end_matches(' ')).width > max_width {
                p.char_indices()
                    .map(|(i, c)| &p[i..i + c.len_utf8()])
                    .collect::<Vec<_>>()
            } else {
                vec![p]
            }
        }) {
            let candidate = format!("{current}{piece}");
            let fits =
                shape_line_uncached(face, size, candidate.trim_end_matches(' ')).width <= max_width;
            if !current.is_empty() && !fits {
                let n = current.chars().count();
                // The spaces at a break are dropped.
                lines.push((current.trim_end_matches(' ').to_owned(), current_start));
                current_start += n;
                current = piece.to_owned();
            } else {
                current = candidate;
            }
        }
        let n = current.chars().count();
        lines.push((current.trim_end_matches(' ').to_owned(), current_start));
        at = current_start + n + 1;
        push_out_orphan(face, size, &mut lines[first..], max_width);
    }
    if max_lines > 0 && lines.len() > max_lines {
        lines.truncate(max_lines);
    }
    lines
        .iter()
        .map(|(l, start)| Line {
            start: *start,
            ..shape_line_uncached(face, size, l)
        })
        .collect()
}

/// Moves the word before a paragraph's last line down when that line
/// holds a single word, like UIKit's standard line break strategy, which
/// "pushes out individual lines to avoid an orphan word on the last line
/// of the paragraph" (NSParagraphStyle.LineBreakStrategy.pushOut).
fn push_out_orphan(face: Face, size: f64, lines: &mut [(String, usize)], max_width: f64) {
    let n = lines.len();
    if n < 2 || lines[n - 1].0.contains(' ') || lines[n - 1].0.is_empty() {
        return;
    }
    let Some((head, word)) = lines[n - 2].0.rsplit_once(' ') else {
        return;
    };
    if head.is_empty() {
        return;
    }
    let last = format!("{word} {}", lines[n - 1].0);
    if shape_line(face, size, &last).width <= max_width {
        let moved = word.chars().count() + 1;
        let head = head.to_owned();
        lines[n - 2].0 = head;
        lines[n - 1] = (last, lines[n - 1].1 - moved);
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
    fn breaks_lines_between_cjk_characters() {
        assert_eq!(break_pieces("中文字"), vec!["中", "文", "字"]);
        // Closing punctuation stays with what comes before it, opening
        // punctuation with what follows.
        assert_eq!(
            break_pieces("你好。「世界」"),
            vec!["你", "好。", "「世", "界」"]
        );
        assert_eq!(break_pieces("ラーメン"), vec!["ラー", "メ", "ン"]);
        assert_eq!(
            break_pieces("TDesign 组件库"),
            vec!["TDesign ", "组", "件", "库"]
        );
        // Korean words stay whole in a label.
        assert_eq!(break_pieces("가나다 라마"), vec!["가나다 ", "라마"]);
        assert_eq!(break_pieces("one two"), vec!["one ", "two"]);
    }

    #[test]
    fn wrapped_lines_know_where_they_start() {
        let lines = wrap(Face::REGULAR, 17.0, "one two three four five", 60.0, 0);
        let text: Vec<char> = "one two three four five".chars().collect();
        for l in &lines {
            assert_ne!(text[l.start], ' ');
        }
        assert_eq!(lines[0].start, 0);
    }

    /// With a system root holding the CJK fonts in `CERISE_SYSTEM_ROOT`,
    /// characters Inter lacks are drawn in them, in the font for the
    /// device's language: Simplified Chinese for English, Korean for
    /// Hangul.
    #[test]
    #[ignore = "needs a system root with the CJK fonts in CERISE_SYSTEM_ROOT"]
    fn falls_back_to_cjk_fonts() {
        struct WithCjk(pomme_system::System);
        impl crate::system::System for WithCjk {
            fn read(&self, path: &str) -> Option<&'static [u8]> {
                self.0.read(path)
            }
            fn list(&self, dir: &str) -> Vec<String> {
                self.0.list(dir)
            }
        }
        let root = std::env::var("CERISE_SYSTEM_ROOT").expect("CERISE_SYSTEM_ROOT");
        crate::system::install(std::sync::Arc::new(WithCjk(pomme_system::System::new(
            Some(root.into()),
        ))));
        let line = shape_line(Face::REGULAR, 17.0, "Hi 你好 한");
        let family = |f: Face| {
            let data = font_data(f);
            let face = ttf_parser::Face::parse(data, 0).unwrap();
            face.names()
                .into_iter()
                .find(|n| n.name_id == 1 && n.is_unicode())
                .and_then(|n| n.to_string())
                .unwrap()
        };
        assert_eq!(line.faces[0], Face::REGULAR);
        assert_eq!(family(line.faces[3]), "Noto Sans SC");
        assert_eq!(family(line.faces[6]), "Noto Sans KR");
        assert!(line.glyphs.iter().all(|g| g.id != 0));
        // Drawn in four runs: "Hi ", "你好", " " and "한".
        assert_eq!(line.runs().len(), 4);
        // A long Chinese line wraps between characters.
        let lines = wrap(Face::REGULAR, 17.0, &"中文".repeat(20), 100.0, 0);
        assert!(lines.len() > 4);
        assert!(lines.iter().all(|l| l.width <= 100.0));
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
