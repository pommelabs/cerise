//! The rest of NSString and NSMutableString: searching, comparing,
//! substrings, case, paths, numbers, formats, encodings; and
//! NSCharacterSet.
//!
//! Indices and lengths count UTF-16 units, as on iOS.

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::{classes, data, init_string, ret, ret_bool, string, string_value};
use crate::libsystem::VaList;
use crate::mem;
use crate::objc::{self, Class, Id, Payload};

pub const NOT_FOUND: u64 = i64::MAX as u64;

// NSStringCompareOptions.
const CASE_INSENSITIVE: u64 = 1;
const DIACRITIC_INSENSITIVE: u64 = 128;
const WIDTH_INSENSITIVE: u64 = 256;
const BACKWARDS: u64 = 4;
const ANCHORED: u64 = 8;
/// `NSRegularExpressionSearch`: the target is an ICU pattern.
const REGULAR_EXPRESSION: u64 = 1024;
const NUMERIC: u64 = 64;

// NSStringEncoding.
pub const ASCII: u64 = 1;
pub const UTF8: u64 = 4;
pub const LATIN1: u64 = 5;
pub const UTF16: u64 = 10;
pub const UTF16_BE: u64 = 0x9000_0100;
pub const UTF16_LE: u64 = 0x9400_0100;
pub const UTF32: u64 = 0x8c00_0100;
pub const UTF32_BE: u64 = 0x9800_0100;
pub const UTF32_LE: u64 = 0x9c00_0100;

fn units(obj: Id) -> Vec<u16> {
    string_value(obj)
        .unwrap_or_default()
        .encode_utf16()
        .collect()
}

fn from_units(u: &[u16]) -> String {
    String::from_utf16_lossy(u)
}

fn text(obj: Id) -> String {
    string_value(obj).unwrap_or_default()
}

fn ret_range(m: &mut dyn Machine, loc: u64, len: u64) -> Result<()> {
    m.set_x(0, loc);
    m.set_x(1, len);
    Ok(())
}

fn out_of_bounds(sel: &str, detail: String) -> Trap {
    Trap::Crash(format!("-[NSString {sel}]: {detail} out of bounds"))
}

fn fold(u: u16) -> u16 {
    match char::from_u32(u as u32) {
        Some(c) if !c.is_ascii() => {
            let mut l = c.to_lowercase();
            match (l.next(), l.next()) {
                (Some(x), None) if (x as u32) < 0x10000 => x as u16,
                _ => u,
            }
        }
        Some(c) => c.to_ascii_lowercase() as u16,
        None => u,
    }
}

/// Latin letters with diacritics, U+00C0 to U+017F, as their base
/// letters ('.' for letters that don't decompose, as Æ and Ł don't).
const LATIN_BASES: &str = concat!(
    "AAAAAA.CEEEEIIII",
    ".NOOOOO..UUUUY..",
    "aaaaaa.ceeeeiiii",
    ".nooooo..uuuuy.y",
    "AaAaAaCcCcCcCcDd",
    "..EeEeEeEeEeGgGg",
    "GgGgHh..IiIiIiIi",
    "I...JjKk.LlLlLl.",
    "...NnNnNn...OoOo",
    "Oo..RrRrRrSsSsSs",
    "SsTtTt..UuUuUuUu",
    "UuUuWwYyYZzZzZz.",
);

/// `stringByFoldingWithOptions:locale:`: without case (lower case),
/// diacritics (Latin letters' base letters, combining marks dropped) or
/// width (full-width ASCII as ASCII), as `options` asks.
pub(crate) fn folded(s: &str, options: u64) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let mut c = c;
        if options & WIDTH_INSENSITIVE != 0 && ('\u{FF01}'..='\u{FF5E}').contains(&c) {
            c = char::from_u32(c as u32 - 0xFEE0).unwrap_or(c);
        }
        if options & DIACRITIC_INSENSITIVE != 0 {
            if ('\u{0300}'..='\u{036F}').contains(&c) {
                continue;
            }
            if ('\u{00C0}'..='\u{017F}').contains(&c) {
                let base = LATIN_BASES.as_bytes()[c as usize - 0xC0];
                if base != b'.' {
                    c = base as char;
                }
            }
        }
        if options & CASE_INSENSITIVE != 0 {
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn units_eq(a: &[u16], b: &[u16], ci: bool) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(&x, &y)| x == y || (ci && fold(x) == fold(y)))
}

/// Finds `needle` in `hay[start..end]` with `NSStringCompareOptions`, which
/// `CFStringCompareFlags` share.
pub(crate) fn find(
    hay: &[u16],
    needle: &[u16],
    options: u64,
    start: usize,
    end: usize,
) -> Option<usize> {
    let ci = options & CASE_INSENSITIVE != 0;
    if needle.is_empty() || end < start || end - start < needle.len() {
        return None;
    }
    let last = end - needle.len();
    let matches = |i: usize| units_eq(&hay[i..i + needle.len()], needle, ci);
    if options & BACKWARDS != 0 {
        if options & ANCHORED != 0 {
            return matches(last).then_some(last);
        }
        (start..=last).rev().find(|&i| matches(i))
    } else {
        if options & ANCHORED != 0 {
            return matches(start).then_some(start);
        }
        (start..=last).find(|&i| matches(i))
    }
}

/// Compares two strings with `NSStringCompareOptions`, which
/// `CFStringCompareFlags` share.
pub(crate) fn compare_with(a: &[u16], b: &[u16], options: u64) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let ci = options & CASE_INSENSITIVE != 0;
    let key = |u: u16| if ci { fold(u) } else { u };
    if options & NUMERIC != 0 {
        let (mut i, mut j) = (0, 0);
        let digit = |u: u16| (b'0' as u16..=b'9' as u16).contains(&u);
        while i < a.len() && j < b.len() {
            if digit(a[i]) && digit(b[j]) {
                let si = i;
                while i < a.len() && digit(a[i]) {
                    i += 1;
                }
                let sj = j;
                while j < b.len() && digit(b[j]) {
                    j += 1;
                }
                let na = from_units(&a[si..i]);
                let nb = from_units(&b[sj..j]);
                let (na, nb) = (na.trim_start_matches('0'), nb.trim_start_matches('0'));
                let o = na.len().cmp(&nb.len()).then_with(|| na.cmp(nb));
                if o != Ordering::Equal {
                    return o;
                }
            } else {
                let o = key(a[i]).cmp(&key(b[j]));
                if o != Ordering::Equal {
                    return o;
                }
                i += 1;
                j += 1;
            }
        }
        return (a.len() - i).cmp(&(b.len() - j));
    }
    a.iter().map(|&u| key(u)).cmp(b.iter().map(|&u| key(u)))
}

fn ordering_result(o: std::cmp::Ordering) -> u64 {
    o as i64 as u64
}

// ---- Making strings ------------------------------------------------------------

/// Formats an Objective-C format string: `%@` sends `-description`, the rest
/// is C's `printf`.
pub(crate) fn format(m: &mut dyn Machine, fmt: &str, args: &mut VaList) -> Result<String> {
    // Every argument takes one 8-byte slot on arm64 Apple platforms, so a
    // positional `%N$` argument is slot N - 1.
    let base = args.0;
    let bytes = fmt.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'%' {
            out.push(bytes[i]);
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        while i < bytes.len() && !b"diouxXeEfFgGaAcCsSpn@%".contains(&bytes[i]) {
            i += 1;
        }
        if i >= bytes.len() {
            out.extend_from_slice(&bytes[start..]);
            break;
        }
        let mut spec: Vec<u8> = bytes[start..=i].to_vec();
        i += 1;
        // `%N$...`: take argument N, and format the rest of the spec.
        let digits = spec[1..].iter().take_while(|b| b.is_ascii_digit()).count();
        let mut positional;
        let args: &mut VaList = if digits > 0 && spec.get(1 + digits) == Some(&b'$') {
            let n: u64 = std::str::from_utf8(&spec[1..1 + digits])
                .ok()
                .and_then(|d| d.parse().ok())
                .unwrap_or(1);
            spec.drain(1..2 + digits);
            positional = VaList(base + 8 * n.saturating_sub(1));
            &mut positional
        } else {
            &mut *args
        };
        let spec = &spec[..];
        match spec[spec.len() - 1] {
            b'@' => {
                let obj = args.next();
                let s = if obj == 0 {
                    "(null)".to_owned()
                } else {
                    let d = objc::send(m, obj, "description", &[])?;
                    text(d)
                };
                out.extend_from_slice(s.as_bytes());
            }
            b'C' => {
                let c = args.next() as u32;
                let s = char::from_u32(c).map(String::from).unwrap_or_default();
                out.extend_from_slice(s.as_bytes());
            }
            b'S' => {
                // A NUL-terminated `unichar *`.
                let mut p = args.next();
                let mut u = Vec::new();
                // SAFETY: the caller passes a terminated UTF-16 string.
                unsafe {
                    while p != 0 && mem::read::<u16>(p) != 0 {
                        u.push(mem::read::<u16>(p));
                        p += 2;
                    }
                }
                out.extend_from_slice(from_units(&u).as_bytes());
            }
            _ => out.extend(crate::libsystem::printf(spec, &mut || args.next())),
        }
    }
    Ok(String::from_utf8_lossy(&out).into_owned())
}

