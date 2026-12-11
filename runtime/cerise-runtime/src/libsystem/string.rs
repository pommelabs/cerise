//! `<string.h>`, `<strings.h>`, `<ctype.h>`, `<wchar.h>`, `<locale.h>`
//! and the `strto*` family. Locales are always "C": one byte per
//! character, ASCII classes, `.` as the decimal point.

use cerise_abi::{HostFn, Machine, Result};

use super::format::{c_bytes, parse_float, parse_int};
use super::{process::set_errno, ret, ret_i};
use crate::mem;

const ERANGE: u64 = 34;
const EILSEQ: u64 = 92;

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_memchr", memchr),
        ("_memcmp", memcmp),
        ("_bcmp", memcmp),
        ("_memcpy", memmove),
        ("___memcpy_chk", memmove),
        ("___memmove_chk", memmove),
        ("_memset_pattern4", |m| memset_pattern(m, 4)),
        ("_memset_pattern8", |m| memset_pattern(m, 8)),
        ("_memset_pattern16", |m| memset_pattern(m, 16)),
        ("_strcasecmp", |m| strcasecmp(m, usize::MAX)),
        ("_strncasecmp", |m| {
            let n = m.x(2) as usize;
            strcasecmp(m, n)
        }),
        ("_strncat", strncat),
        ("_qsort", qsort),
        ("_lldiv", lldiv),
        ("_ldiv", lldiv),
        ("___udivti3", |m| {
            let (a, b) = (u128_args(m, 0), u128_args(m, 2));
            ret_u128(m, a.checked_div(b).unwrap_or(0))
        }),
        ("___umodti3", |m| {
            let (a, b) = (u128_args(m, 0), u128_args(m, 2));
            ret_u128(m, a.checked_rem(b).unwrap_or(0))
        }),
        ("___divti3", |m| {
            let (a, b) = (u128_args(m, 0) as i128, u128_args(m, 2) as i128);
            ret_u128(m, a.checked_div(b).unwrap_or(0) as u128)
        }),
        ("___modti3", |m| {
            let (a, b) = (u128_args(m, 0) as i128, u128_args(m, 2) as i128);
            ret_u128(m, a.checked_rem(b).unwrap_or(0) as u128)
        }),
        ("_memmove", memmove),
        ("_memset", memset),
        // The `_chk` forms take the destination's size last; the compiler
        // has already checked what it could.
        ("___memset_chk", memset),
        ("___strcpy_chk", strcpy),
        ("___strcat_chk", strcat),
        ("___strlcpy_chk", strlcpy),
        ("___strlcat_chk", strlcat),
        ("___strncpy_chk", strncpy),
        ("___strncat_chk", |m| {
            let (d, s, n) = (m.x(0), m.x(1), m.x(2) as usize);
            let end = d + len(d) as u64;
            // SAFETY: `d` has room for its string, `n` more bytes and a NUL.
            unsafe {
                let bytes = c_bytes(s, Some(n));
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), end as *mut u8, bytes.len());
                mem::write(end + bytes.len() as u64, 0u8);
            }
            ret(m, d)
        }),
        ("_strlcat", strlcat),
        ("_strpbrk", |m| {
            let (s, set) = (m.x(0), m.x(1));
            // SAFETY: two C strings.
            let (bytes, set) = unsafe { (c_bytes(s, None), c_bytes(set, None)) };
            let at = bytes.iter().position(|b| set.contains(b));
            ret(m, at.map_or(0, |i| s + i as u64))
        }),
        ("_strnstr", |m| {
            let (s, find, n) = (m.x(0), m.x(1), m.x(2) as usize);
            // SAFETY: C strings; `s` is read up to `n` bytes.
            let (hay, needle) = unsafe { (c_bytes(s, Some(n)), c_bytes(find, None)) };
            if needle.is_empty() {
                return ret(m, s);
            }
            let at = hay
                .windows(needle.len())
                .position(|w| w == needle.as_slice());
            ret(m, at.map_or(0, |i| s + i as u64))
        }),
        ("_memset_s", memset_s),
        ("_bzero", bzero),
        ("___bzero", bzero),
        ("_strlen", strlen),
        ("_strnlen", strnlen),
        ("_strcmp", strcmp),
        ("_strncmp", strncmp),
        ("_strcoll", strcmp),
        ("_strcoll_l", strcmp),
        ("_strxfrm", strxfrm),
        ("_strxfrm_l", strxfrm),
        ("_strchr", strchr),
        ("_strrchr", strrchr),
        ("_strstr", strstr),
        ("_strdup", strdup),
        ("_strndup", strndup),
        ("_strcpy", strcpy),
        ("_strncpy", strncpy),
        ("_strlcpy", strlcpy),
        ("_strcat", strcat),
        ("_wcslen", wcslen),
        ("_wmemchr", wmemchr),
        ("_wmemcmp", wmemcmp),
        // ctype
        ("_isalnum", |m| class(m, |c| c.is_ascii_alphanumeric())),
        ("_isalpha", |m| class(m, |c| c.is_ascii_alphabetic())),
        ("_isdigit", |m| class(m, |c| c.is_ascii_digit())),
        ("_isdigit_l", |m| class(m, |c| c.is_ascii_digit())),
        ("_isxdigit", |m| class(m, |c| c.is_ascii_hexdigit())),
        ("_isxdigit_l", |m| class(m, |c| c.is_ascii_hexdigit())),
        ("_isspace", |m| class(m, |c| is_space(c as u32))),
        ("_isupper", |m| class(m, |c| c.is_ascii_uppercase())),
        ("_islower", |m| class(m, |c| c.is_ascii_lowercase())),
        ("_isprint", |m| class(m, |c| (0x20..0x7f).contains(&c))),
        ("_ispunct", |m| class(m, |c| c.is_ascii_punctuation())),
        ("_tolower", tolower),
        ("_tolower_l", tolower),
        ("___tolower", tolower),
        ("_toupper", toupper),
        ("_toupper_l", toupper),
        ("___toupper", toupper),
        ("___maskrune", maskrune),
        ("___maskrune_l", maskrune),
        // wide ctype
        ("_iswalpha_l", |m| wclass(m, char::is_alphabetic)),
        ("_iswblank_l", |m| wclass(m, |c| c == ' ' || c == '\t')),
        ("_iswcntrl_l", |m| wclass(m, char::is_control)),
        ("_iswdigit_l", |m| wclass(m, |c| c.is_ascii_digit())),
        ("_iswlower_l", |m| wclass(m, char::is_lowercase)),
        ("_iswupper_l", |m| wclass(m, char::is_uppercase)),
        ("_iswspace_l", |m| wclass(m, |c| is_space(c as u32))),
        ("_iswxdigit_l", |m| wclass(m, |c| c.is_ascii_hexdigit())),
        ("_iswprint_l", |m| wclass(m, |c| !c.is_control())),
        ("_iswpunct_l", |m| wclass(m, |c| c.is_ascii_punctuation())),
        ("_iswctype_l", iswctype),
        ("_towlower_l", towlower),
        ("_towupper_l", towupper),
        // multibyte, in the C locale
        ("____mb_cur_max", one),
        ("____mb_cur_max_l", one),
        ("_btowc_l", btowc),
        ("_wctob_l", wctob),
        ("_mbrtowc_l", mbrtowc),
        ("_mbrtowc", mbrtowc),
        ("_mbrlen", mbrlen),
        ("_wcrtomb", wcrtomb),
        ("_mbtowc_l", mbtowc),
        ("_mbrlen_l", mbrlen),
        ("_wcrtomb_l", wcrtomb),
        // locales
        ("_setlocale", setlocale),
        ("_newlocale", newlocale),
        ("_duplocale", newlocale),
        ("_uselocale", newlocale),
        ("_freelocale", zero),
        ("_localeconv", localeconv),
        ("_localeconv_l", localeconv),
        // numbers
        ("_strtol", strtol),
        ("_wcstol", wcstol),
        ("_wcstoll", wcstol),
        ("_wcstoul", wcstoul),
        ("_wcstoull", wcstoul),
        ("_strtol_l", strtol),
        ("_strtoll", strtol),
        ("_strtoll_l", strtol),
        ("_strtoul", strtoul),
        ("_strtoul_l", strtoul),
        ("_strtoull", strtoul),
        ("_strtoull_l", strtoul),
        ("_strtod", strtod),
        ("_strtod_l", strtod),
        ("_strtold", strtod),
        ("_strtold_l", strtod),
        ("_strtof", strtof),
        ("_strtof_l", strtof),
        ("_atoi", atoi),
        ("_atol", atoi),
        ("_atoll", atoi),
        ("_atof", atof),
    ]
}

