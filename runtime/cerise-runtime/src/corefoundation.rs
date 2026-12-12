//! Core Foundation's collections, strings, numbers and data, over the
//! Foundation objects they are toll-free bridged to: a `CFArrayRef` is an
//! NSArray, a `CFStringRef` an NSString, and so on. `Create` and `Copy`
//! functions return objects the caller owns, as Core Foundation's naming
//! rule says. Also a minimal NSLocale, which `CFLocale` is bridged to.

use cerise_abi::{HostFn, Machine, Result};

use crate::foundation::collections::{self, classes as collection_classes};
use crate::foundation::value::{self, Number};
use crate::foundation::{self, data as nsdata, string_value};
use crate::locale_names;
use crate::mem;
use crate::objc::{self, Class, Id};

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

// ---- Type identifiers ----------------------------------------------------------

pub(crate) const TYPE_STRING: u64 = 7;
pub(crate) const TYPE_SET: u64 = 17;
pub(crate) const TYPE_DICTIONARY: u64 = 18;
pub(crate) const TYPE_ARRAY: u64 = 19;
pub(crate) const TYPE_DATA: u64 = 20;
pub(crate) const TYPE_BOOLEAN: u64 = 21;
pub(crate) const TYPE_NUMBER: u64 = 22;
pub(crate) const TYPE_CHARACTER_SET: u64 = 25;
pub(crate) const TYPE_URL: u64 = 29;
pub(crate) const TYPE_LOCALE: u64 = 43;
pub(crate) const TYPE_ERROR: u64 = 44;
/// Types defined by other frameworks: Core Text and Core Graphics.
pub(crate) const TYPE_CT_FONT: u64 = 300;
pub(crate) const TYPE_CT_FONT_DESCRIPTOR: u64 = 301;
pub(crate) const TYPE_CT_FONT_COLLECTION: u64 = 302;
pub(crate) const TYPE_CG_FONT: u64 = 303;
/// SystemConfiguration's `SCNetworkReachability`.
pub(crate) const TYPE_SC_REACHABILITY: u64 = 304;
/// `CFUUID` (an `NSUUID` here).
pub(crate) const TYPE_UUID: u64 = 305;

/// `CFGetTypeID`.
pub(crate) fn type_id(obj: Id) -> u64 {
    if obj == 0 {
        return 0;
    }
    if let Some(t) = crate::coretext::type_id(obj) {
        return t;
    }
    let kind = |name: &str| objc::is_kind_of(obj, name);
    if value::number_value(obj).is_some() {
        let b = value::boolean(true);
        let f = value::boolean(false);
        return if obj == b || obj == f {
            TYPE_BOOLEAN
        } else {
            TYPE_NUMBER
        };
    }
    if string_value(obj).is_some() {
        TYPE_STRING
    } else if kind("NSArray") {
        TYPE_ARRAY
    } else if kind("NSDictionary") {
        TYPE_DICTIONARY
    } else if kind("NSSet") {
        TYPE_SET
    } else if kind("NSData") {
        TYPE_DATA
    } else if kind("NSURL") {
        TYPE_URL
    } else if kind("NSLocale") {
        TYPE_LOCALE
    } else if kind("NSError") {
        TYPE_ERROR
    } else if kind("NSUUID") {
        TYPE_UUID
    } else if crate::systemconfiguration::is_reachability(obj) {
        TYPE_SC_REACHABILITY
    } else {
        1
    }
}

// ---- Arrays, dictionaries and sets ------------------------------------------------

fn new_of(m: &mut dyn Machine, cls: Class) -> Result<Id> {
    objc::send(m, cls, "new", &[])
}

fn ids(p: u64, n: u64) -> Vec<Id> {
    // SAFETY: the app passes `n` object pointers.
    (0..n)
        .map(|i| unsafe { mem::read::<u64>(p + 8 * i) })
        .collect()
}

fn array_functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CFArrayGetTypeID", |m| ret(m, TYPE_ARRAY)),
        ("_CFArrayCreate", |m| {
            let items = ids(m.x(1), m.x(2));
            let a = collections::new_array_of(collection_classes().array, &items);
            ret(m, a)
        }),
        ("_CFArrayCreateMutable", |m| {
            let a = new_of(m, collection_classes().mutable_array)?;
            ret(m, a)
        }),
        ("_CFArrayCreateCopy", |m| {
            let items = collections::items(m.x(1));
            let a = collections::new_array_of(collection_classes().array, &items);
            ret(m, a)
        }),
        ("_CFArrayCreateMutableCopy", |m| {
            let src = m.x(2);
            let a = objc::send(m, src, "mutableCopy", &[])?;
            ret(m, a)
        }),
        ("_CFArrayGetCount", |m| {
            let n = collections::items(m.x(0)).len() as u64;
            ret(m, n)
        }),
        ("_CFArrayGetValueAtIndex", |m| {
            let v = collections::items(m.x(0))
                .get(m.x(1) as usize)
                .copied()
                .unwrap_or(0);
            ret(m, v)
        }),
        ("_CFArrayGetValues", |m| {
            let (a, loc, len, out) = (m.x(0), m.x(1) as usize, m.x(2) as usize, m.x(3));
            let items = collections::items(a);
            for (i, v) in items.iter().skip(loc).take(len).enumerate() {
                // SAFETY: the app passes room for `len` values.
                unsafe { mem::write(out + 8 * i as u64, *v) };
            }
            Ok(())
        }),
        ("_CFArrayAppendValue", |m| {
            let (a, v) = (m.x(0), m.x(1));
            objc::send(m, a, "addObject:", &[v]).map(|_| ())
        }),
        ("_CFArrayRemoveAllValues", |m| {
            let a = m.x(0);
            objc::send(m, a, "removeAllObjects", &[]).map(|_| ())
        }),
        ("_CFArrayContainsValue", |m| {
            let (a, v) = (m.x(0), m.x(3));
            let items = collections::items(a);
            let mut found = false;
            for i in items {
                if collections::is_equal(m, i, v)? {
                    found = true;
                    break;
                }
            }
            ret(m, found as u64)
        }),
        ("_CFArrayApplyFunction", |m| {
            let (a, loc, len, f, ctx) = (m.x(0), m.x(1) as usize, m.x(2) as usize, m.x(3), m.x(4));
            for v in collections::items(a).into_iter().skip(loc).take(len) {
                m.call(f, &[v, ctx], &[])?;
            }
            Ok(())
        }),
    ]
}

