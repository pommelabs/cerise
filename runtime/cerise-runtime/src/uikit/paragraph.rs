//! NSParagraphStyle and NSMutableParagraphStyle: plain stored values.

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use crate::foundation::{self, props};
use crate::objc::{self, Class};

crate::process_local! {
    static DEFAULT: std::sync::Mutex<u64> = std::sync::Mutex::new(0);
}

const SCALARS: &[(&str, u64)] = &[
    // NSTextAlignmentNatural.
    ("alignment", 4),
    // NSLineBreakByWordWrapping.
    ("lineBreakMode", 0),
    // NSWritingDirectionNatural.
    ("baseWritingDirection", -1i64 as u64),
    ("allowsDefaultTighteningForTruncation", 0),
    ("lineBreakStrategy", 0),
];

const DOUBLES: &[(&str, f64)] = &[
    ("lineSpacing", 0.0),
    ("paragraphSpacing", 0.0),
    ("paragraphSpacingBefore", 0.0),
    ("headIndent", 0.0),
    ("tailIndent", 0.0),
    ("firstLineHeadIndent", 0.0),
    ("minimumLineHeight", 0.0),
    ("maximumLineHeight", 0.0),
    ("lineHeightMultiple", 0.0),
    ("hyphenationFactor", 0.0),
    ("defaultTabInterval", 0.0),
];

fn copy_as(m: &mut dyn Machine, cls: Class) -> Result<()> {
    let obj = m.x(0);
    let copy = objc::create_instance(cls);
    props::copy_all(obj, copy);
    ret(m, copy)
}

/// `NSShadow`, the value of `NSShadowAttributeName`: an offset, a blur
/// radius and a colour. Its default offset is (0, -3), as UIKit's is.
/// Text doesn't draw shadows yet; apps can make and read them.
fn setup_shadow() {
    use objc::{add_method as im, define_class};
    let cls = define_class("NSShadow", Some(foundation::nsobject()), false);
    props::doubles(cls, &[("shadowBlurRadius", 0.0)]);
    props::objects(cls, &["shadowColor"]);
    im(cls, "shadowOffset", |m| {
        let obj = m.x(0);
        let (w, h) = if props::get(obj, "_offsetSet") != 0 {
            (
                f64::from_bits(props::get(obj, "_offsetWidth")),
                f64::from_bits(props::get(obj, "_offsetHeight")),
            )
        } else {
            (0.0, -3.0)
        };
        super::ret_size(
            m,
            crate::graphics::Size {
                width: w,
                height: h,
            },
        )
    });
    im(cls, "setShadowOffset:", |m| {
        let (obj, w, h) = (m.x(0), m.d(0), m.d(1));
        props::set_raw(obj, "_offsetWidth", w.to_bits());
        props::set_raw(obj, "_offsetHeight", h.to_bits());
        props::set_raw(obj, "_offsetSet", 1);
        Ok(())
    });
    objc::set_types(cls, "shadowOffset", "{CGSize=dd}16@0:8");
    objc::set_types(cls, "setShadowOffset:", "v32@0:8{CGSize=dd}16");
    im(cls, "copyWithZone:", |m| {
        let cls = objc::isa(m.x(0));
        copy_as(m, cls)
    });
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    setup_shadow();
    let cls = define_class("NSParagraphStyle", Some(foundation::nsobject()), false);
    let mutable = define_class("NSMutableParagraphStyle", Some(cls), false);
    // Declared on the immutable class so both read them; the setters are
    // there too, which only the mutable subclass advertises in UIKit.
    props::scalars(cls, SCALARS);
    props::doubles(cls, DOUBLES);
    props::objects(cls, &["tabStops"]);
    let _ = mutable;
    for (sel, f) in [
        (
            "defaultParagraphStyle",
            (|m: &mut dyn Machine| {
                let existing = DEFAULT.with(|d| *d.lock().unwrap());
                if existing != 0 {
                    return ret(m, existing);
                }
                let cls = objc::class_named("NSParagraphStyle").unwrap_or(0);
                let obj = objc::make_immortal(objc::create_instance(cls));
                DEFAULT.with(|d| *d.lock().unwrap() = obj);
                ret(m, obj)
            }) as HostFn,
        ),
        // NSWritingDirectionLeftToRight: the device language is English.
        ("defaultWritingDirectionForLanguage:", |m| ret(m, 0)),
    ] {
        cm(cls, sel, f);
    }
    im(cls, "copyWithZone:", |m| {
        let cls = objc::class_named("NSParagraphStyle").unwrap_or(0);
        copy_as(m, cls)
    });
    im(cls, "mutableCopyWithZone:", |m| {
        let cls = objc::class_named("NSMutableParagraphStyle").unwrap_or(0);
        copy_as(m, cls)
    });
}
