//! Compiled nibs and storyboards: UINib, UIStoryboard and the coder that
//! turns a nib's objects into live ones.
//!
//! A compiled nib (`.nib`, also each scene in a `.storyboardc`) is a
//! `NIBArchive`: a flat list of objects, each a class name and an ordered
//! list of key/value pairs. The format is described in banane's
//! `docs/formats/nib-archive.md`; banane writes it and this reads it.
//! Object 0 is the root, whose `UINibObjectsKey`, `UINibTopLevelObjectsKey`
//! and `UINibConnectionsKey` list the nib's objects, the ones handed back to
//! the caller, and the outlet and action connections.
//!
//! Each object is made by sending `-initWithCoder:` to a freshly allocated
//! instance of its class, with the coder reading from that object's keys.
//! `UIProxyObject`s stand for objects from outside the nib (the owner, and
//! the storyboard for a storyboard scene), and `UIClassSwapper` makes an
//! object of a custom class (Interface Builder's "Custom Class").

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::{ret, ret_bool};
use crate::foundation::{self, collections, props, string, string_value};
use crate::graphics::{Color, Rect};
use crate::mem;
use crate::objc::{self, Class, Id, Payload};

// ---- The archive ------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Int(i64),
    Bool(bool),
    Float(f32),
    Double(f64),
    Data(Vec<u8>),
    Nil,
    Object(usize),
}

#[derive(Debug, Clone)]
struct Object {
    class: String,
    values: Vec<(String, Value)>,
}

impl Object {
    fn get(&self, key: &str) -> Option<&Value> {
        self.values.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// The values stored under `UINibEncoderEmptyKey`: an array's items, or
    /// a dictionary's keys and values in turn.
    fn items(&self) -> Vec<&Value> {
        self.values
            .iter()
            .filter(|(k, _)| k == "UINibEncoderEmptyKey")
            .map(|(_, v)| v)
            .collect()
    }
}

#[derive(Debug, Default)]
struct Archive {
    objects: Vec<Object>,
    /// Classes to use instead when one isn't available.
    fallbacks: HashMap<String, Vec<String>>,
}

fn varint(d: &[u8], at: &mut usize) -> Option<u64> {
    // Seven bits per byte, least significant first; the last byte has its
    // high bit set.
    let mut v = 0u64;
    let mut shift = 0;
    loop {
        let b = *d.get(*at)?;
        *at += 1;
        v |= ((b & 0x7f) as u64) << shift;
        if b & 0x80 != 0 {
            return Some(v);
        }
        shift += 7;
        if shift > 63 {
            return None;
        }
    }
}

fn parse(d: &[u8]) -> Option<Archive> {
    if d.get(..10)? != b"NIBArchive" {
        return None;
    }
    let h = |i: usize| -> Option<usize> {
        let b = d.get(10 + 4 * i..14 + 4 * i)?;
        Some(u32::from_le_bytes(b.try_into().ok()?) as usize)
    };
    let (nobj, oobj, nkey, okey) = (h(2)?, h(3)?, h(4)?, h(5)?);
    let (nval, oval, ncls, ocls) = (h(6)?, h(7)?, h(8)?, h(9)?);
    let mut at = ocls;
    let mut classes = Vec::new();
    let mut extras = Vec::new();
    for _ in 0..ncls {
        let len = varint(d, &mut at)? as usize;
        let n = varint(d, &mut at)? as usize;
        let mut ex = Vec::new();
        for _ in 0..n {
            let b = d.get(at..at + 4)?;
            ex.push(u32::from_le_bytes(b.try_into().ok()?) as usize);
            at += 4;
        }
        let name = d.get(at..at + len)?;
        at += len;
        let name = name.strip_suffix(&[0]).unwrap_or(name);
        classes.push(String::from_utf8_lossy(name).into_owned());
        extras.push(ex);
    }
    let mut fallbacks = HashMap::new();
    for (i, ex) in extras.iter().enumerate() {
        if !ex.is_empty() {
            let names = ex.iter().filter_map(|x| classes.get(*x).cloned()).collect();
            fallbacks.insert(classes[i].clone(), names);
        }
    }
    at = okey;
    let mut keys = Vec::new();
    for _ in 0..nkey {
        let len = varint(d, &mut at)? as usize;
        keys.push(String::from_utf8_lossy(d.get(at..at + len)?).into_owned());
        at += len;
    }
    at = oval;
    let mut values = Vec::new();
    for _ in 0..nval {
        let k = varint(d, &mut at)? as usize;
        let t = *d.get(at)?;
        at += 1;
        let mut take = |n: usize| -> Option<&[u8]> {
            let b = d.get(at..at + n)?;
            at += n;
            Some(b)
        };
        let v = match t {
            0 => Value::Int(take(1)?[0] as i8 as i64),
            1 => Value::Int(i16::from_le_bytes(take(2)?.try_into().ok()?) as i64),
            2 => Value::Int(i32::from_le_bytes(take(4)?.try_into().ok()?) as i64),
            3 => Value::Int(i64::from_le_bytes(take(8)?.try_into().ok()?)),
            4 => Value::Bool(false),
            5 => Value::Bool(true),
            6 => Value::Float(f32::from_le_bytes(take(4)?.try_into().ok()?)),
            7 => Value::Double(f64::from_le_bytes(take(8)?.try_into().ok()?)),
            8 => {
                let n = varint(d, &mut at)? as usize;
                let b = d.get(at..at + n)?.to_vec();
                at += n;
                Value::Data(b)
            }
            9 => Value::Nil,
            10 => Value::Object(u32::from_le_bytes(take(4)?.try_into().ok()?) as usize),
            _ => return None,
        };
        values.push((keys.get(k)?.clone(), v));
    }
    at = oobj;
    let mut objects = Vec::new();
    for _ in 0..nobj {
        let c = varint(d, &mut at)? as usize;
        let first = varint(d, &mut at)? as usize;
        let n = varint(d, &mut at)? as usize;
        objects.push(Object {
            class: classes.get(c)?.clone(),
            values: values.get(first..first + n)?.to_vec(),
        });
    }
    Some(Archive { objects, fallbacks })
}

/// Geometry values (`UIBounds`, `UICenter`, insets) are data: a type byte,
/// `0x07` for doubles or `0x06` for floats, then the numbers.
fn geometry(v: Option<&Value>) -> Vec<f64> {
    match v {
        Some(Value::Data(d)) if d.first() == Some(&7) => d[1..]
            .as_chunks::<8>()
            .0
            .iter()
            .map(|c| f64::from_le_bytes(*c))
            .collect(),
        Some(Value::Data(d)) if d.first() == Some(&6) => d[1..]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c) as f64)
            .collect(),
        _ => Vec::new(),
    }
}

