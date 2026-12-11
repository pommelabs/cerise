//! NSKeyedArchiver and NSKeyedUnarchiver, in Foundation's archive format: a
//! binary property list with `$archiver`, `$version`, `$top` and
//! `$objects`, where `$objects[0]` is `$null`, objects refer to each other
//! by UID, strings and numbers are stored as themselves, and every other
//! object is a dictionary of its encoded keys plus `$class`, a UID of
//! `{ $classname, $classes }`.
//!
//! Arrays, dictionaries, sets, dates, data, URLs and UUIDs are archived by
//! the coder itself, under the keys Foundation uses (`NS.objects`,
//! `NS.keys`, `NS.time`, `NS.data`, `NS.base`/`NS.relative`, `NS.uuidbytes`);
//! other objects through their `-encodeWithCoder:` and `-initWithCoder:`.

use std::collections::HashMap;

use cerise_abi::{HostFn, Machine, Result};
use plist::{Dictionary, Uid, Value};

use super::{collections, data as nsdata, props, ret, ret_bool, string, string_value, value};
use crate::mem;
use crate::objc::{self, Class, Id, Payload};

// ---- Archiving --------------------------------------------------------------

#[derive(Default)]
struct ArchiverData {
    objects: Vec<Value>,
    /// Objects already archived, by address.
    uids: HashMap<Id, u64>,
    /// Class descriptions already archived, by class name.
    classes: HashMap<String, u64>,
    /// The dictionaries of the objects being encoded, innermost last.
    stack: Vec<Dictionary>,
    /// The top-level keys.
    top: Dictionary,
    finished: Option<Vec<u8>>,
}

impl Payload for ArchiverData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn new_archiver(cls: Class) -> Id {
    let obj = objc::create_instance(cls);
    objc::payload(obj, |a: &mut ArchiverData| {
        a.objects.push(Value::String("$null".into()));
    });
    obj
}

fn with_archiver<R>(obj: Id, f: impl FnOnce(&mut ArchiverData) -> R) -> R {
    objc::payload(obj, f)
}

/// Stores `value` under `key` in the object being encoded (or at the top).
fn put(coder: Id, key: &str, value: Value) {
    with_archiver(coder, |a| match a.stack.last_mut() {
        Some(d) => {
            d.insert(key.to_owned(), value);
        }
        None => {
            a.top.insert(key.to_owned(), value);
        }
    });
}

fn class_uid(coder: Id, cls: Class) -> u64 {
    let name = objc::class_name(cls);
    with_archiver(coder, |a| {
        if let Some(&u) = a.classes.get(&name) {
            return u;
        }
        let mut chain = Vec::new();
        let mut c = cls;
        while c != 0 {
            chain.push(Value::String(objc::class_name(c)));
            c = objc::superclass(c);
        }
        let mut d = Dictionary::new();
        d.insert("$classname".into(), Value::String(name.clone()));
        d.insert("$classes".into(), Value::Array(chain));
        let u = a.objects.len() as u64;
        a.objects.push(Value::Dictionary(d));
        a.classes.insert(name, u);
        u
    })
}

pub(super) fn is_kind(m: &mut dyn Machine, obj: Id, class: &str) -> Result<bool> {
    let Some(cls) = objc::class_named(class) else {
        return Ok(false);
    };
    Ok(objc::send(m, obj, "isKindOfClass:", &[cls])? & 0xff != 0)
}

/// A property-list value for a plain object (string, number, data), if
/// it is one.
pub(super) fn plain(m: &mut dyn Machine, obj: Id) -> Result<Option<Value>> {
    if super::is_string(obj) {
        return Ok(string_value(obj).map(Value::String));
    }
    if obj == value::boolean(true) || obj == value::boolean(false) {
        return Ok(Some(Value::Boolean(obj == value::boolean(true))));
    }
    if let Some(n) = value::number_value(obj) {
        return Ok(Some(if n.is_float() {
            Value::Real(n.as_f64())
        } else {
            Value::Integer(n.as_i64().into())
        }));
    }
    if is_kind(m, obj, "NSData")? {
        return Ok(Some(Value::Data(nsdata::bytes(m, obj)?)));
    }
    Ok(None)
}