fn dictionary_functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CFDictionaryGetTypeID", |m| ret(m, TYPE_DICTIONARY)),
        ("_CFDictionaryCreate", |m| {
            let (keys, values, n) = (m.x(1), m.x(2), m.x(3));
            let entries: Vec<(Id, Id)> = ids(keys, n).into_iter().zip(ids(values, n)).collect();
            let d = collections::new_dictionary_of(m, collection_classes().dictionary, &entries)?;
            ret(m, d)
        }),
        ("_CFDictionaryCreateMutable", |m| {
            let d = new_of(m, collection_classes().mutable_dictionary)?;
            ret(m, d)
        }),
        ("_CFDictionaryCreateCopy", |m| {
            let src = m.x(1);
            let d = objc::send(m, src, "copy", &[])?;
            ret(m, d)
        }),
        ("_CFDictionaryCreateMutableCopy", |m| {
            let src = m.x(2);
            let d = if src == 0 {
                new_of(m, collection_classes().mutable_dictionary)?
            } else {
                objc::send(m, src, "mutableCopy", &[])?
            };
            ret(m, d)
        }),
        ("_CFDictionaryGetCount", |m| {
            let n = collections::entries(m.x(0)).len() as u64;
            ret(m, n)
        }),
        ("_CFDictionaryGetValue", |m| {
            let (d, k) = (m.x(0), m.x(1));
            let v = collections::lookup(m, d, k)?.unwrap_or(0);
            ret(m, v)
        }),
        ("_CFDictionaryGetValueIfPresent", |m| {
            let (d, k, out) = (m.x(0), m.x(1), m.x(2));
            let v = collections::lookup(m, d, k)?;
            if let (Some(v), true) = (v, out != 0) {
                // SAFETY: the app passes a pointer to a value.
                unsafe { mem::write(out, v) };
            }
            ret(m, v.is_some() as u64)
        }),
        ("_CFDictionaryContainsKey", |m| {
            let (d, k) = (m.x(0), m.x(1));
            let v = collections::lookup(m, d, k)?;
            ret(m, v.is_some() as u64)
        }),
        ("_CFDictionarySetValue", |m| {
            let (d, k, v) = (m.x(0), m.x(1), m.x(2));
            objc::send(m, d, "setObject:forKey:", &[v, k]).map(|_| ())
        }),
        ("_CFDictionaryAddValue", |m| {
            let (d, k, v) = (m.x(0), m.x(1), m.x(2));
            if collections::lookup(m, d, k)?.is_none() {
                objc::send(m, d, "setObject:forKey:", &[v, k])?;
            }
            Ok(())
        }),
        ("_CFDictionaryRemoveValue", |m| {
            let (d, k) = (m.x(0), m.x(1));
            objc::send(m, d, "removeObjectForKey:", &[k]).map(|_| ())
        }),
        ("_CFDictionaryGetKeysAndValues", |m| {
            let (d, keys, values) = (m.x(0), m.x(1), m.x(2));
            for (i, (k, v)) in collections::entries(d).into_iter().enumerate() {
                // SAFETY: the app passes room for every entry.
                unsafe {
                    if keys != 0 {
                        mem::write(keys + 8 * i as u64, k);
                    }
                    if values != 0 {
                        mem::write(values + 8 * i as u64, v);
                    }
                }
            }
            Ok(())
        }),
        ("_CFDictionaryApplyFunction", |m| {
            let (d, f, ctx) = (m.x(0), m.x(1), m.x(2));
            for (k, v) in collections::entries(d) {
                m.call(f, &[k, v, ctx], &[])?;
            }
            Ok(())
        }),
        ("_CFSetGetTypeID", |m| ret(m, TYPE_SET)),
        ("_CFSetCreate", |m| {
            let items = ids(m.x(1), m.x(2));
            let s = collections::set(&items);
            ret(m, objc::retain(s))
        }),
        ("_CFSetCreateMutable", |m| {
            let s = new_of(m, collection_classes().mutable_set)?;
            ret(m, s)
        }),
        ("_CFSetAddValue", |m| {
            let (s, v) = (m.x(0), m.x(1));
            objc::send(m, s, "addObject:", &[v]).map(|_| ())
        }),
        ("_CFSetContainsValue", |m| {
            let (s, v) = (m.x(0), m.x(1));
            let r = objc::send(m, s, "containsObject:", &[v])?;
            ret(m, r & 0xff)
        }),
        ("_CFSetGetCount", |m| {
            let s = m.x(0);
            let n = objc::send(m, s, "count", &[])?;
            ret(m, n)
        }),
        ("_CFSetGetValues", |m| {
            let (s, out) = (m.x(0), m.x(1));
            let all = objc::send(m, s, "allObjects", &[])?;
            for (i, v) in collections::items(all).into_iter().enumerate() {
                // SAFETY: the app passes room for every value.
                unsafe { mem::write(out + 8 * i as u64, v) };
            }
            Ok(())
        }),
    ]
}

// ---- Numbers and booleans -------------------------------------------------------------

/// Reads a `CFNumberType` value.
fn read_number(ty: u64, p: u64) -> Number {
    // SAFETY: the app passes a value of that type.
    unsafe {
        match ty {
            1 | 7 => Number::int(mem::read::<i8>(p) as i64),
            2 | 8 => Number::int(mem::read::<i16>(p) as i64),
            3 | 9 => Number::int(mem::read::<i32>(p) as i64),
            5 | 12 => Number::double(mem::read::<f32>(p) as f64),
            6 | 13 | 16 => Number::double(mem::read::<f64>(p)),
            _ => Number::int(mem::read::<i64>(p)),
        }
    }
}

