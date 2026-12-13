//! How a map tile looks: the standard map's colours, line widths and
//! labels, applied to OpenMapTiles' layers.
//!
//! A tile is drawn into a bitmap once per size it's shown at. Labels aren't
//! drawn into it, since they'd be cut at tile edges and grow with the
//! zoom; the map view places them over the tiles each frame.
//!
//! Sources: the OpenMapTiles schema (openmaptiles.org/schema, CC BY 4.0)
//! for the layers, classes and fields. The look is cerise's own: a light,
//! low-contrast map with blue water, green parks and white roads with
//! yellow motorways, in the spirit of the standard maps phones show.

use tiny_skia::{
    Color as SkColor, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, StrokeDash,
    Transform,
};

use super::mvt::{GeomType, Layer, Tile};
use crate::graphics::Bitmap;

/// The land.
pub const LAND: (u8, u8, u8) = (0xF4, 0xF1, 0xEB);
const WATER: (u8, u8, u8) = (0xA8, 0xD2, 0xF5);
const PARK: (u8, u8, u8) = (0xCF, 0xEB, 0xC2);
const WOOD: (u8, u8, u8) = (0xD8, 0xEC, 0xCB);
const GRASS: (u8, u8, u8) = (0xE1, 0xF0, 0xD4);
const ICE: (u8, u8, u8) = (0xFF, 0xFF, 0xFF);
const SAND: (u8, u8, u8) = (0xF5, 0xEC, 0xD3);
const WETLAND: (u8, u8, u8) = (0xDB, 0xEE, 0xE1);
const URBAN: (u8, u8, u8) = (0xEE, 0xEA, 0xE3);
const BUILDING: (u8, u8, u8) = (0xE3, 0xDE, 0xD6);
const ROAD: (u8, u8, u8) = (0xFF, 0xFF, 0xFF);
const CASING: (u8, u8, u8) = (0xD6, 0xD1, 0xC9);
const MOTORWAY: (u8, u8, u8) = (0xFB, 0xCF, 0x72);
const MOTORWAY_CASING: (u8, u8, u8) = (0xE2, 0xAC, 0x4A);
const TRUNK: (u8, u8, u8) = (0xFD, 0xE3, 0xA1);
const RAIL: (u8, u8, u8) = (0xBC, 0xB8, 0xB1);
const BORDER: (u8, u8, u8) = (0xA2, 0x98, 0xB0);
const STATE_BORDER: (u8, u8, u8) = (0xC6, 0xBF, 0xCE);
const RUNWAY: (u8, u8, u8) = (0xE2, 0xDF, 0xE6);

/// The size, in points, a tile is drawn for: a tile shows at 256 to 512
/// points wide, and its line widths are for the middle of that.
const NOMINAL: f64 = 362.0;

/// What a label names, most important first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LabelKind {
    Ocean,
    Country,
    State,
    City,
    Sea,
    Town,
    Village,
    Suburb,
    Lake,
}

/// A place name on a tile.
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub text: String,
    pub kind: LabelKind,
    /// OpenMapTiles' rank: lower is more important, within a kind.
    pub rank: i32,
    /// Where, as a fraction of the tile across and down.
    pub x: f64,
    pub y: f64,
}

fn paint(c: (u8, u8, u8), alpha: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(SkColor::from_rgba8(c.0, c.1, c.2, (alpha * 255.0) as u8));
    p.anti_alias = true;
    p
}

struct Canvas<'a> {
    pixmap: &'a mut Pixmap,
    transform: Transform,
    /// Pixels per point of line width.
    line_scale: f32,
}

impl Canvas<'_> {
    fn path(&self, layer: &Layer, f: &super::mvt::Feature, close: bool) -> Option<tiny_skia::Path> {
        let _ = layer;
        let mut b = PathBuilder::new();
        for part in &f.geometry {
            let mut pts = part.iter();
            let Some(&(x, y)) = pts.next() else { continue };
            b.move_to(x, y);
            for &(x, y) in pts {
                b.line_to(x, y);
            }
            if close {
                b.close();
            }
        }
        b.finish()
    }

    fn fill(&mut self, layer: &Layer, f: &super::mvt::Feature, c: (u8, u8, u8), alpha: f32) {
        if f.kind() != GeomType::Polygon {
            return;
        }
        if let Some(p) = self.path(layer, f, true) {
            self.pixmap.fill_path(
                &p,
                &paint(c, alpha),
                FillRule::Winding,
                self.transform,
                None,
            );
        }
    }

    /// Strokes a line `width` points wide (in screen points at the
    /// nominal tile size).
    fn line(
        &mut self,
        layer: &Layer,
        f: &super::mvt::Feature,
        c: (u8, u8, u8),
        width: f64,
        dash: Option<[f32; 2]>,
    ) {
        if width <= 0.0 {
            return;
        }
        let close = f.kind() == GeomType::Polygon;
        if f.kind() == GeomType::Point {
            return;
        }
        let Some(p) = self.path(layer, f, close) else {
            return;
        };
        // Stroke in pixels: transform the path first, so widths aren't
        // scaled by the tile's extent.
        let Some(p) = p.transform(self.transform) else {
            return;
        };
        let w = (width as f32 * self.line_scale).max(0.35);
        let mut s = Stroke {
            width: w,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        if let Some([on, off]) = dash {
            s.line_cap = LineCap::Butt;
            s.dash = StrokeDash::new(vec![on * self.line_scale, off * self.line_scale], 0.0);
        }
        // Thin lines fade rather than vanish.
        let alpha = if w < 1.0 { 0.5 + w / 2.0 } else { 1.0 };
        self.pixmap
            .stroke_path(&p, &paint(c, alpha), &s, Transform::identity(), None);
    }
}

