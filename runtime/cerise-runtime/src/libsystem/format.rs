//! The `printf` and `scanf` engines, over C strings and 8-byte argument
//! slots.

use crate::mem;

/// Where `printf` reads its arguments: one 8-byte slot each, doubles as
/// their bits.
pub(crate) type Args<'a> = &'a mut dyn FnMut() -> u64;

#[derive(Default)]
struct Spec {
    left: bool,
    plus: bool,
    space: bool,
    alt: bool,
    zero: bool,
    width: usize,
    precision: Option<usize>,
    /// `hh`=1, `h`=2, none=4, `l`/`ll`/`q`/`j`/`z`/`t`/`L`=8.
    size: u8,
    wide: bool,
}

/// Formats `format` like C's `printf`.
pub(crate) fn printf(format: &[u8], args: Args) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < format.len() {
        let c = format[i];
        i += 1;
        if c != b'%' {
            out.push(c);
            continue;
        }
        let mut spec = Spec {
            size: 4,
            ..Spec::default()
        };
        while let Some(&f) = format.get(i) {
            match f {
                b'-' => spec.left = true,
                b'+' => spec.plus = true,
                b' ' => spec.space = true,
                b'#' => spec.alt = true,
                b'0' => spec.zero = true,
                b'\'' => {}
                _ => break,
            }
            i += 1;
        }
        if format.get(i) == Some(&b'*') {
            i += 1;
            let w = args() as i32;
            if w < 0 {
                spec.left = true;
            }
            spec.width = w.unsigned_abs() as usize;
        } else {
            while let Some(d) = format.get(i).filter(|c| c.is_ascii_digit()) {
                spec.width = spec.width * 10 + (d - b'0') as usize;
                i += 1;
            }
        }
        if format.get(i) == Some(&b'.') {
            i += 1;
            if format.get(i) == Some(&b'*') {
                i += 1;
                let p = args() as i32;
                spec.precision = (p >= 0).then_some(p as usize);
            } else {
                let mut p = 0;
                while let Some(d) = format.get(i).filter(|c| c.is_ascii_digit()) {
                    p = p * 10 + (d - b'0') as usize;
                    i += 1;
                }
                spec.precision = Some(p);
            }
        }
        loop {
            match format.get(i) {
                Some(b'h') if spec.size == 2 => spec.size = 1,
                Some(b'h') => spec.size = 2,
                Some(b'l') => {
                    spec.size = 8;
                    spec.wide = true;
                }
                Some(b'q' | b'j' | b'z' | b't' | b'L') => spec.size = 8,
                _ => break,
            }
            i += 1;
        }
        let Some(&conv) = format.get(i) else { break };
        i += 1;
        let body: Vec<u8> = match conv {
            b'%' => {
                out.push(b'%');
                continue;
            }
            b'd' | b'i' => {
                let v = sign_extend(args(), spec.size);
                let sign = if v < 0 {
                    "-"
                } else if spec.plus {
                    "+"
                } else if spec.space {
                    " "
                } else {
                    ""
                };
                integer(&spec, sign, "", v.unsigned_abs().to_string())
            }
            b'u' | b'D' | b'U' => integer(&spec, "", "", truncate(args(), spec.size).to_string()),
            b'o' => {
                let v = truncate(args(), spec.size);
                let mut digits = format!("{v:o}");
                if spec.alt && !digits.starts_with('0') {
                    digits.insert(0, '0');
                }
                integer(&spec, "", "", digits)
            }
            b'x' | b'X' => {
                let v = truncate(args(), spec.size);
                let prefix = match (spec.alt && v != 0, conv) {
                    (true, b'x') => "0x",
                    (true, _) => "0X",
                    _ => "",
                };
                let digits = if conv == b'x' {
                    format!("{v:x}")
                } else {
                    format!("{v:X}")
                };
                integer(&spec, "", prefix, digits)
            }
            b'p' => {
                let digits = format!("{:x}", args());
                integer(&spec, "", "0x", digits)
            }
            b'c' if spec.wide => char::from_u32(args() as u32)
                .unwrap_or('\u{fffd}')
                .to_string()
                .into_bytes(),
            b'c' => vec![args() as u8],
            b's' if spec.wide => {
                let mut p = args();
                let mut s = String::new();
                loop {
                    // SAFETY: a NUL-terminated wide string, as `%ls` requires.
                    let c: u32 = unsafe { mem::read(p) };
                    if c == 0 || spec.precision.is_some_and(|n| s.len() >= n) {
                        break;
                    }
                    s.push(char::from_u32(c).unwrap_or('\u{fffd}'));
                    p += 4;
                }
                s.into_bytes()
            }
            b's' => {
                let p = args();
                if p == 0 {
                    b"(null)".to_vec()
                } else {
                    // SAFETY: a C string, read no further than the precision.
                    unsafe { c_bytes(p, spec.precision) }
                }
            }
            b'f' | b'F' | b'e' | b'E' | b'g' | b'G' | b'a' | b'A' => {
                float(&spec, conv, f64::from_bits(args())).into_bytes()
            }
            b'n' => {
                let p = args();
                // SAFETY: `%n` passes a pointer to an integer of the given size.
                unsafe {
                    match spec.size {
                        1 => mem::write(p, out.len() as u8),
                        2 => mem::write(p, out.len() as u16),
                        4 => mem::write(p, out.len() as u32),
                        _ => mem::write(p, out.len() as u64),
                    }
                }
                continue;
            }
            other => {
                out.push(b'%');
                out.push(other);
                continue;
            }
        };
        pad(&mut out, &spec, body, matches!(conv, b's' | b'c'));
    }
    out
}