/// Archives `obj` and returns its UID.
fn encode_object(m: &mut dyn Machine, coder: Id, obj: Id) -> Result<Value> {
    if obj == 0 {
        return Ok(Value::Uid(Uid::new(0)));
    }
    if let Some(u) = with_archiver(coder, |a| a.uids.get(&obj).copied()) {
        return Ok(Value::Uid(Uid::new(u)));
    }
    if let Some(v) = plain(m, obj)? {
        let u = with_archiver(coder, |a| {
            let u = a.objects.len() as u64;
            a.objects.push(v);
            a.uids.insert(obj, u);
            u
        });
        return Ok(Value::Uid(Uid::new(u)));
    }
    // Reserve the slot first, so cycles refer back to it.
    let u = with_archiver(coder, |a| {
        let u = a.objects.len() as u64;
        a.objects.push(Value::String("$null".into()));
        a.uids.insert(obj, u);
        a.stack.push(Dictionary::new());
        u
    });
    let cls = encode_contents(m, coder, obj)?;
    let class = class_uid(coder, cls);
    with_archiver(coder, |a| {
        let mut d = a.stack.pop().unwrap_or_default();
        d.insert("$class".into(), Value::Uid(Uid::new(class)));
        a.objects[u as usize] = Value::Dictionary(d);
    });
    Ok(Value::Uid(Uid::new(u)))
}

/// Encodes `obj`'s contents into the innermost dictionary and returns the
/// class to record for it.
fn encode_contents(m: &mut dyn Machine, coder: Id, obj: Id) -> Result<Class> {
    let named = |n: &str| objc::class_named(n).unwrap_or(0);
    let mutable = |m: &mut dyn Machine, n: &str| is_kind(m, obj, n);
    if is_kind(m, obj, "NSDictionary")? {
        let mut keys = Vec::new();
        let mut vals = Vec::new();
        for (k, v) in collections::entries(obj) {
            keys.push(encode_object(m, coder, k)?);
            vals.push(encode_object(m, coder, v)?);
        }
        put(coder, "NS.keys", Value::Array(keys));
        put(coder, "NS.objects", Value::Array(vals));
        let mutable = mutable(m, "NSMutableDictionary")?;
        return Ok(named(if mutable {
            "NSMutableDictionary"
        } else {
            "NSDictionary"
        }));
    }
    for (kind, mkind) in [
        ("NSArray", "NSMutableArray"),
        ("NSOrderedSet", "NSMutableOrderedSet"),
        ("NSSet", "NSMutableSet"),
    ] {
        if is_kind(m, obj, kind)? {
            let items = if kind == "NSOrderedSet" {
                let arr = objc::send(m, obj, "array", &[])?;
                collections::items(arr)
            } else {
                collections::items(obj)
            };
            let mut uids = Vec::new();
            for i in items {
                uids.push(encode_object(m, coder, i)?);
            }
            put(coder, "NS.objects", Value::Array(uids));
            let is_mut = mutable(m, mkind)?;
            return Ok(named(if is_mut { mkind } else { kind }));
        }
    }
    if let Some(t) = super::date::time_of(obj) {
        put(coder, "NS.time", Value::Real(t));
        return Ok(named("NSDate"));
    }
    if is_kind(m, obj, "NSURL")? {
        let s = objc::send(m, obj, "absoluteString", &[])?;
        put(coder, "NS.base", Value::Uid(Uid::new(0)));
        let rel = encode_object(m, coder, s)?;
        put(coder, "NS.relative", rel);
        return Ok(named("NSURL"));
    }
    if is_kind(m, obj, "NSUUID")? {
        let buf = mem::alloc(16);
        objc::send(m, obj, "getUUIDBytes:", &[buf])?;
        // SAFETY: our 16-byte buffer.
        let bytes = unsafe { std::slice::from_raw_parts(buf as *const u8, 16).to_vec() };
        mem::free(buf);
        put(coder, "NS.uuidbytes", Value::Data(bytes));
        return Ok(named("NSUUID"));
    }
    objc::send(m, obj, "encodeWithCoder:", &[coder])?;
    // A class can archive as another (`classForKeyedArchiver`).
    let cls = objc::send_if_responds(m, obj, "classForKeyedArchiver", &[])?.unwrap_or(0);
    Ok(if cls != 0 { cls } else { objc::isa(obj) })
}