// ---- The coder ----------------------------------------------------------------

/// What `UINibDecoder` reads from: the archive, the object `-initWithCoder:`
/// is reading now, and the objects made so far (held until the coder goes).
#[derive(Default)]
struct DecoderData {
    archive: Arc<Archive>,
    current: usize,
    decoded: HashMap<usize, Id>,
    owner: Id,
    externals: Vec<(String, Id)>,
    /// Bytes handed out by `decodeBytesForKey:returnedLength:`.
    buffers: Vec<u64>,
}

impl Payload for DecoderData {
    fn references(&self) -> Vec<Id> {
        self.decoded.values().copied().filter(|&o| o != 0).collect()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn decoder_class() -> Class {
    objc::class_named("UINibDecoder").expect("UINibDecoder")
}

/// The value under `key` in the object being decoded.
fn value(coder: Id, key: &str) -> Option<Value> {
    objc::payload(coder, |d: &mut DecoderData| {
        d.archive.objects.get(d.current)?.get(key).cloned()
    })
}

/// A number or BOOL under `key` in the object being decoded, if there is
/// one: for classes outside UIKit that decode their own keys.
pub(crate) fn coded_number(coder: Id, key: &str) -> Option<f64> {
    value(coder, key).map(|v| double_value(Some(v)))
}

fn key_arg(m: &dyn Machine) -> String {
    string_value(m.x(2)).unwrap_or_default()
}

fn int_value(v: Option<Value>) -> i64 {
    match v {
        Some(Value::Int(i)) => i,
        Some(Value::Bool(b)) => b as i64,
        Some(Value::Float(f)) => f as i64,
        Some(Value::Double(d)) => d as i64,
        _ => 0,
    }
}

fn double_value(v: Option<Value>) -> f64 {
    match v {
        Some(Value::Int(i)) => i as f64,
        Some(Value::Bool(b)) => b as i64 as f64,
        Some(Value::Float(f)) => f as f64,
        Some(Value::Double(d)) => d,
        _ => 0.0,
    }
}

/// The live object for archive object `idx`, made on first use. The coder
/// keeps a reference to it.
fn decode(m: &mut dyn Machine, coder: Id, idx: usize) -> Result<Id> {
    if let Some(o) = objc::payload(coder, |d: &mut DecoderData| d.decoded.get(&idx).copied()) {
        return Ok(o);
    }
    let (archive, owner, externals) = objc::payload(coder, |d: &mut DecoderData| {
        (d.archive.clone(), d.owner, d.externals.clone())
    });
    let Some(object) = archive.objects.get(idx) else {
        return Ok(0);
    };
    let remember = |o: Id| {
        objc::payload(coder, |d: &mut DecoderData| d.decoded.insert(idx, o));
    };
    let string_of = |v: Option<&Value>| -> Option<String> {
        let Some(Value::Object(i)) = v else {
            return None;
        };
        match archive.objects.get(*i)?.get("NS.bytes")? {
            Value::Data(b) => Some(String::from_utf8_lossy(b).into_owned()),
            _ => None,
        }
    };
    let obj = match object.class.as_str() {
        "NSString" | "NSMutableString" => {
            let text = match object.get("NS.bytes") {
                Some(Value::Data(b)) => String::from_utf8_lossy(b).into_owned(),
                _ => String::new(),
            };
            let s = foundation::new_string(&text);
            if object.class == "NSMutableString" {
                let copy = objc::send(m, s, "mutableCopy", &[])?;
                objc::release(m, s)?;
                copy
            } else {
                s
            }
        }
        "NSArray" | "NSMutableArray" | "NSSet" | "NSMutableSet" => {
            let mut items = Vec::new();
            for v in object.items() {
                if let Value::Object(i) = v {
                    let o = decode(m, coder, *i)?;
                    if o != 0 {
                        items.push(o);
                    }
                }
            }
            let cls = objc::class_named(&object.class).unwrap_or(0);
            let array = collections::array(&items);
            objc::send(m, cls, "alloc", &[])
                .and_then(|a| objc::send(m, a, "initWithArray:", &[array]))?
        }
        "NSDictionary" | "NSMutableDictionary" => {
            let mut entries = Vec::new();
            for pair in object.items().chunks(2) {
                if let [Value::Object(k), Value::Object(v)] = pair {
                    let (k, v) = (decode(m, coder, *k)?, decode(m, coder, *v)?);
                    if k != 0 && v != 0 {
                        entries.push((k, v));
                    }
                }
            }
            let cls = objc::class_named(&object.class).unwrap_or(0);
            collections::new_dictionary_of(m, cls, &entries)?
        }
        "UIProxyObject" => {
            let id = string_of(object.get("UIProxiedObjectIdentifier")).unwrap_or_default();
            let o = match id.as_str() {
                "IBFilesOwner" => owner,
                "IBFirstResponder" => 0,
                _ => externals
                    .iter()
                    .find(|(name, _)| *name == id)
                    .map_or(0, |(_, o)| *o),
            };
            objc::retain(o)
        }
        "UIClassSwapper" => {
            let name = string_of(object.get("UIClassName")).unwrap_or_default();
            let original = string_of(object.get("UIOriginalClassName")).unwrap_or_default();
            let cls = objc::class_named(&name)
                .or_else(|| objc::class_named(&original))
                .ok_or_else(|| {
                    Trap::Crash(format!("the nib names class {name}, which doesn't exist"))
                })?;
            init_with_coder(m, coder, idx, cls)?
        }
        name => {
            let cls = std::iter::once(name)
                .chain(
                    archive
                        .fallbacks
                        .get(name)
                        .into_iter()
                        .flatten()
                        .map(String::as_str),
                )
                .find_map(objc::class_named)
                .ok_or_else(|| {
                    Trap::Crash(format!("the nib uses class {name}, which doesn't exist"))
                })?;
            init_with_coder(m, coder, idx, cls)?
        }
    };
    remember(obj);
    Ok(obj)
}

/// `[[cls alloc] initWithCoder:coder]`, with the coder reading object `idx`.
fn init_with_coder(m: &mut dyn Machine, coder: Id, idx: usize, cls: Class) -> Result<Id> {
    let obj = objc::send(m, cls, "alloc", &[])?;
    // Objects that refer back to this one while it decodes get it as
    // allocated, as with NSKeyedUnarchiver.
    let prev = objc::payload(coder, |d: &mut DecoderData| {
        d.decoded.insert(idx, obj);
        std::mem::replace(&mut d.current, idx)
    });
    let made = objc::send(m, obj, "initWithCoder:", &[coder]);
    objc::payload(coder, |d: &mut DecoderData| {
        d.current = prev;
        d.decoded.remove(&idx);
    });
    made
}

/// Makes the objects of a nib. `owner` stands for `IBFilesOwner`, and
/// `externals` for the other proxies by identifier. Returns the top-level
/// objects (an autoreleased array).
fn instantiate(
    m: &mut dyn Machine,
    archive: Arc<Archive>,
    owner: Id,
    externals: Vec<(String, Id)>,
) -> Result<Id> {
    let coder = objc::create_instance(decoder_class());
    objc::payload(coder, |d: &mut DecoderData| {
        d.archive = archive.clone();
        d.owner = owner;
        d.externals = externals;
    });
    let root_ref = |key: &str| match archive.objects.first().and_then(|o| o.get(key)) {
        Some(Value::Object(i)) => Some(*i),
        _ => None,
    };
    let list = |key: &str| -> Vec<usize> {
        root_ref(key)
            .and_then(|i| archive.objects.get(i))
            .map(|o| {
                o.items()
                    .into_iter()
                    .filter_map(|v| match v {
                        Value::Object(i) => Some(*i),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut made = Vec::new();
    for i in list("UINibObjectsKey") {
        let o = decode(m, coder, i)?;
        if o != 0 && archive.objects[i].class != "UIProxyObject" {
            made.push(o);
        }
    }
    let mut top = Vec::new();
    // The proxies (the owner, the first responder and external objects)
    // are listed with the top-level objects in the archive, but come from
    // outside the nib, and UIKit leaves them out of what it returns: VLC
    // takes the first object of its VLCEmptyLibraryView nib as the view.
    for i in list("UINibTopLevelObjectsKey") {
        let o = decode(m, coder, i)?;
        if o != 0 && archive.objects[i].class != "UIProxyObject" {
            top.push(o);
        }
    }
    for i in list("UINibConnectionsKey") {
        connect(m, coder, &archive.objects[i])?;
    }
    for &o in &made {
        objc::send_if_responds(m, o, "awakeFromNib", &[])?;
    }
    let array = collections::array(&top);
    objc::release(m, coder)?;
    Ok(array)
}

/// Makes one connection: an outlet (`UIRuntimeOutletConnection`, set with
/// key-value coding) or an action (`UIRuntimeEventConnection`).
fn connect(m: &mut dyn Machine, coder: Id, conn: &Object) -> Result<()> {
    let obj = |m: &mut dyn Machine, key: &str| -> Result<Id> {
        match conn.get(key) {
            Some(Value::Object(i)) => decode(m, coder, *i),
            _ => Ok(0),
        }
    };
    let (source, dest, label) = (
        obj(m, "UISource")?,
        obj(m, "UIDestination")?,
        obj(m, "UILabel")?,
    );
    match conn.class.as_str() {
        "UIRuntimeOutletConnection" | "UIRuntimeOutletCollectionConnection" if source != 0 => {
            objc::send(m, source, "setValue:forKey:", &[dest, label])?;
        }
        "UIRuntimeEventConnection" if source != 0 => {
            let action = string_value(label).unwrap_or_default();
            let mask = match conn.get("UIEventMask") {
                Some(Value::Int(i)) => *i as u64,
                _ => 0,
            };
            objc::send(
                m,
                source,
                "addTarget:action:forControlEvents:",
                &[dest, objc::sel(&action), mask],
            )?;
        }
        _ => {}
    }
    Ok(())
}

fn load_archive(path: &Path) -> Result<Arc<Archive>> {
    let bytes = crate::host::files()
        .read(path)
        .map_err(|e| Trap::Crash(format!("cannot read nib {}: {e}", path.display())))?;
    parse(&bytes)
        .map(Arc::new)
        .ok_or_else(|| Trap::Crash(format!("{} is not a compiled nib", path.display())))
}

// ---- UINib ------------------------------------------------------------------------

#[derive(Default)]
struct NibData {
    archive: Arc<Archive>,
}

impl Payload for NibData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// The folder a bundle's resources are in (the main bundle for nil).
fn bundle_dir(m: &mut dyn Machine, bundle: Id) -> Result<PathBuf> {
    if bundle != 0 {
        let path = objc::send(m, bundle, "bundlePath", &[])?;
        if let Some(p) = string_value(path) {
            return Ok(PathBuf::from(p));
        }
    }
    Ok(crate::env::with(|e| e.bundle_path.clone()))
}

/// A resource in `dir`, at its top level or in a localization folder.
fn find_resource(dir: &Path, name: &str) -> Option<PathBuf> {
    ["", "Base.lproj", "en.lproj"]
        .iter()
        .map(|sub| dir.join(sub).join(name))
        .find(|p| crate::host::files::exists(p))
}

/// The path of nib `name`: a `.nib` file, or a `.nib` folder holding
/// `runtime.nib`.
fn nib_path(dir: &Path, name: &str) -> Option<PathBuf> {
    let p = find_resource(dir, &format!("{name}.nib"))?;
    if crate::host::files::is_dir(&p) {
        Some(p.join("runtime.nib")).filter(|r| crate::host::files::exists(r))
    } else {
        Some(p)
    }
}

fn new_nib(m: &mut dyn Machine, archive: Arc<Archive>) -> Result<Id> {
    let cls = objc::class_named("UINib").expect("UINib");
    let nib = objc::send(m, cls, "alloc", &[])?;
    objc::payload(nib, |n: &mut NibData| n.archive = archive);
    Ok(objc::autorelease(nib))
}

/// The proxies an options dictionary's `UINibExternalObjects` names.
fn externals_of(dict: Id) -> Vec<(String, Id)> {
    if dict == 0 {
        return Vec::new();
    }
    collections::entries(dict)
        .into_iter()
        .filter_map(|(k, v)| Some((string_value(k)?, v)))
        .collect()
}

fn setup_nib(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let nib = define_class("UINib", Some(nsobject), true);
    cm(nib, "nibWithNibName:bundle:", |m| {
        let (name, bundle) = (key_arg(m), m.x(3));
        let dir = bundle_dir(m, bundle)?;
        let Some(path) = nib_path(&dir, &name) else {
            return ret(m, 0);
        };
        let archive = load_archive(&path)?;
        let nib = new_nib(m, archive)?;
        ret(m, nib)
    });
    cm(nib, "nibWithData:bundle:", |m| {
        let bytes = {
            let o = m.x(2);
            foundation::data::bytes(m, o)?
        };
        let Some(archive) = parse(&bytes) else {
            return ret(m, 0);
        };
        let nib = new_nib(m, Arc::new(archive))?;
        ret(m, nib)
    });
    im(nib, "instantiateWithOwner:options:", |m| {
        let (this, owner, options) = (m.x(0), m.x(2), m.x(3));
        let externals = if options != 0 {
            let key = string("UINibExternalObjects");
            let d = objc::send(m, options, "objectForKey:", &[key])?;
            externals_of(d)
        } else {
            Vec::new()
        };
        let archive = objc::payload(this, |n: &mut NibData| n.archive.clone());
        let top = instantiate(m, archive, owner, externals)?;
        ret(m, top)
    });

    // UIKit's NSBundle addition: the nib's top-level objects, or nil when
    // the bundle has no nib of that name.
    if let Some(bundle) = objc::class_named("NSBundle") {
        im(bundle, "loadNibNamed:owner:options:", |m| {
            let (this, name, owner, options) = (m.x(0), m.x(2), m.x(3), m.x(4));
            let cls = objc::class_named("UINib").unwrap_or(0);
            let nib = objc::send(m, cls, "nibWithNibName:bundle:", &[name, this])?;
            if nib == 0 {
                return ret(m, 0);
            }
            let top = objc::send(m, nib, "instantiateWithOwner:options:", &[owner, options])?;
            ret(m, top)
        });
    }

    let coder = objc::class_named("NSCoder")
        .unwrap_or_else(|| define_class("NSCoder", Some(nsobject), false));
    let decoder = define_class("UINibDecoder", Some(coder), true);
    for (sel, f) in [
        (
            "allowsKeyedCoding",
            (|m: &mut dyn Machine| ret_bool(m, true)) as HostFn,
        ),
        ("containsValueForKey:", |m| {
            let has = value(m.x(0), &key_arg(m)).is_some();
            ret_bool(m, has)
        }),
        ("decodeObjectForKey:", |m| {
            let (coder, key) = (m.x(0), key_arg(m));
            let o = match value(coder, &key) {
                Some(Value::Object(i)) => decode(m, coder, i)?,
                _ => 0,
            };
            ret(m, o)
        }),
        ("decodeBoolForKey:", |m| {
            let v = int_value(value(m.x(0), &key_arg(m))) != 0;
            ret_bool(m, v)
        }),
        ("decodeIntegerForKey:", decode_int),
        ("decodeIntForKey:", decode_int),
        ("decodeInt32ForKey:", decode_int),
        ("decodeInt64ForKey:", decode_int),
        ("decodeDoubleForKey:", |m| {
            let v = double_value(value(m.x(0), &key_arg(m)));
            m.set_d(0, v);
            Ok(())
        }),
        ("decodeFloatForKey:", |m| {
            let v = double_value(value(m.x(0), &key_arg(m))) as f32;
            m.set_d(0, f64::from_bits(v.to_bits() as u64));
            Ok(())
        }),
        ("decodeCGRectForKey:", |m| decode_doubles(m, 4)),
        ("decodeCGPointForKey:", |m| decode_doubles(m, 2)),
        ("decodeCGSizeForKey:", |m| decode_doubles(m, 2)),
        ("decodeUIEdgeInsetsForKey:", |m| decode_doubles(m, 4)),
        ("decodeDirectionalEdgeInsetsForKey:", |m| {
            decode_doubles(m, 4)
        }),
        ("decodeBytesForKey:returnedLength:", |m| {
            let (coder, key, len_out) = (m.x(0), key_arg(m), m.x(3));
            let Some(Value::Data(bytes)) = value(coder, &key) else {
                if len_out != 0 {
                    // SAFETY: an `NSUInteger *`.
                    unsafe { mem::write(len_out, 0u64) };
                }
                return ret(m, 0);
            };
            let p = mem::leak(bytes.len().max(1));
            // SAFETY: a fresh allocation of at least the data's size.
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), p as *mut u8, bytes.len()) };
            objc::payload(coder, |d: &mut DecoderData| d.buffers.push(p));
            if len_out != 0 {
                // SAFETY: an `NSUInteger *`.
                unsafe { mem::write(len_out, bytes.len() as u64) };
            }
            ret(m, p)
        }),
    ] {
        im(decoder, sel, f);
    }
}

fn decode_int(m: &mut dyn Machine) -> Result<()> {
    let v = int_value(value(m.x(0), &key_arg(m)));
    ret(m, v as u64)
}

fn decode_doubles(m: &mut dyn Machine, n: usize) -> Result<()> {
    let v = geometry(value(m.x(0), &key_arg(m)).as_ref());
    for i in 0..n {
        m.set_d(i, v.get(i).copied().unwrap_or(0.0));
    }
    Ok(())
}

// ---- UIStoryboard -------------------------------------------------------------

#[derive(Default)]
struct StoryboardData {
    dir: PathBuf,
    entry: Option<String>,
    nibs: HashMap<String, String>,
}

impl Payload for StoryboardData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// Makes the storyboard `name` from `bundle`'s resources, or nil.
pub(crate) fn storyboard_named(m: &mut dyn Machine, name: &str, bundle: Id) -> Result<Id> {
    let dir = bundle_dir(m, bundle)?;
    let Some(sb_dir) = find_resource(&dir, &format!("{name}.storyboardc")) else {
        return Ok(0);
    };
    let info = crate::host::files::read_plist(&sb_dir.join("Info.plist"));
    let info = info.as_ref().and_then(|v| v.as_dictionary());
    let entry = info
        .and_then(|d| d.get("UIStoryboardDesignatedEntryPointIdentifier"))
        .and_then(|v| v.as_string())
        .map(str::to_owned);
    let nibs = info
        .and_then(|d| d.get("UIViewControllerIdentifiersToNibNames"))
        .and_then(|v| v.as_dictionary())
        .map(|d| {
            d.iter()
                .filter_map(|(k, v)| Some((k.clone(), v.as_string()?.to_owned())))
                .collect()
        })
        .unwrap_or_default();
    let cls = objc::class_named("UIStoryboard").expect("UIStoryboard");
    let sb = objc::send(m, cls, "alloc", &[])?;
    objc::payload(sb, |s: &mut StoryboardData| {
        s.dir = sb_dir;
        s.entry = entry;
        s.nibs = nibs;
    });
    Ok(objc::autorelease(sb))
}

/// Makes the view controller with storyboard identifier `id`.
fn instantiate_controller(m: &mut dyn Machine, sb: Id, id: &str) -> Result<Id> {
    let (dir, nib) = objc::payload(sb, |s: &mut StoryboardData| {
        (s.dir.clone(), s.nibs.get(id).cloned())
    });
    let Some(nib) = nib else {
        return Err(Trap::Crash(format!(
            "Storyboard doesn't contain a view controller with identifier '{id}'"
        )));
    };
    let archive = load_archive(&dir.join(format!("{nib}.nib")))?;
    // The scene's nib connects the controller to the owner's
    // `sceneViewController` outlet.
    let scene_cls = objc::class_named("UIStoryboardScene").expect("UIStoryboardScene");
    let scene = objc::send(m, scene_cls, "new", &[])?;
    instantiate(
        m,
        archive,
        scene,
        vec![("UIStoryboardPlaceholder".into(), sb)],
    )?;
    let vc = props::get(scene, "sceneViewController");
    objc::retain(vc);
    objc::release(m, scene)?;
    Ok(objc::autorelease(vc))
}

fn setup_storyboard(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let scene = define_class("UIStoryboardScene", Some(nsobject), false);
    props::objects(scene, &["sceneViewController"]);

    let sb = define_class("UIStoryboard", Some(nsobject), true);
    cm(sb, "storyboardWithName:bundle:", |m| {
        let (name, bundle) = (key_arg(m), m.x(3));
        let s = storyboard_named(m, &name, bundle)?;
        if s == 0 {
            return Err(Trap::Crash(format!(
                "Could not find a storyboard named '{name}' in bundle"
            )));
        }
        ret(m, s)
    });
    im(sb, "instantiateInitialViewController", |m| {
        let this = m.x(0);
        let entry = objc::payload(this, |s: &mut StoryboardData| s.entry.clone());
        let vc = match entry {
            Some(id) => instantiate_controller(m, this, &id)?,
            None => 0,
        };
        ret(m, vc)
    });
    im(sb, "instantiateViewControllerWithIdentifier:", |m| {
        let (this, id) = (m.x(0), key_arg(m));
        let vc = instantiate_controller(m, this, &id)?;
        ret(m, vc)
    });
}

/// The nib folder of the storyboard a view controller came from.
fn storyboard_dir(sb: Id) -> Option<PathBuf> {
    objc::try_payload(sb, |s: &mut StoryboardData| s.dir.clone())
}

/// Loads a view controller's view from its nib, if it has one: the nib
/// sets the view through the owner's `view` outlet. Returns whether it did.
/// The nib a controller made without a nib name loads its view from, as
/// UIKit documents: for `MyViewController`, `MyView.nib`, else
/// `MyViewController.nib`, in the main bundle.
fn default_nib_name(m: &mut dyn Machine, vc: Id) -> Result<Option<String>> {
    let class = objc::class_name(objc::isa(vc));
    // A Swift class's runtime name is qualified by its module.
    let class = class.rsplit('.').next().unwrap_or(&class).to_owned();
    if class.starts_with("UI") || class.starts_with('_') {
        return Ok(None);
    }
    let dir = bundle_dir(m, 0)?;
    let mut names = Vec::new();
    if let Some(stem) = class.strip_suffix("Controller").filter(|s| !s.is_empty()) {
        names.push(stem.to_owned());
    }
    names.push(class);
    Ok(names.into_iter().find(|n| nib_path(&dir, n).is_some()))
}

pub(crate) fn load_controller_view(m: &mut dyn Machine, vc: Id) -> Result<bool> {
    let name = match string_value(props::get(vc, "nibName")) {
        Some(name) => name,
        None if props::get(vc, "storyboard") == 0 => match default_nib_name(m, vc)? {
            Some(name) => name,
            None => return Ok(false),
        },
        None => return Ok(false),
    };
    let sb = props::get(vc, "storyboard");
    let path = match storyboard_dir(sb) {
        Some(dir) => {
            Some(dir.join(format!("{name}.nib"))).filter(|p| crate::host::files::exists(p))
        }
        None => {
            let bundle = props::get(vc, "nibBundle");
            let dir = bundle_dir(m, bundle)?;
            nib_path(&dir, &name)
        }
    };
    let Some(path) = path else {
        return Err(Trap::Crash(format!(
            "Could not load NIB in bundle with name '{name}'"
        )));
    };
    let archive = load_archive(&path)?;
    let mut externals = vec![];
    if sb != 0 {
        externals.push(("UIStoryboardPlaceholder".to_owned(), sb));
    }
    externals.extend(externals_of(props::get(vc, "_externalObjects")));
    instantiate(m, archive, vc, externals)?;
    Ok(true)
}

// ---- initWithCoder: for UIKit classes -------------------------------------------

fn decode_key(m: &mut dyn Machine, coder: Id, key: &str) -> Result<Id> {
    objc::send(m, coder, "decodeObjectForKey:", &[string(key)])
}

fn view_init_with_coder(m: &mut dyn Machine) -> Result<()> {
    let (obj, coder) = (m.x(0), m.x(2));
    let bounds = geometry(value(coder, "UIBounds").as_ref());
    let center = geometry(value(coder, "UICenter").as_ref());
    let (w, h) = (
        bounds.get(2).copied().unwrap_or(0.0),
        bounds.get(3).copied().unwrap_or(0.0),
    );
    let (cx, cy) = (
        center.first().copied().unwrap_or(w / 2.0),
        center.get(1).copied().unwrap_or(h / 2.0),
    );
    let frame = Rect::new(cx - w / 2.0, cy - h / 2.0, w, h);
    let view_cls = super::view::view_class();
    let obj = objc::send_super(
        m,
        obj,
        view_cls,
        "initWithFrame:",
        &[],
        &[frame.x, frame.y, frame.width, frame.height],
    )?;
    if obj == 0 {
        return ret(m, 0);
    }
    let bg = decode_key(m, coder, "UIBackgroundColor")?;
    if bg != 0 {
        objc::send(m, obj, "setBackgroundColor:", &[bg])?;
    }
    let int = |k: &str| int_value(value(coder, k));
    let has = |k: &str| value(coder, k).is_some();
    if has("UIAutoresizingMask") {
        objc::send(
            m,
            obj,
            "setAutoresizingMask:",
            &[int("UIAutoresizingMask") as u64],
        )?;
    }
    if has("UIContentMode") {
        objc::send(m, obj, "setContentMode:", &[int("UIContentMode") as u64])?;
    }
    if has("UITag") {
        objc::send(m, obj, "setTag:", &[int("UITag") as u64])?;
    }
    objc::send(m, obj, "setHidden:", &[(int("UIHidden") != 0) as u64])?;
    objc::send(m, obj, "setOpaque:", &[(int("UIOpaque") != 0) as u64])?;
    if int("UIClipsToBounds") != 0 {
        objc::send(m, obj, "setClipsToBounds:", &[1])?;
    }
    if int("UIUserInteractionDisabled") != 0 {
        objc::send(m, obj, "setUserInteractionEnabled:", &[0])?;
    }
    if has("UIAlpha") {
        let a = double_value(value(coder, "UIAlpha"));
        objc::send_f(m, obj, "setAlpha:", &[], &[a])?;
    }
    let subviews = decode_key(m, coder, "UISubviews")?;
    if subviews != 0 {
        for v in collections::items(subviews) {
            objc::send(m, obj, "addSubview:", &[v])?;
        }
    }
    // Auto Layout: constraints the view holds, which take part in layout
    // once the nib is loaded, and its content priorities ("{h, v}").
    if int("UIViewDoesNotTranslateAutoresizingMaskIntoConstraints") != 0 {
        objc::send(
            m,
            obj,
            "setTranslatesAutoresizingMaskIntoConstraints:",
            &[0],
        )?;
    }
    for (key, sel) in [
        (
            "UIViewContentHuggingPriority",
            "setContentHuggingPriority:forAxis:",
        ),
        (
            "UIViewContentCompressionResistancePriority",
            "setContentCompressionResistancePriority:forAxis:",
        ),
    ] {
        let p = decode_key(m, coder, key)?;
        let Some(text) = string_value(p) else {
            continue;
        };
        let nums: Vec<f64> = text
            .trim_matches(|c| c == '{' || c == '}')
            .split(',')
            .filter_map(|n| n.trim().parse().ok())
            .collect();
        for (axis, v) in nums.into_iter().take(2).enumerate() {
            objc::send_f(m, obj, sel, &[axis as u64], &[props::as_float_reg(v)])?;
        }
    }
    let constraints = decode_key(m, coder, "UIViewAutolayoutConstraints")?;
    if constraints != 0 {
        objc::send(m, obj, "addConstraints:", &[constraints])?;
    }
    ret(m, obj)
}

/// `UICollectionViewFlowLayout initWithCoder:`: its sizes, insets,
/// spacings and scroll direction (UIKit's defaults where the nib leaves
/// them out: 50 x 50 items, 10pt spacing).
fn flow_layout_init_with_coder(m: &mut dyn Machine) -> Result<()> {
    let (obj, coder) = (m.x(0), m.x(2));
    let obj = objc::send(m, obj, "init", &[])?;
    for (key, sel) in [
        ("UIItemSize", "setItemSize:"),
        ("UIHeaderReferenceSize", "setHeaderReferenceSize:"),
        ("UIFooterReferenceSize", "setFooterReferenceSize:"),
        ("UIEstimatedItemSize", "setEstimatedItemSize:"),
    ] {
        let g = geometry(value(coder, key).as_ref());
        if g.len() >= 2 {
            objc::send_f(m, obj, sel, &[], &[g[0], g[1]])?;
        }
    }
    let inset = geometry(value(coder, "UISectionInset").as_ref());
    if inset.len() >= 4 {
        objc::send_f(m, obj, "setSectionInset:", &[], &inset[..4])?;
    }
    for (key, sel) in [
        ("UILineSpacing", "setMinimumLineSpacing:"),
        ("UIInteritemSpacing", "setMinimumInteritemSpacing:"),
    ] {
        if let Some(v) = value(coder, key) {
            objc::send_f(m, obj, sel, &[], &[double_value(Some(v))])?;
        }
    }
    if let Some(v) = value(coder, "UIScrollDirection") {
        objc::send(m, obj, "setScrollDirection:", &[int_value(Some(v)) as u64])?;
    }
    ret(m, obj)
}

/// `UICollectionView initWithCoder:`: a view, with its layout.
fn collection_view_init_with_coder(m: &mut dyn Machine) -> Result<()> {
    let coder = m.x(2);
    view_init_with_coder(m)?;
    let obj = m.x(0);
    if obj == 0 {
        return Ok(());
    }
    let layout = decode_key(m, coder, "UICollectionLayout")?;
    if layout != 0 {
        objc::send(m, obj, "setCollectionViewLayout:", &[layout])?;
    }
    ret(m, obj)
}

/// `NSLayoutConstraint initWithCoder:`: the relation between two items'
/// attributes, as Interface Builder archives it.
fn constraint_init_with_coder(m: &mut dyn Machine) -> Result<()> {
    let (obj, coder) = (m.x(0), m.x(2));
    let first = decode_key(m, coder, "NSFirstItem")?;
    let second = decode_key(m, coder, "NSSecondItem")?;
    let int = |k: &str| int_value(value(coder, k));
    let attr = |v2: &str, v1: &str| {
        let a = value(coder, v2).or_else(|| value(coder, v1));
        int_value(a) as u64
    };
    props::set_raw(obj, "firstItem", first);
    props::set_raw(obj, "secondItem", second);
    props::set_raw(
        obj,
        "firstAttribute",
        attr("NSFirstAttributeV2", "NSFirstAttribute"),
    );
    props::set_raw(
        obj,
        "secondAttribute",
        attr("NSSecondAttributeV2", "NSSecondAttribute"),
    );
    props::set_raw(obj, "relation", int("NSRelation") as u64);
    let multiplier = value(coder, "NSMultiplier").map_or(1.0, |v| double_value(Some(v)));
    props::set_raw(obj, "multiplier", multiplier.to_bits());
    let constant = value(coder, "NSConstantV2")
        .or_else(|| value(coder, "NSConstant"))
        .map_or(0.0, |v| double_value(Some(v)));
    props::set_raw(obj, "constant", constant.to_bits());
    let priority = value(coder, "NSPriority").map_or(1000.0, |v| double_value(Some(v)));
    props::set_raw(obj, "priority", priority.to_bits());
    let ident = decode_key(m, coder, "NSLayoutIdentifier")?;
    if ident != 0 {
        props::set_object(m, obj, "identifier", ident)?;
    }
    ret(m, obj)
}

/// `UILayoutGuide initWithCoder:`: a view's own guides (its safe area, a
/// scroll view's content and frame guides) stand for the view's real ones;
/// others are guides the nib adds to their view.
fn guide_init_with_coder(m: &mut dyn Machine) -> Result<()> {
    let (obj, coder) = (m.x(0), m.x(2));
    let owner = decode_key(m, coder, "UILayoutGuideOwningView")?;
    let ident = string_value(decode_key(m, coder, "UILayoutGuideIdentifier")?).unwrap_or_default();
    let own = match ident.as_str() {
        "UIViewSafeAreaLayoutGuide" => Some("safeAreaLayoutGuide"),
        "UIScrollView-contentLayoutGuide" => Some("contentLayoutGuide"),
        "UIScrollView-frameLayoutGuide" => Some("frameLayoutGuide"),
        _ => None,
    };
    if let (Some(getter), true) = (own, owner != 0) {
        let g = objc::send(m, owner, getter, &[])?;
        if g != 0 {
            objc::retain(g);
            objc::release(m, obj)?;
            return ret(m, g);
        }
    }
    if !ident.is_empty() {
        props::set_object(m, obj, "identifier", string(&ident))?;
    }
    if owner != 0 {
        objc::send(m, owner, "addLayoutGuide:", &[obj])?;
    }
    ret(m, obj)
}

/// `UILabel initWithCoder:`: a view, with its text, font, colour,
/// alignment, line count and wrapping (VLC's category tabs are centred
/// semibold labels from a nib).
fn label_init_with_coder(m: &mut dyn Machine) -> Result<()> {
    let coder = m.x(2);
    view_init_with_coder(m)?;
    let obj = m.x(0);
    if obj == 0 {
        return Ok(());
    }
    for (key, sel) in [
        ("UIText", "setText:"),
        ("UIFont", "setFont:"),
        ("UITextColor", "setTextColor:"),
    ] {
        let v = decode_key(m, coder, key)?;
        if v != 0 {
            objc::send(m, obj, sel, &[v])?;
        }
    }
    for (key, sel, default) in [
        ("UITextAlignment", "setTextAlignment:", None),
        ("UINumberOfLines", "setNumberOfLines:", Some(1)),
        ("UILineBreakMode", "setLineBreakMode:", None),
        (
            "UIAdjustsFontSizeToFit",
            "setAdjustsFontSizeToFitWidth:",
            None,
        ),
    ] {
        let v = value(coder, key).map(|v| int_value(Some(v))).or(default);
        if let Some(v) = v {
            objc::send(m, obj, sel, &[v as u64])?;
        }
    }
    if let Some(v) = value(coder, "UIMinimumScaleFactor") {
        objc::send_f(
            m,
            obj,
            "setMinimumScaleFactor:",
            &[],
            &[double_value(Some(v))],
        )?;
    }
    ret(m, obj)
}

/// The system font weight a font name's suffix stands for (".SFUI-Semibold").
fn system_weight(name: &str) -> f64 {
    let suffix = name.rsplit('-').next().unwrap_or("");
    match suffix {
        "Ultralight" => -0.8,
        "Thin" => -0.6,
        "Light" => -0.4,
        "Medium" => 0.23,
        "Semibold" => 0.3,
        "Bold" => 0.4,
        "Heavy" => 0.56,
        "Black" => 0.62,
        _ => 0.0,
    }
}

/// `UIFont initWithCoder:`: the system font at its weight and size, or
/// the named font.
fn font_init_with_coder(m: &mut dyn Machine) -> Result<()> {
    let (obj, coder) = (m.x(0), m.x(2));
    let size = double_value(value(coder, "UIFontPointSize"));
    let name_obj = decode_key(m, coder, "UIFontName")?;
    let name = string_value(name_obj).unwrap_or_default();
    let cls = objc::isa(obj);
    let font = if int_value(value(coder, "UISystemFont")) != 0 || name.starts_with(".SF") {
        let weight = system_weight(&name);
        objc::send_f(m, cls, "systemFontOfSize:weight:", &[], &[size, weight])?
    } else {
        objc::send_f(m, cls, "fontWithName:size:", &[name_obj], &[size])?
    };
    let font = if font == 0 {
        objc::send_f(m, cls, "systemFontOfSize:", &[], &[size])?
    } else {
        font
    };
    ret(m, objc::retain(font))
}

/// `UIImageView initWithCoder:`: a view, with its image and highlighted
/// image (VLC's onboarding pictures are image views in a nib).
fn image_view_init_with_coder(m: &mut dyn Machine) -> Result<()> {
    let coder = m.x(2);
    view_init_with_coder(m)?;
    let obj = m.x(0);
    if obj == 0 {
        return Ok(());
    }
    for (key, sel) in [
        ("UIImage", "setImage:"),
        ("UIHighlightedImage", "setHighlightedImage:"),
    ] {
        let v = decode_key(m, coder, key)?;
        if v != 0 {
            objc::send(m, obj, sel, &[v])?;
        }
    }
    ret(m, obj)
}

/// `UIImageNibPlaceholder initWithCoder:`: a nib's reference to an image
/// by name, which loads as `+[UIImage imageNamed:]` does.
fn image_placeholder_init_with_coder(m: &mut dyn Machine) -> Result<()> {
    let coder = m.x(2);
    let name = decode_key(m, coder, "UIResourceName")?;
    let cls = objc::class_named("UIImage").unwrap_or(0);
    let image = if name == 0 {
        0
    } else {
        objc::send(m, cls, "imageNamed:", &[name])?
    };
    ret(m, objc::retain(image))
}

fn color_init_with_coder(m: &mut dyn Machine) -> Result<()> {
    let (obj, coder) = (m.x(0), m.x(2));
    let f = |k: &str| value(coder, k).map(|v| double_value(Some(v)));
    let system = decode_key(m, coder, "UISystemColorName")?;
    if let Some(name) = string_value(system).filter(|n| !n.is_empty()) {
        let sel = format!("{name}Color");
        let cls = objc::isa(obj);
        if objc::responds_to(cls, objc::sel(&sel)) {
            let c = objc::send(m, cls, &sel, &[])?;
            return ret(m, objc::retain(c));
        }
    }
    let alpha = f("UIAlpha").unwrap_or(1.0);
    let c = if let Some(w) = f("UIWhite") {
        Color::rgba(w, w, w, alpha)
    } else {
        Color::rgba(
            f("UIRed").unwrap_or(0.0),
            f("UIGreen").unwrap_or(0.0),
            f("UIBlue").unwrap_or(0.0),
            alpha,
        )
    };
    super::style::set_color(obj, c);
    ret(m, obj)
}

fn controller_init_with_coder(m: &mut dyn Machine) -> Result<()> {
    let (obj, coder) = (m.x(0), m.x(2));
    let vc_cls = objc::class_named("UIViewController").expect("UIViewController");
    let obj = objc::send_super(m, obj, vc_cls, "initWithNibName:bundle:", &[0, 0], &[])?;
    if obj == 0 {
        return ret(m, 0);
    }
    let nib = decode_key(m, coder, "UINibName")?;
    props::set_object(m, obj, "nibName", nib)?;
    let externals = decode_key(m, coder, "UIExternalObjectsTableForViewLoading")?;
    props::set_object(m, obj, "_externalObjects", externals)?;
    let title = decode_key(m, coder, "UITitle")?;
    if title != 0 {
        objc::send(m, obj, "setTitle:", &[title])?;
    }
    ret(m, obj)
}

pub(crate) fn setup() {
    let nsobject = objc::class_named("NSObject").expect("NSObject");
    setup_nib(nsobject);
    setup_storyboard(nsobject);
    use objc::add_method as im;
    // UIKit's NSObject (UINibLoadingAdditions) category.
    im(nsobject, "awakeFromNib", |_| Ok(()));
    im(nsobject, "prepareForInterfaceBuilder", |_| Ok(()));
    im(
        super::view::view_class(),
        "initWithCoder:",
        view_init_with_coder,
    );
    // Nibs archive a view's layout guides (its safe area) and its Auto
    // Layout constraints.
    for (name, f) in [
        ("UILayoutGuide", guide_init_with_coder as HostFn),
        ("NSLayoutConstraint", constraint_init_with_coder),
    ] {
        let cls = objc::class_named(name)
            .unwrap_or_else(|| objc::define_class(name, Some(nsobject), true));
        im(cls, "initWithCoder:", f);
    }
    if let Some(scroll_guide) = objc::class_named("UILayoutGuide") {
        let cls = objc::class_named("_UIScrollViewLayoutGuide").unwrap_or_else(|| {
            objc::define_class("_UIScrollViewLayoutGuide", Some(scroll_guide), true)
        });
        let _ = cls;
    }
    if let Some(color) = objc::class_named("UIColor") {
        im(color, "initWithCoder:", color_init_with_coder);
    }
    if let Some(label) = objc::class_named("UILabel") {
        im(label, "initWithCoder:", label_init_with_coder);
    }
    if let Some(font) = objc::class_named("UIFont") {
        im(font, "initWithCoder:", font_init_with_coder);
    }
    if let Some(image_view) = objc::class_named("UIImageView") {
        im(image_view, "initWithCoder:", image_view_init_with_coder);
    }
    let placeholder = objc::class_named("UIImageNibPlaceholder")
        .unwrap_or_else(|| objc::define_class("UIImageNibPlaceholder", Some(nsobject), true));
    im(
        placeholder,
        "initWithCoder:",
        image_placeholder_init_with_coder,
    );
    if let Some(flow) = objc::class_named("UICollectionViewFlowLayout") {
        im(flow, "initWithCoder:", flow_layout_init_with_coder);
    }
    if let Some(cv) = objc::class_named("UICollectionView") {
        im(cv, "initWithCoder:", collection_view_init_with_coder);
    }
    if let Some(vc) = objc::class_named("UIViewController") {
        props::objects(
            vc,
            &["nibName", "nibBundle", "storyboard", "_externalObjects"],
        );
        im(vc, "initWithCoder:", controller_init_with_coder);
    }
}
