//! NSAttributedString and NSMutableAttributedString.
//!
//! The text is kept as UTF-16, as NSString indexes it, with runs of
//! attribute dictionaries covering it end to end. Adjacent runs that share
//! a dictionary merge.

use cerise_abi::{HostFn, Machine, Result};

use super::collections::{self, entries, new_dictionary_of};
use super::{exception, new_string, string_value};
use crate::objc::{self, Class, Id, Payload};

#[derive(Default, Clone)]
pub struct AttrData {
    pub text: Vec<u16>,
    /// `(length, attributes)` covering `text`; each dictionary retained.
    pub runs: Vec<(usize, Id)>,
}

impl Payload for AttrData {
    fn references(&self) -> Vec<Id> {
        self.runs.iter().map(|r| r.1).collect()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl AttrData {
    /// The run boundaries as `(start, end, attributes)`.
    pub fn spans(&self) -> Vec<(usize, usize, Id)> {
        let mut at = 0;
        self.runs
            .iter()
            .map(|&(len, a)| {
                let s = (at, at + len, a);
                at += len;
                s
            })
            .collect()
    }

    /// The attributes at `i` and their run's range.
    pub fn at(&self, i: usize) -> Option<(Id, usize, usize)> {
        self.spans()
            .into_iter()
            .find(|&(s, e, _)| i >= s && i < e)
            .map(|(s, e, a)| (a, s, e))
    }

    /// Splits the run containing `pos` so a run starts there. Returns the
    /// dictionaries that now need one more retain.
    fn split(&mut self, pos: usize) -> Option<Id> {
        let mut at = 0;
        for i in 0..self.runs.len() {
            let (len, a) = self.runs[i];
            if pos > at && pos < at + len {
                self.runs[i].0 = pos - at;
                self.runs.insert(i + 1, (at + len - pos, a));
                return Some(a);
            }
            at += len;
        }
        None
    }

    /// Indices of the runs inside `start..end`, after splitting at both ends.
    fn runs_in(&mut self, start: usize, end: usize) -> (Vec<usize>, Vec<Id>) {
        let mut retains = Vec::new();
        retains.extend(self.split(start));
        retains.extend(self.split(end));
        let mut at = 0;
        let mut out = Vec::new();
        for (i, &(len, _)) in self.runs.iter().enumerate() {
            if at >= start && at + len <= end && len > 0 {
                out.push(i);
            }
            at += len;
        }
        (out, retains)
    }

    /// Merges neighbouring runs with the same dictionary and drops empty
    /// runs. Returns dictionaries to release.
    fn coalesce(&mut self) -> Vec<Id> {
        let mut released = Vec::new();
        let mut out: Vec<(usize, Id)> = Vec::new();
        for &(len, a) in &self.runs {
            if len == 0 {
                released.push(a);
                continue;
            }
            match out.last_mut() {
                Some(last) if last.1 == a => {
                    last.0 += len;
                    released.push(a);
                }
                _ => out.push((len, a)),
            }
        }
        self.runs = out;
        released
    }
}

crate::process_local! {
    static CLASSES: crate::process::Cell<(Class, Class)> = const { crate::process::Cell::new((0, 0)) };
}

/// The attributed string's text and runs.
pub fn data(obj: Id) -> Option<AttrData> {
    objc::try_payload(obj, |d: &mut AttrData| d.clone())
}

fn edit<R>(obj: Id, f: impl FnOnce(&mut AttrData) -> R) -> R {
    objc::payload(obj, f)
}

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

/// A dictionary copy of `attrs` (or an empty one), retained.
fn own_attrs(m: &mut dyn Machine, attrs: Id) -> Result<Id> {
    let e = if attrs == 0 {
        Vec::new()
    } else {
        entries(attrs)
    };
    new_dictionary_of(m, collections::classes().dictionary, &e)
}

fn release_all(m: &mut dyn Machine, ids: Vec<Id>) -> Result<()> {
    for id in ids {
        objc::release(m, id)?;
    }
    Ok(())
}

fn retain_all(ids: &[Id]) {
    for &id in ids {
        objc::retain(id);
    }
}

fn set_contents(
    m: &mut dyn Machine,
    obj: Id,
    text: Vec<u16>,
    runs: Vec<(usize, Id)>,
) -> Result<()> {
    let old = edit(obj, |d| {
        let old = std::mem::take(&mut d.runs);
        d.text = text;
        d.runs = runs;
        old
    });
    release_all(m, old.into_iter().map(|r| r.1).collect())
}

fn check_range(
    m: &mut dyn Machine,
    obj: Id,
    start: u64,
    len: u64,
) -> Result<Option<(usize, usize)>> {
    let n = edit(obj, |d| d.text.len()) as u64;
    match start.checked_add(len) {
        Some(end) if end <= n => Ok(Some((start as usize, end as usize))),
        _ => {
            let sel = objc::sel_name(m.x(1));
            let reason = format!(
                "NSMutableRLEArray objectAtIndex:effectiveRange:: Out of bounds ({sel} {{{start}, {len}}} of {n})"
            );
            exception::raise(m, exception::RANGE, &reason)?;
            Ok(None)
        }
    }
}

fn write_range(p: u64, s: usize, e: usize) {
    if p != 0 {
        // SAFETY: the caller passes an NSRange pointer (or NULL).
        unsafe {
            crate::mem::write(p, s as u64);
            crate::mem::write(p + 8, (e - s) as u64);
        }
    }
}

fn value_for(attrs: Id, key: Id) -> Id {
    let k = string_value(key);
    entries(attrs)
        .into_iter()
        .find(|&(ek, _)| ek == key || (k.is_some() && string_value(ek) == k))
        .map_or(0, |e| e.1)
}

// ---- Initialising ---------------------------------------------------------------

fn init_with(m: &mut dyn Machine, obj: Id, text: Vec<u16>, attrs: Id) -> Result<()> {
    let runs = if text.is_empty() {
        Vec::new()
    } else {
        vec![(text.len(), own_attrs(m, attrs)?)]
    };
    set_contents(m, obj, text, runs)?;
    ret(m, obj)
}

fn init_attributed(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    let d = data(other).unwrap_or_default();
    retain_all(&d.runs.iter().map(|r| r.1).collect::<Vec<_>>());
    set_contents(m, obj, d.text, d.runs)?;
    ret(m, obj)
}

fn copy_as(m: &mut dyn Machine, mutable: bool) -> Result<()> {
    let obj = m.x(0);
    let (imm, mt) = CLASSES.with(|c| c.get());
    let cls = if mutable { mt } else { imm };
    let copy = objc::create_instance(cls);
    let d = data(obj).unwrap_or_default();
    retain_all(&d.runs.iter().map(|r| r.1).collect::<Vec<_>>());
    set_contents(m, copy, d.text, d.runs)?;
    ret(m, copy)
}

// ---- Reading ------------------------------------------------------------------------

/// Whether `i` is index 0 of an empty string, where iOS answers with no
/// attributes over an empty range instead of raising: Firefox for iOS
/// reads the attributes at 0 of its settings' empty status strings.
fn empty_at_start(obj: Id, i: usize) -> bool {
    i == 0 && edit(obj, |d| d.text.is_empty())
}

fn attributes_at(m: &mut dyn Machine) -> Result<()> {
    let (obj, i, out) = (m.x(0), m.x(2) as usize, m.x(3));
    if empty_at_start(obj, i) {
        write_range(out, 0, 0);
        let none = collections::dictionary(m, &[])?;
        return ret(m, none);
    }
    match edit(obj, |d| d.at(i)) {
        Some((a, s, e)) => {
            write_range(out, s, e);
            ret(m, a)
        }
        None => {
            check_range(m, obj, i as u64, 1)?;
            ret(m, 0)
        }
    }
}

fn attribute_at(m: &mut dyn Machine) -> Result<()> {
    let (obj, key, i, out) = (m.x(0), m.x(2), m.x(3) as usize, m.x(4));
    if empty_at_start(obj, i) {
        write_range(out, 0, 0);
        return ret(m, 0);
    }
    let Some((_, _, _)) = edit(obj, |d| d.at(i)) else {
        check_range(m, obj, i as u64, 1)?;
        return ret(m, 0);
    };
    // The effective range spans neighbouring runs with the same value.
    let spans = edit(obj, |d| d.spans());
    let idx = spans
        .iter()
        .position(|&(s, e, _)| i >= s && i < e)
        .unwrap_or(0);
    let v = value_for(spans[idx].2, key);
    let same = |a: Id| value_for(a, key) == v;
    let mut s = idx;
    while s > 0 && same(spans[s - 1].2) {
        s -= 1;
    }
    let mut e = idx;
    while e + 1 < spans.len() && same(spans[e + 1].2) {
        e += 1;
    }
    write_range(out, spans[s].0, spans[e].1);
    ret(m, v)
}

/// `...longestEffectiveRange:inRange:`: the effective range, clipped.
fn longest(m: &mut dyn Machine, with_key: bool) -> Result<()> {
    let base = if with_key { 3 } else { 2 };
    let (obj, i, out, rs, rl) = (
        m.x(0),
        m.x(base) as usize,
        m.x(base + 1),
        m.x(base + 2) as usize,
        m.x(base + 3) as usize,
    );
    let key = if with_key { m.x(2) } else { 0 };
    let spans = edit(obj, |d| d.spans());
    let Some(idx) = spans.iter().position(|&(s, e, _)| i >= s && i < e) else {
        check_range(m, obj, i as u64, 1)?;
        return ret(m, 0);
    };
    let pick = |a: Id| if with_key { value_for(a, key) } else { a };
    let v = pick(spans[idx].2);
    let same = |a: Id| {
        let w = pick(a);
        w == v || (!with_key && entries(w) == entries(v))
    };
    let mut s = idx;
    while s > 0 && spans[s - 1].1 > rs && same(spans[s - 1].2) {
        s -= 1;
    }
    let mut e = idx;
    while e + 1 < spans.len() && spans[e + 1].0 < rs + rl && same(spans[e + 1].2) {
        e += 1;
    }
    write_range(out, spans[s].0.max(rs), spans[e].1.min(rs + rl));
    ret(m, v)
}

/// `enumerateAttributesInRange:options:usingBlock:` and
/// `enumerateAttribute:inRange:options:usingBlock:`. The block gets
/// `(value, NSRange, BOOL *stop)`; reverse order is option bit 1.
fn enumerate(m: &mut dyn Machine, with_key: bool) -> Result<()> {
    let base = if with_key { 3 } else { 2 };
    let (obj, rs, rl, opts, block) = (
        m.x(0),
        m.x(base) as usize,
        m.x(base + 1) as usize,
        m.x(base + 2),
        m.x(base + 3),
    );
    let key = if with_key { m.x(2) } else { 0 };
    let mut pieces: Vec<(usize, usize, Id)> = Vec::new();
    for (s, e, a) in edit(obj, |d| d.spans()) {
        let (s, e) = (s.max(rs), e.min(rs + rl));
        if s >= e {
            continue;
        }
        let v = if with_key { value_for(a, key) } else { a };
        // Longest effective ranges: join runs whose values match.
        match pieces.last_mut() {
            Some(last)
                if last.1 == s && (last.2 == v || (!with_key && entries(last.2) == entries(v))) =>
            {
                last.1 = e
            }
            _ => pieces.push((s, e, v)),
        }
    }
    if opts & 2 != 0 {
        pieces.reverse();
    }
    let stop = crate::mem::leak(8);
    for (s, e, v) in pieces {
        // SAFETY: fresh 8-byte allocation.
        unsafe { crate::mem::write(stop, 0u8) };
        crate::blocks::invoke(m, block, &[v, s as u64, (e - s) as u64, stop])?;
        // SAFETY: as above.
        if unsafe { crate::mem::read::<u8>(stop) } != 0 {
            break;
        }
    }
    Ok(())
}

fn substring(m: &mut dyn Machine) -> Result<()> {
    let (obj, start, len) = (m.x(0), m.x(2), m.x(3));
    let Some((s, e)) = check_range(m, obj, start, len)? else {
        return Ok(());
    };
    let d = data(obj).unwrap_or_default();
    let mut runs = Vec::new();
    for (rs, re, a) in d.spans() {
        let (a0, a1) = (rs.max(s), re.min(e));
        if a0 < a1 {
            objc::retain(a);
            runs.push((a1 - a0, a));
        }
    }
    let (imm, _) = CLASSES.with(|c| c.get());
    let out = objc::create_instance(imm);
    set_contents(m, out, d.text[s..e].to_vec(), runs)?;
    ret(m, objc::autorelease(out))
}

fn is_equal(m: &mut dyn Machine) -> Result<()> {
    let (a, b) = (m.x(0), m.x(2));
    let (Some(x), Some(y)) = (data(a), data(b)) else {
        return ret(m, (a == b) as u64);
    };
    if x.text != y.text {
        return ret(m, 0);
    }
    let (sx, sy) = (x.spans(), y.spans());
    // Compare attributes character run by character run.
    let mut cuts: Vec<usize> = sx.iter().chain(&sy).flat_map(|s| [s.0, s.1]).collect();
    cuts.sort_unstable();
    cuts.dedup();
    for w in cuts.windows(2) {
        let (ax, ay) = (x.at(w[0]).map(|v| v.0), y.at(w[0]).map(|v| v.0));
        let (ax, ay) = (ax.unwrap_or(0), ay.unwrap_or(0));
        if ax != ay && !collections::is_equal(m, ax, ay)? {
            return ret(m, 0);
        }
    }
    ret(m, 1)
}

// ---- Changing --------------------------------------------------------------------

/// Replaces `s..e` with `text`, whose characters get `attrs` (retained by
/// the caller) or inherit them from the text around the change.
fn replace(
    m: &mut dyn Machine,
    obj: Id,
    s: usize,
    e: usize,
    text: Vec<u16>,
    attrs: Option<Vec<(usize, Id)>>,
) -> Result<()> {
    let mut d = data(obj).unwrap_or_default();
    // The attributes new characters inherit.
    let inherit = d
        .at(if s < e { s } else { s.saturating_sub(1) })
        .or_else(|| d.at(e))
        .map(|v| v.0);
    let mut released = Vec::new();
    let (inside, retains) = d.runs_in(s, e);
    retain_all(&retains);
    // Where the new runs go: in place of the replaced ones, or at the run
    // boundary at `s`.
    let pos = inside.first().copied().unwrap_or_else(|| {
        let mut at = 0;
        d.runs
            .iter()
            .position(|&(len, _)| {
                let here = at == s;
                at += len;
                here
            })
            .unwrap_or(d.runs.len())
    });
    for &i in inside.iter().rev() {
        released.push(d.runs.remove(i).1);
    }
    let new_runs = match attrs {
        Some(r) => r,
        None => match inherit {
            Some(a) if !text.is_empty() => vec![(text.len(), objc::retain(a))],
            None if !text.is_empty() => vec![(text.len(), own_attrs(m, 0)?)],
            _ => Vec::new(),
        },
    };
    for (k, r) in new_runs.into_iter().enumerate() {
        d.runs.insert(pos + k, r);
    }
    d.text.splice(s..e, text);
    released.extend(d.coalesce());
    edit(obj, |o| {
        o.text = d.text;
        o.runs = d.runs;
    });
    release_all(m, released)
}

/// Edits a run's attribute entries.
type EntryEdit<'a> = dyn Fn(&mut Vec<(Id, Id)>) + 'a;

/// Applies `f` to the attribute entries of each run in `s..e`.
fn change_attrs(m: &mut dyn Machine, obj: Id, s: usize, e: usize, f: &EntryEdit) -> Result<()> {
    let mut d = data(obj).unwrap_or_default();
    let (inside, retains) = d.runs_in(s, e);
    retain_all(&retains);
    let mut released = Vec::new();
    for i in inside {
        let old = d.runs[i].1;
        let mut e = entries(old);
        f(&mut e);
        let new = new_dictionary_of(m, collections::classes().dictionary, &e)?;
        d.runs[i].1 = new;
        released.push(old);
    }
    released.extend(d.coalesce());
    edit(obj, |o| o.runs = d.runs);
    release_all(m, released)
}

fn same_key(a: Id, b: Id) -> bool {
    a == b || (string_value(a).is_some() && string_value(a) == string_value(b))
}

fn mutate(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let sel = objc::sel_name(m.x(1));
    match sel.as_str() {
        "setAttributes:range:" | "addAttributes:range:" => {
            let (attrs, start, len) = (m.x(2), m.x(3), m.x(4));
            let Some((s, e)) = check_range(m, obj, start, len)? else {
                return Ok(());
            };
            let add = if attrs == 0 {
                Vec::new()
            } else {
                entries(attrs)
            };
            let replace_all = sel.starts_with("set");
            change_attrs(m, obj, s, e, &|list| {
                if replace_all {
                    list.clear();
                }
                for &(k, v) in &add {
                    list.retain(|&(ek, _)| !same_key(ek, k));
                    list.push((k, v));
                }
            })
        }
        "addAttribute:value:range:" => {
            let (key, value, start, len) = (m.x(2), m.x(3), m.x(4), m.x(5));
            if value == 0 {
                return exception::raise(
                    m,
                    exception::INVALID_ARGUMENT,
                    "NSConcreteMutableAttributedString addAttribute:value:range:: nil value",
                );
            }
            let Some((s, e)) = check_range(m, obj, start, len)? else {
                return Ok(());
            };
            change_attrs(m, obj, s, e, &|list| {
                list.retain(|&(ek, _)| !same_key(ek, key));
                list.push((key, value));
            })
        }
        "removeAttribute:range:" => {
            let (key, start, len) = (m.x(2), m.x(3), m.x(4));
            let Some((s, e)) = check_range(m, obj, start, len)? else {
                return Ok(());
            };
            change_attrs(m, obj, s, e, &|list| {
                list.retain(|&(ek, _)| !same_key(ek, key))
            })
        }
        "replaceCharactersInRange:withString:" => {
            let (start, len, text) = (m.x(2), m.x(3), units(m.x(4)));
            let Some((s, e)) = check_range(m, obj, start, len)? else {
                return Ok(());
            };
            replace(m, obj, s, e, text, None)
        }
        "replaceCharactersInRange:withAttributedString:" => {
            let (start, len, other) = (m.x(2), m.x(3), m.x(4));
            let Some((s, e)) = check_range(m, obj, start, len)? else {
                return Ok(());
            };
            let o = data(other).unwrap_or_default();
            retain_all(&o.runs.iter().map(|r| r.1).collect::<Vec<_>>());
            replace(m, obj, s, e, o.text, Some(o.runs))
        }
        "insertAttributedString:atIndex:" => {
            let (other, i) = (m.x(2), m.x(3));
            let Some((s, _)) = check_range(m, obj, i, 0)? else {
                return Ok(());
            };
            let o = data(other).unwrap_or_default();
            retain_all(&o.runs.iter().map(|r| r.1).collect::<Vec<_>>());
            replace(m, obj, s, s, o.text, Some(o.runs))
        }
        "appendAttributedString:" => {
            let other = m.x(2);
            let n = edit(obj, |d| d.text.len());
            let o = data(other).unwrap_or_default();
            retain_all(&o.runs.iter().map(|r| r.1).collect::<Vec<_>>());
            replace(m, obj, n, n, o.text, Some(o.runs))
        }
        "deleteCharactersInRange:" => {
            let (start, len) = (m.x(2), m.x(3));
            let Some((s, e)) = check_range(m, obj, start, len)? else {
                return Ok(());
            };
            replace(m, obj, s, e, Vec::new(), Some(Vec::new()))
        }
        "setAttributedString:" => {
            let o = data(m.x(2)).unwrap_or_default();
            retain_all(&o.runs.iter().map(|r| r.1).collect::<Vec<_>>());
            set_contents(m, obj, o.text, o.runs)
        }
        _ => Ok(()),
    }
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_method as im, define_class};
    let imm = define_class("NSAttributedString", Some(nsobject), true);
    let mt = define_class("NSMutableAttributedString", Some(imm), true);
    CLASSES.with(|c| c.set((imm, mt)));
    for (sel, f) in [
        (
            "init",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                init_with(m, obj, Vec::new(), 0)
            }) as HostFn,
        ),
        ("initWithString:", |m| {
            let (obj, t) = (m.x(0), units(m.x(2)));
            init_with(m, obj, t, 0)
        }),
        ("initWithString:attributes:", |m| {
            let (obj, t, a) = (m.x(0), units(m.x(2)), m.x(3));
            init_with(m, obj, t, a)
        }),
        ("initWithAttributedString:", init_attributed),
        ("string", |m| {
            let t = edit(m.x(0), |d| d.text.clone());
            ret(
                m,
                objc::autorelease(new_string(&String::from_utf16_lossy(&t))),
            )
        }),
        ("length", |m| {
            let n = edit(m.x(0), |d| d.text.len());
            ret(m, n as u64)
        }),
        ("attributesAtIndex:effectiveRange:", attributes_at),
        ("attribute:atIndex:effectiveRange:", attribute_at),
        ("attributesAtIndex:longestEffectiveRange:inRange:", |m| {
            longest(m, false)
        }),
        ("attribute:atIndex:longestEffectiveRange:inRange:", |m| {
            longest(m, true)
        }),
        ("enumerateAttributesInRange:options:usingBlock:", |m| {
            enumerate(m, false)
        }),
        ("enumerateAttribute:inRange:options:usingBlock:", |m| {
            enumerate(m, true)
        }),
        ("attributedSubstringFromRange:", substring),
        ("isEqualToAttributedString:", is_equal),
        ("isEqual:", is_equal),
        ("hash", |m| {
            let n = edit(m.x(0), |d| d.text.len());
            ret(m, n as u64)
        }),
        ("copyWithZone:", |m| copy_as(m, false)),
        ("mutableCopyWithZone:", |m| copy_as(m, true)),
        ("description", |m| {
            let d = data(m.x(0)).unwrap_or_default();
            let mut s = String::new();
            for (a, b, attrs) in d.spans() {
                s.push_str(&String::from_utf16_lossy(&d.text[a..b]));
                s.push_str(&format!("{}\n", super::describe(attrs)));
            }
            ret(m, super::string(&s))
        }),
    ] {
        im(imm, sel, f);
    }
    // The immutable class's copy is itself.
    im(imm, "copyWithZone:", |m| {
        let obj = m.x(0);
        if objc::is_kind_of(obj, "NSMutableAttributedString") {
            return copy_as(m, false);
        }
        ret(m, objc::retain(obj))
    });
    for sel in [
        "setAttributes:range:",
        "addAttributes:range:",
        "addAttribute:value:range:",
        "removeAttribute:range:",
        "replaceCharactersInRange:withString:",
        "replaceCharactersInRange:withAttributedString:",
        "insertAttributedString:atIndex:",
        "appendAttributedString:",
        "deleteCharactersInRange:",
        "setAttributedString:",
    ] {
        im(mt, sel, mutate);
    }
    im(mt, "beginEditing", |_| Ok(()));
    im(mt, "endEditing", |_| Ok(()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitting_and_coalescing_keep_the_runs_covering_the_text() {
        let mut d = AttrData {
            text: "hello".encode_utf16().collect(),
            runs: vec![(5, 7)],
        };
        let (inside, retains) = d.runs_in(1, 3);
        assert_eq!(d.runs, vec![(1, 7), (2, 7), (2, 7)]);
        assert_eq!(inside, vec![1]);
        assert_eq!(retains, vec![7, 7]);
        let released = d.coalesce();
        assert_eq!(d.runs, vec![(5, 7)]);
        assert_eq!(released.len(), 2);
    }
}