fn finish(coder: Id) -> Vec<u8> {
    with_archiver(coder, |a| {
        if let Some(done) = &a.finished {
            return done.clone();
        }
        let mut root = Dictionary::new();
        root.insert("$archiver".into(), Value::String("NSKeyedArchiver".into()));
        root.insert("$version".into(), Value::Integer(100_000.into()));
        root.insert("$top".into(), Value::Dictionary(a.top.clone()));
        root.insert("$objects".into(), Value::Array(a.objects.clone()));
        let mut out = Vec::new();
        let _ = plist::to_writer_binary(&mut out, &Value::Dictionary(root));
        a.finished = Some(out.clone());
        out
    })
}

fn key(m: &dyn Machine, reg: usize) -> String {
    string_value(m.x(reg)).unwrap_or_default()
}

fn archive_root(m: &mut dyn Machine, cls: Class, root: Id) -> Result<Vec<u8>> {
    let coder = new_archiver(cls);
    let v = encode_object(m, coder, root)?;
    put(coder, "root", v);
    let bytes = finish(coder);
    objc::release(m, coder)?;
    Ok(bytes)
}

fn clear_error(out: u64) {
    if out != 0 {
        // SAFETY: an `NSError **`.
        unsafe { mem::write(out, 0u64) };
    }
}

fn setup_archiver(coder_cls: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = objc::class_named("NSKeyedArchiver")
        .unwrap_or_else(|| define_class("NSKeyedArchiver", Some(coder_cls), true));
    props::scalars(cls, &[("requiresSecureCoding", 0), ("outputFormat", 200)]);
    props::objects(cls, &["delegate"]);
    cm(
        cls,
        "archivedDataWithRootObject:requiringSecureCoding:error:",
        |m| {
            let (cls, root, err) = (m.x(0), m.x(2), m.x(4));
            clear_error(err);
            let bytes = archive_root(m, cls, root)?;
            ret(m, nsdata::data(&bytes))
        },
    );
    cm(cls, "archivedDataWithRootObject:", |m| {
        let (cls, root) = (m.x(0), m.x(2));
        let bytes = archive_root(m, cls, root)?;
        ret(m, nsdata::data(&bytes))
    });
    cm(cls, "archiveRootObject:toFile:", |m| {
        let (cls, root, path) = (m.x(0), m.x(2), string_value(m.x(3)));
        let bytes = archive_root(m, cls, root)?;
        let ok = path.is_some_and(|p| crate::host::files().write(p.as_ref(), &bytes).is_ok());
        ret_bool(m, ok)
    });
    for sel in [
        "initRequiringSecureCoding:",
        "init",
        "initForWritingWithMutableData:",
    ] {
        im(cls, sel, |m| {
            let obj = m.x(0);
            objc::payload(obj, |a: &mut ArchiverData| {
                if a.objects.is_empty() {
                    a.objects.push(Value::String("$null".into()));
                }
            });
            ret(m, obj)
        });
    }
    for (sel, f) in [
        (
            "allowsKeyedCoding",
            (|m: &mut dyn Machine| ret_bool(m, true)) as HostFn,
        ),
        ("encodeObject:forKey:", |m| {
            let (coder, obj, k) = (m.x(0), m.x(2), key(m, 3));
            let v = encode_object(m, coder, obj)?;
            put(coder, &k, v);
            Ok(())
        }),
        ("encodeConditionalObject:forKey:", |m| {
            let (coder, obj, k) = (m.x(0), m.x(2), key(m, 3));
            let v = encode_object(m, coder, obj)?;
            put(coder, &k, v);
            Ok(())
        }),
        ("encodeBool:forKey:", |m| {
            let (coder, b, k) = (m.x(0), m.x(2) & 0xff != 0, key(m, 3));
            put(coder, &k, Value::Boolean(b));
            Ok(())
        }),
        ("encodeInteger:forKey:", encode_int),
        ("encodeInt64:forKey:", encode_int),
        ("encodeInt:forKey:", |m| {
            let (coder, v, k) = (m.x(0), m.x(2) as i32 as i64, key(m, 3));
            put(coder, &k, Value::Integer(v.into()));
            Ok(())
        }),
        ("encodeInt32:forKey:", |m| {
            let (coder, v, k) = (m.x(0), m.x(2) as i32 as i64, key(m, 3));
            put(coder, &k, Value::Integer(v.into()));
            Ok(())
        }),
        ("encodeDouble:forKey:", |m| {
            let (coder, v, k) = (m.x(0), m.d(0), key(m, 2));
            put(coder, &k, Value::Real(v));
            Ok(())
        }),
        ("encodeFloat:forKey:", |m| {
            let v = f32::from_bits(m.d(0).to_bits() as u32) as f64;
            let (coder, k) = (m.x(0), key(m, 2));
            put(coder, &k, Value::Real(v));
            Ok(())
        }),
        ("encodeBytes:length:forKey:", |m| {
            let (coder, p, n, k) = (m.x(0), m.x(2), m.x(3) as usize, key(m, 4));
            // SAFETY: the caller passes `n` readable bytes.
            let bytes = unsafe { std::slice::from_raw_parts(p as *const u8, n).to_vec() };
            put(coder, &k, Value::Data(bytes));
            Ok(())
        }),
        ("encodeRootObject:", |m| {
            let (coder, obj) = (m.x(0), m.x(2));
            let v = encode_object(m, coder, obj)?;
            put(coder, "root", v);
            Ok(())
        }),
        ("finishEncoding", |m| {
            finish(m.x(0));
            Ok(())
        }),
        ("encodedData", |m| {
            let bytes = finish(m.x(0));
            ret(m, nsdata::data(&bytes))
        }),
    ] {
        im(cls, sel, f);
    }
}

