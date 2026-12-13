//! NSJSONSerialization: JSON text to and from Foundation objects.
//!
//! Reading makes strings, numbers (`true` and `false` as the boolean
//! numbers), NSNull, arrays and dictionaries. Writing takes the same, with
//! dictionary keys that are strings; slashes are escaped unless the app
//! asks for them not to be, as Foundation does.

use cerise_abi::{Machine, Result};

use super::collections::{self, classes as collection_classes};
use super::value::{self, Number};
use super::{data as nsdata, string, string_value};
use crate::mem;
use crate::objc::{self, Class, Id};

#[derive(Clone)]
pub(crate) enum Json {
    Null,
    Bool(bool),
    Number(Number),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        if self.s.get(self.i) == Some(&c) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn literal(&mut self, word: &[u8]) -> bool {
        if self.s[self.i..].starts_with(word) {
            self.i += word.len();
            true
        } else {
            false
        }
    }

    fn value(&mut self, depth: usize) -> Option<Json> {
        if depth > 512 {
            return None;
        }
        self.ws();
        match *self.s.get(self.i)? {
            b'n' => self.literal(b"null").then_some(Json::Null),
            b't' => self.literal(b"true").then_some(Json::Bool(true)),
            b'f' => self.literal(b"false").then_some(Json::Bool(false)),
            b'"' => self.string().map(Json::String),
            b'[' => {
                self.i += 1;
                let mut items = Vec::new();
                if self.eat(b']') {
                    return Some(Json::Array(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    if self.eat(b']') {
                        return Some(Json::Array(items));
                    }
                    if !self.eat(b',') {
                        return None;
                    }
                }
            }
            b'{' => {
                self.i += 1;
                let mut entries = Vec::new();
                if self.eat(b'}') {
                    return Some(Json::Object(entries));
                }
                loop {
                    self.ws();
                    let k = self.string()?;
                    if !self.eat(b':') {
                        return None;
                    }
                    let v = self.value(depth + 1)?;
                    entries.push((k, v));
                    if self.eat(b'}') {
                        return Some(Json::Object(entries));
                    }
                    if !self.eat(b',') {
                        return None;
                    }
                }
            }
            _ => self.number(),
        }
    }

    fn number(&mut self) -> Option<Json> {
        let start = self.i;
        let mut float = false;
        while let Some(&c) = self.s.get(self.i) {
            match c {
                b'0'..=b'9' | b'-' | b'+' => {}
                b'.' | b'e' | b'E' => float = true,
                _ => break,
            }
            self.i += 1;
        }
        let text = std::str::from_utf8(&self.s[start..self.i]).ok()?;
        if text.is_empty() {
            return None;
        }
        if !float {
            if let Ok(v) = text.parse::<i64>() {
                return Some(Json::Number(Number::int(v)));
            }
        }
        text.parse::<f64>()
            .ok()
            .map(|v| Json::Number(Number::double(v)))
    }

    fn hex4(&mut self) -> Option<u32> {
        let h = std::str::from_utf8(self.s.get(self.i..self.i + 4)?).ok()?;
        self.i += 4;
        u32::from_str_radix(h, 16).ok()
    }

    fn string(&mut self) -> Option<String> {
        if self.s.get(self.i) != Some(&b'"') {
            return None;
        }
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let c = *self.s.get(self.i)?;
            self.i += 1;
            match c {
                b'"' => return String::from_utf8(out).ok(),
                b'\\' => {
                    let e = *self.s.get(self.i)?;
                    self.i += 1;
                    let ch = match e {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => {
                            let mut u = self.hex4()?;
                            if (0xd800..0xdc00).contains(&u)
                                && self.s.get(self.i..self.i + 2) == Some(b"\\u")
                            {
                                self.i += 2;
                                let lo = self.hex4()?;
                                u = 0x10000
                                    + ((u - 0xd800) << 10)
                                    + (lo.wrapping_sub(0xdc00) & 0x3ff);
                            }
                            char::from_u32(u).unwrap_or('\u{fffd}')
                        }
                        _ => return None,
                    };
                    let mut buf = [0; 4];
                    out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                }
                _ => out.push(c),
            }
        }
    }
}

impl Json {
    /// An object's member.
    pub(crate) fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(m) => m.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub(crate) fn str(&self) -> Option<&str> {
        match self {
            Json::String(s) => Some(s),
            _ => None,
        }
    }
    /// A number, or a string holding one (as some services send
    /// coordinates).
    pub(crate) fn f64(&self) -> Option<f64> {
        match self {
            Json::Number(n) => Some(n.as_f64()),
            Json::String(s) => s.trim().parse().ok(),
            _ => None,
        }
    }
    pub(crate) fn array(&self) -> &[Json] {
        match self {
            Json::Array(v) => v,
            _ => &[],
        }
    }
}

/// Parses JSON text, for the runtime's own use of web services.
pub(crate) fn parse(text: &str) -> Option<Json> {
    let mut p = Parser {
        s: text.as_bytes(),
        i: 0,
    };
    let v = p.value(0)?;
    p.ws();
    (p.i == text.len()).then_some(v)
}

/// Makes autoreleased objects from JSON text, fragments allowed (a bare
/// string or number becomes an NSString or NSNumber). `None` when the text
/// is not JSON.
pub(crate) fn object_from_text(m: &mut dyn Machine, text: &str) -> Result<Option<Id>> {
    let mut p = Parser {
        s: text.as_bytes(),
        i: 0,
    };
    let parsed = p.value(0).filter(|_| {
        p.ws();
        p.i == text.len()
    });
    match parsed {
        Some(j) => build(m, &j, false).map(Some),
        None => Ok(None),
    }
}

/// Makes autoreleased objects from parsed JSON.
fn build(m: &mut dyn Machine, j: &Json, mutable: bool) -> Result<Id> {
    let c = collection_classes();
    Ok(match j {
        Json::Null => value::null(),
        Json::Bool(b) => value::boolean(*b),
        Json::Number(n) => value::number(*n),
        Json::String(s) => string(s),
        Json::Array(items) => {
            let mut v = Vec::with_capacity(items.len());
            for x in items {
                v.push(build(m, x, mutable)?);
            }
            let cls: Class = if mutable { c.mutable_array } else { c.array };
            objc::autorelease(collections::new_array_of(cls, &v))
        }
        Json::Object(entries) => {
            let mut v = Vec::with_capacity(entries.len());
            for (k, x) in entries {
                v.push((string(k), build(m, x, mutable)?));
            }
            let cls: Class = if mutable {
                c.mutable_dictionary
            } else {
                c.dictionary
            };
            let d = collections::new_dictionary_of(m, cls, &v)?;
            objc::autorelease(d)
        }
    })
}

/// `NSJSONWritingPrettyPrinted`, `SortedKeys`, `FragmentsAllowed`,
/// `WithoutEscapingSlashes`.
const PRETTY: u64 = 1;
const SORTED: u64 = 2;
const FRAGMENTS: u64 = 4;
const NO_SLASH_ESCAPES: u64 = 8;

fn write_string(out: &mut String, s: &str, escape_slashes: bool) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '/' if escape_slashes => out.push_str("\\/"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_number(out: &mut String, n: Number) -> bool {
    if !n.is_float() {
        out.push_str(&n.as_i64().to_string());
        return true;
    }
    let v = n.as_f64();
    if !v.is_finite() {
        return false;
    }
    if v.fract() == 0.0 && v.abs() < 1e15 {
        out.push_str(&(v as i64).to_string());
    } else {
        out.push_str(&v.to_string());
    }
    true
}

fn indent(out: &mut String, pretty: bool, level: usize) {
    if pretty {
        out.push('\n');
        for _ in 0..level {
            out.push_str("  ");
        }
    }
}

/// Writes `obj`; false if it isn't valid JSON.
fn write(out: &mut String, obj: Id, opts: u64, level: usize) -> bool {
    let pretty = opts & PRETTY != 0;
    if obj == 0 {
        return false;
    }
    if obj == value::null() {
        out.push_str("null");
        return true;
    }
    if obj == value::boolean(true) {
        out.push_str("true");
        return true;
    }
    if obj == value::boolean(false) {
        out.push_str("false");
        return true;
    }
    if let Some(s) = string_value(obj) {
        write_string(out, &s, opts & NO_SLASH_ESCAPES == 0);
        return true;
    }
    if let Some(n) = value::number_value(obj) {
        return write_number(out, n);
    }
    if objc::is_kind_of(obj, "NSDictionary") {
        let mut entries: Vec<(String, Id)> = Vec::new();
        for (k, v) in collections::entries(obj) {
            let Some(k) = string_value(k) else {
                return false;
            };
            entries.push((k, v));
        }
        if opts & SORTED != 0 {
            entries.sort_by(|a, b| a.0.cmp(&b.0));
        }
        out.push('{');
        for (i, (k, v)) in entries.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            indent(out, pretty, level + 1);
            write_string(out, k, opts & NO_SLASH_ESCAPES == 0);
            out.push_str(if pretty { " : " } else { ":" });
            if !write(out, *v, opts, level + 1) {
                return false;
            }
        }
        if !entries.is_empty() {
            indent(out, pretty, level);
        }
        out.push('}');
        return true;
    }
    if objc::is_kind_of(obj, "NSArray") {
        let items = collections::items(obj);
        out.push('[');
        for (i, v) in items.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            indent(out, pretty, level + 1);
            if !write(out, *v, opts, level + 1) {
                return false;
            }
        }
        if !items.is_empty() {
            indent(out, pretty, level);
        }
        out.push(']');
        return true;
    }
    false
}

