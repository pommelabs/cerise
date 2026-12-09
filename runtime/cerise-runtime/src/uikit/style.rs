//! `UIColor`, `UIFont` and `UIScreen`.

use cerise_abi::{HostFn, Machine, Result};

use super::{ret, ret_f, ret_rect};
use crate::env;
use crate::foundation;
use crate::graphics::{Color, Rect};
use crate::objc::{self, Class, Id, Payload};
use crate::text::Face;

/// `UIFontWeightRegular` and `UIFontWeightBold`.
pub const WEIGHT_REGULAR: f64 = 0.0;
pub const WEIGHT_BOLD: f64 = 0.4;
/// The size `UILabel` uses when no font is set.
pub const DEFAULT_FONT_SIZE: f64 = 17.0;

#[derive(Default)]
pub struct ColorData(pub Color);

impl Payload for ColorData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
pub struct FontData {
    pub size: f64,
    pub weight: f64,
    /// `UIFontDescriptorSymbolicTraits`.
    pub traits: u32,
    pub design: Design,
}

/// `UIFontDescriptorSystemDesign`.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Design {
    #[default]
    Default,
    Rounded,
    Serif,
    Monospaced,
}

/// `UIFontDescriptorTraitItalic` and `...Bold`.
pub const TRAIT_ITALIC: u32 = 1 << 0;
pub const TRAIT_BOLD: u32 = 1 << 1;
pub const TRAIT_MONOSPACE: u32 = 1 << 10;

impl Payload for FontData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Clone, Copy)]
struct Classes {
    color: Class,
    font: Class,
    screen: Class,
}

crate::process_local! {
    static CLASSES: crate::process::Cell<Option<Classes>> = const { crate::process::Cell::new(None) };
}

fn classes() -> Classes {
    CLASSES.with(|c| c.get()).expect("UIKit not set up")
}

/// The colour of a `UIColor`, if `obj` is one.
pub fn color_value(obj: Id) -> Option<Color> {
    objc::try_payload(obj, |c: &mut ColorData| c.0)
}

/// Sets the colour of a `UIColor` being initialised.
pub(crate) fn set_color(obj: Id, c: Color) {
    objc::payload(obj, |d: &mut ColorData| d.0 = c);
}

/// Makes a `UIColor` with a retain count of one.
pub fn new_color(c: Color) -> Id {
    let obj = objc::create_instance(classes().color);
    objc::payload(obj, |d: &mut ColorData| d.0 = c);
    obj
}

/// The face a font draws with: its weight at its optical size, italic or
/// monospaced. The rounded and serif designs draw in the default design.
pub fn face_of(f: &FontData) -> Face {
    let weight = if f.traits & TRAIT_BOLD != 0 {
        crate::text::Weight::Bold
    } else {
        crate::text::Weight::for_value(f.weight)
    };
    if f.design == Design::Monospaced {
        Face::mono(weight)
    } else if f.traits & TRAIT_ITALIC != 0 {
        Face::italic(weight)
    } else {
        Face::system(weight, f.size)
    }
}

/// Menlo's faces, by PostScript name: the monospaced font stands in.
const MENLO: [(&str, f64, u32); 4] = [
    ("Menlo-Regular", WEIGHT_REGULAR, 0),
    ("Menlo-Bold", WEIGHT_BOLD, TRAIT_BOLD),
    ("Menlo-Italic", WEIGHT_REGULAR, TRAIT_ITALIC),
    ("Menlo-BoldItalic", WEIGHT_BOLD, TRAIT_BOLD | TRAIT_ITALIC),
];

/// Font face and size of a `UIFont`.
pub fn font_value(obj: Id) -> Option<(Face, f64)> {
    objc::try_payload(obj, |f: &mut FontData| (face_of(f), f.size))
}

pub fn new_font(size: f64, weight: f64) -> Id {
    new_font_with(FontData {
        size,
        weight,
        ..FontData::default()
    })
}

pub fn new_font_with(data: FontData) -> Id {
    let obj = objc::create_instance(classes().font);
    objc::payload(obj, |f: &mut FontData| *f = data);
    obj
}

/// The full description of a `UIFont`.
pub fn font_data(obj: Id) -> Option<FontData> {
    objc::try_payload(obj, |f: &mut FontData| *f)
}

/// The main screen object.
pub fn main_screen() -> Id {
    crate::process_local! {
        static SCREEN: crate::process::Cell<u64> = const { crate::process::Cell::new(0) };
    }
    SCREEN.with(|s| {
        if s.get() == 0 {
            s.set(objc::create_instance(classes().screen));
        }
        s.get()
    })
}

pub fn screen_bounds() -> Rect {
    let d = env::device();
    Rect::new(0.0, 0.0, d.width, d.height)
}

fn color_with_rgba(m: &mut dyn Machine) -> Result<()> {
    let c = Color::rgba(m.d(0), m.d(1), m.d(2), m.d(3));
    ret(m, objc::autorelease(new_color(c)))
}