pub(super) fn data() -> Vec<(&'static str, u64)> {
    let locale = rune_locale();
    vec![
        ("__DefaultRuneLocale", locale),
        // `int __mb_cur_max`: one byte per character in the C locale.
        ("___mb_cur_max", {
            let p = mem::leak(4);
            // SAFETY: fresh 4-byte allocation.
            unsafe { mem::write(p, 1i32) };
            p
        }),
        ("__CurrentRuneLocale", {
            let p = mem::leak(8);
            // SAFETY: fresh 8-byte allocation.
            unsafe { mem::write(p, locale) };
            p
        }),
    ]
}

fn zero(m: &mut dyn Machine) -> Result<()> {
    ret(m, 0)
}

fn one(m: &mut dyn Machine) -> Result<()> {
    ret(m, 1)
}

fn len(p: u64) -> usize {
    // SAFETY: callers pass C strings.
    unsafe { std::ffi::CStr::from_ptr(p as *const std::ffi::c_char) }
        .to_bytes()
        .len()
}

/// # Safety
/// `[p, p + n)` must be readable.
unsafe fn slice<'a>(p: u64, n: usize) -> &'a [u8] {
    if n == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(p as *const u8, n)
    }
}

fn memchr(m: &mut dyn Machine) -> Result<()> {
    let (p, c, n) = (m.x(0), m.x(1) as u8, m.x(2) as usize);
    // SAFETY: the caller passes `n` readable bytes.
    let found = unsafe { slice(p, n) }.iter().position(|&b| b == c);
    ret(m, found.map_or(0, |i| p + i as u64))
}