/// The variadic arguments of a method whose last fixed argument is in
/// `x{fixed - 1}`: on arm64 Apple platforms they are all on the stack.
fn stack_args(m: &dyn Machine) -> VaList {
    VaList(m.sp())
}

/// Decodes `bytes` in `encoding`, or `None` if they aren't valid.
pub fn decode(bytes: &[u8], encoding: u64) -> Option<String> {
    match encoding {
        UTF8 | 0 => String::from_utf8(bytes.to_vec()).ok(),
        ASCII => bytes
            .is_ascii()
            .then(|| String::from_utf8_lossy(bytes).into_owned()),
        LATIN1 | 12 | 30 => Some(bytes.iter().map(|&b| b as char).collect()),
        UTF16 | UTF16_BE | UTF16_LE => {
            let (mut body, mut big) = (bytes, encoding == UTF16_BE);
            if encoding == UTF16 && body.len() >= 2 {
                match (body[0], body[1]) {
                    (0xfe, 0xff) => {
                        big = true;
                        body = &body[2..];
                    }
                    (0xff, 0xfe) => body = &body[2..],
                    _ => {}
                }
            }
            let u: Vec<u16> = body
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&c| {
                    if big {
                        u16::from_be_bytes(c)
                    } else {
                        u16::from_le_bytes(c)
                    }
                })
                .collect();
            String::from_utf16(&u).ok()
        }
        UTF32 | UTF32_BE | UTF32_LE => {
            let (mut body, mut big) = (bytes, encoding == UTF32_BE);
            if encoding == UTF32 && body.len() >= 4 {
                match body[..4] {
                    [0, 0, 0xfe, 0xff] => {
                        big = true;
                        body = &body[4..];
                    }
                    [0xff, 0xfe, 0, 0] => body = &body[4..],
                    _ => {}
                }
            }
            body.as_chunks::<4>()
                .0
                .iter()
                .map(|&c| {
                    char::from_u32(if big {
                        u32::from_be_bytes(c)
                    } else {
                        u32::from_le_bytes(c)
                    })
                })
                .collect()
        }
        _ => String::from_utf8(bytes.to_vec()).ok(),
    }
}

/// Encodes `s` in `encoding`; `None` if it can't be (and `lossy` is off).
pub fn encode(s: &str, encoding: u64, lossy: bool) -> Option<Vec<u8>> {
    match encoding {
        ASCII => {
            if s.is_ascii() {
                Some(s.as_bytes().to_vec())
            } else if lossy {
                Some(
                    s.chars()
                        .map(|c| if c.is_ascii() { c as u8 } else { b'?' })
                        .collect(),
                )
            } else {
                None
            }
        }
        LATIN1 | 12 | 30 => {
            let fits = s.chars().all(|c| (c as u32) < 256);
            if !fits && !lossy {
                return None;
            }
            Some(
                s.chars()
                    .map(|c| if (c as u32) < 256 { c as u8 } else { b'?' })
                    .collect(),
            )
        }
        UTF16 => {
            // Host-order (little-endian) units after a byte order mark.
            let mut v = vec![0xff, 0xfe];
            v.extend(s.encode_utf16().flat_map(u16::to_le_bytes));
            Some(v)
        }
        UTF16_LE => Some(s.encode_utf16().flat_map(u16::to_le_bytes).collect()),
        UTF16_BE => Some(s.encode_utf16().flat_map(u16::to_be_bytes).collect()),
        UTF32 => {
            let mut v = vec![0xff, 0xfe, 0, 0];
            v.extend(s.chars().flat_map(|c| (c as u32).to_le_bytes()));
            Some(v)
        }
        UTF32_LE => Some(s.chars().flat_map(|c| (c as u32).to_le_bytes()).collect()),
        UTF32_BE => Some(s.chars().flat_map(|c| (c as u32).to_be_bytes()).collect()),
        _ => Some(s.as_bytes().to_vec()),
    }
}