/// `obj` (a property-list-like tree of dictionaries, arrays, strings,
/// numbers and NSNull) as compact JSON text, or `None` if part of it has
/// no JSON form.
pub(crate) fn text_from_object(obj: Id) -> Option<String> {
    let mut out = String::new();
    write(&mut out, obj, 0, 0).then_some(out)
}

fn is_container(obj: Id) -> bool {
    objc::is_kind_of(obj, "NSArray") || objc::is_kind_of(obj, "NSDictionary")
}

fn set_error(m: &mut dyn Machine, out: u64, what: &str) -> Result<()> {
    if out != 0 {
        let e = super::error::error(m, "NSCocoaErrorDomain", 3840, Some(what))?;
        // SAFETY: the app passes an NSError ** to fill.
        unsafe { mem::write(out, e) };
    }
    Ok(())
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

pub(crate) fn setup(nsobject: Class) {
    let cls = objc::define_class("NSJSONSerialization", Some(nsobject), false);
    // + JSONObjectWithData:options:error:
    objc::add_class_method(cls, "JSONObjectWithData:options:error:", |m| {
        let (data, opts, err) = (m.x(2), m.x(3), m.x(4));
        let bytes = nsdata::bytes(m, data)?;
        // Skip a UTF-8 byte order mark.
        let s = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
        let mut p = Parser { s, i: 0 };
        let parsed = p.value(0).filter(|_| {
            p.ws();
            p.i == s.len()
        });
        // NSJSONReadingMutableContainers 1, FragmentsAllowed 4.
        match parsed {
            Some(j) if opts & 4 != 0 || matches!(j, Json::Array(_) | Json::Object(_)) => {
                let v = build(m, &j, opts & 1 != 0)?;
                ret(m, v)
            }
            _ => {
                set_error(
                    m,
                    err,
                    "The data couldn’t be read because it isn’t in the correct format.",
                )?;
                ret(m, 0)
            }
        }
    });
    objc::add_class_method(cls, "dataWithJSONObject:options:error:", |m| {
        let (obj, opts, err) = (m.x(2), m.x(3), m.x(4));
        let mut out = String::new();
        let ok = (opts & FRAGMENTS != 0 || is_container(obj)) && write(&mut out, obj, opts, 0);
        if !ok {
            set_error(m, err, "Invalid object for JSON.")?;
            return ret(m, 0);
        }
        ret(m, nsdata::data(out.as_bytes()))
    });
    objc::add_class_method(cls, "isValidJSONObject:", |m| {
        let obj = m.x(2);
        let mut out = String::new();
        let ok = is_container(obj) && write(&mut out, obj, 0, 0);
        ret(m, ok as u64)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Option<Json> {
        let mut p = Parser {
            s: s.as_bytes(),
            i: 0,
        };
        let v = p.value(0)?;
        p.ws();
        (p.i == s.len()).then_some(v)
    }

    #[test]
    fn parses_nested_values_and_escapes() {
        let Some(Json::Object(e)) =
            parse(r#" {"a": [1, 2.5, true, null], "b\u00e9\ud83d\ude00": "x\/y"} "#)
        else {
            panic!("not an object");
        };
        assert_eq!(e[0].0, "a");
        let Json::Array(items) = &e[0].1 else {
            panic!()
        };
        assert!(matches!(items[0], Json::Number(n) if !n.is_float() && n.as_i64() == 1));
        assert!(matches!(items[1], Json::Number(n) if n.as_f64() == 2.5));
        assert!(matches!(items[2], Json::Bool(true)));
        assert!(matches!(items[3], Json::Null));
        assert_eq!(e[1].0, "b\u{e9}\u{1f600}");
        assert!(matches!(&e[1].1, Json::String(s) if s == "x/y"));
    }

    #[test]
    fn rejects_trailing_text_and_bad_literals() {
        assert!(parse("[1] x").is_none());
        assert!(parse("tru").is_none());
        assert!(parse("[1,]").is_none());
    }

    #[test]
    fn writes_strings_and_numbers_as_foundation_does() {
        let mut out = String::new();
        write_string(&mut out, "a/\"\n", true);
        assert_eq!(out, r#""a\/\"\n""#);
        let mut out = String::new();
        write_number(&mut out, Number::double(3.0));
        write_number(&mut out, Number::double(0.5));
        assert_eq!(out, "30.5");
    }
}
