//! The keychain's item functions (`SecItemAdd`, `SecItemCopyMatching`,
//! `SecItemUpdate`, `SecItemDelete`) over an in-memory store that lasts as
//! long as the process.
//!
//! An item is its attributes and its data. A query matches an item when
//! every attribute it names is equal on the item; the `kSecReturn...`,
//! `kSecMatch...`, `kSecValue...` and `kSecUse...` keys say what to return
//! rather than what to match. Two items with the same class and primary
//! attributes (service and account, or server, protocol, port and path, and
//! the access group) are duplicates.

use std::sync::Mutex;

use cerise_abi::{HostFn, Machine, Result};

use crate::foundation::{self, collections, data as nsdata, string_value};
use crate::mem;
use crate::objc::{self, Id};

const ERR_SUCCESS: i32 = 0;
const ERR_PARAM: i32 = -50;
const ERR_DUPLICATE_ITEM: i32 = -25299;
const ERR_ITEM_NOT_FOUND: i32 = -25300;

/// Attributes that together identify an item within its class.
const PRIMARY: &[&str] = &[
    "kSecClass",
    "kSecAttrService",
    "kSecAttrAccount",
    "kSecAttrAccessGroup",
    "kSecAttrServer",
    "kSecAttrProtocol",
    "kSecAttrPort",
    "kSecAttrPath",
    "kSecAttrSecurityDomain",
    "kSecAttrAuthenticationType",
    "kSecAttrApplicationLabel",
    "kSecAttrApplicationTag",
    "kSecAttrKeyClass",
];

struct Item {
    /// Attribute keys (the constants' string values) and retained values.
    attrs: Vec<(String, Id)>,
    data: Vec<u8>,
}

crate::process_local! {
    static ITEMS: Mutex<Vec<Item>> = Mutex::new(Vec::new());
}

/// A query's or attribute dictionary's entries, by key string.
fn entries(dict: Id) -> Vec<(String, Id)> {
    if dict == 0 {
        return Vec::new();
    }
    collections::entries(dict)
        .into_iter()
        .filter_map(|(k, v)| Some((string_value(k)?, v)))
        .collect()
}

fn is_true(m: &mut dyn Machine, v: Id) -> Result<bool> {
    if v == 0 {
        return Ok(false);
    }
    Ok(objc::send(m, v, "boolValue", &[])? & 0xff != 0)
}

/// Whether `key` says what to return or how, rather than what to match.
fn is_control(key: &str) -> bool {
    ["kSecReturn", "kSecMatch", "kSecValue", "kSecUse"]
        .iter()
        .any(|p| key.starts_with(p))
}

fn attr<'a>(attrs: &'a [(String, Id)], key: &str) -> Option<&'a Id> {
    attrs.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

/// The indices of the items `query` matches.
fn matching(m: &mut dyn Machine, items: &[Item], query: &[(String, Id)]) -> Result<Vec<usize>> {
    let mut found = Vec::new();
    'items: for (i, item) in items.iter().enumerate() {
        for (k, v) in query {
            if is_control(k) {
                continue;
            }
            if k == "kSecAttrSynchronizable"
                && string_value(*v).as_deref() == Some("kSecAttrSynchronizableAny")
            {
                continue;
            }
            // An item without the attribute matches a query for "not
            // synchronizable", as the default.
            let have = attr(&item.attrs, k).copied();
            let equal = match have {
                Some(h) => collections::is_equal(m, h, *v)?,
                None if k == "kSecAttrSynchronizable" => !is_true(m, *v)?,
                None => false,
            };
            if !equal {
                continue 'items;
            }
        }
        found.push(i);
    }
    Ok(found)
}

fn set_attrs(m: &mut dyn Machine, item: &mut Item, attrs: &[(String, Id)]) -> Result<()> {
    for (k, v) in attrs {
        if k == "kSecValueData" {
            // Swift passes its own Data subclass: ask it for its bytes.
            item.data = nsdata::bytes(m, *v)?;
            continue;
        }
        if is_control(k) {
            continue;
        }
        objc::retain(*v);
        match item.attrs.iter_mut().find(|(ik, _)| ik == k) {
            Some(slot) => slot.1 = *v,
            None => item.attrs.push((k.clone(), *v)),
        }
    }
    Ok(())
}

fn status(m: &mut dyn Machine, s: i32) -> Result<()> {
    m.set_x(0, s as i64 as u64);
    Ok(())
}

/// `SecItemAdd(attributes, result)`.
fn add(m: &mut dyn Machine) -> Result<()> {
    let (dict, result) = (m.x(0), m.x(1));
    let attrs = entries(dict);
    if attr(&attrs, "kSecClass").is_none() {
        return status(m, ERR_PARAM);
    }
    let primary: Vec<(String, Id)> = attrs
        .iter()
        .filter(|(k, _)| PRIMARY.contains(&k.as_str()))
        .cloned()
        .collect();
    let duplicate = ITEMS.with(|items| {
        let items = items.lock().unwrap();
        // Items that lack one of the new item's primary attributes differ.
        let mut dup = false;
        for item in items.iter() {
            let same_keys = PRIMARY
                .iter()
                .all(|k| attr(&item.attrs, k).is_some() == attr(&primary, k).is_some());
            if same_keys {
                dup = true;
                for (k, v) in &primary {
                    let h = *attr(&item.attrs, k).unwrap();
                    if !matches!(collections::is_equal(m, h, *v), Ok(true)) {
                        dup = false;
                        break;
                    }
                }
                if dup {
                    break;
                }
            }
        }
        dup
    });
    if duplicate {
        return status(m, ERR_DUPLICATE_ITEM);
    }
    let mut item = Item {
        attrs: Vec::new(),
        data: Vec::new(),
    };
    set_attrs(m, &mut item, &attrs)?;
    if result != 0 {
        // SAFETY: a `CFTypeRef *`.
        unsafe { mem::write::<u64>(result, 0) };
    }
    ITEMS.with(|items| items.lock().unwrap().push(item));
    status(m, ERR_SUCCESS)
}