/// Sets `obj` (an allocated string) to `s`, or releases it and returns nil.
fn init_or_nil(m: &mut dyn Machine, obj: Id, s: Option<String>) -> Result<()> {
    match s {
        Some(s) => {
            init_string(obj, &s);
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
    // The init reads the selector, and `alloc` may change x1.
    let (cls, sel) = (m.x(0), m.x(1));
    let obj = objc::send(m, cls, "alloc", &[])?;
    m.set_x(0, obj);
    m.set_x(1, sel);
    init(m)?;
    let v = m.x(0);
    ret(m, objc::autorelease(v))
}

fn init_with_format(m: &mut dyn Machine) -> Result<()> {
    let (obj, fmt) = (m.x(0), text(m.x(2)));
    let mut args = stack_args(m);
    let s = format(m, &fmt, &mut args)?;
    init_or_nil(m, obj, Some(s))
}

fn init_with_format_arguments(m: &mut dyn Machine) -> Result<()> {
    let (obj, fmt, va) = (m.x(0), text(m.x(2)), m.x(3));
    let s = format(m, &fmt, &mut VaList(va))?;
    init_or_nil(m, obj, Some(s))
}

/// `-initWithFormat:locale:arguments:`: formats as without a locale.
fn init_with_format_locale_arguments(m: &mut dyn Machine) -> Result<()> {
    let (obj, fmt, va) = (m.x(0), text(m.x(2)), m.x(4));
    let s = format(m, &fmt, &mut VaList(va))?;
    init_or_nil(m, obj, Some(s))
}

/// `-initWithFormat:locale:`: the variadic arguments follow on the stack.
fn init_with_format_locale(m: &mut dyn Machine) -> Result<()> {
    let (obj, fmt) = (m.x(0), text(m.x(2)));
    let mut args = stack_args(m);
    let s = format(m, &fmt, &mut args)?;
    init_or_nil(m, obj, Some(s))
}

fn init_with_cstring_encoding(m: &mut dyn Machine) -> Result<()> {
    let (obj, p, enc) = (m.x(0), m.x(2), m.x(3));
    if p == 0 {
        return init_or_nil(m, obj, None);
    }
    // SAFETY: a C string.
    let bytes = unsafe { crate::libsystem::c_bytes(p, None) };
    init_or_nil(m, obj, decode(&bytes, enc))
}

fn init_with_bytes(m: &mut dyn Machine) -> Result<()> {
    let (obj, p, n, enc) = (m.x(0), m.x(2), m.x(3) as usize, m.x(4));
    // SAFETY: the caller passes `n` readable bytes.
    let bytes = unsafe { mem::bytes(p, n) };
    init_or_nil(m, obj, decode(&bytes, enc))
}

fn init_with_bytes_no_copy(m: &mut dyn Machine) -> Result<()> {
    let (p, free) = (m.x(2), m.x(5));
    init_with_bytes(m)?;
    if free != 0 {
        mem::free(p);
    }
    Ok(())
}

fn init_with_characters(m: &mut dyn Machine) -> Result<()> {
    let (obj, p, n) = (m.x(0), m.x(2), m.x(3) as usize);
    // SAFETY: the caller passes `n` UTF-16 units.
    let u: Vec<u16> = (0..n)
        .map(|i| unsafe { mem::read::<u16>(p + 2 * i as u64) })
        .collect();
    init_or_nil(m, obj, Some(from_units(&u)))
}

fn init_with_data(m: &mut dyn Machine) -> Result<()> {
    let (obj, d, enc) = (m.x(0), m.x(2), m.x(3));
    let bytes = data::bytes(m, d)?;
    init_or_nil(m, obj, decode(&bytes, enc))
}

fn init_with_contents_of_file(m: &mut dyn Machine) -> Result<()> {
    // initWithContentsOfFile:encoding:error: and ...usedEncoding:error:
    let (obj, path, sel) = (m.x(0), text(m.x(2)), m.x(1));
    let enc = if objc::sel_name(sel).contains("usedEncoding") {
        let p = m.x(3);
        if p != 0 {
            // SAFETY: an `NSStringEncoding *`.
            unsafe { mem::write(p, UTF8) };
        }
        UTF8
    } else {
        m.x(3)
    };
    let s = crate::host::files()
        .read(path.as_ref())
        .ok()
        .and_then(|b| decode(&b, enc));
    if s.is_none() && m.x(4) != 0 {
        let e = super::error::error(m, super::error::COCOA_DOMAIN, 260, None)?;
        // SAFETY: an `NSError **`.
        unsafe { mem::write(m.x(4), e) };
    }
    init_or_nil(m, obj, s)
}

/// initWithContentsOfURL:encoding:error: and ...usedEncoding:error:, for
/// file URLs (others fail as unreadable).
fn init_with_contents_of_url(m: &mut dyn Machine) -> Result<()> {
    // Sending messages overwrites the argument registers, so they are
    // read first and put back for initWithContentsOfFile:.
    let (obj, sel, url, enc, error) = (m.x(0), m.x(1), m.x(2), m.x(3), m.x(4));
    let path = if url != 0 && objc::send(m, url, "isFileURL", &[])? & 0xff != 0 {
        objc::send(m, url, "path", &[])?
    } else {
        0
    };
    if path == 0 {
        if error != 0 {
            let e = super::error::error(m, super::error::COCOA_DOMAIN, 260, None)?;
            // SAFETY: an `NSError **`.
            unsafe { mem::write(error, e) };
        }
        return init_or_nil(m, obj, None);
    }
    for (i, v) in [obj, sel, path, enc, error].into_iter().enumerate() {
        m.set_x(i, v);
    }
    init_with_contents_of_file(m)
}

// ---- Reading -------------------------------------------------------------------

fn get_characters_range(m: &mut dyn Machine) -> Result<()> {
    let (obj, buf, loc, len) = (m.x(0), m.x(2), m.x(3) as usize, m.x(4) as usize);
    let u = units(obj);
    let end = loc.checked_add(len).filter(|&e| e <= u.len());
    let Some(end) = end else {
        return Err(out_of_bounds(
            "getCharacters:range:",
            format!("range {{{loc}, {len}}}"),
        ));
    };
    for (i, &c) in u[loc..end].iter().enumerate() {
        // SAFETY: the caller passes room for `len` units.
        unsafe { mem::write(buf + 2 * i as u64, c) };
    }
    Ok(())
}

fn substring(m: &mut dyn Machine, sel: &str, loc: usize, end: Option<usize>) -> Result<()> {
    let u = units(m.x(0));
    let end = end.unwrap_or(u.len());
    if loc > end || end > u.len() {
        return Err(out_of_bounds(
            sel,
            format!("range {{{loc}, {}}}", end.wrapping_sub(loc)),
        ));
    }
    ret(m, string(&from_units(&u[loc..end])))
}

fn range_of_string(m: &mut dyn Machine) -> Result<()> {
    // rangeOfString:, ...options:, ...options:range:
    let (obj, other, sel) = (m.x(0), m.x(2), m.x(1));
    let name = objc::sel_name(sel);
    let options = if name.contains("options:") { m.x(3) } else { 0 };
    let hay = units(obj);
    let (start, end) = if name.ends_with("range:") {
        let (l, n) = (m.x(4) as usize, m.x(5) as usize);
        (l.min(hay.len()), (l + n).min(hay.len()))
    } else {
        (0, hay.len())
    };
    if other == 0 {
        return Err(Trap::Crash(
            "-[NSString rangeOfString:]: nil argument".into(),
        ));
    }
    if options & REGULAR_EXPRESSION != 0 {
        let pattern = text(other);
        let ci = if options & CASE_INSENSITIVE != 0 {
            1
        } else {
            0
        };
        let found = super::regex::compile(&pattern, ci)
            .and_then(|re| {
                super::regex::matches(&re, &hay, start, end, options & ANCHORED != 0, 1)
                    .into_iter()
                    .next()
            })
            .and_then(|g| g[0]);
        return match found {
            Some((l, n)) => ret_range(m, l as u64, n as u64),
            None => ret_range(m, NOT_FOUND, 0),
        };
    }
    let needle = units(other);
    match find(&hay, &needle, options, start, end) {
        Some(i) => ret_range(m, i as u64, needle.len() as u64),
        None => ret_range(m, NOT_FOUND, 0),
    }
}

fn contains(m: &mut dyn Machine, options: u64) -> Result<()> {
    let (hay, needle) = (units(m.x(0)), units(m.x(2)));
    ret_bool(m, find(&hay, &needle, options, 0, hay.len()).is_some())
}

fn has_prefix(m: &mut dyn Machine) -> Result<()> {
    let (s, p) = (text(m.x(0)), text(m.x(2)));
    ret_bool(m, !p.is_empty() && s.starts_with(&p))
}

fn has_suffix(m: &mut dyn Machine) -> Result<()> {
    let (s, p) = (text(m.x(0)), text(m.x(2)));
    ret_bool(m, !p.is_empty() && s.ends_with(&p))
}

fn compare(m: &mut dyn Machine) -> Result<()> {
    // compare:, compare:options:, compare:options:range:
    let (obj, other, sel) = (m.x(0), m.x(2), m.x(1));
    let options = if objc::sel_name(sel).contains("options:") {
        m.x(3)
    } else {
        0
    };
    let o = compare_with(&units(obj), &units(other), options);
    ret(m, ordering_result(o))
}

fn compare_options(m: &mut dyn Machine, options: u64) -> Result<()> {
    let o = compare_with(&units(m.x(0)), &units(m.x(2)), options);
    ret(m, ordering_result(o))
}

fn components_separated(m: &mut dyn Machine) -> Result<()> {
    let (s, sep) = (text(m.x(0)), text(m.x(2)));
    let parts: Vec<Id> = if sep.is_empty() {
        vec![string(&s)]
    } else {
        s.split(sep.as_str()).map(string).collect()
    };
    ret(m, super::array(&parts))
}

fn components_separated_by_set(m: &mut dyn Machine) -> Result<()> {
    let (s, set) = (text(m.x(0)), m.x(2));
    let parts: Vec<Id> = s.split(|c| char_set_contains(set, c)).map(string).collect();
    ret(m, super::array(&parts))
}

fn trimming(m: &mut dyn Machine) -> Result<()> {
    let (s, set) = (text(m.x(0)), m.x(2));
    let t = s.trim_matches(|c| char_set_contains(set, c));
    ret(m, string(t))
}

fn replacing(m: &mut dyn Machine) -> Result<()> {
    // stringByReplacingOccurrencesOfString:withString: and
    // ...options:range:
    let (obj, target, with, sel) = (m.x(0), m.x(2), m.x(3), m.x(1));
    let options = if objc::sel_name(sel).contains("options:") {
        m.x(4)
    } else {
        0
    };
    let hay = units(obj);
    let (start, end) = if objc::sel_name(sel).ends_with("range:") {
        let (l, n) = (m.x(5) as usize, m.x(6) as usize);
        (l.min(hay.len()), (l + n).min(hay.len()))
    } else {
        (0, hay.len())
    };
    let out = if options & REGULAR_EXPRESSION != 0 {
        let ci = if options & CASE_INSENSITIVE != 0 {
            1
        } else {
            0
        };
        match super::regex::compile(&text(target), ci) {
            Some(re) => {
                super::regex::replace(&re, &hay, start, end, options & ANCHORED != 0, &units(with))
            }
            None => (hay.clone(), 0),
        }
    } else {
        replace_units(&hay, &units(target), &units(with), options, start, end)
    };
    ret(m, string(&from_units(&out.0)))
}

/// Replaces every `target` in `hay[start..end]`; returns the result and
/// the number of replacements.
fn replace_units(
    hay: &[u16],
    target: &[u16],
    with: &[u16],
    options: u64,
    start: usize,
    end: usize,
) -> (Vec<u16>, usize) {
    if options & ANCHORED != 0 {
        // Only a match at the range's start (or, searching backwards, its
        // end) is replaced: Firefox's base domain strips a host's public
        // suffix with [.literal, .backwards, .anchored].
        return match find(hay, target, options, start, end) {
            Some(at) => {
                let mut out = hay[..at].to_vec();
                out.extend_from_slice(with);
                out.extend_from_slice(&hay[at + target.len()..]);
                (out, 1)
            }
            None => (hay.to_vec(), 0),
        };
    }
    let options = options & !BACKWARDS;
    let mut out = hay[..start].to_vec();
    let mut i = start;
    let mut count = 0;
    while let Some(at) = find(hay, target, options, i, end) {
        out.extend_from_slice(&hay[i..at]);
        out.extend_from_slice(with);
        i = at + target.len();
        count += 1;
    }
    out.extend_from_slice(&hay[i..]);
    (out, count)
}

fn case_map(m: &mut dyn Machine, f: fn(&str) -> String) -> Result<()> {
    let s = text(m.x(0));
    ret(m, string(&f(&s)))
}

fn capitalized(s: &str) -> String {
    let mut out = String::new();
    let mut start = true;
    for c in s.chars() {
        if c.is_alphanumeric() {
            if start {
                out.extend(c.to_uppercase());
            } else {
                out.extend(c.to_lowercase());
            }
            start = false;
        } else {
            out.push(c);
            start = true;
        }
    }
    out
}

/// The leading number in `s`, as `-intValue` and friends read it.
fn leading_number(s: &str) -> &str {
    let t = s.trim_start();
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        if j < b.len() && b[j].is_ascii_digit() {
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            i = j;
        }
    }
    &t[..i]
}

pub(crate) fn double_value(s: &str) -> f64 {
    leading_number(s).parse().unwrap_or(0.0)
}

pub(crate) fn integer_value(s: &str) -> i64 {
    let n = leading_number(s);
    let int = n.split(['.', 'e', 'E']).next().unwrap_or("");
    match int.parse::<i64>() {
        Ok(v) => v,
        Err(_) if int.len() > 1 => {
            if int.starts_with('-') {
                i64::MIN
            } else {
                i64::MAX
            }
        }
        Err(_) => 0,
    }
}

fn bool_value(s: &str) -> bool {
    let t = s
        .trim_start()
        .trim_start_matches(['+', '-'])
        .trim_start_matches('0');
    matches!(t.chars().next(), Some('Y' | 'y' | 'T' | 't' | '1'..='9'))
}

// ---- Paths ---------------------------------------------------------------------

fn path_components(s: &str) -> Vec<String> {
    let mut v = Vec::new();
    if s.starts_with('/') {
        v.push("/".to_owned());
    }
    v.extend(s.split('/').filter(|p| !p.is_empty()).map(str::to_owned));
    if s.len() > 1 && s.ends_with('/') {
        v.push("/".to_owned());
    }
    v
}

fn trim_trailing_slashes(s: &str) -> &str {
    let t = s.trim_end_matches('/');
    if t.is_empty() && s.starts_with('/') {
        "/"
    } else {
        t
    }
}

pub(crate) fn last_path_component(s: &str) -> String {
    let t = trim_trailing_slashes(s);
    if t == "/" {
        return "/".into();
    }
    t.rsplit('/').next().unwrap_or("").to_owned()
}

pub(crate) fn deleting_last_path_component(s: &str) -> String {
    let t = trim_trailing_slashes(s);
    if t == "/" {
        return "/".into();
    }
    match t.rfind('/') {
        Some(0) => "/".into(),
        Some(i) => trim_trailing_slashes(&t[..i]).to_owned(),
        None => String::new(),
    }
}

pub(crate) fn path_extension(s: &str) -> String {
    let last = last_path_component(s);
    match last.rfind('.') {
        Some(i) if i > 0 => last[i + 1..].to_owned(),
        _ => String::new(),
    }
}

pub(crate) fn deleting_path_extension(s: &str) -> String {
    let t = trim_trailing_slashes(s);
    let ext = path_extension(t);
    if ext.is_empty() {
        t.to_owned()
    } else {
        t[..t.len() - ext.len() - 1].to_owned()
    }
}

pub(crate) fn appending_path_component(s: &str, c: &str) -> String {
    let base = trim_trailing_slashes(s);
    let c = c.trim_start_matches('/');
    let joined = if base.is_empty() {
        c.to_owned()
    } else if base == "/" {
        format!("/{c}")
    } else if c.is_empty() {
        base.to_owned()
    } else {
        format!("{base}/{c}")
    };
    // Collapse doubled slashes inside the component.
    let mut out = String::with_capacity(joined.len());
    for ch in joined.chars() {
        if !(ch == '/' && out.ends_with('/')) {
            out.push(ch);
        }
    }
    if out.len() > 1 {
        out = trim_trailing_slashes(&out).to_owned();
    }
    out
}

fn standardized(s: &str) -> String {
    let expanded = expand_tilde(s);
    if !expanded.starts_with('/') {
        return expanded;
    }
    let mut parts: Vec<&str> = Vec::new();
    for p in expanded.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(p),
        }
    }
    format!("/{}", parts.join("/"))
}

