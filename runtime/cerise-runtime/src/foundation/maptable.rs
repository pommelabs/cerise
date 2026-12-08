//! NSHashTable, NSMapTable and NSPointerArray, with strong or zeroing weak
//! entries.
//!
//! A weak entry lives in a small cell registered as a `__weak` location,
//! so it reads as nil once its object is deallocated; such entries drop
//! out of the table.

use cerise_abi::{Machine, Result};

use super::collections::{array, is_equal};
use super::{ret, ret_bool};
use crate::mem;
use crate::objc::{self, weak, Class, Id, Payload};

const WEAK_MEMORY: u64 = 5;
const COPY_IN: u64 = 1 << 16;

/// How a table holds its keys or values.
#[derive(Clone, Copy, Default, PartialEq)]
enum Kind {
    /// Retained objects.
    #[default]
    Strong,
    /// Zeroing weak references.
    Weak,
    /// Plain pointers or integers, neither retained nor sent messages.
    Opaque,
}

/// The `Kind` and whether to compare by pointer, from
/// `NSPointerFunctionsOptions`: memory in the low byte, personality in the
/// next.
fn kind_of(options: u64) -> (Kind, bool) {
    let memory = options & 0xff;
    let personality = (options >> 8) & 0xff;
    // Opaque (1), object pointer (2), C string (3), struct (4), integer (5).
    let by_pointer = matches!(personality, 1..=5);
    let kind = if memory == WEAK_MEMORY {
        Kind::Weak
    } else if matches!(memory, 2..=4) || matches!(personality, 1 | 3 | 4 | 5) {
        Kind::Opaque
    } else {
        Kind::Strong
    };
    (kind, by_pointer)
}

/// One entry's key or value.
struct Slot {
    kind: Kind,
    /// The object or pointer, or the weak cell's address.
    value: u64,
}

impl Slot {
    fn new(obj: Id, kind: Kind) -> Slot {
        match kind {
            Kind::Weak => {
                let cell = mem::alloc(8);
                weak::store(cell, obj);
                Slot { kind, value: cell }
            }
            Kind::Strong => Slot {
                kind,
                value: objc::retain(obj),
            },
            Kind::Opaque => Slot { kind, value: obj },
        }
    }

    fn get(&self) -> Id {
        if self.kind == Kind::Weak {
            // SAFETY: our weak cell.
            unsafe { mem::read(self.value) }
        } else {
            self.value
        }
    }

    /// Whether a weak reference went to nil.
    fn dead(&self) -> bool {
        self.kind == Kind::Weak && self.get() == 0
    }

    /// The object to release when the slot goes, if strong.
    fn strong(&self) -> Option<Id> {
        (self.kind == Kind::Strong).then_some(self.value)
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        if self.kind == Kind::Weak {
            weak::store(self.value, 0);
            mem::free(self.value);
        }
    }
}

#[derive(Default)]
struct TableData {
    key_kind: Kind,
    value_kind: Kind,
    /// Keys compare by pointer rather than `isEqual:`.
    key_by_pointer: bool,
    copy_keys: bool,
    /// Hash tables use only the keys.
    entries: Vec<(Slot, Option<Slot>)>,
}

