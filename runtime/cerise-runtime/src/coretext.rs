//! Core Text's font API over cerise's fonts: font collections,
//! descriptors and fonts, table data, metrics, outlines, and drawing glyphs
//! into bitmap contexts. Skia's CoreText port (and so Flutter's text) uses
//! these.
//!
//! The system fonts are the bundled Inter faces. The system UI font and
//! the common system family names resolve to Inter. Fonts made from data
//! join the database but not the system collection.

use std::borrow::Cow;
use std::sync::{Arc, Mutex};

use cerise_abi::{HostFn, Machine, Result};
use ttf_parser::{GlyphId, OutlineBuilder, Tag};

use crate::corefoundation as cf;
use crate::coregraphics::context;
use crate::coregraphics::path::{self as cgpath, Affine, PathData};
use crate::foundation::collections::{self, classes as collection_classes};
use crate::foundation::value::{self, Number};
use crate::foundation::{self, data as nsdata, string_value};
use crate::graphics::PathEl;
use crate::graphics::{Point, Rect};
use crate::mem;
use crate::objc::{self, Class, Id, Payload};
use crate::uikit::ret_rect;

// ---- The font database -------------------------------------------------------------------

struct FaceInfo {
    data: Cow<'static, [u8]>,
    family: String,
    style: String,
    postscript: String,
    full: String,
    /// CSS weight, 100 to 900.
    weight: f64,
    italic: bool,
    /// Part of the system collection (not made from data).
    system: bool,
    /// Variation axis values for an instance of a variable font.
    coords: Vec<(Tag, f32)>,
    /// Synthetic slant (x += slant * y, in font units) for an italic made
    /// from an upright face, as Core Text does for fonts with no italic.
    slant: f64,
}

impl FaceInfo {
    fn new(data: Cow<'static, [u8]>, system: bool) -> Option<FaceInfo> {
        let face = ttf_parser::Face::parse(&data, 0).ok()?;
        let name = |ids: &[u16]| {
            ids.iter().find_map(|&id| {
                face.names()
                    .into_iter()
                    .filter(|n| n.name_id == id && n.is_unicode())
                    .find_map(|n| n.to_string())
            })
        };
        let family = name(&[16, 1]).unwrap_or_else(|| "Unknown".into());
        let style = name(&[17, 2]).unwrap_or_else(|| "Regular".into());
        let postscript = name(&[6]).unwrap_or_else(|| family.replace(' ', ""));
        let full = name(&[4]).unwrap_or_else(|| format!("{family} {style}"));
        let weight = face.weight().to_number() as f64;
        let italic = face.is_italic();
        Some(FaceInfo {
            data,
            family,
            style,
            postscript,
            full,
            weight,
            italic,
            system,
            coords: Vec::new(),
            slant: 0.0,
        })
    }

    fn with<R>(&self, f: impl FnOnce(&ttf_parser::Face) -> R) -> Option<R> {
        ttf_parser::Face::parse(&self.data, 0).ok().map(|mut face| {
            for &(tag, v) in &self.coords {
                face.set_variation(tag, v);
            }
            f(&face)
        })
    }

    /// The instances of a variable font with a weight axis, one per
    /// standard weight in the axis's range; just the face otherwise.
    fn instances(self) -> Vec<FaceInfo> {
        let axis = self
            .with(|t| {
                t.variation_axes()
                    .into_iter()
                    .find(|a| a.tag == Tag::from_bytes(b"wght"))
                    .map(|a| (a.min_value, a.max_value))
            })
            .flatten();
        let Some((lo, hi)) = axis else {
            return vec![self];
        };
        const NAMES: [(f32, &str); 9] = [
            (100.0, "Thin"),
            (200.0, "ExtraLight"),
            (300.0, "Light"),
            (400.0, "Regular"),
            (500.0, "Medium"),
            (600.0, "SemiBold"),
            (700.0, "Bold"),
            (800.0, "ExtraBold"),
            (900.0, "Black"),
        ];
        let base = self.family.replace(' ', "");
        NAMES
            .iter()
            .filter(|(w, _)| (lo..=hi).contains(w))
            .map(|&(w, style)| FaceInfo {
                data: self.data.clone(),
                family: self.family.clone(),
                style: style.to_owned(),
                postscript: format!("{base}-{style}"),
                full: if style == "Regular" {
                    self.family.clone()
                } else {
                    format!("{} {style}", self.family)
                },
                weight: w as f64,
                italic: false,
                system: self.system,
                coords: vec![(Tag::from_bytes(b"wght"), w)],
                slant: 0.0,
            })
            .collect()
    }

    /// An italic made by slanting this upright face.
    fn slanted(&self) -> FaceInfo {
        let style = if self.style == "Regular" {
            "Italic".to_owned()
        } else {
            format!("{} Italic", self.style)
        };
        FaceInfo {
            data: self.data.clone(),
            family: self.family.clone(),
            postscript: format!(
                "{}-{}",
                self.family.replace(' ', ""),
                style.replace(' ', "")
            ),
            full: format!("{} {style}", self.family),
            style,
            weight: self.weight,
            italic: true,
            system: self.system,
            coords: self.coords.clone(),
            slant: SYNTHETIC_SLANT,
        }
    }
}

/// The shear of a synthetic italic: about 12 degrees.
const SYNTHETIC_SLANT: f64 = 0.2126;

crate::process_local! {
    static FACES: Mutex<Vec<Arc<FaceInfo>>> = Mutex::new(Vec::new());
}

static FONT_DIRS: Mutex<Vec<std::path::PathBuf>> = Mutex::new(Vec::new());

/// Adds a folder of extra system fonts (`.ttf` and `.otf` files), such as
/// the CJK fonts a host keeps beside its system dylibs. Text falls back to
/// them for characters the bundled fonts lack. Call it before the app runs.
pub fn add_font_dir(dir: &std::path::Path) {
    FONT_DIRS.lock().unwrap().push(dir.to_path_buf());
}

fn faces() -> Vec<Arc<FaceInfo>> {
    FACES.with(|f| {
        let mut f = f.lock().unwrap();
        if f.is_empty() {
            for face in crate::text::Face::all() {
                let data = crate::text::font_data(face);
                if let Some(info) = FaceInfo::new(Cow::Borrowed(data), true) {
                    f.push(Arc::new(info));
                }
            }
            let files = crate::host::files();
            for dir in FONT_DIRS.lock().unwrap().iter() {
                let mut names: Vec<String> = files
                    .read_dir(dir)
                    .map(|es| es.into_iter().map(|e| e.name).collect())
                    .unwrap_or_default();
                names.sort();
                for name in names {
                    let lower = name.to_ascii_lowercase();
                    if !(lower.ends_with(".ttf") || lower.ends_with(".otf")) {
                        continue;
                    }
                    let Ok(data) = files.read(&dir.join(&name)) else {
                        continue;
                    };
                    // Kept for the life of the process, shared by the
                    // instances of a variable font.
                    let data: &'static [u8] = Box::leak(data.into_boxed_slice());
                    if let Some(info) = FaceInfo::new(Cow::Borrowed(data), true) {
                        f.extend(info.instances().into_iter().map(Arc::new));
                    }
                }
            }
            // Families with no italic get slanted ones, as Core Text
            // synthesises an oblique for them.
            let upright: Vec<Arc<FaceInfo>> = f
                .iter()
                .filter(|a| !f.iter().any(|b| b.italic && b.family == a.family))
                .cloned()
                .collect();
            f.extend(upright.iter().map(|a| Arc::new(a.slanted())));
        }
        f.clone()
    })
}

/// The CJK region a family's name marks (Noto's `SC`, `TC`, `HK`, `JP`
/// and `KR` families), if any.
fn cjk_region(family: &str) -> Option<&'static str> {
    let last = family.rsplit(' ').next()?;
    ["SC", "TC", "HK", "JP", "KR"]
        .into_iter()
        .find(|r| last.eq_ignore_ascii_case(r))
}

/// The CJK region a BCP 47 language tag asks for, if it names one.
fn region_for_language(tag: &str) -> Option<&'static str> {
    let t = tag.replace('_', "-").to_ascii_lowercase();
    let parts: Vec<&str> = t.split('-').collect();
    match parts[0] {
        "ja" => Some("JP"),
        "ko" => Some("KR"),
        "zh" | "yue" => Some(if parts.contains(&"hant") {
            if parts.contains(&"hk") || parts.contains(&"mo") {
                "HK"
            } else {
                "TC"
            }
        } else if parts.contains(&"hans") {
            "SC"
        } else if parts.contains(&"hk") || parts.contains(&"mo") {
            "HK"
        } else if parts.contains(&"tw") || parts[0] == "yue" {
            "TC"
        } else {
            "SC"
        }),
        _ => None,
    }
}

/// The CJK regions in the order fallback tries them: the text's language,
/// then the device's preferred languages, then Simplified Chinese, which
/// Core Text uses for Han characters when no language says otherwise.
fn region_order(language: Option<&str>) -> Vec<&'static str> {
    let preferred = crate::host::current().environment().preferred_languages();
    regions_for(language, &preferred)
}