fn expand_tilde(s: &str) -> String {
    if s == "~" || s.starts_with("~/") {
        let home = crate::libsystem::process::env_var("HOME").unwrap_or_else(|| "/".into());
        format!("{home}{}", &s[1..])
    } else {
        s.to_owned()
    }
}

fn path_map(m: &mut dyn Machine, f: fn(&str) -> String) -> Result<()> {
    let s = text(m.x(0));
    ret(m, string(&f(&s)))
}

// ---- Encodings -------------------------------------------------------------------

fn data_using_encoding(m: &mut dyn Machine) -> Result<()> {
    // dataUsingEncoding: and dataUsingEncoding:allowLossyConversion:
    let (s, enc, sel) = (text(m.x(0)), m.x(2), m.x(1));
    let lossy = objc::sel_name(sel).contains("allowLossy") && m.x(3) != 0;
    match encode(&s, enc, lossy) {
        Some(b) => ret(m, data::data(&b)),
        None => ret(m, 0),
    }
}

fn write_to_file(m: &mut dyn Machine) -> Result<()> {
    // writeToFile:atomically:encoding:error: and writeToURL:atomically:encoding:error:
    let (s, target, enc, err, sel) = (text(m.x(0)), m.x(2), m.x(4), m.x(5), m.x(1));
    let path = if objc::sel_name(sel).starts_with("writeToURL") {
        super::url::file_path(target)
    } else {
        Some(text(target))
    };
    let bytes = encode(&s, enc, false);
    let ok = match bytes {
        Some(b) => data::write_file(m, path, &b, err)?,
        None => data::write_file(m, None, &[], err)?,
    };
    ret_bool(m, ok)
}

fn c_string_using_encoding(m: &mut dyn Machine) -> Result<()> {
    let (s, enc) = (text(m.x(0)), m.x(2));
    match encode(&s, enc, false) {
        Some(mut b) => {
            b.extend_from_slice(&[0, 0]);
            // Lives as long as the autorelease pool.
            let d = data::data(&b);
            ret(m, data::pointer_of(d))
        }
        None => ret(m, 0),
    }
}

fn get_c_string(m: &mut dyn Machine) -> Result<()> {
    let (s, buf, max, enc) = (text(m.x(0)), m.x(2), m.x(3) as usize, m.x(4));
    match encode(&s, enc, false) {
        Some(b) if b.len() < max => {
            // SAFETY: the caller passes `max` writable bytes.
            unsafe {
                std::ptr::copy_nonoverlapping(b.as_ptr(), buf as *mut u8, b.len());
                mem::write(buf + b.len() as u64, 0u8);
            }
            ret_bool(m, true)
        }
        _ => ret_bool(m, false),
    }
}

fn length_of_bytes(m: &mut dyn Machine) -> Result<()> {
    let (s, enc) = (text(m.x(0)), m.x(2));
    let n = encode(&s, enc, false).map_or(0, |b| if enc == UTF16 { b.len() - 2 } else { b.len() });
    ret(m, n as u64)
}

fn maximum_length_of_bytes(m: &mut dyn Machine) -> Result<()> {
    let (n, enc) = (units(m.x(0)).len() as u64, m.x(2));
    ret(
        m,
        match enc {
            ASCII | LATIN1 => n,
            UTF16 | UTF16_BE | UTF16_LE => n * 2,
            UTF32 | UTF32_BE | UTF32_LE => n * 4,
            _ => n * 3,
        },
    )
}

fn can_be_converted(m: &mut dyn Machine) -> Result<()> {
    let (s, enc) = (text(m.x(0)), m.x(2));
    ret_bool(m, encode(&s, enc, false).is_some())
}