/// Reads a C string, stopping at `limit` bytes.
///
/// # Safety
/// `p` must point to a NUL-terminated string, or to at least `limit` bytes.
pub(crate) unsafe fn c_bytes(p: u64, limit: Option<usize>) -> Vec<u8> {
    let mut v = Vec::new();
    loop {
        if limit.is_some_and(|n| v.len() >= n) {
            break;
        }
        let b: u8 = mem::read(p + v.len() as u64);
        if b == 0 {
            break;
        }
        v.push(b);
    }
    v
}

fn sign_extend(v: u64, size: u8) -> i64 {
    match size {
        1 => v as i8 as i64,
        2 => v as i16 as i64,
        4 => v as i32 as i64,
        _ => v as i64,
    }
}

fn truncate(v: u64, size: u8) -> u64 {
    match size {
        1 => v as u8 as u64,
        2 => v as u16 as u64,
        4 => v as u32 as u64,
        _ => v,
    }
}

/// Applies the precision (minimum digits) to an integer's digits and adds
/// its sign and prefix. Zero padding goes between the prefix and digits.
fn integer(spec: &Spec, sign: &str, prefix: &str, mut digits: String) -> Vec<u8> {
    if let Some(p) = spec.precision {
        if p == 0 && digits == "0" {
            digits.clear();
        }
        while digits.len() < p {
            digits.insert(0, '0');
        }
    }
    let lead = sign.len() + prefix.len();
    if spec.zero && !spec.left && spec.precision.is_none() {
        while lead + digits.len() < spec.width {
            digits.insert(0, '0');
        }
    }
    format!("{sign}{prefix}{digits}").into_bytes()
}

fn pad(out: &mut Vec<u8>, spec: &Spec, body: Vec<u8>, text: bool) {
    let fill = spec.width.saturating_sub(body.len());
    if spec.left {
        out.extend(body);
        out.extend(std::iter::repeat_n(b' ', fill));
    } else {
        // Numbers were zero-padded already; text pads with spaces.
        let _ = text;
        out.extend(std::iter::repeat_n(b' ', fill));
        out.extend(body);
    }
}

