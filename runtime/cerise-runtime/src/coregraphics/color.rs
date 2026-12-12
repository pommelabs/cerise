//! CGColor and CGColorSpace.
//!
//! Colours are objects, so `CFRetain`, `CFRelease` and Objective-C memory
//! management all work on them, as they do for CF types on iOS. Every colour
//! is sRGB; a grey colour space's components are expanded on the way in.

use cerise_abi::{HostFn, Machine, Result};

use crate::graphics::Color;
use crate::mem;
use crate::objc::{self, Class, Id, Payload};

#[derive(Default)]
struct ColorRef {
    color: Color,
    /// `CGColorGetComponents`' buffer, made on first use and kept for the
    /// colour's lifetime (and past it: colours are small).
    components: u64,
}

impl Payload for ColorRef {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Model {
    Gray,
    #[default]
    Rgb,
}

#[derive(Default)]
struct SpaceRef(Model);

impl Payload for SpaceRef {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Clone, Copy)]
struct Classes {
    color: Class,
    space: Class,
}

crate::process_local! {
    static CLASSES: crate::process::Cell<Option<Classes>> = const { crate::process::Cell::new(None) };
    static SPACES: std::sync::Mutex<Option<(Id, Id)>> = const { std::sync::Mutex::new(None) };
}

fn classes() -> Classes {
    CLASSES.with(|c| c.get()).expect("CoreGraphics not set up")
}

/// Makes a `CGColorRef` with a retain count of one.
pub fn new(c: Color) -> Id {
    let obj = objc::create_instance(classes().color);
    objc::payload(obj, |d: &mut ColorRef| d.color = c);
    obj
}

/// The colour of a `CGColorRef`.
pub fn value(obj: Id) -> Option<Color> {
    objc::try_payload(obj, |d: &mut ColorRef| d.color)
}

/// The shared device RGB and grey colour spaces.
fn spaces() -> (Id, Id) {
    SPACES.with(|s| {
        *s.lock().unwrap().get_or_insert_with(|| {
            let make = |model| {
                let obj = objc::create_instance(classes().space);
                objc::payload(obj, |d: &mut SpaceRef| d.0 = model);
                objc::make_immortal(obj)
            };
            (make(Model::Rgb), make(Model::Gray))
        })
    })
}

fn model(space: Id) -> Model {
    objc::try_payload(space, |d: &mut SpaceRef| d.0).unwrap_or_default()
}

