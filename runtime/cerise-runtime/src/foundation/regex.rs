//! `NSRegularExpression`, `NSTextCheckingResult`, and NSString's search and
//! replace with `NSRegularExpressionSearch`.
//!
//! Patterns are ICU's syntax; `fancy-regex` reads the same syntax for what
//! apps use (classes, groups, alternation, quantifiers, anchors,
//! lookaround, backreferences, inline flags). Ranges are in UTF-16 units,
//! as NSString counts them.

use std::collections::HashMap;
use std::sync::Arc;

use cerise_abi::{HostFn, Machine, Result};
use fancy_regex::Regex;

use super::{props, string, string_value};
use crate::mem;
use crate::objc::{self, Class, Id};

const NOT_FOUND: u64 = i64::MAX as u64;

// NSRegularExpressionOptions.
const CASE_INSENSITIVE: u64 = 1 << 0;
const ALLOW_COMMENTS: u64 = 1 << 1;
const IGNORE_METACHARACTERS: u64 = 1 << 2;
const DOT_MATCHES_LINE_SEPARATORS: u64 = 1 << 3;
const ANCHORS_MATCH_LINES: u64 = 1 << 4;

// NSMatchingOptions.
const MATCHING_ANCHORED: u64 = 1 << 2;

/// `NSTextCheckingTypeRegularExpression`.
const TYPE_REGULAR_EXPRESSION: u64 = 1 << 10;

/// `NSFormattingError`, the code of an invalid pattern's error.
const FORMATTING_ERROR: i64 = 2048;

crate::process_local! {
    static CACHE: std::sync::Mutex<HashMap<(String, u64), Option<Arc<Regex>>>> =
        std::sync::Mutex::new(HashMap::new());
}

/// `pattern` compiled with `NSRegularExpressionOptions`, or `None` when it
/// isn't a valid pattern.
pub(crate) fn compile(pattern: &str, options: u64) -> Option<Arc<Regex>> {
    let key = (pattern.to_owned(), options);
    if let Some(r) = CACHE.with(|c| c.lock().unwrap().get(&key).cloned()) {
        return r;
    }
    let mut flags = String::new();
    for (bit, f) in [
        (CASE_INSENSITIVE, 'i'),
        (ALLOW_COMMENTS, 'x'),
        (DOT_MATCHES_LINE_SEPARATORS, 's'),
        (ANCHORS_MATCH_LINES, 'm'),
    ] {
        if options & bit != 0 {
            flags.push(f);
        }
    }
    let body = if options & IGNORE_METACHARACTERS != 0 {
        fancy_regex::escape(pattern).into_owned()
    } else {
        pattern.to_owned()
    };
    let source = if flags.is_empty() {
        body
    } else {
        format!("(?{flags}){body}")
    };
    let r = Regex::new(&source).ok().map(Arc::new);
    CACHE.with(|c| c.lock().unwrap().insert(key, r.clone()));
    r
}

/// A match: each group's range in UTF-16 units, `None` for a group that
/// took no part.
pub(crate) type Groups = Vec<Option<(usize, usize)>>;

/// The matches of `re` in `hay[start..end]`, at most `limit`. With
/// `anchored`, each match must start where the last ended (the first at
/// `start`).
pub(crate) fn matches(
    re: &Regex,
    hay: &[u16],
    start: usize,
    end: usize,
    anchored: bool,
    limit: usize,
) -> Vec<Groups> {
    let end = end.min(hay.len());
    let start = start.min(end);
    let text = String::from_utf16_lossy(&hay[start..end]);
    // The UTF-16 offset of each byte offset that starts a character.
    let mut at = vec![0usize; text.len() + 1];
    let mut u = 0;
    for (b, c) in text.char_indices() {
        at[b] = u;
        u += c.len_utf16();
    }
    at[text.len()] = u;
    let mut out = Vec::new();
    let mut next = 0usize;
    for caps in re.captures_iter(&text) {
        let Ok(caps) = caps else { break };
        let whole = caps.get(0).map(|m| (m.start(), m.end()));
        if anchored && whole.map(|w| w.0) != Some(next) {
            break;
        }
        next = whole.map_or(next, |w| w.1);
        out.push(
            (0..caps.len())
                .map(|i| {
                    caps.get(i)
                        .map(|m| (start + at[m.start()], at[m.end()] - at[m.start()]))
                })
                .collect(),
        );
        if out.len() >= limit {
            break;
        }
    }
    out
}

