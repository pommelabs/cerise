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

#[derive(Default)]
pub struct FontData {
    pub size: f64,
    pub weight: f64,
}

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

/// Makes a `UIColor` with a retain count of one.
pub fn new_color(c: Color) -> Id {
    let obj = objc::create_instance(classes().color);
    objc::payload(obj, |d: &mut ColorData| d.0 = c);
    obj
}

/// Font face and size of a `UIFont`.
pub fn font_value(obj: Id) -> Option<(Face, f64)> {
    objc::try_payload(obj, |f: &mut FontData| (Face::for_weight(f.weight), f.size))
}

pub fn new_font(size: f64, weight: f64) -> Id {
    let obj = objc::create_instance(classes().font);
    objc::payload(obj, |f: &mut FontData| *f = FontData { size, weight });
    obj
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
/// a colour from the main bundle's asset catalog, or nil.
fn color_named(m: &mut dyn Machine) -> Result<()> {
    let name = foundation::string_value(m.x(2)).unwrap_or_default();
    match crate::assets::color(&name) {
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
    let font = match name.as_str() {
        "Inter" | "Inter-Regular" => objc::autorelease(new_font(size, WEIGHT_REGULAR)),
        "Inter-Bold" => objc::autorelease(new_font(size, WEIGHT_BOLD)),
        _ => 0,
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
