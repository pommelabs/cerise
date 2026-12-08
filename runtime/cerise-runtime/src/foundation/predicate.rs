//! NSPredicate made from a block or a constant value, and filtering arrays
//! and sets with one. Format-string predicates aren't parsed yet.
//! (TDesign Flutter's example app filters with `predicateWithBlock:`.)

use cerise_abi::{Machine, Result};

use super::collections::{array, items, set};
use super::{exception, ret, ret_bool};
use crate::objc::{self, Class, Id, Payload};

#[derive(Default)]
enum Test {
    /// `predicateWithValue:`.
    #[default]
    Always,
    Never,
    /// A copied `BOOL (^)(id, NSDictionary *)` block.
    Block(u64),
}

#[derive(Default)]
struct PredicateData {
    test: Test,
}

impl Payload for PredicateData {
    fn references(&self) -> Vec<Id> {
        match self.test {
            Test::Block(b) => vec![b],
            _ => Vec::new(),
        }
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// Whether `predicate` holds for `obj`, with `bindings` (or nil).
fn evaluate(m: &mut dyn Machine, predicate: Id, obj: Id, bindings: Id) -> Result<Option<bool>> {
    let test = objc::try_payload(predicate, |p: &mut PredicateData| match p.test {
        Test::Always => (Some(true), 0),
        Test::Never => (Some(false), 0),
        Test::Block(b) => (None, b),
    });
    match test {
        Some((_, block)) if block != 0 => {
            crate::blocks::invoke(m, block, &[obj, bindings])?;
            Ok(Some(m.x(0) & 0xff != 0))
        }
        Some((v, _)) => Ok(v),
        // No payload: a format-string predicate, which isn't parsed yet.
        None => Ok(None),
    }
}

/// Raises for predicates this runtime can't evaluate (from a format string).
fn unsupported(m: &mut dyn Machine) -> Result<()> {
    exception::raise(
        m,
        exception::INVALID_ARGUMENT,
        "cerise evaluates only block and value predicates",
    )
}

fn filter(m: &mut dyn Machine, predicate: Id, list: Vec<Id>) -> Result<Option<Vec<Id>>> {
    let mut out = Vec::new();
    for it in list {
        match evaluate(m, predicate, it, 0)? {
            Some(true) => out.push(it),
            Some(false) => {}
            None => return Ok(None),
        }
    }
    Ok(Some(out))
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSPredicate", Some(nsobject), true);
    cm(cls, "predicateWithBlock:", |m| {
        let (cls, block) = (m.x(0), m.x(2));
        let copy = crate::blocks::copy(m, block)?;
        let obj = objc::create_instance(cls);
        objc::payload(obj, |p: &mut PredicateData| p.test = Test::Block(copy));
        ret(m, objc::autorelease(obj))
    });
    cm(cls, "predicateWithValue:", |m| {
        let (cls, v) = (m.x(0), m.x(2) & 0xff != 0);
        let obj = objc::create_instance(cls);
        objc::payload(obj, |p: &mut PredicateData| {
            p.test = if v { Test::Always } else { Test::Never }
        });
        ret(m, objc::autorelease(obj))
    });
    im(cls, "evaluateWithObject:", |m| {
        let (p, obj) = (m.x(0), m.x(2));
        match evaluate(m, p, obj, 0)? {
            Some(v) => ret_bool(m, v),
            None => unsupported(m),
        }
    });
    im(cls, "evaluateWithObject:substitutionVariables:", |m| {
        let (p, obj, bindings) = (m.x(0), m.x(2), m.x(3));
        match evaluate(m, p, obj, bindings)? {
            Some(v) => ret_bool(m, v),
            None => unsupported(m),
        }
    });
    im(cls, "copyWithZone:", |m| {
        let p = m.x(0);
        ret(m, objc::retain(p))
    });

    if let Some(arr) = objc::class_named("NSArray") {
        im(arr, "filteredArrayUsingPredicate:", |m| {
            let (obj, p) = (m.x(0), m.x(2));
            match filter(m, p, items(obj))? {
                Some(v) => ret(m, array(&v)),
                None => unsupported(m),
            }
        });
    }
    if let Some(s) = objc::class_named("NSSet") {
        im(s, "filteredSetUsingPredicate:", |m| {
            let (obj, p) = (m.x(0), m.x(2));
            match filter(m, p, items(obj))? {
                Some(v) => ret(m, set(&v)),
                None => unsupported(m),
            }
        });
    }
}