impl Payload for TableData {
    fn references(&self) -> Vec<Id> {
        self.entries
            .iter()
            .flat_map(|(k, v)| [k.strong(), v.as_ref().and_then(Slot::strong)])
            .flatten()
            .collect()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl TableData {
    /// Drops entries whose weak key or value is gone; returns the strong
    /// objects they held, to release.
    fn prune(&mut self) -> Vec<Id> {
        let mut released = Vec::new();
        self.entries.retain(|(k, v)| {
            let dead = k.dead() || v.as_ref().is_some_and(Slot::dead);
            if dead {
                released.extend(k.strong());
                released.extend(v.as_ref().and_then(Slot::strong));
            }
            !dead
        });
        released
    }
}

fn live(m: &mut dyn Machine, obj: Id) -> Result<Vec<(Id, Id)>> {
    let (pairs, released) = objc::payload(obj, |t: &mut TableData| {
        let released = t.prune();
        let pairs = t
            .entries
            .iter()
            .map(|(k, v)| (k.get(), v.as_ref().map_or(0, Slot::get)))
            .collect();
        (pairs, released)
    });
    for r in released {
        objc::release(m, r)?;
    }
    Ok(pairs)
}

fn find(m: &mut dyn Machine, obj: Id, key: Id) -> Result<Option<usize>> {
    let by_pointer = objc::payload(obj, |t: &mut TableData| t.key_by_pointer);
    for (i, (k, _)) in live(m, obj)?.into_iter().enumerate() {
        if k == key || (!by_pointer && is_equal(m, k, key)?) {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

fn make(cls: Class, key_options: u64, value_options: u64) -> Id {
    let obj = objc::create_instance(cls);
    configure(obj, key_options, value_options);
    obj
}

fn configure(obj: Id, key_options: u64, value_options: u64) {
    objc::payload(obj, |t: &mut TableData| {
        let (key_kind, by_pointer) = kind_of(key_options);
        t.key_kind = key_kind;
        t.key_by_pointer = by_pointer;
        t.value_kind = kind_of(value_options).0;
        t.copy_keys = key_options & COPY_IN != 0 && key_kind != Kind::Opaque;
    });
}

fn remove_at(m: &mut dyn Machine, obj: Id, i: usize) -> Result<()> {
    let slots = objc::payload(obj, |t: &mut TableData| t.entries.remove(i));
    let strong: Vec<Id> = [slots.0.strong(), slots.1.as_ref().and_then(Slot::strong)]
        .into_iter()
        .flatten()
        .collect();
    drop(slots);
    for s in strong {
        objc::release(m, s)?;
    }
    Ok(())
}

// ---- NSHashTable --------------------------------------------------------------

fn hash_add(m: &mut dyn Machine) -> Result<()> {
    let (obj, x) = (m.x(0), m.x(2));
    if x == 0 || find(m, obj, x)?.is_some() {
        return Ok(());
    }
    let kind = objc::payload(obj, |t: &mut TableData| t.key_kind);
    let slot = Slot::new(x, kind);
    objc::payload(obj, |t: &mut TableData| t.entries.push((slot, None)));
    Ok(())
}

fn hash_remove(m: &mut dyn Machine) -> Result<()> {
    let (obj, x) = (m.x(0), m.x(2));
    match find(m, obj, x)? {
        Some(i) => remove_at(m, obj, i),
        None => Ok(()),
    }
}

fn hash_member(m: &mut dyn Machine) -> Result<()> {
    let (obj, x) = (m.x(0), m.x(2));
    let v = match find(m, obj, x)? {
        Some(i) => live(m, obj)?[i].0,
        None => 0,
    };
    ret(m, v)
}

fn keys(m: &mut dyn Machine, obj: Id) -> Result<Vec<Id>> {
    Ok(live(m, obj)?.into_iter().map(|(k, _)| k).collect())
}

fn remove_all(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let entries = objc::payload(obj, |t: &mut TableData| std::mem::take(&mut t.entries));
    let strong: Vec<Id> = entries
        .iter()
        .flat_map(|(k, v)| [k.strong(), v.as_ref().and_then(Slot::strong)])
        .flatten()
        .collect();
    drop(entries);
    for s in strong {
        objc::release(m, s)?;
    }
    Ok(())
}

/// `countByEnumeratingWithState:objects:count:` over the live keys.
fn fast_enumerate(m: &mut dyn Machine) -> Result<()> {
    let (obj, state, buffer, capacity) = (m.x(0), m.x(2), m.x(3), m.x(4));
    let items = keys(m, obj)?;
    // SAFETY: an NSFastEnumerationState and room for `capacity` objects.
    unsafe {
        let start = mem::read::<u64>(state) as usize;
        let n = items.len().saturating_sub(start).min(capacity as usize);
        for (i, &it) in items[start..start + n].iter().enumerate() {
            mem::write(buffer + 8 * i as u64, it);
        }
        mem::write(state, (start + n) as u64);
        mem::write(state + 8, buffer);
        mem::write(state + 16, state + 24);
        ret(m, n as u64)
    }
}

// ---- NSMapTable -----------------------------------------------------------------

fn map_get(m: &mut dyn Machine) -> Result<()> {
    let (obj, key) = (m.x(0), m.x(2));
    let v = match find(m, obj, key)? {
        Some(i) => live(m, obj)?[i].1,
        None => 0,
    };
    ret(m, v)
}

fn map_set(m: &mut dyn Machine) -> Result<()> {
    let (obj, value, key) = (m.x(0), m.x(2), m.x(3));
    if key == 0 {
        return Ok(());
    }
    if let Some(i) = find(m, obj, key)? {
        remove_at(m, obj, i)?;
    }
    if value == 0 {
        return Ok(());
    }
    let (kw, vw, copy) = objc::payload(obj, |t: &mut TableData| {
        (t.key_kind, t.value_kind, t.copy_keys)
    });
    let key = if copy {
        let c = objc::send(m, key, "copy", &[])?;
        objc::autorelease(c)
    } else {
        key
    };
    let slots = (Slot::new(key, kw), Some(Slot::new(value, vw)));
    objc::payload(obj, |t: &mut TableData| t.entries.push(slots));
    Ok(())
}

fn map_remove(m: &mut dyn Machine) -> Result<()> {
    let (obj, key) = (m.x(0), m.x(2));
    match find(m, obj, key)? {
        Some(i) => remove_at(m, obj, i),
        None => Ok(()),
    }
}

fn enumerator_of(m: &mut dyn Machine, items: Vec<Id>) -> Result<Id> {
    let a = array(&items);
    objc::send(m, a, "objectEnumerator", &[])
}

// ---- NSPointerArray ---------------------------------------------------------------

/// An NSPointerArray's entries. Unlike the tables, it keeps NULL entries
/// (and weak ones whose object went away) until `compact` or a removal.
#[derive(Default)]
struct PointerArrayData {
    kind: Kind,
    options: u64,
    items: Vec<Option<Slot>>,
}

impl Payload for PointerArrayData {
    fn references(&self) -> Vec<Id> {
        self.items
            .iter()
            .flatten()
            .filter_map(Slot::strong)
            .collect()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn pointer_array_configure(obj: Id, options: u64) {
    objc::payload(obj, |a: &mut PointerArrayData| {
        a.kind = kind_of(options).0;
        a.options = options;
    });
}

fn pointer_slot(obj: Id, p: Id) -> Option<Slot> {
    let kind = objc::payload(obj, |a: &mut PointerArrayData| a.kind);
    (p != 0).then(|| Slot::new(p, kind))
}

fn pointer_items(obj: Id) -> Vec<Id> {
    objc::payload(obj, |a: &mut PointerArrayData| {
        a.items
            .iter()
            .map(|s| s.as_ref().map_or(0, Slot::get))
            .collect()
    })
}

/// Releases what a removed entry held, if it was strong.
fn release_slot(m: &mut dyn Machine, slot: Option<Slot>) -> Result<()> {
    let strong = slot.as_ref().and_then(Slot::strong);
    drop(slot);
    match strong {
        Some(s) => objc::release(m, s),
        None => Ok(()),
    }
}

fn pointer_array_setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let pa = define_class("NSPointerArray", Some(nsobject), true);
    cm(pa, "strongObjectsPointerArray", |m| {
        let cls = m.x(0);
        let obj = objc::create_instance(cls);
        pointer_array_configure(obj, 0);
        ret(m, objc::autorelease(obj))
    });
    cm(pa, "weakObjectsPointerArray", |m| {
        let cls = m.x(0);
        let obj = objc::create_instance(cls);
        pointer_array_configure(obj, WEAK_MEMORY);
        ret(m, objc::autorelease(obj))
    });
    cm(pa, "pointerArrayWithOptions:", |m| {
        let (cls, o) = (m.x(0), m.x(2));
        let obj = objc::create_instance(cls);
        pointer_array_configure(obj, o);
        ret(m, objc::autorelease(obj))
    });
    im(pa, "init", |m| {
        let obj = m.x(0);
        pointer_array_configure(obj, 0);
        ret(m, obj)
    });
    im(pa, "initWithOptions:", |m| {
        let (obj, o) = (m.x(0), m.x(2));
        pointer_array_configure(obj, o);
        ret(m, obj)
    });
    im(pa, "count", |m| {
        let obj = m.x(0);
        let n = objc::payload(obj, |a: &mut PointerArrayData| a.items.len());
        ret(m, n as u64)
    });
    im(pa, "setCount:", |m| {
        let (obj, n) = (m.x(0), m.x(2) as usize);
        let removed = objc::payload(obj, |a: &mut PointerArrayData| {
            if n < a.items.len() {
                a.items.split_off(n)
            } else {
                a.items.resize_with(n, || None);
                Vec::new()
            }
        });
        for s in removed {
            release_slot(m, s)?;
        }
        Ok(())
    });
    im(pa, "pointerAtIndex:", |m| {
        let (obj, i) = (m.x(0), m.x(2) as usize);
        let p = pointer_items(obj).get(i).copied();
        match p {
            Some(p) => ret(m, p),
            None => super::exception::raise(
                m,
                super::exception::RANGE,
                "-[NSPointerArray pointerAtIndex:]: index beyond bounds",
            ),
        }
    });
    im(pa, "addPointer:", |m| {
        let (obj, p) = (m.x(0), m.x(2));
        let slot = pointer_slot(obj, p);
        objc::payload(obj, |a: &mut PointerArrayData| a.items.push(slot));
        Ok(())
    });
    im(pa, "insertPointer:atIndex:", |m| {
        let (obj, p, i) = (m.x(0), m.x(2), m.x(3) as usize);
        let slot = pointer_slot(obj, p);
        objc::payload(obj, |a: &mut PointerArrayData| {
            let i = i.min(a.items.len());
            a.items.insert(i, slot)
        });
        Ok(())
    });
    im(pa, "replacePointerAtIndex:withPointer:", |m| {
        let (obj, i, p) = (m.x(0), m.x(2) as usize, m.x(3));
        let slot = pointer_slot(obj, p);
        let old = objc::payload(obj, |a: &mut PointerArrayData| {
            a.items.get_mut(i).map(|s| std::mem::replace(s, slot))
        });
        release_slot(m, old.flatten())
    });
    im(pa, "removePointerAtIndex:", |m| {
        let (obj, i) = (m.x(0), m.x(2) as usize);
        let old = objc::payload(obj, |a: &mut PointerArrayData| {
            (i < a.items.len()).then(|| a.items.remove(i))
        });
        release_slot(m, old.flatten())
    });
    im(pa, "compact", |m| {
        let obj = m.x(0);
        let removed = objc::payload(obj, |a: &mut PointerArrayData| {
            let (keep, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut a.items)
                .into_iter()
                .partition(|s| s.as_ref().is_some_and(|s| !s.dead()));
            a.items = keep;
            gone
        });
        for s in removed {
            release_slot(m, s)?;
        }
        Ok(())
    });
    im(pa, "allObjects", |m| {
        let obj = m.x(0);
        let items: Vec<Id> = pointer_items(obj).into_iter().filter(|&p| p != 0).collect();
        ret(m, array(&items))
    });
    im(pa, "copyWithZone:", |m| {
        let obj = m.x(0);
        let cls = objc::isa(obj);
        let options = objc::payload(obj, |a: &mut PointerArrayData| a.options);
        let items = pointer_items(obj);
        let copy = objc::create_instance(cls);
        pointer_array_configure(copy, options);
        for p in items {
            let slot = pointer_slot(copy, p);
            objc::payload(copy, |a: &mut PointerArrayData| a.items.push(slot));
        }
        ret(m, copy)
    });
    im(pa, "countByEnumeratingWithState:objects:count:", |m| {
        let (obj, state, buffer, capacity) = (m.x(0), m.x(2), m.x(3), m.x(4));
        let items = pointer_items(obj);
        // SAFETY: an NSFastEnumerationState and room for `capacity` objects.
        unsafe {
            let start = mem::read::<u64>(state) as usize;
            let n = items.len().saturating_sub(start).min(capacity as usize);
            for (i, &it) in items[start..start + n].iter().enumerate() {
                mem::write(buffer + 8 * i as u64, it);
            }
            mem::write(state, (start + n) as u64);
            mem::write(state + 8, buffer);
            mem::write(state + 16, state + 24);
            ret(m, n as u64)
        }
    });
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    pointer_array_setup(nsobject);
    let hash = define_class("NSHashTable", Some(nsobject), true);
    let map = define_class("NSMapTable", Some(nsobject), true);

    cm(hash, "weakObjectsHashTable", |m| {
        let cls = m.x(0);
        ret(m, objc::autorelease(make(cls, WEAK_MEMORY, 0)))
    });
    cm(hash, "hashTableWithWeakObjects", |m| {
        let cls = m.x(0);
        ret(m, objc::autorelease(make(cls, WEAK_MEMORY, 0)))
    });
    cm(hash, "hashTableWithOptions:", |m| {
        let (cls, o) = (m.x(0), m.x(2));
        ret(m, objc::autorelease(make(cls, o, 0)))
    });
    im(hash, "init", |m| {
        let obj = m.x(0);
        configure(obj, 0, 0);
        ret(m, obj)
    });
    im(hash, "initWithOptions:capacity:", |m| {
        let (obj, o) = (m.x(0), m.x(2));
        configure(obj, o, 0);
        ret(m, obj)
    });
    im(hash, "addObject:", hash_add);
    im(hash, "removeObject:", hash_remove);
    im(hash, "member:", hash_member);
    im(hash, "containsObject:", |m| {
        let (obj, x) = (m.x(0), m.x(2));
        let v = find(m, obj, x)?.is_some();
        ret_bool(m, v)
    });
    im(hash, "count", |m| {
        let obj = m.x(0);
        let n = live(m, obj)?.len();
        ret(m, n as u64)
    });
    im(hash, "allObjects", |m| {
        let obj = m.x(0);
        let k = keys(m, obj)?;
        ret(m, array(&k))
    });
    im(hash, "anyObject", |m| {
        let obj = m.x(0);
        let k = keys(m, obj)?;
        ret(m, k.first().copied().unwrap_or(0))
    });
    im(hash, "setRepresentation", |m| {
        let obj = m.x(0);
        let k = keys(m, obj)?;
        ret(m, super::set(&k))
    });
    im(hash, "objectEnumerator", |m| {
        let obj = m.x(0);
        let k = keys(m, obj)?;
        let e = enumerator_of(m, k)?;
        ret(m, e)
    });
    im(hash, "removeAllObjects", remove_all);
    im(
        hash,
        "countByEnumeratingWithState:objects:count:",
        fast_enumerate,
    );

    for (sel, ko, vo) in [
        ("strongToStrongObjectsMapTable", 0, 0),
        ("strongToWeakObjectsMapTable", 0, WEAK_MEMORY),
        ("weakToStrongObjectsMapTable", WEAK_MEMORY, 0),
        ("weakToWeakObjectsMapTable", WEAK_MEMORY, WEAK_MEMORY),
    ] {
        let f: cerise_abi::HostFn = match (ko, vo) {
            (0, 0) => |m| {
                let cls = m.x(0);
                ret(m, objc::autorelease(make(cls, 0, 0)))
            },
            (0, _) => |m| {
                let cls = m.x(0);
                ret(m, objc::autorelease(make(cls, 0, WEAK_MEMORY)))
            },
            (_, 0) => |m| {
                let cls = m.x(0);
                ret(m, objc::autorelease(make(cls, WEAK_MEMORY, 0)))
            },
            _ => |m| {
                let cls = m.x(0);
                ret(m, objc::autorelease(make(cls, WEAK_MEMORY, WEAK_MEMORY)))
            },
        };
        cm(map, sel, f);
    }
    cm(map, "mapTableWithKeyOptions:valueOptions:", |m| {
        let (cls, ko, vo) = (m.x(0), m.x(2), m.x(3));
        ret(m, objc::autorelease(make(cls, ko, vo)))
    });
    im(map, "init", |m| {
        let obj = m.x(0);
        configure(obj, 0, 0);
        ret(m, obj)
    });
    im(map, "initWithKeyOptions:valueOptions:capacity:", |m| {
        let (obj, ko, vo) = (m.x(0), m.x(2), m.x(3));
        configure(obj, ko, vo);
        ret(m, obj)
    });
    im(map, "objectForKey:", map_get);
    im(map, "setObject:forKey:", map_set);
    im(map, "removeObjectForKey:", map_remove);
    im(map, "removeAllObjects", remove_all);
    im(map, "count", |m| {
        let obj = m.x(0);
        let n = live(m, obj)?.len();
        ret(m, n as u64)
    });
    im(map, "keyEnumerator", |m| {
        let obj = m.x(0);
        let k = keys(m, obj)?;
        let e = enumerator_of(m, k)?;
        ret(m, e)
    });
    im(map, "objectEnumerator", |m| {
        let obj = m.x(0);
        let v: Vec<Id> = live(m, obj)?.into_iter().map(|(_, v)| v).collect();
        let e = enumerator_of(m, v)?;
        ret(m, e)
    });
    im(map, "dictionaryRepresentation", |m| {
        let obj = m.x(0);
        let pairs = live(m, obj)?;
        let d = super::collections::dictionary(m, &pairs)?;
        ret(m, d)
    });
    im(
        map,
        "countByEnumeratingWithState:objects:count:",
        fast_enumerate,
    );
}