/// `%e` style: one digit, `precision` decimals, and a signed exponent of
/// at least two digits.
fn exponent_form(v: f64, precision: usize, upper: bool) -> String {
    let s = format!("{v:.precision$e}");
    let (mantissa, exp) = s.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let e = if upper { 'E' } else { 'e' };
    let sign = if exp < 0 { '-' } else { '+' };
    format!("{mantissa}{e}{sign}{:02}", exp.abs())
}

fn strip_zeros(s: String) -> String {
    if !s.contains('.') {
        return s;
    }
    let (num, exp) = match s.find(['e', 'E']) {
        Some(i) => (&s[..i], &s[i..]),
        None => (&s[..], ""),
    };
    let num = num.trim_end_matches('0').trim_end_matches('.');
    format!("{num}{exp}")
}

fn float(spec: &Spec, conv: u8, v: f64) -> String {
    let upper = conv.is_ascii_uppercase();
    let sign = if v.is_sign_negative() && !v.is_nan() {
        "-"
    } else if spec.plus {
        "+"
    } else if spec.space {
        " "
    } else {
        ""
    };
    let a = v.abs();
    let body = if a.is_infinite() || a.is_nan() {
        let s = if a.is_nan() { "nan" } else { "inf" };
        let s = if upper {
            s.to_uppercase()
        } else {
            s.to_owned()
        };
        let fill = spec.width.saturating_sub(sign.len() + s.len());
        return if spec.left {
            format!("{sign}{s}{}", " ".repeat(fill))
        } else {
            format!("{}{sign}{s}", " ".repeat(fill))
        };
    } else {
        match conv {
            b'f' | b'F' => {
                let s = format!("{a:.*}", spec.precision.unwrap_or(6));
                if spec.alt && !s.contains('.') {
                    s + "."
                } else {
                    s
                }
            }
            b'e' | b'E' => exponent_form(a, spec.precision.unwrap_or(6), upper),
            b'a' | b'A' => hex_float(a, spec.precision, upper),
            _ => {
                let p = spec.precision.unwrap_or(6).max(1);
                let e_form = exponent_form(a, p - 1, upper);
                let x: i32 = e_form[e_form.find(['e', 'E']).unwrap() + 1..]
                    .parse()
                    .unwrap();
                let s = if x < -4 || x >= p as i32 {
                    e_form
                } else {
                    format!("{a:.*}", (p as i32 - 1 - x) as usize)
                };
                if spec.alt {
                    s
                } else {
                    strip_zeros(s)
                }
            }
        }
    };
    let mut body = body;
    if spec.zero && !spec.left {
        while sign.len() + body.len() < spec.width {
            body.insert(0, '0');
        }
    }
    format!("{sign}{body}")
}

fn hex_float(a: f64, precision: Option<usize>, upper: bool) -> String {
    let (lead, mut mantissa, exp) = if a == 0.0 {
        (0, 0u64, 0)
    } else {
        let bits = a.to_bits();
        let e = ((bits >> 52) & 0x7ff) as i32;
        let m = bits & ((1 << 52) - 1);
        if e == 0 {
            (0, m, -1022)
        } else {
            (1, m, e - 1023)
        }
    };
    let mut digits = 13;
    if let Some(p) = precision.filter(|&p| p < 13) {
        let shift = 4 * (13 - p) as u32;
        let round = 1u64 << (shift - 1);
        mantissa = (mantissa + round) >> shift;
        digits = p;
    } else {
        while digits > 0 && mantissa & 0xf == 0 {
            mantissa >>= 4;
            digits -= 1;
        }
    }
    let frac = if digits == 0 {
        String::new()
    } else {
        format!(".{mantissa:0digits$x}")
    };
    let sign = if exp < 0 { '-' } else { '+' };
    let s = format!("0x{lead}{frac}p{sign}{}", exp.abs());
    if upper {
        s.to_uppercase()
    } else {
        s
    }
}