/// A width that grows by `per_zoom` times each zoom level from `base`
/// points at zoom `from`.
fn grow(z: u8, from: u8, base: f64, per_zoom: f64, max: f64) -> f64 {
    (base * per_zoom.powi(z as i32 - from as i32)).min(max)
}

fn road_width(class: &str, z: u8) -> f64 {
    match class {
        "motorway" => grow(z, 5, 0.9, 1.3, 9.0),
        "trunk" => grow(z, 5, 0.7, 1.3, 8.0),
        "primary" => grow(z, 7, 0.8, 1.3, 7.0),
        "secondary" => grow(z, 9, 0.9, 1.3, 6.0),
        "tertiary" => grow(z, 10, 0.9, 1.3, 5.0),
        "minor" => grow(z, 12, 1.0, 1.35, 4.0),
        "service" => grow(z, 14, 1.0, 1.35, 2.5),
        _ => 0.0,
    }
}

fn road_min_zoom(class: &str) -> u8 {
    match class {
        "motorway" => 4,
        "trunk" => 5,
        "primary" => 7,
        "secondary" => 9,
        "tertiary" => 10,
        "minor" => 12,
        "service" => 14,
        _ => 99,
    }
}

fn label_kind(layer: &str, class: &str) -> Option<LabelKind> {
    Some(match (layer, class) {
        ("place", "continent") => return None,
        ("place", "country") => LabelKind::Country,
        ("place", "state" | "province") => LabelKind::State,
        ("place", "city") => LabelKind::City,
        ("place", "town") => LabelKind::Town,
        ("place", "village") => LabelKind::Village,
        ("place", "suburb" | "quarter" | "neighbourhood") => LabelKind::Suburb,
        ("water_name", "ocean") => LabelKind::Ocean,
        ("water_name", "sea" | "bay" | "strait" | "gulf") => LabelKind::Sea,
        ("water_name", "lake") => LabelKind::Lake,
        _ => return None,
    })
}

fn label_min_zoom(kind: LabelKind) -> u8 {
    match kind {
        LabelKind::Ocean | LabelKind::Country => 1,
        LabelKind::State | LabelKind::Sea => 4,
        LabelKind::City => 3,
        LabelKind::Town => 8,
        LabelKind::Lake => 9,
        LabelKind::Village => 11,
        LabelKind::Suburb => 12,
    }
}

/// A feature's name in English where the tile has it, else its own.
fn name(layer: &Layer, f: &super::mvt::Feature) -> Option<String> {
    ["name:en", "name_en", "name:latin", "name"]
        .iter()
        .find_map(|k| layer.str(f, k).filter(|s| !s.is_empty()))
        .map(str::to_owned)
}