fn memcmp(m: &mut dyn Machine) -> Result<()> {
    let (a, b, n) = (m.x(0), m.x(1), m.x(2) as usize);
    // SAFETY: the caller passes `n` readable bytes at each.
    let (a, b) = unsafe { (slice(a, n), slice(b, n)) };
    let r = a
        .iter()
        .zip(b)
        .find(|(x, y)| x != y)
        .map_or(0, |(x, y)| *x as i64 - *y as i64);
    ret_i(m, r)
}

fn memmove(m: &mut dyn Machine) -> Result<()> {
    let (d, s, n) = (m.x(0), m.x(1), m.x(2) as usize);
    // SAFETY: the caller passes `n` valid bytes at each.
    unsafe { std::ptr::copy(s as *const u8, d as *mut u8, n) };
    ret(m, d)
}

fn memset(m: &mut dyn Machine) -> Result<()> {
    let (d, c, n) = (m.x(0), m.x(1) as u8, m.x(2) as usize);
    // SAFETY: the caller passes `n` writable bytes.
    unsafe { std::ptr::write_bytes(d as *mut u8, c, n) };
    ret(m, d)
}

/// `memset_s(dest, destsz, c, n)`: like memset, but never past `destsz`.
fn memset_s(m: &mut dyn Machine) -> Result<()> {
    let (d, size, c, n) = (m.x(0), m.x(1) as usize, m.x(2) as u8, m.x(3) as usize);
    if d == 0 {
        return ret(m, 22); // EINVAL
    }
    // SAFETY: the caller passes `size` writable bytes.
    unsafe { std::ptr::write_bytes(d as *mut u8, c, n.min(size)) };
    ret(m, if n > size { 84 } else { 0 }) // EOVERFLOW
}

fn bzero(m: &mut dyn Machine) -> Result<()> {
    let (d, n) = (m.x(0), m.x(1) as usize);
    // SAFETY: the caller passes `n` writable bytes.
    unsafe { std::ptr::write_bytes(d as *mut u8, 0, n) };
    Ok(())
}

fn strlen(m: &mut dyn Machine) -> Result<()> {
    let n = len(m.x(0));
    ret(m, n as u64)
}

fn strnlen(m: &mut dyn Machine) -> Result<()> {
    let (p, max) = (m.x(0), m.x(1) as usize);
    // SAFETY: reads stop at the terminator or `max`.
    let n = unsafe { c_bytes(p, Some(max)) }.len();
    ret(m, n as u64)
}

fn compare(a: u64, b: u64, limit: Option<usize>) -> i64 {
    let mut i = 0u64;
    loop {
        if limit.is_some_and(|n| i as usize >= n) {
            return 0;
        }
        // SAFETY: both are C strings; reads stop at the first terminator.
        let (x, y): (u8, u8) = unsafe { (mem::read(a + i), mem::read(b + i)) };
        if x != y || x == 0 {
            return x as i64 - y as i64;
        }
        i += 1;
    }
}

fn strcmp(m: &mut dyn Machine) -> Result<()> {
    let r = compare(m.x(0), m.x(1), None);
    ret_i(m, r)
}

fn strncmp(m: &mut dyn Machine) -> Result<()> {
    let r = compare(m.x(0), m.x(1), Some(m.x(2) as usize));
    ret_i(m, r)
}

