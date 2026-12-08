//! Foundation and the parts of CoreFoundation it needs: `NSObject`'s
//! methods, strings and the basic collections.
//!
//! Strings use the constant `CFString` layout that compilers emit for
//! `@"..."` literals, so literals from an app image and strings made at run
//! time are read the same way:
//!
//! ```text
//! { isa, u64 flags, const char *bytes, u64 length }
//! ```
//!
//! Flags `0x7c8` mean 8-bit bytes (the runtime stores UTF-8) and `0x7d0`
//! means UTF-16 units; `length` counts bytes or units respectively.

use cerise_abi::{Machine, Result, Trap};

use crate::mem;
use crate::objc::{self, Class, Id};

pub mod archiver;
pub mod attributed;
pub mod calendar;
pub mod collections;
pub mod cookies;
pub mod data;
pub mod date;
pub mod defaults;
pub mod error;
pub mod exception;
pub mod filehandle;
pub mod http;
pub mod indexpath;
pub mod indexset;
pub mod invocation;
pub mod json;
pub mod kvc;
pub mod kvo;
pub mod lock;
pub mod maptable;
pub mod misc;
pub mod notification;
pub mod nsstring;
pub mod operation;
pub mod predicate;
pub mod processinfo;
pub mod props;
pub mod proxy;
pub mod regex;
pub mod runloop;
pub mod thread;
pub mod undo;
pub mod url;
pub mod urlcomponents;
pub mod urlconnection;
pub mod urlsession;
pub mod value;
pub mod xmlparser;

const STRING_SIZE: usize = 32;
const FLAGS_8BIT: u64 = 0x7c8;
const FLAGS_UTF16: u64 = 0x7d0;

#[derive(Clone, Copy)]
struct Classes {
    nsobject: Class,
    string: Class,
    mutable_string: Class,
    constant_string: Class,
}

crate::process_local! {
    static CLASSES: crate::process::Cell<Option<Classes>> = const { crate::process::Cell::new(None) };
}

fn classes() -> Classes {
    CLASSES.with(|c| c.get()).expect("foundation not set up")
}

pub fn nsobject() -> Class {
    classes().nsobject
}

/// The class `@"..."` literals point at (`__CFConstantStringClassReference`).
pub fn constant_string_class() -> Class {
    classes().constant_string
}

pub(crate) fn is_constant_string(obj: Id) -> bool {
    CLASSES
        .with(|c| c.get())
        .is_some_and(|c| objc::isa(obj) == c.constant_string)
}

fn is_string(obj: Id) -> bool {
    obj != 0 && objc::is_subclass(objc::isa(obj), classes().string)
}

/// Frees the bytes of a string made at run time. Strings of Swift classes
/// (Swift's own bridged `__StringStorage`, which subclasses `NSString`)
/// keep their storage in their own layout, so they are left alone.
pub(crate) fn free_string_storage(obj: Id) {
    if !is_string(obj) || is_constant_string(obj) || objc::is_swift_class(objc::isa(obj)) {
        return;
    }
    // SAFETY: run-time strings have the layout at the top of this module
    // and own their byte buffer.
    unsafe {
        let flags = mem::read::<u64>(obj + 8) & 0xffff;
        if flags == FLAGS_8BIT || flags == FLAGS_UTF16 {
            mem::free(mem::read::<u64>(obj + 16));
        }
    }
}

/// The contents of an `NSString`, or `None` if `obj` is not one.
pub fn string_value(obj: Id) -> Option<String> {
    if !is_string(obj) {
        return None;
    }
    // SAFETY: strings have the layout described at the top of this module.
    unsafe {
        let flags: u64 = mem::read(obj + 8);
        let ptr: u64 = mem::read(obj + 16);
        let len: u64 = mem::read(obj + 24);
        if flags & 0xffff == FLAGS_UTF16 {
            let units: Vec<u16> = (0..len).map(|i| mem::read::<u16>(ptr + 2 * i)).collect();
            Some(String::from_utf16_lossy(&units))
        } else {
            Some(String::from_utf8_lossy(&mem::bytes(ptr, len as usize)).into_owned())
        }
    }
}