fn adding_percent_encoding(m: &mut dyn Machine) -> Result<()> {
    let (s, set) = (text(m.x(0)), m.x(2));
    let mut out = String::new();
    for c in s.chars() {
        if char_set_contains(set, c) {
            out.push(c);
        } else {
            let mut buf = [0; 4];
            for b in c.encode_utf8(&mut buf).bytes() {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    ret(m, string(&out))
}

pub(crate) fn remove_percent_encoding(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = s.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

// ---- Mutation ------------------------------------------------------------------

fn set_units(obj: Id, u: &[u16]) {
    init_string(obj, &from_units(u));
}

fn append_format(m: &mut dyn Machine) -> Result<()> {
    let (obj, fmt) = (m.x(0), text(m.x(2)));
    let mut args = stack_args(m);
    let s = format(m, &fmt, &mut args)?;
    init_string(obj, &(text(obj) + &s));
    Ok(())
}

fn set_string(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    init_string(obj, &text(other));
    Ok(())
}

fn insert_string(m: &mut dyn Machine) -> Result<()> {
    let (obj, other, at) = (m.x(0), m.x(2), m.x(3) as usize);
    let mut u = units(obj);
    if at > u.len() {
        return Err(out_of_bounds(
            "insertString:atIndex:",
            format!("index {at}"),
        ));
    }
    u.splice(at..at, units(other));
    set_units(obj, &u);
    Ok(())
}

fn replace_range(m: &mut dyn Machine, obj: Id, loc: usize, len: usize, with: &[u16]) -> Result<()> {
    let mut u = units(obj);
    let end = loc.checked_add(len).filter(|&e| e <= u.len());
    let Some(end) = end else {
        return Err(out_of_bounds(
            "replaceCharactersInRange:withString:",
            format!("range {{{loc}, {len}}}"),
        ));
    };
    let _ = m;
    u.splice(loc..end, with.iter().copied());
    set_units(obj, &u);
    Ok(())
}

fn replace_occurrences(m: &mut dyn Machine) -> Result<()> {
    // replaceOccurrencesOfString:withString:options:range:
    let (obj, target, with, options, loc, len) = (
        m.x(0),
        m.x(2),
        m.x(3),
        m.x(4),
        m.x(5) as usize,
        m.x(6) as usize,
    );
    let hay = units(obj);
    let end = (loc + len).min(hay.len());
    if options & REGULAR_EXPRESSION != 0 {
        let ci = if options & CASE_INSENSITIVE != 0 {
            1
        } else {
            0
        };
        let Some(re) = super::regex::compile(&text(target), ci) else {
            return ret(m, 0);
        };
        let (out, n) = super::regex::replace(
            &re,
            &hay,
            loc.min(end),
            end,
            options & ANCHORED != 0,
            &units(with),
        );
        set_units(obj, &out);
        return ret(m, n as u64);
    }
    let (out, n) = replace_units(
        &hay,
        &units(target),
        &units(with),
        options,
        loc.min(end),
        end,
    );
    set_units(obj, &out);
    ret(m, n as u64)
}

// ---- NSCharacterSet -----------------------------------------------------------

#[derive(Default, Clone)]
pub struct CharSet {
    kind: SetKind,
    inverted: bool,
}

#[derive(Default, Clone)]
enum SetKind {
    #[default]
    Empty,
    Builtin(fn(char) -> bool),
    Chars(std::collections::BTreeSet<char>),
    Ranges(Vec<(u32, u32)>),
    /// Members of any of the sets, from the mutable set's union methods.
    Union(Vec<CharSet>),
    /// Members of all of the sets, from its intersection and removal
    /// methods.
    Intersection(Vec<CharSet>),
}

impl Payload for CharSet {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl CharSet {
    fn contains(&self, c: char) -> bool {
        let r = match &self.kind {
            SetKind::Empty => false,
            SetKind::Builtin(f) => f(c),
            SetKind::Chars(s) => s.contains(&c),
            SetKind::Ranges(r) => r.iter().any(|&(lo, hi)| (lo..hi).contains(&(c as u32))),
            SetKind::Union(sets) => sets.iter().any(|s| s.contains(c)),
            SetKind::Intersection(sets) => sets.iter().all(|s| s.contains(c)),
        };
        r != self.inverted
    }
}

fn union(a: CharSet, b: CharSet) -> CharSet {
    CharSet {
        kind: SetKind::Union(vec![a, b]),
        inverted: false,
    }
}

fn intersection(a: CharSet, b: CharSet) -> CharSet {
    CharSet {
        kind: SetKind::Intersection(vec![a, b]),
        inverted: false,
    }
}

/// The set another character set object holds, or the empty set.
fn char_set_of(set: Id) -> CharSet {
    if set == 0 {
        return CharSet::default();
    }
    objc::try_payload(set, |s: &mut CharSet| s.clone()).unwrap_or_default()
}

fn chars_in(s: &str) -> CharSet {
    CharSet {
        kind: SetKind::Chars(s.chars().collect()),
        inverted: false,
    }
}

fn range_set(loc: u32, len: u32) -> CharSet {
    CharSet {
        kind: SetKind::Ranges(vec![(loc, loc.saturating_add(len))]),
        inverted: false,
    }
}

/// Replaces a mutable set's contents with `f` of them.
fn update_set(obj: Id, f: impl FnOnce(CharSet) -> CharSet) {
    objc::payload(obj, |set: &mut CharSet| {
        let old = std::mem::take(set);
        *set = f(old);
    });
}

fn char_set_contains(set: Id, c: char) -> bool {
    set != 0 && objc::try_payload(set, |s: &mut CharSet| s.contains(c)).unwrap_or(false)
}

fn url_unreserved(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-._~".contains(c)
}

const SUB_DELIMS: &str = "!$&'()*+,;=";

fn new_set(m: &mut dyn Machine, cls: Class, set: CharSet) -> Result<()> {
    let obj = objc::create_instance(cls);
    objc::payload(obj, |s: &mut CharSet| *s = set);
    ret(m, objc::autorelease(obj))
}

fn builtin(m: &mut dyn Machine, f: fn(char) -> bool) -> Result<()> {
    let cls = m.x(0);
    new_set(
        m,
        cls,
        CharSet {
            kind: SetKind::Builtin(f),
            inverted: false,
        },
    )
}

fn setup_character_set(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im};
    let cls = objc::define_class("NSCharacterSet", Some(nsobject), true);
    let mutable = objc::define_class("NSMutableCharacterSet", Some(cls), true);
    for sel in [
        "whitespaceCharacterSet",
        "whitespaceAndNewlineCharacterSet",
        "newlineCharacterSet",
        "decimalDigitCharacterSet",
        "letterCharacterSet",
        "lowercaseLetterCharacterSet",
        "uppercaseLetterCharacterSet",
        "capitalizedLetterCharacterSet",
        "alphanumericCharacterSet",
        "punctuationCharacterSet",
        "symbolCharacterSet",
        "controlCharacterSet",
        "illegalCharacterSet",
        "URLQueryAllowedCharacterSet",
        "URLPathAllowedCharacterSet",
        "URLHostAllowedCharacterSet",
        "URLFragmentAllowedCharacterSet",
        "URLUserAllowedCharacterSet",
    ] {
        // The predicate is looked up by the selector the method runs as.
        cm(cls, sel, |m| {
            let f = builtin_named(&objc::sel_name(m.x(1)));
            builtin(m, f)
        });
    }
    cm(cls, "URLPasswordAllowedCharacterSet", |m| {
        builtin(m, |c| url_unreserved(c) || SUB_DELIMS.contains(c))
    });
    cm(cls, "characterSetWithCharactersInString:", |m| {
        let (cls, s) = (m.x(0), text(m.x(2)));
        new_set(
            m,
            cls,
            CharSet {
                kind: SetKind::Chars(s.chars().collect()),
                inverted: false,
            },
        )
    });
    cm(cls, "characterSetWithRange:", |m| {
        let (cls, loc, len) = (m.x(0), m.x(2) as u32, m.x(3) as u32);
        new_set(
            m,
            cls,
            CharSet {
                kind: SetKind::Ranges(vec![(loc, loc + len)]),
                inverted: false,
            },
        )
    });
    for (sel, f) in [
        (
            "characterIsMember:",
            (|m: &mut dyn Machine| {
                let (obj, c) = (m.x(0), m.x(2) as u32);
                let v = char::from_u32(c).is_some_and(|c| char_set_contains(obj, c));
                ret_bool(m, v)
            }) as HostFn,
        ),
        ("longCharacterIsMember:", |m| {
            let (obj, c) = (m.x(0), m.x(2) as u32);
            let v = char::from_u32(c).is_some_and(|c| char_set_contains(obj, c));
            ret_bool(m, v)
        }),
        ("invertedSet", |m| {
            let obj = m.x(0);
            let mut s = objc::payload(obj, |s: &mut CharSet| s.clone());
            s.inverted = !s.inverted;
            new_set(m, classes_char_set(), s)
        }),
        ("copyWithZone:", |m| {
            let obj = m.x(0);
            let s = objc::payload(obj, |s: &mut CharSet| s.clone());
            let copy = objc::create_instance(classes_char_set());
            objc::payload(copy, |d: &mut CharSet| *d = s);
            ret(m, copy)
        }),
        ("mutableCopyWithZone:", |m| {
            let obj = m.x(0);
            let s = objc::payload(obj, |s: &mut CharSet| s.clone());
            let cls = objc::class_named("NSMutableCharacterSet").unwrap_or(0);
            let copy = objc::create_instance(cls);
            objc::payload(copy, |d: &mut CharSet| *d = s);
            ret(m, copy)
        }),
    ] {
        im(cls, sel, f);
    }
    im(mutable, "addCharactersInString:", |m| {
        let (obj, s) = (m.x(0), text(m.x(2)));
        update_set(obj, |old| match old.kind {
            // A plain list of characters just grows.
            SetKind::Chars(mut c) if !old.inverted => {
                c.extend(s.chars());
                CharSet {
                    kind: SetKind::Chars(c),
                    inverted: false,
                }
            }
            kind => union(
                CharSet {
                    kind,
                    inverted: old.inverted,
                },
                chars_in(&s),
            ),
        });
        Ok(())
    });
    im(mutable, "removeCharactersInString:", |m| {
        let (obj, s) = (m.x(0), text(m.x(2)));
        let mut gone = chars_in(&s);
        gone.inverted = true;
        update_set(obj, |old| intersection(old, gone));
        Ok(())
    });
    im(mutable, "addCharactersInRange:", |m| {
        let (obj, loc, len) = (m.x(0), m.x(2) as u32, m.x(3) as u32);
        update_set(obj, |old| union(old, range_set(loc, len)));
        Ok(())
    });
    im(mutable, "removeCharactersInRange:", |m| {
        let (obj, loc, len) = (m.x(0), m.x(2) as u32, m.x(3) as u32);
        let mut gone = range_set(loc, len);
        gone.inverted = true;
        update_set(obj, |old| intersection(old, gone));
        Ok(())
    });
    im(mutable, "formUnionWithCharacterSet:", |m| {
        let (obj, other) = (m.x(0), char_set_of(m.x(2)));
        update_set(obj, |old| union(old, other));
        Ok(())
    });
    im(mutable, "formIntersectionWithCharacterSet:", |m| {
        let (obj, other) = (m.x(0), char_set_of(m.x(2)));
        update_set(obj, |old| intersection(old, other));
        Ok(())
    });
    im(mutable, "invert", |m| {
        update_set(m.x(0), |mut old| {
            old.inverted = !old.inverted;
            old
        });
        Ok(())
    });
}

fn builtin_named(sel: &str) -> fn(char) -> bool {
    match sel {
        "whitespaceCharacterSet" => |c| {
            c == ' '
                || c == '\t'
                || c == '\u{a0}'
                || ('\u{2000}'..='\u{200b}').contains(&c)
                || c == '\u{3000}'
        },
        "whitespaceAndNewlineCharacterSet" => char::is_whitespace,
        "newlineCharacterSet" => |c| "\n\r\u{b}\u{c}\u{85}\u{2028}\u{2029}".contains(c),
        "decimalDigitCharacterSet" => |c| c.is_numeric(),
        "letterCharacterSet" => char::is_alphabetic,
        "lowercaseLetterCharacterSet" => char::is_lowercase,
        "uppercaseLetterCharacterSet" | "capitalizedLetterCharacterSet" => char::is_uppercase,
        "alphanumericCharacterSet" => char::is_alphanumeric,
        "punctuationCharacterSet" => |c| c.is_ascii_punctuation() && !"$+<=>^`|~".contains(c),
        "symbolCharacterSet" => |c| "$+<=>^`|~".contains(c),
        "controlCharacterSet" => char::is_control,
        "URLQueryAllowedCharacterSet" | "URLFragmentAllowedCharacterSet" => {
            |c| url_unreserved(c) || SUB_DELIMS.contains(c) || ":@/?".contains(c)
        }
        "URLPathAllowedCharacterSet" => {
            |c| url_unreserved(c) || SUB_DELIMS.contains(c) || ":@/".contains(c)
        }
        "URLHostAllowedCharacterSet" => {
            |c| url_unreserved(c) || SUB_DELIMS.contains(c) || ":[]".contains(c)
        }
        "URLUserAllowedCharacterSet" => |c| url_unreserved(c) || SUB_DELIMS.contains(c),
        _ => |_| false,
    }
}

fn classes_char_set() -> Class {
    objc::class_named("NSCharacterSet").unwrap_or(0)
}

// ---- Registration ----------------------------------------------------------------

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im};
    let c = classes();
    let (cls, mutable) = (c.string, c.mutable_string);

    for (sel, f) in [
        (
            "stringWithFormat:",
            (|m: &mut dyn Machine| via_init(m, init_with_format)) as HostFn,
        ),
        ("localizedStringWithFormat:", |m| {
            via_init(m, init_with_format)
        }),
        ("stringWithCString:encoding:", |m| {
            via_init(m, init_with_cstring_encoding)
        }),
        ("stringWithCharacters:length:", |m| {
            via_init(m, init_with_characters)
        }),
        ("stringWithContentsOfFile:encoding:error:", |m| {
            via_init(m, init_with_contents_of_file)
        }),
        ("stringWithContentsOfFile:usedEncoding:error:", |m| {
            via_init(m, init_with_contents_of_file)
        }),
    ] {
        cm(cls, sel, f);
    }
    for (sel, f) in [
        ("initWithFormat:", init_with_format as HostFn),
        ("initWithFormat:arguments:", init_with_format_arguments),
        (
            "initWithFormat:locale:arguments:",
            init_with_format_locale_arguments,
        ),
        ("initWithFormat:locale:", init_with_format_locale),
        ("initWithCString:encoding:", init_with_cstring_encoding),
        ("initWithBytes:length:encoding:", init_with_bytes),
        (
            "initWithBytesNoCopy:length:encoding:freeWhenDone:",
            init_with_bytes_no_copy,
        ),
        ("initWithCharacters:length:", init_with_characters),
        ("initWithData:encoding:", init_with_data),
        (
            "initWithContentsOfFile:encoding:error:",
            init_with_contents_of_file,
        ),
        (
            "initWithContentsOfFile:usedEncoding:error:",
            init_with_contents_of_file,
        ),
        (
            "initWithContentsOfURL:encoding:error:",
            init_with_contents_of_url,
        ),
        (
            "initWithContentsOfURL:usedEncoding:error:",
            init_with_contents_of_url,
        ),
        ("getCharacters:range:", get_characters_range),
        ("getCharacters:", |m| {
            let n = units(m.x(0)).len() as u64;
            m.set_x(3, 0);
            m.set_x(4, n);
            get_characters_range(m)
        }),
        ("substringFromIndex:", |m| {
            let i = m.x(2) as usize;
            substring(m, "substringFromIndex:", i, None)
        }),
        ("substringToIndex:", |m| {
            let i = m.x(2) as usize;
            substring(m, "substringToIndex:", 0, Some(i))
        }),
        ("substringWithRange:", |m| {
            let (l, n) = (m.x(2) as usize, m.x(3) as usize);
            substring(m, "substringWithRange:", l, Some(l.saturating_add(n)))
        }),
        ("rangeOfString:", range_of_string),
        ("rangeOfComposedCharacterSequenceAtIndex:", |m| {
            let (obj, i) = (m.x(0), m.x(2) as usize);
            let u = units(obj);
            let (l, n) = composed_range(&u, i, 0);
            ret_range(m, l as u64, n as u64)
        }),
        ("rangeOfComposedCharacterSequencesForRange:", |m| {
            let (obj, loc, len) = (m.x(0), m.x(2) as usize, m.x(3) as usize);
            let u = units(obj);
            let (l, n) = composed_range(&u, loc, len);
            ret_range(m, l as u64, n as u64)
        }),
        ("rangeOfString:options:", range_of_string),
        ("rangeOfString:options:range:", range_of_string),
        ("rangeOfCharacterFromSet:", |m| {
            let (u, set) = (units(m.x(0)), m.x(2));
            let at = u
                .iter()
                .position(|&c| char::from_u32(c as u32).is_some_and(|c| char_set_contains(set, c)));
            match at {
                Some(i) => ret_range(m, i as u64, 1),
                None => ret_range(m, NOT_FOUND, 0),
            }
        }),
        ("containsString:", |m| contains(m, 0)),
        ("localizedCaseInsensitiveContainsString:", |m| {
            contains(m, CASE_INSENSITIVE)
        }),
        ("localizedStandardContainsString:", |m| {
            contains(m, CASE_INSENSITIVE)
        }),
        ("hasPrefix:", has_prefix),
        ("hasSuffix:", has_suffix),
        ("compare:", compare),
        ("compare:options:", compare),
        ("compare:options:range:", compare),
        ("caseInsensitiveCompare:", |m| {
            compare_options(m, CASE_INSENSITIVE)
        }),
        ("localizedCompare:", |m| compare_options(m, 0)),
        ("localizedCaseInsensitiveCompare:", |m| {
            compare_options(m, CASE_INSENSITIVE)
        }),
        ("localizedStandardCompare:", |m| {
            compare_options(m, CASE_INSENSITIVE | NUMERIC)
        }),
        ("componentsSeparatedByString:", components_separated),
        (
            "componentsSeparatedByCharactersInSet:",
            components_separated_by_set,
        ),
        ("stringByTrimmingCharactersInSet:", trimming),
        (
            "stringByReplacingOccurrencesOfString:withString:",
            replacing,
        ),
        (
            "stringByReplacingOccurrencesOfString:withString:options:range:",
            replacing,
        ),
        ("stringByReplacingCharactersInRange:withString:", |m| {
            let (obj, l, n, with) = (m.x(0), m.x(2) as usize, m.x(3) as usize, m.x(4));
            let mut u = units(obj);
            if l.saturating_add(n) > u.len() {
                return Err(out_of_bounds(
                    "stringByReplacingCharactersInRange:withString:",
                    format!("range {{{l}, {n}}}"),
                ));
            }
            u.splice(l..l + n, units(with));
            ret(m, string(&from_units(&u)))
        }),
        ("stringByAppendingFormat:", |m| {
            let (obj, fmt) = (m.x(0), text(m.x(2)));
            let mut args = stack_args(m);
            let s = format(m, &fmt, &mut args)?;
            ret(m, string(&(text(obj) + &s)))
        }),
        ("stringByPaddingToLength:withString:startingAtIndex:", |m| {
            let (u, len, pad, start) = (
                units(m.x(0)),
                m.x(2) as usize,
                units(m.x(3)),
                m.x(4) as usize,
            );
            let mut out: Vec<u16> = u.into_iter().take(len).collect();
            let mut i = start;
            while out.len() < len && !pad.is_empty() {
                out.push(pad[i % pad.len()]);
                i += 1;
            }
            ret(m, string(&from_units(&out)))
        }),
        ("lowercaseString", |m| case_map(m, str::to_lowercase)),
        ("uppercaseString", |m| case_map(m, str::to_uppercase)),
        ("localizedLowercaseString", |m| {
            case_map(m, str::to_lowercase)
        }),
        ("localizedUppercaseString", |m| {
            case_map(m, str::to_uppercase)
        }),
        ("lowercaseStringWithLocale:", |m| {
            case_map(m, str::to_lowercase)
        }),
        ("uppercaseStringWithLocale:", |m| {
            case_map(m, str::to_uppercase)
        }),
        ("capitalizedString", |m| case_map(m, capitalized)),
        ("intValue", |m| {
            let v = integer_value(&text(m.x(0))).clamp(i32::MIN as i64, i32::MAX as i64);
            ret(m, v as i32 as u32 as u64)
        }),
        ("integerValue", |m| {
            let v = integer_value(&text(m.x(0)));
            ret(m, v as u64)
        }),
        ("longLongValue", |m| {
            let v = integer_value(&text(m.x(0)));
            ret(m, v as u64)
        }),
        ("doubleValue", |m| {
            let v = double_value(&text(m.x(0)));
            m.set_d(0, v);
            Ok(())
        }),
        ("floatValue", |m| {
            let v = double_value(&text(m.x(0))) as f32;
            m.set_d(0, f64::from_bits(v.to_bits() as u64));
            Ok(())
        }),
        ("boolValue", |m| {
            let v = bool_value(&text(m.x(0)));
            ret_bool(m, v)
        }),
        ("pathExtension", |m| path_map(m, path_extension)),
        ("lastPathComponent", |m| path_map(m, last_path_component)),
        ("stringByDeletingLastPathComponent", |m| {
            path_map(m, deleting_last_path_component)
        }),
        ("stringByDeletingPathExtension", |m| {
            path_map(m, deleting_path_extension)
        }),
        ("stringByStandardizingPath", |m| path_map(m, standardized)),
        ("stringByResolvingSymlinksInPath", |m| {
            path_map(m, standardized)
        }),
        ("stringByExpandingTildeInPath", |m| {
            path_map(m, expand_tilde)
        }),
        ("stringByAbbreviatingWithTildeInPath", |m| {
            path_map(m, |s| s.to_owned())
        }),
        ("stringByAppendingPathComponent:", |m| {
            let (s, c) = (text(m.x(0)), text(m.x(2)));
            ret(m, string(&appending_path_component(&s, &c)))
        }),
        ("stringByAppendingPathExtension:", |m| {
            let (s, e) = (text(m.x(0)), text(m.x(2)));
            let base = trim_trailing_slashes(&s).to_owned();
            ret(m, string(&format!("{base}.{e}")))
        }),
        ("pathComponents", |m| {
            let parts: Vec<Id> = path_components(&text(m.x(0)))
                .iter()
                .map(|p| string(p))
                .collect();
            ret(m, super::array(&parts))
        }),
        ("isAbsolutePath", |m| {
            let s = text(m.x(0));
            ret_bool(m, s.starts_with('/') || s.starts_with('~'))
        }),
        ("fileSystemRepresentation", |m| {
            let s = text(m.x(0));
            let mut b = s.into_bytes();
            b.push(0);
            let d = data::data(&b);
            ret(m, data::pointer_of(d))
        }),
        ("dataUsingEncoding:", data_using_encoding),
        ("writeToFile:atomically:encoding:error:", write_to_file),
        ("writeToURL:atomically:encoding:error:", write_to_file),
        (
            "dataUsingEncoding:allowLossyConversion:",
            data_using_encoding,
        ),
        ("cStringUsingEncoding:", c_string_using_encoding),
        ("getCString:maxLength:encoding:", get_c_string),
        ("lengthOfBytesUsingEncoding:", length_of_bytes),
        (
            "maximumLengthOfBytesUsingEncoding:",
            maximum_length_of_bytes,
        ),
        ("canBeConvertedToEncoding:", can_be_converted),
        ("fastestEncoding", |m| ret(m, UTF8)),
        ("smallestEncoding", |m| ret(m, UTF8)),
        (
            "stringByAddingPercentEncodingWithAllowedCharacters:",
            adding_percent_encoding,
        ),
        ("stringByRemovingPercentEncoding", |m| {
            let s = text(m.x(0));
            let v = remove_percent_encoding(&s).map_or(0, |s| string(&s));
            ret(m, v)
        }),
        ("stringByFoldingWithOptions:locale:", |m| {
            let (s, options) = (text(m.x(0)), m.x(2));
            ret(m, string(&folded(&s, options)))
        }),
        ("precomposedStringWithCanonicalMapping", |m| {
            let s = text(m.x(0));
            ret(m, string(&s))
        }),
        ("decomposedStringWithCanonicalMapping", |m| {
            let s = text(m.x(0));
            ret(m, string(&s))
        }),
        ("enumerateLinesUsingBlock:", |m| {
            let (s, block) = (text(m.x(0)), m.x(2));
            let stop = mem::alloc(8);
            for line in s.lines() {
                let l = string(line);
                crate::blocks::invoke(m, block, &[l, stop])?;
                // SAFETY: our `BOOL *stop`.
                if unsafe { mem::read::<u8>(stop) } != 0 {
                    break;
                }
            }
            mem::free(stop);
            Ok(())
        }),
    ] {
        im(cls, sel, f);
    }

    cm(mutable, "stringWithCapacity:", |m| {
        let cls = m.x(0);
        let obj = objc::send(m, cls, "alloc", &[])?;
        init_string(obj, "");
        ret(m, objc::autorelease(obj))
    });
    for (sel, f) in [
        (
            "initWithCapacity:",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                init_string(obj, "");
                ret(m, obj)
            }) as HostFn,
        ),
        ("appendFormat:", append_format),
        ("setString:", set_string),
        ("insertString:atIndex:", insert_string),
        ("deleteCharactersInRange:", |m| {
            let (obj, l, n) = (m.x(0), m.x(2) as usize, m.x(3) as usize);
            replace_range(m, obj, l, n, &[])
        }),
        ("replaceCharactersInRange:withString:", |m| {
            let (obj, l, n, with) = (m.x(0), m.x(2) as usize, m.x(3) as usize, m.x(4));
            let w = units(with);
            replace_range(m, obj, l, n, &w)
        }),
        (
            "replaceOccurrencesOfString:withString:options:range:",
            replace_occurrences,
        ),
    ] {
        im(mutable, sel, f);
    }

    setup_character_set(nsobject);
}

