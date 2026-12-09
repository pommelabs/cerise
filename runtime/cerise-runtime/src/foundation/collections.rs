//! NSArray, NSDictionary, NSSet, their mutable subclasses and
//! NSEnumerator.
//!
//! Each collection keeps its objects in a payload. Membership uses the
//! objects' own `isEqual:` and `hash`, answered without a message for
//! strings and numbers. Dictionaries copy their keys, as on iOS.

use cerise_abi::{HostFn, Machine, Result};

use super::{exception, ret, ret_bool, string, string_value, value};
use crate::mem;
use crate::objc::{self, Class, Id, Payload};

#[derive(Default)]
pub struct ArrayData {
    pub items: Vec<Id>,
}

impl Payload for ArrayData {
    fn references(&self) -> Vec<Id> {
        self.items.clone()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default)]
pub struct DictionaryData {
    pub entries: Vec<(Id, Id)>,
    /// The hash of each entry's key, in step with `entries`.
    hashes: Vec<u64>,
}

impl Payload for DictionaryData {
    fn references(&self) -> Vec<Id> {
        self.entries.iter().flat_map(|&(k, v)| [k, v]).collect()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default)]
struct EnumeratorData {
    items: Vec<Id>,
    next: usize,
}

impl Payload for EnumeratorData {
    fn references(&self) -> Vec<Id> {
        self.items.clone()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Classes {
    pub array: Class,
    pub mutable_array: Class,
    pub dictionary: Class,
    pub mutable_dictionary: Class,
    pub set: Class,
    pub mutable_set: Class,
    pub enumerator: Class,
}

crate::process_local! {
    static CLASSES: crate::process::Cell<Classes> = const { crate::process::Cell::new(Classes {
        array: 0, mutable_array: 0, dictionary: 0, mutable_dictionary: 0, set: 0,
        mutable_set: 0, enumerator: 0,
    }) };
}

pub(crate) fn classes() -> Classes {
    CLASSES.with(|c| c.get())
}

// ---- Equality and hashing ---------------------------------------------------

fn string_hash_of(s: &str) -> u64 {
    // FNV-1a over the UTF-16 units, so equal strings hash alike however
    // they are stored.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for u in s.encode_utf16() {
        h = (h ^ u as u64).wrapping_mul(0x100_0000_01b3);
    }
    h
}

/// `-[NSString hash]`.
pub(crate) fn string_hash(s: &str) -> u64 {
    string_hash_of(s)
}

/// `[a isEqual:b]`, without a message for strings and numbers.
pub fn is_equal(m: &mut dyn Machine, a: Id, b: Id) -> Result<bool> {
    if a == b {
        return Ok(true);
    }
    if a == 0 || b == 0 {
        return Ok(false);
    }
    match (string_value(a), string_value(b)) {
        (Some(x), Some(y)) => return Ok(x == y),
        (Some(_), None) | (None, Some(_)) if super::is_string(a) && !objc::is_class(b) => {
            return Ok(false);
        }
        _ => {}
    }
    if let Some(eq) = value::numbers_equal(a, b) {
        return Ok(eq);
    }
    if value::number_value(a).is_some() {
        return Ok(false);
    }
    Ok(objc::send(m, a, "isEqual:", &[b])? & 0xff != 0)
}

/// `[obj hash]`, without a message for strings and numbers.
pub fn hash_of(m: &mut dyn Machine, obj: Id) -> Result<u64> {
    if let Some(s) = string_value(obj) {
        return Ok(string_hash_of(&s));
    }
    if let Some(h) = value::number_hash(obj) {
        return Ok(h);
    }
    objc::send(m, obj, "hash", &[])
}

// ---- Reading collections ----------------------------------------------------

/// The objects of an array or set (or a dictionary's keys).
pub fn items(obj: Id) -> Vec<Id> {
    if value::is_constant_array(obj) {
        return value::constant_array_items(obj);
    }
    if value::is_constant_dictionary(obj) {
        return entries(obj).into_iter().map(|(k, _)| k).collect();
    }
    if let Some(v) = objc::try_payload(obj, |a: &mut ArrayData| a.items.clone()) {
        return v;
    }
    objc::try_payload(obj, |d: &mut DictionaryData| {
        d.entries.iter().map(|&(k, _)| k).collect()
    })
    .unwrap_or_default()
}

/// The entries of a dictionary.
pub fn entries(obj: Id) -> Vec<(Id, Id)> {
    if value::is_constant_dictionary(obj) {
        return value::constant_dictionary_entries(obj);
    }
    objc::try_payload(obj, |d: &mut DictionaryData| d.entries.clone()).unwrap_or_default()
}

fn index_of(m: &mut dyn Machine, items: &[Id], x: Id) -> Result<Option<usize>> {
    for (i, &it) in items.iter().enumerate() {
        if is_equal(m, it, x)? {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

/// The value for `key` in a dictionary.
pub fn lookup(m: &mut dyn Machine, dict: Id, key: Id) -> Result<Option<Id>> {
    if key == 0 {
        return Ok(None);
    }
    let h = hash_of(m, key)?;
    if value::is_constant_dictionary(dict) {
        for (k, v) in entries(dict) {
            if is_equal(m, k, key)? {
                return Ok(Some(v));
            }
        }
        return Ok(None);
    }
    let candidates: Vec<(Id, Id)> = objc::try_payload(dict, |d: &mut DictionaryData| {
        d.entries
            .iter()
            .zip(&d.hashes)
            .filter(|&(_, &kh)| kh == h)
            .map(|(&e, _)| e)
            .collect()
    })
    .unwrap_or_default();
    for (k, v) in candidates {
        if is_equal(m, k, key)? {
            return Ok(Some(v));
        }
    }
    Ok(None)
}

// ---- Making collections -----------------------------------------------------

/// A new array of class `cls` holding `items` (retained), retain count one.
pub fn new_array_of(cls: Class, items: &[Id]) -> Id {
    let obj = objc::create_instance(cls);
    for &i in items {
        objc::retain(i);
    }
    objc::payload(obj, |a: &mut ArrayData| a.items = items.to_vec());
    obj
}

/// Makes an autoreleased array, retaining its items.
pub fn array(items: &[Id]) -> Id {
    objc::autorelease(new_array_of(classes().array, items))
}

/// Makes an autoreleased set, retaining its items. The caller passes
/// distinct items.
pub fn set(items: &[Id]) -> Id {
    objc::autorelease(new_array_of(classes().set, items))
}

/// Puts `key` -> `value` into a dictionary, copying the key.
fn dict_insert(m: &mut dyn Machine, dict: Id, key: Id, value: Id) -> Result<()> {
    let h = hash_of(m, key)?;
    let existing = {
        let candidates: Vec<(usize, Id)> = objc::payload(dict, |d: &mut DictionaryData| {
            d.hashes
                .iter()
                .enumerate()
                .filter(|&(_, &kh)| kh == h)
                .map(|(i, _)| (i, d.entries[i].0))
                .collect()
        });
        let mut found = None;
        for (i, k) in candidates {
            if is_equal(m, k, key)? {
                found = Some(i);
                break;
            }
        }
        found
    };
    objc::retain(value);
    match existing {
        Some(i) => {
            let old = objc::payload(dict, |d: &mut DictionaryData| {
                std::mem::replace(&mut d.entries[i].1, value)
            });
            objc::release(m, old)?;
        }
        None => {
            let k = copy_key(m, key)?;
            objc::payload(dict, |d: &mut DictionaryData| {
                d.entries.push((k, value));
                d.hashes.push(h);
            });
        }
    }
    Ok(())
}

fn copy_key(m: &mut dyn Machine, key: Id) -> Result<Id> {
    if super::is_constant_string(key) || value::number_value(key).is_some() {
        return Ok(objc::retain(key));
    }
    if objc::responds_to(key, objc::sel("copyWithZone:")) {
        objc::send(m, key, "copyWithZone:", &[0])
    } else {
        Ok(objc::retain(key))
    }
}

fn dict_remove(m: &mut dyn Machine, dict: Id, key: Id) -> Result<()> {
    let h = hash_of(m, key)?;
    let candidates: Vec<(usize, Id)> = objc::payload(dict, |d: &mut DictionaryData| {
        d.hashes
            .iter()
            .enumerate()
            .filter(|&(_, &kh)| kh == h)
            .map(|(i, _)| (i, d.entries[i].0))
            .collect()
    });
    for (i, k) in candidates {
        if is_equal(m, k, key)? {
            let (k, v) = objc::payload(dict, |d: &mut DictionaryData| {
                d.hashes.remove(i);
                d.entries.remove(i)
            });
            objc::release(m, k)?;
            return objc::release(m, v);
        }
    }
    Ok(())
}

/// A new dictionary of class `cls`, retain count one.
pub fn new_dictionary_of(m: &mut dyn Machine, cls: Class, entries: &[(Id, Id)]) -> Result<Id> {
    let obj = objc::create_instance(cls);
    objc::payload(obj, |_: &mut DictionaryData| ());
    for &(k, v) in entries {
        if k == 0 || v == 0 {
            objc::release(m, obj)?;
            return exception::raise(
                m,
                exception::INVALID_ARGUMENT,
                "*** -[__NSPlaceholderDictionary initWithObjects:forKeys:count:]: attempt to insert nil object",
            )
            .map(|_| 0);
        }
        dict_insert(m, obj, k, v)?;
    }
    Ok(obj)
}

/// An autoreleased NSDictionary.
pub fn dictionary(m: &mut dyn Machine, entries: &[(Id, Id)]) -> Result<Id> {
    let d = new_dictionary_of(m, classes().dictionary, entries)?;
    Ok(objc::autorelease(d))
}

/// The variadic arguments of a call, which the arm64 convention puts on
/// the stack, eight bytes each.
fn stack_args(m: &dyn Machine) -> impl FnMut() -> u64 {
    let mut next = m.sp();
    move || {
        // SAFETY: the caller pushed one 8-byte slot per variadic argument.
        let v: u64 = unsafe { mem::read(next) };
        next += 8;
        v
    }
}

/// `first, ...` up to the terminating nil.
fn nil_terminated(m: &dyn Machine, first: Id) -> Vec<Id> {
    let mut out = Vec::new();
    if first == 0 {
        return out;
    }
    out.push(first);
    let mut next = stack_args(m);
    loop {
        let v = next();
        if v == 0 {
            break;
        }
        out.push(v);
    }
    out
}

fn read_ids(p: u64, count: u64) -> Vec<Id> {
    // SAFETY: the caller passes `count` object pointers.
    (0..count)
        .map(|i| unsafe { mem::read::<u64>(p + 8 * i) })
        .collect()
}

fn is_mutable(obj: Id) -> bool {
    let c = classes();
    let cls = objc::isa(obj);
    [c.mutable_array, c.mutable_dictionary, c.mutable_set]
        .iter()
        .any(|&k| objc::is_subclass(cls, k))
}

fn check_mutable(m: &mut dyn Machine, obj: Id, sel: &str) -> Result<()> {
    if is_mutable(obj) {
        return Ok(());
    }
    let cls = objc::class_name(objc::isa(obj));
    exception::raise(
        m,
        exception::INVALID_ARGUMENT,
        &format!("-[{cls} {sel}]: unrecognized selector sent to instance {obj:#x}"),
    )
}

/// Raises NSRangeException as `objectAtIndex:` does.
fn range_error(m: &mut dyn Machine, sel: &str, i: u64, count: usize) -> Result<()> {
    let reason = if count == 0 {
        format!("*** -[__NSArrayM {sel}]: index {i} beyond bounds for empty array")
    } else {
        format!(
            "*** -[__NSArrayM {sel}]: index {i} beyond bounds [0 .. {}]",
            count - 1
        )
    };
    exception::raise(m, exception::RANGE, &reason)
}

// ---- Sorting ----------------------------------------------------------------

/// A stable merge sort whose comparison can call app code.
fn sort_by(
    m: &mut dyn Machine,
    items: &mut Vec<Id>,
    cmp: &mut dyn FnMut(&mut dyn Machine, Id, Id) -> Result<i64>,
) -> Result<()> {
    if items.len() < 2 {
        return Ok(());
    }
    let mid = items.len() / 2;
    let mut right = items.split_off(mid);
    sort_by(m, items, cmp)?;
    sort_by(m, &mut right, cmp)?;
    let left = std::mem::take(items);
    let (mut i, mut j) = (0, 0);
    while i < left.len() && j < right.len() {
        if cmp(m, left[i], right[j])? <= 0 {
            items.push(left[i]);
            i += 1;
        } else {
            items.push(right[j]);
            j += 1;
        }
    }
    items.extend_from_slice(&left[i..]);
    items.extend_from_slice(&right[j..]);
    Ok(())
}

fn comparator_block(block: u64) -> impl FnMut(&mut dyn Machine, Id, Id) -> Result<i64> {
    move |m, a, b| {
        crate::blocks::invoke(m, block, &[a, b])?;
        Ok(m.x(0) as i64)
    }
}

fn comparator_selector(sel: u64) -> impl FnMut(&mut dyn Machine, Id, Id) -> Result<i64> {
    move |m, a, b| {
        let imp = objc::resolve(a, sel)?;
        m.call(imp, &[a, sel, b], &[])?;
        Ok(m.x(0) as i64)
    }
}

// ---- Descriptions -----------------------------------------------------------

fn quote(s: &str) -> String {
    let plain = !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '$');
    if plain {
        s.to_owned()
    } else {
        let escaped = s
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n");
        format!("\"{escaped}\"")
    }
}

/// `-description` of an object nested in a collection description.
fn describe_nested(m: &mut dyn Machine, obj: Id, indent: usize) -> Result<String> {
    if let Some(s) = string_value(obj) {
        return Ok(quote(&s));
    }
    let c = classes();
    let cls = objc::isa(obj);
    if objc::is_subclass(cls, c.array) || objc::is_subclass(cls, c.set) {
        return describe_list(m, obj, indent);
    }
    if objc::is_subclass(cls, c.dictionary) {
        return describe_dictionary(m, obj, indent);
    }
    let d = objc::send(m, obj, "description", &[])?;
    Ok(string_value(d).unwrap_or_default())
}

fn describe_list(m: &mut dyn Machine, obj: Id, indent: usize) -> Result<String> {
    let pad = "    ".repeat(indent);
    let is_set = objc::is_subclass(objc::isa(obj), classes().set);
    let mut lines = Vec::new();
    for it in items(obj) {
        lines.push(format!("{pad}    {}", describe_nested(m, it, indent + 1)?));
    }
    let (open, close) = if is_set { ("{(", ")}") } else { ("(", ")") };
    if lines.is_empty() {
        return Ok(format!("{open}\n{pad}{close}"));
    }
    Ok(format!("{open}\n{}\n{pad}{close}", lines.join(",\n")))
}

fn describe_dictionary(m: &mut dyn Machine, obj: Id, indent: usize) -> Result<String> {
    let pad = "    ".repeat(indent);
    let mut lines = Vec::new();
    for (k, v) in entries(obj) {
        lines.push(format!(
            "{pad}    {} = {};",
            describe_nested(m, k, indent + 1)?,
            describe_nested(m, v, indent + 1)?
        ));
    }
    if lines.is_empty() {
        return Ok("{\n}".into());
    }
    Ok(format!("{{\n{}\n{pad}}}", lines.join("\n")))
}

fn collection_description(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let s = describe_nested(m, obj, 0)?;
    ret(m, string(&s))
}

// ---- Fast enumeration and enumerators ---------------------------------------

/// `countByEnumeratingWithState:objects:count:` over `items(obj)`.
fn fast_enumerate(m: &mut dyn Machine) -> Result<()> {
    let (obj, state, buffer, capacity) = (m.x(0), m.x(2), m.x(3), m.x(4));
    // struct NSFastEnumerationState {
    //     unsigned long state; id *itemsPtr; unsigned long *mutationsPtr; unsigned long extra[5];
    // }
    // `state` is the index of the next item. An enumerator keeps its own
    // place: it hands out up to `capacity` items each call, from the start.
    let enumerator = objc::isa(obj) == classes().enumerator;
    let items = if enumerator {
        enumerator_take(obj, capacity as usize)
    } else if objc::is_subclass(objc::isa(obj), classes().dictionary)
        && overrides_dictionary(obj, "keyEnumerator")
    {
        dictionary_entries(m, obj)?
            .into_iter()
            .map(|(k, _)| k)
            .collect()
    } else {
        items(obj)
    };
    // SAFETY: x2 points at an NSFastEnumerationState and x3 at room for x4 objects.
    unsafe {
        let start = if enumerator {
            0
        } else {
            (mem::read::<u64>(state) as usize).min(items.len())
        };
        let n = items.len().saturating_sub(start).min(capacity as usize);
        for (i, &it) in items[start..start + n].iter().enumerate() {
            mem::write(buffer + 8 * i as u64, it);
        }
        mem::write(state, (start + n) as u64);
        mem::write(state + 8, buffer);
        // Point the mutation check at a word that never changes.
        mem::write(state + 16, state + 24);
        ret(m, n as u64)
    }
}

/// Up to `n` of an enumerator's remaining items, which it moves past.
fn enumerator_take(obj: Id, n: usize) -> Vec<Id> {
    objc::try_payload(obj, |e: &mut EnumeratorData| {
        let end = (e.next + n).min(e.items.len());
        let taken = e.items[e.next..end].to_vec();
        e.next = end;
        taken
    })
    .unwrap_or_default()
}

fn enumerator_rest(obj: Id) -> Vec<Id> {
    objc::try_payload(obj, |e: &mut EnumeratorData| {
        let rest = e.items[e.next..].to_vec();
        e.next = e.items.len();
        rest
    })
    .unwrap_or_default()
}

/// An autoreleased enumerator over `items`.
fn enumerator(items: Vec<Id>) -> Id {
    let obj = objc::create_instance(classes().enumerator);
    for &i in &items {
        objc::retain(i);
    }
    objc::payload(obj, |e: &mut EnumeratorData| e.items = items);
    objc::autorelease(obj)
}

fn next_object(m: &mut dyn Machine) -> Result<()> {
    let v = objc::try_payload(m.x(0), |e: &mut EnumeratorData| {
        let v = e.items.get(e.next).copied();
        e.next += 1;
        v
    })
    .flatten()
    .unwrap_or(0);
    ret(m, v)
}

/// Calls `block(obj, idx, &stop)` for each item until it sets `stop`.
fn enumerate_with_block(
    m: &mut dyn Machine,
    items: &[Id],
    block: u64,
    reverse: bool,
) -> Result<()> {
    let stop = mem::alloc(8);
    let order: Vec<usize> = if reverse {
        (0..items.len()).rev().collect()
    } else {
        (0..items.len()).collect()
    };
    let mut result = Ok(());
    for i in order {
        result = crate::blocks::invoke(m, block, &[items[i], i as u64, stop]);
        // SAFETY: our stop flag.
        if result.is_err() || unsafe { mem::read::<u8>(stop) } != 0 {
            break;
        }
    }
    mem::free(stop);
    result
}

// ---- NSArray ----------------------------------------------------------------

fn this_items(m: &dyn Machine) -> Vec<Id> {
    items(m.x(0))
}

fn array_with_objects_count(m: &mut dyn Machine) -> Result<()> {
    let (cls, objs, count) = (m.x(0), m.x(2), m.x(3));
    let items = read_ids(objs, count);
    if let Some(i) = items.iter().position(|&x| x == 0) {
        return exception::raise(
            m,
            exception::INVALID_ARGUMENT,
            &format!("*** -[__NSPlaceholderArray initWithObjects:count:]: attempt to insert nil object from objects[{i}]"),
        );
    }
    let obj = new_array_of(cls, &items);
    ret(m, objc::autorelease(obj))
}

fn array_init_with_objects_count(m: &mut dyn Machine) -> Result<()> {
    let (obj, objs, count) = (m.x(0), m.x(2), m.x(3));
    let items = read_ids(objs, count);
    for &i in &items {
        objc::retain(i);
    }
    objc::payload(obj, |a: &mut ArrayData| a.items = items);
    ret(m, obj)
}

fn array_class_with_array(m: &mut dyn Machine) -> Result<()> {
    let (cls, other) = (m.x(0), m.x(2));
    let obj = new_array_of(cls, &items(other));
    ret(m, objc::autorelease(obj))
}

fn array_init_with_array(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    let items = items(other);
    for &i in &items {
        objc::retain(i);
    }
    objc::payload(obj, |a: &mut ArrayData| a.items = items);
    ret(m, obj)
}

fn array_with_objects(m: &mut dyn Machine) -> Result<()> {
    let (cls, first) = (m.x(0), m.x(2));
    let items = nil_terminated(m, first);
    ret(m, objc::autorelease(new_array_of(cls, &items)))
}

fn array_init_with_objects(m: &mut dyn Machine) -> Result<()> {
    let (obj, first) = (m.x(0), m.x(2));
    let items = nil_terminated(m, first);
    for &i in &items {
        objc::retain(i);
    }
    objc::payload(obj, |a: &mut ArrayData| a.items = items);
    ret(m, obj)
}

/// `[element valueForKey:key]` for each element, nil as NSNull.
fn collect_values(m: &mut dyn Machine, obj: Id, key: Id) -> Result<Vec<Id>> {
    let mut out = Vec::new();
    for e in items(obj) {
        let v = objc::send(m, e, "valueForKey:", &[key])?;
        out.push(if v == 0 { super::value::null() } else { v });
    }
    Ok(out)
}

fn array_empty(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    ret(m, objc::autorelease(new_array_of(cls, &[])))
}

fn array_init(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    objc::payload(obj, |_: &mut ArrayData| ());
    ret(m, obj)
}

fn array_with_object(m: &mut dyn Machine) -> Result<()> {
    let (cls, x) = (m.x(0), m.x(2));
    ret(m, objc::autorelease(new_array_of(cls, &[x])))
}

fn count(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let n = if objc::try_payload(obj, |_: &mut DictionaryData| ()).is_some()
        || value::is_constant_dictionary(obj)
    {
        entries(obj).len()
    } else {
        items(obj).len()
    };
    ret(m, n as u64)
}

fn object_at(m: &mut dyn Machine) -> Result<()> {
    let i = m.x(2);
    let items = this_items(m);
    match items.get(i as usize) {
        Some(&v) => ret(m, v),
        None => range_error(m, "objectAtIndex:", i, items.len()),
    }
}

fn objects_at_indexes(m: &mut dyn Machine) -> Result<()> {
    let set = m.x(2);
    let items = this_items(m);
    let mut out = Vec::new();
    for i in super::indexset::indexes(set) {
        match items.get(i as usize) {
            Some(&v) => out.push(v),
            None => return range_error(m, "objectsAtIndexes:", i, items.len()),
        }
    }
    ret(m, array(&out))
}

fn first_object(m: &mut dyn Machine) -> Result<()> {
    let v = this_items(m).first().copied().unwrap_or(0);
    ret(m, v)
}

fn last_object(m: &mut dyn Machine) -> Result<()> {
    let v = this_items(m).last().copied().unwrap_or(0);
    ret(m, v)
}

fn contains(m: &mut dyn Machine) -> Result<()> {
    let x = m.x(2);
    let items = this_items(m);
    let v = index_of(m, &items, x)?.is_some();
    ret_bool(m, v)
}

fn set_member(m: &mut dyn Machine) -> Result<()> {
    let x = m.x(2);
    let items = this_items(m);
    let v = index_of(m, &items, x)?.map(|i| items[i]).unwrap_or(0);
    ret(m, v)
}

const NOT_FOUND: u64 = i64::MAX as u64;

fn index_of_object(m: &mut dyn Machine) -> Result<()> {
    let x = m.x(2);
    let items = this_items(m);
    let v = index_of(m, &items, x)?.map_or(NOT_FOUND, |i| i as u64);
    ret(m, v)
}

fn index_of_identical(m: &mut dyn Machine) -> Result<()> {
    let x = m.x(2);
    let v = this_items(m)
        .iter()
        .position(|&i| i == x)
        .map_or(NOT_FOUND, |i| i as u64);
    ret(m, v)
}

fn array_by_adding(m: &mut dyn Machine) -> Result<()> {
    let x = m.x(2);
    let mut items = this_items(m);
    items.push(x);
    ret(m, array(&items))
}

fn array_by_adding_array(m: &mut dyn Machine) -> Result<()> {
    let other = m.x(2);
    let mut items = this_items(m);
    items.extend(items_of(other));
    ret(m, array(&items))
}

fn items_of(obj: Id) -> Vec<Id> {
    if obj == 0 {
        Vec::new()
    } else {
        items(obj)
    }
}

fn joined(m: &mut dyn Machine) -> Result<()> {
    let sep = string_value(m.x(2)).unwrap_or_default();
    let mut parts = Vec::new();
    for it in this_items(m) {
        let s = match string_value(it) {
            Some(s) => s,
            None => {
                let d = objc::send(m, it, "description", &[])?;
                string_value(d).unwrap_or_default()
            }
        };
        parts.push(s);
    }
    ret(m, string(&parts.join(&sep)))
}

fn subarray(m: &mut dyn Machine) -> Result<()> {
    let (loc, len) = (m.x(2) as usize, m.x(3) as usize);
    let items = this_items(m);
    if loc + len > items.len() {
        return range_error(m, "subarrayWithRange:", (loc + len) as u64, items.len());
    }
    ret(m, array(&items[loc..loc + len]))
}

fn get_objects_range(m: &mut dyn Machine) -> Result<()> {
    let (buf, loc, len) = (m.x(2), m.x(3) as usize, m.x(4) as usize);
    let items = this_items(m);
    for (i, &it) in items.iter().skip(loc).take(len).enumerate() {
        // SAFETY: the caller passes room for `len` objects.
        unsafe { mem::write(buf + 8 * i as u64, it) };
    }
    Ok(())
}

fn object_enumerator(m: &mut dyn Machine) -> Result<()> {
    let items = this_items(m);
    ret(m, enumerator(items))
}

fn reverse_enumerator(m: &mut dyn Machine) -> Result<()> {
    let mut items = this_items(m);
    items.reverse();
    ret(m, enumerator(items))
}

fn enumerate_objects(m: &mut dyn Machine) -> Result<()> {
    let block = m.x(2);
    let items = this_items(m);
    enumerate_with_block(m, &items, block, false)
}

fn enumerate_objects_options(m: &mut dyn Machine) -> Result<()> {
    // NSEnumerationConcurrent runs in order here; NSEnumerationReverse is 2.
    let (options, block) = (m.x(2), m.x(3));
    let items = this_items(m);
    enumerate_with_block(m, &items, block, options & 2 != 0)
}

fn make_objects_perform(m: &mut dyn Machine) -> Result<()> {
    let (sel, arg) = (m.x(2), m.x(3));
    for it in this_items(m) {
        let imp = objc::resolve(it, sel)?;
        m.call(imp, &[it, sel, arg], &[])?;
    }
    Ok(())
}

fn sorted_using_comparator(m: &mut dyn Machine) -> Result<()> {
    let block = m.x(2);
    let mut items = this_items(m);
    sort_by(m, &mut items, &mut comparator_block(block))?;
    ret(m, array(&items))
}

fn sorted_with_options_comparator(m: &mut dyn Machine) -> Result<()> {
    let block = m.x(3);
    let mut items = this_items(m);
    sort_by(m, &mut items, &mut comparator_block(block))?;
    ret(m, array(&items))
}

fn sorted_using_selector(m: &mut dyn Machine) -> Result<()> {
    let sel = m.x(2);
    let mut items = this_items(m);
    sort_by(m, &mut items, &mut comparator_selector(sel))?;
    ret(m, array(&items))
}

/// The indexes of the items `block` passes, in order: all of them, or
/// only the first. The block can stop the search early. Options
/// (concurrent, reverse) aren't followed: the items are tested in order.
fn passing(m: &mut dyn Machine, block: Id, all: bool) -> Result<Vec<u64>> {
    let items = this_items(m);
    let stop = mem::alloc(8);
    let mut found = Vec::new();
    for (i, &it) in items.iter().enumerate() {
        crate::blocks::invoke(m, block, &[it, i as u64, stop])?;
        if m.x(0) & 0xff != 0 {
            found.push(i as u64);
            if !all {
                break;
            }
        }
        // SAFETY: our stop flag.
        if unsafe { mem::read::<u8>(stop) } != 0 {
            break;
        }
    }
    mem::free(stop);
    Ok(found)
}

fn index_of_object_passing(m: &mut dyn Machine) -> Result<()> {
    let block = m.x(2);
    let found = passing(m, block, false)?;
    ret(m, found.first().copied().unwrap_or(NOT_FOUND))
}

fn index_of_object_with_options_passing(m: &mut dyn Machine) -> Result<()> {
    let block = m.x(3);
    let found = passing(m, block, false)?;
    ret(m, found.first().copied().unwrap_or(NOT_FOUND))
}

fn indexes_passing(m: &mut dyn Machine, block: Id) -> Result<()> {
    let found = passing(m, block, true)?;
    ret(m, super::indexset::index_set(found.into_iter().collect()))
}

fn arrays_equal(m: &mut dyn Machine, a: &[Id], b: &[Id]) -> Result<bool> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (&x, &y) in a.iter().zip(b) {
        if !is_equal(m, x, y)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn array_is_equal(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    let c = classes();
    let v = other != 0
        && objc::is_subclass(objc::isa(other), c.array)
        && arrays_equal(m, &items(obj), &items(other))?;
    ret_bool(m, v)
}

fn collection_hash(m: &mut dyn Machine) -> Result<()> {
    let n = this_items(m).len();
    ret(m, n as u64)
}

fn array_copy(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if !is_mutable(obj) {
        return ret(m, objc::retain(obj));
    }
    ret(m, new_array_of(classes().array, &items(obj)))
}

fn array_mutable_copy(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    ret(m, new_array_of(classes().mutable_array, &items(obj)))
}

fn array_with_capacity(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    ret(m, objc::autorelease(new_array_of(cls, &[])))
}

// NSMutableArray

fn mutate(obj: Id, f: impl FnOnce(&mut Vec<Id>)) {
    objc::payload(obj, |a: &mut ArrayData| f(&mut a.items));
}

fn nil_error(m: &mut dyn Machine, sel: &str) -> Result<()> {
    exception::raise(
        m,
        exception::INVALID_ARGUMENT,
        &format!("*** -[__NSArrayM {sel}]: object cannot be nil"),
    )
}

fn array_add(m: &mut dyn Machine) -> Result<()> {
    let (obj, x) = (m.x(0), m.x(2));
    if x == 0 {
        return nil_error(m, "insertObject:atIndex:");
    }
    objc::retain(x);
    mutate(obj, |v| v.push(x));
    Ok(())
}

fn array_add_from(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    let more = items_of(other);
    for &i in &more {
        objc::retain(i);
    }
    mutate(obj, |v| v.extend(more));
    Ok(())
}

fn array_insert(m: &mut dyn Machine) -> Result<()> {
    let (obj, x, i) = (m.x(0), m.x(2), m.x(3));
    if x == 0 {
        return nil_error(m, "insertObject:atIndex:");
    }
    let n = items(obj).len();
    if i as usize > n {
        return range_error(m, "insertObject:atIndex:", i, n);
    }
    objc::retain(x);
    mutate(obj, |v| v.insert(i as usize, x));
    Ok(())
}

fn array_remove_at(m: &mut dyn Machine) -> Result<()> {
    let (obj, i) = (m.x(0), m.x(2));
    let n = items(obj).len();
    if i as usize >= n {
        return range_error(m, "removeObjectsInRange:", i, n);
    }
    let mut old = 0;
    mutate(obj, |v| old = v.remove(i as usize));
    objc::release(m, old)
}

fn array_remove_last(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let mut old = None;
    mutate(obj, |v| old = v.pop());
    match old {
        Some(o) => objc::release(m, o),
        None => range_error(m, "removeLastObject", 0, 0),
    }
}

fn array_remove_range(m: &mut dyn Machine) -> Result<()> {
    let (obj, loc, len) = (m.x(0), m.x(2) as usize, m.x(3) as usize);
    let n = items(obj).len();
    if loc + len > n {
        return range_error(m, "removeObjectsInRange:", (loc + len) as u64, n);
    }
    let mut removed = Vec::new();
    mutate(obj, |v| removed = v.drain(loc..loc + len).collect());
    for o in removed {
        objc::release(m, o)?;
    }
    Ok(())
}

fn array_remove_object(m: &mut dyn Machine) -> Result<()> {
    let (obj, x) = (m.x(0), m.x(2));
    let all = items(obj);
    let mut keep = Vec::new();
    let mut removed = Vec::new();
    for it in all {
        if is_equal(m, it, x)? {
            removed.push(it);
        } else {
            keep.push(it);
        }
    }
    mutate(obj, |v| *v = keep);
    for o in removed {
        objc::release(m, o)?;
    }
    Ok(())
}

fn array_remove_objects_in_array(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    let gone = items_of(other);
    let mut keep = Vec::new();
    let mut removed = Vec::new();
    for it in items(obj) {
        let mut found = false;
        for &g in &gone {
            if is_equal(m, it, g)? {
                found = true;
                break;
            }
        }
        if found {
            removed.push(it);
        } else {
            keep.push(it);
        }
    }
    mutate(obj, |v| *v = keep);
    for o in removed {
        objc::release(m, o)?;
    }
    Ok(())
}

fn array_remove_identical(m: &mut dyn Machine) -> Result<()> {
    let (obj, x) = (m.x(0), m.x(2));
    let mut removed = 0;
    mutate(obj, |v| {
        let before = v.len();
        v.retain(|&i| i != x);
        removed = before - v.len();
    });
    for _ in 0..removed {
        objc::release(m, x)?;
    }
    Ok(())
}

fn remove_all(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let old: Vec<Id> =
        if let Some(v) = objc::try_payload(obj, |a: &mut ArrayData| std::mem::take(&mut a.items)) {
            v
        } else {
            objc::try_payload(obj, |d: &mut DictionaryData| {
                d.hashes.clear();
                std::mem::take(&mut d.entries)
                    .into_iter()
                    .flat_map(|(k, v)| [k, v])
                    .collect()
            })
            .unwrap_or_default()
        };
    for o in old {
        objc::release(m, o)?;
    }
    Ok(())
}

fn array_replace(m: &mut dyn Machine) -> Result<()> {
    let (obj, i, x) = (m.x(0), m.x(2), m.x(3));
    let n = items(obj).len();
    if x == 0 {
        return nil_error(m, "replaceObjectAtIndex:withObject:");
    }
    if i as usize >= n {
        return range_error(m, "replaceObjectAtIndex:withObject:", i, n);
    }
    objc::retain(x);
    let mut old = 0;
    mutate(obj, |v| old = std::mem::replace(&mut v[i as usize], x));
    objc::release(m, old)
}

fn array_set_at_subscript(m: &mut dyn Machine) -> Result<()> {
    let (obj, x, i) = (m.x(0), m.x(2), m.x(3));
    let n = items(obj).len();
    if i as usize == n {
        m.set_x(3, n as u64);
        return array_insert(m);
    }
    m.set_x(2, i);
    m.set_x(3, x);
    array_replace(m)
}

fn array_exchange(m: &mut dyn Machine) -> Result<()> {
    let (obj, a, b) = (m.x(0), m.x(2) as usize, m.x(3) as usize);
    let n = items(obj).len();
    if a >= n || b >= n {
        return range_error(
            m,
            "exchangeObjectAtIndex:withObjectAtIndex:",
            a.max(b) as u64,
            n,
        );
    }
    mutate(obj, |v| v.swap(a, b));
    Ok(())
}

fn sort_in_place(
    m: &mut dyn Machine,
    cmp: &mut dyn FnMut(&mut dyn Machine, Id, Id) -> Result<i64>,
) -> Result<()> {
    let obj = m.x(0);
    let mut items = items(obj);
    sort_by(m, &mut items, cmp)?;
    mutate(obj, |v| *v = items);
    Ok(())
}

// ---- NSDictionary -------------------------------------------------------------

fn dictionary_with_objects_keys_count(m: &mut dyn Machine) -> Result<()> {
    let (cls, objs, keys, count) = (m.x(0), m.x(2), m.x(3), m.x(4));
    let pairs: Vec<(Id, Id)> = read_ids(keys, count)
        .into_iter()
        .zip(read_ids(objs, count))
        .collect();
    let d = new_dictionary_of(m, cls, &pairs)?;
    ret(m, objc::autorelease(d))
}

fn dictionary_init_with_objects_keys_count(m: &mut dyn Machine) -> Result<()> {
    let (obj, objs, keys, count) = (m.x(0), m.x(2), m.x(3), m.x(4));
    objc::payload(obj, |_: &mut DictionaryData| ());
    for (k, v) in read_ids(keys, count).into_iter().zip(read_ids(objs, count)) {
        dict_insert(m, obj, k, v)?;
    }
    ret(m, obj)
}

fn dictionary_empty(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    let d = new_dictionary_of(m, cls, &[])?;
    ret(m, objc::autorelease(d))
}

fn dictionary_init(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    objc::payload(obj, |_: &mut DictionaryData| ());
    ret(m, obj)
}

fn dictionary_with_dictionary(m: &mut dyn Machine) -> Result<()> {
    let (cls, other) = (m.x(0), m.x(2));
    let e = if other == 0 {
        Vec::new()
    } else {
        entries(other)
    };
    let d = new_dictionary_of(m, cls, &e)?;
    ret(m, objc::autorelease(d))
}

fn dictionary_init_with_dictionary(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    objc::payload(obj, |_: &mut DictionaryData| ());
    let e = if other == 0 {
        Vec::new()
    } else {
        entries(other)
    };
    for (k, v) in e {
        dict_insert(m, obj, k, v)?;
    }
    ret(m, obj)
}

fn dictionary_with_object_for_key(m: &mut dyn Machine) -> Result<()> {
    let (cls, v, k) = (m.x(0), m.x(2), m.x(3));
    let d = new_dictionary_of(m, cls, &[(k, v)])?;
    ret(m, objc::autorelease(d))
}

fn dictionary_with_objects_for_keys(m: &mut dyn Machine) -> Result<()> {
    let (cls, objs, keys) = (m.x(0), m.x(2), m.x(3));
    let pairs: Vec<(Id, Id)> = items(keys).into_iter().zip(items(objs)).collect();
    let d = new_dictionary_of(m, cls, &pairs)?;
    ret(m, objc::autorelease(d))
}

fn dictionary_with_objects_and_keys(m: &mut dyn Machine) -> Result<()> {
    let (cls, first) = (m.x(0), m.x(2));
    let list = nil_terminated(m, first);
    let pairs: Vec<(Id, Id)> = list
        .chunks(2)
        .filter(|c| c.len() == 2)
        .map(|c| (c[1], c[0]))
        .collect();
    let d = new_dictionary_of(m, cls, &pairs)?;
    ret(m, objc::autorelease(d))
}

/// Whether `obj`'s class, a subclass of NSDictionary, implements `sel`
/// itself, as a subclass that keeps its own storage implements the
/// primitive methods (`count`, `objectForKey:`, `keyEnumerator`).
fn overrides_dictionary(obj: Id, sel: &str) -> bool {
    let sel = objc::sel(sel);
    objc::lookup(objc::isa(obj), sel) != objc::lookup(classes().dictionary, sel)
}

/// A dictionary's entries. For a subclass with its own primitives (React
/// Native's `_RCTTypedModuleConstants`, say), they come from its
/// `keyEnumerator` and `objectForKey:`, as Foundation's other NSDictionary
/// methods get them.
pub fn dictionary_entries(m: &mut dyn Machine, obj: Id) -> Result<Vec<(Id, Id)>> {
    if !overrides_dictionary(obj, "keyEnumerator") {
        return Ok(entries(obj));
    }
    let e = objc::send(m, obj, "keyEnumerator", &[])?;
    let mut out = Vec::new();
    loop {
        let k = objc::send(m, e, "nextObject", &[])?;
        if k == 0 {
            break;
        }
        let v = objc::send(m, obj, "objectForKey:", &[k])?;
        out.push((k, v));
    }
    Ok(out)
}

fn object_for_key(m: &mut dyn Machine) -> Result<()> {
    let (obj, sel, key) = (m.x(0), m.x(1), m.x(2));
    // `objectForKeyedSubscript:` and `valueForKey:` go to a subclass's own
    // `objectForKey:`.
    if objc::sel_name(sel) != "objectForKey:" && overrides_dictionary(obj, "objectForKey:") {
        let v = objc::send(m, obj, "objectForKey:", &[key])?;
        return ret(m, v);
    }
    let v = lookup(m, obj, key)?.unwrap_or(0);
    ret(m, v)
}

fn all_keys(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let keys: Vec<Id> = dictionary_entries(m, obj)?
        .into_iter()
        .map(|(k, _)| k)
        .collect();
    ret(m, array(&keys))
}

fn all_values(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let values: Vec<Id> = dictionary_entries(m, obj)?
        .into_iter()
        .map(|(_, v)| v)
        .collect();
    ret(m, array(&values))
}

fn all_keys_for_object(m: &mut dyn Machine) -> Result<()> {
    let x = m.x(2);
    let mut keys = Vec::new();
    for (k, v) in entries(m.x(0)) {
        if is_equal(m, v, x)? {
            keys.push(k);
        }
    }
    ret(m, array(&keys))
}

fn key_enumerator(m: &mut dyn Machine) -> Result<()> {
    let keys: Vec<Id> = entries(m.x(0)).into_iter().map(|(k, _)| k).collect();
    ret(m, enumerator(keys))
}

fn value_enumerator(m: &mut dyn Machine) -> Result<()> {
    let values: Vec<Id> = entries(m.x(0)).into_iter().map(|(_, v)| v).collect();
    ret(m, enumerator(values))
}

fn enumerate_keys_and_objects(m: &mut dyn Machine, block: u64) -> Result<()> {
    let obj = m.x(0);
    let all = dictionary_entries(m, obj)?;
    let stop = mem::alloc(8);
    let mut result = Ok(());
    for (k, v) in all {
        result = crate::blocks::invoke(m, block, &[k, v, stop]);
        // SAFETY: our stop flag.
        if result.is_err() || unsafe { mem::read::<u8>(stop) } != 0 {
            break;
        }
    }
    mem::free(stop);
    result
}

fn objects_for_keys(m: &mut dyn Machine) -> Result<()> {
    let (obj, keys, marker) = (m.x(0), m.x(2), m.x(3));
    let mut out = Vec::new();
    for k in items(keys) {
        out.push(lookup(m, obj, k)?.unwrap_or(marker));
    }
    ret(m, array(&out))
}

fn dictionary_is_equal(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    if other == 0 || !objc::is_subclass(objc::isa(other), classes().dictionary) {
        return ret_bool(m, false);
    }
    let (a, b) = (entries(obj), entries(other));
    let mut equal = a.len() == b.len();
    if equal {
        for (k, v) in a {
            match lookup(m, other, k)? {
                Some(w) if is_equal(m, v, w)? => {}
                _ => {
                    equal = false;
                    break;
                }
            }
        }
    }
    ret_bool(m, equal)
}

fn dictionary_copy(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if !is_mutable(obj) {
        return ret(m, objc::retain(obj));
    }
    let e = entries(obj);
    let d = new_dictionary_of(m, classes().dictionary, &e)?;
    ret(m, d)
}

fn dictionary_mutable_copy(m: &mut dyn Machine) -> Result<()> {
    let e = entries(m.x(0));
    let d = new_dictionary_of(m, classes().mutable_dictionary, &e)?;
    ret(m, d)
}

fn dictionary_count(m: &mut dyn Machine) -> Result<()> {
    let n = entries(m.x(0)).len();
    ret(m, n as u64)
}

// NSMutableDictionary

fn set_object_for_key(m: &mut dyn Machine) -> Result<()> {
    let (obj, v, k) = (m.x(0), m.x(2), m.x(3));
    check_mutable(m, obj, "setObject:forKey:")?;
    if k == 0 {
        return exception::raise(
            m,
            exception::INVALID_ARGUMENT,
            "*** -[__NSDictionaryM setObject:forKey:]: key cannot be nil",
        );
    }
    if v == 0 {
        let key = super::describe(k);
        return exception::raise(
            m,
            exception::INVALID_ARGUMENT,
            &format!("*** -[__NSDictionaryM setObject:forKey:]: object cannot be nil (key: {key})"),
        );
    }
    dict_insert(m, obj, k, v)
}

/// `setObject:forKeyedSubscript:` and `setValue:forKey:`: nil removes.
fn set_or_remove(m: &mut dyn Machine) -> Result<()> {
    let (obj, v, k) = (m.x(0), m.x(2), m.x(3));
    check_mutable(m, obj, "setObject:forKeyedSubscript:")?;
    if k == 0 {
        return exception::raise(
            m,
            exception::INVALID_ARGUMENT,
            "*** -[__NSDictionaryM setObject:forKeyedSubscript:]: key cannot be nil",
        );
    }
    if v == 0 {
        return dict_remove(m, obj, k);
    }
    dict_insert(m, obj, k, v)
}

fn remove_object_for_key(m: &mut dyn Machine) -> Result<()> {
    let (obj, k) = (m.x(0), m.x(2));
    if k == 0 {
        return Ok(());
    }
    dict_remove(m, obj, k)
}

fn remove_objects_for_keys(m: &mut dyn Machine) -> Result<()> {
    let (obj, keys) = (m.x(0), m.x(2));
    for k in items(keys) {
        dict_remove(m, obj, k)?;
    }
    Ok(())
}

fn add_entries(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    if other == 0 {
        return Ok(());
    }
    for (k, v) in entries(other) {
        dict_insert(m, obj, k, v)?;
    }
    Ok(())
}

// ---- NSSet ------------------------------------------------------------------

/// Distinct items of `list`, by `isEqual:`.
fn distinct(m: &mut dyn Machine, list: Vec<Id>) -> Result<Vec<Id>> {
    let mut out: Vec<Id> = Vec::new();
    for x in list {
        if index_of(m, &out, x)?.is_none() {
            out.push(x);
        }
    }
    Ok(out)
}

fn set_with(m: &mut dyn Machine, cls: Class, list: Vec<Id>) -> Result<()> {
    let list = distinct(m, list)?;
    ret(m, objc::autorelease(new_array_of(cls, &list)))
}

fn set_init_with(m: &mut dyn Machine, obj: Id, list: Vec<Id>) -> Result<()> {
    let list = distinct(m, list)?;
    for &i in &list {
        objc::retain(i);
    }
    objc::payload(obj, |a: &mut ArrayData| a.items = list);
    ret(m, obj)
}

fn set_add(m: &mut dyn Machine) -> Result<()> {
    let (obj, x) = (m.x(0), m.x(2));
    if x == 0 {
        return Ok(());
    }
    let current = items(obj);
    if index_of(m, &current, x)?.is_none() {
        objc::retain(x);
        mutate(obj, |v| v.push(x));
    }
    Ok(())
}

fn set_add_all(m: &mut dyn Machine, obj: Id, more: Vec<Id>) -> Result<()> {
    for x in more {
        let current = items(obj);
        if index_of(m, &current, x)?.is_none() {
            objc::retain(x);
            mutate(obj, |v| v.push(x));
        }
    }
    Ok(())
}

fn set_remove(m: &mut dyn Machine) -> Result<()> {
    let (obj, x) = (m.x(0), m.x(2));
    let current = items(obj);
    if let Some(i) = index_of(m, &current, x)? {
        let mut old = 0;
        mutate(obj, |v| old = v.remove(i));
        objc::release(m, old)?;
    }
    Ok(())
}

fn set_minus(m: &mut dyn Machine, obj: Id, other: Vec<Id>, keep_common: bool) -> Result<()> {
    let current = items(obj);
    let mut keep = Vec::new();
    let mut drop = Vec::new();
    for x in current {
        let common = index_of(m, &other, x)?.is_some();
        if common == keep_common {
            keep.push(x);
        } else {
            drop.push(x);
        }
    }
    mutate(obj, |v| *v = keep);
    for o in drop {
        objc::release(m, o)?;
    }
    Ok(())
}

fn set_is_equal(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    if other == 0 || !objc::is_subclass(objc::isa(other), classes().set) {
        return ret_bool(m, false);
    }
    let (a, b) = (items(obj), items(other));
    let mut equal = a.len() == b.len();
    for x in a {
        if !equal {
            break;
        }
        equal = index_of(m, &b, x)?.is_some();
    }
    ret_bool(m, equal)
}

fn set_intersects(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    let b = items_of(other);
    let mut v = false;
    for x in items(obj) {
        if index_of(m, &b, x)?.is_some() {
            v = true;
            break;
        }
    }
    ret_bool(m, v)
}

fn set_is_subset(m: &mut dyn Machine) -> Result<()> {
    let (obj, other) = (m.x(0), m.x(2));
    let b = items_of(other);
    let mut v = true;
    for x in items(obj) {
        if index_of(m, &b, x)?.is_none() {
            v = false;
            break;
        }
    }
    ret_bool(m, v)
}

fn set_copy(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if !is_mutable(obj) {
        return ret(m, objc::retain(obj));
    }
    ret(m, new_array_of(classes().set, &items(obj)))
}

fn set_mutable_copy(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    ret(m, new_array_of(classes().mutable_set, &items(obj)))
}

fn set_enumerate(m: &mut dyn Machine, block: u64) -> Result<()> {
    let stop = mem::alloc(8);
    let mut result = Ok(());
    for it in this_items(m) {
        result = crate::blocks::invoke(m, block, &[it, stop]);
        // SAFETY: our stop flag.
        if result.is_err() || unsafe { mem::read::<u8>(stop) } != 0 {
            break;
        }
    }
    mem::free(stop);
    result
}

// ---- Setup ------------------------------------------------------------------

// ---- NSSortDescriptor -------------------------------------------------------

/// Compares `a` and `b` by each descriptor in turn: the values at the
/// descriptor's key path (the objects themselves without one), with its
/// selector (`compare:` by default), reversed when it isn't ascending.
fn comparator_descriptors(
    descriptors: Vec<Id>,
) -> impl FnMut(&mut dyn Machine, Id, Id) -> Result<i64> {
    move |m, a, b| {
        for &d in &descriptors {
            let key = super::props::get(d, "key");
            let (x, y) = if key == 0 {
                (a, b)
            } else {
                let x = objc::send(m, a, "valueForKeyPath:", &[key])?;
                let y = objc::send(m, b, "valueForKeyPath:", &[key])?;
                (x, y)
            };
            let order = match (x, y) {
                (0, 0) => 0,
                (0, _) => -1,
                (_, 0) => 1,
                _ => {
                    let sel = match super::props::get(d, "selector") {
                        0 => objc::sel("compare:"),
                        s => s,
                    };
                    comparator_selector(sel)(m, x, y)?
                }
            };
            let order = if super::props::get(d, "ascending") & 0xff != 0 {
                order
            } else {
                -order
            };
            if order != 0 {
                return Ok(order);
            }
        }
        Ok(0)
    }
}

fn setup_sort_descriptor(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSSortDescriptor", Some(nsobject), true);
    super::props::copies(cls, &["key"]);
    super::props::scalars(cls, &[("ascending", 1), ("selector", 0)]);
    fn init(m: &mut dyn Machine, obj: Id, key: Id, ascending: u64, selector: u64) -> Result<()> {
        let key = if key == 0 {
            0
        } else {
            objc::send(m, key, "copy", &[])?
        };
        super::props::set_object(m, obj, "key", key)?;
        objc::release(m, key)?;
        super::props::set_raw(obj, "ascending", ascending & 0xff);
        super::props::set_raw(obj, "selector", selector);
        ret(m, obj)
    }
    im(cls, "initWithKey:ascending:", |m| {
        let (obj, key, asc) = (m.x(0), m.x(2), m.x(3));
        init(m, obj, key, asc, 0)
    });
    im(cls, "initWithKey:ascending:selector:", |m| {
        let (obj, key, asc, sel) = (m.x(0), m.x(2), m.x(3), m.x(4));
        init(m, obj, key, asc, sel)
    });
    fn make(m: &mut dyn Machine, cls: Class, key: Id, asc: u64, sel: u64) -> Result<()> {
        let obj = objc::send(m, cls, "alloc", &[])?;
        init(m, obj, key, asc, sel)?;
        let obj = objc::autorelease(m.x(0));
        ret(m, obj)
    }
    cm(cls, "sortDescriptorWithKey:ascending:", |m| {
        let (cls, key, asc) = (m.x(0), m.x(2), m.x(3));
        make(m, cls, key, asc, 0)
    });
    cm(cls, "sortDescriptorWithKey:ascending:selector:", |m| {
        let (cls, key, asc, sel) = (m.x(0), m.x(2), m.x(3), m.x(4));
        make(m, cls, key, asc, sel)
    });
    im(cls, "reversedSortDescriptor", |m| {
        let d = m.x(0);
        let (key, asc, sel) = (
            super::props::get(d, "key"),
            super::props::get(d, "ascending"),
            super::props::get(d, "selector"),
        );
        let cls = objc::isa(d);
        make(m, cls, key, (asc & 0xff == 0) as u64, sel)
    });
    im(cls, "compareObject:toObject:", |m| {
        let (d, a, b) = (m.x(0), m.x(2), m.x(3));
        let order = comparator_descriptors(vec![d])(m, a, b)?;
        ret(m, order.signum() as u64)
    });
}

// ---- Property list files -------------------------------------------------------

fn subclass_of(mut cls: Class, name: &str) -> bool {
    while cls != 0 {
        if objc::class_name(cls) == name {
            return true;
        }
        cls = objc::superclass(cls);
    }
    false
}

/// The array or dictionary a property list file at `path` holds
/// (autoreleased; mutable when `cls` is the mutable class), or nil when it
/// can't be read or holds something else.
fn contents_of(m: &mut dyn Machine, cls: Class, path: Option<String>, err: u64) -> Result<Id> {
    let want_array = subclass_of(cls, "NSArray");
    let bytes = path.and_then(|p| crate::host::files().read(p.as_ref()).ok());
    let value = bytes.and_then(|b| plist::Value::from_reader(std::io::Cursor::new(b)).ok());
    let ok = match &value {
        Some(plist::Value::Array(_)) => want_array,
        Some(plist::Value::Dictionary(_)) => !want_array,
        _ => false,
    };
    if !ok {
        if err != 0 {
            let e = super::error::error(m, super::error::COCOA_DOMAIN, 260, None)?;
            // SAFETY: an `NSError **`.
            unsafe { mem::write(err, e) };
        }
        return Ok(0);
    }
    let v = super::url::from_plist(m, value.as_ref().unwrap())?;
    let mutable = subclass_of(cls, "NSMutableArray") || subclass_of(cls, "NSMutableDictionary");
    if mutable {
        let c = objc::send(m, v, "mutableCopy", &[])?;
        return Ok(objc::autorelease(c));
    }
    Ok(v)
}

/// `arrayWithContentsOfFile:`, `dictionaryWithContentsOfURL:error:` and
/// the rest, and their `init` forms, which return the object retained.
pub(crate) fn setup_contents_of() {
    use objc::{add_class_method as cm, add_method as im};
    fn path_arg(m: &dyn Machine) -> Option<String> {
        let a = m.x(2);
        let sel = objc::sel_name(m.x(1));
        if sel.contains("URL") {
            super::url::file_path(a)
        } else {
            string_value(a)
        }
    }
    fn err_arg(m: &dyn Machine) -> u64 {
        if objc::sel_name(m.x(1)).ends_with("error:") {
            m.x(3)
        } else {
            0
        }
    }
    fn class_form(m: &mut dyn Machine) -> Result<()> {
        let (cls, path, err) = (m.x(0), path_arg(m), err_arg(m));
        let v = contents_of(m, cls, path, err)?;
        ret(m, v)
    }
    fn init_form(m: &mut dyn Machine) -> Result<()> {
        let (obj, path, err) = (m.x(0), path_arg(m), err_arg(m));
        let cls = objc::isa(obj);
        let v = contents_of(m, cls, path, err)?;
        objc::release(m, obj)?;
        ret(m, objc::retain(v))
    }
    for (name, prefix) in [("NSArray", "array"), ("NSDictionary", "dictionary")] {
        let Some(cls) = objc::class_named(name) else {
            continue;
        };
        for tail in ["File:", "URL:", "URL:error:"] {
            cm(cls, &format!("{prefix}WithContentsOf{tail}"), class_form);
            im(cls, &format!("initWithContentsOf{tail}"), init_form);
        }
    }
}

pub(crate) fn setup(nsobject: Class) -> Classes {
    use objc::{add_class_method as cm, add_method as im, define_class};
    setup_sort_descriptor(nsobject);
    let enumerator_cls = define_class("NSEnumerator", Some(nsobject), true);
    im(enumerator_cls, "nextObject", next_object);
    im(enumerator_cls, "allObjects", |m| {
        let rest = enumerator_rest(m.x(0));
        ret(m, array(&rest))
    });
    im(
        enumerator_cls,
        "countByEnumeratingWithState:objects:count:",
        fast_enumerate,
    );

    // NSArray
    let array_cls = define_class("NSArray", Some(nsobject), true);
    let mutable_array = define_class("NSMutableArray", Some(array_cls), true);
    for (sel, f) in [
        ("array", array_empty as HostFn),
        // `new` is alloc + init: the caller owns the result.
        ("new", |m| {
            let cls = m.x(0);
            ret(m, new_array_of(cls, &[]))
        }),
        ("arrayWithObjects:count:", array_with_objects_count),
        ("arrayWithArray:", array_class_with_array),
        ("arrayWithObject:", array_with_object),
        ("arrayWithObjects:", array_with_objects),
    ] {
        cm(array_cls, sel, f);
    }
    for (sel, f) in [
        ("init", array_init as HostFn),
        ("initWithObjects:count:", array_init_with_objects_count),
        ("initWithArray:", array_init_with_array),
        ("initWithArray:copyItems:", array_init_with_array),
        ("initWithObjects:", array_init_with_objects),
        ("count", count),
        ("objectAtIndex:", object_at),
        ("objectsAtIndexes:", objects_at_indexes),
        // KVC on a collection asks each element, with NSNull for nil.
        ("valueForKey:", |m| {
            let (obj, key) = (m.x(0), m.x(2));
            let v = collect_values(m, obj, key)?;
            ret(m, array(&v))
        }),
        ("objectAtIndexedSubscript:", object_at),
        ("firstObject", first_object),
        ("lastObject", last_object),
        ("containsObject:", contains),
        ("indexOfObject:", index_of_object),
        ("indexOfObjectIdenticalTo:", index_of_identical),
        ("indexOfObjectPassingTest:", index_of_object_passing),
        (
            "indexOfObjectWithOptions:passingTest:",
            index_of_object_with_options_passing,
        ),
        ("indexesOfObjectsPassingTest:", |m| {
            let block = m.x(2);
            indexes_passing(m, block)
        }),
        ("indexesOfObjectsWithOptions:passingTest:", |m| {
            let block = m.x(3);
            indexes_passing(m, block)
        }),
        ("arrayByAddingObject:", array_by_adding),
        ("arrayByAddingObjectsFromArray:", array_by_adding_array),
        ("componentsJoinedByString:", joined),
        ("subarrayWithRange:", subarray),
        ("getObjects:range:", get_objects_range),
        ("objectEnumerator", object_enumerator),
        ("reverseObjectEnumerator", reverse_enumerator),
        ("enumerateObjectsUsingBlock:", enumerate_objects),
        (
            "enumerateObjectsWithOptions:usingBlock:",
            enumerate_objects_options,
        ),
        ("makeObjectsPerformSelector:", make_objects_perform),
        (
            "makeObjectsPerformSelector:withObject:",
            make_objects_perform,
        ),
        ("sortedArrayUsingComparator:", sorted_using_comparator),
        (
            "sortedArrayWithOptions:usingComparator:",
            sorted_with_options_comparator,
        ),
        ("sortedArrayUsingSelector:", sorted_using_selector),
        ("sortedArrayUsingDescriptors:", |m| {
            let descriptors = items_of(m.x(2));
            let mut items = this_items(m);
            sort_by(m, &mut items, &mut comparator_descriptors(descriptors))?;
            ret(m, array(&items))
        }),
        ("isEqualToArray:", array_is_equal),
        ("isEqual:", array_is_equal),
        ("hash", collection_hash),
        ("description", collection_description),
        ("debugDescription", collection_description),
        ("copyWithZone:", array_copy),
        ("mutableCopyWithZone:", array_mutable_copy),
        ("countByEnumeratingWithState:objects:count:", fast_enumerate),
    ] {
        im(array_cls, sel, f);
    }
    cm(mutable_array, "arrayWithCapacity:", array_with_capacity);
    for (sel, f) in [
        ("initWithCapacity:", array_init as HostFn),
        ("addObject:", array_add),
        ("addObjectsFromArray:", array_add_from),
        ("insertObject:atIndex:", array_insert),
        ("removeObjectAtIndex:", array_remove_at),
        ("removeLastObject", array_remove_last),
        ("removeObjectsInRange:", array_remove_range),
        ("removeObject:", array_remove_object),
        ("removeObjectsInArray:", array_remove_objects_in_array),
        ("removeObjectIdenticalTo:", array_remove_identical),
        ("removeAllObjects", remove_all),
        ("replaceObjectAtIndex:withObject:", array_replace),
        ("setObject:atIndexedSubscript:", array_set_at_subscript),
        ("exchangeObjectAtIndex:withObjectAtIndex:", array_exchange),
        ("sortUsingComparator:", |m| {
            let block = m.x(2);
            sort_in_place(m, &mut comparator_block(block))
        }),
        ("sortWithOptions:usingComparator:", |m| {
            let block = m.x(3);
            sort_in_place(m, &mut comparator_block(block))
        }),
        ("sortUsingSelector:", |m| {
            let sel = m.x(2);
            sort_in_place(m, &mut comparator_selector(sel))
        }),
        ("sortUsingDescriptors:", |m| {
            let descriptors = items_of(m.x(2));
            sort_in_place(m, &mut comparator_descriptors(descriptors))
        }),
    ] {
        im(mutable_array, sel, f);
    }

    // NSDictionary
    let dict_cls = define_class("NSDictionary", Some(nsobject), true);
    let mutable_dict = define_class("NSMutableDictionary", Some(dict_cls), true);
    for (sel, f) in [
        ("dictionary", dictionary_empty as HostFn),
        ("new", |m| {
            let cls = m.x(0);
            let d = new_dictionary_of(m, cls, &[])?;
            ret(m, d)
        }),
        (
            "dictionaryWithObjects:forKeys:count:",
            dictionary_with_objects_keys_count,
        ),
        ("dictionaryWithDictionary:", dictionary_with_dictionary),
        (
            "dictionaryWithObject:forKey:",
            dictionary_with_object_for_key,
        ),
        (
            "dictionaryWithObjects:forKeys:",
            dictionary_with_objects_for_keys,
        ),
        (
            "dictionaryWithObjectsAndKeys:",
            dictionary_with_objects_and_keys,
        ),
    ] {
        cm(dict_cls, sel, f);
    }
    for (sel, f) in [
        ("init", dictionary_init as HostFn),
        (
            "initWithObjects:forKeys:count:",
            dictionary_init_with_objects_keys_count,
        ),
        ("initWithDictionary:", dictionary_init_with_dictionary),
        (
            "initWithDictionary:copyItems:",
            dictionary_init_with_dictionary,
        ),
        ("count", dictionary_count),
        ("objectForKey:", object_for_key),
        ("objectForKeyedSubscript:", object_for_key),
        ("valueForKey:", object_for_key),
        ("allKeys", all_keys),
        ("allValues", all_values),
        ("allKeysForObject:", all_keys_for_object),
        ("keyEnumerator", key_enumerator),
        ("objectEnumerator", value_enumerator),
        ("objectsForKeys:notFoundMarker:", objects_for_keys),
        ("enumerateKeysAndObjectsUsingBlock:", |m| {
            let b = m.x(2);
            enumerate_keys_and_objects(m, b)
        }),
        ("enumerateKeysAndObjectsWithOptions:usingBlock:", |m| {
            let b = m.x(3);
            enumerate_keys_and_objects(m, b)
        }),
        ("isEqualToDictionary:", dictionary_is_equal),
        ("isEqual:", dictionary_is_equal),
        ("hash", |m| {
            let n = entries(m.x(0)).len();
            ret(m, n as u64)
        }),
        ("description", collection_description),
        ("debugDescription", collection_description),
        ("copyWithZone:", dictionary_copy),
        ("mutableCopyWithZone:", dictionary_mutable_copy),
        ("countByEnumeratingWithState:objects:count:", fast_enumerate),
    ] {
        im(dict_cls, sel, f);
    }
    cm(mutable_dict, "dictionaryWithCapacity:", dictionary_empty);
    for (sel, f) in [
        ("initWithCapacity:", dictionary_init as HostFn),
        ("setObject:forKey:", set_object_for_key),
        ("setObject:forKeyedSubscript:", set_or_remove),
        ("setValue:forKey:", set_or_remove),
        ("removeObjectForKey:", remove_object_for_key),
        ("removeObjectsForKeys:", remove_objects_for_keys),
        ("removeAllObjects", remove_all),
        ("addEntriesFromDictionary:", add_entries),
        ("setDictionary:", |m| {
            remove_all(m)?;
            add_entries(m)
        }),
    ] {
        im(mutable_dict, sel, f);
    }

    // NSSet
    let set_cls = define_class("NSSet", Some(nsobject), true);
    let mutable_set = define_class("NSMutableSet", Some(set_cls), true);
    for (sel, f) in [
        (
            "set",
            (|m| {
                let cls = m.x(0);
                set_with(m, cls, Vec::new())
            }) as HostFn,
        ),
        ("new", |m| {
            let cls = m.x(0);
            ret(m, new_array_of(cls, &[]))
        }),
        ("setWithArray:", |m| {
            let (cls, a) = (m.x(0), m.x(2));
            set_with(m, cls, items_of(a))
        }),
        ("setWithSet:", |m| {
            let (cls, a) = (m.x(0), m.x(2));
            set_with(m, cls, items_of(a))
        }),
        ("setWithObject:", |m| {
            let (cls, a) = (m.x(0), m.x(2));
            set_with(m, cls, vec![a])
        }),
        ("setWithObjects:", |m| {
            let (cls, first) = (m.x(0), m.x(2));
            let list = nil_terminated(m, first);
            set_with(m, cls, list)
        }),
        ("setWithObjects:count:", |m| {
            let (cls, p, n) = (m.x(0), m.x(2), m.x(3));
            set_with(m, cls, read_ids(p, n))
        }),
    ] {
        cm(set_cls, sel, f);
    }
    for (sel, f) in [
        ("init", array_init as HostFn),
        ("initWithArray:", |m| {
            let (obj, a) = (m.x(0), m.x(2));
            set_init_with(m, obj, items_of(a))
        }),
        ("initWithSet:", |m| {
            let (obj, a) = (m.x(0), m.x(2));
            set_init_with(m, obj, items_of(a))
        }),
        ("initWithObjects:count:", |m| {
            let (obj, p, n) = (m.x(0), m.x(2), m.x(3));
            set_init_with(m, obj, read_ids(p, n))
        }),
        ("initWithObjects:", |m| {
            let (obj, first) = (m.x(0), m.x(2));
            let list = nil_terminated(m, first);
            set_init_with(m, obj, list)
        }),
        ("count", count),
        ("anyObject", first_object),
        ("valueForKey:", |m| {
            let (obj, key) = (m.x(0), m.x(2));
            let v = collect_values(m, obj, key)?;
            ret(m, set(&v))
        }),
        ("allObjects", |m| {
            let items = this_items(m);
            ret(m, array(&items))
        }),
        ("member:", set_member),
        ("containsObject:", contains),
        ("objectEnumerator", object_enumerator),
        ("setByAddingObject:", |m| {
            let x = m.x(2);
            let mut list = this_items(m);
            list.push(x);
            let cls = classes().set;
            set_with(m, cls, list)
        }),
        ("setByAddingObjectsFromSet:", |m| {
            let other = m.x(2);
            let mut list = this_items(m);
            list.extend(items_of(other));
            let cls = classes().set;
            set_with(m, cls, list)
        }),
        ("setByAddingObjectsFromArray:", |m| {
            let other = m.x(2);
            let mut list = this_items(m);
            list.extend(items_of(other));
            let cls = classes().set;
            set_with(m, cls, list)
        }),
        ("isEqualToSet:", set_is_equal),
        ("isEqual:", set_is_equal),
        ("intersectsSet:", set_intersects),
        ("isSubsetOfSet:", set_is_subset),
        ("hash", collection_hash),
        ("description", collection_description),
        ("enumerateObjectsUsingBlock:", |m| {
            let b = m.x(2);
            set_enumerate(m, b)
        }),
        ("enumerateObjectsWithOptions:usingBlock:", |m| {
            let b = m.x(3);
            set_enumerate(m, b)
        }),
        ("copyWithZone:", set_copy),
        ("mutableCopyWithZone:", set_mutable_copy),
        ("countByEnumeratingWithState:objects:count:", fast_enumerate),
    ] {
        im(set_cls, sel, f);
    }
    cm(mutable_set, "setWithCapacity:", |m| {
        let cls = m.x(0);
        set_with(m, cls, Vec::new())
    });
    for (sel, f) in [
        ("initWithCapacity:", array_init as HostFn),
        ("addObject:", set_add),
        ("removeObject:", set_remove),
        ("removeAllObjects", remove_all),
        ("addObjectsFromArray:", |m| {
            let (obj, a) = (m.x(0), m.x(2));
            set_add_all(m, obj, items_of(a))
        }),
        ("unionSet:", |m| {
            let (obj, a) = (m.x(0), m.x(2));
            set_add_all(m, obj, items_of(a))
        }),
        ("minusSet:", |m| {
            let (obj, a) = (m.x(0), m.x(2));
            set_minus(m, obj, items_of(a), false)
        }),
        ("intersectSet:", |m| {
            let (obj, a) = (m.x(0), m.x(2));
            set_minus(m, obj, items_of(a), true)
        }),
    ] {
        im(mutable_set, sel, f);
    }

    let c = Classes {
        array: array_cls,
        mutable_array,
        dictionary: dict_cls,
        mutable_dictionary: mutable_dict,
        set: set_cls,
        mutable_set,
        enumerator: enumerator_cls,
    };
    CLASSES.with(|cell| cell.set(c));
    c
}