fn number_functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CFNumberGetTypeID", |m| ret(m, TYPE_NUMBER)),
        ("_CFBooleanGetTypeID", |m| ret(m, TYPE_BOOLEAN)),
        ("_CFBooleanGetValue", |m| {
            let v = value::number_value(m.x(0)).is_some_and(|n| n.as_i64() != 0);
            ret(m, v as u64)
        }),
        ("_CFNumberCreate", |m| {
            let (ty, p) = (m.x(1), m.x(2));
            ret(m, value::new_number(read_number(ty, p)))
        }),
        ("_CFNumberGetType", |m| {
            let float = value::number_value(m.x(0)).is_some_and(|n| n.is_float());
            ret(m, if float { 6 } else { 4 })
        }),
        ("_CFNumberIsFloatType", |m| {
            let float = value::number_value(m.x(0)).is_some_and(|n| n.is_float());
            ret(m, float as u64)
        }),
        ("_CFNumberGetByteSize", |m| ret(m, 8)),
        ("_CFNumberGetValue", |m| {
            let (n, ty, out) = (m.x(0), m.x(1), m.x(2));
            let Some(n) = value::number_value(n) else {
                return ret(m, 0);
            };
            // SAFETY: the app passes room for a value of that type.
            unsafe {
                match ty {
                    1 | 7 => mem::write(out, n.as_i64() as i8),
                    2 | 8 => mem::write(out, n.as_i64() as i16),
                    3 | 9 => mem::write(out, n.as_i64() as i32),
                    5 | 12 => mem::write(out, n.as_f64() as f32),
                    6 | 13 | 16 => mem::write(out, n.as_f64()),
                    _ => mem::write(out, n.as_i64()),
                }
            }
            ret(m, 1)
        }),
    ]
}

// ---- Strings ------------------------------------------------------------------------------

fn new_string_from(bytes: &[u8], cf_encoding: u64) -> Id {
    let ns = crate::foundation::urlsession::ns_encoding(cf_encoding);
    let s = foundation::nsstring::decode(bytes, ns)
        .unwrap_or_else(|| String::from_utf8_lossy(bytes).into_owned());
    foundation::new_string(&s)
}

fn string_functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CFStringGetTypeID", |m| ret(m, TYPE_STRING)),
        ("_CFStringCreateWithCString", |m| {
            let (p, enc) = (m.x(1), m.x(2));
            // SAFETY: a C string.
            let bytes = unsafe { mem::cstr(p) }.into_bytes();
            ret(m, new_string_from(&bytes, enc))
        }),
        ("_CFStringCreateWithCStringNoCopy", |m| {
            let (p, enc) = (m.x(1), m.x(2));
            // SAFETY: a C string.
            let bytes = unsafe { mem::cstr(p) }.into_bytes();
            ret(m, new_string_from(&bytes, enc))
        }),
        ("_CFStringCreateWithBytes", |m| {
            let (p, n, enc) = (m.x(1), m.x(2) as usize, m.x(3));
            // SAFETY: the app passes `n` bytes.
            let bytes = unsafe { mem::bytes(p, n) };
            ret(m, new_string_from(&bytes, enc))
        }),
        ("_CFStringCreateWithBytesNoCopy", |m| {
            let (p, n, enc) = (m.x(1), m.x(2) as usize, m.x(3));
            // SAFETY: the app passes `n` bytes.
            let bytes = unsafe { mem::bytes(p, n) };
            ret(m, new_string_from(&bytes, enc))
        }),
        ("_CFStringCreateWithCharacters", |m| {
            let (p, n) = (m.x(1), m.x(2) as usize);
            // SAFETY: the app passes `n` UTF-16 units.
            let units: Vec<u16> = (0..n)
                .map(|i| unsafe { mem::read::<u16>(p + 2 * i as u64) })
                .collect();
            ret(m, foundation::new_string(&String::from_utf16_lossy(&units)))
        }),
        ("_CFStringCreateFromExternalRepresentation", |m| {
            let (d, enc) = (m.x(1), m.x(2));
            let bytes = nsdata::bytes(m, d)?;
            ret(m, new_string_from(&bytes, enc))
        }),
        ("_CFStringCreateCopy", |m| {
            let s = string_value(m.x(1)).unwrap_or_default();
            ret(m, foundation::new_string(&s))
        }),
        // No language identification: "can't tell" is NULL.
        ("_CFStringTokenizerCopyBestStringLanguage", |m| ret(m, 0)),
        ("_CFStringGetLength", |m| {
            let n = string_value(m.x(0)).map_or(0, |s| s.encode_utf16().count());
            ret(m, n as u64)
        }),
        ("_CFStringGetCharacterAtIndex", |m| {
            let (s, i) = (m.x(0), m.x(1) as usize);
            let c = string_value(s)
                .and_then(|s| s.encode_utf16().nth(i))
                .unwrap_or(0);
            ret(m, c as u64)
        }),
        ("_CFStringGetCharacters", |m| {
            let (s, loc, len, out) = (m.x(0), m.x(1) as usize, m.x(2) as usize, m.x(3));
            let s = string_value(s).unwrap_or_default();
            for (i, u) in s.encode_utf16().skip(loc).take(len).enumerate() {
                // SAFETY: the app passes room for `len` units.
                unsafe { mem::write(out + 2 * i as u64, u) };
            }
            Ok(())
        }),
        // Never a direct pointer: callers then use CFStringGetCString.
        ("_CFStringGetCStringPtr", |m| ret(m, 0)),
        ("_CFStringGetCharactersPtr", |m| ret(m, 0)),
        ("_CFStringGetCString", |m| {
            let (s, buf, size, enc) = (m.x(0), m.x(1), m.x(2) as usize, m.x(3));
            let s = string_value(s).unwrap_or_default();
            let ns = crate::foundation::urlsession::ns_encoding(enc);
            let Some(bytes) = foundation::nsstring::encode(&s, ns, false) else {
                return ret(m, 0);
            };
            if bytes.len() + 1 > size {
                return ret(m, 0);
            }
            // SAFETY: the app passes `size` writable bytes.
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf as *mut u8, bytes.len());
                mem::write(buf + bytes.len() as u64, 0u8);
            }
            ret(m, 1)
        }),
        ("_CFStringGetBytes", |m| {
            // CFIndex CFStringGetBytes(CFStringRef, CFRange, CFStringEncoding,
            //   UInt8 lossByte, Boolean isExternal, UInt8 *buffer,
            //   CFIndex maxBufLen, CFIndex *usedBufLen)
            let (s, loc, len, enc, loss) = (
                m.x(0),
                m.x(1) as usize,
                m.x(2) as usize,
                m.x(3),
                m.x(4) & 0xff,
            );
            let (buf, max) = (m.x(6), m.x(7) as usize);
            // SAFETY: the eighth argument is on the stack.
            let used_ptr: u64 = unsafe { mem::read(m.sp()) };
            let s = string_value(s).unwrap_or_default();
            let units: Vec<u16> = s.encode_utf16().skip(loc).take(len).collect();
            let part = String::from_utf16_lossy(&units);
            let ns = crate::foundation::urlsession::ns_encoding(enc);
            let mut converted = 0usize;
            let mut out: Vec<u8> = Vec::new();
            for ch in part.chars() {
                let mut tmp = [0u8; 4];
                let bytes = foundation::nsstring::encode(ch.encode_utf8(&mut tmp), ns, false)
                    .or_else(|| (loss != 0).then(|| vec![loss as u8]));
                let Some(bytes) = bytes else { break };
                if buf != 0 && out.len() + bytes.len() > max {
                    break;
                }
                out.extend(bytes);
                converted += ch.len_utf16();
            }
            if buf != 0 {
                // SAFETY: the app passes `max` writable bytes.
                unsafe { std::ptr::copy_nonoverlapping(out.as_ptr(), buf as *mut u8, out.len()) };
            }
            if used_ptr != 0 {
                // SAFETY: a CFIndex to fill.
                unsafe { mem::write(used_ptr, out.len() as u64) };
            }
            ret(m, converted as u64)
        }),
        ("_CFStringGetMaximumSizeForEncoding", |m| {
            let n = m.x(0);
            ret(m, n * 4)
        }),
        ("_CFStringGetSystemEncoding", |m| ret(m, 0)),
        ("_CFStringGetFastestEncoding", |m| ret(m, 0x0800_0100)),
        // Returns a CFRange in x0 and x1; kCFNotFound (-1) when absent.
        ("_CFStringFind", |m| {
            let (a, b, opts) = (m.x(0), m.x(1), m.x(2));
            let a: Vec<u16> = string_value(a).unwrap_or_default().encode_utf16().collect();
            let b: Vec<u16> = string_value(b).unwrap_or_default().encode_utf16().collect();
            let (location, length) = match string_find(&a, &b, opts) {
                Some(i) => (i as i64, b.len() as i64),
                None => (-1, 0),
            };
            m.set_x(1, length as u64);
            ret(m, location as u64)
        }),
        ("_CFStringCompare", |m| {
            let (a, b, opts) = (m.x(0), m.x(1), m.x(2));
            let a = string_value(a).unwrap_or_default();
            let b = string_value(b).unwrap_or_default();
            let (a, b) = if opts & 1 != 0 {
                (a.to_lowercase(), b.to_lowercase())
            } else {
                (a, b)
            };
            let r = match a.cmp(&b) {
                std::cmp::Ordering::Less => -1i64,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            };
            ret(m, r as u64)
        }),
    ]
}