fn encode_int(m: &mut dyn Machine) -> Result<()> {
    let (coder, v, k) = (m.x(0), m.x(2) as i64, key(m, 3));
    put(coder, &k, Value::Integer(v.into()));
    Ok(())
}

// ---- Unarchiving ------------------------------------------------------------

#[derive(Default)]
struct UnarchiverData {
    objects: Vec<Value>,
    top: Dictionary,
    /// Objects decoded so far (retained), by UID.
    decoded: HashMap<u64, Id>,
    /// The UIDs of the objects being decoded, innermost last.
    stack: Vec<u64>,
}

impl Payload for UnarchiverData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// Parses an archive into `obj`'s payload; false if it isn't one.
fn load(obj: Id, bytes: &[u8]) -> bool {
    let Ok(Value::Dictionary(root)) = Value::from_reader(std::io::Cursor::new(bytes)) else {
        return false;
    };
    let (Some(Value::Array(objects)), Some(Value::Dictionary(top))) =
        (root.get("$objects"), root.get("$top"))
    else {
        return false;
    };
    objc::payload(obj, |u: &mut UnarchiverData| {
        u.objects = objects.clone();
        u.top = top.clone();
    });
    true
}

fn with_unarchiver<R>(obj: Id, f: impl FnOnce(&mut UnarchiverData) -> R) -> R {
    objc::payload(obj, f)
}

/// The value for `key` in the object being decoded (or at the top).
fn field(coder: Id, key: &str) -> Option<Value> {
    with_unarchiver(coder, |u| {
        let dict = match u.stack.last() {
            Some(&i) => u.objects.get(i as usize)?.as_dictionary()?,
            None => &u.top,
        };
        dict.get(key).cloned()
    })
}

fn uid_of(v: &Value) -> Option<u64> {
    match v {
        Value::Uid(u) => Some(u.get()),
        _ => None,
    }
}