/// [`region_order`] for a text language and the device's `preferred`
/// languages. A text language that isn't Chinese, Japanese or Korean is
/// ignored, and Hangul is only in the Korean font, so it is drawn there
/// whatever the language, as on iOS.
fn regions_for(language: Option<&str>, preferred: &[String]) -> Vec<&'static str> {
    let mut order: Vec<&'static str> = Vec::new();
    let tags = language
        .into_iter()
        .map(str::to_owned)
        .chain(preferred.iter().cloned());
    for r in tags
        .filter_map(|t| region_for_language(&t))
        .chain(["SC", "TC", "HK", "JP", "KR"])
    {
        if !order.contains(&r) {
            order.push(r);
        }
    }
    order
}

/// The face to draw `text` in, starting from `current`: `current` when it
/// has every character, otherwise a system face that has the first
/// character `current` lacks. CJK faces are tried in the order of
/// [`region_order`], and the weight and italic of `current` are kept.
fn face_for_text(current: usize, text: &str, language: Option<&str>) -> usize {
    let all = faces();
    let has = |i: usize, c: char| all[i].with(|t| t.glyph_index(c).is_some()) == Some(true);
    let Some(missing) = text
        .chars()
        .find(|&c| !c.is_whitespace() && !c.is_control() && !has(current, c))
    else {
        return current;
    };
    // Families that have the character, in database order.
    let mut families: Vec<&str> = Vec::new();
    for f in all.iter().filter(|f| f.system) {
        if !families.contains(&f.family.as_str()) {
            families.push(&f.family);
        }
    }
    let regions = region_order(language);
    let rank = |family: &str| {
        cjk_region(family).map_or(0, |r| 1 + regions.iter().position(|&x| x == r).unwrap_or(9))
    };
    families.sort_by_key(|f| rank(f));
    let (weight, italic) = (all[current].weight, all[current].italic);
    families
        .into_iter()
        .filter_map(|family| {
            let members: Vec<usize> = (0..all.len())
                .filter(|&i| all[i].system && all[i].family == family && has(i, missing))
                .collect();
            // Fallback keeps the weight but not a synthetic italic: CJK
            // text in italic text stays upright on iOS.
            let real: Vec<usize> = members
                .iter()
                .copied()
                .filter(|&i| all[i].slant == 0.0)
                .collect();
            nearest(
                if real.is_empty() { &members } else { &real },
                weight,
                italic,
            )
        })
        .next()
        .unwrap_or(current)
}

/// The system face UIKit text in bundled face `from` falls back to for
/// `c`, which the bundled faces lack: the one `CTFontCreateForString`
/// gives, at the nearest weight and slant, or `None` when no system face
/// has it.
pub(crate) fn fallback_for(from: usize, c: char) -> Option<usize> {
    let i = face_for_text(from, c.encode_utf8(&mut [0; 4]), None);
    (i >= crate::text::Face::all().count()).then_some(i)
}

/// The font file of face `i`.
pub(crate) fn face_data(i: usize) -> Vec<u8> {
    face(i).data.to_vec()
}

/// The Noto Sans fonts for Chinese, Japanese and Korean, which stand in
/// for the fonts iOS falls back to for those languages: PingFang SC, TC
/// and HK, Hiragino Sans and Apple SD Gothic Neo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cjk {
    Sc,
    Tc,
    Hk,
    Jp,
    Kr,
}

impl Cjk {
    /// The CJK font a family is: Noto Sans SC or Noto Sans CJK SC, say.
    fn of_family(family: &str) -> Option<Cjk> {
        let region = family
            .strip_prefix("Noto Sans CJK ")
            .or_else(|| family.strip_prefix("Noto Sans "))?;
        Some(match region {
            "SC" => Cjk::Sc,
            "TC" => Cjk::Tc,
            "HK" => Cjk::Hk,
            "JP" => Cjk::Jp,
            "KR" => Cjk::Kr,
            _ => return None,
        })
    }
}

fn face(i: usize) -> Arc<FaceInfo> {
    let all = faces();
    all.get(i).cloned().unwrap_or_else(|| all[0].clone())
}

fn add_face(info: FaceInfo) -> usize {
    faces();
    FACES.with(|f| {
        let mut f = f.lock().unwrap();
        f.push(Arc::new(info));
        f.len() - 1
    })
}

/// Family names that stand for the system font.
fn is_system_alias(family: &str) -> bool {
    let f = family.to_ascii_lowercase();
    f.starts_with(".applesystemuifont")
        || f.starts_with(".sf ")
        || f.starts_with(".sfui")
        || f.starts_with("sf pro")
        || f.starts_with("sf ui")
        || f.starts_with("cupertinosystem")
        || matches!(
            f.as_str(),
            "system font"
                | "system-ui"
                | "-apple-system"
                | "helvetica"
                | "helvetica neue"
                | ".helvetica neue interface"
        )
}

/// Family names that stand for the monospaced font.
fn is_mono_alias(family: &str) -> bool {
    let f = family.to_ascii_lowercase();
    f.starts_with("menlo")
        || f.starts_with(".sf mono")
        || f.starts_with("sf mono")
        || f.starts_with(".applesystemuifontmonospaced")
        || matches!(
            f.as_str(),
            "courier" | "courier new" | "monaco" | "monospace" | "ui-monospace"
        )
}

/// The family that stands in for one of iOS's CJK system families
/// (PingFang, Hiragino, Apple SD Gothic Neo), named by family or by a
/// PostScript name such as `PingFangSC-Semibold`, with the weight the
/// PostScript name's style gives.
fn cjk_alias(name: &str) -> Option<(&'static str, Option<f64>)> {
    let n = name.to_ascii_lowercase().replace([' ', '_'], "");
    let (base, style) = match n.split_once('-') {
        Some((b, s)) => (b.to_owned(), Some(s.to_owned())),
        None => (n, None),
    };
    let family = match base.as_str() {
        "pingfangsc" | "pingfang" => "Noto Sans SC",
        "pingfangtc" => "Noto Sans TC",
        "pingfanghk" | "pingfangmo" => "Noto Sans HK",
        "hiraginosans"
        | "hiraginokakugothicpron"
        | "hiraginokakugothicprow3"
        | "hiraginokakugothicprow6"
        | "hiraginomarugothicpron" => "Noto Sans JP",
        "applesdgothicneo" | "applegothic" => "Noto Sans KR",
        _ => return None,
    };
    let weight = style.as_deref().map(|s| match s {
        "ultralight" | "thin" | "w0" | "w1" | "w2" => 200.0,
        "light" | "w3" => 300.0,
        "medium" | "w4" | "w5" => 500.0,
        "semibold" | "w6" => 600.0,
        "bold" | "w7" => 700.0,
        "heavy" | "extrabold" | "w8" => 800.0,
        "black" | "w9" => 900.0,
        _ => 400.0,
    });
    Some((family, weight))
}

/// The faces of a family, by name or system alias.
fn family_faces(family: &str) -> Vec<usize> {
    let all = faces();
    let display = family.to_ascii_lowercase().contains("display");
    let wanted = if let Some((f, _)) = cjk_alias(family) {
        f.to_owned()
    } else if is_mono_alias(family) {
        "DejaVu Sans Mono".to_owned()
    } else if is_system_alias(family) {
        if display { "Inter Display" } else { "Inter" }.to_owned()
    } else {
        family.to_owned()
    };
    (0..all.len())
        .filter(|&i| all[i].family.eq_ignore_ascii_case(&wanted))
        .collect()
}

/// CSS weights and Core Text's weight trait values.
const WEIGHTS: [(f64, f64); 9] = [
    (100.0, -0.8),
    (200.0, -0.6),
    (300.0, -0.4),
    (400.0, 0.0),
    (500.0, 0.23),
    (600.0, 0.3),
    (700.0, 0.4),
    (800.0, 0.56),
    (900.0, 0.62),
];

fn interpolate(x: f64, table: impl Iterator<Item = (f64, f64)> + Clone) -> f64 {
    let v: Vec<(f64, f64)> = table.collect();
    if x <= v[0].0 {
        return v[0].1;
    }
    for w in v.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        if x <= x1 {
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0);
        }
    }
    v[v.len() - 1].1
}

fn weight_trait(css: f64) -> f64 {
    interpolate(css, WEIGHTS.iter().copied())
}

fn css_weight(t: f64) -> f64 {
    interpolate(t, WEIGHTS.iter().map(|&(a, b)| (b, a)))
}

/// The face of `candidates` nearest `weight`, preferring `italic`.
fn nearest(candidates: &[usize], weight: f64, italic: bool) -> Option<usize> {
    let all = faces();
    candidates.iter().copied().min_by(|&a, &b| {
        let score = |i: usize| {
            let f = &all[i];
            (f.weight - weight).abs() + if f.italic != italic { 1000.0 } else { 0.0 }
        };
        score(a).total_cmp(&score(b))
    })
}

// ---- Objects ------------------------------------------------------------------------------

/// What a font descriptor asks for, or the face it names.
#[derive(Default, Clone)]
struct Desc {
    face: Option<usize>,
    family: Option<String>,
    style: Option<String>,
    name: Option<String>,
    /// CSS weight from the weight trait or a `wght` variation.
    weight: Option<f64>,
    bold: bool,
    italic: bool,
    size: Option<f64>,
}