/// Whether a UTF-16 unit joins the character before it: a low surrogate,
/// a combining mark, a variation selector, a zero-width joiner (and what
/// follows it), or an emoji skin tone modifier's high surrogate.
fn extends(u: &[u16], i: usize) -> bool {
    let c = u[i];
    (0xdc00..0xe000).contains(&c)
        || (0x0300..0x0370).contains(&c)
        || (0x1ab0..0x1b00).contains(&c)
        || (0x20d0..0x2100).contains(&c)
        || (0xfe00..0xfe10).contains(&c)
        || (0xfe20..0xfe30).contains(&c)
        || c == 0x200d
        || (i > 0 && u[i - 1] == 0x200d)
        || (c == 0xd83c
            && u.get(i + 1)
                .is_some_and(|&l| (0xdffb..=0xdfff).contains(&l)))
}

/// The whole composed character sequences covering `loc..loc+len` (at
/// least the one at `loc`), as `rangeOfComposedCharacterSequence...`
/// returns them.
fn composed_range(u: &[u16], loc: usize, len: usize) -> (usize, usize) {
    // An empty range at (or past) the end covers nothing: it stays at the
    // end, which is where a caret after the last character is.
    if loc >= u.len() {
        return (u.len(), 0);
    }
    let mut start = loc;
    while start > 0 && extends(u, start) {
        start -= 1;
    }
    let mut end = (loc + len.max(1)).min(u.len());
    while end < u.len() && extends(u, end) {
        end += 1;
    }
    (start, end - start)
}