fn init_string(obj: Id, s: &str) {
    let bytes = mem::alloc(s.len() + 1);
    // SAFETY: `obj` is a string instance, `bytes` has room for `s` plus NUL.
    unsafe {
        std::ptr::copy_nonoverlapping(s.as_ptr(), bytes as *mut u8, s.len());
        let old: u64 = mem::read(obj + 16);
        mem::free(old);
        mem::write(obj + 8, FLAGS_8BIT);
        mem::write(obj + 16, bytes);
        mem::write(obj + 24, s.len() as u64);
    }
}

/// Makes a new `NSString` with a retain count of one.
pub fn new_string(s: &str) -> Id {
    let obj = objc::create_instance(classes().string);
    init_string(obj, s);
    obj
}

/// Makes an autoreleased `NSString`.
pub fn string(s: &str) -> Id {
    objc::autorelease(new_string(s))
}

/// Makes a string that is never freed, for framework constants.
pub fn static_string(s: &str) -> Id {
    let obj = mem::leak(STRING_SIZE);
    let bytes = mem::leak_cstr(s);
    // SAFETY: fresh allocation with the string layout.
    unsafe {
        mem::write(obj, classes().constant_string);
        mem::write(obj + 8, FLAGS_8BIT);
        mem::write(obj + 16, bytes);
        mem::write(obj + 24, s.len() as u64);
    }
    obj
}