impl Payload for Desc {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default, Clone, Copy)]
struct Font {
    face: usize,
    size: f64,
}

impl Payload for Font {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default, Clone, Copy)]
struct GraphicsFont(usize);

impl Payload for GraphicsFont {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default)]
struct Collection;

impl Payload for Collection {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// A character set: sorted code points.
#[derive(Default)]
struct CharSet(Vec<u32>);

impl Payload for CharSet {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Clone, Copy)]
struct Classes {
    font: Class,
    descriptor: Class,
    collection: Class,
    graphics_font: Class,
    charset: Class,
    raw_array: Class,
}

crate::process_local! {
    static CLASSES: crate::process::Cell<Option<Classes>> = const { crate::process::Cell::new(None) };
}

fn classes() -> Classes {
    CLASSES.with(|c| c.get()).expect("coretext::setup")
}

fn new_with<T: Payload + Default>(cls: Class, v: T) -> Id {
    let obj = objc::create_instance(cls);
    let mut v = Some(v);
    objc::payload(obj, |p: &mut T| *p = v.take().unwrap());
    obj
}

fn new_font(face: usize, size: f64) -> Id {
    let size = if size > 0.0 { size } else { 12.0 };
    new_with(classes().font, Font { face, size })
}

fn new_descriptor(d: Desc) -> Id {
    new_with(classes().descriptor, d)
}

fn font_of(obj: Id) -> Option<Font> {
    if obj == 0 {
        return None;
    }
    objc::try_payload(obj, |f: &mut Font| *f)
}

fn desc_of(obj: Id) -> Option<Desc> {
    if obj == 0 {
        return None;
    }
    objc::try_payload(obj, |d: &mut Desc| d.clone())
}

/// `CFGetTypeID` for Core Text and Core Graphics font objects.
pub(crate) fn type_id(obj: Id) -> Option<u64> {
    let c = CLASSES.with(|c| c.get())?;
    let cls = objc::isa(obj);
    if cls == c.font {
        Some(cf::TYPE_CT_FONT)
    } else if cls == c.descriptor {
        Some(cf::TYPE_CT_FONT_DESCRIPTOR)
    } else if cls == c.collection {
        Some(cf::TYPE_CT_FONT_COLLECTION)
    } else if cls == c.graphics_font {
        Some(cf::TYPE_CG_FONT)
    } else if cls == c.charset {
        Some(cf::TYPE_CHARACTER_SET)
    } else {
        None
    }
}

// ---- Descriptors ---------------------------------------------------------------------------

/// Attribute keys, by the names their constants hold.
const FAMILY: &str = "kCTFontFamilyNameAttribute";
const STYLE: &str = "kCTFontStyleNameAttribute";
const NAME: &str = "kCTFontNameAttribute";
const DISPLAY_NAME: &str = "kCTFontDisplayNameAttribute";
const TRAITS: &str = "kCTFontTraitsAttribute";
const SIZE: &str = "kCTFontSizeAttribute";
const VARIATION: &str = "kCTFontVariationAttribute";
const FORMAT: &str = "kCTFontFormatAttribute";
const WEIGHT_TRAIT: &str = "kCTFontWeightTrait";
const WIDTH_TRAIT: &str = "kCTFontWidthTrait";
const SLANT_TRAIT: &str = "kCTFontSlantTrait";
const SYMBOLIC_TRAIT: &str = "kCTFontSymbolicTrait";

/// `kCTFontItalicTrait` and `kCTFontBoldTrait`.
const ITALIC: u32 = 1;
const BOLD: u32 = 2;

const WGHT: u32 = u32::from_be_bytes(*b"wght");

fn number_of(obj: Id) -> Option<f64> {
    value::number_value(obj).map(|n| n.as_f64())
}

/// Reads a descriptor's attribute dictionary.
fn parse_attributes(dict: Id) -> Desc {
    let mut d = Desc::default();
    for (k, v) in collections::entries(dict) {
        let Some(key) = string_value(k) else { continue };
        match key.as_str() {
            FAMILY => d.family = string_value(v),
            STYLE => d.style = string_value(v),
            NAME => d.name = string_value(v),
            SIZE => d.size = number_of(v),
            TRAITS => {
                for (tk, tv) in collections::entries(v) {
                    match string_value(tk).as_deref() {
                        Some(WEIGHT_TRAIT) => d.weight = number_of(tv).map(css_weight),
                        Some(SYMBOLIC_TRAIT) => {
                            let s = number_of(tv).unwrap_or(0.0) as u32;
                            d.bold = s & BOLD != 0;
                            d.italic = s & ITALIC != 0;
                        }
                        Some(SLANT_TRAIT) => d.italic = number_of(tv).unwrap_or(0.0) != 0.0,
                        _ => {}
                    }
                }
            }
            VARIATION => {
                for (vk, vv) in collections::entries(v) {
                    if number_of(vk).map(|n| n as u32) == Some(WGHT) {
                        d.weight = number_of(vv);
                    }
                }
            }
            _ => {}
        }
    }
    d
}

/// The face a descriptor matches, if any. With `fallback`, a descriptor
/// that names nothing known gets the system font.
fn resolve(d: &Desc, fallback: bool) -> Option<usize> {
    let all = faces();
    let weight = d.weight.unwrap_or(if d.bold { 700.0 } else { 400.0 });
    if let Some(i) = d.face {
        // A weight asked for on top of a face picks within its family.
        if d.weight.is_some() || d.bold {
            let family = family_faces(&all[i].family);
            return nearest(&family, weight, d.italic).or(Some(i));
        }
        return Some(i);
    }
    if let Some(n) = &d.name {
        if let Some(i) = (0..all.len()).find(|&i| all[i].postscript.eq_ignore_ascii_case(n)) {
            return Some(i);
        }
        if is_system_alias(n) {
            return nearest(&family_faces(n), weight, d.italic);
        }
        if let Some((_, w)) = cjk_alias(n) {
            let w = d.weight.or(w).unwrap_or(weight);
            if let Some(i) = nearest(&family_faces(n), w, d.italic) {
                return Some(i);
            }
        }
    }
    let family = match &d.family {
        Some(f) => family_faces(f),
        None if d.name.is_none() => family_faces("Inter"),
        None => Vec::new(),
    };
    if let Some(style) = &d.style {
        if let Some(&i) = family
            .iter()
            .find(|&&i| all[i].style.eq_ignore_ascii_case(style))
        {
            return Some(i);
        }
    }
    nearest(&family, weight, d.italic).or_else(|| {
        fallback
            .then(|| nearest(&family_faces("Inter"), weight, d.italic))
            .flatten()
    })
}

fn descriptor_for_face(i: usize) -> Id {
    new_descriptor(Desc {
        face: Some(i),
        ..Default::default()
    })
}

fn string_attribute(i: usize, key: &str) -> Option<String> {
    let f = face(i);
    Some(match key {
        FAMILY => f.family.clone(),
        STYLE => f.style.clone(),
        NAME => f.postscript.clone(),
        DISPLAY_NAME => f.full.clone(),
        _ => return None,
    })
}

/// A +1 attribute value of face `i`, or 0.
fn face_attribute(m: &mut dyn Machine, i: usize, key: &str, size: Option<f64>) -> Result<Id> {
    if let Some(s) = string_attribute(i, key) {
        return Ok(foundation::new_string(&s));
    }
    Ok(match key {
        TRAITS => {
            let f = face(i);
            let symbolic =
                if f.weight >= 600.0 { BOLD } else { 0 } | if f.italic { ITALIC } else { 0 };
            let entries = [
                (
                    foundation::string(WEIGHT_TRAIT),
                    value::number(Number::double(weight_trait(f.weight))),
                ),
                (
                    foundation::string(WIDTH_TRAIT),
                    value::number(Number::double(0.0)),
                ),
                (
                    foundation::string(SLANT_TRAIT),
                    value::number(Number::double(0.0)),
                ),
                (
                    foundation::string(SYMBOLIC_TRAIT),
                    value::number(Number::int(symbolic as i64)),
                ),
            ];
            collections::new_dictionary_of(m, collection_classes().dictionary, &entries)?
        }
        // kCTFontFormatOpenTypeTrueType.
        FORMAT => value::new_number(Number::int(2)),
        SIZE => match size {
            Some(s) => value::new_number(Number::double(s)),
            None => 0,
        },
        _ => 0,
    })
}

/// A +1 attribute of a descriptor.
fn descriptor_attribute(m: &mut dyn Machine, d: &Desc, key: &str) -> Result<Id> {
    if let Some(i) = d.face.or_else(|| resolve(d, false)) {
        return face_attribute(m, i, key, d.size);
    }
    Ok(match key {
        FAMILY => d.family.as_deref().map_or(0, foundation::new_string),
        STYLE => d.style.as_deref().map_or(0, foundation::new_string),
        NAME => d.name.as_deref().map_or(0, foundation::new_string),
        _ => 0,
    })
}

// ---- Fonts ---------------------------------------------------------------------------------

fn scale(f: &Font) -> f64 {
    let upem = face(f.face).with(|t| t.units_per_em()).unwrap_or(1000);
    f.size / upem.max(1) as f64
}

