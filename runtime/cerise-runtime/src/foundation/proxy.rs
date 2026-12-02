//! NSProxy: a second root class whose instances forward what they don't
//! implement through `methodSignatureForSelector:` and `forwardInvocation:`.
//!
//! It implements memory management and a few of the NSObject protocol's
//! methods itself; the rest (`isKindOfClass:`, `respondsToSelector:`,
//! `conformsToProtocol:` and so on) go to the forwarding machinery, as on
//! iOS.

use cerise_abi::{HostFn, Machine, Result};

use super::exception::{self, INVALID_ARGUMENT};
use super::{
    class_alloc, class_description, obj_autorelease, obj_class, obj_dealloc, obj_description,
    obj_hash, obj_is_equal, obj_perform, obj_release, obj_retain, obj_retain_count, obj_superclass,
    ret, ret_bool, returns_self,
};
use crate::objc::{self, Class};

fn abstract_method(m: &mut dyn Machine, what: &str) -> Result<()> {
    let cls = objc::class_name(objc::isa(m.x(0)));
    exception::raise(m, INVALID_ARGUMENT, &format!("*** -[{cls} {what}] called!"))
}

fn class_responds(m: &mut dyn Machine) -> Result<()> {
    // +respondsToSelector: asks about class methods.
    let v = objc::responds_to(m.x(0), m.x(2));
    ret_bool(m, v)
}

pub(crate) fn setup() -> Class {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSProxy", None, false);
    for (sel, f) in [
        ("alloc", class_alloc as HostFn),
        ("allocWithZone:", class_alloc),
        ("class", returns_self),
        ("self", returns_self),
        ("description", class_description),
        ("respondsToSelector:", class_responds),
        ("retain", returns_self),
        ("release", |_| Ok(())),
        ("autorelease", returns_self),
        ("initialize", |_| Ok(())),
        ("load", |_| Ok(())),
    ] {
        cm(cls, sel, f);
    }
    for (sel, f) in [
        ("self", returns_self as HostFn),
        ("class", obj_class),
        ("superclass", obj_superclass),
        ("dealloc", obj_dealloc),
        ("finalize", |_| Ok(())),
        ("retain", obj_retain),
        ("release", obj_release),
        ("autorelease", obj_autorelease),
        ("retainCount", obj_retain_count),
        ("zone", |m| ret(m, 0)),
        ("isProxy", |m| ret_bool(m, true)),
        ("hash", obj_hash),
        ("isEqual:", obj_is_equal),
        ("description", obj_description),
        ("debugDescription", obj_description),
        ("performSelector:", obj_perform),
        ("performSelector:withObject:", obj_perform),
        ("performSelector:withObject:withObject:", obj_perform),
        ("methodSignatureForSelector:", |m| {
            abstract_method(m, "methodSignatureForSelector:")
        }),
        ("forwardInvocation:", |m| {
            abstract_method(m, "forwardInvocation:")
        }),
    ] {
        im(cls, sel, f);
    }
    cm(cls, "resolveInstanceMethod:", |m| ret(m, 0));
    cm(cls, "resolveClassMethod:", |m| ret(m, 0));
    cls
}
