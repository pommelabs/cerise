//! SF Symbol names drawn with open-licence icons. SF Symbols are Apple's,
//! so `UIImage systemImageNamed:` draws the nearest icon of Google's
//! Material Symbols (Apache 2.0). The OS provides the font and its map of
//! SF names to icons in CoreGlyphs.bundle, as iOS provides SF Symbols
//! (see [`crate::system`]); Pomme builds them with its
//! scripts/make-symbol-font.py. A ".fill" name draws the filled style.
//! A name with no icon keeps the ring stand-in and is recorded, so the
//! table can grow with what apps ask for.

use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

use ttf_parser::{Face, OutlineBuilder, Tag};

use crate::graphics::{Color, DrawOp, PathEl, Point};

/// The symbol font, from the OS's CoreGlyphs.bundle.
fn font() -> &'static [u8] {
    crate::system::file(&format!(
        "{}/MaterialSymbols.ttf",
        crate::system::CORE_GLYPHS
    ))
}

/// SF Symbol name, Material icon and codepoint, one per line, from the
/// OS's CoreGlyphs.bundle.
fn map() -> &'static str {
    let path = format!("{}/MaterialSymbols.tsv", crate::system::CORE_GLYPHS);
    std::str::from_utf8(crate::system::file(&path)).expect("a UTF-8 symbol map")
}
/// The font's em square, in font units: Material Symbols draws on a
/// 24-unit grid of 40 font units each.
const EM: f64 = 960.0;

crate::process_local! {
    /// Names apps asked for that have no icon, for the gap report.
    static UNMAPPED: std::sync::Mutex<BTreeSet<String>> = std::sync::Mutex::new(BTreeSet::new());
}

fn codepoints() -> &'static HashMap<&'static str, u32> {
    static MAP_CELL: OnceLock<HashMap<&'static str, u32>> = OnceLock::new();
    MAP_CELL.get_or_init(|| {
        map()
            .lines()
            .filter_map(|l| {
                let mut f = l.split('\t');
                let (sf, _, cp) = (f.next()?, f.next()?, f.next()?);
                Some((sf, u32::from_str_radix(cp.trim(), 16).ok()?))
            })
            .collect()
    })
}

/// Whether a symbol name has an icon.
#[cfg(test)]
fn has_icon(name: &str) -> bool {
    codepoints().contains_key(name)
}

/// The names apps asked for that had no icon, taken (each reported once).
pub fn take_unmapped() -> Vec<String> {
    UNMAPPED.with(|u| {
        std::mem::take(&mut *u.lock().unwrap())
            .into_iter()
            .collect()
    })
}

pub(crate) fn note_unmapped(name: &str) {
    let new = UNMAPPED.with(|u| u.lock().unwrap().insert(name.to_owned()));
    if new {
        crate::host::current().environment().log(&format!(
            "cerise: no icon for SF Symbol \"{name}\"; drawing a ring"
        ));
    }
}

struct Outline {
    path: Vec<PathEl>,
    scale: f64,
    dx: f64,
    dy: f64,
}

impl Outline {
    fn p(&self, x: f32, y: f32) -> Point {
        Point {
            x: x as f64 * self.scale + self.dx,
            y: (EM - y as f64) * self.scale + self.dy,
        }
    }
}

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        let p = self.p(x, y);
        self.path.push(PathEl::MoveTo(p));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.p(x, y);
        self.path.push(PathEl::LineTo(p));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, p) = (self.p(x1, y1), self.p(x, y));
        self.path.push(PathEl::QuadTo(a, p));
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b, p) = (self.p(x1, y1), self.p(x2, y2), self.p(x, y));
        self.path.push(PathEl::CubicTo(a, b, p));
    }
    fn close(&mut self) {
        self.path.push(PathEl::Close);
    }
}

/// The drawing of symbol `name` in a `side`-point square at `weight`
/// (100 to 700, 400 regular), black, for a template image: the icon's
/// 24-unit grid fills a square 1.2 times `side`, centred, so its 20-unit
/// live area fills `side`.
pub(crate) fn symbol_ops(name: &str, side: f64, weight: f64) -> Option<Vec<DrawOp>> {
    let &cp = codepoints().get(name)?;
    let mut face = Face::parse(font(), 0).ok()?;
    face.set_variation(Tag::from_bytes(b"wght"), weight.clamp(100.0, 700.0) as f32);
    let fill = if name.ends_with(".fill") { 1.0 } else { 0.0 };
    face.set_variation(Tag::from_bytes(b"FILL"), fill);
    let glyph = face.glyph_index(char::from_u32(cp)?)?;
    let grid = side * 1.2;
    let mut outline = Outline {
        path: Vec::new(),
        scale: grid / EM,
        dx: (side - grid) / 2.0,
        dy: (side - grid) / 2.0,
    };
    face.outline_glyph(glyph, &mut outline)?;
    Some(vec![DrawOp::Path {
        path: outline.path,
        color: Color::rgba(0.0, 0.0, 0.0, 1.0),
        stroke: None,
        clip: None,
    }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mapped_name_has_a_glyph() {
        for name in codepoints().keys() {
            let ops =
                symbol_ops(name, 20.0, 400.0).unwrap_or_else(|| panic!("{name} has no glyph"));
            let DrawOp::Path { path, .. } = &ops[0] else {
                panic!("not a path")
            };
            assert!(path.len() > 2, "{name} draws nothing");
        }
    }

    #[test]
    fn unknown_names_have_no_icon() {
        assert!(has_icon("magnifyingglass"));
        assert!(!has_icon("not.a.symbol"));
    }
}