/// Parses the longest prefix of `s` that is a C floating-point number, as
/// `strtod` does. Returns the value and how many bytes it used (0 if none).
pub(crate) fn parse_float(s: &[u8]) -> (f64, usize) {
    let mut i = 0;
    while s.get(i).is_some_and(|c| c.is_ascii_whitespace()) {
        i += 1;
    }
    let start = i;
    let negative = s.get(i) == Some(&b'-');
    if matches!(s.get(i), Some(b'+' | b'-')) {
        i += 1;
    }
    let rest = &s[i..];
    let starts = |word: &str| {
        rest.len() >= word.len() && rest[..word.len()].eq_ignore_ascii_case(word.as_bytes())
    };
    let signed = |v: f64| if negative { -v } else { v };
    if starts("infinity") {
        return (signed(f64::INFINITY), i + 8);
    }
    if starts("inf") {
        return (signed(f64::INFINITY), i + 3);
    }
    if starts("nan") {
        return (signed(f64::NAN), i + 3);
    }
    if starts("0x")
        && rest
            .get(2)
            .is_some_and(|c| c.is_ascii_hexdigit() || *c == b'.')
    {
        let (v, used) = parse_hex_float(&rest[2..]);
        if used > 0 {
            return (signed(v), i + 2 + used);
        }
    }
    let digits_from = |mut j: usize| {
        while s.get(j).is_some_and(|c| c.is_ascii_digit()) {
            j += 1;
        }
        j
    };
    let int_end = digits_from(i);
    let mut end = int_end;
    let mut any = int_end > i;
    if s.get(end) == Some(&b'.') {
        let frac_end = digits_from(end + 1);
        any |= frac_end > end + 1;
        end = frac_end;
    }
    if !any {
        return (0.0, 0);
    }
    if matches!(s.get(end), Some(b'e' | b'E')) {
        let mut j = end + 1;
        if matches!(s.get(j), Some(b'+' | b'-')) {
            j += 1;
        }
        let exp_end = digits_from(j);
        if exp_end > j {
            end = exp_end;
        }
    }
    let text = std::str::from_utf8(&s[start..end]).unwrap_or("0");
    let text = text.strip_suffix('.').unwrap_or(text);
    (text.parse().unwrap_or(0.0), end)
}

fn parse_hex_float(s: &[u8]) -> (f64, usize) {
    let mut i = 0;
    let mut v = 0f64;
    let mut scale = 0i32;
    let mut any = false;
    let mut point = false;
    while let Some(&c) = s.get(i) {
        if c == b'.' && !point {
            point = true;
        } else if let Some(d) = (c as char).to_digit(16) {
            v = v * 16.0 + d as f64;
            any = true;
            if point {
                scale -= 4;
            }
        } else {
            break;
        }
        i += 1;
    }
    if !any {
        return (0.0, 0);
    }
    if matches!(s.get(i), Some(b'p' | b'P')) {
        let (e, used) = parse_int(&s[i + 1..], 10);
        if used > 0 {
            scale += e.clamp(-100_000, 100_000) as i32;
            i += 1 + used;
        }
    }
    (v * 2f64.powi(scale), i)
}

/// Parses the longest prefix of `s` that is a C integer in `base` (0 means
/// decimal, octal or hex by prefix), as `strtol` does, without the range
/// checks. Returns the value (wrapped to 128 bits) and how many bytes it
/// used (0 if none).
pub(crate) fn parse_int(s: &[u8], base: u32) -> (i128, usize) {
    let mut i = 0;
    while s.get(i).is_some_and(|c| c.is_ascii_whitespace()) {
        i += 1;
    }
    let negative = s.get(i) == Some(&b'-');
    if matches!(s.get(i), Some(b'+' | b'-')) {
        i += 1;
    }
    let hex_prefix = s.get(i) == Some(&b'0')
        && matches!(s.get(i + 1), Some(b'x' | b'X'))
        && s.get(i + 2).is_some_and(|c| c.is_ascii_hexdigit());
    let base = match base {
        0 if hex_prefix => {
            i += 2;
            16
        }
        0 if s.get(i) == Some(&b'0') => 8,
        0 => 10,
        16 if hex_prefix => {
            i += 2;
            16
        }
        b => b,
    };
    let start = i;
    let mut v: i128 = 0;
    while let Some(d) = s.get(i).and_then(|&c| (c as char).to_digit(base)) {
        v = v.saturating_mul(base as i128).saturating_add(d as i128);
        i += 1;
    }
    if i == start {
        return (0, 0);
    }
    (if negative { -v } else { v }, i)
}