/// Draws `tile`'s part `window` (`x`, `y` and `size`, as fractions of the
/// tile) into a `px`-pixel-square bitmap for zoom `z`, and lists the
/// labels in that part. An `overlay` is for drawing over imagery (the
/// hybrid map): borders and roads only, on a clear background.
pub fn render(
    tile: Option<&Tile>,
    window: (f64, f64, f64),
    px: u32,
    z: u8,
    overlay: bool,
) -> (Bitmap, Vec<Label>) {
    let mut pixmap = Pixmap::new(px, px).expect("a tile's size");
    if !overlay {
        pixmap.fill(SkColor::from_rgba8(LAND.0, LAND.1, LAND.2, 255));
    }
    let mut labels = Vec::new();
    if let Some(tile) = tile {
        draw_layers(tile, window, &mut pixmap, z, overlay);
        for layer in &tile.layers {
            if layer.name != "place" && layer.name != "water_name" {
                continue;
            }
            let e = layer.extent as f64;
            for f in &layer.features {
                if f.kind() != GeomType::Point {
                    continue;
                }
                let Some(kind) = layer
                    .str(f, "class")
                    .and_then(|c| label_kind(&layer.name, c))
                else {
                    continue;
                };
                if z < label_min_zoom(kind) {
                    continue;
                }
                let Some(text) = name(layer, f) else { continue };
                let rank = layer.num(f, "rank").unwrap_or(10.0) as i32;
                // Small countries' and cities' names wait for closer zooms.
                if kind == LabelKind::Country && rank > (z as i32 + 1) * 2 {
                    continue;
                }
                if kind == LabelKind::City && rank > z as i32 * 2 - 2 {
                    continue;
                }
                for p in &f.geometry {
                    let Some(&(x, y)) = p.first() else { continue };
                    let fx = (x as f64 / e - window.0) / window.2;
                    let fy = (y as f64 / e - window.1) / window.2;
                    if (0.0..1.0).contains(&fx) && (0.0..1.0).contains(&fy) {
                        labels.push(Label {
                            text: text.clone(),
                            kind,
                            rank,
                            x: fx,
                            y: fy,
                        });
                    }
                }
            }
        }
    }
    let rgba = unpremultiply(pixmap.data());
    (
        Bitmap {
            width: px,
            height: px,
            rgba,
        },
        labels,
    )
}