fn strxfrm(m: &mut dyn Machine) -> Result<()> {
    let (d, s, n) = (m.x(0), m.x(1), m.x(2) as usize);
    let l = len(s);
    if l < n {
        // SAFETY: `d` has room for `n` bytes and the source fits with its NUL.
        unsafe { std::ptr::copy_nonoverlapping(s as *const u8, d as *mut u8, l + 1) };
    }
    ret(m, l as u64)
}

fn strchr(m: &mut dyn Machine) -> Result<()> {
    let (p, c) = (m.x(0), m.x(1) as u8);
    let l = len(p);
    // SAFETY: the string and its terminator are readable.
    let found = unsafe { slice(p, l + 1) }.iter().position(|&b| b == c);
    ret(m, found.map_or(0, |i| p + i as u64))
}

fn strrchr(m: &mut dyn Machine) -> Result<()> {
    let (p, c) = (m.x(0), m.x(1) as u8);
    let l = len(p);
    // SAFETY: as in strchr.
    let found = unsafe { slice(p, l + 1) }.iter().rposition(|&b| b == c);
    ret(m, found.map_or(0, |i| p + i as u64))
}

fn strstr(m: &mut dyn Machine) -> Result<()> {
    let (h, n) = (m.x(0), m.x(1));
    // SAFETY: both are C strings.
    let (hay, needle) = unsafe { (slice(h, len(h)), slice(n, len(n))) };
    let found = if needle.is_empty() {
        Some(0)
    } else {
        hay.windows(needle.len()).position(|w| w == needle)
    };
    ret(m, found.map_or(0, |i| h + i as u64))
}

fn dup(p: u64, limit: Option<usize>) -> u64 {
    // SAFETY: a C string, read up to `limit`.
    let bytes = unsafe { c_bytes(p, limit) };
    let out = mem::alloc(bytes.len() + 1);
    // SAFETY: `out` has room for the bytes and the (zeroed) terminator.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out as *mut u8, bytes.len()) };
    out
}

fn strdup(m: &mut dyn Machine) -> Result<()> {
    let p = dup(m.x(0), None);
    ret(m, p)
}

fn strndup(m: &mut dyn Machine) -> Result<()> {
    let p = dup(m.x(0), Some(m.x(1) as usize));
    ret(m, p)
}

fn strcpy(m: &mut dyn Machine) -> Result<()> {
    let (d, s) = (m.x(0), m.x(1));
    // SAFETY: `d` has room for the string and its terminator.
    unsafe { std::ptr::copy(s as *const u8, d as *mut u8, len(s) + 1) };
    ret(m, d)
}

fn strncpy(m: &mut dyn Machine) -> Result<()> {
    let (d, s, n) = (m.x(0), m.x(1), m.x(2) as usize);
    // SAFETY: `d` has room for `n` bytes; the source is read up to `n`.
    unsafe {
        let bytes = c_bytes(s, Some(n));
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), d as *mut u8, bytes.len());
        std::ptr::write_bytes((d + bytes.len() as u64) as *mut u8, 0, n - bytes.len());
    }
    ret(m, d)
}

fn strlcpy(m: &mut dyn Machine) -> Result<()> {
    let (d, s, n) = (m.x(0), m.x(1), m.x(2) as usize);
    let l = len(s);
    if n > 0 {
        let c = l.min(n - 1);
        // SAFETY: `d` has room for `n` bytes.
        unsafe {
            std::ptr::copy(s as *const u8, d as *mut u8, c);
            mem::write(d + c as u64, 0u8);
        }
    }
    ret(m, l as u64)
}

/// `strlcat(dst, src, size)`: appends within `size` bytes in all; returns
/// the length it tried to make.
fn strlcat(m: &mut dyn Machine) -> Result<()> {
    let (d, s, n) = (m.x(0), m.x(1), m.x(2) as usize);
    // SAFETY: `d` holds a string within its `n` bytes.
    let dl = unsafe { c_bytes(d, Some(n)) }.len();
    let sl = len(s);
    if dl < n {
        let c = sl.min(n - dl - 1);
        // SAFETY: room for `c` bytes and a NUL after the string.
        unsafe {
            std::ptr::copy(s as *const u8, (d + dl as u64) as *mut u8, c);
            mem::write(d + (dl + c) as u64, 0u8);
        }
    }
    ret(m, (dl + sl) as u64)
}

fn strcat(m: &mut dyn Machine) -> Result<()> {
    let (d, s) = (m.x(0), m.x(1));
    let end = d + len(d) as u64;
    // SAFETY: `d` has room for both strings and a terminator.
    unsafe { std::ptr::copy(s as *const u8, end as *mut u8, len(s) + 1) };
    ret(m, d)
}

