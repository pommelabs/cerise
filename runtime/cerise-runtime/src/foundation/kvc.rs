//! Key-value coding on NSObject: `valueForKey:`, `setValue:forKey:` and
//! their key-path forms, through accessor methods or instance variables,
//! boxing scalars in NSNumber as Foundation does. Also the IMP lookups
//! `methodForSelector:` and `instanceMethodForSelector:`.

use cerise_abi::{HostFn, Machine, Result};

use super::value::{self, Number};
use super::{ret, string, string_value};
use crate::mem;
use crate::objc::{self, Class, Id};

const DATA_MASK: u64 = 0x0000_7fff_ffff_fff8;

/// The value type of an `@encode` string, past any qualifiers.
fn base_type(enc: &str) -> u8 {
    enc.bytes()
        .find(|b| !b"rnNoORV".contains(b))
        .unwrap_or(b'v')
}

/// The return type and argument types of a method type string such as
/// `v24@0:8@16`.
fn signature(types: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut chars = types.as_bytes().iter().peekable();
    while let Some(&c) = chars.next() {
        if b"rnNoORV".contains(&c) {
            continue;
        }
        out.push(c);
        // Skip a type's nested parts and its offset digits.
        let (open, close) = match c {
            b'{' => (b'{', b'}'),
            b'(' => (b'(', b')'),
            b'[' => (b'[', b']'),
            _ => (0, 0),
        };
        if open != 0 {
            let mut depth = 1;
            for &d in chars.by_ref() {
                if d == open {
                    depth += 1;
                } else if d == close {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
            }
        } else if c == b'@' && chars.peek() == Some(&&b'"') {
            chars.next();
            for &d in chars.by_ref() {
                if d == b'"' {
                    break;
                }
            }
        } else if c == b'^' {
            // The pointee type.
            chars.next();
        }
        while chars.peek().is_some_and(|d| d.is_ascii_digit()) {
            chars.next();
        }
    }
    out
}

fn types_of(cls: Class, sel: u64) -> Vec<u8> {
    objc::method_types(cls, sel)
        // SAFETY: method types are C strings.
        .map(|t| signature(&unsafe { mem::cstr(t) }))
        .unwrap_or_default()
}

/// An instance variable of `cls` or a superclass: offset and type.
fn ivar(mut cls: Class, name: &str) -> Option<(u64, u8)> {
    while cls != 0 {
        // SAFETY: an image class's class_ro and ivar list are mapped; a
        // runtime class has no ro list.
        unsafe {
            let data = mem::read::<u64>(cls + 32) & DATA_MASK;
            let list = if data == 0 {
                0
            } else {
                mem::read::<u64>(data + 48)
            };
            if list != 0 && data > 0x1000 {
                let entsize = mem::read::<u32>(list) as u64;
                let count = mem::read::<u32>(list + 4) as u64;
                for i in 0..count {
                    let iv = list + 8 + i * entsize;
                    let n = mem::read::<u64>(iv + 8);
                    if n != 0 && mem::cstr(n) == name {
                        let off_ptr = mem::read::<u64>(iv);
                        let off = if off_ptr == 0 {
                            0
                        } else {
                            mem::read::<i32>(off_ptr) as u64
                        };
                        let ty = mem::read::<u64>(iv + 16);
                        let t = if ty == 0 {
                            b'@'
                        } else {
                            base_type(&mem::cstr(ty))
                        };
                        return Some((off, t));
                    }
                }
            }
        }
        cls = objc::superclass(cls);
    }
    None
}

fn capitalized(key: &str) -> String {
    let mut c = key.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Boxes a scalar result (in `x0` or `d0`) of type `t`.
fn boxed(m: &mut dyn Machine, t: u8, x: u64) -> Id {
    match t {
        b'@' | b'#' => x,
        b'd' => value::number(Number::double(m.d(0))),
        b'f' => value::number(Number::double(
            f32::from_bits(m.d(0).to_bits() as u32) as f64
        )),
        b'B' => value::boolean(x & 0xff != 0),
        b'c' => value::number(Number::int(x as i8 as i64)),
        b's' => value::number(Number::int(x as i16 as i64)),
        b'i' | b'l' => value::number(Number::int(x as i32 as i64)),
        b'C' => value::number(Number::int(x as u8 as i64)),
        b'S' => value::number(Number::int(x as u16 as i64)),
        b'I' | b'L' => value::number(Number::int(x as u32 as i64)),
        _ => value::number(Number::int(x as i64)),
    }
}

fn read_ivar(obj: Id, off: u64, t: u8) -> (u64, f64) {
    let p = obj + off;
    // SAFETY: the ivar lies inside the object.
    unsafe {
        match t {
            b'c' | b'C' | b'B' => (mem::read::<u8>(p) as u64, 0.0),
            b's' | b'S' => (mem::read::<u16>(p) as u64, 0.0),
            b'i' | b'I' | b'l' | b'L' => (mem::read::<u32>(p) as u64, 0.0),
            b'f' => (0, mem::read::<f32>(p) as f64),
            b'd' => (0, mem::read::<f64>(p)),
            _ => (mem::read::<u64>(p), 0.0),
        }
    }
}

/// The scalar inside an NSNumber (or 0 for nil), as integer bits or a double.
fn unboxed(v: Id, t: u8) -> (u64, f64) {
    let n = value::number_value(v);
    match t {
        b'd' | b'f' => (0, n.map_or(0.0, Number::as_f64)),
        b'B' => (n.is_some_and(Number::as_bool) as u64, 0.0),
        _ => (n.map_or(0, |n| n.as_i64() as u64), 0.0),
    }
}

fn undefined_key(m: &mut dyn Machine, obj: Id, key: &str) -> Result<()> {
    let reason = format!(
        "[<{} {obj:#x}> valueForUndefinedKey:]: this class is not key value coding-compliant for the key {key}.",
        objc::class_name(objc::isa(obj))
    );
    super::exception::raise(m, "NSUnknownKeyException", &reason)
}

/// The value for `key`, or 0 when `obj` has no such key. `valueForKey:`
/// raises for a missing key instead; observers that ask for old and new
/// values see nil.
pub(crate) fn value_for_key(m: &mut dyn Machine, obj: Id, key: &str) -> Result<Id> {
    Ok(lookup_value(m, obj, key)?.unwrap_or(0))
}

/// The value for `key`, or `None` when `obj` has neither an accessor, an
/// instance variable nor its own `valueForUndefinedKey:` for it. Raising is
/// left to the caller, because it has to be the last thing a host function
/// does.
fn lookup_value(m: &mut dyn Machine, obj: Id, key: &str) -> Result<Option<Id>> {
    if obj == 0 {
        return Ok(Some(0));
    }
    let cls = objc::isa(obj);
    let cap = capitalized(key);
    for getter in [
        key.to_owned(),
        format!("get{cap}"),
        format!("is{cap}"),
        format!("_{key}"),
    ] {
        let sel = objc::sel(&getter);
        if objc::responds_to(obj, sel) {
            let t = types_of(cls, sel).first().copied().unwrap_or(b'@');
            let x = objc::send(m, obj, &getter, &[])?;
            return Ok(Some(boxed(m, t, x)));
        }
    }
    for name in [
        format!("_{key}"),
        format!("_is{cap}"),
        key.to_owned(),
        format!("is{cap}"),
    ] {
        if let Some((off, t)) = ivar(cls, &name) {
            let (x, d) = read_ivar(obj, off, t);
            m.set_d(0, d);
            return Ok(Some(boxed(m, t, x)));
        }
    }
    let k = string(key);
    if objc::responds_to(obj, objc::sel("valueForUndefinedKey:"))
        && objc::lookup(cls, objc::sel("valueForUndefinedKey:"))
            != objc::lookup(super::nsobject(), objc::sel("valueForUndefinedKey:"))
    {
        return objc::send(m, obj, "valueForUndefinedKey:", &[k]).map(Some);
    }
    Ok(None)
}

pub(crate) fn set_value_for_key(m: &mut dyn Machine, obj: Id, value: Id, key: &str) -> Result<()> {
    if obj == 0 {
        return Ok(());
    }
    let cls = objc::isa(obj);
    let cap = capitalized(key);
    for setter in [format!("set{cap}:"), format!("_set{cap}:")] {
        let sel = objc::sel(&setter);
        if objc::responds_to(obj, sel) {
            let t = types_of(cls, sel).get(3).copied().unwrap_or(b'@');
            if t == b'@' || t == b'#' {
                objc::send(m, obj, &setter, &[value])?;
            } else {
                let (x, d) = unboxed(value, t);
                if t == b'f' {
                    let bits = (d as f32).to_bits() as u64;
                    objc::send_f(m, obj, &setter, &[], &[f64::from_bits(bits)])?;
                } else if t == b'd' {
                    objc::send_f(m, obj, &setter, &[], &[d])?;
                } else {
                    objc::send(m, obj, &setter, &[x])?;
                }
            }
            return Ok(());
        }
    }
    for name in [
        format!("_{key}"),
        format!("_is{cap}"),
        key.to_owned(),
        format!("is{cap}"),
    ] {
        if let Some((off, t)) = ivar(cls, &name) {
            let p = obj + off;
            // SAFETY: the ivar lies inside the object.
            unsafe {
                match t {
                    b'@' => {
                        let old: u64 = mem::read(p);
                        mem::write(p, objc::retain(value));
                        objc::release(m, old)?;
                    }
                    b'c' | b'C' | b'B' => mem::write(p, unboxed(value, t).0 as u8),
                    b's' | b'S' => mem::write(p, unboxed(value, t).0 as u16),
                    b'i' | b'I' | b'l' | b'L' => mem::write(p, unboxed(value, t).0 as u32),
                    b'f' => mem::write(p, unboxed(value, t).1 as f32),
                    b'd' => mem::write(p, unboxed(value, t).1),
                    _ => mem::write(p, unboxed(value, t).0),
                }
            }
            return Ok(());
        }
    }
    let k = string(key);
    if objc::lookup(cls, objc::sel("setValue:forUndefinedKey:"))
        != objc::lookup(super::nsobject(), objc::sel("setValue:forUndefinedKey:"))
    {
        objc::send(m, obj, "setValue:forUndefinedKey:", &[value, k])?;
        return Ok(());
    }
    let reason = format!(
        "[<{} {obj:#x}> setValue:forUndefinedKey:]: this class is not key value coding-compliant for the key {key}.",
        objc::class_name(cls)
    );
    super::exception::raise(m, "NSUnknownKeyException", &reason)
}

fn key_arg(m: &dyn Machine, i: usize) -> String {
    string_value(m.x(i)).unwrap_or_default()
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im};
    for (sel, f) in [
        (
            "valueForKey:",
            (|m: &mut dyn Machine| {
                let (obj, key) = (m.x(0), key_arg(m, 2));
                match lookup_value(m, obj, &key)? {
                    Some(v) => ret(m, v),
                    None => undefined_key(m, obj, &key),
                }
            }) as HostFn,
        ),
        ("setValue:forKey:", |m| {
            let (obj, v, key) = (m.x(0), m.x(2), key_arg(m, 3));
            set_value_for_key(m, obj, v, &key)
        }),
        ("valueForKeyPath:", |m| {
            let (mut obj, path) = (m.x(0), key_arg(m, 2));
            for key in path.split('.') {
                obj = objc::send(m, obj, "valueForKey:", &[string(key)])?;
            }
            ret(m, obj)
        }),
        ("setValue:forKeyPath:", |m| {
            let (mut obj, v, path) = (m.x(0), m.x(2), key_arg(m, 3));
            let mut keys: Vec<&str> = path.split('.').collect();
            let last = keys.pop().unwrap_or("");
            for key in keys {
                obj = objc::send(m, obj, "valueForKey:", &[string(key)])?;
            }
            objc::send(m, obj, "setValue:forKey:", &[v, string(last)])?;
            Ok(())
        }),
        ("valueForUndefinedKey:", |m| {
            let (obj, key) = (m.x(0), key_arg(m, 2));
            undefined_key(m, obj, &key)
        }),
        ("setValue:forUndefinedKey:", |m| {
            let (obj, key) = (m.x(0), key_arg(m, 3));
            let reason = format!(
                "[<{} {obj:#x}> setValue:forUndefinedKey:]: this class is not key value coding-compliant for the key {key}.",
                objc::class_name(objc::isa(obj))
            );
            super::exception::raise(m, "NSUnknownKeyException", &reason)
        }),
        ("setNilValueForKey:", |m| {
            let key = key_arg(m, 2);
            super::exception::raise(
                m,
                super::exception::INVALID_ARGUMENT,
                &format!("could not set nil as the value for the key {key}."),
            )
        }),
        ("setValuesForKeysWithDictionary:", |m| {
            let (obj, dict) = (m.x(0), m.x(2));
            for (k, v) in super::entries(dict) {
                let v = if v == value::null() { 0 } else { v };
                objc::send(m, obj, "setValue:forKey:", &[v, k])?;
            }
            Ok(())
        }),
        ("dictionaryWithValuesForKeys:", |m| {
            let (obj, keys) = (m.x(0), m.x(2));
            let mut pairs = Vec::new();
            for k in super::items(keys) {
                let v = objc::send(m, obj, "valueForKey:", &[k])?;
                pairs.push((k, if v == 0 { value::null() } else { v }));
            }
            let d = super::collections::dictionary(m, &pairs)?;
            ret(m, d)
        }),
        ("methodForSelector:", |m| {
            let (obj, sel) = (m.x(0), m.x(2));
            let imp = objc::lookup(objc::isa(obj), sel).unwrap_or(0);
            ret(m, imp)
        }),
    ] {
        im(nsobject, sel, f);
    }
    for (sel, f) in [
        (
            "instanceMethodForSelector:",
            (|m: &mut dyn Machine| {
                let (cls, sel) = (m.x(0), m.x(2));
                let imp = objc::lookup(cls, sel).unwrap_or(0);
                ret(m, imp)
            }) as HostFn,
        ),
        ("methodForSelector:", |m| {
            let (cls, sel) = (m.x(0), m.x(2));
            let imp = objc::lookup(objc::isa(cls), sel).unwrap_or(0);
            ret(m, imp)
        }),
    ] {
        cm(nsobject, sel, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures() {
        assert_eq!(signature("v24@0:8@16"), b"v@:@");
        assert_eq!(signature("B16@0:8"), b"B@:");
        assert_eq!(signature("v32@0:8{CGSize=dd}16"), b"v@:{");
        assert_eq!(signature("@\"NSString\"16@0:8"), b"@@:");
        assert_eq!(signature("v20@0:8r^v16"), b"v@:^");
    }
}
