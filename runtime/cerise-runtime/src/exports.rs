//! The symbols cerise exports to apps, by the name a Mach-O import uses
//! (with the leading underscore).
//!
//! Functions resolve to host function addresses (see `cerise_abi`); data
//! symbols resolve to the address of the runtime's object or variable.

use std::collections::HashMap;

use cerise_abi::HostFn;

use crate::graphics::Rect;
use crate::{coregraphics as cg, foundation, mem, objc, uikit};

/// What an import binds to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Export {
    Function(u64),
    Data(u64),
}

impl Export {
    pub fn address(self) -> u64 {
        match self {
            Export::Function(a) | Export::Data(a) => a,
        }
    }
}

fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        // libobjc
        ("_objc_msgSend", objc::objc_msg_send),
        ("_objc_msgSendSuper", objc::objc_msg_send_super),
        ("_objc_msgSendSuper2", objc::objc_msg_send_super2),
        ("_objc_alloc", objc::objc_alloc),
        ("_objc_alloc_init", objc::objc_alloc_init),
        ("_objc_opt_new", objc::objc_opt_new),
        ("_objc_opt_self", objc::objc_opt_self),
        ("_objc_opt_class", objc::objc_opt_class),
        ("_objc_opt_isKindOfClass", objc::objc_opt_is_kind_of_class),
        (
            "_objc_opt_respondsToSelector",
            objc::objc_opt_responds_to_selector,
        ),
        ("_objc_retain", objc::objc_retain),
        ("_objc_release", objc::objc_release),
        // OS objects (dispatch, XPC, vouchers) are Objective-C objects.
        ("_os_retain", objc::objc_retain),
        ("_os_release", objc::objc_release),
        ("_objc_autorelease", objc::objc_autorelease),
        ("_objc_retainAutorelease", objc::objc_retain_autorelease),
        ("_objc_autoreleaseReturnValue", objc::objc_autorelease),
        (
            "_objc_retainAutoreleaseReturnValue",
            objc::objc_retain_autorelease,
        ),
        ("_objc_retainAutoreleasedReturnValue", objc::objc_retain),
        ("_objc_claimAutoreleasedReturnValue", objc::objc_retain),
        (
            "_objc_unsafeClaimAutoreleasedReturnValue",
            objc::objc_opt_self,
        ),
        ("_objc_autoreleasePoolPush", objc::objc_pool_push),
        ("_objc_autoreleasePoolPop", objc::objc_pool_pop),
        ("_objc_storeStrong", objc::objc_store_strong),
        ("_objc_retainBlock", objc::objc_retain_block),
        ("_objc_getProperty", objc::objc_get_property),
        ("_objc_setProperty_atomic", objc::objc_set_property),
        ("_objc_setProperty_nonatomic", objc::objc_set_property),
        (
            "_objc_setProperty_atomic_copy",
            objc::objc_set_property_copy,
        ),
        (
            "_objc_setProperty_nonatomic_copy",
            objc::objc_set_property_copy,
        ),
        ("_object_getClass", objc::object_get_class),
        ("_object_getClassName", objc::object_get_class_name),
        ("_class_getName", objc::class_get_name),
        ("_sel_getName", objc::sel_get_name),
        ("_sel_registerName", objc::sel_register_name),
        ("_objc_enumerationMutation", objc::objc_enumeration_mutation),
        // CoreFoundation
        ("_CFRetain", foundation::cf_retain),
        ("_CFRelease", foundation::cf_release),
        // Foundation
        ("_NSStringFromClass", foundation::ns_string_from_class),
        ("_NSClassFromString", foundation::ns_class_from_string),
        ("_NSStringFromSelector", foundation::ns_string_from_selector),
        ("_NSSelectorFromString", foundation::ns_selector_from_string),
        ("_NSLog", foundation::ns_log),
        ("_NSLogv", foundation::ns_logv),
        // Foundation's memory functions, for 16 KB pages and 8 GB.
        ("_NSPageSize", |m| {
            m.set_x(0, crate::libsystem::process::PAGE_SIZE);
            Ok(())
        }),
        ("_NSLogPageSize", |m| {
            m.set_x(
                0,
                crate::libsystem::process::PAGE_SIZE.trailing_zeros() as u64,
            );
            Ok(())
        }),
        ("_NSRoundUpToMultipleOfPageSize", |m| {
            let p = crate::libsystem::process::PAGE_SIZE;
            m.set_x(0, m.x(0).div_ceil(p) * p);
            Ok(())
        }),
        ("_NSRoundDownToMultipleOfPageSize", |m| {
            let p = crate::libsystem::process::PAGE_SIZE;
            m.set_x(0, m.x(0) / p * p);
            Ok(())
        }),
        ("_NSRealMemoryAvailable", |m| {
            m.set_x(0, 8 << 30);
            Ok(())
        }),
        (
            "_NSSearchPathForDirectoriesInDomains",
            foundation::misc::ns_search_path_for_directories_in_domains,
        ),
        ("_NSHomeDirectory", foundation::misc::ns_home_directory),
        (
            "_NSTemporaryDirectory",
            foundation::misc::ns_temporary_directory,
        ),
        // CoreGraphics
        ("_CGRectGetMinX", cg::get_min_x),
        ("_CGRectGetMinY", cg::get_min_y),
        ("_CGRectGetMaxX", cg::get_max_x),
        ("_CGRectGetMaxY", cg::get_max_y),
        ("_CGRectGetMidX", cg::get_mid_x),
        ("_CGRectGetMidY", cg::get_mid_y),
        ("_CGRectGetWidth", cg::get_width),
        ("_CGRectGetHeight", cg::get_height),
        ("_CGRectInset", cg::inset),
        ("_CGRectEqualToRect", cg::equal_to_rect),
        // UIKit
        ("_UIApplicationMain", uikit::app::ui_application_main),
    ]
}

