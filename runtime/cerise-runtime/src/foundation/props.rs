//! Stored properties for framework classes whose state is plain values:
//! configuration objects, requests, descriptors and the like.
//!
//! A property registered here gets a getter (`name`) and a setter
//! (`setName:`). Their implementations are shared: the selector they are
//! called with names the property. Values live in a side table by object,
//! so any class (and an app's subclass of it) can use them; object values
//! are retained (or copied) and released when the object is deallocated.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use cerise_abi::{HostFn, Machine, Result};

use crate::objc::{self, Class, Id, Sel};

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// A retained object.
    Object,
    /// An object copied on set.
    Copy,
    /// An integer, pointer or BOOL, in `x0`.
    Scalar,
    /// A double (`CGFloat`, `NSTimeInterval`), in `d0`.
    Double,
    /// A `float`, in `s0`, stored as a double.
    Float,
}

/// The `float` in the low half of a floating-point register.
pub fn float_bits(reg: f64) -> f64 {
    f32::from_bits(reg.to_bits() as u32) as f64
}

/// A register value holding `v` as a `float`.
pub fn as_float_reg(v: f64) -> f64 {
    f64::from_bits((v as f32).to_bits() as u64)
}

#[derive(Default)]
struct Table {
    values: HashMap<Id, HashMap<Sel, u64>>,
    /// Undeclared properties stored with [`set_object`], which own their
    /// values.
    owned: HashMap<Id, HashSet<Sel>>,
    /// Each property's kind and default, by class and getter.
    declared: HashMap<(Class, Sel), (Kind, u64)>,
    /// The getter a setter stores into.
    setters: HashMap<Sel, Sel>,
}

crate::process_local! {
    static TABLE: Mutex<Table> = Mutex::new(Table::default());
}

fn with<R>(f: impl FnOnce(&mut Table) -> R) -> R {
    TABLE.with(|t| f(&mut t.lock().unwrap()))
}

/// The kind and default of `getter` for `obj`'s class or a superclass.
fn declared(obj: Id, getter: Sel) -> Option<(Kind, u64)> {
    let mut cls = objc::isa(obj);
    while cls != 0 {
        if let Some(d) = with(|t| t.declared.get(&(cls, getter)).copied()) {
            return Some(d);
        }
        cls = objc::superclass(cls);
    }
    None
}

/// The stored value of a property (or its default).
pub fn get(obj: Id, name: &str) -> u64 {
    let getter = objc::sel(name);
    let stored = with(|t| t.values.get(&obj).and_then(|v| v.get(&getter)).copied());
    stored.unwrap_or_else(|| declared(obj, getter).map_or(0, |(_, d)| d))
}

/// A stored double property.
pub fn get_f64(obj: Id, name: &str) -> f64 {
    f64::from_bits(get(obj, name))
}

/// Stores `value` without retaining it or releasing the old one: for
/// scalar properties set by the runtime itself.
pub fn set_raw(obj: Id, name: &str, value: u64) {
    let getter = objc::sel(name);
    with(|t| {
        t.values.entry(obj).or_default().insert(getter, value);
        if let Some(owned) = t.owned.get_mut(&obj) {
            owned.remove(&getter);
        }
    });
}

/// Stores an object property, retaining it and releasing the old value.
pub fn set_object(m: &mut dyn Machine, obj: Id, name: &str, value: Id) -> Result<()> {
    objc::retain(value);
    let getter = objc::sel(name);
    let old = with(|t| {
        t.owned.entry(obj).or_default().insert(getter);
        t.values.entry(obj).or_default().insert(getter, value)
    });
    objc::release(m, old.unwrap_or(0))
}

fn getter_fn(m: &mut dyn Machine) -> Result<()> {
    let (obj, sel) = (m.x(0), m.x(1));
    let (kind, default) = declared(obj, sel).unwrap_or((Kind::Scalar, 0));
    let v = with(|t| t.values.get(&obj).and_then(|v| v.get(&sel)).copied()).unwrap_or(default);
    if kind == Kind::Double {
        m.set_d(0, f64::from_bits(v));
    } else if kind == Kind::Float {
        m.set_d(0, as_float_reg(f64::from_bits(v)));
    } else {
        m.set_x(0, v);
    }
    Ok(())
}