/// The number of colour components of a colour space.
pub(crate) fn components_of(space: Id) -> usize {
    if model(space) == Model::Gray {
        1
    } else {
        3
    }
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

/// `CGColorCreate(space, components)`.
fn create(m: &mut dyn Machine) -> Result<()> {
    let (space, p) = (m.x(0), m.x(1));
    if p == 0 {
        return ret(m, 0);
    }
    // SAFETY: the caller passes as many CGFloats as the space has
    // components, plus alpha.
    let c = unsafe {
        match model(space) {
            Model::Gray => {
                let (w, a) = (mem::read::<f64>(p), mem::read::<f64>(p + 8));
                Color::rgba(w, w, w, a)
            }
            Model::Rgb => Color::rgba(
                mem::read(p),
                mem::read(p + 8),
                mem::read(p + 16),
                mem::read(p + 24),
            ),
        }
    };
    ret(m, new(c))
}

fn components(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let p = objc::try_payload(obj, |d: &mut ColorRef| {
        if d.components == 0 {
            d.components = mem::leak(32);
            let c = d.color;
            for (i, v) in [c.r, c.g, c.b, c.a].into_iter().enumerate() {
                // SAFETY: fresh 32-byte allocation.
                unsafe { mem::write(d.components + 8 * i as u64, v) };
            }
        }
        d.components
    });
    ret(m, p.unwrap_or(0))
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CGColorCreate", create),
        ("_CGColorCreateSRGB", |m| {
            let c = Color::rgba(m.d(0), m.d(1), m.d(2), m.d(3));
            ret(m, new(c))
        }),
        ("_CGColorCreateGenericRGB", |m| {
            let c = Color::rgba(m.d(0), m.d(1), m.d(2), m.d(3));
            ret(m, new(c))
        }),
        ("_CGColorCreateGenericGray", |m| {
            let (w, a) = (m.d(0), m.d(1));
            ret(m, new(Color::rgba(w, w, w, a)))
        }),
        ("_CGColorCreateCopyWithAlpha", |m| {
            let (obj, a) = (m.x(0), m.d(0));
            match value(obj) {
                Some(c) => ret(m, new(Color { a, ..c })),
                None => ret(m, 0),
            }
        }),
        // Colours are kept as sRGB here, so matching copies them.
        ("_CGColorCreateCopyByMatchingToColorSpace", |m| {
            let v = value(m.x(2)).map(new).unwrap_or(0);
            ret(m, v)
        }),
        ("_CGColorCreateCopy", |m| {
            let v = value(m.x(0)).map(new).unwrap_or(0);
            ret(m, v)
        }),
        ("_CGColorGetComponents", components),
        ("_CGColorGetNumberOfComponents", |m| ret(m, 4)),
        ("_CGColorGetAlpha", |m| {
            let a = value(m.x(0)).map_or(0.0, |c| c.a);
            m.set_d(0, a);
            Ok(())
        }),
        ("_CGColorGetColorSpace", |m| ret(m, spaces().0)),
        ("_CGColorEqualToColor", |m| {
            let (a, b) = (m.x(0), m.x(1));
            let v = a == b || (value(a).is_some() && value(a) == value(b));
            ret(m, v as u64)
        }),
        ("_CGColorRetain", |m| {
            let v = objc::retain(m.x(0));
            ret(m, v)
        }),
        ("_CGColorRelease", |m| {
            let v = m.x(0);
            objc::release(m, v)
        }),
        ("_CGColorGetConstantColor", |m| {
            let name = crate::foundation::string_value(m.x(0)).unwrap_or_default();
            let c = match name.as_str() {
                "kCGColorWhite" => Color::rgba(1.0, 1.0, 1.0, 1.0),
                "kCGColorBlack" => Color::rgba(0.0, 0.0, 0.0, 1.0),
                "kCGColorClear" => Color::rgba(0.0, 0.0, 0.0, 0.0),
                _ => return ret(m, 0),
            };
            // Constant colours are never freed.
            ret(m, objc::make_immortal(new(c)))
        }),
        ("_CGColorSpaceCreateDeviceRGB", |m| ret(m, spaces().0)),
        ("_CGColorSpaceCreateDeviceGray", |m| ret(m, spaces().1)),
        ("_CGColorSpaceCreateWithName", |m| {
            let name = crate::foundation::string_value(m.x(0)).unwrap_or_default();
            let v = if name.contains("Gray") {
                spaces().1
            } else {
                spaces().0
            };
            ret(m, v)
        }),
        ("_CGColorSpaceCreateICCBased", |m| ret(m, spaces().0)),
        ("_CGColorSpaceCreateICCData", |m| ret(m, spaces().0)),
        ("_CGColorSpaceCreateWithICCData", |m| ret(m, spaces().0)),
        ("_CGColorSpaceGetName", |m| {
            let name = if model(m.x(0)) == Model::Gray {
                "kCGColorSpaceGenericGrayGamma2_2"
            } else {
                "kCGColorSpaceSRGB"
            };
            ret(m, crate::foundation::static_string(name))
        }),
        ("_CGColorSpaceCopyName", |m| {
            let name = if model(m.x(0)) == Model::Gray {
                "kCGColorSpaceGenericGrayGamma2_2"
            } else {
                "kCGColorSpaceSRGB"
            };
            ret(m, crate::foundation::new_string(name))
        }),
        ("_CGColorSpaceRetain", |m| {
            let v = m.x(0);
            ret(m, v)
        }),
        ("_CGColorSpaceRelease", |_| Ok(())),
        ("_CGColorSpaceGetNumberOfComponents", |m| {
            let n = if model(m.x(0)) == Model::Gray { 1 } else { 3 };
            ret(m, n)
        }),
        // Only pattern and indexed spaces have a base space; cerise's are
        // gray or RGB.
        ("_CGColorSpaceGetBaseColorSpace", |m| ret(m, 0)),
        ("_CGColorSpaceGetModel", |m| {
            // kCGColorSpaceModelMonochrome = 0, kCGColorSpaceModelRGB = 1.
            let v = if model(m.x(0)) == Model::Gray { 0 } else { 1 };
            ret(m, v)
        }),
    ]
}

pub(crate) fn setup(nsobject: Class) {
    let color = objc::define_class("CGColor", Some(nsobject), true);
    let space = objc::define_class("CGColorSpace", Some(nsobject), true);
    CLASSES.with(|c| c.set(Some(Classes { color, space })));
}