/// `template` with `$n` replaced by group `n`'s text and `\` escaping the
/// next character, as `NSRegularExpression` expands templates.
pub(crate) fn expand(template: &[u16], hay: &[u16], groups: &Groups) -> Vec<u16> {
    let mut out = Vec::new();
    let mut i = 0;
    let digit = |u: u16| (b'0' as u16..=b'9' as u16).contains(&u);
    while i < template.len() {
        let c = template[i];
        if c == b'\\' as u16 && i + 1 < template.len() {
            out.push(template[i + 1]);
            i += 2;
        } else if c == b'$' as u16 && i + 1 < template.len() && digit(template[i + 1]) {
            // The longest group number that exists, digit by digit.
            let mut n = (template[i + 1] - b'0' as u16) as usize;
            i += 2;
            while i < template.len() && digit(template[i]) {
                let longer = n * 10 + (template[i] - b'0' as u16) as usize;
                if longer >= groups.len() {
                    break;
                }
                n = longer;
                i += 1;
            }
            if let Some(Some((l, len))) = groups.get(n) {
                out.extend_from_slice(&hay[*l..*l + *len]);
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// `hay` with every match in `start..end` replaced by `template`, and the
/// number of matches.
pub(crate) fn replace(
    re: &Regex,
    hay: &[u16],
    start: usize,
    end: usize,
    anchored: bool,
    template: &[u16],
) -> (Vec<u16>, usize) {
    let found = matches(re, hay, start, end, anchored, usize::MAX);
    let mut out = Vec::with_capacity(hay.len());
    let mut i = 0;
    for g in &found {
        let Some((l, n)) = g[0] else { continue };
        out.extend_from_slice(&hay[i..l]);
        out.extend(expand(template, hay, g));
        i = l + n;
    }
    out.extend_from_slice(&hay[i..]);
    (out, found.len())
}

// ---- NSRegularExpression --------------------------------------------------------

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn units(obj: Id) -> Vec<u16> {
    string_value(obj)
        .unwrap_or_default()
        .encode_utf16()
        .collect()
}

/// The receiver's compiled pattern.
fn regex_of(obj: Id) -> Option<Arc<Regex>> {
    let pattern = string_value(props::get(obj, "pattern"))?;
    compile(&pattern, props::get(obj, "options"))
}

/// The string, options and range arguments of a `...InString:options:range:`
/// message: the haystack and the range it searches, clamped.
fn search_args(m: &dyn Machine) -> (Vec<u16>, u64, usize, usize) {
    let hay = units(m.x(2));
    let (l, n) = (m.x(4) as usize, m.x(5) as usize);
    let end = l.saturating_add(n).min(hay.len());
    (hay, m.x(3), l.min(end), end)
}

/// A new autoreleased `NSTextCheckingResult` for `groups`, found by `re`.
fn result(m: &mut dyn Machine, re: Id, groups: &Groups) -> Result<Id> {
    let cls = objc::class_named("NSTextCheckingResult").unwrap_or(0);
    let obj = objc::create_instance(cls);
    props::set_raw(obj, "numberOfRanges", groups.len() as u64);
    for (i, g) in groups.iter().enumerate() {
        let (l, n) = g.map_or((NOT_FOUND, 0), |(l, n)| (l as u64, n as u64));
        props::set_raw(obj, &format!("_loc{i}"), l);
        props::set_raw(obj, &format!("_len{i}"), n);
    }
    props::set_object(m, obj, "regularExpression", re)?;
    Ok(objc::autorelease(obj))
}

fn found(m: &mut dyn Machine, limit: usize) -> Option<(Vec<u16>, Vec<Groups>)> {
    let re = regex_of(m.x(0))?;
    let (hay, options, start, end) = search_args(m);
    let all = matches(
        &re,
        &hay,
        start,
        end,
        options & MATCHING_ANCHORED != 0,
        limit,
    );
    Some((hay, all))
}

/// `initWithPattern:options:error:`: nil, and an error, for a pattern that
/// doesn't compile.
fn init(m: &mut dyn Machine) -> Result<()> {
    let (obj, pattern, options, error_out) = (m.x(0), m.x(2), m.x(3), m.x(4));
    let text = string_value(pattern);
    if text.as_deref().and_then(|p| compile(p, options)).is_none() {
        if error_out != 0 {
            let desc = format!("The value “{}” is invalid.", text.unwrap_or_default());
            let e =
                super::error::error(m, super::error::COCOA_DOMAIN, FORMATTING_ERROR, Some(&desc))?;
            // SAFETY: the caller's NSError ** out-parameter.
            unsafe { mem::write::<u64>(error_out, e) };
        }
        objc::release(m, obj)?;
        return ret(m, 0);
    }
    let copy = objc::send(m, pattern, "copy", &[])?;
    props::set_object(m, obj, "pattern", copy)?;
    objc::release(m, copy)?;
    props::set_raw(obj, "options", options);
    ret(m, obj)
}

fn enumerate(m: &mut dyn Machine) -> Result<()> {
    let (obj, block) = (m.x(0), m.x(6));
    let Some((_, all)) = found(m, usize::MAX) else {
        return Ok(());
    };
    if block == 0 {
        return Ok(());
    }
    let stop = mem::alloc(8);
    // SAFETY: just allocated.
    unsafe { mem::write::<u8>(stop, 0) };
    for g in &all {
        let r = result(m, obj, g)?;
        crate::blocks::invoke(m, block, &[r, 0, stop])?;
        // SAFETY: the block may have set it.
        if unsafe { mem::read::<u8>(stop) } != 0 {
            break;
        }
    }
    mem::free(stop);
    Ok(())
}

/// `escapedPatternForString:`: `s` with every metacharacter escaped.
fn escaped_pattern(m: &mut dyn Machine) -> Result<()> {
    let s = string_value(m.x(2)).unwrap_or_default();
    ret(m, string(&fancy_regex::escape(&s)))
}

/// `escapedTemplateForString:`: `s` with `$` and `\` escaped.
fn escaped_template(m: &mut dyn Machine) -> Result<()> {
    let s = string_value(m.x(2)).unwrap_or_default();
    let mut out = String::new();
    for c in s.chars() {
        if c == '$' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    ret(m, string(&out))
}

fn setup_regular_expression(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = objc::class_named("NSRegularExpression")
        .unwrap_or_else(|| define_class("NSRegularExpression", Some(nsobject), true));
    props::copies(cls, &["pattern"]);
    props::scalars(cls, &[("options", 0)]);
    im(cls, "initWithPattern:options:error:", init);
    cm(cls, "regularExpressionWithPattern:options:error:", |m| {
        let (cls, args) = (m.x(0), [m.x(2), m.x(3), m.x(4)]);
        let obj = objc::send(m, cls, "alloc", &[])?;
        let obj = objc::send(m, obj, "initWithPattern:options:error:", &args)?;
        ret(m, objc::autorelease(obj))
    });
    cm(cls, "escapedPatternForString:", escaped_pattern);
    cm(cls, "escapedTemplateForString:", escaped_template);
    for (sel, f) in [
        (
            "numberOfCaptureGroups",
            (|m: &mut dyn Machine| {
                let n = regex_of(m.x(0)).map_or(0, |r| r.captures_len().saturating_sub(1));
                ret(m, n as u64)
            }) as HostFn,
        ),
        (
            "enumerateMatchesInString:options:range:usingBlock:",
            enumerate,
        ),
        ("matchesInString:options:range:", |m| {
            let obj = m.x(0);
            let all = found(m, usize::MAX).map(|f| f.1).unwrap_or_default();
            let mut items = Vec::with_capacity(all.len());
            for g in &all {
                items.push(result(m, obj, g)?);
            }
            ret(m, super::collections::array(&items))
        }),
        ("numberOfMatchesInString:options:range:", |m| {
            let n = found(m, usize::MAX).map_or(0, |f| f.1.len());
            ret(m, n as u64)
        }),
        ("firstMatchInString:options:range:", |m| {
            let obj = m.x(0);
            match found(m, 1).and_then(|f| f.1.into_iter().next()) {
                Some(g) => {
                    let r = result(m, obj, &g)?;
                    ret(m, r)
                }
                None => ret(m, 0),
            }
        }),
        ("rangeOfFirstMatchInString:options:range:", |m| {
            let (l, n) = found(m, 1)
                .and_then(|f| f.1.into_iter().next())
                .and_then(|g| g[0])
                .map_or((NOT_FOUND, 0), |(l, n)| (l as u64, n as u64));
            m.set_x(1, n);
            ret(m, l)
        }),
        (
            "stringByReplacingMatchesInString:options:range:withTemplate:",
            |m| {
                let Some(re) = regex_of(m.x(0)) else {
                    let s = m.x(2);
                    return ret(m, s);
                };
                let (hay, options, start, end) = search_args(m);
                let template = units(m.x(6));
                let (out, _) = replace(
                    &re,
                    &hay,
                    start,
                    end,
                    options & MATCHING_ANCHORED != 0,
                    &template,
                );
                ret(m, string(&String::from_utf16_lossy(&out)))
            },
        ),
        ("replaceMatchesInString:options:range:withTemplate:", |m| {
            let Some(re) = regex_of(m.x(0)) else {
                return ret(m, 0);
            };
            let target = m.x(2);
            let (hay, options, start, end) = search_args(m);
            let template = units(m.x(6));
            let (out, n) = replace(
                &re,
                &hay,
                start,
                end,
                options & MATCHING_ANCHORED != 0,
                &template,
            );
            let s = string(&String::from_utf16_lossy(&out));
            objc::send(m, target, "setString:", &[s])?;
            ret(m, n as u64)
        }),
        (
            "replacementStringForResult:inString:offset:template:",
            |m| {
                let (res, s, offset, template) = (m.x(2), m.x(3), m.x(4) as i64, m.x(5));
                let hay = units(s);
                let n = props::get(res, "numberOfRanges") as usize;
                let groups: Groups = (0..n)
                    .map(|i| {
                        let l = props::get(res, &format!("_loc{i}"));
                        let len = props::get(res, &format!("_len{i}")) as usize;
                        (l != NOT_FOUND)
                            .then(|| ((l as i64 + offset).max(0) as usize, len))
                            .filter(|(l, len)| l + len <= hay.len())
                    })
                    .collect();
                let out = expand(&units(template), &hay, &groups);
                ret(m, string(&String::from_utf16_lossy(&out)))
            },
        ),
    ] {
        im(cls, sel, f);
    }
}

fn setup_text_checking_result(nsobject: Class) {
    use objc::{add_method as im, define_class};
    let cls = objc::class_named("NSTextCheckingResult")
        .unwrap_or_else(|| define_class("NSTextCheckingResult", Some(nsobject), true));
    props::scalars(cls, &[("numberOfRanges", 0)]);
    props::objects(cls, &["regularExpression"]);
    fn range_at(m: &mut dyn Machine, obj: Id, i: usize) -> Result<()> {
        let (l, n) = if i < props::get(obj, "numberOfRanges") as usize {
            (
                props::get(obj, &format!("_loc{i}")),
                props::get(obj, &format!("_len{i}")),
            )
        } else {
            (NOT_FOUND, 0)
        };
        m.set_x(1, n);
        ret(m, l)
    }
    for (sel, f) in [
        (
            "range",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                range_at(m, obj, 0)
            }) as HostFn,
        ),
        ("rangeAtIndex:", |m| {
            let (obj, i) = (m.x(0), m.x(2) as usize);
            range_at(m, obj, i)
        }),
        ("rangeWithName:", |m| {
            let obj = m.x(0);
            let name = string_value(m.x(2)).unwrap_or_default();
            let re = regex_of(props::get(obj, "regularExpression"));
            let i = re.and_then(|r| r.capture_names().position(|n| n == Some(name.as_str())));
            range_at(m, obj, i.unwrap_or(usize::MAX))
        }),
        ("resultType", |m| ret(m, TYPE_REGULAR_EXPRESSION)),
    ] {
        im(cls, sel, f);
    }
}

pub(crate) fn setup(nsobject: Class) {
    setup_regular_expression(nsobject);
    setup_text_checking_result(nsobject);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn finds_groups_in_utf16_units() {
        let re = compile("^(www|mobile|m)\\.", 0).unwrap();
        let hay = u("www.wikipedia.org");
        let all = matches(&re, &hay, 0, hay.len(), false, usize::MAX);
        assert_eq!(all, vec![vec![Some((0, 4)), Some((0, 3))]]);
        // Ranges count UTF-16 units, past characters outside the BMP.
        let hay = u("😀ab");
        let re = compile("b", 0).unwrap();
        assert_eq!(
            matches(&re, &hay, 0, hay.len(), false, 1)[0][0],
            Some((3, 1))
        );
    }

    #[test]
    fn options_and_templates() {
        let re = compile("AB", CASE_INSENSITIVE).unwrap();
        assert_eq!(matches(&re, &u("xaby"), 0, 4, false, 9).len(), 1);
        assert!(compile("(", 0).is_none());
        let re = compile("a.c", IGNORE_METACHARACTERS).unwrap();
        assert!(matches(&re, &u("abc"), 0, 3, false, 9).is_empty());
        let re = compile("(\\w+)@(\\w+)", 0).unwrap();
        let hay = u("me@here, you@there");
        let (out, n) = replace(&re, &hay, 0, hay.len(), false, &u("$2\\$$1"));
        assert_eq!(
            (String::from_utf16_lossy(&out), n),
            ("here$me, there$you".into(), 2)
        );
    }
}