/// Straight colour from tiny-skia's premultiplied pixels. Map tiles are
/// opaque (the land is drawn first), so only overlays change.
fn unpremultiply(data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    for p in out.as_chunks_mut::<4>().0 {
        let a = p[3];
        if a != 0 && a != 255 {
            for c in &mut p[..3] {
                *c = ((*c as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8;
            }
        }
    }
    out
}

fn draw_layers(tile: &Tile, window: (f64, f64, f64), pixmap: &mut Pixmap, z: u8, overlay: bool) {
    let px = pixmap.width() as f64;
    let layer = |name: &str| tile.layers.iter().find(|l| l.name == name);
    let canvas_for = |l: &Layer| {
        let e = l.extent as f64;
        let s = px / (e * window.2);
        let tx = -window.0 * e * s;
        let ty = -window.1 * e * s;
        let transform = Transform::from_row(s as f32, 0.0, 0.0, s as f32, tx as f32, ty as f32);
        (transform, (px / NOMINAL) as f32)
    };
    macro_rules! with_layer {
        ($name:expr, |$l:ident, $c:ident| $body:block) => {
            if let Some($l) = layer($name) {
                let (transform, line_scale) = canvas_for($l);
                let mut $c = Canvas {
                    pixmap: &mut *pixmap,
                    transform,
                    line_scale,
                };
                $body
            }
        };
    }
    // Over imagery only the borders and roads show.
    if !overlay {
        with_layer!("landcover", |l, c| {
            for f in &l.features {
                let colour = match l.str(f, "class").unwrap_or("") {
                    "wood" | "forest" => WOOD,
                    "grass" => GRASS,
                    "ice" | "glacier" => ICE,
                    "sand" | "beach" => SAND,
                    "wetland" => WETLAND,
                    _ => continue,
                };
                c.fill(l, f, colour, 1.0);
            }
        });
        with_layer!("landuse", |l, c| {
            for f in &l.features {
                let colour = match l.str(f, "class").unwrap_or("") {
                    "residential" | "commercial" | "industrial" | "retail" if z >= 9 => URBAN,
                    "cemetery" | "pitch" | "stadium" | "playground" => GRASS,
                    _ => continue,
                };
                c.fill(l, f, colour, 1.0);
            }
        });
        with_layer!("park", |l, c| {
            for f in &l.features {
                c.fill(l, f, PARK, 1.0);
            }
        });
        with_layer!("water", |l, c| {
            for f in &l.features {
                if l.num(f, "intermittent") == Some(1.0) {
                    continue;
                }
                c.fill(l, f, WATER, 1.0);
            }
        });
        with_layer!("waterway", |l, c| {
            for f in &l.features {
                let w = match l.str(f, "class").unwrap_or("") {
                    "river" => grow(z, 8, 0.8, 1.3, 6.0),
                    "canal" => grow(z, 12, 1.0, 1.3, 4.0),
                    "stream" if z >= 13 => grow(z, 13, 0.6, 1.3, 2.0),
                    _ => continue,
                };
                c.line(l, f, WATER, w, None);
            }
        });
        with_layer!("aeroway", |l, c| {
            for f in &l.features {
                match l.str(f, "class").unwrap_or("") {
                    "runway" | "taxiway" if f.kind() == GeomType::LineString => {
                        let w = if l.str(f, "class") == Some("runway") {
                            grow(z, 11, 2.0, 1.6, 30.0)
                        } else {
                            grow(z, 13, 1.0, 1.5, 10.0)
                        };
                        c.line(l, f, RUNWAY, w, None);
                    }
                    "aerodrome" => c.fill(l, f, URBAN, 1.0),
                    _ => c.fill(l, f, RUNWAY, 1.0),
                }
            }
        });
        if z >= 14 {
            with_layer!("building", |l, c| {
                for f in &l.features {
                    c.fill(l, f, BUILDING, 1.0);
                }
            });
        }
    }
    with_layer!("boundary", |l, c| {
        for f in &l.features {
            if l.num(f, "maritime") == Some(1.0) {
                continue;
            }
            let level = l.num(f, "admin_level").unwrap_or(10.0);
            if level <= 2.0 {
                c.line(l, f, BORDER, grow(z, 2, 0.6, 1.15, 2.0), None);
            } else if level <= 4.0 && z >= 4 {
                c.line(
                    l,
                    f,
                    STATE_BORDER,
                    grow(z, 4, 0.6, 1.1, 1.5),
                    Some([3.0, 2.0]),
                );
            }
        }
    });
    with_layer!("transportation", |l, c| {
        // Railways under the roads.
        if z >= 11 {
            for f in &l.features {
                if l.str(f, "class") == Some("rail") && l.str(f, "brunnel") != Some("tunnel") {
                    c.line(l, f, RAIL, grow(z, 11, 0.8, 1.15, 2.0), None);
                }
            }
        }
        // Each road class's casing, then its fill, least important first,
        // so motorways cross over streets.
        for class in [
            "service",
            "minor",
            "tertiary",
            "secondary",
            "primary",
            "trunk",
            "motorway",
        ] {
            if z < road_min_zoom(class) {
                continue;
            }
            let roads: Vec<_> = l
                .features
                .iter()
                .filter(|f| {
                    f.kind() == GeomType::LineString
                        && l.str(f, "class") == Some(class)
                        && l.str(f, "brunnel") != Some("tunnel")
                })
                .collect();
            let w = road_width(class, z);
            let (fill, casing) = match class {
                "motorway" => (MOTORWAY, MOTORWAY_CASING),
                "trunk" => (TRUNK, MOTORWAY_CASING),
                _ => (ROAD, CASING),
            };
            // Narrow roads are a single line in the casing's colour.
            if w < 1.6 {
                let colour = if matches!(class, "motorway" | "trunk") {
                    casing
                } else {
                    CASING
                };
                for f in &roads {
                    c.line(l, f, colour, w, None);
                }
                continue;
            }
            for f in &roads {
                c.line(l, f, casing, w + 1.2, None);
            }
            for f in &roads {
                c.line(l, f, fill, w, None);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapkit::mvt::{Feature, Value};

    fn water_square() -> Tile {
        Tile {
            layers: vec![Layer {
                name: "water".into(),
                extent: 4096,
                keys: vec!["class".into()],
                values: vec![Value::String("ocean".into())],
                features: vec![Feature {
                    tags: vec![0, 0],
                    kind: Some(GeomType::Polygon),
                    geometry: vec![vec![
                        (0.0, 0.0),
                        (2048.0, 0.0),
                        (2048.0, 2048.0),
                        (0.0, 2048.0),
                    ]],
                }],
            }],
        }
    }

    fn pixel(b: &Bitmap, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * b.width + x) * 4) as usize;
        b.rgba[i..i + 4].try_into().unwrap()
    }

    #[test]
    fn water_is_drawn_over_the_land() {
        let (b, labels) = render(Some(&water_square()), (0.0, 0.0, 1.0), 64, 3, false);
        assert_eq!(pixel(&b, 8, 8), [WATER.0, WATER.1, WATER.2, 255]);
        assert_eq!(pixel(&b, 56, 56), [LAND.0, LAND.1, LAND.2, 255]);
        assert!(labels.is_empty());
    }

    #[test]
    fn a_window_draws_part_of_the_tile_larger() {
        // The bottom-right quarter is land; the top-left all water.
        let (b, _) = render(Some(&water_square()), (0.0, 0.0, 0.5), 64, 4, false);
        assert_eq!(pixel(&b, 60, 60), [WATER.0, WATER.1, WATER.2, 255]);
        let (b, _) = render(Some(&water_square()), (0.5, 0.5, 0.5), 64, 4, false);
        assert_eq!(pixel(&b, 4, 4), [LAND.0, LAND.1, LAND.2, 255]);
    }

    #[test]
    fn an_overlay_leaves_the_ground_clear() {
        let (b, _) = render(Some(&water_square()), (0.0, 0.0, 1.0), 64, 3, true);
        assert_eq!(pixel(&b, 8, 8)[3], 0);
        assert_eq!(pixel(&b, 56, 56)[3], 0);
    }
}
