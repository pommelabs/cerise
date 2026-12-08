//! `iconv`: character set conversion between Unicode encodings and the
//! single-byte Latin ones, which is what libVLC asks for (metadata tags in
//! Latin-1 or UTF-16 to UTF-8). A conversion decodes whole characters from
//! the input and encodes them into the output, stopping as `iconv(3)`
//! does at a full output buffer (E2BIG), a truncated character at the end
//! of the input (EINVAL) or a character the target can't hold (EILSEQ).

use cerise_abi::{HostFn, Machine, Result};

use super::process::set_errno;
use super::ret;
use crate::mem;

const EILSEQ: u64 = 92;
const EINVAL: u64 = 22;
const E2BIG: u64 = 7;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Charset {
    Utf8,
    Utf16Le,
    Utf16Be,
    /// UTF-16 with a byte order mark: big-endian unless the mark says
    /// otherwise, as glibc and libiconv read it.
    Utf16,
    Utf32Le,
    Utf32Be,
    Utf32,
    Ascii,
    Latin1,
    Cp1252,
}

fn charset(name: &str) -> Option<Charset> {
    let n: String = name
        .split("//")
        .next()
        .unwrap_or("")
        .chars()
        .filter(|c| *c != '-' && *c != '_')
        .collect::<String>()
        .to_ascii_uppercase();
    Some(match n.as_str() {
        "UTF8" => Charset::Utf8,
        "UTF16LE" => Charset::Utf16Le,
        "UTF16BE" | "UCS2BE" => Charset::Utf16Be,
        "UTF16" | "UCS2" => Charset::Utf16,
        "UTF32LE" | "UCS4LE" => Charset::Utf32Le,
        "UTF32BE" | "UCS4BE" => Charset::Utf32Be,
        // wchar_t is 32-bit little-endian on iOS.
        "UTF32" | "UCS4" | "WCHART" => Charset::Utf32,
        "ASCII" | "USASCII" | "ANSIX3.41968" | "646" => Charset::Ascii,
        "ISO88591" | "LATIN1" | "L1" | "ISO885915" => Charset::Latin1,
        "CP1252" | "WINDOWS1252" | "MS1252" => Charset::Cp1252,
        _ => return None,
    })
}

/// The characters CP1252 has at 0x80..0xA0, where Latin-1 has controls.
const CP1252_HIGH: [u32; 32] = [
    0x20ac, 0xfffd, 0x201a, 0x0192, 0x201e, 0x2026, 0x2020, 0x2021, 0x02c6, 0x2030, 0x0160, 0x2039,
    0x0152, 0xfffd, 0x017d, 0xfffd, 0xfffd, 0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2013, 0x2014,
    0x02dc, 0x2122, 0x0161, 0x203a, 0x0153, 0xfffd, 0x017e, 0x0178,
];

enum Decoded {
    Char(char, usize),
    /// The input ends inside a character.
    Truncated,
    Invalid,
}

fn decode(cs: Charset, b: &[u8], big: bool) -> Decoded {
    use Decoded::*;
    let need = |n: usize| b.len() >= n;
    let ch = |u: u32, n: usize| char::from_u32(u).map_or(Invalid, |c| Char(c, n));
    match cs {
        Charset::Utf8 => {
            let n = match b[0] {
                0x00..=0x7f => 1,
                0xc2..=0xdf => 2,
                0xe0..=0xef => 3,
                0xf0..=0xf4 => 4,
                _ => return Invalid,
            };
            if !need(n) {
                return Truncated;
            }
            match std::str::from_utf8(&b[..n]) {
                Ok(s) => Char(s.chars().next().unwrap(), n),
                Err(_) => Invalid,
            }
        }
        Charset::Utf16Le | Charset::Utf16Be | Charset::Utf16 => {
            let be = cs == Charset::Utf16Be || (cs == Charset::Utf16 && big);
            let unit = |i: usize| {
                let p = [b[i], b[i + 1]];
                u32::from(if be {
                    u16::from_be_bytes(p)
                } else {
                    u16::from_le_bytes(p)
                })
            };
            if !need(2) {
                return Truncated;
            }
            let u = unit(0);
            if (0xd800..0xdc00).contains(&u) {
                if !need(4) {
                    return Truncated;
                }
                let lo = unit(2);
                if !(0xdc00..0xe000).contains(&lo) {
                    return Invalid;
                }
                ch(0x10000 + ((u - 0xd800) << 10) + (lo - 0xdc00), 4)
            } else {
                ch(u, 2)
            }
        }
        Charset::Utf32Le | Charset::Utf32Be | Charset::Utf32 => {
            if !need(4) {
                return Truncated;
            }
            let p = [b[0], b[1], b[2], b[3]];
            let be = cs == Charset::Utf32Be || (cs == Charset::Utf32 && big);
            ch(
                if be {
                    u32::from_be_bytes(p)
                } else {
                    u32::from_le_bytes(p)
                },
                4,
            )
        }
        Charset::Ascii => {
            if b[0] < 0x80 {
                Char(b[0] as char, 1)
            } else {
                Invalid
            }
        }
        Charset::Latin1 => Char(b[0] as char, 1),
        Charset::Cp1252 => match b[0] {
            0x80..=0x9f => ch(CP1252_HIGH[(b[0] - 0x80) as usize], 1),
            x => Char(x as char, 1),
        },
    }
}