/// `+colorNamed:` and `+colorNamed:inBundle:compatibleWithTraitCollection:`:
/// a colour from the main bundle's asset catalog (or the given bundle's),
/// or nil.
fn color_named(m: &mut dyn Machine) -> Result<()> {
    let (name, bundle) = (m.x(2), m.x(3));
    let name = foundation::string_value(name).unwrap_or_default();
    let in_bundle = objc::sel_name(m.x(1)).contains("inBundle");
    let dir = if in_bundle && bundle != 0 {
        let p = objc::send(m, bundle, "bundlePath", &[])?;
        foundation::string_value(p).map(std::path::PathBuf::from)
    } else {
        None
    };
    match crate::assets::color_in(dir.as_deref(), &name) {
        Some(c) => ret(m, objc::autorelease(new_color(c))),
        None => ret(m, 0),
    }
}

fn color_with_white(m: &mut dyn Machine) -> Result<()> {
    let (w, a) = (m.d(0), m.d(1));
    ret(m, objc::autorelease(new_color(Color::rgba(w, w, w, a))))
}

fn color_init_rgba(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let c = Color::rgba(m.d(0), m.d(1), m.d(2), m.d(3));
    objc::payload(obj, |d: &mut ColorData| d.0 = c);
    ret(m, obj)
}

/// `initWithPatternImage:`: a colour that tiles `image`. Where a single
/// colour is needed it is the image's average.
fn color_init_pattern(m: &mut dyn Machine) -> Result<()> {
    let (obj, img) = (m.x(0), m.x(2));
    foundation::props::set_object(m, obj, "_patternImage", img)?;
    let c = super::image::average_color(img).unwrap_or(Color::rgba(0.0, 0.0, 0.0, 0.0));
    objc::payload(obj, |d: &mut ColorData| d.0 = c);
    ret(m, obj)
}

/// The image a pattern colour tiles, if `obj` is one.
pub(crate) fn pattern_image(obj: Id) -> Option<Id> {
    color_value(obj)?;
    let img = foundation::props::get(obj, "_patternImage");
    (img != 0).then_some(img)
}

fn named(c: Color) -> impl Fn(&mut dyn Machine) -> Result<()> {
    move |m| ret(m, objc::autorelease(new_color(c)))
}

fn font_system(m: &mut dyn Machine) -> Result<()> {
    let size = m.d(0);
    ret(m, objc::autorelease(new_font(size, WEIGHT_REGULAR)))
}

fn font_bold_system(m: &mut dyn Machine) -> Result<()> {
    let size = m.d(0);
    ret(m, objc::autorelease(new_font(size, WEIGHT_BOLD)))
}

fn font_system_weight(m: &mut dyn Machine) -> Result<()> {
    let (size, weight) = (m.d(0), m.d(1));
    ret(m, objc::autorelease(new_font(size, weight)))
}

fn font_with_name(m: &mut dyn Machine) -> Result<()> {
    // Only the system font ships so far; iOS returns nil for unknown names.
    let name = foundation::string_value(m.x(2)).unwrap_or_default();
    let size = m.d(0);
    let menlo = |weight, traits| {
        objc::autorelease(new_font_with(FontData {
            size,
            weight,
            traits: traits | TRAIT_MONOSPACE,
            design: Design::Monospaced,
        }))
    };
    let font = match name.as_str() {
        "Inter" | "Inter-Regular" => objc::autorelease(new_font(size, WEIGHT_REGULAR)),
        "Inter-Bold" => objc::autorelease(new_font(size, WEIGHT_BOLD)),
        "Menlo" => menlo(WEIGHT_REGULAR, 0),
        n => MENLO
            .iter()
            .find(|(m, _, _)| *m == n)
            .map_or(0, |&(_, w, t)| menlo(w, t)),
    };
    ret(m, font)
}

fn font_point_size(m: &mut dyn Machine) -> Result<()> {
    let size = objc::try_payload(m.x(0), |f: &mut FontData| f.size).unwrap_or(0.0);
    ret_f(m, size)
}

fn immutable_copy(m: &mut dyn Machine) -> Result<()> {
    let v = objc::retain(m.x(0));
    ret(m, v)
}

fn screen_main(m: &mut dyn Machine) -> Result<()> {
    ret(m, main_screen())
}

fn screen_bounds_imp(m: &mut dyn Machine) -> Result<()> {
    ret_rect(m, screen_bounds())
}

fn screen_scale(m: &mut dyn Machine) -> Result<()> {
    ret_f(m, env::device().scale)
}