/// A metric of a font in points, from font units.
fn metric(m: &mut dyn Machine, f: impl FnOnce(&ttf_parser::Face) -> f64) -> Result<()> {
    let v = font_of(m.x(0))
        .and_then(|font| face(font.face).with(f).map(|u| u * scale(&font)))
        .unwrap_or(0.0);
    m.set_d(0, v);
    Ok(())
}

/// Ascent, descent and leading in ems.
#[derive(Debug, Clone, Copy, PartialEq)]
struct LineMetrics {
    ascent: f64,
    descent: f64,
    leading: f64,
}

/// The line metrics iOS reports for the Apple font that face `i` stands in
/// for, at `size` points, where they differ from the face's own.
///
/// - The bundled faces report the system font's (or Menlo's), as UIKit
///   text does: Inter's own ascender is taller than San Francisco's.
/// - The CJK Noto fonts report what iOS gives the font each stands in for
///   when text falls back to it from the system font; see
///   [`cjk_line_metrics`]. Noto's own are much taller (1.16 and 0.288
///   ems), which made each line of Chinese about 21% taller than on iOS
///   at text sizes and 45% taller at display sizes.
fn stand_in_line_metrics(i: usize, size: f64) -> Option<LineMetrics> {
    if let Some(face) = crate::text::Face::all().nth(i) {
        return Some(system_line_metrics(face));
    }
    cjk_line_metrics(Cjk::of_family(&face(i).family)?, size)
}

fn system_line_metrics(face: crate::text::Face) -> LineMetrics {
    let m = crate::text::line_metrics(face, 1.0);
    LineMetrics {
        ascent: m.ascent,
        descent: m.descent,
        leading: 0.0,
    }
}

/// - PingFang SC, TC and HK: the system font's ascent and descent below
///   the display optical size, 0.86 and 0.14 from it.
/// - Hiragino Sans: the system font's at every size.
/// - Apple SD Gothic Neo: 0.86 and 0.14 with a leading of 0.03 at every
///   size.
fn cjk_line_metrics(font: Cjk, size: f64) -> Option<LineMetrics> {
    let gothic = LineMetrics {
        ascent: 0.86,
        descent: 0.14,
        leading: 0.0,
    };
    Some(match font {
        Cjk::Sc | Cjk::Tc | Cjk::Hk if size >= crate::text::DISPLAY_SIZE => gothic,
        Cjk::Sc | Cjk::Tc | Cjk::Hk | Cjk::Jp => system_line_metrics(crate::text::Face::REGULAR),
        Cjk::Kr => LineMetrics {
            leading: 0.03,
            ..gothic
        },
    })
}

/// A line metric of a font in points: the stand-in metric where there is
/// one, else the face's own from font units.
fn line_metric(
    m: &mut dyn Machine,
    pick: impl FnOnce(&LineMetrics) -> f64,
    own: impl FnOnce(&ttf_parser::Face) -> f64,
) -> Result<()> {
    let Some(font) = font_of(m.x(0)) else {
        m.set_d(0, 0.0);
        return Ok(());
    };
    match stand_in_line_metrics(font.face, font.size) {
        Some(v) => {
            m.set_d(0, pick(&v) * font.size);
            Ok(())
        }
        None => metric(m, own),
    }
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn ret_f(m: &mut dyn Machine, v: f64) -> Result<()> {
    m.set_d(0, v);
    Ok(())
}

fn table_tags(t: &ttf_parser::Face) -> Vec<u32> {
    t.raw_face()
        .table_records
        .into_iter()
        .map(|r| r.tag.0)
        .collect()
}

fn table_data(i: usize, tag: u32) -> Option<Vec<u8>> {
    face(i)
        .with(|t| t.raw_face().table(Tag(tag)).map(|d| d.to_vec()))
        .flatten()
}

/// Glyph outlines as a path in points, y up.
struct Outline {
    path: PathData,
    t: Affine,
}

impl Outline {
    fn p(&self, x: f32, y: f32) -> Point {
        self.t.apply(Point {
            x: x as f64,
            y: y as f64,
        })
    }
}

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        let p = self.p(x, y);
        self.path.move_to(p);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.p(x, y);
        self.path.line_to(p);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, p) = (self.p(x1, y1), self.p(x, y));
        self.path.quad_to(a, p);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b, p) = (self.p(x1, y1), self.p(x2, y2), self.p(x, y));
        self.path.cubic_to(a, b, p);
    }
    fn close(&mut self) {
        self.path.close();
    }
}

/// Glyph `g`'s advance in face `i` at `size` points, at the face's
/// variation coordinates.
pub(crate) fn advance(i: usize, g: u16, size: f64) -> f64 {
    face(i)
        .with(|f| {
            let upem = f.units_per_em() as f64;
            f.glyph_hor_advance(GlyphId(g)).unwrap_or(0) as f64 * size / upem
        })
        .unwrap_or(0.0)
}

/// Glyph `g` of face `i` rasterised at `px` pixels per em, from its
/// outline at the face's variation coordinates and slant (which a font
/// file alone doesn't give), as fontdue lays out a rasterised glyph.
pub(crate) fn rasterize(i: usize, g: u16, px: f32) -> (fontdue::Metrics, Vec<u8>) {
    let upem = face(i).with(|f| f.units_per_em() as f64).unwrap_or(1000.0);
    let s = px as f64 / upem;
    let advance_width = advance(i, g, px as f64) as f32;
    let empty = fontdue::Metrics {
        advance_width,
        ..Default::default()
    };
    // Pixels, y down from the baseline.
    let Some(path) = outline(i, g, Affine([s, 0.0, 0.0, -s, 0.0, 0.0])) else {
        return (empty, Vec::new());
    };
    let mut pb = tiny_skia::PathBuilder::new();
    let f = |p: Point| (p.x as f32, p.y as f32);
    for el in &path.els {
        match *el {
            PathEl::MoveTo(p) => {
                let (x, y) = f(p);
                pb.move_to(x, y)
            }
            PathEl::LineTo(p) => {
                let (x, y) = f(p);
                pb.line_to(x, y)
            }
            PathEl::QuadTo(a, p) => {
                let ((ax, ay), (x, y)) = (f(a), f(p));
                pb.quad_to(ax, ay, x, y)
            }
            PathEl::CubicTo(a, b, p) => {
                let ((ax, ay), (bx, by), (x, y)) = (f(a), f(b), f(p));
                pb.cubic_to(ax, ay, bx, by, x, y)
            }
            PathEl::Close => pb.close(),
        }
    }
    let Some(path) = pb.finish() else {
        return (empty, Vec::new());
    };
    let b = path.bounds();
    let (x0, y0) = (b.left().floor(), b.top().floor());
    let (w, h) = (
        (b.right().ceil() - x0).max(1.0) as u32,
        (b.bottom().ceil() - y0).max(1.0) as u32,
    );
    let Some(mut mask) = tiny_skia::Mask::new(w, h) else {
        return (empty, Vec::new());
    };
    mask.fill_path(
        &path,
        tiny_skia::FillRule::Winding,
        true,
        tiny_skia::Transform::from_translate(-x0, -y0),
    );
    let metrics = fontdue::Metrics {
        xmin: x0 as i32,
        ymin: -(y0 as i32) - h as i32,
        width: w as usize,
        height: h as usize,
        advance_width,
        advance_height: 0.0,
        bounds: fontdue::OutlineBounds {
            xmin: b.left(),
            ymin: -b.bottom(),
            width: b.width(),
            height: b.height(),
        },
    };
    (metrics, mask.data().to_vec())
}

/// Glyph `g`'s outline through `t` (from font units).
fn outline(i: usize, g: u16, t: Affine) -> Option<PathData> {
    let info = face(i);
    let t = Affine([1.0, 0.0, info.slant, 1.0, 0.0, 0.0]).then(&t);
    info.with(|face| {
        let mut o = Outline {
            path: PathData::default(),
            t,
        };
        face.outline_glyph(GlyphId(g), &mut o).map(|_| o.path)
    })
    .flatten()
}

fn glyphs_arg(p: u64, n: usize) -> Vec<u16> {
    // SAFETY: the app passes `n` CGGlyphs.
    (0..n)
        .map(|i| unsafe { mem::read::<u16>(p + 2 * i as u64) })
        .collect()
}

/// `CTFontDrawGlyphs(font, glyphs, positions, count, context)`.
fn draw_glyphs(m: &mut dyn Machine) -> Result<()> {
    let (font, glyphs, positions, n, ctx) = (m.x(0), m.x(1), m.x(2), m.x(3) as usize, m.x(4));
    let Some(f) = font_of(font) else {
        return Ok(());
    };
    let glyphs = glyphs_arg(glyphs, n);
    let s = scale(&f);
    context::with(ctx, |d| {
        let ctm = d.ctm_affine();
        let text = d.text_matrix.unwrap_or(Affine::IDENTITY);
        if d.bitmap.is_none() {
            return;
        }
        for (k, &g) in glyphs.iter().enumerate() {
            // SAFETY: the app passes `count` CGPoints.
            let (x, y): (f64, f64) = unsafe {
                (
                    mem::read(positions + 16 * k as u64),
                    mem::read(positions + 16 * k as u64 + 8),
                )
            };
            // Font units, scaled, placed at the position, then through the
            // text matrix and the CTM.
            let t = Affine([s, 0.0, 0.0, s, x, y]).then(&text).then(&ctm);
            if let Some(p) = outline(f.face, g, t) {
                d.fill_output_path(p.els);
            }
        }
    });
    Ok(())
}