/// The objects a list of UIDs refers to (autoreleased).
fn decode_list(m: &mut dyn Machine, coder: Id, v: Option<&Value>) -> Result<Vec<Id>> {
    let mut out = Vec::new();
    if let Some(Value::Array(a)) = v {
        for x in a {
            let o = uid_of(x).map_or(Ok(0), |u| decode(m, coder, u))?;
            out.push(if o == 0 { value::null() } else { o });
        }
    }
    Ok(out)
}

/// The class named in an archive: an Objective-C name or a Swift
/// `Module.Class` name.
fn find_class(m: &mut dyn Machine, names: &[String]) -> Result<Class> {
    for n in names {
        let c = objc::api::look_up_class(m, n)?;
        if c != 0 {
            return Ok(c);
        }
        if let Some((module, name)) = n.split_once('.') {
            let mangled = format!("_TtC{}{module}{}{name}", module.len(), name.len());
            if let Some(c) = objc::class_named(&mangled) {
                return Ok(c);
            }
        }
    }
    Ok(0)
}

/// Decodes the object with UID `uid` (autoreleased; nil for `$null`).
fn decode(m: &mut dyn Machine, coder: Id, uid: u64) -> Result<Id> {
    if uid == 0 {
        return Ok(0);
    }
    if let Some(o) = with_unarchiver(coder, |u| u.decoded.get(&uid).copied()) {
        return Ok(o);
    }
    let Some(v) = with_unarchiver(coder, |u| u.objects.get(uid as usize).cloned()) else {
        return Ok(0);
    };
    let obj = match &v {
        Value::String(s) if s == "$null" => 0,
        Value::Dictionary(d) => decode_dictionary(m, coder, uid, d)?,
        other => super::url::from_plist(m, other)?,
    };
    if obj != 0 {
        objc::retain(obj);
        with_unarchiver(coder, |u| u.decoded.insert(uid, obj));
    }
    Ok(obj)
}