fn add_named_color(cls: Class, sel: &'static str, c: Color) {
    // Host functions are plain function pointers, so each named colour gets
    // its own small function through a macro-free table lookup.
    static TABLE: std::sync::OnceLock<std::sync::Mutex<Vec<(&'static str, Color)>>> =
        std::sync::OnceLock::new();
    let table = TABLE.get_or_init(Default::default);
    table.lock().unwrap().push((sel, c));
    fn named_color(m: &mut dyn Machine) -> Result<()> {
        let sel = objc::sel_name(m.x(1));
        let table = TABLE.get().unwrap().lock().unwrap();
        let c = table
            .iter()
            .find(|(s, _)| *s == sel)
            .map(|&(_, c)| c)
            .unwrap_or_default();
        drop(table);
        named(c)(m)
    }
    objc::add_class_method(cls, sel, named_color);
}

pub(crate) fn setup() {
    let nsobject = foundation::nsobject();
    let color = objc::define_class("UIColor", Some(nsobject), true);
    objc::add_class_method(color, "colorWithRed:green:blue:alpha:", color_with_rgba);
    objc::add_class_method(color, "colorWithWhite:alpha:", color_with_white);
    objc::add_class_method(color, "colorNamed:", color_named);
    objc::add_class_method(
        color,
        "colorNamed:inBundle:compatibleWithTraitCollection:",
        color_named,
    );
    objc::add_method(color, "initWithRed:green:blue:alpha:", color_init_rgba);
    foundation::props::objects(color, &["_patternImage"]);
    objc::add_method(color, "initWithPatternImage:", color_init_pattern);
    objc::add_class_method(color, "colorWithPatternImage:", |m| {
        let (cls, img) = (m.x(0), m.x(2));
        let obj = objc::send(m, cls, "alloc", &[])?;
        let obj = objc::send(m, obj, "initWithPatternImage:", &[img])?;
        ret(m, objc::autorelease(obj))
    });
    objc::add_method(color, "copyWithZone:", immutable_copy);
    for (sel, c) in [
        ("blackColor", Color::rgba(0.0, 0.0, 0.0, 1.0)),
        ("whiteColor", Color::rgba(1.0, 1.0, 1.0, 1.0)),
        ("grayColor", Color::rgba(0.5, 0.5, 0.5, 1.0)),
        ("redColor", Color::rgba(1.0, 0.0, 0.0, 1.0)),
        ("greenColor", Color::rgba(0.0, 1.0, 0.0, 1.0)),
        ("blueColor", Color::rgba(0.0, 0.0, 1.0, 1.0)),
        ("clearColor", Color::rgba(0.0, 0.0, 0.0, 0.0)),
        // Light appearance; dark mode is not supported yet.
        ("systemBackgroundColor", Color::rgba(1.0, 1.0, 1.0, 1.0)),
        ("labelColor", Color::rgba(0.0, 0.0, 0.0, 1.0)),
    ] {
        add_named_color(color, sel, c);
    }
    setup_color(color);

    let font = objc::define_class("UIFont", Some(nsobject), true);
    for (sel, f) in [
        ("systemFontOfSize:", font_system as HostFn),
        ("boldSystemFontOfSize:", font_bold_system),
        ("systemFontOfSize:weight:", font_system_weight),
        ("fontWithName:size:", font_with_name),
    ] {
        objc::add_class_method(font, sel, f);
    }
    objc::add_method(font, "pointSize", font_point_size);
    setup_font(font);
    objc::add_method(font, "copyWithZone:", immutable_copy);

    let screen = objc::define_class("UIScreen", Some(nsobject), true);
    objc::add_class_method(screen, "mainScreen", screen_main);
    objc::add_method(screen, "bounds", screen_bounds_imp);
    objc::add_method(screen, "scale", screen_scale);
    objc::add_method(screen, "nativeScale", screen_scale);
    objc::add_method(screen, "nativeBounds", |m| {
        let s = env::device().scale;
        let b = screen_bounds();
        ret_rect(m, Rect::new(0.0, 0.0, b.width * s, b.height * s))
    });
    objc::add_class_method(screen, "screens", |m| {
        ret(m, foundation::array(&[main_screen()]))
    });
    objc::add_method(screen, "maximumFramesPerSecond", |m| ret(m, 60));
    // The radius of the display's rounded corners. Apps read this private
    // key with key-value coding to match the screen's corners; cerise draws
    // to a square-cornered surface, so it is 0. The type lets KVC box it.
    objc::add_method(screen, "_displayCornerRadius", |m| ret_f(m, 0.0));
    let sel = objc::sel("_displayCornerRadius");
    if let Some(imp) = objc::lookup(screen, sel) {
        objc::set_imp(screen, sel, imp, crate::mem::leak_cstr("d16@0:8"));
    }
    objc::add_method(screen, "brightness", |m| ret_f(m, 1.0));
    objc::add_method(screen, "setBrightness:", |_| Ok(()));
    objc::add_method(screen, "coordinateSpace", |m| {
        let v = m.x(0);
        ret(m, v)
    });
    objc::add_method(screen, "fixedCoordinateSpace", |m| {
        let v = m.x(0);
        ret(m, v)
    });

    CLASSES.with(|c| {
        c.set(Some(Classes {
            color,
            font,
            screen,
        }))
    });
}

// ---- More of UIColor ------------------------------------------------------------

/// The colour of a `UIColor` or a `CGColorRef`.
pub fn any_color_value(obj: Id) -> Option<Color> {
    color_value(obj).or_else(|| crate::coregraphics::color::value(obj))
}

fn rgb255(r: f64, g: f64, b: f64, a: f64) -> Color {
    Color::rgba(r / 255.0, g / 255.0, b / 255.0, a)
}

/// The system colours in the light appearance, from Apple's published
/// values. Dark mode isn't supported yet.
fn system_colors() -> Vec<(&'static str, Color)> {
    let third = 1.0 / 3.0;
    vec![
        (
            "lightGrayColor",
            Color::rgba(2.0 * third, 2.0 * third, 2.0 * third, 1.0),
        ),
        ("darkGrayColor", Color::rgba(third, third, third, 1.0)),
        ("cyanColor", Color::rgba(0.0, 1.0, 1.0, 1.0)),
        ("yellowColor", Color::rgba(1.0, 1.0, 0.0, 1.0)),
        ("magentaColor", Color::rgba(1.0, 0.0, 1.0, 1.0)),
        ("orangeColor", Color::rgba(1.0, 0.5, 0.0, 1.0)),
        ("purpleColor", Color::rgba(0.5, 0.0, 0.5, 1.0)),
        ("brownColor", Color::rgba(0.6, 0.4, 0.2, 1.0)),
        ("lightTextColor", Color::rgba(1.0, 1.0, 1.0, 0.6)),
        ("darkTextColor", Color::rgba(0.0, 0.0, 0.0, 1.0)),
        ("systemRedColor", rgb255(255.0, 59.0, 48.0, 1.0)),
        ("systemOrangeColor", rgb255(255.0, 149.0, 0.0, 1.0)),
        ("systemYellowColor", rgb255(255.0, 204.0, 0.0, 1.0)),
        ("systemGreenColor", rgb255(52.0, 199.0, 89.0, 1.0)),
        ("systemMintColor", rgb255(0.0, 199.0, 190.0, 1.0)),
        ("systemTealColor", rgb255(48.0, 176.0, 199.0, 1.0)),
        ("systemCyanColor", rgb255(50.0, 173.0, 230.0, 1.0)),
        ("systemBlueColor", rgb255(0.0, 122.0, 255.0, 1.0)),
        ("systemIndigoColor", rgb255(88.0, 86.0, 214.0, 1.0)),
        ("systemPurpleColor", rgb255(175.0, 82.0, 222.0, 1.0)),
        ("systemPinkColor", rgb255(255.0, 45.0, 85.0, 1.0)),
        ("systemBrownColor", rgb255(162.0, 132.0, 94.0, 1.0)),
        ("systemGrayColor", rgb255(142.0, 142.0, 147.0, 1.0)),
        ("systemGray2Color", rgb255(174.0, 174.0, 178.0, 1.0)),
        ("systemGray3Color", rgb255(199.0, 199.0, 204.0, 1.0)),
        ("systemGray4Color", rgb255(209.0, 209.0, 214.0, 1.0)),
        ("systemGray5Color", rgb255(229.0, 229.0, 234.0, 1.0)),
        ("systemGray6Color", rgb255(242.0, 242.0, 247.0, 1.0)),
        ("tintColor", rgb255(0.0, 122.0, 255.0, 1.0)),
        ("linkColor", rgb255(0.0, 122.0, 255.0, 1.0)),
        ("secondaryLabelColor", rgb255(60.0, 60.0, 67.0, 0.6)),
        ("tertiaryLabelColor", rgb255(60.0, 60.0, 67.0, 0.3)),
        ("quaternaryLabelColor", rgb255(60.0, 60.0, 67.0, 0.18)),
        ("placeholderTextColor", rgb255(60.0, 60.0, 67.0, 0.3)),
        ("separatorColor", rgb255(60.0, 60.0, 67.0, 0.29)),
        ("opaqueSeparatorColor", rgb255(198.0, 198.0, 200.0, 1.0)),
        (
            "secondarySystemBackgroundColor",
            rgb255(242.0, 242.0, 247.0, 1.0),
        ),
        (
            "tertiarySystemBackgroundColor",
            Color::rgba(1.0, 1.0, 1.0, 1.0),
        ),
        (
            "systemGroupedBackgroundColor",
            rgb255(242.0, 242.0, 247.0, 1.0),
        ),
        (
            "secondarySystemGroupedBackgroundColor",
            Color::rgba(1.0, 1.0, 1.0, 1.0),
        ),
        (
            "tertiarySystemGroupedBackgroundColor",
            rgb255(242.0, 242.0, 247.0, 1.0),
        ),
        ("systemFillColor", rgb255(120.0, 120.0, 128.0, 0.2)),
        (
            "secondarySystemFillColor",
            rgb255(120.0, 120.0, 128.0, 0.16),
        ),
        ("tertiarySystemFillColor", rgb255(118.0, 118.0, 128.0, 0.12)),
        (
            "quaternarySystemFillColor",
            rgb255(116.0, 116.0, 128.0, 0.08),
        ),
    ]
}

fn hsb(h: f64, s: f64, v: f64, a: f64) -> Color {
    let h = (h.rem_euclid(1.0)) * 6.0;
    let i = h.floor();
    let f = h - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    let (r, g, b) = match i as i32 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    Color::rgba(r, g, b, a)
}

fn to_hsb(c: Color) -> [f64; 3] {
    let max = c.r.max(c.g).max(c.b);
    let min = c.r.min(c.g).min(c.b);
    let d = max - min;
    let s = if max > 0.0 { d / max } else { 0.0 };
    let h = if d == 0.0 {
        0.0
    } else if max == c.r {
        ((c.g - c.b) / d).rem_euclid(6.0) / 6.0
    } else if max == c.g {
        ((c.b - c.r) / d + 2.0) / 6.0
    } else {
        ((c.r - c.g) / d + 4.0) / 6.0
    };
    [h, s, max]
}

/// Writes `values` through the non-NULL pointers in `x2...`.
fn write_out(m: &dyn Machine, values: &[f64]) {
    for (i, &v) in values.iter().enumerate() {
        let p = m.x(2 + i);
        if p != 0 {
            // SAFETY: the caller passes CGFloat pointers (or NULL).
            unsafe { crate::mem::write(p, v) };
        }
    }
}

fn this(m: &dyn Machine) -> Color {
    color_value(m.x(0)).unwrap_or_default()
}

fn set_this(m: &mut dyn Machine, c: Color) -> Result<()> {
    let obj = m.x(0);
    objc::payload(obj, |d: &mut ColorData| d.0 = c);
    ret(m, obj)
}

fn new_ret(m: &mut dyn Machine, c: Color) -> Result<()> {
    ret(m, objc::autorelease(new_color(c)))
}

/// `+colorWithDynamicProvider:` resolves the provider against the current
/// traits once: the appearance doesn't change while an app runs.
fn dynamic(m: &mut dyn Machine) -> Result<()> {
    let block = m.x(2);
    let traits = super::traits::default_collection();
    crate::blocks::invoke(m, block, &[traits])?;
    let c = color_value(m.x(0)).unwrap_or_default();
    new_ret(m, c)
}

pub(crate) fn setup_color(color: Class) {
    use objc::{add_class_method as cm, add_method as im};
    for (sel, c) in system_colors() {
        add_named_color(color, sel, c);
    }
    for (sel, f) in [
        (
            "colorWithCGColor:",
            (|m: &mut dyn Machine| {
                let c = crate::coregraphics::color::value(m.x(2)).unwrap_or_default();
                new_ret(m, c)
            }) as HostFn,
        ),
        ("colorWithHue:saturation:brightness:alpha:", |m| {
            let c = hsb(m.d(0), m.d(1), m.d(2), m.d(3));
            new_ret(m, c)
        }),
        ("colorWithDisplayP3Red:green:blue:alpha:", color_with_rgba),
        ("colorWithDynamicProvider:", dynamic),
    ] {
        cm(color, sel, f);
    }
    for (sel, f) in [
        (
            "CGColor",
            (|m: &mut dyn Machine| {
                // The CGColor lives as long as the UIColor.
                let obj = m.x(0);
                let mut cg = crate::foundation::props::get(obj, "_cgColor");
                if cg == 0 {
                    cg = crate::coregraphics::color::new(this(m));
                    // A pattern colour's CGColor is a pattern too: layers
                    // tile its image where they draw it.
                    if let Some(img) = pattern_image(obj) {
                        crate::foundation::props::set_object(m, cg, "_patternImage", img)?;
                    }
                    crate::foundation::props::set_object(m, obj, "_cgColor", cg)?;
                    objc::release(m, cg)?;
                }
                ret(m, cg)
            }) as HostFn,
        ),
        ("initWithCGColor:", |m| {
            let c = crate::coregraphics::color::value(m.x(2)).unwrap_or_default();
            set_this(m, c)
        }),
        ("initWithWhite:alpha:", |m| {
            let (w, a) = (m.d(0), m.d(1));
            set_this(m, Color::rgba(w, w, w, a))
        }),
        ("initWithHue:saturation:brightness:alpha:", |m| {
            let c = hsb(m.d(0), m.d(1), m.d(2), m.d(3));
            set_this(m, c)
        }),
        ("initWithDisplayP3Red:green:blue:alpha:", color_init_rgba),
        ("initWithDynamicProvider:", |m| {
            let block = m.x(2);
            let traits = super::traits::default_collection();
            let obj = m.x(0);
            crate::blocks::invoke(m, block, &[traits])?;
            let c = color_value(m.x(0)).unwrap_or_default();
            objc::payload(obj, |d: &mut ColorData| d.0 = c);
            ret(m, obj)
        }),
        ("resolvedColorWithTraitCollection:", |m| {
            let v = m.x(0);
            ret(m, v)
        }),
        ("getRed:green:blue:alpha:", |m| {
            let c = this(m);
            write_out(m, &[c.r, c.g, c.b, c.a]);
            ret(m, 1)
        }),
        ("getWhite:alpha:", |m| {
            let c = this(m);
            // Luma of the sRGB components.
            let w = 0.299 * c.r + 0.587 * c.g + 0.114 * c.b;
            write_out(m, &[w, c.a]);
            ret(m, 1)
        }),
        ("getHue:saturation:brightness:alpha:", |m| {
            let c = this(m);
            let [h, s, v] = to_hsb(c);
            write_out(m, &[h, s, v, c.a]);
            ret(m, 1)
        }),
        ("colorWithAlphaComponent:", |m| {
            let c = Color {
                a: m.d(0),
                ..this(m)
            };
            new_ret(m, c)
        }),
        ("alphaComponent", |m| {
            let a = this(m).a;
            ret_f(m, a)
        }),
        ("isEqual:", |m| {
            let other = m.x(2);
            let v = m.x(0) == other
                || (color_value(other).is_some() && color_value(other) == color_value(m.x(0)));
            ret(m, v as u64)
        }),
        ("hash", |m| {
            let c = this(m);
            let h = [c.r, c.g, c.b, c.a].iter().fold(0u64, |h, v| {
                h.wrapping_mul(31).wrapping_add((v * 255.0).round() as u64)
            });
            ret(m, h)
        }),
        ("description", |m| {
            let c = this(m);
            let s = format!("UIExtendedSRGBColorSpace {} {} {} {}", c.r, c.g, c.b, c.a);
            ret(m, foundation::string(&s))
        }),
    ] {
        im(color, sel, f);
    }
}

// ---- More of UIFont ---------------------------------------------------------------

/// Default sizes and weights of the text styles at the default content
/// size category.
fn text_style(name: &str) -> (f64, f64) {
    const SEMIBOLD: f64 = 0.3;
    match name {
        "UICTFontTextStyleTitle0" => (34.0, 0.0),
        "UICTFontTextStyleTitle1" => (28.0, 0.0),
        "UICTFontTextStyleTitle2" => (22.0, 0.0),
        "UICTFontTextStyleTitle3" => (20.0, 0.0),
        "UICTFontTextStyleHeadline" => (17.0, SEMIBOLD),
        "UICTFontTextStyleCallout" => (16.0, 0.0),
        "UICTFontTextStyleSubhead" => (15.0, 0.0),
        "UICTFontTextStyleFootnote" => (13.0, 0.0),
        "UICTFontTextStyleCaption1" => (12.0, 0.0),
        "UICTFontTextStyleCaption2" => (11.0, 0.0),
        _ => (17.0, 0.0),
    }
}

/// The system font's family and face names, as iOS reports them.
const SYSTEM_FAMILY: &str = ".AppleSystemUIFont";

fn face_name(f: &FontData) -> String {
    if f.design == Design::Monospaced {
        let bold = f.traits & TRAIT_BOLD != 0 || f.weight >= 0.35;
        let italic = f.traits & TRAIT_ITALIC != 0;
        return match (bold, italic) {
            (false, false) => "Menlo-Regular",
            (true, false) => "Menlo-Bold",
            (false, true) => "Menlo-Italic",
            (true, true) => "Menlo-BoldItalic",
        }
        .to_owned();
    }
    let weight = match f.weight {
        w if w <= -0.7 => "Ultralight",
        w if w <= -0.5 => "Thin",
        w if w <= -0.3 => "Light",
        w if w < 0.2 => "Regular",
        w if w < 0.27 => "Medium",
        w if w < 0.35 || f.traits & TRAIT_BOLD != 0 && w < 0.35 => "Semibold",
        w if w < 0.5 => "Bold",
        w if w < 0.6 => "Heavy",
        _ => "Black",
    };
    let weight = if f.traits & TRAIT_BOLD != 0 && f.weight < 0.35 {
        "Bold"
    } else {
        weight
    };
    let italic = if f.traits & TRAIT_ITALIC != 0 {
        "Italic"
    } else {
        ""
    };
    format!(".SFUI-{weight}{italic}")
}

fn this_font(m: &dyn Machine) -> FontData {
    font_data(m.x(0)).unwrap_or_default()
}

fn ret_new_font(m: &mut dyn Machine, f: FontData) -> Result<()> {
    ret(m, objc::autorelease(new_font_with(f)))
}

/// Height of a glyph's outline above the baseline, in points.
#[derive(Default, Clone, Copy)]
struct DescData(FontData);

impl Payload for DescData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

crate::process_local! {
    static DESCRIPTOR: crate::process::Cell<Class> = const { crate::process::Cell::new(0) };
}

fn new_descriptor(f: FontData) -> Id {
    let obj = objc::create_instance(DESCRIPTOR.with(|c| c.get()));
    objc::payload(obj, |d: &mut DescData| d.0 = f);
    objc::autorelease(obj)
}

fn descriptor_data(obj: Id) -> FontData {
    objc::try_payload(obj, |d: &mut DescData| d.0).unwrap_or_default()
}

/// The descriptor's attributes as iOS keys them.
/// Reads a font attributes dictionary's size and traits into `f`: the
/// size, and in the traits dictionary the weight (a UIFontWeight) and the
/// symbolic traits. Keys are the constants' values here (their names).
fn apply_descriptor_attributes(attrs: Id, f: &mut FontData) {
    use crate::foundation::collections::entries;
    use crate::foundation::value::number_value;
    for (k, v) in entries(attrs) {
        match foundation::string_value(k).as_deref() {
            Some("NSFontSizeAttribute") => {
                if let Some(n) = number_value(v) {
                    f.size = n.as_f64();
                }
            }
            Some("UIFontDescriptorTraitsAttribute") => {
                for (tk, tv) in entries(v) {
                    match foundation::string_value(tk).as_deref() {
                        Some("UIFontWeightTrait") => {
                            if let Some(n) = number_value(tv) {
                                f.weight = n.as_f64();
                            }
                        }
                        Some("UIFontSymbolicTrait") => {
                            if let Some(n) = number_value(tv) {
                                f.traits = n.as_f64() as i64 as u32;
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
}

fn descriptor_attributes(m: &mut dyn Machine, f: FontData) -> Result<Id> {
    let traits = crate::foundation::collections::dictionary(
        m,
        &[
            (
                foundation::string("UIFontSymbolicTrait"),
                crate::foundation::value::number(crate::foundation::value::Number::int(
                    f.traits as i64,
                )),
            ),
            (
                foundation::string("UIFontWeightTrait"),
                crate::foundation::value::number(crate::foundation::value::Number::double(
                    f.weight,
                )),
            ),
        ],
    )?;
    crate::foundation::collections::dictionary(
        m,
        &[
            (
                foundation::string("NSFontFamilyAttribute"),
                foundation::string(SYSTEM_FAMILY),
            ),
            (
                foundation::string("NSFontNameAttribute"),
                foundation::string(&face_name(&f)),
            ),
            (
                foundation::string("NSFontSizeAttribute"),
                crate::foundation::value::number(crate::foundation::value::Number::double(f.size)),
            ),
            (
                foundation::string("UIFontDescriptorTraitsAttribute"),
                traits,
            ),
        ],
    )
}

pub(crate) fn setup_font(font: Class) {
    use objc::{add_class_method as cm, add_method as im};
    let nsobject = foundation::nsobject();
    for (sel, f) in [
        (
            "italicSystemFontOfSize:",
            (|m: &mut dyn Machine| {
                let f = FontData {
                    size: m.d(0),
                    traits: TRAIT_ITALIC,
                    ..FontData::default()
                };
                ret_new_font(m, f)
            }) as HostFn,
        ),
        ("monospacedSystemFontOfSize:weight:", |m| {
            let f = FontData {
                size: m.d(0),
                weight: m.d(1),
                traits: TRAIT_MONOSPACE,
                design: Design::Monospaced,
            };
            ret_new_font(m, f)
        }),
        ("monospacedDigitSystemFontOfSize:weight:", |m| {
            let f = FontData {
                size: m.d(0),
                weight: m.d(1),
                ..FontData::default()
            };
            ret_new_font(m, f)
        }),
        ("preferredFontForTextStyle:", |m| {
            let (size, weight) = text_style(&foundation::string_value(m.x(2)).unwrap_or_default());
            ret_new_font(
                m,
                FontData {
                    size,
                    weight,
                    ..FontData::default()
                },
            )
        }),
        (
            "preferredFontForTextStyle:compatibleWithTraitCollection:",
            |m| {
                let (size, weight) =
                    text_style(&foundation::string_value(m.x(2)).unwrap_or_default());
                ret_new_font(
                    m,
                    FontData {
                        size,
                        weight,
                        ..FontData::default()
                    },
                )
            },
        ),
        ("fontWithDescriptor:size:", |m| {
            let mut f = descriptor_data(m.x(2));
            // A size of 0 keeps the descriptor's size.
            if m.d(0) > 0.0 {
                f.size = m.d(0);
            }
            ret_new_font(m, f)
        }),
        ("familyNames", |m| {
            let names = [foundation::string("Inter"), foundation::string("Menlo")];
            ret(m, crate::foundation::collections::array(&names))
        }),
        ("fontNamesForFamilyName:", |m| {
            let family = foundation::string_value(m.x(2)).unwrap_or_default();
            let names: Vec<Id> = match family.as_str() {
                "Inter" => vec![
                    foundation::string("Inter-Regular"),
                    foundation::string("Inter-Bold"),
                ],
                "Menlo" => MENLO
                    .iter()
                    .map(|(n, _, _)| foundation::string(n))
                    .collect(),
                _ => Vec::new(),
            };
            ret(m, crate::foundation::collections::array(&names))
        }),
        ("systemFontSize", |m| ret_f(m, 14.0)),
        ("smallSystemFontSize", |m| ret_f(m, 12.0)),
        ("labelFontSize", |m| ret_f(m, 17.0)),
        ("buttonFontSize", |m| ret_f(m, 18.0)),
    ] {
        cm(font, sel, f);
    }
    for (sel, f) in [
        (
            "familyName",
            (|m: &mut dyn Machine| {
                let family = if this_font(m).design == Design::Monospaced {
                    "Menlo"
                } else {
                    SYSTEM_FAMILY
                };
                ret(m, foundation::string(family))
            }) as HostFn,
        ),
        ("fontName", |m| {
            let f = this_font(m);
            ret(m, foundation::string(&face_name(&f)))
        }),
        ("ascender", |m| {
            let f = this_font(m);
            ret_f(m, crate::text::line_metrics(face_of(&f), f.size).ascent)
        }),
        ("descender", |m| {
            let f = this_font(m);
            ret_f(m, -crate::text::line_metrics(face_of(&f), f.size).descent)
        }),
        ("lineHeight", |m| {
            let f = this_font(m);
            ret_f(
                m,
                crate::text::line_metrics(face_of(&f), f.size).line_height,
            )
        }),
        ("leading", |m| {
            let f = this_font(m);
            let l = crate::text::line_metrics(face_of(&f), f.size);
            ret_f(m, (l.line_height - l.ascent - l.descent).max(0.0))
        }),
        ("capHeight", |m| {
            let f = this_font(m);
            ret_f(m, crate::text::cap_height(face_of(&f), f.size))
        }),
        ("xHeight", |m| {
            let f = this_font(m);
            ret_f(m, crate::text::x_height(face_of(&f), f.size))
        }),
        ("fontWithSize:", |m| {
            let f = FontData {
                size: m.d(0),
                ..this_font(m)
            };
            ret_new_font(m, f)
        }),
        ("fontDescriptor", |m| {
            let f = this_font(m);
            ret(m, new_descriptor(f))
        }),
        ("isEqual:", |m| {
            let v = font_data(m.x(2)).is_some_and(|o| o == this_font(m));
            ret(m, v as u64)
        }),
        ("hash", |m| {
            let f = this_font(m);
            ret(
                m,
                (f.size * 1000.0) as u64
                    ^ ((f.weight * 100.0) as i64 as u64) << 20
                    ^ (f.traits as u64) << 40,
            )
        }),
        ("description", |m| {
            let f = this_font(m);
            let s = format!(
                "<UICTFont> font-family: \"{SYSTEM_FAMILY}\"; font-weight: {}; font-style: {}; font-size: {:.2}pt",
                if face_of(&f).is_bold() { "bold" } else { "normal" },
                if f.traits & TRAIT_ITALIC != 0 { "italic" } else { "normal" },
                f.size
            );
            ret(m, foundation::string(&s))
        }),
    ] {
        im(font, sel, f);
    }

    let desc = objc::define_class("UIFontDescriptor", Some(nsobject), true);
    DESCRIPTOR.with(|c| c.set(desc));
    for (sel, f) in [
        (
            "preferredFontDescriptorWithTextStyle:",
            (|m: &mut dyn Machine| {
                let (size, weight) =
                    text_style(&foundation::string_value(m.x(2)).unwrap_or_default());
                ret(
                    m,
                    new_descriptor(FontData {
                        size,
                        weight,
                        ..FontData::default()
                    }),
                )
            }) as HostFn,
        ),
        (
            "preferredFontDescriptorWithTextStyle:compatibleWithTraitCollection:",
            |m| {
                let (size, weight) =
                    text_style(&foundation::string_value(m.x(2)).unwrap_or_default());
                ret(
                    m,
                    new_descriptor(FontData {
                        size,
                        weight,
                        ..FontData::default()
                    }),
                )
            },
        ),
        ("fontDescriptorWithFontAttributes:", |m| {
            let attrs = m.x(2);
            let mut f = FontData {
                size: 0.0,
                ..FontData::default()
            };
            apply_descriptor_attributes(attrs, &mut f);
            ret(m, new_descriptor(f))
        }),
    ] {
        cm(desc, sel, f);
    }
    for (sel, f) in [
        (
            "symbolicTraits",
            (|m: &mut dyn Machine| {
                let t = descriptor_data(m.x(0)).traits;
                ret(m, t as u64)
            }) as HostFn,
        ),
        ("pointSize", |m| {
            let s = descriptor_data(m.x(0)).size;
            ret_f(m, s)
        }),
        ("fontDescriptorWithSymbolicTraits:", |m| {
            let f = FontData {
                traits: m.x(2) as u32,
                ..descriptor_data(m.x(0))
            };
            ret(m, new_descriptor(f))
        }),
        ("fontDescriptorWithSize:", |m| {
            let f = FontData {
                size: m.d(0),
                ..descriptor_data(m.x(0))
            };
            ret(m, new_descriptor(f))
        }),
        ("fontDescriptorWithDesign:", |m| {
            let design = match foundation::string_value(m.x(2)).as_deref() {
                Some(d) if d.ends_with("Monospaced") => Design::Monospaced,
                Some(d) if d.ends_with("Rounded") => Design::Rounded,
                Some(d) if d.ends_with("Serif") => Design::Serif,
                _ => Design::Default,
            };
            let f = FontData {
                design,
                ..descriptor_data(m.x(0))
            };
            ret(m, new_descriptor(f))
        }),
        // The size, traits (weight and symbolic traits) and size it names
        // change the face; feature settings and other attributes don't.
        // VLC's semibold labels add `.traits: [.weight: .semibold]`.
        ("fontDescriptorByAddingAttributes:", |m| {
            let mut f = descriptor_data(m.x(0));
            apply_descriptor_attributes(m.x(2), &mut f);
            ret(m, new_descriptor(f))
        }),
        ("fontAttributes", |m| {
            let f = descriptor_data(m.x(0));
            let d = descriptor_attributes(m, f)?;
            ret(m, d)
        }),
        ("objectForKey:", |m| {
            let (f, key) = (descriptor_data(m.x(0)), m.x(2));
            let d = descriptor_attributes(m, f)?;
            let v = crate::foundation::collections::lookup(m, d, key)?.unwrap_or(0);
            ret(m, v)
        }),
        ("copyWithZone:", |m| {
            let v = objc::retain(m.x(0));
            ret(m, v)
        }),
    ] {
        im(desc, sel, f);
    }

    let metrics = objc::define_class("UIFontMetrics", Some(nsobject), true);
    for sel in ["defaultMetrics", "metricsForTextStyle:"] {
        cm(metrics, sel, |m| {
            let obj = objc::create_instance(m.x(0));
            ret(m, objc::autorelease(obj))
        });
    }
    // At the default content size category nothing scales.
    for (sel, f) in [
        (
            "initForTextStyle:",
            (|m: &mut dyn Machine| {
                let v = m.x(0);
                ret(m, v)
            }) as HostFn,
        ),
        ("scaledFontForFont:", |m| {
            let v = m.x(2);
            ret(m, v)
        }),
        ("scaledFontForFont:maximumPointSize:", |m| {
            let v = m.x(2);
            ret(m, v)
        }),
        ("scaledFontForFont:compatibleWithTraitCollection:", |m| {
            let v = m.x(2);
            ret(m, v)
        }),
        ("scaledValueForValue:", |m| {
            let v = m.d(0);
            ret_f(m, v)
        }),
        ("scaledValueForValue:compatibleWithTraitCollection:", |m| {
            let v = m.d(0);
            ret_f(m, v)
        }),
    ] {
        im(metrics, sel, f);
    }
}