// ---- Data -----------------------------------------------------------------------------------

fn data_functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CFDataGetTypeID", |m| ret(m, TYPE_DATA)),
        ("_CFDataCreate", |m| {
            let (p, n) = (m.x(1), m.x(2) as usize);
            // SAFETY: the app passes `n` bytes.
            let bytes = if n == 0 {
                Vec::new()
            } else {
                unsafe { mem::bytes(p, n) }
            };
            ret(m, nsdata::new_data(&bytes))
        }),
        ("_CFDataCreateWithBytesNoCopy", |m| {
            let (p, n) = (m.x(1), m.x(2) as usize);
            // SAFETY: as above. The bytes are copied, so the deallocator
            // isn't needed later.
            let bytes = if n == 0 {
                Vec::new()
            } else {
                unsafe { mem::bytes(p, n) }
            };
            ret(m, nsdata::new_data(&bytes))
        }),
        ("_CFDataCreateMutable", |m| {
            let cls = objc::class_named("NSMutableData").unwrap_or(0);
            let d = objc::send(m, cls, "new", &[])?;
            ret(m, d)
        }),
        ("_CFDataGetLength", |m| {
            let n = {
                let o = m.x(0);
                nsdata::bytes(m, o)?
            }
            .len() as u64;
            ret(m, n)
        }),
        ("_CFDataGetBytePtr", |m| {
            let p = nsdata::pointer_of(m.x(0));
            ret(m, p)
        }),
        ("_CFDataGetMutableBytePtr", |m| {
            let p = nsdata::pointer_of(m.x(0));
            ret(m, p)
        }),
        ("_CFDataGetBytes", |m| {
            let (d, loc, len, out) = (m.x(0), m.x(1) as usize, m.x(2) as usize, m.x(3));
            let bytes = nsdata::bytes(m, d)?;
            let end = (loc + len).min(bytes.len());
            if loc < end {
                // SAFETY: the app passes `len` writable bytes.
                unsafe {
                    std::ptr::copy_nonoverlapping(
                        bytes[loc..end].as_ptr(),
                        out as *mut u8,
                        end - loc,
                    )
                };
            }
            Ok(())
        }),
        ("_CFDataAppendBytes", |m| {
            let (d, p, n) = (m.x(0), m.x(1), m.x(2));
            objc::send(m, d, "appendBytes:length:", &[p, n]).map(|_| ())
        }),
    ]
}

// ---- Locales, bundles, URLs, property lists -------------------------------------------------

/// The device's locale, from the host.
fn current_locale() -> String {
    crate::host::current().environment().locale()
}

/// The device's languages, from the host.
fn preferred_languages() -> Vec<Id> {
    crate::host::current()
        .environment()
        .preferred_languages()
        .iter()
        .map(|l| foundation::string(l))
        .collect()
}

