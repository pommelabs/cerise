//! libSystem's `uuid_*` functions (`<uuid/uuid.h>`), on 16-byte `uuid_t`s.

use cerise_abi::{HostFn, Machine, Result};

use super::{ret, ret_i};
use crate::mem;

fn read(p: u64) -> [u8; 16] {
    let mut u = [0u8; 16];
    for (i, b) in u.iter_mut().enumerate() {
        // SAFETY: the caller passes a `uuid_t`.
        *b = unsafe { mem::read::<u8>(p + i as u64) };
    }
    u
}

fn write(p: u64, u: &[u8; 16]) {
    for (i, &b) in u.iter().enumerate() {
        // SAFETY: the caller passes a `uuid_t`.
        unsafe { mem::write::<u8>(p + i as u64, b) };
    }
}

/// A version 4 (random) UUID with the RFC 4122 variant.
fn random_uuid() -> [u8; 16] {
    let (a, b) = (super::process::random(), super::process::random());
    let mut u = [0u8; 16];
    u[..8].copy_from_slice(&a.to_le_bytes());
    u[8..].copy_from_slice(&b.to_le_bytes());
    u[6] = (u[6] & 0x0f) | 0x40;
    u[8] = (u[8] & 0x3f) | 0x80;
    u
}

fn format(u: &[u8; 16], upper: bool) -> String {
    let mut s = String::with_capacity(36);
    for (i, b) in u.iter().enumerate() {
        if matches!(i, 4 | 6 | 8 | 10) {
            s.push('-');
        }
        if upper {
            s.push_str(&format!("{b:02X}"));
        } else {
            s.push_str(&format!("{b:02x}"));
        }
    }
    s
}

fn parse(s: &str) -> Option<[u8; 16]> {
    let b = s.as_bytes();
    if b.len() != 36 || [8, 13, 18, 23].iter().any(|&i| b[i] != b'-') {
        return None;
    }
    let hex: String = s.chars().filter(|&c| c != '-').collect();
    let mut u = [0u8; 16];
    for (i, out) in u.iter_mut().enumerate() {
        *out = u8::from_str_radix(hex.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    Some(u)
}

fn unparse(m: &mut dyn Machine, upper: bool) -> Result<()> {
    let (u, out) = (read(m.x(0)), m.x(1));
    let s = format(&u, upper);
    for (i, b) in s.bytes().chain(std::iter::once(0)).enumerate() {
        // SAFETY: a `uuid_string_t` (37 bytes).
        unsafe { mem::write::<u8>(out + i as u64, b) };
    }
    Ok(())
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_uuid_generate_random", |m| {
            write(m.x(0), &random_uuid());
            Ok(())
        }),
        // iOS has no time-based UUIDs to give apps: these are random too.
        ("_uuid_generate", |m| {
            write(m.x(0), &random_uuid());
            Ok(())
        }),
        ("_uuid_generate_time", |m| {
            write(m.x(0), &random_uuid());
            Ok(())
        }),
        ("_uuid_clear", |m| {
            write(m.x(0), &[0; 16]);
            Ok(())
        }),
        ("_uuid_copy", |m| {
            let u = read(m.x(1));
            write(m.x(0), &u);
            Ok(())
        }),
        ("_uuid_is_null", |m| {
            let v = read(m.x(0)) == [0; 16];
            ret(m, v as u64)
        }),
        ("_uuid_compare", |m| {
            let (a, b) = (read(m.x(0)), read(m.x(1)));
            ret_i(m, a.cmp(&b) as i64)
        }),
        ("_uuid_unparse", |m| unparse(m, true)),
        ("_uuid_unparse_upper", |m| unparse(m, true)),
        ("_uuid_unparse_lower", |m| unparse(m, false)),
        ("_uuid_parse", |m| {
            // SAFETY: a C string.
            let s = unsafe { mem::cstr(m.x(0)) };
            match parse(&s) {
                Some(u) => {
                    write(m.x(1), &u);
                    ret(m, 0)
                }
                None => ret_i(m, -1),
            }
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_and_parses() {
        let u = random_uuid();
        assert_eq!(u[6] >> 4, 4);
        assert_eq!(u[8] >> 6, 2);
        let s = format(&u, false);
        assert_eq!(s.len(), 36);
        assert_eq!(parse(&s), Some(u));
        assert_eq!(parse(&format(&u, true)), Some(u));
        assert_eq!(parse("not-a-uuid"), None);
    }
}
