//! Fonts and text layout.
//!
//! The system font is a stand-in: Inter (SIL Open Font License, see
//! `fonts/Inter-LICENSE.txt`), because Apple's San Francisco fonts cannot be
//! used. Metrics therefore differ from a real device, so text sizes and
//! positions are close to, not identical with, iOS.

pub mod layout;

use std::sync::OnceLock;

use fontdue::{Font, FontSettings};
use serde::Serialize;

use crate::graphics::{Glyph, Size};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Face {
    SystemRegular,
    SystemBold,
}

impl Face {
    /// The face used for a `UIFontWeight` value.
    pub fn for_weight(weight: f64) -> Face {
        // Semibold and heavier use the bold face until more weights ship.
        if weight >= 0.3 {
            Face::SystemBold
        } else {
            Face::SystemRegular
        }
    }
}

static REGULAR: &[u8] = include_bytes!("../fonts/Inter-Regular.ttf");
static BOLD: &[u8] = include_bytes!("../fonts/Inter-Bold.ttf");

/// The font file for a face, for hosts that rasterise glyphs.
pub fn font_data(face: Face) -> &'static [u8] {
    match face {
        Face::SystemRegular => REGULAR,
        Face::SystemBold => BOLD,
    }
}

/// The parsed font for a face.
pub fn font(face: Face) -> &'static Font {
    static FONTS: OnceLock<[Font; 2]> = OnceLock::new();
    let fonts = FONTS.get_or_init(|| {
        let load =
            |data: &[u8]| Font::from_bytes(data, FontSettings::default()).expect("bundled font");
        [load(REGULAR), load(BOLD)]
    });
    match face {
        Face::SystemRegular => &fonts[0],
        Face::SystemBold => &fonts[1],
    }
}

/// Vertical metrics of a face at a size, in points.
#[derive(Debug, Clone, Copy)]
pub struct LineMetrics {
    pub ascent: f64,
    pub descent: f64,
    pub line_height: f64,
}

pub fn line_metrics(face: Face, size: f64) -> LineMetrics {
    let m = font(face)
        .horizontal_line_metrics(size as f32)
        .expect("horizontal font");
    LineMetrics {
        ascent: m.ascent as f64,
        descent: -m.descent as f64,
        line_height: (m.ascent - m.descent + m.line_gap) as f64,
    }
}

/// A line of laid-out text, with glyph x positions from 0 and y = 0 on the baseline.
#[derive(Debug, Clone)]
pub struct Line {
    pub glyphs: Vec<Glyph>,
    pub width: f64,
}

/// Lays `text` out on one line.
pub fn shape_line(face: Face, size: f64, text: &str) -> Line {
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
        x += font.metrics_indexed(id, px).advance_width as f64;
        prev = Some(id);
    }
    Line { glyphs, width: x }
}

/// Breaks `text` into lines no wider than `max_width` (at spaces where
/// possible), up to `max_lines` lines (0 means no limit).
pub fn wrap(face: Face, size: f64, text: &str, max_width: f64, max_lines: usize) -> Vec<Line> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut current = String::new();
        for word in paragraph.split(' ') {
            let candidate = if current.is_empty() {
                word.to_owned()
            } else {
                format!("{current} {word}")
            };
            if !current.is_empty() && shape_line(face, size, &candidate).width > max_width {
                lines.push(std::mem::take(&mut current));
                current = word.to_owned();
            } else {
                current = candidate;
            }
        }
        lines.push(current);
    }
    if max_lines > 0 && lines.len() > max_lines {
        lines.truncate(max_lines);
    }
    lines.iter().map(|l| shape_line(face, size, l)).collect()
}

/// Size of `text` laid out within `max_width`.
pub fn measure(face: Face, size: f64, text: &str, max_width: f64, max_lines: usize) -> Size {
    let lines = if max_lines == 1 {
        vec![shape_line(face, size, text)]
    } else {
        wrap(face, size, text, max_width, max_lines)
    };
    let metrics = line_metrics(face, size);
    Size {
        width: lines.iter().map(|l| l.width).fold(0.0, f64::max).ceil(),
        height: (metrics.line_height * lines.len() as f64).ceil(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bold_text_is_wider_than_regular() {
        let regular = shape_line(Face::SystemRegular, 28.0, "Hello, world");
        let bold = shape_line(Face::SystemBold, 28.0, "Hello, world");
        assert!(bold.width > regular.width);
        assert!(
            regular.width > 100.0 && regular.width < 250.0,
            "{}",
            regular.width
        );
    }

    #[test]
    fn wraps_at_spaces() {
        let lines = wrap(Face::SystemRegular, 17.0, "one two three four", 60.0, 0);
        assert!(lines.len() > 1);
    }
}
