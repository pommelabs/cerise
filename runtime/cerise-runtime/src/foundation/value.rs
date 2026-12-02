//! NSValue, NSNumber, NSNull, and the objects the compiler emits for
//! `@42`, `@YES`, `@[...]` and `@{...}`.
//!
//! Numbers keep their value inline, in the layout clang gives constant
//! integer literals, so numbers made at run time and literals from an app
//! image are read the same way:
//!
//! ```text
//! __NSCFNumber, NSConstantIntegerNumber { isa, const char *encoding, u64 value }
//! NSConstantDoubleNumber                { isa, double value }
//! NSConstantFloatNumber                 { isa, float value }
//! __NSCFBoolean                         { isa, u64 value }
//! NSConstantArray                       { isa, u64 count, id *objects }
//! NSConstantDictionary                  { isa, u64 options, u64 count, id *keys, id *objects }
//! ```
//!
//! A signed value is stored sign-extended, an unsigned one zero-extended,
//! and a floating-point one as the bits of a double.

use std::cmp::Ordering;

use cerise_abi::{HostFn, Machine, Result};

use super::{ret, ret_bool, string};
use crate::mem;
use crate::objc::{self, Class, Id, Payload};

const ENCODINGS: &[u8] = b"cCsSiIlLqQfdB";

#[derive(Clone, Copy, Default)]
struct Classes {
    concrete_value: Class,
    cf_number: Class,
    boolean: Class,
    constant_integer: Class,
    constant_float: Class,
    constant_double: Class,
    constant_array: Class,
    constant_dictionary: Class,
    /// The encodings, as NUL-terminated one-character strings.
    encodings: u64,
    yes: Id,
    no: Id,
    null_object: Id,
    /// What `+[NSNumber alloc]` returns until an `init...` makes the number.
    placeholder: Id,
}

crate::process_local! {
    static CLASSES: crate::process::Cell<Classes> = const { crate::process::Cell::new(Classes {
        concrete_value: 0, cf_number: 0, boolean: 0,
        constant_integer: 0, constant_float: 0, constant_double: 0,
        constant_array: 0, constant_dictionary: 0, encodings: 0,
        yes: 0, no: 0, null_object: 0, placeholder: 0,
    }) };
}

fn classes() -> Classes {
    CLASSES.with(|c| c.get())
}

/// A number's value with the type it was made with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Number {
    /// The `@encode` character: one of `cCsSiIlLqQfdB`.
    pub encoding: u8,
    bits: u64,
}

impl Number {
    pub fn int(v: i64) -> Self {
        Number {
            encoding: b'q',
            bits: v as u64,
        }
    }
    pub fn double(v: f64) -> Self {
        Number {
            encoding: b'd',
            bits: v.to_bits(),
        }
    }
    pub fn is_float(self) -> bool {
        matches!(self.encoding, b'f' | b'd')
    }
    fn is_unsigned(self) -> bool {
        matches!(self.encoding, b'C' | b'S' | b'I' | b'L' | b'Q')
    }
    pub fn as_f64(self) -> f64 {
        if self.is_float() {
            f64::from_bits(self.bits)
        } else if self.is_unsigned() {
            self.bits as f64
        } else {
            self.bits as i64 as f64
        }
    }
    pub fn as_i64(self) -> i64 {
        if self.is_float() {
            f64::from_bits(self.bits) as i64
        } else {
            self.bits as i64
        }
    }
    pub fn as_u64(self) -> u64 {
        if self.is_float() {
            let f = f64::from_bits(self.bits);
            if f < 0.0 {
                f as i64 as u64
            } else {
                f as u64
            }
        } else {
            self.bits
        }
    }
    pub fn as_bool(self) -> bool {
        if self.is_float() {
            f64::from_bits(self.bits) != 0.0
        } else {
            self.bits != 0
        }
    }

    fn compare(self, other: Number) -> Ordering {
        if self.is_float() || other.is_float() {
            self.as_f64()
                .partial_cmp(&other.as_f64())
                .unwrap_or(Ordering::Equal)
        } else {
            self.as_i128().cmp(&other.as_i128())
        }
    }