fn decode_dictionary(m: &mut dyn Machine, coder: Id, uid: u64, d: &Dictionary) -> Result<Id> {
    let class_desc = d
        .get("$class")
        .and_then(uid_of)
        .and_then(|c| with_unarchiver(coder, |u| u.objects.get(c as usize).cloned()));
    let Some(Value::Dictionary(desc)) = class_desc else {
        // A plain dictionary stored inline.
        return super::url::from_plist(m, &Value::Dictionary(d.clone()));
    };
    let mut names: Vec<String> = match desc.get("$classes") {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|v| v.as_string().map(str::to_owned))
            .collect(),
        _ => Vec::new(),
    };
    if let Some(n) = desc.get("$classname").and_then(Value::as_string) {
        names.insert(0, n.to_owned());
    }
    let first = names.first().cloned().unwrap_or_default();
    let mutable = first.starts_with("NSMutable");
    match first
        .trim_start_matches("NSMutable")
        .trim_start_matches("NS")
    {
        "Dictionary" if first.starts_with("NS") => {
            let keys = decode_list(m, coder, d.get("NS.keys"))?;
            let vals = decode_list(m, coder, d.get("NS.objects"))?;
            let pairs: Vec<(Id, Id)> = keys.into_iter().zip(vals).collect();
            let dict = collections::dictionary(m, &pairs)?;
            return mutable_copy(m, dict, mutable);
        }
        "Array" | "Set" | "OrderedSet" if first.starts_with("NS") => {
            let items = decode_list(m, coder, d.get("NS.objects"))?;
            let arr = super::array(&items);
            let kind = first
                .trim_start_matches("NSMutable")
                .trim_start_matches("NS");
            if kind == "Array" {
                return mutable_copy(m, arr, mutable);
            }
            let cls = objc::class_named(&first).unwrap_or(0);
            let sel = if kind == "Set" {
                "setWithArray:"
            } else {
                "orderedSetWithArray:"
            };
            return objc::send(m, cls, sel, &[arr]);
        }
        "Date" if first.starts_with("NS") => {
            let t = match d.get("NS.time") {
                Some(Value::Real(r)) => *r,
                Some(Value::Integer(i)) => i.as_signed().unwrap_or(0) as f64,
                _ => 0.0,
            };
            return Ok(super::date::date(t));
        }
        "String" if first.starts_with("NS") => {
            let s = match d.get("NS.string") {
                Some(Value::String(s)) => s.clone(),
                Some(Value::Data(b)) => String::from_utf8_lossy(b).into_owned(),
                _ => String::new(),
            };
            return mutable_copy(m, string(&s), mutable);
        }
        "Data" if first.starts_with("NS") => {
            let b = match d.get("NS.data") {
                Some(Value::Data(b)) => b.clone(),
                Some(v) => match uid_of(v) {
                    Some(u) => {
                        let o = decode(m, coder, u)?;
                        nsdata::bytes(m, o)?
                    }
                    None => Vec::new(),
                },
                None => Vec::new(),
            };
            return mutable_copy(m, nsdata::data(&b), mutable);
        }
        "URL" if first.starts_with("NS") => {
            let rel = match d.get("NS.relative").and_then(uid_of) {
                Some(u) => decode(m, coder, u)?,
                None => 0,
            };
            let base = match d.get("NS.base").and_then(uid_of) {
                Some(u) => decode(m, coder, u)?,
                None => 0,
            };
            let cls = objc::class_named("NSURL").unwrap_or(0);
            return objc::send(m, cls, "URLWithString:relativeToURL:", &[rel, base]);
        }
        "UUID" if first.starts_with("NS") => {
            let Some(Value::Data(b)) = d.get("NS.uuidbytes") else {
                return Ok(0);
            };
            let buf = mem::alloc(16);
            // SAFETY: our 16-byte buffer.
            unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), buf as *mut u8, b.len().min(16)) };
            let cls = objc::class_named("NSUUID").unwrap_or(0);
            let obj = objc::send(m, cls, "alloc", &[])?;
            let obj = objc::send(m, obj, "initWithUUIDBytes:", &[buf])?;
            mem::free(buf);
            return Ok(objc::autorelease(obj));
        }
        _ => {}
    }
    let cls = find_class(m, &names)?;
    if cls == 0 {
        return Ok(0);
    }
    let obj = objc::send(m, cls, "alloc", &[])?;
    // Register the object before decoding its contents, for cycles.
    with_unarchiver(coder, |u| {
        u.decoded.insert(uid, obj);
        u.stack.push(uid);
    });
    let made = objc::send(m, obj, "initWithCoder:", &[coder]);
    with_unarchiver(coder, |u| {
        u.stack.pop();
        u.decoded.remove(&uid);
    });
    let made = made?;
    if made == 0 {
        return Ok(0);
    }
    let made = match objc::send_if_responds(m, made, "awakeAfterUsingCoder:", &[coder])? {
        Some(o) if o != 0 => o,
        _ => made,
    };
    Ok(objc::autorelease(made))
}

fn mutable_copy(m: &mut dyn Machine, obj: Id, mutable: bool) -> Result<Id> {
    if !mutable || obj == 0 {
        return Ok(obj);
    }
    let copy = objc::send(m, obj, "mutableCopy", &[])?;
    Ok(objc::autorelease(copy))
}

fn decode_field_object(m: &mut dyn Machine, coder: Id, key: &str) -> Result<Id> {
    match field(coder, key) {
        Some(Value::Uid(u)) => decode(m, coder, u.get()),
        Some(v) => super::url::from_plist(m, &v),
        None => Ok(0),
    }
}

fn int_field(coder: Id, key: &str) -> i64 {
    match field(coder, key) {
        Some(Value::Integer(i)) => i
            .as_signed()
            .unwrap_or_else(|| i.as_unsigned().unwrap_or(0) as i64),
        Some(Value::Real(r)) => r as i64,
        Some(Value::Boolean(b)) => b as i64,
        _ => 0,
    }
}

fn real_field(coder: Id, key: &str) -> f64 {
    match field(coder, key) {
        Some(Value::Real(r)) => r,
        Some(Value::Integer(i)) => i.as_signed().unwrap_or(0) as f64,
        Some(Value::Boolean(b)) => b as i64 as f64,
        _ => 0.0,
    }
}