/// `const NSString *` symbols: each points at a constant string.
pub(crate) fn string_constants(list: &[(&'static str, &str)]) -> Vec<(&'static str, u64)> {
    list.iter()
        .map(|&(sym, value)| {
            let p = mem::leak(8);
            // SAFETY: a fresh 8-byte allocation.
            unsafe { mem::write(p, static_string(value)) };
            (sym, p)
        })
        .collect()
}

/// Approximates `-description` without sending a message.
pub fn describe(obj: Id) -> String {
    if obj == 0 {
        return "(null)".into();
    }
    string_value(obj).unwrap_or_else(|| format!("<{}: {obj:#x}>", objc::class_name(objc::isa(obj))))
}

// ---- Collections -----------------------------------------------------------

pub use collections::{array, entries, items, set, ArrayData, DictionaryData};

/// The immortal empty array that `@[]` loads from `__NSArray0__`.
pub fn empty_array() -> Id {
    objc::make_immortal(objc::create_instance(collections::classes().array))
}

/// The immortal empty dictionary that `@{}` loads from `__NSDictionary0__`.
pub fn empty_dictionary() -> Id {
    let obj = objc::create_instance(collections::classes().dictionary);
    objc::payload(obj, |_: &mut DictionaryData| ());
    objc::make_immortal(obj)
}

fn objects_equal(a: Id, b: Id) -> bool {
    if a == b {
        return true;
    }
    match (string_value(a), string_value(b)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

// ---- Method implementations ------------------------------------------------

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn ret_bool(m: &mut dyn Machine, v: bool) -> Result<()> {
    ret(m, v as u64)
}

fn returns_self(m: &mut dyn Machine) -> Result<()> {
    let v = m.x(0);
    ret(m, v)
}

fn class_alloc(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    let obj = objc::alloc_instance(m, cls)?;
    ret(m, obj)
}

fn class_new(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    let obj = objc::send(m, cls, "alloc", &[])?;
    let v = objc::send(m, obj, "init", &[])?;
    ret(m, v)
}

fn class_superclass(m: &mut dyn Machine) -> Result<()> {
    let v = objc::superclass(m.x(0));
    ret(m, v)
}

fn class_description(m: &mut dyn Machine) -> Result<()> {
    let name = objc::class_name(m.x(0));
    ret(m, string(&name))
}

fn class_is_subclass(m: &mut dyn Machine) -> Result<()> {
    let v = objc::is_subclass(m.x(0), m.x(2));
    ret_bool(m, v)
}

fn class_instances_respond(m: &mut dyn Machine) -> Result<()> {
    let v = objc::lookup(m.x(0), m.x(2)).is_some();
    ret_bool(m, v)
}

fn obj_class(m: &mut dyn Machine) -> Result<()> {
    let v = objc::isa(m.x(0));
    ret(m, v)
}

fn obj_superclass(m: &mut dyn Machine) -> Result<()> {
    let v = objc::superclass(objc::isa(m.x(0)));
    ret(m, v)
}

fn obj_is_kind_of(m: &mut dyn Machine) -> Result<()> {
    let v = objc::is_subclass(objc::isa(m.x(0)), m.x(2));
    ret_bool(m, v)
}

fn obj_is_member_of(m: &mut dyn Machine) -> Result<()> {
    let v = objc::isa(m.x(0)) == m.x(2);
    ret_bool(m, v)
}

fn obj_responds_to(m: &mut dyn Machine) -> Result<()> {
    let v = objc::responds_to(m.x(0), m.x(2));
    ret_bool(m, v)
}

fn obj_conforms_to(m: &mut dyn Machine) -> Result<()> {
    let v = objc::conforms_to(objc::isa(m.x(0)), m.x(2));
    ret_bool(m, v)
}

fn class_conforms_to(m: &mut dyn Machine) -> Result<()> {
    let v = objc::conforms_to(m.x(0), m.x(2));
    ret_bool(m, v)
}

fn obj_retain(m: &mut dyn Machine) -> Result<()> {
    let v = objc::retain(m.x(0));
    ret(m, v)
}

fn obj_release(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    objc::release(m, obj)
}

fn obj_autorelease(m: &mut dyn Machine) -> Result<()> {
    let v = objc::autorelease(m.x(0));
    ret(m, v)
}

fn obj_retain_count(m: &mut dyn Machine) -> Result<()> {
    let v = objc::retain_count(m.x(0));
    ret(m, v)
}

fn obj_dealloc(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    objc::dispose(m, obj)
}

fn obj_hash(m: &mut dyn Machine) -> Result<()> {
    let v = m.x(0);
    ret(m, v)
}

fn obj_is_equal(m: &mut dyn Machine) -> Result<()> {
    let v = m.x(0) == m.x(2);
    ret_bool(m, v)
}

fn obj_description(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let s = format!("<{}: {obj:#x}>", objc::class_name(objc::isa(obj)));
    ret(m, string(&s))
}

fn obj_copy(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let v = objc::send(m, obj, "copyWithZone:", &[0])?;
    ret(m, v)
}

fn obj_mutable_copy(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let v = objc::send(m, obj, "mutableCopyWithZone:", &[0])?;
    ret(m, v)
}

/// `performSelector:` and friends: sends the selector as `objc_msgSend`
/// would, so forwarding and exceptions behave the same.
fn obj_perform(m: &mut dyn Machine) -> Result<()> {
    let (sel, a, b) = (m.x(2), m.x(3), m.x(4));
    m.set_x(1, sel);
    m.set_x(2, a);
    m.set_x(3, b);
    objc::objc_msg_send(m)
}

// Strings

fn string_alloc(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    // Abstract NSString allocations become concrete strings.
    let cls = if cls == classes().constant_string {
        classes().string
    } else {
        cls
    };
    let obj = objc::create_instance(cls);
    init_string(obj, "");
    ret(m, obj)
}

fn string_init_utf8(m: &mut dyn Machine) -> Result<()> {
    let (obj, p) = (m.x(0), m.x(2));
    if p == 0 {
        objc::release(m, obj)?;
        return ret(m, 0);
    }
    // SAFETY: x2 is a C string.
    let s = unsafe { mem::cstr(p) };
    init_string(obj, &s);
    ret(m, obj)
}

fn string_init_with_string(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    let s = string_value(other).unwrap_or_default();
    init_string(obj, &s);
    ret(m, obj)
}

fn string_with_utf8(m: &mut dyn Machine) -> Result<()> {
    let p = m.x(2);
    if p == 0 {
        return ret(m, 0);
    }
    // SAFETY: x2 is a C string.
    let s = unsafe { mem::cstr(p) };
    ret(m, string(&s))
}

fn string_with_string(m: &mut dyn Machine) -> Result<()> {
    let s = string_value(m.x(2)).unwrap_or_default();
    ret(m, string(&s))
}

fn string_string(m: &mut dyn Machine) -> Result<()> {
    ret(m, string(""))
}

fn string_length(m: &mut dyn Machine) -> Result<()> {
    let s = string_value(m.x(0)).unwrap_or_default();
    ret(m, s.encode_utf16().count() as u64)
}

fn string_character_at(m: &mut dyn Machine) -> Result<()> {
    let (obj, i) = (m.x(0), m.x(2));
    let s = string_value(obj).unwrap_or_default();
    match s.encode_utf16().nth(i as usize) {
        Some(c) => ret(m, c as u64),
        None => Err(Trap::Crash(format!(
            "-[NSString characterAtIndex:]: index {i} out of bounds"
        ))),
    }
}

fn string_utf8(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let s = string_value(obj).unwrap_or_default();
    // The buffer lives as long as the autorelease pool, like iOS's.
    let holder = new_string(&s);
    objc::autorelease(holder);
    // SAFETY: run-time strings are NUL-terminated.
    let p: u64 = unsafe { mem::read(holder + 16) };
    ret(m, p)
}

fn string_is_equal(m: &mut dyn Machine) -> Result<()> {
    let v = objects_equal(m.x(0), m.x(2));
    ret_bool(m, v)
}

fn string_hash(m: &mut dyn Machine) -> Result<()> {
    let s = string_value(m.x(0)).unwrap_or_default();
    ret(m, collections::string_hash(&s))
}

fn string_copy(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if objc::isa(obj) == classes().mutable_string {
        let s = string_value(obj).unwrap_or_default();
        return ret(m, new_string(&s));
    }
    ret(m, objc::retain(obj))
}

fn string_mutable_copy(m: &mut dyn Machine) -> Result<()> {
    let s = string_value(m.x(0)).unwrap_or_default();
    let obj = objc::create_instance(classes().mutable_string);
    init_string(obj, &s);
    ret(m, obj)
}

fn string_append(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    let s = string_value(obj).unwrap_or_default() + &string_value(other).unwrap_or_default();
    init_string(obj, &s);
    Ok(())
}

fn string_by_appending(m: &mut dyn Machine) -> Result<()> {
    let s = string_value(m.x(0)).unwrap_or_default() + &string_value(m.x(2)).unwrap_or_default();
    ret(m, string(&s))
}

// Functions

pub(crate) fn ns_string_from_class(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    ret(
        m,
        if cls == 0 {
            0
        } else {
            string(&objc::class_name(cls))
        },
    )
}

pub(crate) fn ns_class_from_string(m: &mut dyn Machine) -> Result<()> {
    let name = string_value(m.x(0)).unwrap_or_default();
    let cls = objc::api::look_up_class(m, &name)?;
    ret(m, cls)
}

pub(crate) fn ns_string_from_selector(m: &mut dyn Machine) -> Result<()> {
    let sel = m.x(0);
    ret(
        m,
        if sel == 0 {
            0
        } else {
            string(&objc::sel_name(sel))
        },
    )
}

pub(crate) fn ns_selector_from_string(m: &mut dyn Machine) -> Result<()> {
    let s = m.x(0);
    let v = string_value(s).map(|n| objc::sel(&n)).unwrap_or(0);
    ret(m, v)
}

/// `NSLog(NSString *format, ...)`. On arm64 iOS, variadic arguments are
/// passed on the stack, eight bytes each.
pub(crate) fn ns_log(m: &mut dyn Machine) -> Result<()> {
    let format = string_value(m.x(0)).unwrap_or_default();
    let mut next = m.sp();
    let mut arg = || {
        // SAFETY: the caller pushed one 8-byte slot per variadic argument.
        let v: u64 = unsafe { mem::read(next) };
        next += 8;
        v
    };
    let text = format_objc(&format, &mut arg);
    crate::env::log(&text);
    Ok(())
}

/// `NSLogv(format, args)`: like `NSLog`, with the arguments in a `va_list`,
/// which on arm64 Apple platforms points at consecutive 8-byte slots.
pub(crate) fn ns_logv(m: &mut dyn Machine) -> Result<()> {
    let format = string_value(m.x(0)).unwrap_or_default();
    let mut next = m.x(1);
    let mut arg = || {
        // SAFETY: a Darwin arm64 va_list is a pointer to 8-byte argument slots.
        let v: u64 = unsafe { mem::read(next) };
        next += 8;
        v
    };
    let text = format_objc(&format, &mut arg);
    crate::env::log(&text);
    Ok(())
}

/// Formats a printf-style string with `%@` support.
pub fn format_objc(format: &str, arg: &mut dyn FnMut() -> u64) -> String {
    let mut out = String::new();
    let mut chars = format.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let mut spec = String::new();
        while let Some(&n) = chars.peek() {
            chars.next();
            spec.push(n);
            if n.is_ascii_alphabetic() && !matches!(n, 'l' | 'h' | 'q' | 'z' | 't' | 'j')
                || n == '@'
                || n == '%'
            {
                break;
            }
        }
        match spec.chars().last() {
            Some('%') => out.push('%'),
            Some('@') => out.push_str(&describe(arg())),
            Some('d') | Some('i') => {
                let v = arg();
                if spec.contains('l') || spec.contains('q') || spec.contains('z') {
                    out.push_str(&(v as i64).to_string())
                } else {
                    out.push_str(&(v as i32).to_string())
                }
            }
            Some('u') => out.push_str(&arg().to_string()),
            Some('x') => out.push_str(&format!("{:x}", arg())),
            Some('X') => out.push_str(&format!("{:X}", arg())),
            Some('p') => out.push_str(&format!("{:#x}", arg())),
            Some('f') | Some('g') | Some('e') => out.push_str(&f64::from_bits(arg()).to_string()),
            Some('s') => out.push_str(&unsafe { mem::cstr(arg()) }),
            Some('c') => out.push(arg() as u8 as char),
            _ => {
                out.push('%');
                out.push_str(&spec);
            }
        }
    }
    out
}

pub(crate) fn cf_retain(m: &mut dyn Machine) -> Result<()> {
    let v = objc::retain(m.x(0));
    ret(m, v)
}

pub(crate) fn cf_release(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    objc::release(m, obj)
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let nsobject = define_class("NSObject", None, false);
    for (sel, f) in [
        ("alloc", class_alloc as cerise_abi::HostFn),
        ("allocWithZone:", class_alloc),
        ("new", class_new),
        ("class", returns_self),
        ("self", returns_self),
        ("superclass", class_superclass),
        ("description", class_description),
        ("isSubclassOfClass:", class_is_subclass),
        ("instancesRespondToSelector:", class_instances_respond),
        ("conformsToProtocol:", class_conforms_to),
        ("retain", returns_self),
        ("release", |_: &mut dyn Machine| Ok(())),
        ("autorelease", returns_self),
        ("copy", returns_self),
        ("copyWithZone:", returns_self),
        ("initialize", |_: &mut dyn Machine| Ok(())),
        ("load", |_: &mut dyn Machine| Ok(())),
        ("classForKeyedUnarchiver", returns_self),
    ] {
        cm(nsobject, sel, f);
    }
    for (sel, f) in [
        ("init", returns_self as cerise_abi::HostFn),
        ("self", returns_self),
        ("dealloc", obj_dealloc),
        ("class", obj_class),
        ("superclass", obj_superclass),
        ("isKindOfClass:", obj_is_kind_of),
        ("isMemberOfClass:", obj_is_member_of),
        ("respondsToSelector:", obj_responds_to),
        ("conformsToProtocol:", obj_conforms_to),
        ("isProxy", |m| ret_bool(m, false)),
        ("retain", obj_retain),
        ("release", obj_release),
        ("autorelease", obj_autorelease),
        ("retainCount", obj_retain_count),
        ("hash", obj_hash),
        ("isEqual:", obj_is_equal),
        ("description", obj_description),
        ("debugDescription", obj_description),
        ("copy", obj_copy),
        ("mutableCopy", obj_mutable_copy),
        ("performSelector:", obj_perform),
        ("performSelector:withObject:", obj_perform),
        ("performSelector:withObject:withObject:", obj_perform),
        // NSCoding's defaults (NSObject+NSCoderMethods): an object codes
        // as its own class, and as itself.
        ("classForCoder", obj_class),
        ("classForKeyedArchiver", obj_class),
        ("replacementObjectForCoder:", returns_self),
        ("replacementObjectForKeyedArchiver:", returns_self),
    ] {
        im(nsobject, sel, f);
    }

    let string_cls = define_class("NSString", Some(nsobject), false);
    objc::set_instance_size(string_cls, STRING_SIZE as u32);
    let mutable_string = define_class("NSMutableString", Some(string_cls), false);
    let constant_string = define_class("__NSCFConstantString", Some(string_cls), false);
    objc::set_layout(constant_string, STRING_SIZE as u32, true);
    cm(string_cls, "alloc", string_alloc);
    cm(string_cls, "allocWithZone:", string_alloc);
    cm(string_cls, "string", string_string);
    cm(string_cls, "stringWithUTF8String:", string_with_utf8);
    cm(string_cls, "stringWithString:", string_with_string);
    for (sel, f) in [
        ("init", returns_self as cerise_abi::HostFn),
        ("initWithUTF8String:", string_init_utf8),
        ("initWithString:", string_init_with_string),
        ("length", string_length),
        ("characterAtIndex:", string_character_at),
        ("UTF8String", string_utf8),
        ("isEqual:", string_is_equal),
        ("isEqualToString:", string_is_equal),
        ("hash", string_hash),
        ("description", returns_self),
        ("copyWithZone:", string_copy),
        ("mutableCopyWithZone:", string_mutable_copy),
        ("stringByAppendingString:", string_by_appending),
    ] {
        im(string_cls, sel, f);
    }
    im(mutable_string, "appendString:", string_append);
    // Constant strings live in app images and are never retained or freed.
    im(constant_string, "retain", returns_self);
    im(constant_string, "release", |_: &mut dyn Machine| Ok(()));
    im(constant_string, "autorelease", returns_self);
    im(constant_string, "dealloc", |_: &mut dyn Machine| Ok(()));

    collections::setup(nsobject);
    collections::setup_contents_of();
    data::setup(nsobject);
    indexpath::setup(nsobject);
    indexset::setup(nsobject);
    kvc::setup(nsobject);
    attributed::setup(nsobject);
    kvo::setup(nsobject);
    defaults::setup(nsobject);

    define_class("Protocol", Some(nsobject), false);
    proxy::setup();
    lock::setup(nsobject);
    maptable::setup(nsobject);
    predicate::setup(nsobject);
    undo::setup(nsobject);
    error::setup(nsobject);
    urlsession::setup(nsobject);
    urlconnection::setup(nsobject);
    cookies::setup(nsobject);
    operation::setup(nsobject);
    notification::setup(nsobject);
    value::setup(nsobject);
    url::setup(nsobject);
    urlcomponents::setup(nsobject);
    date::setup(nsobject);
    calendar::setup(nsobject);
    archiver::setup(nsobject);
    filehandle::setup(nsobject);
    exception::setup(nsobject);
    json::setup(nsobject);
    xmlparser::setup(nsobject);
    invocation::setup(nsobject);
    runloop::setup(nsobject);
    thread::setup(nsobject);
    crate::blocks::setup(nsobject);
    crate::dispatch::setup(nsobject);

    CLASSES.with(|c| {
        c.set(Some(Classes {
            nsobject,
            string: string_cls,
            mutable_string,
            constant_string,
        }))
    });
    nsstring::setup(nsobject);
    processinfo::setup();
    misc::setup(nsobject);
    regex::setup(nsobject);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_like_nslog() {
        let mut args = vec![42u64, (-3i32) as u32 as u64, 2.5f64.to_bits()].into_iter();
        let s = format_objc("a=%d b=%i c=%.1f %%", &mut || args.next().unwrap());
        assert_eq!(s, "a=42 b=-3 c=2.5 %");
    }
}