fn wcslen(m: &mut dyn Machine) -> Result<()> {
    let p = m.x(0);
    let mut n = 0u64;
    // SAFETY: a NUL-terminated wide string.
    while unsafe { mem::read::<u32>(p + 4 * n) } != 0 {
        n += 1;
    }
    ret(m, n)
}

fn wmemchr(m: &mut dyn Machine) -> Result<()> {
    let (p, c, n) = (m.x(0), m.x(1) as u32, m.x(2));
    // SAFETY: the caller passes `n` readable wide characters.
    let found = (0..n).find(|i| unsafe { mem::read::<u32>(p + 4 * i) } == c);
    ret(m, found.map_or(0, |i| p + 4 * i))
}

fn wmemcmp(m: &mut dyn Machine) -> Result<()> {
    let (a, b, n) = (m.x(0), m.x(1), m.x(2));
    let r = (0..n)
        .map(|i| {
            // SAFETY: the caller passes `n` readable wide characters at each.
            unsafe { (mem::read::<i32>(a + 4 * i), mem::read::<i32>(b + 4 * i)) }
        })
        .find(|(x, y)| x != y)
        .map_or(0, |(x, y)| if x < y { -1 } else { 1 });
    ret_i(m, r)
}

fn is_space(c: u32) -> bool {
    matches!(c, 0x20 | 0x09..=0x0d)
}

fn class(m: &mut dyn Machine, f: fn(u8) -> bool) -> Result<()> {
    let c = m.x(0) as i32;
    let r = (0..128).contains(&c) && f(c as u8);
    ret(m, r as u64)
}

fn wclass(m: &mut dyn Machine, f: fn(char) -> bool) -> Result<()> {
    let r = char::from_u32(m.x(0) as u32).is_some_and(f);
    ret(m, r as u64)
}

fn iswctype(m: &mut dyn Machine) -> Result<()> {
    // int iswctype_l(wint_t wc, wctype_t charclass, locale_t)
    let mask = runetype(m.x(0) as u32) & m.x(1) as u32;
    ret(m, (mask != 0) as u64)
}

fn tolower(m: &mut dyn Machine) -> Result<()> {
    let c = m.x(0) as i32;
    let r = if (b'A' as i32..=b'Z' as i32).contains(&c) {
        c + 32
    } else {
        c
    };
    ret_i(m, r as i64)
}

fn toupper(m: &mut dyn Machine) -> Result<()> {
    let c = m.x(0) as i32;
    let r = if (b'a' as i32..=b'z' as i32).contains(&c) {
        c - 32
    } else {
        c
    };
    ret_i(m, r as i64)
}

fn towlower(m: &mut dyn Machine) -> Result<()> {
    let c = m.x(0) as u32;
    let r = char::from_u32(c).map_or(c, |ch| {
        let mut l = ch.to_lowercase();
        if l.len() == 1 {
            l.next().unwrap() as u32
        } else {
            c
        }
    });
    ret(m, r as u64)
}

fn towupper(m: &mut dyn Machine) -> Result<()> {
    let c = m.x(0) as u32;
    let r = char::from_u32(c).map_or(c, |ch| {
        let mut u = ch.to_uppercase();
        if u.len() == 1 {
            u.next().unwrap() as u32
        } else {
            c
        }
    });
    ret(m, r as u64)
}

const CTYPE_A: u32 = 0x100;
const CTYPE_C: u32 = 0x200;
const CTYPE_D: u32 = 0x400;
const CTYPE_G: u32 = 0x800;
const CTYPE_L: u32 = 0x1000;
const CTYPE_P: u32 = 0x2000;
const CTYPE_S: u32 = 0x4000;
const CTYPE_U: u32 = 0x8000;
const CTYPE_X: u32 = 0x10000;
const CTYPE_B: u32 = 0x20000;
const CTYPE_R: u32 = 0x40000;
const CTYPE_SW1: u32 = 0x4000_0000;

/// The `<ctype.h>` class bits of a character.
fn runetype(c: u32) -> u32 {
    let Some(ch) = char::from_u32(c) else {
        return 0;
    };
    let mut t = 0;
    if ch.is_alphabetic() {
        t |= CTYPE_A;
    }
    if ch.is_control() {
        t |= CTYPE_C;
    }
    if ch.is_ascii_digit() {
        t |= CTYPE_D;
    }
    if ch.is_lowercase() {
        t |= CTYPE_L;
    }
    if ch.is_uppercase() {
        t |= CTYPE_U;
    }
    if ch.is_ascii_hexdigit() {
        t |= CTYPE_X;
    }
    if is_space(c) {
        t |= CTYPE_S;
    }
    if ch == ' ' || ch == '\t' {
        t |= CTYPE_B;
    }
    if ch.is_ascii_punctuation() {
        t |= CTYPE_P;
    }
    if !ch.is_control() {
        t |= CTYPE_R | CTYPE_SW1;
        if ch != ' ' {
            t |= CTYPE_G;
        }
    }
    t
}