/// What `SecItemCopyMatching` returns for one item.
fn result_for(m: &mut dyn Machine, item: &Item, data: bool, attributes: bool) -> Result<Id> {
    if !attributes {
        return Ok(nsdata::new_data(&item.data));
    }
    let mut pairs: Vec<(Id, Id)> = item
        .attrs
        .iter()
        .map(|(k, v)| (foundation::string(k), *v))
        .collect();
    if data {
        pairs.push((
            foundation::string("kSecValueData"),
            nsdata::data(&item.data),
        ));
    }
    let d = collections::dictionary(m, &pairs)?;
    Ok(objc::retain(d))
}

/// A matching item's attributes and data.
type Found = (Vec<(String, Id)>, Vec<u8>);

/// `SecItemCopyMatching(query, result)`.
fn copy_matching(m: &mut dyn Machine) -> Result<()> {
    let (dict, result) = (m.x(0), m.x(1));
    let query = entries(dict);
    let want_data = match attr(&query, "kSecReturnData") {
        Some(&v) => is_true(m, v)?,
        None => false,
    };
    let want_attrs = match attr(&query, "kSecReturnAttributes") {
        Some(&v) => is_true(m, v)?,
        None => false,
    };
    let all = attr(&query, "kSecMatchLimit")
        .and_then(|&v| string_value(v))
        .is_some_and(|s| s == "kSecMatchLimitAll");
    let found: Vec<Found> = {
        let items = ITEMS.with(|items| {
            items
                .lock()
                .unwrap()
                .iter()
                .map(|i| (i.attrs.clone(), i.data.clone()))
                .collect::<Vec<_>>()
        });
        let as_items: Vec<Item> = items
            .into_iter()
            .map(|(attrs, data)| Item { attrs, data })
            .collect();
        let idx = matching(m, &as_items, &query)?;
        idx.into_iter()
            .map(|i| (as_items[i].attrs.clone(), as_items[i].data.clone()))
            .collect()
    };
    if found.is_empty() {
        if result != 0 {
            // SAFETY: a `CFTypeRef *`.
            unsafe { mem::write::<u64>(result, 0) };
        }
        return status(m, ERR_ITEM_NOT_FOUND);
    }
    if result != 0 {
        let value = if !want_data && !want_attrs {
            0
        } else if all {
            let mut objs = Vec::new();
            for (attrs, data) in &found {
                let item = Item {
                    attrs: attrs.clone(),
                    data: data.clone(),
                };
                let r = result_for(m, &item, want_data, want_attrs)?;
                objs.push(objc::autorelease(r));
            }
            objc::retain(collections::array(&objs))
        } else {
            let (attrs, data) = &found[0];
            let item = Item {
                attrs: attrs.clone(),
                data: data.clone(),
            };
            result_for(m, &item, want_data, want_attrs)?
        };
        // SAFETY: a `CFTypeRef *`; the caller owns the result.
        unsafe { mem::write::<u64>(result, value) };
    }
    status(m, ERR_SUCCESS)
}

/// `SecItemUpdate(query, attributesToUpdate)`.
fn update(m: &mut dyn Machine) -> Result<()> {
    let (query, changes) = (entries(m.x(0)), entries(m.x(1)));
    let mut items = ITEMS.with(|items| std::mem::take(&mut *items.lock().unwrap()));
    let found = matching(m, &items, &query);
    if let Ok(found) = &found {
        for &i in found {
            set_attrs(m, &mut items[i], &changes)?;
        }
    }
    let count = found.as_ref().map_or(0, Vec::len);
    ITEMS.with(|all| {
        let mut all = all.lock().unwrap();
        items.append(&mut all);
        *all = items;
    });
    found?;
    status(
        m,
        if count == 0 {
            ERR_ITEM_NOT_FOUND
        } else {
            ERR_SUCCESS
        },
    )
}

/// `SecItemDelete(query)`.
fn delete(m: &mut dyn Machine) -> Result<()> {
    let query = entries(m.x(0));
    let mut items = ITEMS.with(|items| std::mem::take(&mut *items.lock().unwrap()));
    let found = matching(m, &items, &query);
    let count = found.as_ref().map_or(0, Vec::len);
    if let Ok(found) = &found {
        for &i in found.iter().rev() {
            items.remove(i);
        }
    }
    ITEMS.with(|all| {
        let mut all = all.lock().unwrap();
        items.append(&mut all);
        *all = items;
    });
    found?;
    status(
        m,
        if count == 0 {
            ERR_ITEM_NOT_FOUND
        } else {
            ERR_SUCCESS
        },
    )
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_SecItemAdd", add),
        ("_SecItemCopyMatching", copy_matching),
        ("_SecItemUpdate", update),
        ("_SecItemDelete", delete),
        // No message for a status: callers fall back to the number.
        ("_SecCopyErrorMessageString", |m| {
            m.set_x(0, 0);
            Ok(())
        }),
    ]
}