fn encode(cs: Charset, c: char, out: &mut Vec<u8>) -> bool {
    let u = c as u32;
    match cs {
        Charset::Utf8 => {
            let mut buf = [0u8; 4];
            out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
        }
        Charset::Utf16Le | Charset::Utf16Be | Charset::Utf16 => {
            let mut buf = [0u16; 2];
            for unit in c.encode_utf16(&mut buf) {
                if cs == Charset::Utf16Le {
                    out.extend_from_slice(&unit.to_le_bytes());
                } else {
                    out.extend_from_slice(&unit.to_be_bytes());
                }
            }
        }
        Charset::Utf32Le | Charset::Utf32 => out.extend_from_slice(&u.to_le_bytes()),
        Charset::Utf32Be => out.extend_from_slice(&u.to_be_bytes()),
        Charset::Ascii if u < 0x80 => out.push(u as u8),
        Charset::Latin1 if u < 0x100 => out.push(u as u8),
        Charset::Cp1252 => {
            if let Some(i) = CP1252_HIGH.iter().position(|&x| x == u && x != 0xfffd) {
                out.push(0x80 + i as u8);
            } else if u < 0x100 && !(0x80..0xa0).contains(&u) {
                out.push(u as u8);
            } else {
                return false;
            }
        }
        _ => return false,
    }
    true
}

/// An open conversion: target, source, and for UTF-16 and UTF-32 input,
/// whether the byte order mark said big-endian.
struct Conv {
    to: Charset,
    from: Charset,
    big: bool,
    seen_bom: bool,
}

crate::process_local! {
    static CONVS: std::sync::Mutex<std::collections::HashMap<u64, Conv>> =
        std::sync::Mutex::new(std::collections::HashMap::new());
}

fn iconv_open(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: two C strings.
    let (to, from) = unsafe { (mem::cstr(m.x(0)), mem::cstr(m.x(1))) };
    let (Some(to), Some(from)) = (charset(&to), charset(&from)) else {
        set_errno(EINVAL);
        return ret(m, u64::MAX);
    };
    let handle = mem::alloc(8);
    // Without a byte order mark, UTF-16 and UTF-32 are big-endian.
    let big = true;
    CONVS.with(|c| {
        c.lock().unwrap().insert(
            handle,
            Conv {
                to,
                from,
                big,
                seen_bom: false,
            },
        )
    });
    ret(m, handle)
}