fn maskrune(m: &mut dyn Machine) -> Result<()> {
    let r = runetype(m.x(0) as u32) & m.x(1) as u32;
    ret(m, r as u64)
}

/// The C locale's `_RuneLocale`: ASCII classes and case maps.
fn rune_locale() -> u64 {
    const RUNETYPE: u64 = 60;
    const MAPLOWER: u64 = 1084;
    const MAPUPPER: u64 = 2108;
    const SIZE: usize = 3208;
    let p = mem::leak(SIZE);
    // SAFETY: every write is inside the fresh allocation.
    unsafe {
        std::ptr::copy_nonoverlapping(b"RuneMagA".as_ptr(), p as *mut u8, 8);
        std::ptr::copy_nonoverlapping(b"NONE".as_ptr(), (p + 8) as *mut u8, 4);
        mem::write(p + 56, 0xfffd_i32);
        for c in 0..256u32 {
            let ascii = c < 128;
            let t = if ascii { runetype(c) } else { 0 };
            let ch = c as u8;
            let lower = if ascii { ch.to_ascii_lowercase() } else { ch };
            let upper = if ascii { ch.to_ascii_uppercase() } else { ch };
            mem::write(p + RUNETYPE + 4 * c as u64, t);
            mem::write(p + MAPLOWER + 4 * c as u64, lower as i32);
            mem::write(p + MAPUPPER + 4 * c as u64, upper as i32);
        }
    }
    p
}

fn btowc(m: &mut dyn Machine) -> Result<()> {
    let c = m.x(0) as i32;
    let r = if (0..128).contains(&c) {
        c as u32
    } else {
        u32::MAX
    };
    ret(m, r as u64)
}

fn wctob(m: &mut dyn Machine) -> Result<()> {
    let c = m.x(0) as u32;
    let r = if c < 128 { c as i64 } else { -1 };
    ret_i(m, r)
}

/// One byte to one wide character, as the C locale converts.
fn to_wide(s: u64, n: u64, out: u64) -> i64 {
    if s == 0 {
        return 0;
    }
    if n == 0 {
        return -2;
    }
    // SAFETY: the caller passes at least one readable byte.
    let c: u8 = unsafe { mem::read(s) };
    if c >= 128 {
        set_errno(EILSEQ);
        return -1;
    }
    if out != 0 {
        // SAFETY: the caller passes a wide character to write.
        unsafe { mem::write(out, c as u32) };
    }
    (c != 0) as i64
}

fn mbrtowc(m: &mut dyn Machine) -> Result<()> {
    // size_t mbrtowc_l(wchar_t *pwc, const char *s, size_t n, mbstate_t *ps, locale_t)
    let r = to_wide(m.x(1), m.x(2), m.x(0));
    ret_i(m, r)
}

fn mbtowc(m: &mut dyn Machine) -> Result<()> {
    let r = to_wide(m.x(1), m.x(2), m.x(0));
    ret_i(m, r.max(-1))
}

fn mbrlen(m: &mut dyn Machine) -> Result<()> {
    let r = to_wide(m.x(0), m.x(1), 0);
    ret_i(m, r)
}

fn wcrtomb(m: &mut dyn Machine) -> Result<()> {
    // size_t wcrtomb_l(char *s, wchar_t wc, mbstate_t *ps, locale_t)
    let (s, wc) = (m.x(0), m.x(1) as u32);
    if s == 0 {
        return ret(m, 1);
    }
    if wc >= 128 {
        set_errno(EILSEQ);
        return ret_i(m, -1);
    }
    // SAFETY: the caller passes room for one character.
    unsafe { mem::write(s, wc as u8) };
    ret(m, 1)
}

crate::process_local! {
    static C_NAME: u64 = mem::leak_cstr("C");
    static LOCALE: u64 = mem::leak(64);
    static LCONV: u64 = lconv();
}

fn setlocale(m: &mut dyn Machine) -> Result<()> {
    ret(m, C_NAME.with(|p| *p))
}

fn newlocale(m: &mut dyn Machine) -> Result<()> {
    ret(m, LOCALE.with(|p| *p))
}