fn locale_object(m: &mut dyn Machine, identifier: &str) -> Result<Id> {
    let cls = objc::class_named("NSLocale").unwrap_or(0);
    let l = objc::send(m, cls, "alloc", &[])?;
    crate::foundation::props::set_object(m, l, "localeIdentifier", foundation::string(identifier))?;
    Ok(l)
}

fn identifier_of(locale: Id) -> String {
    string_value(crate::foundation::props::get(locale, "localeIdentifier"))
        .unwrap_or_else(current_locale)
}

fn locale_component(id: &str, key: &str) -> Option<String> {
    let (lang, rest) = id.split_once(['_', '-']).unwrap_or((id, ""));
    match key {
        "kCFLocaleLanguageCodeKey" | "NSLocaleLanguageCode" => Some(lang.to_owned()),
        "kCFLocaleCountryCodeKey" | "NSLocaleCountryCode" => rest
            .rsplit(['_', '-'])
            .next()
            .filter(|c| !c.is_empty())
            .map(str::to_owned),
        "kCFLocaleIdentifierKey" | "NSLocaleIdentifier" => Some(id.to_owned()),
        "kCFLocaleDecimalSeparatorKey" | "NSLocaleDecimalSeparator" => Some(".".to_owned()),
        "kCFLocaleGroupingSeparatorKey" | "NSLocaleGroupingSeparator" => Some(",".to_owned()),
        _ => None,
    }
}