/// Where `scanf` stores what it reads.
pub(crate) type Outputs<'a> = &'a mut dyn FnMut() -> u64;

/// Reads `input` according to `format`, like C's `sscanf`. Returns the
/// number of conversions stored, or -1 if the input ended before the first.
pub(crate) fn scanf(input: &[u8], format: &[u8], outputs: Outputs) -> i32 {
    let mut i = 0;
    let mut f = 0;
    let mut stored = 0;
    while f < format.len() {
        let c = format[f];
        f += 1;
        if c.is_ascii_whitespace() {
            while input.get(i).is_some_and(|c| c.is_ascii_whitespace()) {
                i += 1;
            }
            continue;
        }
        if c != b'%' || format.get(f) == Some(&b'%') {
            if c == b'%' {
                f += 1;
            }
            if input.get(i) != Some(&c) {
                break;
            }
            i += 1;
            continue;
        }
        let suppress = format.get(f) == Some(&b'*');
        if suppress {
            f += 1;
        }
        let mut width = 0usize;
        while let Some(d) = format.get(f).filter(|c| c.is_ascii_digit()) {
            width = width * 10 + (d - b'0') as usize;
            f += 1;
        }
        let mut size = 4u8;
        let mut long = false;
        loop {
            match format.get(f) {
                Some(b'h') if size == 2 => size = 1,
                Some(b'h') => size = 2,
                Some(b'l') => {
                    size = 8;
                    long = true;
                }
                Some(b'q' | b'j' | b'z' | b't' | b'L') => {
                    size = 8;
                    long = true;
                }
                _ => break,
            }
            f += 1;
        }
        let Some(&conv) = format.get(f) else { break };
        f += 1;
        // `%[set]` and `%[^set]`: the characters in (or not in) the set,
        // where a `]` right after the `[` or `^` is in it, and `a-z` is a range.
        let mut scanset: Option<(bool, Vec<u8>)> = None;
        if conv == b'[' {
            let negated = format.get(f) == Some(&b'^');
            if negated {
                f += 1;
            }
            let start = f;
            if format.get(f) == Some(&b']') {
                f += 1;
            }
            while format.get(f).is_some_and(|&c| c != b']') {
                f += 1;
            }
            let spec = &format[start..f.min(format.len())];
            f += 1;
            let mut set = Vec::new();
            let mut k = 0;
            while k < spec.len() {
                if k + 2 < spec.len() && spec[k + 1] == b'-' && spec[k] <= spec[k + 2] {
                    set.extend(spec[k]..=spec[k + 2]);
                    k += 3;
                } else {
                    set.push(spec[k]);
                    k += 1;
                }
            }
            scanset = Some((negated, set));
        }
        if conv != b'c' && conv != b'n' && conv != b'[' {
            while input.get(i).is_some_and(|c| c.is_ascii_whitespace()) {
                i += 1;
            }
        }
        if i >= input.len() && conv != b'n' {
            return if stored == 0 { -1 } else { stored };
        }
        let limit = if width == 0 {
            input.len()
        } else {
            (i + width).min(input.len())
        };
        let field = &input[i..limit];
        match conv {
            b'd' | b'i' | b'u' | b'x' | b'X' | b'o' => {
                let base = match conv {
                    b'd' | b'u' => 10,
                    b'i' => 0,
                    b'o' => 8,
                    _ => 16,
                };
                let (v, used) = parse_int(field, base);
                if used == 0 {
                    break;
                }
                i += used;
                if !suppress {
                    store_int(outputs(), v as u64, size);
                    stored += 1;
                }
            }
            b'f' | b'e' | b'g' | b'E' | b'G' | b'a' => {
                let (v, used) = parse_float(field);
                if used == 0 {
                    break;
                }
                i += used;
                if !suppress {
                    let p = outputs();
                    // SAFETY: `%f` passes a float pointer, `%lf`/`%Lf` a double one.
                    unsafe {
                        if long {
                            mem::write(p, v);
                        } else {
                            mem::write(p, v as f32);
                        }
                    }
                    stored += 1;
                }
            }
            b's' => {
                let len = field
                    .iter()
                    .take_while(|c| !c.is_ascii_whitespace())
                    .count();
                if !suppress {
                    let p = outputs();
                    // SAFETY: `%s` passes a buffer big enough for the word.
                    unsafe {
                        std::ptr::copy_nonoverlapping(field.as_ptr(), p as *mut u8, len);
                        mem::write(p + len as u64, 0u8);
                    }
                    stored += 1;
                }
                i += len;
            }
            b'c' => {
                let len = if width == 0 { 1 } else { field.len() };
                if field.len() < len {
                    break;
                }
                if !suppress {
                    let p = outputs();
                    // SAFETY: `%c` passes a buffer for `width` characters.
                    unsafe { std::ptr::copy_nonoverlapping(field.as_ptr(), p as *mut u8, len) };
                    stored += 1;
                }
                i += len;
            }
            b'n' => {
                if !suppress {
                    store_int(outputs(), i as u64, size);
                }
            }
            b'[' => {
                let (negated, set) = scanset.take().unwrap_or_default();
                let len = field
                    .iter()
                    .take_while(|c| set.contains(c) != negated)
                    .count();
                if len == 0 {
                    break;
                }
                if !suppress {
                    let p = outputs();
                    // SAFETY: `%[` passes a buffer big enough for the match.
                    unsafe {
                        std::ptr::copy_nonoverlapping(field.as_ptr(), p as *mut u8, len);
                        mem::write(p + len as u64, 0u8);
                    }
                    stored += 1;
                }
                i += len;
            }
            _ => break,
        }
    }
    stored
}