/// `struct lconv` for the C locale: ten string fields, then fourteen
/// `char` fields that are all `CHAR_MAX` (not available).
fn lconv() -> u64 {
    let p = mem::leak(128);
    let dot = mem::leak_cstr(".");
    let empty = mem::leak_cstr("");
    // SAFETY: every write is inside the fresh allocation.
    unsafe {
        for i in 0..10u64 {
            mem::write(p + 8 * i, if i == 0 { dot } else { empty });
        }
        for i in 0..14u64 {
            mem::write(p + 80 + i, 127u8);
        }
    }
    p
}

fn localeconv(m: &mut dyn Machine) -> Result<()> {
    ret(m, LCONV.with(|p| *p))
}

/// Reads the string argument of a `strto*` function and stores the end
/// pointer.
fn convert<T>(m: &mut dyn Machine, parse: impl FnOnce(&[u8]) -> (T, usize)) -> T {
    let (s, end) = (m.x(0), m.x(1));
    // SAFETY: a C string.
    let bytes = unsafe { c_bytes(s, None) };
    let (v, used) = parse(&bytes);
    if end != 0 {
        // SAFETY: the caller passes a pointer to store the end at.
        unsafe { mem::write(end, s + used as u64) };
    }
    v
}

/// `convert` for a wide (`wchar_t`, 32-bit) string: digits and signs are
/// ASCII, so other characters stand in as a byte that stops parsing.
fn convert_wide<T>(m: &mut dyn Machine, parse: impl FnOnce(&[u8]) -> (T, usize)) -> T {
    let (s, end) = (m.x(0), m.x(1));
    let mut bytes = Vec::new();
    loop {
        // SAFETY: a NUL-terminated wide string.
        let c = unsafe { mem::read::<u32>(s + 4 * bytes.len() as u64) };
        if c == 0 {
            break;
        }
        bytes.push(if c < 0x80 { c as u8 } else { 0xff });
    }
    let (v, used) = parse(&bytes);
    if end != 0 {
        // SAFETY: the caller passes a pointer to store the end at.
        unsafe { mem::write(end, s + 4 * used as u64) };
    }
    v
}

fn wcstol(m: &mut dyn Machine) -> Result<()> {
    let base = m.x(2) as u32;
    let v = convert_wide(m, |b| parse_int(b, base));
    let r = v.clamp(i64::MIN as i128, i64::MAX as i128) as i64;
    if r as i128 != v {
        set_errno(ERANGE);
    }
    ret_i(m, r)
}

fn wcstoul(m: &mut dyn Machine) -> Result<()> {
    let base = m.x(2) as u32;
    let v = convert_wide(m, |b| parse_int(b, base));
    let r = if v.unsigned_abs() > u64::MAX as u128 {
        set_errno(ERANGE);
        u64::MAX
    } else if v < 0 {
        (v.unsigned_abs() as u64).wrapping_neg()
    } else {
        v as u64
    };
    ret(m, r)
}

fn strtol(m: &mut dyn Machine) -> Result<()> {
    let base = m.x(2) as u32;
    let v = convert(m, |b| parse_int(b, base));
    let r = if v > i64::MAX as i128 {
        set_errno(ERANGE);
        i64::MAX
    } else if v < i64::MIN as i128 {
        set_errno(ERANGE);
        i64::MIN
    } else {
        v as i64
    };
    ret_i(m, r)
}

fn strtoul(m: &mut dyn Machine) -> Result<()> {
    let base = m.x(2) as u32;
    let v = convert(m, |b| parse_int(b, base));
    let r = if v.unsigned_abs() > u64::MAX as u128 {
        set_errno(ERANGE);
        u64::MAX
    } else if v < 0 {
        // C negates in the unsigned type.
        (v.unsigned_abs() as u64).wrapping_neg()
    } else {
        v as u64
    };
    ret(m, r)
}

fn strtod(m: &mut dyn Machine) -> Result<()> {
    let v = convert(m, parse_float);
    m.set_d(0, v);
    Ok(())
}

fn strtof(m: &mut dyn Machine) -> Result<()> {
    let v = convert(m, parse_float) as f32;
    m.set_d(0, f64::from_bits(v.to_bits() as u64));
    Ok(())
}

fn atoi(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: a C string.
    let bytes = unsafe { c_bytes(m.x(0), None) };
    let v = parse_int(&bytes, 10).0 as i64;
    ret_i(m, v)
}

fn atof(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: a C string.
    let bytes = unsafe { c_bytes(m.x(0), None) };
    m.set_d(0, parse_float(&bytes).0);
    Ok(())
}