    fn as_i128(self) -> i128 {
        if self.is_unsigned() {
            self.bits as i128
        } else {
            self.bits as i64 as i128
        }
    }

    pub fn description(self) -> String {
        if !self.is_float() {
            return if self.is_unsigned() {
                self.bits.to_string()
            } else {
                self.as_i64().to_string()
            };
        }
        let v = if self.encoding == b'f' {
            // A float prints with float precision.
            (f64::from_bits(self.bits) as f32)
                .to_string()
                .parse()
                .unwrap_or(0.0)
        } else {
            f64::from_bits(self.bits)
        };
        format_double(v)
    }

    fn hash(self) -> u64 {
        let f = self.as_f64();
        if !self.is_float() || f.fract() == 0.0 {
            self.as_i64() as u64
        } else {
            f.to_bits()
        }
    }
}

/// `%.17g`-style output trimmed to the shortest text that reads back the
/// same, as NSNumber prints doubles.
fn format_double(v: f64) -> String {
    if v.is_nan() {
        return "nan".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let a = v.abs();
    if a != 0.0 && !(1e-4..1e17).contains(&a) {
        let s = format!("{v:e}");
        let (mantissa, exp) = s.split_once('e').unwrap_or((&s, "0"));
        let exp: i32 = exp.parse().unwrap_or(0);
        let sign = if exp < 0 { '-' } else { '+' };
        return format!("{mantissa}e{sign}{:02}", exp.abs());
    }
    format!("{v}")
}

/// The value of an NSNumber (a run-time one, a literal or a boolean).
pub fn number_value(obj: Id) -> Option<Number> {
    if obj == 0 {
        return None;
    }
    let c = classes();
    let isa = objc::isa(obj);
    // SAFETY: each class has the layout described at the top of the module.
    unsafe {
        if isa == c.cf_number || isa == c.constant_integer {
            let enc: u64 = mem::read(obj + 8);
            Some(Number {
                encoding: if enc == 0 { b'q' } else { mem::read::<u8>(enc) },
                bits: mem::read(obj + 16),
            })
        } else if isa == c.constant_double {
            Some(Number {
                encoding: b'd',
                bits: mem::read(obj + 8),
            })
        } else if isa == c.constant_float {
            Some(Number {
                encoding: b'f',
                bits: (mem::read::<f32>(obj + 8) as f64).to_bits(),
            })
        } else if isa == c.boolean {
            Some(Number {
                encoding: b'c',
                bits: mem::read::<u64>(obj + 8) & 1,
            })
        } else {
            None
        }
    }
}

fn encoding_ptr(enc: u8) -> u64 {
    let i = ENCODINGS.iter().position(|&e| e == enc).unwrap_or(8);
    classes().encodings + 2 * i as u64
}

/// A new NSNumber with a retain count of one.
pub fn new_number(n: Number) -> Id {
    let obj = objc::create_instance(classes().cf_number);
    // SAFETY: a fresh 24-byte __NSCFNumber.
    unsafe {
        mem::write(obj + 8, encoding_ptr(n.encoding));
        mem::write(obj + 16, n.bits);
    }
    obj
}

/// An autoreleased NSNumber.
pub fn number(n: Number) -> Id {
    objc::autorelease(new_number(n))
}

/// `kCFBooleanTrue` or `kCFBooleanFalse`.
pub fn boolean(v: bool) -> Id {
    let c = classes();
    if v {
        c.yes
    } else {
        c.no
    }
}

/// `[NSNull null]`.
pub fn null() -> Id {
    classes().null_object
}

pub(crate) fn is_constant_array(obj: Id) -> bool {
    obj != 0 && objc::isa(obj) == classes().constant_array
}

pub(crate) fn is_constant_dictionary(obj: Id) -> bool {
    obj != 0 && objc::isa(obj) == classes().constant_dictionary
}

/// The items of an `NSConstantArray`.
pub(crate) fn constant_array_items(obj: Id) -> Vec<Id> {
    // SAFETY: { isa, count, objects }.
    unsafe {
        let (count, objects) = (mem::read::<u64>(obj + 8), mem::read::<u64>(obj + 16));
        (0..count).map(|i| mem::read(objects + 8 * i)).collect()
    }
}

/// The entries of an `NSConstantDictionary`.
pub(crate) fn constant_dictionary_entries(obj: Id) -> Vec<(Id, Id)> {
    // SAFETY: { isa, options, count, keys, objects }.
    unsafe {
        let count = mem::read::<u64>(obj + 16);
        let (keys, objects) = (mem::read::<u64>(obj + 24), mem::read::<u64>(obj + 32));
        (0..count)
            .map(|i| (mem::read(keys + 8 * i), mem::read(objects + 8 * i)))
            .collect()
    }
}

// ---- NSNumber -------------------------------------------------------------

fn this(m: &dyn Machine) -> Number {
    number_value(m.x(0)).unwrap_or(Number::int(0))
}

/// Reads the argument of `numberWith<type>:` / `initWith<type>:`.
fn argument(m: &dyn Machine, enc: u8) -> Number {
    let x = m.x(2);
    let bits = match enc {
        b'c' => x as i8 as i64 as u64,
        b'C' => x as u8 as u64,
        b's' => x as i16 as i64 as u64,
        b'S' => x as u16 as u64,
        b'i' => x as i32 as i64 as u64,
        b'I' => x as u32 as u64,
        b'B' => (x as u8 != 0) as u64,
        b'f' => (f32::from_bits(m.d(0).to_bits() as u32) as f64).to_bits(),
        b'd' => m.d(0).to_bits(),
        _ => x,
    };
    Number {
        encoding: enc,
        bits,
    }
}

fn make(n: Number) -> Id {
    if n.encoding == b'B' {
        objc::retain(boolean(n.bits != 0))
    } else {
        new_number(n)
    }
}

/// The type names of the `numberWith...:`, `initWith...:` and `...Value`
/// families, with their encodings.
const TYPES: [(&str, u8); 15] = [
    ("Char", b'c'),
    ("UnsignedChar", b'C'),
    ("Short", b's'),
    ("UnsignedShort", b'S'),
    ("Int", b'i'),
    ("UnsignedInt", b'I'),
    ("Long", b'q'),
    ("UnsignedLong", b'Q'),
    ("LongLong", b'q'),
    ("UnsignedLongLong", b'Q'),
    ("Float", b'f'),
    ("Double", b'd'),
    ("Bool", b'B'),
    ("Integer", b'q'),
    ("UnsignedInteger", b'Q'),
];

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_lowercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Converts `n` to the C type `enc` and returns it as that type would be.
fn ret_as(m: &mut dyn Machine, n: Number, enc: u8) -> Result<()> {
    match enc {
        b'f' => {
            let bits = (n.as_f64() as f32).to_bits() as u64;
            m.set_d(0, f64::from_bits(bits));
        }
        b'd' => m.set_d(0, n.as_f64()),
        b'B' => m.set_x(0, n.as_bool() as u64),
        b'c' => m.set_x(0, n.as_i64() as i8 as u8 as u64),
        b'C' => m.set_x(0, n.as_u64() as u8 as u64),
        b's' => m.set_x(0, n.as_i64() as i16 as u16 as u64),
        b'S' => m.set_x(0, n.as_u64() as u16 as u64),
        b'i' => m.set_x(0, n.as_i64() as i32 as u32 as u64),
        b'I' => m.set_x(0, n.as_u64() as u32 as u64),
        b'Q' => m.set_x(0, n.as_u64()),
        _ => m.set_x(0, n.as_i64() as u64),
    }
    Ok(())
}

fn number_compare(m: &mut dyn Machine) -> Result<()> {
    let other = number_value(m.x(2)).unwrap_or(Number::int(0));
    let v = match this(m).compare(other) {
        Ordering::Less => -1i64,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    };
    ret(m, v as u64)
}

fn number_is_equal(m: &mut dyn Machine) -> Result<()> {
    let v = number_value(m.x(2)).is_some_and(|o| this(m).compare(o) == Ordering::Equal);
    ret_bool(m, v)
}

fn number_description(m: &mut dyn Machine) -> Result<()> {
    let s = this(m).description();
    ret(m, string(&s))
}

/// Whether two numbers are equal as `isEqual:` sees them.
pub fn numbers_equal(a: Id, b: Id) -> Option<bool> {
    let (x, y) = (number_value(a)?, number_value(b)?);
    Some(x.compare(y) == Ordering::Equal)
}

/// The hash of a number, as `-hash` gives it.
pub fn number_hash(obj: Id) -> Option<u64> {
    number_value(obj).map(Number::hash)
}

// ---- NSValue --------------------------------------------------------------

#[derive(Default)]
struct ValueData {
    bytes: Vec<u8>,
    encoding: String,
    encoding_ptr: u64,
}

impl Payload for ValueData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl Drop for ValueData {
    fn drop(&mut self) {
        if self.encoding_ptr != 0 {
            mem::free(self.encoding_ptr);
        }
    }
}

/// A new NSValue holding `bytes` of type `encoding`, retain count one.
pub fn new_value(bytes: &[u8], encoding: &str) -> Id {
    let obj = objc::create_instance(classes().concrete_value);
    let ptr = mem::alloc(encoding.len() + 1);
    // SAFETY: room for the encoding and its NUL.
    unsafe {
        std::ptr::copy_nonoverlapping(encoding.as_ptr(), ptr as *mut u8, encoding.len());
        mem::write(ptr + encoding.len() as u64, 0u8);
    }
    objc::payload(obj, |d: &mut ValueData| {
        d.bytes = bytes.to_vec();
        d.encoding = encoding.to_owned();
        d.encoding_ptr = ptr;
    });
    obj
}

/// The bytes and encoding of an NSValue made by the runtime.
pub fn value_bytes(obj: Id) -> Option<(Vec<u8>, String)> {
    objc::try_payload(obj, |d: &mut ValueData| {
        (d.bytes.clone(), d.encoding.clone())
    })
}

fn size_of_encoding(enc: &str) -> usize {
    crate::foundation::invocation::Signature::parse(&format!("v16@0:8{enc}16"))
        .ok()
        .and_then(|s| s.args.get(2).map(|t| t.size() as usize))
        .unwrap_or(0)
}

fn value_with_bytes(m: &mut dyn Machine) -> Result<()> {
    // +valueWithBytes:objCType: / +value:withObjCType:
    let (ptr, enc) = (m.x(2), m.x(3));
    // SAFETY: the type is a C string.
    let enc = unsafe { mem::cstr(enc) };
    let size = size_of_encoding(&enc);
    let bytes = if ptr == 0 {
        vec![0; size]
    } else {
        // SAFETY: the caller passes a value of the type.
        unsafe { mem::bytes(ptr, size) }
    };
    ret(m, objc::autorelease(new_value(&bytes, &enc)))
}

fn value_init_with_bytes(m: &mut dyn Machine) -> Result<()> {
    let (ptr, enc) = (m.x(2), m.x(3));
    // SAFETY: as above.
    let enc = unsafe { mem::cstr(enc) };
    let size = size_of_encoding(&enc);
    let bytes = if ptr == 0 {
        vec![0; size]
    } else {
        // SAFETY: the caller passes a value of the type.
        unsafe { mem::bytes(ptr, size) }
    };
    ret(m, new_value(&bytes, &enc))
}

fn value_get(m: &mut dyn Machine) -> Result<()> {
    // -getValue: / -getValue:size:
    let (obj, out) = (m.x(0), m.x(2));
    if let Some((bytes, _)) = value_bytes(obj) {
        // SAFETY: the caller passes a buffer for the value.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out as *mut u8, bytes.len()) };
    }
    Ok(())
}

fn value_type(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if let Some(n) = number_value(obj) {
        return ret(m, encoding_ptr(n.encoding));
    }
    let v = objc::try_payload(obj, |d: &mut ValueData| d.encoding_ptr).unwrap_or(0);
    ret(m, v)
}

fn value_is_equal(m: &mut dyn Machine) -> Result<()> {
    let (a, b) = (m.x(0), m.x(2));
    let v = a == b || (value_bytes(a).is_some() && value_bytes(a) == value_bytes(b));
    ret_bool(m, v)
}

fn value_hash(m: &mut dyn Machine) -> Result<()> {
    let bytes = value_bytes(m.x(0)).map(|(b, _)| b).unwrap_or_default();
    let h = bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| {
        (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
    });
    ret(m, h)
}

fn value_description(m: &mut dyn Machine) -> Result<()> {
    let (bytes, enc) = value_bytes(m.x(0)).unwrap_or_default();
    let doubles = |n: usize| -> Vec<String> {
        (0..n)
            .map(|i| {
                let v = f64::from_le_bytes(bytes[8 * i..8 * i + 8].try_into().unwrap());
                format_double(v)
            })
            .collect()
    };
    let s = if enc.starts_with("{CGRect=") && bytes.len() == 32 {
        let d = doubles(4);
        format!("NSRect: {{{{{}, {}}}, {{{}, {}}}}}", d[0], d[1], d[2], d[3])
    } else if enc.starts_with("{CGPoint=") && bytes.len() == 16 {
        let d = doubles(2);
        format!("NSPoint: {{{}, {}}}", d[0], d[1])
    } else if enc.starts_with("{CGSize=") && bytes.len() == 16 {
        let d = doubles(2);
        format!("NSSize: {{{}, {}}}", d[0], d[1])
    } else if enc.starts_with("{_NSRange=") && bytes.len() == 16 {
        let loc = u64::from_le_bytes(bytes[..8].try_into().unwrap());
        let len = u64::from_le_bytes(bytes[8..].try_into().unwrap());
        format!("NSRange: {{{loc}, {len}}}")
    } else {
        let hex: Vec<String> = bytes
            .chunks(4)
            .map(|c| c.iter().map(|b| format!("{b:02x}")).collect())
            .collect();
        format!("<{}>", hex.join(" "))
    };
    ret(m, string(&s))
}

const RECT: &str = "{CGRect={CGPoint=dd}{CGSize=dd}}";
const POINT: &str = "{CGPoint=dd}";
const SIZE: &str = "{CGSize=dd}";
const VECTOR: &str = "{CGVector=dd}";
const INSETS: &str = "{UIEdgeInsets=dddd}";
const OFFSET: &str = "{UIOffset=dd}";
const RANGE: &str = "{_NSRange=QQ}";
const AFFINE: &str = "{CGAffineTransform=dddddd}";
const TRANSFORM3D: &str = "{CATransform3D=dddddddddddddddd}";

fn doubles_to_bytes(v: &[f64]) -> Vec<u8> {
    v.iter().flat_map(|d| d.to_le_bytes()).collect()
}

/// `+valueWith<struct>:` for a struct of `n` doubles passed in `d0`...
fn value_with_hfa(m: &mut dyn Machine, enc: &str, n: usize) -> Result<()> {
    let v: Vec<f64> = (0..n).map(|i| m.d(i)).collect();
    ret(m, objc::autorelease(new_value(&doubles_to_bytes(&v), enc)))
}

/// `+valueWith<struct>:` for a struct passed by reference in `x2`.
fn value_with_indirect(m: &mut dyn Machine, enc: &str, size: usize) -> Result<()> {
    // SAFETY: x2 points at the struct.
    let bytes = unsafe { mem::bytes(m.x(2), size) };
    ret(m, objc::autorelease(new_value(&bytes, enc)))
}

/// `-<struct>Value` for a struct of `n` doubles returned in `d0`...
fn hfa_value(m: &mut dyn Machine, n: usize) -> Result<()> {
    let bytes = value_bytes(m.x(0)).map(|(b, _)| b).unwrap_or_default();
    for i in 0..n {
        let v = bytes
            .get(8 * i..8 * i + 8)
            .map(|b| f64::from_le_bytes(b.try_into().unwrap()))
            .unwrap_or(0.0);
        m.set_d(i, v);
    }
    Ok(())
}

/// `-<struct>Value` for a struct returned through `x8`.
fn indirect_value(m: &mut dyn Machine, size: usize) -> Result<()> {
    let (obj, out) = (m.x(0), m.x(8));
    let mut bytes = value_bytes(obj).map(|(b, _)| b).unwrap_or_default();
    bytes.resize(size, 0);
    // SAFETY: x8 points at room for the result.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out as *mut u8, size) };
    Ok(())
}

fn word(bytes: &[u8], i: usize) -> u64 {
    bytes
        .get(8 * i..8 * i + 8)
        .map(|b| u64::from_le_bytes(b.try_into().unwrap()))
        .unwrap_or(0)
}

// ---- Setup ------------------------------------------------------------------

fn static_object(cls: Class, size: usize, words: &[u64]) -> Id {
    let obj = mem::leak(size);
    // SAFETY: a fresh allocation of `size` bytes.
    unsafe {
        mem::write(obj, cls);
        for (i, &w) in words.iter().enumerate() {
            mem::write(obj + 8 * (i as u64 + 1), w);
        }
    }
    obj
}

fn setup_number(number: Class) {
    use objc::{add_class_method as cm, add_method as im};
    cm(number, "alloc", |m| ret(m, classes().placeholder));
    cm(number, "allocWithZone:", |m| ret(m, classes().placeholder));
    for &(name, enc) in &TYPES {
        // A different host function per type: the encoding is in the name.
        let with: HostFn = number_maker(enc, true);
        let init: HostFn = number_maker(enc, false);
        cm(number, &format!("numberWith{name}:"), with);
        im(number, &format!("initWith{name}:"), init);
        im(
            number,
            &format!("{}Value", lower_first(name)),
            value_getter(enc),
        );
    }
    for (sel, f) in [
        ("compare:", number_compare as HostFn),
        ("isEqualToNumber:", number_is_equal),
        ("isEqual:", number_is_equal),
        ("hash", |m| {
            let h = this(m).hash();
            ret(m, h)
        }),
        ("description", number_description),
        ("descriptionWithLocale:", number_description),
        ("stringValue", number_description),
        ("objCType", value_type),
        ("copyWithZone:", |m| {
            let obj = objc::retain(m.x(0));
            ret(m, obj)
        }),
        ("getValue:", |m| {
            let (n, out) = (this(m), m.x(2));
            // SAFETY: the caller passes room for the number's type.
            unsafe {
                match n.encoding {
                    b'c' | b'C' | b'B' => mem::write(out, n.bits as u8),
                    b's' | b'S' => mem::write(out, n.bits as u16),
                    b'i' | b'I' => mem::write(out, n.bits as u32),
                    b'f' => mem::write(out, n.as_f64() as f32),
                    _ => mem::write(out, n.bits),
                }
            }
            Ok(())
        }),
    ] {
        im(number, sel, f);
    }
}

/// `numberWith<T>:` (`class` true) or `initWith<T>:` for encoding `enc`.
fn number_maker(enc: u8, class: bool) -> HostFn {
    macro_rules! makers {
        ($($e:literal),*) => {
            match (enc, class) {
                $(
                    ($e, true) => |m| {
                        let n = argument(m, $e);
                        ret(m, objc::autorelease(make(n)))
                    },
                    ($e, false) => |m| {
                        let n = argument(m, $e);
                        ret(m, make(n))
                    },
                )*
                _ => unreachable!(),
            }
        };
    }
    makers!(b'c', b'C', b's', b'S', b'i', b'I', b'q', b'Q', b'f', b'd', b'B')
}

/// `<t>Value` for encoding `enc`.
fn value_getter(enc: u8) -> HostFn {
    macro_rules! getters {
        ($($e:literal),*) => {
            match enc {
                $($e => |m| { let n = this(m); ret_as(m, n, $e) },)*
                _ => unreachable!(),
            }
        };
    }
    getters!(b'c', b'C', b's', b'S', b'i', b'I', b'q', b'Q', b'f', b'd', b'B')
}

fn setup_value(value: Class) {
    use objc::{add_class_method as cm, add_method as im};
    cm(value, "valueWithBytes:objCType:", value_with_bytes);
    cm(value, "value:withObjCType:", value_with_bytes);
    cm(value, "valueWithPointer:", |m| {
        let p = m.x(2).to_le_bytes();
        ret(m, objc::autorelease(new_value(&p, "^v")))
    });
    cm(value, "valueWithNonretainedObject:", |m| {
        let p = m.x(2).to_le_bytes();
        ret(m, objc::autorelease(new_value(&p, "@")))
    });
    cm(value, "valueWithRange:", |m| {
        let mut b = m.x(2).to_le_bytes().to_vec();
        b.extend(m.x(3).to_le_bytes());
        ret(m, objc::autorelease(new_value(&b, RANGE)))
    });
    for (sel, f) in [
        (
            "valueWithCGRect:",
            (|m| value_with_hfa(m, RECT, 4)) as HostFn,
        ),
        ("valueWithCGPoint:", |m| value_with_hfa(m, POINT, 2)),
        ("valueWithCGSize:", |m| value_with_hfa(m, SIZE, 2)),
        ("valueWithCGVector:", |m| value_with_hfa(m, VECTOR, 2)),
        ("valueWithUIEdgeInsets:", |m| value_with_hfa(m, INSETS, 4)),
        ("valueWithDirectionalEdgeInsets:", |m| {
            value_with_hfa(m, "{NSDirectionalEdgeInsets=dddd}", 4)
        }),
        ("valueWithUIOffset:", |m| value_with_hfa(m, OFFSET, 2)),
        ("valueWithCGAffineTransform:", |m| {
            value_with_indirect(m, AFFINE, 48)
        }),
        ("valueWithCATransform3D:", |m| {
            value_with_indirect(m, TRANSFORM3D, 128)
        }),
    ] {
        cm(value, sel, f);
    }
    for (sel, f) in [
        ("initWithBytes:objCType:", value_init_with_bytes as HostFn),
        ("getValue:", value_get),
        ("getValue:size:", value_get),
        ("objCType", value_type),
        ("isEqual:", value_is_equal),
        ("isEqualToValue:", value_is_equal),
        ("hash", value_hash),
        ("description", value_description),
        ("copyWithZone:", |m| {
            let obj = objc::retain(m.x(0));
            ret(m, obj)
        }),
        ("pointerValue", |m| {
            let b = value_bytes(m.x(0)).map(|(b, _)| b).unwrap_or_default();
            ret(m, word(&b, 0))
        }),
        ("nonretainedObjectValue", |m| {
            let b = value_bytes(m.x(0)).map(|(b, _)| b).unwrap_or_default();
            ret(m, word(&b, 0))
        }),
        ("rangeValue", |m| {
            let b = value_bytes(m.x(0)).map(|(b, _)| b).unwrap_or_default();
            m.set_x(1, word(&b, 1));
            ret(m, word(&b, 0))
        }),
        ("CGRectValue", |m| hfa_value(m, 4)),
        ("CGPointValue", |m| hfa_value(m, 2)),
        ("CGSizeValue", |m| hfa_value(m, 2)),
        ("CGVectorValue", |m| hfa_value(m, 2)),
        ("UIEdgeInsetsValue", |m| hfa_value(m, 4)),
        ("directionalEdgeInsetsValue", |m| hfa_value(m, 4)),
        ("UIOffsetValue", |m| hfa_value(m, 2)),
        ("CGAffineTransformValue", |m| indirect_value(m, 48)),
        ("CATransform3DValue", |m| indirect_value(m, 128)),
    ] {
        im(value, sel, f);
    }
}

fn setup_null(null: Class) {
    use objc::{add_class_method as cm, add_method as im};
    cm(null, "null", |m| ret(m, null_obj()));
    cm(null, "alloc", |m| ret(m, null_obj()));
    cm(null, "allocWithZone:", |m| ret(m, null_obj()));
    im(null, "description", |m| ret(m, string("<null>")));
    im(null, "debugDescription", |m| ret(m, string("<null>")));
    im(null, "copyWithZone:", super::returns_self);
}

fn null_obj() -> Id {
    classes().null_object
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{define_class, set_layout};
    let value = define_class("NSValue", Some(nsobject), false);
    let concrete_value = define_class("NSConcreteValue", Some(value), true);
    let number = define_class("NSNumber", Some(value), false);
    let cf_number = define_class("__NSCFNumber", Some(number), false);
    set_layout(cf_number, 24, false);
    let boolean = define_class("__NSCFBoolean", Some(number), false);
    set_layout(boolean, 16, true);
    let constant_integer = define_class("NSConstantIntegerNumber", Some(number), false);
    set_layout(constant_integer, 24, true);
    let constant_float = define_class("NSConstantFloatNumber", Some(number), false);
    set_layout(constant_float, 16, true);
    let constant_double = define_class("NSConstantDoubleNumber", Some(number), false);
    set_layout(constant_double, 16, true);
    let array = objc::class_named("NSArray").expect("NSArray is defined");
    let constant_array = define_class("NSConstantArray", Some(array), false);
    set_layout(constant_array, 24, true);
    let dictionary = objc::class_named("NSDictionary").expect("NSDictionary is defined");
    let constant_dictionary = define_class("NSConstantDictionary", Some(dictionary), false);
    set_layout(constant_dictionary, 40, true);
    let null = define_class("NSNull", Some(nsobject), false);

    let encodings = mem::leak(2 * ENCODINGS.len());
    for (i, &e) in ENCODINGS.iter().enumerate() {
        // SAFETY: inside the fresh allocation, which is zeroed.
        unsafe { mem::write(encodings + 2 * i as u64, e) };
    }
    let yes = static_object(boolean, 16, &[1]);
    let no = static_object(boolean, 16, &[0]);
    let null_object = objc::make_immortal(objc::create_instance(null));
    let placeholder = objc::make_immortal(objc::create_instance(number));
    CLASSES.with(|c| {
        c.set(Classes {
            concrete_value,
            cf_number,
            boolean,
            constant_integer,
            constant_float,
            constant_double,
            constant_array,
            constant_dictionary,
            encodings,
            yes,
            no,
            null_object,
            placeholder,
        })
    });
    setup_value(value);
    setup_number(number);
    setup_null(null);
}

fn pointer(v: u64) -> u64 {
    let p = mem::leak(8);
    // SAFETY: a fresh 8-byte allocation.
    unsafe { mem::write(p, v) };
    p
}

pub(crate) fn data() -> Vec<(&'static str, u64)> {
    let c = classes();
    vec![
        ("___kCFBooleanTrue", c.yes),
        ("___kCFBooleanFalse", c.no),
        ("_kCFBooleanTrue", pointer(c.yes)),
        ("_kCFBooleanFalse", pointer(c.no)),
        ("_kCFNull", pointer(c.null_object)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_print_like_nsnumber() {
        assert_eq!(Number::int(-42).description(), "-42");
        assert_eq!(Number::double(0.1).description(), "0.1");
        assert_eq!(Number::double(2.0).description(), "2");
        assert_eq!(Number::double(1e20).description(), "1e+20");
        let f = Number {
            encoding: b'f',
            bits: (0.1f32 as f64).to_bits(),
        };
        assert_eq!(f.description(), "0.1");
    }

    #[test]
    fn numbers_compare_across_types() {
        let u = Number {
            encoding: b'Q',
            bits: u64::MAX,
        };
        assert_eq!(Number::int(-1).compare(u), Ordering::Less);
        assert_eq!(Number::int(3).compare(Number::double(3.0)), Ordering::Equal);
        assert_eq!(
            Number::double(2.5).compare(Number::int(2)),
            Ordering::Greater
        );
    }
}