fn iconv(m: &mut dyn Machine) -> Result<()> {
    let (cd, inbuf, inleft, outbuf, outleft) = (m.x(0), m.x(1), m.x(2), m.x(3), m.x(4));
    let Some((to, from, mut big, mut seen_bom)) = CONVS.with(|c| {
        c.lock()
            .unwrap()
            .get(&cd)
            .map(|c| (c.to, c.from, c.big, c.seen_bom))
    }) else {
        set_errno(9);
        return ret(m, u64::MAX);
    };
    // A null input resets the state (nothing to flush for these charsets).
    // SAFETY: the caller's pointers to a buffer pointer and its length.
    if inbuf == 0 || unsafe { mem::read::<u64>(inbuf) } == 0 {
        CONVS.with(|c| {
            if let Some(c) = c.lock().unwrap().get_mut(&cd) {
                c.seen_bom = false;
            }
        });
        return ret(m, 0);
    }
    // SAFETY: as above.
    let (inp, mut in_n, outp, out_n) = unsafe {
        (
            mem::read::<u64>(inbuf),
            mem::read::<u64>(inleft) as usize,
            mem::read::<u64>(outbuf),
            mem::read::<u64>(outleft) as usize,
        )
    };
    // SAFETY: `in_n` readable bytes at `inp`.
    let input = unsafe { std::slice::from_raw_parts(inp as *const u8, in_n) };
    let mut pos = 0;
    let mut written = 0usize;
    let mut out = Vec::new();
    let mut err = 0;
    // A byte order mark at the start of UTF-16 or UTF-32 input picks the
    // order and isn't copied.
    if !seen_bom && matches!(from, Charset::Utf16 | Charset::Utf32) {
        let n = if from == Charset::Utf16 { 2 } else { 4 };
        if input.len() >= n {
            let le = if n == 2 {
                &[0xff, 0xfe][..]
            } else {
                &[0xff, 0xfe, 0, 0][..]
            };
            let be = if n == 2 {
                &[0xfe, 0xff][..]
            } else {
                &[0, 0, 0xfe, 0xff][..]
            };
            if &input[..n] == le {
                big = false;
                pos = n;
            } else if &input[..n] == be {
                big = true;
                pos = n;
            }
            seen_bom = true;
        }
    }
    while pos < input.len() {
        match decode(from, &input[pos..], big) {
            Decoded::Char(c, n) => {
                let before = out.len();
                if !encode(to, c, &mut out) {
                    err = EILSEQ;
                    break;
                }
                if written + (out.len() - before) > out_n {
                    out.truncate(before);
                    err = E2BIG;
                    break;
                }
                written += out.len() - before;
                pos += n;
            }
            Decoded::Truncated => {
                err = EINVAL;
                break;
            }
            Decoded::Invalid => {
                err = EILSEQ;
                break;
            }
        }
    }
    in_n -= pos;
    // SAFETY: the output buffer holds `out_n >= written` bytes; the
    // caller's pointers are written back.
    unsafe {
        std::ptr::copy_nonoverlapping(out.as_ptr(), outp as *mut u8, written);
        mem::write(inbuf, inp + pos as u64);
        mem::write(inleft, in_n as u64);
        mem::write(outbuf, outp + written as u64);
        mem::write(outleft, (out_n - written) as u64);
    }
    CONVS.with(|c| {
        if let Some(c) = c.lock().unwrap().get_mut(&cd) {
            c.big = big;
            c.seen_bom = seen_bom;
        }
    });
    if err != 0 {
        set_errno(err);
        return ret(m, u64::MAX);
    }
    ret(m, 0)
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_iconv_open", iconv_open),
        ("_iconv", iconv),
        ("_iconv_close", |m| {
            let cd = m.x(0);
            if CONVS.with(|c| c.lock().unwrap().remove(&cd)).is_some() {
                mem::free(cd);
            }
            ret(m, 0)
        }),
        ("_libiconv_open", iconv_open),
        ("_libiconv", iconv),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_matched_loosely() {
        assert_eq!(charset("utf-8"), Some(Charset::Utf8));
        assert_eq!(charset("UTF-16LE"), Some(Charset::Utf16Le));
        assert_eq!(charset("ISO-8859-1//TRANSLIT"), Some(Charset::Latin1));
        assert_eq!(charset("EBCDIC"), None);
    }

    #[test]
    fn latin1_and_utf16_decode_to_the_same_text() {
        let mut out = Vec::new();
        for b in [0x43u8, 0xe9] {
            if let Decoded::Char(c, _) = decode(Charset::Latin1, &[b], false) {
                encode(Charset::Utf8, c, &mut out);
            }
        }
        assert_eq!(out, "Cé".as_bytes());
        assert!(matches!(
            decode(Charset::Utf16Le, &[0x3d, 0xd8, 0x00], false),
            Decoded::Truncated
        ));
    }
}