fn memset_pattern(m: &mut dyn Machine, width: usize) -> Result<()> {
    let (dst, pat, len) = (m.x(0), m.x(1), m.x(2) as usize);
    // SAFETY: the caller passes `width` pattern bytes and `len` writable ones.
    unsafe {
        let pattern = mem::bytes(pat, width);
        for i in 0..len {
            mem::write(dst + i as u64, pattern[i % width]);
        }
    }
    Ok(())
}

fn strcasecmp(m: &mut dyn Machine, n: usize) -> Result<()> {
    let (a, b) = (m.x(0), m.x(1));
    let mut i = 0;
    let r = loop {
        if i >= n {
            break 0;
        }
        // SAFETY: C strings, read up to their terminators.
        let (x, y): (u8, u8) = unsafe { (mem::read(a + i as u64), mem::read(b + i as u64)) };
        let (x, y) = (x.to_ascii_lowercase(), y.to_ascii_lowercase());
        if x != y || x == 0 {
            break x as i64 - y as i64;
        }
        i += 1;
    };
    m.set_x(0, r as u64);
    Ok(())
}

fn strncat(m: &mut dyn Machine) -> Result<()> {
    let (dst, src, n) = (m.x(0), m.x(1), m.x(2) as usize);
    // SAFETY: C strings; `dst` has room, as the caller promises.
    unsafe {
        let mut end = dst;
        while mem::read::<u8>(end) != 0 {
            end += 1;
        }
        let mut i = 0;
        while i < n {
            let c: u8 = mem::read(src + i as u64);
            if c == 0 {
                break;
            }
            mem::write(end + i as u64, c);
            i += 1;
        }
        mem::write(end + i as u64, 0u8);
    }
    m.set_x(0, dst);
    Ok(())
}

/// `qsort`: a stable merge sort of the elements by the app's comparator.
fn qsort(m: &mut dyn Machine) -> Result<()> {
    let (base, n, size, cmp) = (m.x(0), m.x(1) as usize, m.x(2) as usize, m.x(3));
    if n < 2 || size == 0 {
        return Ok(());
    }
    let total = n * size;
    // The comparator sees elements in a copy, so they stay put while sorting.
    let copy = mem::alloc(total);
    // SAFETY: `base` holds `n` elements of `size` bytes.
    unsafe { std::ptr::copy_nonoverlapping(base as *const u8, copy as *mut u8, total) };
    let mut order: Vec<usize> = (0..n).collect();
    let mut error = None;
    order.sort_by(|&a, &b| {
        if error.is_some() {
            return std::cmp::Ordering::Equal;
        }
        let pa = copy + (a * size) as u64;
        let pb = copy + (b * size) as u64;
        match m.call(cmp, &[pa, pb], &[]) {
            Ok(()) => (m.x(0) as i32).cmp(&0),
            Err(e) => {
                error = Some(e);
                std::cmp::Ordering::Equal
            }
        }
    });
    if error.is_none() {
        for (i, &from) in order.iter().enumerate() {
            // SAFETY: both ranges are inside their buffers.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    (copy + (from * size) as u64) as *const u8,
                    (base + (i * size) as u64) as *mut u8,
                    size,
                )
            };
        }
    }
    mem::free(copy);
    error.map_or(Ok(()), Err)
}

fn lldiv(m: &mut dyn Machine) -> Result<()> {
    let (a, b) = (m.x(0) as i64, m.x(1) as i64);
    if b == 0 {
        return Err(cerise_abi::Trap::Crash("lldiv by zero".into()));
    }
    m.set_x(0, a.wrapping_div(b) as u64);
    m.set_x(1, a.wrapping_rem(b) as u64);
    Ok(())
}

fn u128_args(m: &dyn Machine, i: usize) -> u128 {
    m.x(i) as u128 | (m.x(i + 1) as u128) << 64
}

fn ret_u128(m: &mut dyn Machine, v: u128) -> Result<()> {
    m.set_x(0, v as u64);
    m.set_x(1, (v >> 64) as u64);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_ascii() {
        assert_eq!(
            runetype(b'a' as u32) & (CTYPE_A | CTYPE_L | CTYPE_X),
            CTYPE_A | CTYPE_L | CTYPE_X
        );
        assert_eq!(runetype(b'7' as u32) & (CTYPE_D | CTYPE_A), CTYPE_D);
        assert_ne!(runetype(b' ' as u32) & CTYPE_S, 0);
        assert_eq!(runetype(b' ' as u32) & CTYPE_G, 0);
        assert_ne!(runetype(b'\n' as u32) & CTYPE_C, 0);
    }
}