/// `CTFontCreateForString(font, string, range)`: a font that can draw
/// the range, falling back to other system faces.
/// `CTFontCreateForStringWithLanguage` passes a language in `x4`, which
/// picks the CJK font when it is Chinese, Japanese or Korean.
fn font_for_string(m: &mut dyn Machine) -> Result<()> {
    let (font, string, start, len) = (m.x(0), m.x(1), m.x(2) as usize, m.x(3) as usize);
    let Some(f) = font_of(font) else {
        return ret(m, 0);
    };
    let units: Vec<u16> = string_value(string)
        .map(|s| s.encode_utf16().collect())
        .unwrap_or_default();
    let end = start.saturating_add(len).min(units.len());
    let text = String::from_utf16_lossy(&units[start.min(end)..end]);
    // `CTFontCreateForStringWithLanguage` adds the language.
    let language = (m.x(4) != 0).then(|| string_value(m.x(4))).flatten();
    let face = face_for_text(f.face, &text, language.as_deref());
    ret(m, new_font(face, f.size))
}

/// `CTFontGetGlyphsForCharacters(font, characters, glyphs, count)`.
fn glyphs_for_characters(m: &mut dyn Machine) -> Result<()> {
    let (font, chars, out, n) = (m.x(0), m.x(1), m.x(2), m.x(3) as usize);
    let Some(f) = font_of(font) else {
        return ret(m, 0);
    };
    // SAFETY: the app passes `count` UniChars.
    let units: Vec<u16> = (0..n)
        .map(|i| unsafe { mem::read::<u16>(chars + 2 * i as u64) })
        .collect();
    let all = face(f.face)
        .with(|t| {
            let mut all = true;
            let mut i = 0;
            while i < n {
                let u = units[i];
                let (c, len) = if (0xd800..0xdc00).contains(&u)
                    && i + 1 < n
                    && (0xdc00..0xe000).contains(&units[i + 1])
                {
                    (
                        0x10000 + (((u as u32) - 0xd800) << 10) + (units[i + 1] as u32 - 0xdc00),
                        2,
                    )
                } else {
                    (u as u32, 1)
                };
                let g = char::from_u32(c)
                    .and_then(|c| t.glyph_index(c))
                    .map_or(0, |g| g.0);
                all &= g != 0;
                // SAFETY: the app passes room for `count` glyphs.
                unsafe {
                    mem::write(out + 2 * i as u64, g);
                    if len == 2 {
                        mem::write(out + 2 * (i + 1) as u64, 0u16);
                    }
                }
                i += len;
            }
            all
        })
        .unwrap_or(false);
    ret(m, all as u64)
}

fn bounding_rects(m: &mut dyn Machine) -> Result<()> {
    let (font, glyphs, out, n) = (m.x(0), m.x(2), m.x(3), m.x(4) as usize);
    let Some(f) = font_of(font) else {
        return ret_rect(m, Rect::default());
    };
    let s = scale(&f);
    let glyphs = glyphs_arg(glyphs, n);
    let rects: Vec<Rect> = face(f.face)
        .with(|t| {
            glyphs
                .iter()
                .map(|&g| match t.glyph_bounding_box(GlyphId(g)) {
                    Some(b) => Rect::new(
                        b.x_min as f64 * s,
                        b.y_min as f64 * s,
                        (b.x_max - b.x_min) as f64 * s,
                        (b.y_max - b.y_min) as f64 * s,
                    ),
                    None => Rect::default(),
                })
                .collect()
        })
        .unwrap_or_default();
    let mut total: Option<Rect> = None;
    for (i, r) in rects.iter().enumerate() {
        if out != 0 {
            let p = out + 32 * i as u64;
            // SAFETY: the app passes room for `count` CGRects.
            unsafe {
                mem::write(p, r.x);
                mem::write(p + 8, r.y);
                mem::write(p + 16, r.width);
                mem::write(p + 24, r.height);
            }
        }
        if r.width > 0.0 || r.height > 0.0 {
            total = Some(match total {
                None => *r,
                Some(u) => {
                    let (x0, y0) = (u.x.min(r.x), u.y.min(r.y));
                    Rect::new(
                        x0,
                        y0,
                        u.max_x().max(r.max_x()) - x0,
                        u.max_y().max(r.max_y()) - y0,
                    )
                }
            });
        }
    }
    ret_rect(m, total.unwrap_or_default())
}

fn advances(m: &mut dyn Machine) -> Result<()> {
    let (font, glyphs, out, n) = (m.x(0), m.x(2), m.x(3), m.x(4) as usize);
    let Some(f) = font_of(font) else {
        return ret_f(m, 0.0);
    };
    let s = scale(&f);
    let glyphs = glyphs_arg(glyphs, n);
    let adv: Vec<f64> = face(f.face)
        .with(|t| {
            glyphs
                .iter()
                .map(|&g| t.glyph_hor_advance(GlyphId(g)).unwrap_or(0) as f64 * s)
                .collect()
        })
        .unwrap_or_default();
    if out != 0 {
        for (i, a) in adv.iter().enumerate() {
            // SAFETY: the app passes room for `count` CGSizes.
            unsafe {
                mem::write(out + 16 * i as u64, *a);
                mem::write(out + 16 * i as u64 + 8, 0.0f64);
            }
        }
    }
    ret_f(m, adv.iter().sum())
}

fn copy_font(f: Font, size: f64, desc: Option<Desc>) -> Id {
    let size = if size > 0.0 { size } else { f.size };
    let face = match desc {
        Some(mut d) if d.weight.is_some() || d.bold || d.family.is_some() || d.name.is_some() => {
            if d.family.is_none() && d.name.is_none() {
                d.face = Some(f.face);
            }
            resolve(&d, false).unwrap_or(f.face)
        }
        _ => f.face,
    };
    new_font(face, size)
}

fn charset_of(i: usize) -> Vec<u32> {
    let mut v: Vec<u32> = face(i)
        .with(|t| {
            let mut v = Vec::new();
            if let Some(cmap) = t.tables().cmap {
                for sub in cmap.subtables {
                    if sub.is_unicode() {
                        sub.codepoints(|c| v.push(c));
                    }
                }
            }
            v
        })
        .unwrap_or_default();
    v.sort_unstable();
    v.dedup();
    v
}

/// `CFCharacterSetCreateBitmapRepresentation`: the BMP's 8192-byte bitmap,
/// then each non-empty supplementary plane as its number and its bitmap.
fn bitmap_representation(points: &[u32]) -> Vec<u8> {
    let mut planes: Vec<Option<Vec<u8>>> = vec![None; 17];
    for &c in points {
        let plane = (c >> 16) as usize;
        if plane > 16 {
            continue;
        }
        let b = planes[plane].get_or_insert_with(|| vec![0; 8192]);
        let low = (c & 0xffff) as usize;
        b[low >> 3] |= 1 << (low & 7);
    }
    let mut out = planes[0].take().unwrap_or_else(|| vec![0; 8192]);
    for (i, p) in planes.into_iter().enumerate().skip(1) {
        if let Some(p) = p {
            out.push(i as u8);
            out.extend(p);
        }
    }
    out
}

/// An array of raw values (not objects), as `CTFontCopyAvailableTables`
/// returns.
fn raw_array(values: &[u64]) -> Id {
    let obj = objc::create_instance(classes().raw_array);
    objc::payload(obj, |a: &mut collections::ArrayData| {
        a.items = values.to_vec()
    });
    obj
}

fn name_of(i: usize, key: &str) -> Option<String> {
    let f = face(i);
    Some(match key {
        "kCTFontFamilyNameKey" => f.family.clone(),
        "kCTFontStyleNameKey" | "kCTFontSubFamilyNameKey" => f.style.clone(),
        "kCTFontFullNameKey" => f.full.clone(),
        "kCTFontPostScriptNameKey" => f.postscript.clone(),
        _ => return None,
    })
}

fn font_name(m: &mut dyn Machine, pick: impl FnOnce(&FaceInfo) -> String) -> Result<()> {
    let v = font_of(m.x(0)).map_or(0, |f| foundation::new_string(&pick(&face(f.face))));
    ret(m, v)
}