fn lookup(table: &[(&str, &'static str)], code: &str) -> Option<&'static str> {
    table
        .binary_search_by(|(k, _)| (*k).cmp(code))
        .ok()
        .map(|i| table[i].1)
}

/// A locale identifier's name, as ICU's `uloc_getDisplayName` gives it:
/// the language, then its script, region and variant in parentheses
/// ("Chinese (Simplified, Taiwan)"). A part without a name stays a code.
fn locale_display_name(id: &str) -> Option<String> {
    let id = id.split('@').next().unwrap_or(id);
    let mut parts = id.split(['_', '-']).filter(|p| !p.is_empty());
    let lang = parts.next()?.to_ascii_lowercase();
    let mut name = if lang == "root" {
        "Root".to_owned()
    } else {
        lookup(locale_names::LANGUAGES, &lang).map_or(lang.clone(), str::to_owned)
    };
    let mut qualifiers = Vec::new();
    for (i, part) in parts.enumerate() {
        let alpha = part.bytes().all(|b| b.is_ascii_alphabetic());
        let digits = part.bytes().all(|b| b.is_ascii_digit());
        if i == 0 && part.len() == 4 && alpha {
            let code = format!(
                "{}{}",
                part[..1].to_ascii_uppercase(),
                part[1..].to_ascii_lowercase()
            );
            qualifiers
                .push(lookup(locale_names::SCRIPTS, &code).map_or(code.clone(), str::to_owned));
        } else if (part.len() == 2 && alpha) || (part.len() == 3 && digits) {
            let code = part.to_ascii_uppercase();
            qualifiers
                .push(lookup(locale_names::REGIONS, &code).map_or(code.clone(), str::to_owned));
        } else {
            qualifiers.push(part.to_ascii_uppercase());
        }
    }
    if !qualifiers.is_empty() {
        name = format!("{name} ({})", qualifiers.join(", "));
    }
    Some(name)
}

/// The name of a locale property's value, for `displayNameForKey:value:`
/// and `CFLocaleCopyDisplayNameForPropertyValue`. The names are CLDR's
/// English ones, whatever the displaying locale.
fn display_name(key: &str, value: &str) -> Option<String> {
    match key {
        "kCFLocaleIdentifierKey" | "NSLocaleIdentifier" => locale_display_name(value),
        "kCFLocaleLanguageCodeKey" | "NSLocaleLanguageCode" => {
            lookup(locale_names::LANGUAGES, &value.to_ascii_lowercase()).map(str::to_owned)
        }
        "kCFLocaleCountryCodeKey" | "NSLocaleCountryCode" => {
            lookup(locale_names::REGIONS, &value.to_ascii_uppercase()).map(str::to_owned)
        }
        "kCFLocaleScriptCodeKey" | "NSLocaleScriptCode" => {
            let mut chars = value.chars();
            let code = chars.next().map_or(String::new(), |c| {
                c.to_ascii_uppercase().to_string() + &chars.as_str().to_ascii_lowercase()
            });
            lookup(locale_names::SCRIPTS_STAND_ALONE, &code)
                .or_else(|| lookup(locale_names::SCRIPTS, &code))
                .map(str::to_owned)
        }
        "currency" | "NSLocaleCurrencyCode" => {
            lookup(locale_names::CURRENCIES, &value.to_ascii_uppercase()).map(str::to_owned)
        }
        _ => None,
    }
}

fn locale_setup() {
    use objc::{add_class_method as cm, add_method as im};
    let nsobject = foundation::nsobject();
    let cls = match objc::class_named("NSLocale") {
        Some(c) => c,
        None => objc::define_class("NSLocale", Some(nsobject), true),
    };
    crate::foundation::props::copies(cls, &["localeIdentifier"]);
    for sel in ["currentLocale", "autoupdatingCurrentLocale", "systemLocale"] {
        cm(cls, sel, |m| {
            let l = locale_object(m, &current_locale())?;
            ret(m, objc::autorelease(l))
        });
    }
    cm(cls, "localeWithLocaleIdentifier:", |m| {
        let id = string_value(m.x(2)).unwrap_or_default();
        let l = locale_object(m, &id)?;
        ret(m, objc::autorelease(l))
    });
    cm(cls, "preferredLanguages", |m| {
        let a = collections::array(&preferred_languages());
        ret(m, a)
    });
    cm(cls, "availableLocaleIdentifiers", |m| {
        let a = collections::array(&[foundation::string(&current_locale())]);
        ret(m, a)
    });
    cm(cls, "componentsFromLocaleIdentifier:", |m| {
        let id = string_value(m.x(2)).unwrap_or_default();
        let mut entries = Vec::new();
        for key in ["kCFLocaleLanguageCodeKey", "kCFLocaleCountryCodeKey"] {
            if let Some(v) = locale_component(&id, key) {
                entries.push((foundation::string(key), foundation::string(&v)));
            }
        }
        let d = collections::dictionary(m, &entries)?;
        ret(m, d)
    });
    im(cls, "initWithLocaleIdentifier:", |m| {
        let (obj, id) = (m.x(0), m.x(2));
        crate::foundation::props::set_object(m, obj, "localeIdentifier", id)?;
        ret(m, obj)
    });
    im(cls, "objectForKey:", |m| {
        let (obj, key) = (m.x(0), m.x(2));
        let key = string_value(key).unwrap_or_default();
        let v = locale_component(&identifier_of(obj), &key);
        ret(m, v.map_or(0, |v| foundation::string(&v)))
    });
    im(cls, "displayNameForKey:value:", |m| {
        let key = string_value(m.x(2)).unwrap_or_default();
        let v = string_value(m.x(3)).and_then(|v| display_name(&key, &v));
        ret(m, v.map_or(0, |v| foundation::string(&v)))
    });
    fn named(m: &mut dyn Machine, key: &str) -> Result<()> {
        let v = string_value(m.x(2)).and_then(|v| display_name(key, &v));
        ret(m, v.map_or(0, |v| foundation::string(&v)))
    }
    im(cls, "localizedStringForLocaleIdentifier:", |m| {
        named(m, "kCFLocaleIdentifierKey")
    });
    im(cls, "localizedStringForLanguageCode:", |m| {
        named(m, "kCFLocaleLanguageCodeKey")
    });
    im(cls, "localizedStringForCountryCode:", |m| {
        named(m, "kCFLocaleCountryCodeKey")
    });
    im(cls, "localizedStringForScriptCode:", |m| {
        named(m, "kCFLocaleScriptCodeKey")
    });
    im(cls, "localizedStringForCurrencyCode:", |m| {
        named(m, "currency")
    });
    for sel in [
        "localizedStringForVariantCode:",
        "localizedStringForCollationIdentifier:",
        "localizedStringForCollatorIdentifier:",
        "localizedStringForCalendarIdentifier:",
    ] {
        im(cls, sel, |m| ret(m, 0));
    }
    im(cls, "languageCode", |m| {
        let v =
            locale_component(&identifier_of(m.x(0)), "NSLocaleLanguageCode").unwrap_or_default();
        ret(m, foundation::string(&v))
    });
    im(cls, "countryCode", |m| {
        let v = locale_component(&identifier_of(m.x(0)), "NSLocaleCountryCode");
        ret(m, v.map_or(0, |v| foundation::string(&v)))
    });
    im(cls, "regionCode", |m| {
        let v = locale_component(&identifier_of(m.x(0)), "NSLocaleCountryCode");
        ret(m, v.map_or(0, |v| foundation::string(&v)))
    });
    im(cls, "scriptCode", |m| ret(m, 0));
    im(cls, "variantCode", |m| ret(m, 0));
    im(cls, "decimalSeparator", |m| ret(m, foundation::string(".")));
    im(cls, "groupingSeparator", |m| {
        ret(m, foundation::string(","))
    });
    im(cls, "usesMetricSystem", |m| ret(m, 0));
    im(cls, "calendarIdentifier", |m| {
        ret(m, foundation::string("gregorian"))
    });
    im(cls, "copyWithZone:", |m| {
        let v = objc::retain(m.x(0));
        ret(m, v)
    });
}

fn misc_functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CFGetTypeID", |m| {
            let t = type_id(m.x(0));
            ret(m, t)
        }),
        ("_CFEqual", |m| {
            let (a, b) = (m.x(0), m.x(1));
            let e = a == b || collections::is_equal(m, a, b)?;
            ret(m, e as u64)
        }),
        ("_CFHash", |m| {
            let a = m.x(0);
            let h = collections::hash_of(m, a)?;
            ret(m, h)
        }),
        // An allocator object; memory still comes from malloc, and data
        // made with it copies its bytes, so its callbacks aren't needed.
        ("_CFAllocatorCreate", |m| {
            let a = objc::make_immortal(objc::create_instance(foundation::nsobject()));
            ret(m, a)
        }),
        ("_CFAllocatorAllocate", |m| {
            let p = mem::alloc(m.x(1).max(1) as usize);
            ret(m, p)
        }),
        ("_CFAllocatorDeallocate", |m| {
            let p = m.x(1);
            if p != 0 {
                mem::free(p);
            }
            Ok(())
        }),
        ("_CFAutorelease", |m| {
            let v = objc::autorelease(m.x(0));
            ret(m, v)
        }),
        ("_CFGetRetainCount", |m| {
            let v = objc::retain_count(m.x(0));
            ret(m, v)
        }),
        ("_CFCopyDescription", |m| {
            let d = foundation::describe(m.x(0));
            ret(m, foundation::new_string(&d))
        }),
        ("_CFLocaleGetTypeID", |m| ret(m, TYPE_LOCALE)),
        ("_CFLocaleCopyCurrent", |m| {
            let l = locale_object(m, &current_locale())?;
            ret(m, l)
        }),
        ("_CFLocaleGetSystem", |m| {
            let l = locale_object(m, &current_locale())?;
            ret(m, objc::autorelease(l))
        }),
        ("_CFLocaleGetIdentifier", |m| {
            let id = identifier_of(m.x(0));
            ret(m, foundation::string(&id))
        }),
        ("_CFLocaleGetValue", |m| {
            let (l, key) = (m.x(0), m.x(1));
            let key = string_value(key).unwrap_or_default();
            let v = locale_component(&identifier_of(l), &key);
            ret(m, v.map_or(0, |v| foundation::string(&v)))
        }),
        ("_CFLocaleCopyDisplayNameForPropertyValue", |m| {
            let key = string_value(m.x(1)).unwrap_or_default();
            let v = string_value(m.x(2)).and_then(|v| display_name(&key, &v));
            ret(m, v.map_or(0, |v| foundation::new_string(&v)))
        }),
        ("_CFLocaleCopyPreferredLanguages", |m| {
            let a = collections::new_array_of(collection_classes().array, &preferred_languages());
            ret(m, a)
        }),
        ("_CFBundleGetMainBundle", |m| {
            let cls = objc::class_named("NSBundle").unwrap_or(0);
            let b = objc::send(m, cls, "mainBundle", &[])?;
            ret(m, b)
        }),
        ("_CFBundleCopyResourceURL", |m| {
            let (b, name, ty, dir) = (m.x(0), m.x(1), m.x(2), m.x(3));
            let u = objc::send(
                m,
                b,
                "URLForResource:withExtension:subdirectory:",
                &[name, ty, dir],
            )?;
            ret(m, objc::retain(u))
        }),
        ("_CFBundleGetValueForInfoDictionaryKey", |m| {
            let (b, key) = (m.x(0), m.x(1));
            let v = objc::send(m, b, "objectForInfoDictionaryKey:", &[key])?;
            ret(m, v)
        }),
        ("_CFBundleGetIdentifier", |m| {
            let b = m.x(0);
            let v = objc::send(m, b, "bundleIdentifier", &[])?;
            ret(m, v)
        }),
        ("_CFURLCopyFileSystemPath", |m| {
            let u = m.x(0);
            let p = objc::send(m, u, "path", &[])?;
            ret(m, objc::retain(p))
        }),
        ("_CFURLCreateFromFileSystemRepresentation", |m| {
            let (p, n) = (m.x(1), m.x(2) as usize);
            // SAFETY: the app passes `n` bytes of path.
            let path = String::from_utf8_lossy(&unsafe { mem::bytes(p, n) }).into_owned();
            let cls = objc::class_named("NSURL").unwrap_or(0);
            let u = objc::send(m, cls, "fileURLWithPath:", &[foundation::string(&path)])?;
            ret(m, objc::retain(u))
        }),
        ("_CFURLGetFileSystemRepresentation", |m| {
            let (u, buf, max) = (m.x(0), m.x(2), m.x(3) as usize);
            let p = objc::send(m, u, "path", &[])?;
            let s = string_value(p).unwrap_or_default();
            if s.len() + 1 > max {
                return ret(m, 0);
            }
            // SAFETY: the app passes `max` writable bytes.
            unsafe {
                std::ptr::copy_nonoverlapping(s.as_ptr(), buf as *mut u8, s.len());
                mem::write(buf + s.len() as u64, 0u8);
            }
            ret(m, 1)
        }),
        ("_CFPropertyListCreateWithData", |m| {
            let (d, err) = (m.x(1), m.x(4));
            if err != 0 {
                // SAFETY: a CFErrorRef to fill.
                unsafe { mem::write(err, 0u64) };
            }
            let bytes = nsdata::bytes(m, d)?;
            match plist::Value::from_reader(std::io::Cursor::new(bytes)) {
                Ok(v) => {
                    let o = crate::foundation::url::from_plist(m, &v)?;
                    ret(m, objc::retain(o))
                }
                Err(_) => ret(m, 0),
            }
        }),
    ]
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    let mut f = array_functions();
    f.extend(dictionary_functions());
    f.extend(number_functions());
    f.extend(string_functions());
    f.extend(data_functions());
    f.extend(misc_functions());
    f.extend(error_functions());
    f.extend(notification_functions());
    f.extend(crate::foundation::misc::cf_uuid_functions());
    f
}

