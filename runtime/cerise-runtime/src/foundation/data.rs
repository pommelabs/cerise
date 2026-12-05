//! NSData and NSMutableData: a byte buffer owned by the object.

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::{ret, ret_bool, string, string_value};
use crate::mem;
use crate::objc::{self, Class, Id, Payload};

#[derive(Default)]
pub struct Bytes(pub Vec<u8>);

impl Payload for Bytes {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

crate::process_local! {
    static CLASSES: crate::process::Cell<(Class, Class)> = const { crate::process::Cell::new((0, 0)) };
}

fn data_class() -> Class {
    CLASSES.with(|c| c.get()).0
}

fn is_data(obj: Id) -> bool {
    obj != 0 && objc::is_subclass(objc::isa(obj), data_class())
}

/// A copy of the bytes of an NSData (empty for nil or another object).
pub fn bytes_of(obj: Id) -> Vec<u8> {
    if !is_data(obj) {
        return Vec::new();
    }
    objc::payload(obj, |b: &mut Bytes| b.0.clone())
}

/// Whether `obj` is an NSData whose bytes the runtime holds, rather than a
/// subclass with its own storage (such as the Swift overlay's
/// `__NSSwiftData`, which overrides `length` and `bytes`).
fn is_own_data(obj: Id) -> bool {
    let sel = objc::sel("bytes");
    objc::lookup(objc::isa(obj), sel) == objc::lookup(data_class(), sel)
}

/// A copy of the bytes of any NSData, asking subclasses with their own
/// storage for `length` and `bytes` (empty for nil or another object).
pub fn bytes(m: &mut dyn Machine, obj: Id) -> Result<Vec<u8>> {
    if !is_data(obj) {
        return Ok(Vec::new());
    }
    if is_own_data(obj) {
        return Ok(bytes_of(obj));
    }
    let len = objc::send(m, obj, "length", &[])? as usize;
    if len == 0 {
        return Ok(Vec::new());
    }
    let p = objc::send(m, obj, "bytes", &[])?;
    if p == 0 {
        return Ok(Vec::new());
    }
    // SAFETY: an NSData's `bytes` points at its `length` bytes.
    Ok(unsafe { std::slice::from_raw_parts(p as *const u8, len).to_vec() })
}

/// The address of an NSData's bytes, valid until it changes or goes away.
pub fn pointer_of(obj: Id) -> u64 {
    if !is_data(obj) {
        return 0;
    }
    objc::payload(obj, |b: &mut Bytes| {
        if b.0.capacity() == 0 {
            // A real (if empty) buffer, so the pointer isn't NULL.
            b.0.reserve(1);
        }
        b.0.as_ptr() as u64
    })
}

/// A new NSData holding `bytes`, with a retain count of one.
pub fn new_data(bytes: &[u8]) -> Id {
    let obj = objc::create_instance(data_class());
    objc::payload(obj, |b: &mut Bytes| b.0 = bytes.to_vec());
    obj
}

/// An autoreleased NSData holding `bytes`.
pub fn data(bytes: &[u8]) -> Id {
    objc::autorelease(new_data(bytes))
}

fn set(obj: Id, v: Vec<u8>) {
    objc::payload(obj, |b: &mut Bytes| b.0 = v);
}

fn with<R>(obj: Id, f: impl FnOnce(&mut Vec<u8>) -> R) -> R {
    objc::payload(obj, |b: &mut Bytes| f(&mut b.0))
}

fn read_bytes(p: u64, n: usize) -> Vec<u8> {
    if p == 0 || n == 0 {
        return Vec::new();
    }
    // SAFETY: the caller passes `n` readable bytes.
    unsafe { mem::bytes(p, n) }
}

fn range_error(sel: &str, loc: u64, len: u64, total: usize) -> Trap {
    Trap::Crash(format!(
        "-[NSData {sel}]: range {{{loc}, {len}}} exceeds data length {total}"
    ))
}

fn check_range(sel: &str, loc: u64, len: u64, total: usize) -> Result<(usize, usize)> {
    let end = loc.checked_add(len).filter(|&e| e <= total as u64);
    match end {
        Some(e) => Ok((loc as usize, e as usize)),
        None => Err(range_error(sel, loc, len, total)),
    }
}

/// Reads the file at `path`; on failure stores an NSError in `*err`.
fn read_file(m: &mut dyn Machine, path: Option<String>, err: u64) -> Result<Option<Vec<u8>>> {
    let r = path.map(|p| crate::host::files().read(p.as_ref()));
    match r {
        Some(Ok(b)) => Ok(Some(b)),
        other => {
            if err != 0 {
                let code = match other {
                    Some(Err(e)) if e.kind() == std::io::ErrorKind::PermissionDenied => 257,
                    _ => 260,
                };
                let e = super::error::error(m, super::error::COCOA_DOMAIN, code, None)?;
                // SAFETY: an `NSError **`.
                unsafe { mem::write(err, e) };
            }
            Ok(None)
        }
    }
}

pub(crate) fn write_file(
    m: &mut dyn Machine,
    path: Option<String>,
    bytes: &[u8],
    err: u64,
) -> Result<bool> {
    let ok = path.is_some_and(|p| crate::host::files().write(p.as_ref(), bytes).is_ok());
    if !ok && err != 0 {
        let e = super::error::error(m, super::error::COCOA_DOMAIN, 512, None)?;
        // SAFETY: an `NSError **`.
        unsafe { mem::write(err, e) };
    }
    Ok(ok)
}

fn init_or_nil(m: &mut dyn Machine, obj: Id, v: Option<Vec<u8>>) -> Result<()> {
    match v {
        Some(v) => {
            set(obj, v);
            ret(m, obj)
        }
        None => {
            objc::release(m, obj)?;
            ret(m, 0)
        }
    }
}

/// A class method that allocates and runs the matching `init` method.
fn via_init(m: &mut dyn Machine, init: HostFn) -> Result<()> {
    let cls = m.x(0);
    let obj = objc::send(m, cls, "alloc", &[])?;
    m.set_x(0, obj);
    init(m)?;
    let v = m.x(0);
    ret(m, objc::autorelease(v))
}

fn init_bytes(m: &mut dyn Machine) -> Result<()> {
    let (obj, p, n) = (m.x(0), m.x(2), m.x(3) as usize);
    set(obj, read_bytes(p, n));
    ret(m, obj)
}

fn init_bytes_no_copy(m: &mut dyn Machine) -> Result<()> {
    // initWithBytesNoCopy:length: frees with free(); ...freeWhenDone: asks.
    let (obj, p, n, sel) = (m.x(0), m.x(2), m.x(3) as usize, m.x(1));
    let free = !objc::sel_name(sel).ends_with("freeWhenDone:") || m.x(4) != 0;
    set(obj, read_bytes(p, n));
    if free {
        mem::free(p);
    }
    ret(m, obj)
}

fn init_bytes_deallocator(m: &mut dyn Machine) -> Result<()> {
    // initWithBytesNoCopy:length:deallocator: — copy, then let the
    // deallocator block have the buffer back.
    let (obj, p, n, block) = (m.x(0), m.x(2), m.x(3), m.x(4));
    set(obj, read_bytes(p, n as usize));
    if block != 0 {
        crate::blocks::invoke(m, block, &[p, n])?;
    }
    ret(m, obj)
}

fn init_data(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    set(obj, bytes(m, other)?);
    ret(m, obj)
}

fn init_file(m: &mut dyn Machine) -> Result<()> {
    // initWithContentsOfFile: and initWithContentsOfFile:options:error:
    let (obj, path, sel) = (m.x(0), string_value(m.x(2)), m.x(1));
    let err = if objc::sel_name(sel).ends_with("error:") {
        m.x(4)
    } else {
        0
    };
    let v = read_file(m, path, err)?;
    init_or_nil(m, obj, v)
}

fn init_url(m: &mut dyn Machine) -> Result<()> {
    let (obj, url, sel) = (m.x(0), m.x(2), m.x(1));
    let err = if objc::sel_name(sel).ends_with("error:") {
        m.x(4)
    } else {
        0
    };
    let path = super::url::file_path(url);
    let v = read_file(m, path, err)?;
    init_or_nil(m, obj, v)
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(b: &[u8]) -> String {
    let mut out = String::with_capacity(b.len().div_ceil(3) * 4);
    for chunk in b.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |a, (i, &x)| a | (x as u32) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Decodes base64, skipping whitespace (and, if `lenient`, any other
/// unknown characters, as `NSDataBase64DecodingIgnoreUnknownCharacters`).
pub fn base64_decode(s: &str, lenient: bool) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0;
    let mut padding = false;
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => {
                padding = true;
                continue;
            }
            b' ' | b'\n' | b'\r' | b'\t' if lenient => continue,
            _ if lenient => continue,
            _ => return None,
        };
        if padding {
            return None;
        }
        acc = acc << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}

fn description(b: &[u8]) -> String {
    if b.len() > 24 {
        let hex: String = b[..8]
            .iter()
            .chain(&b[b.len() - 8..])
            .map(|x| format!("{x:02x}"))
            .collect();
        return format!(
            "{{length = {}, bytes = 0x{} ... {}}}",
            b.len(),
            &hex[..16],
            &hex[16..]
        );
    }
    let mut s = String::from("<");
    for (i, x) in b.iter().enumerate() {
        if i > 0 && i % 4 == 0 {
            s.push(' ');
        }
        s.push_str(&format!("{x:02x}"));
    }
    s.push('>');
    s
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSData", Some(nsobject), true);
    let mutable = define_class("NSMutableData", Some(cls), true);
    CLASSES.with(|c| c.set((cls, mutable)));

    for (sel, f) in [
        (
            "data",
            (|m: &mut dyn Machine| {
                let cls = m.x(0);
                let obj = objc::send(m, cls, "alloc", &[])?;
                let obj = objc::send(m, obj, "init", &[])?;
                ret(m, objc::autorelease(obj))
            }) as HostFn,
        ),
        ("dataWithBytes:length:", |m| via_init(m, init_bytes)),
        ("dataWithBytesNoCopy:length:", |m| {
            via_init(m, init_bytes_no_copy)
        }),
        ("dataWithBytesNoCopy:length:freeWhenDone:", |m| {
            via_init(m, init_bytes_no_copy)
        }),
        ("dataWithData:", |m| via_init(m, init_data)),
        ("dataWithContentsOfFile:", |m| via_init(m, init_file)),
        ("dataWithContentsOfFile:options:error:", |m| {
            via_init(m, init_file)
        }),
        ("dataWithContentsOfURL:", |m| via_init(m, init_url)),
        ("dataWithContentsOfURL:options:error:", |m| {
            via_init(m, init_url)
        }),
    ] {
        cm(cls, sel, f);
    }

    for (sel, f) in [
        (
            "init",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                set(obj, Vec::new());
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithBytes:length:", init_bytes),
        ("initWithBytesNoCopy:length:", init_bytes_no_copy),
        (
            "initWithBytesNoCopy:length:freeWhenDone:",
            init_bytes_no_copy,
        ),
        (
            "initWithBytesNoCopy:length:deallocator:",
            init_bytes_deallocator,
        ),
        ("initWithData:", init_data),
        ("initWithContentsOfFile:", init_file),
        ("initWithContentsOfFile:options:error:", init_file),
        ("initWithContentsOfURL:", init_url),
        ("initWithContentsOfURL:options:error:", init_url),
        ("initWithBase64EncodedString:options:", |m| {
            let (obj, s, opts) = (m.x(0), string_value(m.x(2)).unwrap_or_default(), m.x(3));
            init_or_nil(m, obj, base64_decode(&s, opts & 1 != 0))
        }),
        ("initWithBase64EncodedData:options:", |m| {
            let (obj, d, opts) = (m.x(0), m.x(2), m.x(3));
            let s = String::from_utf8_lossy(&bytes(m, d)?).into_owned();
            init_or_nil(m, obj, base64_decode(&s, opts & 1 != 0))
        }),
        ("bytes", |m| {
            let v = pointer_of(m.x(0));
            ret(m, v)
        }),
        ("length", |m| {
            let n = with(m.x(0), |b| b.len());
            ret(m, n as u64)
        }),
        ("isEqual:", |m| {
            let (a, b) = (m.x(0), m.x(2));
            let v = a == b || (is_data(b) && bytes(m, a)? == bytes(m, b)?);
            ret_bool(m, v)
        }),
        ("isEqualToData:", |m| {
            let (a, b) = (m.x(0), m.x(2));
            let v = a == b || bytes(m, a)? == bytes(m, b)?;
            ret_bool(m, v)
        }),
        ("hash", |m| {
            let b = {
                let o = m.x(0);
                bytes(m, o)?
            };
            let h = b.iter().take(80).fold(0xcbf2_9ce4_8422_2325u64, |h, &x| {
                (h ^ x as u64).wrapping_mul(0x100_0000_01b3)
            });
            ret(m, h ^ b.len() as u64)
        }),
        ("description", |m| {
            let s = description(&{
                let o = m.x(0);
                bytes(m, o)?
            });
            ret(m, string(&s))
        }),
        ("debugDescription", |m| {
            let s = description(&{
                let o = m.x(0);
                bytes(m, o)?
            });
            ret(m, string(&s))
        }),
        ("copyWithZone:", |m| {
            let obj = m.x(0);
            if objc::isa(obj) == data_class() {
                return ret(m, objc::retain(obj));
            }
            let b = bytes(m, obj)?;
            ret(m, new_data(&b))
        }),
        ("mutableCopyWithZone:", |m| {
            let obj = objc::create_instance(CLASSES.with(|c| c.get()).1);
            set(obj, {
                let o = m.x(0);
                bytes(m, o)?
            });
            ret(m, obj)
        }),
        ("subdataWithRange:", |m| {
            let (obj, loc, len) = (m.x(0), m.x(2), m.x(3));
            let b = bytes(m, obj)?;
            let (s, e) = check_range("subdataWithRange:", loc, len, b.len())?;
            ret(m, data(&b[s..e]))
        }),
        ("getBytes:length:", |m| {
            let (obj, p, n) = (m.x(0), m.x(2), m.x(3) as usize);
            let b = bytes(m, obj)?;
            let n = n.min(b.len());
            // SAFETY: the caller passes `n` writable bytes.
            unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), p as *mut u8, n) };
            Ok(())
        }),
        ("getBytes:range:", |m| {
            let (obj, p, loc, len) = (m.x(0), m.x(2), m.x(3), m.x(4));
            let b = bytes(m, obj)?;
            let (s, e) = check_range("getBytes:range:", loc, len, b.len())?;
            // SAFETY: the caller passes `len` writable bytes.
            unsafe { std::ptr::copy_nonoverlapping(b[s..].as_ptr(), p as *mut u8, e - s) };
            Ok(())
        }),
        ("getBytes:", |m| {
            let (obj, p) = (m.x(0), m.x(2));
            let b = bytes(m, obj)?;
            // SAFETY: the caller passes room for the whole buffer.
            unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), p as *mut u8, b.len()) };
            Ok(())
        }),
        ("writeToFile:atomically:", |m| {
            let (obj, path) = (m.x(0), string_value(m.x(2)));
            let b = bytes(m, obj)?;
            let ok = write_file(m, path, &b, 0)?;
            ret_bool(m, ok)
        }),
        ("writeToFile:options:error:", |m| {
            let (obj, path, err) = (m.x(0), string_value(m.x(2)), m.x(4));
            let b = bytes(m, obj)?;
            let ok = write_file(m, path, &b, err)?;
            ret_bool(m, ok)
        }),
        ("writeToURL:atomically:", |m| {
            let (obj, path) = (m.x(0), super::url::file_path(m.x(2)));
            let b = bytes(m, obj)?;
            let ok = write_file(m, path, &b, 0)?;
            ret_bool(m, ok)
        }),
        ("writeToURL:options:error:", |m| {
            let (obj, path, err) = (m.x(0), super::url::file_path(m.x(2)), m.x(4));
            let b = bytes(m, obj)?;
            let ok = write_file(m, path, &b, err)?;
            ret_bool(m, ok)
        }),
        ("base64EncodedStringWithOptions:", |m| {
            let s = base64_encode(&{
                let o = m.x(0);
                bytes(m, o)?
            });
            ret(m, string(&s))
        }),
        ("base64EncodedDataWithOptions:", |m| {
            let s = base64_encode(&{
                let o = m.x(0);
                bytes(m, o)?
            });
            ret(m, data(s.as_bytes()))
        }),
        ("rangeOfData:options:range:", |m| {
            let (obj, needle, opts, loc, len) = (m.x(0), m.x(2), m.x(3), m.x(4), m.x(5));
            let (hay, needle) = (bytes(m, obj)?, bytes(m, needle)?);
            let (s, e) = check_range("rangeOfData:options:range:", loc, len, hay.len())?;
            let window = &hay[s..e];
            let found = if needle.is_empty() || needle.len() > window.len() {
                None
            } else {
                let mut starts = 0..=window.len() - needle.len();
                let backwards = opts & 1 != 0;
                let anchored = opts & 2 != 0;
                let hit = |i: &usize| window[*i..*i + needle.len()] == needle[..];
                match (backwards, anchored) {
                    (false, false) => starts.find(hit),
                    (true, false) => starts.rev().find(hit),
                    (false, true) => Some(0).filter(hit),
                    (true, true) => Some(window.len() - needle.len()).filter(hit),
                }
            };
            m.set_x(
                0,
                found.map_or(super::nsstring::NOT_FOUND, |i| (s + i) as u64),
            );
            m.set_x(
                1,
                if found.is_some() {
                    needle.len() as u64
                } else {
                    0
                },
            );
            Ok(())
        }),
        ("enumerateByteRangesUsingBlock:", |m| {
            let (obj, block) = (m.x(0), m.x(2));
            let (p, n) = (pointer_of(obj), with(obj, |b| b.len()));
            let stop = mem::alloc(8);
            let r = crate::blocks::invoke(m, block, &[p, 0, n as u64, stop]);
            mem::free(stop);
            r
        }),
    ] {
        im(cls, sel, f);
    }

    for (sel, f) in [
        (
            "dataWithCapacity:",
            (|m: &mut dyn Machine| {
                let cls = m.x(0);
                let obj = objc::send(m, cls, "alloc", &[])?;
                set(obj, Vec::new());
                ret(m, objc::autorelease(obj))
            }) as HostFn,
        ),
        ("dataWithLength:", |m| {
            let (cls, n) = (m.x(0), m.x(2) as usize);
            let obj = objc::send(m, cls, "alloc", &[])?;
            set(obj, vec![0; n]);
            ret(m, objc::autorelease(obj))
        }),
    ] {
        cm(mutable, sel, f);
    }
    for (sel, f) in [
        (
            "initWithCapacity:",
            (|m: &mut dyn Machine| {
                let (obj, n) = (m.x(0), m.x(2) as usize);
                set(obj, Vec::with_capacity(n));
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithLength:", |m| {
            let (obj, n) = (m.x(0), m.x(2) as usize);
            set(obj, vec![0; n]);
            ret(m, obj)
        }),
        ("mutableBytes", |m| {
            let v = pointer_of(m.x(0));
            ret(m, v)
        }),
        ("setLength:", |m| {
            let (obj, n) = (m.x(0), m.x(2) as usize);
            with(obj, |b| b.resize(n, 0));
            Ok(())
        }),
        ("increaseLengthBy:", |m| {
            let (obj, n) = (m.x(0), m.x(2) as usize);
            with(obj, |b| b.resize(b.len() + n, 0));
            Ok(())
        }),
        ("appendBytes:length:", |m| {
            let (obj, p, n) = (m.x(0), m.x(2), m.x(3) as usize);
            let add = read_bytes(p, n);
            with(obj, |b| b.extend_from_slice(&add));
            Ok(())
        }),
        ("appendData:", |m| {
            let (obj, other) = (m.x(0), m.x(2));
            let add = bytes(m, other)?;
            with(obj, |b| b.extend_from_slice(&add));
            Ok(())
        }),
        ("setData:", |m| {
            let (obj, other) = (m.x(0), m.x(2));
            set(obj, bytes(m, other)?);
            Ok(())
        }),
        ("replaceBytesInRange:withBytes:", |m| {
            let (obj, loc, len, p) = (m.x(0), m.x(2), m.x(3), m.x(4));
            let total = with(obj, |b| b.len());
            let (s, e) = check_range("replaceBytesInRange:withBytes:", loc, len, total)?;
            let add = read_bytes(p, e - s);
            with(obj, |b| b[s..e].copy_from_slice(&add));
            Ok(())
        }),
        ("replaceBytesInRange:withBytes:length:", |m| {
            let (obj, loc, len, p, n) = (m.x(0), m.x(2), m.x(3), m.x(4), m.x(5) as usize);
            let total = with(obj, |b| b.len());
            let (s, e) = check_range("replaceBytesInRange:withBytes:length:", loc, len, total)?;
            let add = read_bytes(p, n);
            with(obj, |b| {
                b.splice(s..e, add);
            });
            Ok(())
        }),
        ("resetBytesInRange:", |m| {
            let (obj, loc, len) = (m.x(0), m.x(2), m.x(3));
            let total = with(obj, |b| b.len());
            let (s, e) = check_range("resetBytesInRange:", loc, len, total)?;
            with(obj, |b| b[s..e].fill(0));
            Ok(())
        }),
    ] {
        im(mutable, sel, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trip() {
        for s in ["", "f", "fo", "foo", "foob", "fooba", "foobar"] {
            let e = base64_encode(s.as_bytes());
            assert_eq!(base64_decode(&e, false).unwrap(), s.as_bytes());
        }
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_decode("Zm9v\nYmFy", true).unwrap(), b"foobar");
        assert_eq!(base64_decode("Zm9v!", false), None);
    }

    #[test]
    fn descriptions() {
        assert_eq!(description(&[1, 2, 3, 4, 5]), "<01020304 05>");
    }
}