fn setter_fn(m: &mut dyn Machine) -> Result<()> {
    let (obj, sel) = (m.x(0), m.x(1));
    let Some(getter) = with(|t| t.setters.get(&sel).copied()) else {
        return Ok(());
    };
    let (kind, _) = declared(obj, getter).unwrap_or((Kind::Scalar, 0));
    let key = key_of(&objc::sel_name(getter));
    let notify = super::kvo::observed(obj, &key);
    if notify {
        super::kvo::will_change(m, obj, &key)?;
    }
    let value = match kind {
        Kind::Double => m.d(0).to_bits(),
        Kind::Float => float_bits(m.d(0)).to_bits(),
        Kind::Copy => {
            let v = m.x(2);
            if v == 0 {
                0
            } else {
                objc::send(m, v, "copy", &[])?
            }
        }
        Kind::Object => objc::retain(m.x(2)),
        Kind::Scalar => m.x(2),
    };
    let old = with(|t| t.values.entry(obj).or_default().insert(getter, value));
    if matches!(kind, Kind::Object | Kind::Copy) {
        objc::release(m, old.unwrap_or(0))?;
    }
    if notify {
        super::kvo::did_change(m, obj, &key)?;
    }
    Ok(())
}

/// The key a property is observed by: `isHidden` is the getter of `hidden`.
fn key_of(getter: &str) -> String {
    match getter.strip_prefix("is") {
        Some(rest) if rest.starts_with(|c: char| c.is_ascii_uppercase()) => {
            let mut c = rest.chars();
            let first = c.next().map(|f| f.to_ascii_lowercase()).unwrap_or_default();
            format!("{first}{}", c.as_str())
        }
        _ => getter.to_owned(),
    }
}

fn setter_name(name: &str) -> String {
    let mut c = name.chars();
    let first = c.next().map(|f| f.to_ascii_uppercase()).unwrap_or_default();
    format!("set{first}{}:", c.as_str())
}

fn declare(cls: Class, name: &str, kind: Kind, default: u64) {
    let getter = objc::sel(name);
    let setter = objc::sel(&setter_name(name));
    with(|t| {
        t.declared.insert((cls, getter), (kind, default));
        t.setters.insert(setter, getter);
    });
    objc::add_method(cls, name, getter_fn as HostFn);
    objc::add_method(cls, &setter_name(name), setter_fn as HostFn);
    // The getter's type, for key-value coding to box its value. A scalar
    // may be an integer, a BOOL or a pointer, so it is left untyped.
    let types = match kind {
        Kind::Object | Kind::Copy => "@16@0:8",
        Kind::Double => "d16@0:8",
        Kind::Float => "f16@0:8",
        Kind::Scalar => return,
    };
    objc::set_types(cls, name, types);
}

/// Declares retained object properties.
pub fn objects(cls: Class, names: &[&str]) {
    for n in names {
        declare(cls, n, Kind::Object, 0);
    }
}

/// Declares `copy` object properties (strings, blocks, collections).
pub fn copies(cls: Class, names: &[&str]) {
    for n in names {
        declare(cls, n, Kind::Copy, 0);
    }
}

/// Declares integer, BOOL or pointer properties with their defaults.
pub fn scalars(cls: Class, props: &[(&str, u64)]) {
    for &(n, d) in props {
        declare(cls, n, Kind::Scalar, d);
    }
}

/// Declares double properties with their defaults.
pub fn doubles(cls: Class, props: &[(&str, f64)]) {
    for &(n, d) in props {
        declare(cls, n, Kind::Double, d.to_bits());
    }
}

/// Declares `float` properties with their defaults.
pub fn floats(cls: Class, props: &[(&str, f64)]) {
    for &(n, d) in props {
        declare(cls, n, Kind::Float, d.to_bits());
    }
}

/// Copies every stored property of `from` to `to` (for `copyWithZone:`),
/// retaining object values.
pub fn copy_all(from: Id, to: Id) {
    let (values, owned) = with(|t| (t.values.get(&from).cloned(), t.owned.get(&from).cloned()));
    let (values, owned) = (values.unwrap_or_default(), owned.unwrap_or_default());
    for (&getter, &v) in &values {
        if owned.contains(&getter)
            || matches!(declared(from, getter), Some((Kind::Object | Kind::Copy, _)))
        {
            objc::retain(v);
        }
    }
    with(|t| {
        t.values.insert(to, values);
        t.owned.insert(to, owned);
    });
}

/// Forgets `obj`'s properties as it is deallocated; returns the objects
/// to release.
pub(crate) fn take(obj: Id) -> Vec<Id> {
    let (values, owned) = with(|t| (t.values.remove(&obj), t.owned.remove(&obj)));
    let Some(values) = values else {
        return Vec::new();
    };
    let owned = owned.unwrap_or_default();
    values
        .into_iter()
        .filter(|&(getter, v)| {
            v != 0
                && (owned.contains(&getter)
                    || matches!(declared(obj, getter), Some((Kind::Object | Kind::Copy, _))))
        })
        .map(|(_, v)| v)
        .collect()
}
