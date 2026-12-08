//! NSException, the standard exception names and NSAssertionHandler.

use cerise_abi::{HostFn, Machine, Result};

use super::{ret, string, string_value};
use crate::foundation::nsstring;
use crate::libsystem::VaList;
use crate::mem;
use crate::objc::{self, Class, Id, Payload};

#[derive(Default)]
struct ExceptionData {
    name: Id,
    reason: Id,
    user_info: Id,
}

impl Payload for ExceptionData {
    fn references(&self) -> Vec<Id> {
        [self.name, self.reason, self.user_info]
            .into_iter()
            .filter(|&o| o != 0)
            .collect()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

pub const INVALID_ARGUMENT: &str = "NSInvalidArgumentException";
pub const INTERNAL_INCONSISTENCY: &str = "NSInternalInconsistencyException";
pub const RANGE: &str = "NSRangeException";

const NAMES: [&str; 8] = [
    "NSGenericException",
    RANGE,
    INVALID_ARGUMENT,
    INTERNAL_INCONSISTENCY,
    "NSMallocException",
    "NSObjectInaccessibleException",
    "NSObjectNotAvailableException",
    "NSDestinationInvalidException",
];

crate::process_local! {
    static CLASSES: crate::process::Cell<(Class, Class, Id)> = const { crate::process::Cell::new((0, 0, 0)) };
}

/// A new autoreleased NSException.
pub fn exception(name: &str, reason: &str) -> Id {
    let obj = objc::create_instance(CLASSES.with(|c| c.get()).0);
    let (n, r) = (objc::retain(string(name)), objc::retain(string(reason)));
    objc::payload(obj, |d: &mut ExceptionData| {
        d.name = n;
        d.reason = r;
    });
    objc::autorelease(obj)
}

/// Raises a new NSException from a host function called by app code (see
/// [`objc::raise`]).
pub fn raise(m: &mut dyn Machine, name: &str, reason: &str) -> Result<()> {
    let e = exception(name, reason);
    objc::raise(m, e)
}

fn field(m: &mut dyn Machine, f: fn(&ExceptionData) -> Id) -> Result<()> {
    let v = objc::try_payload(m.x(0), |d: &mut ExceptionData| f(d)).unwrap_or(0);
    ret(m, v)
}

fn init(m: &mut dyn Machine) -> Result<()> {
    let (obj, name, reason, info) = (m.x(0), m.x(2), m.x(3), m.x(4));
    let name = objc::send(m, name, "copy", &[])?;
    let reason = objc::send(m, reason, "copy", &[])?;
    let info = objc::retain(info);
    objc::payload(obj, |d: &mut ExceptionData| {
        d.name = name;
        d.reason = reason;
        d.user_info = info;
    });
    ret(m, obj)
}

fn with_name(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    let obj = objc::alloc_instance(m, cls)?;
    m.set_x(0, obj);
    init(m)?;
    ret(m, objc::autorelease(obj))
}

/// The variadic arguments of a call, which Apple's arm64 convention puts
/// on the stack, eight bytes each.
/// The variadic arguments, which on arm64 Apple platforms are passed on
/// the stack, eight bytes each.
fn stack_args(m: &dyn Machine) -> VaList {
    VaList(m.sp())
}

fn raise_format(m: &mut dyn Machine) -> Result<()> {
    // +raise:format:, ...
    let name = string_value(m.x(2)).unwrap_or_default();
    let format = string_value(m.x(3)).unwrap_or_default();
    let mut args = stack_args(m);
    let reason = nsstring::format(m, &format, &mut args)?;
    raise(m, &name, &reason)
}

fn raise_self(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    objc::raise(m, obj)
}

fn description(m: &mut dyn Machine) -> Result<()> {
    let reason = objc::try_payload(m.x(0), |d: &mut ExceptionData| d.reason).unwrap_or(0);
    ret(m, reason)
}

fn assertion_failure(m: &mut dyn Machine, place: String, format: Id) -> Result<()> {
    let format = string_value(format).unwrap_or_default();
    let mut args = stack_args(m);
    let reason = nsstring::format(m, &format, &mut args)?;
    crate::env::log(&format!("*** Assertion failure in {place}"));
    raise(m, INTERNAL_INCONSISTENCY, &reason)
}

fn handle_method_failure(m: &mut dyn Machine) -> Result<()> {
    // handleFailureInMethod:object:file:lineNumber:description:, ...
    let (sel, obj, file, line, format) = (m.x(2), m.x(3), m.x(4), m.x(5), m.x(6));
    let cls = objc::class_name(objc::isa(obj));
    let place = format!(
        "-[{cls} {}], {}:{line}",
        objc::sel_name(sel),
        string_value(file).unwrap_or_default()
    );
    assertion_failure(m, place, format)
}

fn handle_function_failure(m: &mut dyn Machine) -> Result<()> {
    // handleFailureInFunction:file:lineNumber:description:, ...
    let (func, file, line, format) = (m.x(2), m.x(3), m.x(4), m.x(5));
    let place = format!(
        "{}(), {}:{line}",
        string_value(func).unwrap_or_default(),
        string_value(file).unwrap_or_default()
    );
    assertion_failure(m, place, format)
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSException", Some(nsobject), true);
    let handler = define_class("NSAssertionHandler", Some(nsobject), false);
    let current = objc::make_immortal(objc::create_instance(handler));
    CLASSES.with(|c| c.set((cls, handler, current)));
    for (sel, f) in [
        ("exceptionWithName:reason:userInfo:", with_name as HostFn),
        ("raise:format:", raise_format),
    ] {
        cm(cls, sel, f);
    }
    for (sel, f) in [
        ("initWithName:reason:userInfo:", init as HostFn),
        ("name", |m| field(m, |d| d.name)),
        ("reason", |m| field(m, |d| d.reason)),
        ("userInfo", |m| field(m, |d| d.user_info)),
        ("raise", raise_self),
        ("description", description),
        ("callStackSymbols", |m| ret(m, super::array(&[]))),
        ("callStackReturnAddresses", |m| ret(m, super::array(&[]))),
    ] {
        im(cls, sel, f);
    }
    cm(handler, "currentHandler", |m| {
        ret(m, CLASSES.with(|c| c.get()).2)
    });
    im(
        handler,
        "handleFailureInMethod:object:file:lineNumber:description:",
        handle_method_failure,
    );
    im(
        handler,
        "handleFailureInFunction:file:lineNumber:description:",
        handle_function_failure,
    );
}

pub(crate) fn data() -> Vec<(&'static str, u64)> {
    let mut v: Vec<(&'static str, u64)> = NAMES
        .iter()
        .map(|&n| {
            let p = mem::leak(8);
            // SAFETY: a fresh 8-byte allocation.
            unsafe { mem::write(p, super::static_string(n)) };
            (Box::leak(format!("_{n}").into_boxed_str()) as &str, p)
        })
        .collect();
    v.push((
        "_OBJC_EHTYPE_$_NSException",
        objc::ehtype(CLASSES.with(|c| c.get()).0),
    ));
    v
}