fn symbolic_traits(i: usize) -> u32 {
    let f = face(i);
    (if f.weight >= 600.0 { BOLD } else { 0 }) | if f.italic { ITALIC } else { 0 }
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CTFontGetTypeID", |m| ret(m, cf::TYPE_CT_FONT)),
        ("_CTFontDescriptorGetTypeID", |m| {
            ret(m, cf::TYPE_CT_FONT_DESCRIPTOR)
        }),
        ("_CTFontCollectionGetTypeID", |m| {
            ret(m, cf::TYPE_CT_FONT_COLLECTION)
        }),
        ("_CGFontGetTypeID", |m| ret(m, cf::TYPE_CG_FONT)),
        ("_CFCharacterSetGetTypeID", |m| {
            ret(m, cf::TYPE_CHARACTER_SET)
        }),
        // Collections.
        ("_CTFontCollectionCreateFromAvailableFonts", |m| {
            let c = new_with(classes().collection, Collection);
            ret(m, c)
        }),
        ("_CTFontCollectionCreateMatchingFontDescriptors", |m| {
            let all = faces();
            let ds: Vec<Id> = (0..all.len())
                .filter(|&i| all[i].system)
                .map(descriptor_for_face)
                .collect();
            let a = collections::new_array_of(collection_classes().array, &ds);
            for d in ds {
                objc::release(m, d)?;
            }
            ret(m, a)
        }),
        // Descriptors.
        ("_CTFontDescriptorCreateWithAttributes", |m| {
            let d = parse_attributes(m.x(0));
            ret(m, new_descriptor(d))
        }),
        ("_CTFontDescriptorCreateWithNameAndSize", |m| {
            let (name, size) = (string_value(m.x(0)), m.d(0));
            let d = Desc {
                name,
                size: (size > 0.0).then_some(size),
                ..Default::default()
            };
            ret(m, new_descriptor(d))
        }),
        ("_CTFontDescriptorCreateCopyWithAttributes", |m| {
            let mut d = desc_of(m.x(0)).unwrap_or_default();
            let extra = parse_attributes(m.x(1));
            if extra.family.is_some() {
                d.face = None;
                d.family = extra.family;
            }
            d.weight = extra.weight.or(d.weight);
            d.size = extra.size.or(d.size);
            ret(m, new_descriptor(d))
        }),
        ("_CTFontDescriptorCopyAttribute", |m| {
            let (d, key) = (
                desc_of(m.x(0)).unwrap_or_default(),
                string_value(m.x(1)).unwrap_or_default(),
            );
            let v = descriptor_attribute(m, &d, &key)?;
            ret(m, v)
        }),
        ("_CTFontDescriptorCopyAttributes", |m| {
            let d = desc_of(m.x(0)).unwrap_or_default();
            let mut entries = Vec::new();
            for key in [FAMILY, STYLE, NAME, TRAITS] {
                let v = descriptor_attribute(m, &d, key)?;
                if v != 0 {
                    entries.push((foundation::string(key), objc::autorelease(v)));
                }
            }
            let dict =
                collections::new_dictionary_of(m, collection_classes().dictionary, &entries)?;
            ret(m, dict)
        }),
        ("_CTFontDescriptorCreateMatchingFontDescriptor", |m| {
            let d = desc_of(m.x(0)).unwrap_or_default();
            let v = resolve(&d, false).map_or(0, descriptor_for_face);
            ret(m, v)
        }),
        ("_CTFontDescriptorCreateMatchingFontDescriptors", |m| {
            let d = desc_of(m.x(0)).unwrap_or_default();
            let all = faces();
            let matches: Vec<usize> = if let Some(i) = d.face {
                vec![i]
            } else if let Some(f) = &d.family {
                family_faces(f)
            } else if d.name.is_some() {
                resolve(&d, false).into_iter().collect()
            } else {
                (0..all.len()).filter(|&i| all[i].system).collect()
            };
            if matches.is_empty() {
                return ret(m, 0);
            }
            let ds: Vec<Id> = matches.into_iter().map(descriptor_for_face).collect();
            let a = collections::new_array_of(collection_classes().array, &ds);
            for d in ds {
                objc::release(m, d)?;
            }
            ret(m, a)
        }),
        ("_CTFontManagerCreateFontDescriptorFromData", |m| {
            let bytes = {
                let o = m.x(0);
                nsdata::bytes(m, o)?
            };
            match FaceInfo::new(Cow::Owned(bytes), false) {
                Some(info) => {
                    let i = add_face(info);
                    ret(m, descriptor_for_face(i))
                }
                None => ret(m, 0),
            }
        }),
        ("_CTFontManagerCreateFontDescriptorsFromData", |m| {
            let bytes = {
                let o = m.x(0);
                nsdata::bytes(m, o)?
            };
            match FaceInfo::new(Cow::Owned(bytes), false) {
                Some(info) => {
                    let d = descriptor_for_face(add_face(info));
                    let a = collections::new_array_of(collection_classes().array, &[d]);
                    objc::release(m, d)?;
                    ret(m, a)
                }
                None => ret(m, 0),
            }
        }),
        ("_CTFontManagerRegisterGraphicsFont", |m| ret(m, 1)),
        ("_CTFontManagerRegisterFontsForURL", |m| ret(m, 1)),
        // Fonts.
        ("_CTFontCreateWithFontDescriptor", |m| {
            let (d, size) = (desc_of(m.x(0)).unwrap_or_default(), m.d(0));
            let size = if size > 0.0 {
                size
            } else {
                d.size.unwrap_or(12.0)
            };
            let i = resolve(&d, true).unwrap_or(0);
            ret(m, new_font(i, size))
        }),
        ("_CTFontCreateWithFontDescriptorAndOptions", |m| {
            let (d, size) = (desc_of(m.x(0)).unwrap_or_default(), m.d(0));
            let size = if size > 0.0 {
                size
            } else {
                d.size.unwrap_or(12.0)
            };
            let i = resolve(&d, true).unwrap_or(0);
            ret(m, new_font(i, size))
        }),
        ("_CTFontCreateWithName", |m| {
            let (name, size) = (string_value(m.x(0)), m.d(0));
            let d = Desc {
                name: name.clone(),
                family: name,
                ..Default::default()
            };
            let i = resolve(&d, true).unwrap_or(0);
            ret(m, new_font(i, size))
        }),
        ("_CTFontCreateWithGraphicsFont", |m| {
            let (g, size) = (m.x(0), m.d(0));
            let i = objc::try_payload(g, |g: &mut GraphicsFont| g.0).unwrap_or(0);
            ret(m, new_font(i, size))
        }),
        ("_CTFontCreateUIFontForLanguage", |m| {
            let size = m.d(0);
            let size = if size > 0.0 { size } else { 13.0 };
            // uiType 2 (kCTFontUIFontEmphasizedSystem) is bold.
            let bold = matches!(m.x(0), 2 | 4 | 10 | 20);
            let family = if size >= crate::text::DISPLAY_SIZE {
                "Inter Display"
            } else {
                "Inter"
            };
            let i = nearest(
                &family_faces(family),
                if bold { 700.0 } else { 400.0 },
                false,
            )
            .unwrap_or(0);
            ret(m, new_font(i, size))
        }),
        ("_CTFontCreateCopyWithAttributes", |m| {
            let (font, size, desc) = (m.x(0), m.d(0), m.x(2));
            let v = font_of(font).map_or(0, |f| copy_font(f, size, desc_of(desc)));
            ret(m, v)
        }),
        ("_CTFontCreateCopyWithSymbolicTraits", |m| {
            let (font, size, value, mask) = (m.x(0), m.d(0), m.x(2) as u32, m.x(3) as u32);
            let v = font_of(font).map_or(0, |f| {
                let want = value & mask;
                let d = Desc {
                    face: Some(f.face),
                    bold: want & BOLD != 0,
                    italic: want & ITALIC != 0,
                    weight: (mask & BOLD != 0).then_some(if want & BOLD != 0 {
                        700.0
                    } else {
                        400.0
                    }),
                    ..Default::default()
                };
                copy_font(f, size, Some(d))
            });
            ret(m, v)
        }),
        ("_CTFontCreateCopyWithFamily", |m| {
            let (font, size, family) = (m.x(0), m.d(0), string_value(m.x(3)));
            let v = font_of(font).map_or(0, |f| {
                let d = Desc {
                    family,
                    weight: Some(face(f.face).weight),
                    ..Default::default()
                };
                copy_font(f, size, Some(d))
            });
            ret(m, v)
        }),
        ("_CTFontCreateForString", |m| {
            m.set_x(4, 0);
            font_for_string(m)
        }),
        ("_CTFontCreateForStringWithLanguage", font_for_string),
        ("_CTFontCopyFontDescriptor", |m| {
            let v = font_of(m.x(0)).map_or(0, |f| {
                new_descriptor(Desc {
                    face: Some(f.face),
                    size: Some(f.size),
                    ..Default::default()
                })
            });
            ret(m, v)
        }),
        ("_CTFontCopyAttribute", |m| {
            let (font, key) = (font_of(m.x(0)), string_value(m.x(1)).unwrap_or_default());
            let v = match font {
                Some(f) => face_attribute(m, f.face, &key, Some(f.size))?,
                None => 0,
            };
            ret(m, v)
        }),
        ("_CTFontCopyFamilyName", |m| {
            font_name(m, |f| f.family.clone())
        }),
        ("_CTFontCopyPostScriptName", |m| {
            font_name(m, |f| f.postscript.clone())
        }),
        ("_CTFontCopyFullName", |m| font_name(m, |f| f.full.clone())),
        ("_CTFontCopyDisplayName", |m| {
            font_name(m, |f| f.full.clone())
        }),
        ("_CTFontCopyName", |m| {
            let (font, key) = (font_of(m.x(0)), string_value(m.x(1)).unwrap_or_default());
            let v = font
                .and_then(|f| name_of(f.face, &key))
                .map_or(0, |s| foundation::new_string(&s));
            ret(m, v)
        }),
        ("_CTFontCopyLocalizedName", |m| {
            let (font, key, lang) = (
                font_of(m.x(0)),
                string_value(m.x(1)).unwrap_or_default(),
                m.x(2),
            );
            let v = font
                .and_then(|f| name_of(f.face, &key))
                .map_or(0, |s| foundation::new_string(&s));
            if lang != 0 {
                // SAFETY: the app passes a CFStringRef to fill.
                unsafe {
                    mem::write(
                        lang,
                        if v != 0 {
                            foundation::new_string("en")
                        } else {
                            0
                        },
                    )
                };
            }
            ret(m, v)
        }),
        ("_CTFontCopyTable", |m| {
            let (font, tag) = (font_of(m.x(0)), m.x(1) as u32);
            let v = font
                .and_then(|f| table_data(f.face, tag))
                .map_or(0, |d| nsdata::new_data(&d));
            ret(m, v)
        }),
        ("_CTFontCopyAvailableTables", |m| {
            let v = font_of(m.x(0)).map_or(0, |f| {
                let tags = face(f.face).with(table_tags).unwrap_or_default();
                raw_array(&tags.into_iter().map(u64::from).collect::<Vec<_>>())
            });
            ret(m, v)
        }),
        ("_CTFontCopyVariation", |m| ret(m, 0)),
        ("_CTFontCopyVariationAxes", |m| ret(m, 0)),
        ("_CTFontCopyFeatures", |m| ret(m, 0)),
        ("_CTFontCopyCharacterSet", |m| {
            let v = font_of(m.x(0)).map_or(0, |f| {
                new_with(classes().charset, CharSet(charset_of(f.face)))
            });
            ret(m, v)
        }),
        ("_CFCharacterSetCreateBitmapRepresentation", |m| {
            let set = m.x(1);
            let v = objc::try_payload(set, |c: &mut CharSet| bitmap_representation(&c.0))
                .map_or(0, |b| nsdata::new_data(&b));
            ret(m, v)
        }),
        ("_CFCharacterSetIsLongCharacterMember", |m| {
            let (set, c) = (m.x(0), m.x(1) as u32);
            let v = objc::try_payload(set, |s: &mut CharSet| s.0.binary_search(&c).is_ok())
                .unwrap_or(false);
            ret(m, v as u64)
        }),
        ("_CFCharacterSetIsCharacterMember", |m| {
            let (set, c) = (m.x(0), m.x(1) as u16 as u32);
            let v = objc::try_payload(set, |s: &mut CharSet| s.0.binary_search(&c).is_ok())
                .unwrap_or(false);
            ret(m, v as u64)
        }),
        ("_CTFontCopyGraphicsFont", |m| {
            let (font, attrs) = (font_of(m.x(0)), m.x(1));
            if attrs != 0 {
                // SAFETY: the app passes a CTFontDescriptorRef to fill.
                unsafe { mem::write(attrs, 0u64) };
            }
            let v = font.map_or(0, |f| {
                new_with(classes().graphics_font, GraphicsFont(f.face))
            });
            ret(m, v)
        }),
        ("_CGFontCopyTableForTag", |m| {
            let (g, tag) = (m.x(0), m.x(1) as u32);
            let v = objc::try_payload(g, |g: &mut GraphicsFont| g.0)
                .and_then(|i| table_data(i, tag))
                .map_or(0, |d| nsdata::new_data(&d));
            ret(m, v)
        }),
        ("_CGFontCopyTableTags", |m| {
            let g = m.x(0);
            let v = objc::try_payload(g, |g: &mut GraphicsFont| g.0).map_or(0, |i| {
                let tags = face(i).with(table_tags).unwrap_or_default();
                raw_array(&tags.into_iter().map(u64::from).collect::<Vec<_>>())
            });
            ret(m, v)
        }),
        ("_CGFontGetUnitsPerEm", |m| {
            let g = m.x(0);
            let v = objc::try_payload(g, |g: &mut GraphicsFont| g.0)
                .and_then(|i| face(i).with(|t| t.units_per_em()))
                .unwrap_or(1000);
            ret(m, v as u64)
        }),
        ("_CGFontRetain", |m| {
            let v = objc::retain(m.x(0));
            ret(m, v)
        }),
        ("_CGFontRelease", |m| {
            let g = m.x(0);
            if g != 0 {
                objc::release(m, g)?;
            }
            Ok(())
        }),
        // Metrics.
        ("_CTFontGetSize", |m| {
            let v = font_of(m.x(0)).map_or(0.0, |f| f.size);
            ret_f(m, v)
        }),
        ("_CTFontGetMatrix", |m| {
            let out = m.x(8);
            for (i, v) in Affine::IDENTITY.0.iter().enumerate() {
                // SAFETY: a CGAffineTransform returned through x8.
                unsafe { mem::write(out + 8 * i as u64, *v) };
            }
            Ok(())
        }),
        ("_CTFontGetAscent", |m| {
            line_metric(m, |v| v.ascent, |t| t.ascender() as f64)
        }),
        ("_CTFontGetDescent", |m| {
            line_metric(m, |v| v.descent, |t| -(t.descender() as f64))
        }),
        ("_CTFontGetLeading", |m| {
            line_metric(m, |v| v.leading, |t| t.line_gap() as f64)
        }),
        ("_CTFontGetCapHeight", |m| {
            metric(m, |t| {
                t.capital_height()
                    .map_or(t.ascender() as f64 * 0.7, |v| v as f64)
            })
        }),
        ("_CTFontGetXHeight", |m| {
            metric(m, |t| {
                t.x_height().map_or(t.ascender() as f64 * 0.5, |v| v as f64)
            })
        }),
        ("_CTFontGetUnderlinePosition", |m| {
            metric(m, |t| {
                t.underline_metrics()
                    .map_or(-(t.units_per_em() as f64) * 0.1, |u| u.position as f64)
            })
        }),
        ("_CTFontGetUnderlineThickness", |m| {
            metric(m, |t| {
                t.underline_metrics()
                    .map_or(t.units_per_em() as f64 * 0.05, |u| u.thickness as f64)
            })
        }),
        ("_CTFontGetSlantAngle", |m| {
            let v = font_of(m.x(0))
                .and_then(|f| face(f.face).with(|t| t.italic_angle() as f64))
                .unwrap_or(0.0);
            ret_f(m, v)
        }),
        ("_CTFontGetUnitsPerEm", |m| {
            let v = font_of(m.x(0))
                .and_then(|f| face(f.face).with(|t| t.units_per_em()))
                .unwrap_or(1000);
            ret(m, v as u64)
        }),
        ("_CTFontGetGlyphCount", |m| {
            let v = font_of(m.x(0))
                .and_then(|f| face(f.face).with(|t| t.number_of_glyphs()))
                .unwrap_or(0);
            ret(m, v as u64)
        }),
        ("_CTFontGetBoundingBox", |m| {
            let r = font_of(m.x(0))
                .and_then(|f| {
                    let s = scale(&f);
                    face(f.face).with(|t| {
                        let b = t.global_bounding_box();
                        Rect::new(
                            b.x_min as f64 * s,
                            b.y_min as f64 * s,
                            (b.x_max - b.x_min) as f64 * s,
                            (b.y_max - b.y_min) as f64 * s,
                        )
                    })
                })
                .unwrap_or_default();
            ret_rect(m, r)
        }),
        ("_CTFontGetSymbolicTraits", |m| {
            let obj = m.x(0);
            // A UIFont (toll-free bridged on iOS) keeps its own traits.
            let v = match crate::uikit::style::font_data(obj) {
                Some(f) => f.traits,
                None => font_of(obj).map_or(0, |f| symbolic_traits(f.face)),
            };
            ret(m, v as u64)
        }),
        ("_CTFontCopyTraits", |m| {
            let v = match font_of(m.x(0)) {
                Some(f) => face_attribute(m, f.face, TRAITS, None)?,
                None => 0,
            };
            ret(m, v)
        }),
        ("_CTFontGetGlyphsForCharacters", glyphs_for_characters),
        ("_CTFontGetAdvancesForGlyphs", advances),
        ("_CTFontGetBoundingRectsForGlyphs", bounding_rects),
        ("_CTFontGetVerticalTranslationsForGlyphs", |m| {
            let (out, n) = (m.x(3), m.x(4));
            for i in 0..n {
                // SAFETY: the app passes room for `count` CGSizes.
                unsafe {
                    mem::write(out + 16 * i, 0.0f64);
                    mem::write(out + 16 * i + 8, 0.0f64);
                }
            }
            Ok(())
        }),
        ("_CTFontCreatePathForGlyph", |m| {
            let (font, g, matrix) = (font_of(m.x(0)), m.x(1) as u16, m.x(2));
            let v = font.map_or(0, |f| {
                let s = scale(&f);
                let t = Affine([s, 0.0, 0.0, s, 0.0, 0.0]).then(&Affine::at(matrix));
                match outline(f.face, g, t) {
                    Some(p) => cgpath::new(p),
                    // An empty glyph has an empty path.
                    None => cgpath::new(PathData::default()),
                }
            });
            ret(m, v)
        }),
        ("_CTFontDrawGlyphs", draw_glyphs),
    ]
}