fn unarchiver(m: &mut dyn Machine, cls: Class, bytes: &[u8]) -> Result<Id> {
    let obj = objc::send(m, cls, "alloc", &[])?;
    if !load(obj, bytes) {
        objc::release(m, obj)?;
        return Ok(0);
    }
    Ok(obj)
}

/// Decodes the root object of `data` (autoreleased).
fn unarchive_root(m: &mut dyn Machine, cls: Class, data: Id) -> Result<Id> {
    let bytes = nsdata::bytes(m, data)?;
    let coder = unarchiver(m, cls, &bytes)?;
    if coder == 0 {
        return Ok(0);
    }
    let root = decode_field_object(m, coder, "root")?;
    // Keep the result alive past the coder's own references.
    objc::retain(root);
    release_unarchiver(m, coder)?;
    Ok(objc::autorelease(root))
}

fn release_unarchiver(m: &mut dyn Machine, coder: Id) -> Result<()> {
    let objs: Vec<Id> = with_unarchiver(coder, |u| u.decoded.drain().map(|(_, o)| o).collect());
    for o in objs {
        objc::release(m, o)?;
    }
    objc::release(m, coder)
}

fn setup_unarchiver(coder_cls: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = objc::class_named("NSKeyedUnarchiver")
        .unwrap_or_else(|| define_class("NSKeyedUnarchiver", Some(coder_cls), true));
    props::scalars(
        cls,
        &[("requiresSecureCoding", 1), ("decodingFailurePolicy", 1)],
    );
    props::objects(cls, &["delegate", "error"]);
    for sel in [
        "unarchivedObjectOfClass:fromData:error:",
        "unarchivedObjectOfClasses:fromData:error:",
        "unarchivedArrayOfObjectsOfClass:fromData:error:",
        "unarchivedArrayOfObjectsOfClasses:fromData:error:",
    ] {
        cm(cls, sel, |m| {
            let (cls, data, err) = (m.x(0), m.x(3), m.x(4));
            clear_error(err);
            let root = unarchive_root(m, cls, data)?;
            ret(m, root)
        });
    }
    cm(
        cls,
        "unarchivedDictionaryWithKeysOfClass:objectsOfClass:fromData:error:",
        |m| {
            let (cls, data, err) = (m.x(0), m.x(4), m.x(5));
            clear_error(err);
            let root = unarchive_root(m, cls, data)?;
            ret(m, root)
        },
    );
    cm(cls, "unarchiveTopLevelObjectWithData:error:", |m| {
        let (cls, data, err) = (m.x(0), m.x(2), m.x(3));
        clear_error(err);
        let root = unarchive_root(m, cls, data)?;
        ret(m, root)
    });
    cm(cls, "unarchiveObjectWithData:", |m| {
        let (cls, data) = (m.x(0), m.x(2));
        let root = unarchive_root(m, cls, data)?;
        ret(m, root)
    });
    cm(cls, "unarchiveObjectWithFile:", |m| {
        let (cls, path) = (m.x(0), string_value(m.x(2)));
        let Some(bytes) = path.and_then(|p| crate::host::files().read(p.as_ref()).ok()) else {
            return ret(m, 0);
        };
        let data = nsdata::data(&bytes);
        let root = unarchive_root(m, cls, data)?;
        ret(m, root)
    });
    im(cls, "initForReadingFromData:error:", |m| {
        let (obj, data, err) = (m.x(0), m.x(2), m.x(3));
        clear_error(err);
        if !load(obj, &nsdata::bytes(m, data)?) {
            objc::release(m, obj)?;
            return ret(m, 0);
        }
        ret(m, obj)
    });
    im(cls, "initForReadingWithData:", |m| {
        let (obj, data) = (m.x(0), m.x(2));
        if !load(obj, &nsdata::bytes(m, data)?) {
            objc::release(m, obj)?;
            return ret(m, 0);
        }
        props::set_raw(obj, "requiresSecureCoding", 0);
        ret(m, obj)
    });
    for (sel, f) in [
        (
            "allowsKeyedCoding",
            (|m: &mut dyn Machine| ret_bool(m, true)) as HostFn,
        ),
        ("containsValueForKey:", |m| {
            let has = field(m.x(0), &key(m, 2)).is_some();
            ret_bool(m, has)
        }),
        ("decodeObjectForKey:", |m| {
            let (coder, k) = (m.x(0), key(m, 2));
            let o = decode_field_object(m, coder, &k)?;
            ret(m, o)
        }),
        ("decodeObjectOfClass:forKey:", |m| {
            let (coder, k) = (m.x(0), key(m, 3));
            let o = decode_field_object(m, coder, &k)?;
            ret(m, o)
        }),
        ("decodeObjectOfClasses:forKey:", |m| {
            let (coder, k) = (m.x(0), key(m, 3));
            let o = decode_field_object(m, coder, &k)?;
            ret(m, o)
        }),
        ("decodeArrayOfObjectsOfClass:forKey:", |m| {
            let (coder, k) = (m.x(0), key(m, 3));
            let o = decode_field_object(m, coder, &k)?;
            ret(m, o)
        }),
        ("decodeArrayOfObjectsOfClasses:forKey:", |m| {
            let (coder, k) = (m.x(0), key(m, 3));
            let o = decode_field_object(m, coder, &k)?;
            ret(m, o)
        }),
        (
            "decodeDictionaryWithKeysOfClass:objectsOfClass:forKey:",
            |m| {
                let (coder, k) = (m.x(0), key(m, 4));
                let o = decode_field_object(m, coder, &k)?;
                ret(m, o)
            },
        ),
        ("decodeTopLevelObjectForKey:error:", |m| {
            let (coder, k, err) = (m.x(0), key(m, 2), m.x(3));
            clear_error(err);
            let o = decode_field_object(m, coder, &k)?;
            ret(m, o)
        }),
        ("decodeBoolForKey:", |m| {
            let v = int_field(m.x(0), &key(m, 2)) != 0;
            ret_bool(m, v)
        }),
        ("decodeIntegerForKey:", decode_int),
        ("decodeInt64ForKey:", decode_int),
        ("decodeIntForKey:", decode_int),
        ("decodeInt32ForKey:", decode_int),
        ("decodeDoubleForKey:", |m| {
            let v = real_field(m.x(0), &key(m, 2));
            m.set_d(0, v);
            Ok(())
        }),
        ("decodeFloatForKey:", |m| {
            let v = real_field(m.x(0), &key(m, 2)) as f32;
            m.set_d(0, f64::from_bits(v.to_bits() as u64));
            Ok(())
        }),
        ("decodeBytesForKey:returnedLength:", |m| {
            let (coder, k, len_out) = (m.x(0), key(m, 2), m.x(3));
            let bytes = match field(coder, &k) {
                Some(Value::Data(b)) => b,
                _ => Vec::new(),
            };
            if len_out != 0 {
                // SAFETY: an `NSUInteger *`.
                unsafe { mem::write(len_out, bytes.len() as u64) };
            }
            if bytes.is_empty() {
                return ret(m, 0);
            }
            // The bytes live as long as the coder, as on iOS: an
            // autoreleased data object holds them.
            let d = nsdata::data(&bytes);
            ret(m, nsdata::pointer_of(d))
        }),
        ("finishDecoding", |_| Ok(())),
        ("failWithError:", |m| {
            let (coder, e) = (m.x(0), m.x(2));
            props::set_object(m, coder, "error", e)
        }),
    ] {
        im(cls, sel, f);
    }
}

fn decode_int(m: &mut dyn Machine) -> Result<()> {
    let v = int_field(m.x(0), &key(m, 2));
    ret(m, v as u64)
}

pub(crate) fn setup(nsobject: Class) {
    let coder = objc::class_named("NSCoder")
        .unwrap_or_else(|| objc::define_class("NSCoder", Some(nsobject), false));
    setup_archiver(coder);
    setup_unarchiver(coder);
}