#[cfg(test)]
mod tests {
    fn u(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    /// Searches the whole string, as `CFStringFind` does.
    fn find_all(hay: &str, needle: &str, options: u64) -> Option<usize> {
        let hay = u(hay);
        super::find(&hay, &u(needle), options, 0, hay.len())
    }

    #[test]
    fn finds_with_flags() {
        assert_eq!(find_all("Menlo-Bold", "bold", 1 | 4 | 8), Some(6));
        assert_eq!(find_all("Menlo-Bold", "bold", 4 | 8), None);
        assert_eq!(find_all("Menlo-BoldItalic", "bold", 1 | 4 | 8), None);
        assert_eq!(find_all("abcabc", "bc", 0), Some(1));
        assert_eq!(find_all("abcabc", "bc", 4), Some(4));
        assert_eq!(find_all("abc", "ab", 8), Some(0));
        // Case folding is not limited to ASCII.
        assert_eq!(find_all("ÉCOLE", "école", 1), Some(0));
    }

    #[test]
    fn compares_numerically() {
        use std::cmp::Ordering;
        assert_eq!(
            super::compare_with(&u("file10"), &u("file9"), 0),
            Ordering::Less
        );
        assert_eq!(
            super::compare_with(&u("file10"), &u("file9"), 64),
            Ordering::Greater
        );
        assert_eq!(
            super::compare_with(&u("Straße"), &u("STRASSE"), 0),
            Ordering::Greater
        );
    }

    #[test]
    fn folding_drops_case_diacritics_and_width() {
        assert_eq!(folded("Émile Ŝłoń", 1 | 128), "emile słon");
        assert_eq!(folded("Cafe\u{301}", 128), "Cafe");
        assert_eq!(folded("\u{FF21}b", 256), "Ab");
        assert_eq!(folded("Émile", 0), "Émile");
    }

    #[test]
    fn utf32_round_trips() {
        let s = "图标 Icon";
        for e in [super::UTF32, super::UTF32_LE, super::UTF32_BE] {
            let b = super::encode(s, e, false).unwrap();
            assert_eq!(super::decode(&b, e).as_deref(), Some(s));
        }
        // Skia's UTF-32LE code points, without a byte order mark.
        assert_eq!(
            super::decode(&[0xfe, 0x56, 0, 0], super::UTF32_LE).as_deref(),
            Some("图")
        );
    }

    #[test]
    fn composed_range_at_the_end_is_empty() {
        let u: Vec<u16> = "c".encode_utf16().collect();
        assert_eq!(super::composed_range(&u, 1, 0), (1, 0));
        assert_eq!(super::composed_range(&u, 0, 0), (0, 1));
        assert_eq!(super::composed_range(&[], 0, 0), (0, 0));
        let e: Vec<u16> = "a😀".encode_utf16().collect();
        assert_eq!(super::composed_range(&e, 2, 0), (1, 2));
    }

    use super::*;

    #[test]
    fn anchored_replacements() {
        let u = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        let r = |hay: &str, t: &str, opts: u64| {
            let h = u(hay);
            let (out, n) = replace_units(&h, &u(t), &u(""), opts, 0, h.len());
            (String::from_utf16(&out).unwrap(), n)
        };
        // Firefox's base domain: the public suffix off the end.
        assert_eq!(
            r("example.com", "com", BACKWARDS | ANCHORED),
            ("example.".into(), 1)
        );
        assert_eq!(
            r("com.example.com", "com", BACKWARDS | ANCHORED),
            ("com.example.".into(), 1)
        );
        assert_eq!(
            r("example.org", "com", BACKWARDS | ANCHORED),
            ("example.org".into(), 0)
        );
        assert_eq!(
            r("com.example.com", "com", ANCHORED),
            (".example.com".into(), 1)
        );
        assert_eq!(r("a.b.a", "a", 0), (".b.".into(), 2));
    }

    #[test]
    fn paths() {
        assert_eq!(path_extension("/a/b.tar.gz"), "gz");
        assert_eq!(path_extension("/a/.hidden"), "");
        assert_eq!(last_path_component("/a/b/"), "b");
        assert_eq!(last_path_component("/"), "/");
        assert_eq!(deleting_last_path_component("/a/b"), "/a");
        assert_eq!(deleting_last_path_component("/a"), "/");
        assert_eq!(deleting_last_path_component("a"), "");
        assert_eq!(deleting_path_extension("/a/b.js"), "/a/b");
        assert_eq!(appending_path_component("/a/", "b"), "/a/b");
        assert_eq!(appending_path_component("", "b"), "b");
        assert_eq!(appending_path_component("/", "b"), "/b");
        assert_eq!(standardized("/a/./b/../c"), "/a/c");
        assert_eq!(path_components("/a/b"), vec!["/", "a", "b"]);
    }

    #[test]
    fn numbers_and_compare() {
        assert_eq!(integer_value("  42abc"), 42);
        assert_eq!(integer_value("-7.9"), -7);
        assert_eq!(double_value("3.5e2x"), 350.0);
        assert!(bool_value("YES"));
        assert!(bool_value("007"));
        assert!(!bool_value("no"));
        let u = |s: &str| s.encode_utf16().collect::<Vec<_>>();
        use std::cmp::Ordering::*;
        assert_eq!(compare_with(&u("a2"), &u("a10"), NUMERIC), Less);
        assert_eq!(compare_with(&u("ABC"), &u("abc"), CASE_INSENSITIVE), Equal);
        assert_eq!(compare_with(&u("b"), &u("a"), 0), Greater);
        assert_eq!(find(&u("hello"), &u("L"), CASE_INSENSITIVE, 0, 5), Some(2));
        assert_eq!(find(&u("hello"), &u("l"), BACKWARDS, 0, 5), Some(3));
        let (out, n) = replace_units(&u("a.b.c"), &u("."), &u("/"), 0, 0, 5);
        assert_eq!((from_units(&out).as_str(), n), ("a/b/c", 2));
    }

    #[test]
    fn character_set_algebra() {
        let digits = CharSet {
            kind: SetKind::Builtin(|c| c.is_ascii_digit()),
            inverted: false,
        };
        // URL-allowed characters plus braces, less the ampersand, as
        // OpenSearch templates build theirs.
        let mut amp = chars_in("&");
        amp.inverted = true;
        let set = intersection(
            union(union(digits, chars_in("{}")), range_set(0x61, 3)),
            amp,
        );
        for c in ['5', '{', '}', 'a', 'c'] {
            assert!(set.contains(c), "{c}");
        }
        for c in ['&', 'd', ' '] {
            assert!(!set.contains(c), "{c}");
        }
        let mut inverted = set.clone();
        inverted.inverted = true;
        assert!(inverted.contains('&') && !inverted.contains('5'));
    }

    #[test]
    fn encodings() {
        assert_eq!(decode(&[0xff, 0xfe, b'h', 0], UTF16).as_deref(), Some("h"));
        assert_eq!(encode("é", ASCII, false), None);
        assert_eq!(encode("é", LATIN1, false), Some(vec![0xe9]));
        assert_eq!(remove_percent_encoding("a%20b").as_deref(), Some("a b"));
        assert_eq!(remove_percent_encoding("%zz"), None);
    }
}