pub(crate) fn setup(nsobject: Class) {
    let font = objc::define_class("_CeriseCTFont", Some(nsobject), true);
    let descriptor = objc::define_class("_CeriseCTFontDescriptor", Some(nsobject), true);
    let collection = objc::define_class("_CeriseCTFontCollection", Some(nsobject), true);
    let graphics_font = objc::define_class("_CeriseCGFont", Some(nsobject), true);
    let charset = objc::define_class("_CeriseCFCharacterSet", Some(nsobject), true);
    let array = collection_classes().array;
    let raw_array = objc::define_class("_CeriseCFRawArray", Some(array), true);
    // Its items aren't objects: drop them before NSArray releases them.
    objc::add_method(raw_array, "dealloc", |m| {
        let this = m.x(0);
        objc::try_payload(this, |a: &mut collections::ArrayData| a.items.clear());
        let array = collection_classes().array;
        objc::send_super(m, this, array, "dealloc", &[], &[])?;
        Ok(())
    });
    // Fonts compare equal when they are the same face at the same size, as
    // Skia's typeface cache expects.
    objc::add_method(font, "isEqual:", |m| {
        let (a, b) = (font_of(m.x(0)), font_of(m.x(2)));
        let v = matches!((a, b), (Some(a), Some(b)) if a.face == b.face && a.size == b.size);
        ret(m, v as u64)
    });
    objc::add_method(font, "hash", |m| {
        let v = font_of(m.x(0)).map_or(0, |f| f.face as u64 * 1_000_003 + f.size.to_bits());
        ret(m, v)
    });
    objc::add_method(descriptor, "isEqual:", |m| {
        let (a, b) = (desc_of(m.x(0)), desc_of(m.x(2)));
        let v = match (a, b) {
            (Some(a), Some(b)) => a.face.is_some() && a.face == b.face,
            _ => false,
        };
        let same = m.x(0) == m.x(2);
        ret(m, (v || same) as u64)
    });
    objc::add_method(descriptor, "hash", |m| {
        let v = desc_of(m.x(0))
            .and_then(|d| d.face)
            .map_or(m.x(0), |i| i as u64);
        ret(m, v)
    });
    CLASSES.with(|c| {
        c.set(Some(Classes {
            font,
            descriptor,
            collection,
            graphics_font,
            charset,
            raw_array,
        }))
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn languages_pick_cjk_regions() {
        use super::region_for_language as r;
        assert_eq!(r("zh-Hans-CN"), Some("SC"));
        assert_eq!(r("zh-Hant-TW"), Some("TC"));
        assert_eq!(r("zh-Hant-HK"), Some("HK"));
        assert_eq!(r("zh-HK"), Some("HK"));
        assert_eq!(r("zh_TW"), Some("TC"));
        assert_eq!(r("ja-JP"), Some("JP"));
        assert_eq!(r("ko"), Some("KR"));
        assert_eq!(r("en-AU"), None);
        assert_eq!(super::cjk_region("Noto Sans JP"), Some("JP"));
        assert_eq!(super::cjk_region("Inter"), None);
    }

    #[test]
    fn ios_cjk_families_have_stand_ins() {
        use super::cjk_alias as a;
        assert_eq!(a("PingFang SC"), Some(("Noto Sans SC", None)));
        assert_eq!(
            a("PingFangTC-Semibold"),
            Some(("Noto Sans TC", Some(600.0)))
        );
        assert_eq!(a("HiraginoSans-W6"), Some(("Noto Sans JP", Some(600.0))));
        assert_eq!(a("Apple SD Gothic Neo"), Some(("Noto Sans KR", None)));
        assert_eq!(a("Helvetica"), None);
    }

    use super::*;

    #[test]
    fn bundled_faces_report_the_system_font_line_metrics() {
        let all = faces();
        let inter = family_faces(".AppleSystemUIFont")[0];
        assert_eq!(all[inter].family, "Inter");
        let m = stand_in_line_metrics(inter, 17.0).unwrap();
        // San Francisco's, not Inter's own 0.9688 ascender.
        assert!((m.ascent - 0.9522).abs() < 1e-4);
        assert!((m.descent - 0.2412).abs() < 1e-4);
        assert_eq!(m.leading, 0.0);
    }

    #[test]
    fn cjk_noto_reports_ios_line_metrics() {
        let sc = |size| cjk_line_metrics(Cjk::of_family("Noto Sans SC").unwrap(), size).unwrap();
        assert!((sc(17.0).ascent - 0.9522).abs() < 1e-4);
        assert!((sc(17.0).descent - 0.2412).abs() < 1e-4);
        assert_eq!((sc(20.0).ascent, sc(20.0).descent), (0.86, 0.14));
        assert_eq!(
            cjk_line_metrics(Cjk::of_family("Noto Sans CJK TC").unwrap(), 34.0),
            Some(sc(20.0))
        );
        let jp = cjk_line_metrics(Cjk::Jp, 34.0).unwrap();
        assert!((jp.ascent - 0.9522).abs() < 1e-4);
        let kr = cjk_line_metrics(Cjk::Kr, 17.0).unwrap();
        assert_eq!((kr.ascent, kr.descent, kr.leading), (0.86, 0.14, 0.03));
        assert_eq!(Cjk::of_family("Noto Sans Thai"), None);
        assert_eq!(Cjk::of_family("Roboto"), None);
    }

    #[test]
    fn han_follows_the_first_cjk_language() {
        let first = |text: Option<&str>, l: &[&str]| {
            regions_for(text, &l.iter().map(|s| s.to_string()).collect::<Vec<_>>())[0]
        };
        assert_eq!(first(None, &["en-US"]), "SC");
        assert_eq!(first(None, &["zh-Hans-CN"]), "SC");
        assert_eq!(first(None, &["zh-Hant-TW"]), "TC");
        assert_eq!(first(None, &["zh-HK"]), "HK");
        assert_eq!(first(None, &["zh-Hant-HK"]), "HK");
        assert_eq!(first(None, &["en", "ja"]), "JP");
        assert_eq!(first(None, &["fr", "zh-Hant", "ja"]), "TC");
        assert_eq!(first(None, &["ko-KR"]), "KR");
        // A CJK text language wins; any other is ignored.
        assert_eq!(first(Some("ja"), &["zh-Hant"]), "JP");
        assert_eq!(first(Some("fr"), &["zh-Hant"]), "TC");
        assert_eq!(regions_for(None, &[]), ["SC", "TC", "HK", "JP", "KR"]);
    }

    #[test]
    fn weights_map_both_ways() {
        assert_eq!(weight_trait(400.0), 0.0);
        assert_eq!(weight_trait(700.0), 0.4);
        assert_eq!(css_weight(0.4), 700.0);
        assert_eq!(css_weight(weight_trait(550.0)).round(), 550.0);
    }

    #[test]
    fn system_names_resolve_to_inter() {
        assert!(is_system_alias(".AppleSystemUIFont"));
        assert!(is_system_alias("CupertinoSystemDisplay"));
        assert!(!is_system_alias("Roboto"));
        let all = faces();
        let text = family_faces(".AppleSystemUIFont");
        // Four weights, upright and italic.
        assert_eq!(text.len(), 8);
        assert!(text.iter().all(|&i| all[i].family == "Inter"));
        assert_eq!(text.iter().filter(|&&i| all[i].italic).count(), 4);
        let bold = nearest(&text, 700.0, false).unwrap();
        assert_eq!(all[bold].weight, 700.0);
        assert!(!all[bold].italic);
        let italic = nearest(&text, 400.0, true).unwrap();
        assert!(all[italic].italic);
        assert!(family_faces("Roboto").is_empty());
        // Regular and bold, and slanted italics of both, since the
        // monospaced font has no italic of its own.
        let mono = family_faces("Menlo");
        assert_eq!(mono.len(), 4);
        assert!(mono.iter().all(|&i| all[i].family == "DejaVu Sans Mono"));
        let slanted = nearest(&mono, 400.0, true).unwrap();
        assert!(all[slanted].italic && all[slanted].slant > 0.0);
        assert_eq!(family_faces(".AppleSystemUIFontMonospaced"), mono);
    }

    #[test]
    fn character_set_bitmaps_have_planes() {
        let b = bitmap_representation(&[0x41, 0x1f600]);
        assert_eq!(b.len(), 8192 + 1 + 8192);
        assert_eq!(b[0x41 >> 3], 1 << (0x41 & 7));
        assert_eq!(b[8192], 1);
        assert_eq!(b[8193 + (0xf600 >> 3)], 1 << (0xf600 & 7));
    }

    #[test]
    fn faces_have_tables_and_outlines() {
        let i = family_faces("Inter")[0];
        assert!(table_data(i, u32::from_be_bytes(*b"cmap")).is_some());
        let g = face(i).with(|t| t.glyph_index('A').unwrap().0).unwrap();
        let p = outline(i, g, Affine::IDENTITY).unwrap();
        assert!(!p.els.is_empty());
        assert!(!charset_of(i).is_empty());
    }
}