fn store_int(p: u64, v: u64, size: u8) {
    // SAFETY: integer conversions pass a pointer to an integer of `size`.
    unsafe {
        match size {
            1 => mem::write(p, v as u8),
            2 => mem::write(p, v as u16),
            4 => mem::write(p, v as u32),
            _ => mem::write(p, v),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fmt(format: &str, args: &[u64]) -> String {
        let mut it = args.iter().copied();
        String::from_utf8(printf(format.as_bytes(), &mut || it.next().unwrap())).unwrap()
    }

    #[test]
    fn formats_integers() {
        assert_eq!(
            fmt("%d|%5d|%-5d|%05d", &[-3i64 as u64, 42, 42, 42]),
            "-3|   42|42   |00042"
        );
        assert_eq!(
            fmt("%u %lu", &[u32::MAX as u64 + 5, u64::MAX]),
            "4 18446744073709551615"
        );
        assert_eq!(fmt("%x %#X %o %#o", &[255, 255, 8, 8]), "ff 0XFF 10 010");
        assert_eq!(fmt("%.3d|%+d|% d", &[7, 7, 7]), "007|+7| 7");
        assert_eq!(fmt("%hhd %hd", &[0x1ff, 0x18000]), "-1 -32768");
        assert_eq!(fmt("%p %%", &[0x1000]), "0x1000 %");
        assert_eq!(fmt("%*d|%-*d", &[4, 1, 3, 2]), "   1|2  ");
    }

    #[test]
    fn formats_strings() {
        let s = b"hello\0";
        let p = s.as_ptr() as u64;
        assert_eq!(
            fmt("[%s] [%.3s] [%8s] [%-7s] [%c]", &[p, p, p, p, b'x' as u64]),
            "[hello] [hel] [   hello] [hello  ] [x]"
        );
        assert_eq!(fmt("%s", &[0]), "(null)");
    }

    #[test]
    fn formats_floats() {
        let b = |v: f64| v.to_bits();
        assert_eq!(
            fmt("%f %.2f %.0f", &[b(1.5), b(2.71555), b(2.5)]),
            "1.500000 2.72 2"
        );
        assert_eq!(
            fmt("%e %.2E", &[b(150.0), b(0.000123)]),
            "1.500000e+02 1.23E-04"
        );
        assert_eq!(
            fmt("%g %g %g %g", &[b(100000.0), b(1e6), b(0.0001), b(1.5)]),
            "100000 1e+06 0.0001 1.5"
        );
        assert_eq!(fmt("%.17g", &[b(0.1)]), "0.10000000000000001");
        assert_eq!(
            fmt("%8.3f|%-8.1f|%08.2f", &[b(-1.0), b(2.0), b(-3.0)]),
            "  -1.000|2.0     |-0003.00"
        );
        assert_eq!(
            fmt(
                "%f %F %g",
                &[b(f64::INFINITY), b(f64::NAN), b(-f64::INFINITY)]
            ),
            "inf NAN -inf"
        );
        assert_eq!(fmt("%a %a", &[b(1.0), b(0.5)]), "0x1p+0 0x1p-1");
    }

    #[test]
    fn parses_numbers() {
        assert_eq!(parse_float(b"  -1.5e3xyz"), (-1500.0, 8));
        assert_eq!(parse_float(b"inf"), (f64::INFINITY, 3));
        assert_eq!(parse_float(b"0x1.8p1"), (3.0, 7));
        assert_eq!(parse_float(b"abc"), (0.0, 0));
        assert_eq!(parse_float(b"5."), (5.0, 2));
        assert_eq!(parse_int(b" 0x1f", 0), (31, 5));
        assert_eq!(parse_int(b"017", 0), (15, 3));
        assert_eq!(parse_int(b"-42z", 10), (-42, 3));
        assert_eq!(parse_int(b"z", 10), (0, 0));
    }

    #[test]
    fn scans() {
        let (mut a, mut b, mut c) = (0i32, 0f64, [0u8; 8]);
        let ptrs = [
            &mut a as *mut i32 as u64,
            &mut b as *mut f64 as u64,
            c.as_mut_ptr() as u64,
        ];
        let mut it = ptrs.iter().copied();
        let n = scanf(b"12 , 2.5 word rest", b"%d , %lf %s", &mut || {
            it.next().unwrap()
        });
        assert_eq!((n, a, b), (3, 12, 2.5));
        assert_eq!(&c[..5], b"word\0");
        assert_eq!(scanf(b"", b"%d", &mut || unreachable!()), -1);
        assert_eq!(scanf(b"x", b"%d", &mut || unreachable!()), 0);
    }

    #[test]
    fn scans_scansets() {
        // QEMU's `-global driver.property=value`.
        let (mut driver, mut property, mut offset) = ([0u8; 64], [0u8; 64], 0i32);
        let ptrs = [
            driver.as_mut_ptr() as u64,
            property.as_mut_ptr() as u64,
            &mut offset as *mut i32 as u64,
        ];
        let mut it = ptrs.iter().copied();
        let n = scanf(b"PIIX4_PM.disable_s3=1", b"%63[^.=].%63[^=]%n", &mut || {
            it.next().unwrap()
        });
        assert_eq!((n, offset), (2, 19));
        assert_eq!(&driver[..9], b"PIIX4_PM\0");
        assert_eq!(&property[..11], b"disable_s3\0");

        let mut word = [0u8; 8];
        let p = word.as_mut_ptr() as u64;
        assert_eq!(scanf(b"abc123", b"%[a-c]", &mut || p), 1);
        assert_eq!(&word[..4], b"abc\0");
        assert_eq!(scanf(b"]x", b"%[]]", &mut || p), 1);
        assert_eq!(&word[..2], b"]\0");
        assert_eq!(scanf(b"abcdef", b"%2[a-z]", &mut || p), 1);
        assert_eq!(&word[..3], b"ab\0");
        assert_eq!(scanf(b".x", b"%[^.]", &mut || unreachable!()), 0);
    }
}