fn rect_data(r: Rect) -> u64 {
    let p = mem::leak(32);
    // SAFETY: fresh 32-byte allocation.
    unsafe {
        for (i, v) in [r.x, r.y, r.width, r.height].into_iter().enumerate() {
            mem::write(p + 8 * i as u64, v);
        }
    }
    p
}

fn f64_data(v: f64) -> u64 {
    let p = mem::leak(8);
    // SAFETY: fresh 8-byte allocation.
    unsafe { mem::write(p, v) };
    p
}

fn pointer_data(v: u64) -> u64 {
    let p = mem::leak(8);
    // SAFETY: fresh 8-byte allocation.
    unsafe { mem::write(p, v) };
    p
}

crate::process_local! {
    static TABLE: std::sync::OnceLock<HashMap<String, Export>> = const { std::sync::OnceLock::new() };
}

fn with_table<R>(f: impl FnOnce(&HashMap<String, Export>) -> R) -> R {
    TABLE.with(|t| f(t.get_or_init(build)))
}

fn build() -> HashMap<String, Export> {
    {
        crate::setup();
        let mut t = HashMap::new();
        for (name, f) in functions()
            .into_iter()
            .chain(objc::functions())
            .chain(crate::libsystem::functions())
            .chain(crate::keychain::functions())
            .chain(crate::securetransport::functions())
            .chain(crate::systemconfiguration::functions())
            .chain(crate::coremedia::functions())
            .chain(crate::blocks::functions())
            .chain(crate::dispatch::functions())
            .chain(foundation::runloop::functions())
            .chain(foundation::urlsession::functions())
            .chain(foundation::httpmessage::functions())
            .chain(foundation::socketstream::functions())
            .chain(crate::quartzcore::functions())
            .chain(crate::metal::functions())
            .chain(crate::opengles::functions())
            .chain(uikit::accessibility::functions())
            .chain(uikit::traits::functions())
            .chain(uikit::drawing::functions())
            .chain(uikit::image::functions())
            .chain(cg::functions())
            .chain(cg::color::functions())
            .chain(cg::path::functions())
            .chain(cg::context::functions())
            .chain(cg::gradient::functions())
            .chain(cg::bitmap::functions())
            .chain(crate::corefoundation::functions())
            .chain(crate::coretext::functions())
            .chain(crate::mapkit::functions())
            .chain(crate::corelocation::functions())
        {
            t.insert(
                name.to_owned(),
                Export::Function(cerise_abi::register(name, f)),
            );
        }
        let data = [
            ("__objc_empty_cache", objc::empty_cache()),
            (
                "___CFConstantStringClassReference",
                foundation::constant_string_class(),
            ),
            ("___NSArray0__", pointer_data(foundation::empty_array())),
            (
                "___NSDictionary0__",
                pointer_data(foundation::empty_dictionary()),
            ),
            ("_CGRectZero", rect_data(Rect::default())),
            ("_CGAffineTransformIdentity", cg::identity_data()),
            ("_CGRectNull", rect_data(cg::NULL)),
            ("_CGRectInfinite", rect_data(cg::INFINITE)),
            ("_CGPointZero", rect_data(Rect::default())),
            ("_CGSizeZero", rect_data(Rect::default())),
            ("_UIEdgeInsetsZero", rect_data(Rect::default())),
            (
                "_UIFontWeightRegular",
                f64_data(uikit::style::WEIGHT_REGULAR),
            ),
            ("_UIFontWeightBold", f64_data(uikit::style::WEIGHT_BOLD)),
            (
                "_UIWindowSceneSessionRoleApplication",
                pointer_data(uikit::app::role_string(uikit::app::ROLE_APPLICATION)),
            ),
            (
                "_UIWindowSceneSessionRoleExternalDisplayNonInteractive",
                pointer_data(uikit::app::role_string(uikit::app::ROLE_EXTERNAL_DISPLAY)),
            ),
        ];
        for (name, addr) in data
            .into_iter()
            .chain(crate::libsystem::data())
            .chain(crate::blocks::data())
            .chain(objc::exceptions_data())
            .chain(crate::dispatch::data())
            .chain(foundation::runloop::data())
            .chain(foundation::exception::data())
            .chain(foundation::value::data())
            .chain(foundation::error::data())
            .chain(foundation::urlsession::data())
            .chain(foundation::cookies::data())
            .chain(crate::constants::data())
            .chain(crate::opengles::data())
            .chain(crate::uniformtypes::data())
            .chain(crate::mapkit::data())
        {
            t.insert(name.to_owned(), Export::Data(addr));
        }
        for name in objc::class_names() {
            let cls = objc::class_named(&name).unwrap();
            t.insert(format!("_OBJC_CLASS_$_{name}"), Export::Data(cls));
            t.insert(
                format!("_OBJC_METACLASS_$_{name}"),
                Export::Data(objc::isa(cls)),
            );
        }
        t
    }
}

/// Looks up an exported symbol, such as `_objc_msgSend` or
/// `_OBJC_CLASS_$_UIView`.
pub fn lookup(symbol: &str) -> Option<Export> {
    with_table(|t| t.get(symbol).copied())
}

/// Every exported symbol, sorted.
pub fn symbols() -> Vec<String> {
    let mut v: Vec<String> = with_table(|t| t.keys().cloned().collect());
    v.sort();
    v
}
