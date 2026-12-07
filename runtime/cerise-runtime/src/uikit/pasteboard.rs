//! `UIPasteboard`: the general pasteboard and named ones, each a list of
//! items, an item being values keyed by type identifier.
//!
//! Written from Apple's UIKit documentation. The pasteboards live in the
//! app: copying in the app and pasting back works, and nothing reaches the
//! host's clipboard. Strings, URLs, images and colours are stored under
//! the first identifier of their type list.

use std::collections::HashMap;

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, ret};
use crate::foundation::{self, collections, indexset, props};
use crate::objc::{self, Class, Id, Payload};

pub(crate) const STRING_TYPES: &[&str] =
    &["public.utf8-plain-text", "public.plain-text", "public.text"];
pub(crate) const URL_TYPES: &[&str] = &["public.url", "public.file-url"];
pub(crate) const IMAGE_TYPES: &[&str] = &["public.png", "public.jpeg", "public.image"];
pub(crate) const COLOR_TYPES: &[&str] = &["com.apple.uikit.color"];

/// An item: (type identifier, value) pairs, values retained.
type Item = Vec<(String, Id)>;

#[derive(Default)]
struct PasteboardData {
    items: Vec<Item>,
    changes: u64,
}

impl Payload for PasteboardData {
    fn references(&self) -> Vec<Id> {
        self.items.iter().flatten().map(|&(_, v)| v).collect()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

crate::process_local! {
    /// Pasteboards by name; they live as long as the app.
    static NAMED: std::sync::Mutex<HashMap<String, Id>> = std::sync::Mutex::new(HashMap::new());
}

const GENERAL: &str = "com.apple.UIKit.pboard.general";

fn items(obj: Id) -> Vec<Item> {
    objc::payload(obj, |d: &mut PasteboardData| d.items.clone())
}

/// Replaces the items (taking ownership of the new values) and releases
/// the old ones.
fn set_items(m: &mut dyn Machine, obj: Id, new: Vec<Item>) -> Result<()> {
    let old = objc::payload(obj, |d: &mut PasteboardData| {
        d.changes += 1;
        std::mem::replace(&mut d.items, new)
    });
    for (_, v) in old.into_iter().flatten() {
        objc::release(m, v)?;
    }
    Ok(())
}

fn append_items(obj: Id, new: Vec<Item>) {
    objc::payload(obj, |d: &mut PasteboardData| {
        d.changes += 1;
        d.items.extend(new);
    });
}

fn named(m: &mut dyn Machine, cls: Class, name: &str, create: bool) -> Result<Id> {
    if let Some(p) = NAMED.with(|n| n.lock().unwrap().get(name).copied()) {
        return Ok(p);
    }
    if !create {
        return Ok(0);
    }
    let p = objc::make_immortal(objc::create_instance(cls));
    let n = foundation::string(name);
    props::set_object(m, p, "name", n)?;
    NAMED.with(|n| n.lock().unwrap().insert(name.to_owned(), p));
    Ok(p)
}

/// The value an item holds for one of `types`.
fn value_in(item: &Item, types: &[&str]) -> Option<Id> {
    types
        .iter()
        .find_map(|t| item.iter().find(|(k, _)| k == t).map(|&(_, v)| v))
}

/// A value as `kind` ("string", "URL", "image", "color"), converting data
/// and strings where the type allows.
fn as_kind(m: &mut dyn Machine, v: Id, kind: &str) -> Result<Id> {
    match kind {
        "string" if objc::is_kind_of(v, "NSData") => {
            let bytes = foundation::data::bytes(m, v)?;
            Ok(foundation::string(&String::from_utf8_lossy(&bytes)))
        }
        "URL" if objc::is_kind_of(v, "NSString") => {
            let cls = objc::class_named("NSURL").unwrap_or(0);
            objc::send(m, cls, "URLWithString:", &[v])
        }
        _ => Ok(v),
    }
}

fn types_for(kind: &str) -> &'static [&'static str] {
    match kind {
        "string" => STRING_TYPES,
        "URL" => URL_TYPES,
        "image" => IMAGE_TYPES,
        _ => COLOR_TYPES,
    }
}

/// All values of `kind`, one per item that has one.
fn values(m: &mut dyn Machine, obj: Id, kind: &str) -> Result<Vec<Id>> {
    let mut out = Vec::new();
    for item in items(obj) {
        if let Some(v) = value_in(&item, types_for(kind)) {
            out.push(as_kind(m, v, kind)?);
        }
    }
    Ok(out)
}

/// Makes one item per value of `kind`, copying each value.
fn items_of(m: &mut dyn Machine, list: &[Id], kind: &str) -> Result<Vec<Item>> {
    let t = types_for(kind)[0].to_owned();
    let mut out = Vec::new();
    for &v in list {
        if v != 0 {
            let c = objc::send(m, v, "copy", &[])?;
            out.push(vec![(t.clone(), c)]);
        }
    }
    Ok(out)
}

/// An item from a dictionary of type identifier to value.
fn item_from(m: &mut dyn Machine, dict: Id) -> Result<Item> {
    let mut item = Vec::new();
    for (k, v) in collections::entries(dict) {
        if let Some(t) = foundation::string_value(k) {
            let c = objc::send(m, v, "copy", &[])?;
            item.push((t, c));
        }
    }
    Ok(item)
}

fn dict_of(m: &mut dyn Machine, item: &Item) -> Result<Id> {
    let entries: Vec<(Id, Id)> = item
        .iter()
        .map(|(k, v)| (foundation::string(k), *v))
        .collect();
    collections::dictionary(m, &entries)
}

/// The item indexes an item set selects; nil selects every item.
fn selected(obj: Id, set: Id) -> Vec<usize> {
    let n = items(obj).len();
    if set == 0 {
        return (0..n).collect();
    }
    indexset::indexes(set)
        .into_iter()
        .map(|i| i as usize)
        .filter(|&i| i < n)
        .collect()
}

fn type_strings(types: Id) -> Vec<String> {
    collections::items(types)
        .into_iter()
        .filter_map(foundation::string_value)
        .collect()
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("UIPasteboard", Some(foundation::nsobject()), true);
    props::objects(cls, &["name"]);
    for (sel, f) in [
        (
            "generalPasteboard",
            (|m: &mut dyn Machine| {
                let cls = m.x(0);
                let p = named(m, cls, GENERAL, true)?;
                ret(m, p)
            }) as HostFn,
        ),
        ("pasteboardWithName:create:", |m| {
            let (cls, name, create) = (m.x(0), m.x(2), bool_arg(m, 3));
            let name = foundation::string_value(name).unwrap_or_default();
            let p = named(m, cls, &name, create)?;
            ret(m, p)
        }),
        ("pasteboardWithUniqueName", |m| {
            let cls = m.x(0);
            let n = NAMED.with(|n| n.lock().unwrap().len());
            let name = format!("com.apple.UIKit.pboard.unique.{n}");
            let p = named(m, cls, &name, true)?;
            ret(m, p)
        }),
        ("removePasteboardWithName:", |m| {
            let name = foundation::string_value(m.x(2)).unwrap_or_default();
            if name != GENERAL {
                if let Some(p) = NAMED.with(|n| n.lock().unwrap().remove(&name)) {
                    set_items(m, p, Vec::new())?;
                }
            }
            Ok(())
        }),
    ] {
        cm(cls, sel, f);
    }

    for kind in ["string", "URL", "image", "color"] {
        let plural = match kind {
            "string" => "strings",
            "URL" => "URLs",
            "image" => "images",
            _ => "colors",
        };
        let cap = format!("{}{}", kind[..1].to_uppercase(), &kind[1..]);
        let has = format!("has{}", plural[..1].to_uppercase() + &plural[1..]);
        im(cls, kind, |m| {
            let (obj, sel) = (m.x(0), m.x(1));
            let kind = kind_of(&objc::sel_name(sel));
            let v = values(m, obj, kind)?.first().copied().unwrap_or(0);
            ret(m, v)
        });
        im(cls, plural, |m| {
            let (obj, sel) = (m.x(0), m.x(1));
            let kind = kind_of(&objc::sel_name(sel));
            let v = values(m, obj, kind)?;
            ret(
                m,
                if v.is_empty() {
                    0
                } else {
                    foundation::array(&v)
                },
            )
        });
        im(cls, &has, |m| {
            let (obj, sel) = (m.x(0), m.x(1));
            let kind = kind_of(&objc::sel_name(sel));
            let any = items(obj)
                .iter()
                .any(|i| value_in(i, types_for(kind)).is_some());
            ret(m, any as u64)
        });
        im(cls, &format!("set{cap}:"), |m| {
            let (obj, sel, v) = (m.x(0), m.x(1), m.x(2));
            let kind = kind_of(&objc::sel_name(sel));
            let new = items_of(m, &[v], kind)?;
            set_items(m, obj, new)
        });
        let plural_cap = plural[..1].to_uppercase() + &plural[1..];
        im(cls, &format!("set{plural_cap}:"), |m| {
            let (obj, sel, list) = (m.x(0), m.x(1), m.x(2));
            let kind = kind_of(&objc::sel_name(sel));
            let new = items_of(m, &collections::items(list), kind)?;
            set_items(m, obj, new)
        });
    }

    for (sel, f) in [
        (
            "changeCount",
            (|m: &mut dyn Machine| {
                let n = objc::payload(m.x(0), |d: &mut PasteboardData| d.changes);
                ret(m, n)
            }) as HostFn,
        ),
        ("numberOfItems", |m| {
            let n = items(m.x(0)).len() as u64;
            ret(m, n)
        }),
        ("items", |m| {
            let obj = m.x(0);
            let mut list = Vec::new();
            for item in items(obj) {
                list.push(dict_of(m, &item)?);
            }
            ret(m, foundation::array(&list))
        }),
        ("setItems:", |m| {
            let (obj, list) = (m.x(0), m.x(2));
            let mut new = Vec::new();
            for d in collections::items(list) {
                new.push(item_from(m, d)?);
            }
            set_items(m, obj, new)
        }),
        ("setItems:options:", |m| {
            // Local-only and expiry options change nothing: the
            // pasteboard never leaves the app.
            let (obj, list) = (m.x(0), m.x(2));
            let mut new = Vec::new();
            for d in collections::items(list) {
                new.push(item_from(m, d)?);
            }
            set_items(m, obj, new)
        }),
        ("addItems:", |m| {
            let (obj, list) = (m.x(0), m.x(2));
            let mut new = Vec::new();
            for d in collections::items(list) {
                new.push(item_from(m, d)?);
            }
            append_items(obj, new);
            Ok(())
        }),
        ("itemProviders", |m| ret(m, foundation::array(&[]))),
        ("setItemProviders:", |m| {
            let obj = m.x(0);
            set_items(m, obj, Vec::new())
        }),
        ("pasteboardTypes", |m| {
            let first = items(m.x(0)).into_iter().next().unwrap_or_default();
            let t: Vec<Id> = first.iter().map(|(k, _)| foundation::string(k)).collect();
            ret(m, foundation::array(&t))
        }),
        ("containsPasteboardTypes:", |m| {
            let (obj, types) = (m.x(0), type_strings(m.x(2)));
            let first = items(obj).into_iter().next().unwrap_or_default();
            let v = first.iter().any(|(k, _)| types.contains(k));
            ret(m, v as u64)
        }),
        ("containsPasteboardTypes:inItemSet:", |m| {
            let (obj, types, set) = (m.x(0), type_strings(m.x(2)), m.x(3));
            let all = items(obj);
            let v = selected(obj, set)
                .into_iter()
                .any(|i| all[i].iter().any(|(k, _)| types.contains(k)));
            ret(m, v as u64)
        }),
        ("pasteboardTypesForItemSet:", |m| {
            let (obj, set) = (m.x(0), m.x(2));
            let all = items(obj);
            let lists: Vec<Id> = selected(obj, set)
                .into_iter()
                .map(|i| {
                    let t: Vec<Id> = all[i].iter().map(|(k, _)| foundation::string(k)).collect();
                    foundation::array(&t)
                })
                .collect();
            ret(m, foundation::array(&lists))
        }),
        ("itemSetWithPasteboardTypes:", |m| {
            let (obj, types) = (m.x(0), type_strings(m.x(2)));
            let set = items(obj)
                .iter()
                .enumerate()
                .filter(|(_, item)| item.iter().any(|(k, _)| types.contains(k)))
                .map(|(i, _)| i as u64)
                .collect();
            ret(m, indexset::index_set(set))
        }),
        ("valueForPasteboardType:", |m| {
            let (obj, t) = (m.x(0), foundation::string_value(m.x(2)).unwrap_or_default());
            let first = items(obj).into_iter().next().unwrap_or_default();
            ret(m, value_in(&first, &[t.as_str()]).unwrap_or(0))
        }),
        ("dataForPasteboardType:", |m| {
            let (obj, t) = (m.x(0), foundation::string_value(m.x(2)).unwrap_or_default());
            let first = items(obj).into_iter().next().unwrap_or_default();
            let v = value_in(&first, &[t.as_str()]).unwrap_or(0);
            let d = as_data(v);
            ret(m, d)
        }),
        ("valuesForPasteboardType:inItemSet:", |m| {
            let (obj, t, set) = (
                m.x(0),
                foundation::string_value(m.x(2)).unwrap_or_default(),
                m.x(3),
            );
            let all = items(obj);
            let v: Vec<Id> = selected(obj, set)
                .into_iter()
                .filter_map(|i| value_in(&all[i], &[t.as_str()]))
                .collect();
            ret(m, foundation::array(&v))
        }),
        ("dataForPasteboardType:inItemSet:", |m| {
            let (obj, t, set) = (
                m.x(0),
                foundation::string_value(m.x(2)).unwrap_or_default(),
                m.x(3),
            );
            let all = items(obj);
            let v: Vec<Id> = selected(obj, set)
                .into_iter()
                .filter_map(|i| value_in(&all[i], &[t.as_str()]))
                .map(as_data)
                .filter(|&d| d != 0)
                .collect();
            ret(m, foundation::array(&v))
        }),
        ("setValue:forPasteboardType:", |m| {
            let (obj, v, t) = (
                m.x(0),
                m.x(2),
                foundation::string_value(m.x(3)).unwrap_or_default(),
            );
            let c = objc::send(m, v, "copy", &[])?;
            set_items(m, obj, vec![vec![(t, c)]])
        }),
        ("setData:forPasteboardType:", |m| {
            let (obj, v, t) = (
                m.x(0),
                m.x(2),
                foundation::string_value(m.x(3)).unwrap_or_default(),
            );
            let c = objc::send(m, v, "copy", &[])?;
            set_items(m, obj, vec![vec![(t, c)]])
        }),
        ("isPersistent", |m| ret(m, 1)),
    ] {
        im(cls, sel, f);
    }
}

/// A value as data: data itself, or a string's UTF-8 bytes.
fn as_data(v: Id) -> Id {
    if v == 0 {
        0
    } else if objc::is_kind_of(v, "NSData") {
        v
    } else if let Some(s) = foundation::string_value(v) {
        foundation::data::data(s.as_bytes())
    } else {
        0
    }
}

fn kind_of(sel: &str) -> &'static str {
    let s = sel
        .trim_start_matches("set")
        .trim_start_matches("has")
        .to_lowercase();
    if s.starts_with("string") {
        "string"
    } else if s.starts_with("url") {
        "URL"
    } else if s.starts_with("image") {
        "image"
    } else {
        "color"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selectors_name_their_kind() {
        assert_eq!(kind_of("setStrings:"), "string");
        assert_eq!(kind_of("hasURLs"), "URL");
        assert_eq!(kind_of("image"), "image");
        assert_eq!(kind_of("colors"), "color");
    }
}