// ---- Errors -------------------------------------------------------------------------

/// CFError is toll-free bridged with NSError: these send NSError's
/// messages, returning what the `Copy` functions return retained.
fn error_functions() -> Vec<(&'static str, HostFn)> {
    fn get(m: &mut dyn Machine, sel: &str) -> Result<Id> {
        let e = m.x(0);
        if e == 0 {
            return Ok(0);
        }
        objc::send(m, e, sel, &[])
    }
    fn copy(m: &mut dyn Machine, sel: &str) -> Result<()> {
        let v = get(m, sel)?;
        ret(m, objc::retain(v))
    }
    vec![
        ("_CFErrorGetTypeID", |m| ret(m, TYPE_ERROR)),
        ("_CFErrorCreate", |m| {
            let (domain, code, info) = (m.x(1), m.x(2), m.x(3));
            let cls = objc::class_named("NSError").unwrap_or(0);
            let e = objc::send(m, cls, "alloc", &[])?;
            let e = objc::send(m, e, "initWithDomain:code:userInfo:", &[domain, code, info])?;
            ret(m, e)
        }),
        ("_CFErrorGetDomain", |m| {
            let v = get(m, "domain")?;
            ret(m, v)
        }),
        ("_CFErrorGetCode", |m| {
            let v = get(m, "code")?;
            ret(m, v)
        }),
        ("_CFErrorCopyDescription", |m| {
            copy(m, "localizedDescription")
        }),
        ("_CFErrorCopyFailureReason", |m| {
            copy(m, "localizedFailureReason")
        }),
        ("_CFErrorCopyRecoverySuggestion", |m| {
            copy(m, "localizedRecoverySuggestion")
        }),
        ("_CFErrorCopyUserInfo", |m| {
            let v = get(m, "userInfo")?;
            let v = if v != 0 {
                objc::retain(v)
            } else {
                let cls = objc::class_named("NSDictionary").unwrap_or(0);
                objc::send(m, cls, "new", &[])?
            };
            ret(m, v)
        }),
    ]
}

// ---- Notification centers ---------------------------------------------------------

/// An observer added to a CFNotificationCenter: the center, the observer
/// pointer, its callback, and the name it wants (None for every name).
#[derive(Clone)]
struct CfObserver {
    center: u64,
    observer: u64,
    callback: u64,
    name: Option<String>,
}

crate::process_local! {
    /// The local and Darwin centers, made when first asked for.
    static CF_CENTERS: std::sync::Mutex<[u64; 2]> = std::sync::Mutex::new([0, 0]);
    static CF_OBSERVERS: std::sync::Mutex<Vec<CfObserver>> = std::sync::Mutex::new(Vec::new());
}

fn cf_center(which: usize) -> u64 {
    CF_CENTERS.with(|c| {
        let mut c = c.lock().unwrap();
        if c[which] == 0 {
            c[which] = crate::mem::alloc(16);
        }
        c[which]
    })
}

