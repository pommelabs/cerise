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
use crate::objc::{self, Class, Id, Payload};

pub mod date;
pub mod exception;
pub mod invocation;
pub mod runloop;
pub mod thread;
pub mod url;

const STRING_SIZE: usize = 32;
const FLAGS_8BIT: u64 = 0x7c8;
const FLAGS_UTF16: u64 = 0x7d0;

#[derive(Clone, Copy)]
struct Classes {
    nsobject: Class,
    string: Class,
    mutable_string: Class,
    constant_string: Class,
    array: Class,
    mutable_array: Class,
    set: Class,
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

/// Frees the bytes of a string made at run time.
pub(crate) fn free_string_storage(obj: Id) {
    if is_string(obj) && !is_constant_string(obj) {
        // SAFETY: run-time strings own their byte buffer.
        unsafe { mem::free(mem::read::<u64>(obj + 16)) };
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

/// Approximates `-description` without sending a message.
pub fn describe(obj: Id) -> String {
    if obj == 0 {
        return "(null)".into();
    }
    string_value(obj).unwrap_or_else(|| format!("<{}: {obj:#x}>", objc::class_name(objc::isa(obj))))
}

// ---- Collections -----------------------------------------------------------

#[derive(Default)]
pub struct ArrayData {
    pub items: Vec<Id>,
}

impl Payload for ArrayData {
    fn references(&self) -> Vec<Id> {
        self.items.clone()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default)]
pub struct DictionaryData {
    pub entries: Vec<(Id, Id)>,
}

impl Payload for DictionaryData {
    fn references(&self) -> Vec<Id> {
        self.entries.iter().flat_map(|&(k, v)| [k, v]).collect()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// Makes an autoreleased array, retaining its items.
pub fn array(items: &[Id]) -> Id {
    let obj = objc::create_instance(classes().array);
    for &i in items {
        objc::retain(i);
    }
    objc::payload(obj, |a: &mut ArrayData| a.items = items.to_vec());
    objc::autorelease(obj)
}

/// The immortal empty array that `@[]` loads from `__NSArray0__`.
pub fn empty_array() -> Id {
    objc::make_immortal(objc::create_instance(classes().array))
}

/// The immortal empty dictionary that `@{}` loads from `__NSDictionary0__`.
pub fn empty_dictionary() -> Id {
    objc::make_immortal(objc::create_instance(
        objc::class_named("NSDictionary").expect("NSDictionary is defined"),
    ))
}

/// Makes an autoreleased set, retaining its items.
pub fn set(items: &[Id]) -> Id {
    let obj = objc::create_instance(classes().set);
    for &i in items {
        objc::retain(i);
    }
    objc::payload(obj, |a: &mut ArrayData| a.items = items.to_vec());
    objc::autorelease(obj)
}

fn items(obj: Id) -> Vec<Id> {
    objc::try_payload(obj, |a: &mut ArrayData| a.items.clone()).unwrap_or_default()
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
    ret(m, objc::create_instance(cls))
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
    // Protocol conformance is not tracked yet.
    ret_bool(m, false)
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
    // FNV-1a: stable and equal for equal strings, which is all callers rely on.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
    }
    ret(m, h)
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

// Arrays and sets

fn array_with_objects_count(m: &mut dyn Machine) -> Result<()> {
    let (cls, objs, count) = (m.x(0), m.x(2), m.x(3));
    // SAFETY: x2 points at `count` object pointers.
    let items: Vec<Id> = (0..count)
        .map(|i| unsafe { mem::read::<u64>(objs + 8 * i) })
        .collect();
    let obj = objc::create_instance(cls);
    for &i in &items {
        objc::retain(i);
    }
    objc::payload(obj, |a: &mut ArrayData| a.items = items);
    ret(m, objc::autorelease(obj))
}

fn array_array(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    let obj = objc::create_instance(cls);
    objc::payload(obj, |_: &mut ArrayData| ());
    ret(m, objc::autorelease(obj))
}

fn array_init(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    objc::payload(obj, |_: &mut ArrayData| ());
    ret(m, obj)
}

fn array_count(m: &mut dyn Machine) -> Result<()> {
    let v = items(m.x(0)).len() as u64;
    ret(m, v)
}

fn array_object_at(m: &mut dyn Machine) -> Result<()> {
    let (obj, i) = (m.x(0), m.x(2));
    let items = items(obj);
    match items.get(i as usize) {
        Some(&v) => ret(m, v),
        None => Err(Trap::Crash(format!(
            "-[NSArray objectAtIndex:]: index {i} beyond bounds [0 .. {}]",
            items.len() as i64 - 1
        ))),
    }
}

fn array_first(m: &mut dyn Machine) -> Result<()> {
    let v = items(m.x(0)).first().copied().unwrap_or(0);
    ret(m, v)
}

fn array_last(m: &mut dyn Machine) -> Result<()> {
    let v = items(m.x(0)).last().copied().unwrap_or(0);
    ret(m, v)
}

fn array_contains(m: &mut dyn Machine) -> Result<()> {
    let (obj, x) = (m.x(0), m.x(2));
    let v = items(obj).iter().any(|&i| objects_equal(i, x));
    ret_bool(m, v)
}

fn array_add(m: &mut dyn Machine) -> Result<()> {
    let (obj, x) = (m.x(0), m.x(2));
    if x == 0 {
        return Err(Trap::Crash(
            "-[NSMutableArray addObject:]: object cannot be nil".into(),
        ));
    }
    objc::retain(x);
    objc::payload(obj, |a: &mut ArrayData| a.items.push(x));
    Ok(())
}

fn array_copy(m: &mut dyn Machine) -> Result<()> {
    let items = items(m.x(0));
    let v = objc::retain(array(&items));
    ret(m, v)
}

fn array_mutable_copy(m: &mut dyn Machine) -> Result<()> {
    let items = items(m.x(0));
    let obj = objc::create_instance(classes().mutable_array);
    for &i in &items {
        objc::retain(i);
    }
    objc::payload(obj, |a: &mut ArrayData| a.items = items);
    ret(m, obj)
}

/// `countByEnumeratingWithState:objects:count:`, which `for ... in` uses.
fn array_fast_enumerate(m: &mut dyn Machine) -> Result<()> {
    let (obj, state, buffer, capacity) = (m.x(0), m.x(2), m.x(3), m.x(4));
    // struct NSFastEnumerationState {
    //     unsigned long state; id *itemsPtr; unsigned long *mutationsPtr; unsigned long extra[5];
    // }
    // `state` is used as the index of the next item.
    let items = items(obj);
    // SAFETY: x2 points at an NSFastEnumerationState and x3 at room for x4 objects.
    unsafe {
        let start = mem::read::<u64>(state) as usize;
        let n = items.len().saturating_sub(start).min(capacity as usize);
        for (i, &it) in items[start..start + n].iter().enumerate() {
            mem::write(buffer + 8 * i as u64, it);
        }
        mem::write(state, (start + n) as u64);
        mem::write(state + 8, buffer);
        // Point the mutation check at a word that never changes.
        mem::write(state + 16, state + 24);
        ret(m, n as u64)
    }
}

fn set_any(m: &mut dyn Machine) -> Result<()> {
    let v = items(m.x(0)).first().copied().unwrap_or(0);
    ret(m, v)
}

fn set_all_objects(m: &mut dyn Machine) -> Result<()> {
    let items = items(m.x(0));
    ret(m, array(&items))
}

// Dictionaries

fn dictionary_with_objects_keys_count(m: &mut dyn Machine) -> Result<()> {
    let (cls, objs, keys, count) = (m.x(0), m.x(2), m.x(3), m.x(4));
    let obj = objc::create_instance(cls);
    let mut entries = Vec::new();
    for i in 0..count {
        // SAFETY: x2 and x3 point at `count` object pointers each.
        let (k, v) = unsafe {
            (
                mem::read::<u64>(keys + 8 * i),
                mem::read::<u64>(objs + 8 * i),
            )
        };
        objc::retain(k);
        objc::retain(v);
        entries.push((k, v));
    }
    objc::payload(obj, |d: &mut DictionaryData| d.entries = entries);
    ret(m, objc::autorelease(obj))
}

fn dictionary_dictionary(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    let obj = objc::create_instance(cls);
    objc::payload(obj, |_: &mut DictionaryData| ());
    ret(m, objc::autorelease(obj))
}

fn dictionary_count(m: &mut dyn Machine) -> Result<()> {
    let v = objc::try_payload(m.x(0), |d: &mut DictionaryData| d.entries.len()).unwrap_or(0);
    ret(m, v as u64)
}

fn dictionary_object_for_key(m: &mut dyn Machine) -> Result<()> {
    let (obj, key) = (m.x(0), m.x(2));
    let entries =
        objc::try_payload(obj, |d: &mut DictionaryData| d.entries.clone()).unwrap_or_default();
    let v = entries
        .iter()
        .find(|&&(k, _)| objects_equal(k, key))
        .map(|&(_, v)| v)
        .unwrap_or(0);
    ret(m, v)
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
    ret(m, objc::class_named(&name).unwrap_or(0))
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
        ("retain", returns_self),
        ("release", |_: &mut dyn Machine| Ok(())),
        ("autorelease", returns_self),
        ("copy", returns_self),
        ("copyWithZone:", returns_self),
        ("initialize", |_: &mut dyn Machine| Ok(())),
        ("load", |_: &mut dyn Machine| Ok(())),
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
    ] {
        im(nsobject, sel, f);
    }

    let string_cls = define_class("NSString", Some(nsobject), false);
    objc::set_instance_size(string_cls, STRING_SIZE as u32);
    let mutable_string = define_class("NSMutableString", Some(string_cls), false);
    let constant_string = define_class("__NSCFConstantString", Some(string_cls), false);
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

    let array_cls = define_class("NSArray", Some(nsobject), true);
    let mutable_array = define_class("NSMutableArray", Some(array_cls), true);
    cm(array_cls, "array", array_array);
    cm(
        array_cls,
        "arrayWithObjects:count:",
        array_with_objects_count,
    );
    for (sel, f) in [
        ("init", array_init as cerise_abi::HostFn),
        ("count", array_count),
        ("objectAtIndex:", array_object_at),
        ("objectAtIndexedSubscript:", array_object_at),
        ("firstObject", array_first),
        ("lastObject", array_last),
        ("containsObject:", array_contains),
        ("copyWithZone:", array_copy),
        ("mutableCopyWithZone:", array_mutable_copy),
        (
            "countByEnumeratingWithState:objects:count:",
            array_fast_enumerate,
        ),
    ] {
        im(array_cls, sel, f);
    }
    im(mutable_array, "addObject:", array_add);

    let set_cls = define_class("NSSet", Some(nsobject), true);
    define_class("NSMutableSet", Some(set_cls), true);
    for (sel, f) in [
        ("count", array_count as cerise_abi::HostFn),
        ("anyObject", set_any),
        ("allObjects", set_all_objects),
        ("containsObject:", array_contains),
        (
            "countByEnumeratingWithState:objects:count:",
            array_fast_enumerate,
        ),
    ] {
        im(set_cls, sel, f);
    }

    let dict_cls = define_class("NSDictionary", Some(nsobject), true);
    define_class("NSMutableDictionary", Some(dict_cls), true);
    cm(dict_cls, "dictionary", dictionary_dictionary);
    cm(
        dict_cls,
        "dictionaryWithObjects:forKeys:count:",
        dictionary_with_objects_keys_count,
    );
    for (sel, f) in [
        ("count", dictionary_count as cerise_abi::HostFn),
        ("objectForKey:", dictionary_object_for_key),
        ("objectForKeyedSubscript:", dictionary_object_for_key),
    ] {
        im(dict_cls, sel, f);
    }

    define_class("Protocol", Some(nsobject), false);
    url::setup(nsobject);
    date::setup(nsobject);
    exception::setup(nsobject);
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
            array: array_cls,
            mutable_array,
            set: set_cls,
        }))
    });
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