/// CFNotificationCenter's local and Darwin centers. There are no other
/// processes here, so a Darwin notification reaches only this app's own
/// observers; posting calls them at once, without object or user info for
/// the Darwin center, as on iOS.
fn notification_functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CFNotificationCenterGetLocalCenter", |m| {
            ret(m, cf_center(0))
        }),
        ("_CFNotificationCenterGetDarwinNotifyCenter", |m| {
            ret(m, cf_center(1))
        }),
        ("_CFNotificationCenterAddObserver", |m| {
            let (center, observer, callback, name) = (m.x(0), m.x(1), m.x(2), m.x(3));
            let name = string_value(name);
            CF_OBSERVERS.with(|o| {
                o.lock().unwrap().push(CfObserver {
                    center,
                    observer,
                    callback,
                    name,
                })
            });
            Ok(())
        }),
        ("_CFNotificationCenterRemoveObserver", |m| {
            let (center, observer, name) = (m.x(0), m.x(1), m.x(2));
            let name = string_value(name);
            CF_OBSERVERS.with(|o| {
                o.lock().unwrap().retain(|x| {
                    !(x.center == center
                        && x.observer == observer
                        && (name.is_none() || x.name == name))
                })
            });
            Ok(())
        }),
        ("_CFNotificationCenterRemoveEveryObserver", |m| {
            let (center, observer) = (m.x(0), m.x(1));
            CF_OBSERVERS.with(|o| {
                o.lock()
                    .unwrap()
                    .retain(|x| !(x.center == center && x.observer == observer))
            });
            Ok(())
        }),
        (
            "_CFNotificationCenterPostNotification",
            post_cf_notification,
        ),
        (
            "_CFNotificationCenterPostNotificationWithOptions",
            post_cf_notification,
        ),
    ]
}

fn post_cf_notification(m: &mut dyn Machine) -> Result<()> {
    let (center, name_obj, object, info) = (m.x(0), m.x(1), m.x(2), m.x(3));
    let name = string_value(name_obj);
    let darwin = center == cf_center(1);
    let (object, info) = if darwin { (0, 0) } else { (object, info) };
    let observers: Vec<CfObserver> = CF_OBSERVERS.with(|o| {
        o.lock()
            .unwrap()
            .iter()
            .filter(|x| x.center == center && (x.name.is_none() || x.name == name))
            .cloned()
            .collect()
    });
    for o in observers {
        m.call(
            o.callback,
            &[center, o.observer, name_obj, object, info],
            &[],
        )?;
    }
    Ok(())
}

pub(crate) fn setup() {
    locale_setup();
}

/// Where `needle` occurs in `hay` (UTF-16), with `CFStringCompareFlags`:
/// case-insensitive (1, ASCII), backwards (4) and anchored (8).
fn string_find(hay: &[u16], needle: &[u16], opts: u64) -> Option<usize> {
    if needle.is_empty() || needle.len() > hay.len() {
        return None;
    }
    let fold = |c: u16| {
        if opts & 1 != 0 && (b'A' as u16..=b'Z' as u16).contains(&c) {
            c + 32
        } else {
            c
        }
    };
    let at = |i: usize| {
        hay[i..i + needle.len()]
            .iter()
            .zip(needle)
            .all(|(&x, &y)| fold(x) == fold(y))
    };
    let last = hay.len() - needle.len();
    match (opts & 4 != 0, opts & 8 != 0) {
        (false, true) => at(0).then_some(0),
        (true, true) => at(last).then_some(last),
        (false, false) => (0..=last).find(|&i| at(i)),
        (true, false) => (0..=last).rev().find(|&i| at(i)),
    }
}

#[cfg(test)]
mod find_tests {
    use super::string_find;

    fn u(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn finds_with_flags() {
        assert_eq!(
            string_find(&u("Menlo-Bold"), &u("bold"), 1 | 4 | 8),
            Some(6)
        );
        assert_eq!(string_find(&u("Menlo-Bold"), &u("bold"), 4 | 8), None);
        assert_eq!(
            string_find(&u("Menlo-BoldItalic"), &u("bold"), 1 | 4 | 8),
            None
        );
        assert_eq!(string_find(&u("abcabc"), &u("bc"), 0), Some(1));
        assert_eq!(string_find(&u("abcabc"), &u("bc"), 4), Some(4));
        assert_eq!(string_find(&u("abc"), &u("ab"), 8), Some(0));
    }
}

#[cfg(test)]
mod display_name_tests {
    use super::display_name;

    fn name(key: &str, value: &str) -> Option<String> {
        display_name(key, value)
    }

    #[test]
    fn locale_identifiers() {
        let id = "kCFLocaleIdentifierKey";
        assert_eq!(name(id, "nl").as_deref(), Some("Dutch"));
        assert_eq!(
            name(id, "en_US").as_deref(),
            Some("English (United States)")
        );
        assert_eq!(name(id, "nl-BE").as_deref(), Some("Dutch (Belgium)"));
        assert_eq!(name(id, "zh-Hans").as_deref(), Some("Chinese (Simplified)"));
        assert_eq!(
            name(id, "zh_Hant_TW").as_deref(),
            Some("Chinese (Traditional, Taiwan)")
        );
        assert_eq!(
            name(id, "es_419").as_deref(),
            Some("Spanish (Latin America)")
        );
        assert_eq!(
            name(id, "de_DE@calendar=gregorian").as_deref(),
            Some("German (Germany)")
        );
        assert_eq!(name(id, "xx").as_deref(), Some("xx"));
    }

    #[test]
    fn components() {
        assert_eq!(
            name("kCFLocaleLanguageCodeKey", "FR").as_deref(),
            Some("French")
        );
        assert_eq!(
            name("kCFLocaleCountryCodeKey", "nl").as_deref(),
            Some("Netherlands")
        );
        assert_eq!(
            name("kCFLocaleScriptCodeKey", "hans").as_deref(),
            Some("Simplified Han")
        );
        assert_eq!(
            name("kCFLocaleScriptCodeKey", "Latn").as_deref(),
            Some("Latin")
        );
        assert_eq!(name("currency", "usd").as_deref(), Some("US Dollar"));
        assert_eq!(name("kCFLocaleCountryCodeKey", "QQ"), None);
        assert_eq!(name("collation", "phonebook"), None);
    }
}
