//! Key-value observing.
//!
//! Observers register per object and key path. Changes reach them through
//! `willChangeValueForKey:` / `didChangeValueForKey:`, which the app calls
//! for manual notification and the runtime calls for the properties it
//! implements itself. Setters compiled into the app don't notify yet: iOS
//! does that by swapping the observed object's class for a subclass whose
//! setters wrap the originals.

use std::collections::HashMap;

use cerise_abi::{HostFn, Machine, Result};

use super::kvc::value_for_key;
use super::value::{null, number, Number};
use super::{collections, exception, string, string_value};
use crate::objc::{self, Class, Id};

const NEW: u64 = 1;
const OLD: u64 = 2;
const INITIAL: u64 = 4;
const PRIOR: u64 = 8;
/// `NSKeyValueChangeSetting`.
const SETTING: i64 = 1;

#[derive(Clone)]
struct Observation {
    observer: Id,
    path: String,
    options: u64,
    context: u64,
}

#[derive(Default)]
struct Table {
    /// Observations by observed object.
    by_object: HashMap<Id, Vec<Observation>>,
    /// Old values captured by `willChange`, by object and key, until the
    /// matching `didChange`. Retained.
    pending: HashMap<(Id, String), Vec<Id>>,
}

crate::process_local! {
    static TABLE: std::sync::Mutex<Table> = std::sync::Mutex::new(Table::default());
}

fn with<R>(f: impl FnOnce(&mut Table) -> R) -> R {
    TABLE.with(|t| f(&mut t.lock().unwrap()))
}

/// Whether anything observes `key` of `obj`: lets setters skip the work.
pub(crate) fn observed(obj: Id, key: &str) -> bool {
    with(|t| {
        t.by_object
            .get(&obj)
            .is_some_and(|l| l.iter().any(|o| o.path == key))
    })
}

fn observations(obj: Id, key: &str) -> Vec<Observation> {
    with(|t| {
        t.by_object
            .get(&obj)
            .map(|l| l.iter().filter(|o| o.path == key).cloned().collect())
            .unwrap_or_default()
    })
}

fn or_null(v: Id) -> Id {
    if v == 0 {
        null()
    } else {
        v
    }
}

fn send_change(
    m: &mut dyn Machine,
    obj: Id,
    o: &Observation,
    entries: &[(&str, Id)],
) -> Result<()> {
    let token = objc::pool_push();
    let mut pairs = vec![(string("kind"), number(Number::int(SETTING)))];
    pairs.extend(entries.iter().map(|&(k, v)| (string(k), v)));
    let change = collections::dictionary(m, &pairs)?;
    let path = string(&o.path);
    objc::send(
        m,
        o.observer,
        "observeValueForKeyPath:ofObject:change:context:",
        &[path, obj, change, o.context],
    )?;
    objc::pool_pop(m, token)
}

/// Before `key` of `obj` changes: keeps the old value for observers that
/// asked for it and sends prior notifications.
pub(crate) fn will_change(m: &mut dyn Machine, obj: Id, key: &str) -> Result<()> {
    let list = observations(obj, key);
    if list.is_empty() {
        return Ok(());
    }
    let wants_old = list.iter().any(|o| o.options & OLD != 0);
    let old = if wants_old {
        objc::retain(value_for_key(m, obj, key)?)
    } else {
        0
    };
    with(|t| {
        t.pending
            .entry((obj, key.to_owned()))
            .or_default()
            .push(old)
    });
    for o in list.iter().filter(|o| o.options & PRIOR != 0) {
        let mut entries = vec![("notificationIsPrior", number(Number::int(1)))];
        if o.options & OLD != 0 {
            entries.push(("old", or_null(old)));
        }
        send_change(m, obj, o, &entries)?;
    }
    Ok(())
}

/// After `key` of `obj` changed: tells its observers.
pub(crate) fn did_change(m: &mut dyn Machine, obj: Id, key: &str) -> Result<()> {
    let old = with(|t| {
        let k = (obj, key.to_owned());
        let v = t.pending.get_mut(&k).and_then(|s| s.pop());
        if t.pending.get(&k).is_some_and(|s| s.is_empty()) {
            t.pending.remove(&k);
        }
        v
    });
    let list = observations(obj, key);
    if !list.is_empty() {
        let new = if list.iter().any(|o| o.options & NEW != 0) {
            value_for_key(m, obj, key)?
        } else {
            0
        };
        for o in &list {
            let mut entries = Vec::new();
            if o.options & NEW != 0 {
                entries.push(("new", or_null(new)));
            }
            if o.options & OLD != 0 {
                entries.push(("old", or_null(old.unwrap_or(0))));
            }
            send_change(m, obj, o, &entries)?;
        }
    }
    objc::release(m, old.unwrap_or(0))
}

fn key_arg(m: &dyn Machine, i: usize) -> String {
    string_value(m.x(i)).unwrap_or_default()
}

fn add_observer(m: &mut dyn Machine) -> Result<()> {
    let (obj, observer, path, options, context) = (m.x(0), m.x(2), key_arg(m, 3), m.x(4), m.x(5));
    let o = Observation {
        observer,
        path,
        options,
        context,
    };
    with(|t| t.by_object.entry(obj).or_default().push(o.clone()));
    if options & INITIAL != 0 {
        let entries = if options & NEW != 0 {
            let v = value_for_key(m, obj, &o.path)?;
            vec![("new", or_null(v))]
        } else {
            Vec::new()
        };
        send_change(m, obj, &o, &entries)?;
    }
    Ok(())
}

fn remove_observer(m: &mut dyn Machine, context: Option<u64>) -> Result<()> {
    let (obj, observer, path) = (m.x(0), m.x(2), key_arg(m, 3));
    let removed = with(|t| {
        let Some(list) = t.by_object.get_mut(&obj) else {
            return false;
        };
        // The most recent matching registration goes first, as on iOS.
        let i = list.iter().rposition(|o| {
            o.observer == observer && o.path == path && context.is_none_or(|c| c == o.context)
        });
        if let Some(i) = i {
            list.remove(i);
            if list.is_empty() {
                t.by_object.remove(&obj);
            }
        }
        i.is_some()
    });
    if removed {
        return Ok(());
    }
    let reason = format!(
        "Cannot remove an observer <{} {:#x}> for the key path \"{path}\" from <{} {:#x}> because it is not registered as an observer.",
        objc::class_name(objc::isa(observer)),
        observer,
        objc::class_name(objc::isa(obj)),
        obj
    );
    exception::raise(m, "NSRangeException", &reason)
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im};
    for (sel, f) in [
        (
            "addObserver:forKeyPath:options:context:",
            add_observer as HostFn,
        ),
        ("removeObserver:forKeyPath:", |m| remove_observer(m, None)),
        ("removeObserver:forKeyPath:context:", |m| {
            let c = m.x(4);
            remove_observer(m, Some(c))
        }),
        ("willChangeValueForKey:", |m| {
            let (obj, key) = (m.x(0), key_arg(m, 2));
            will_change(m, obj, &key)
        }),
        ("didChangeValueForKey:", |m| {
            let (obj, key) = (m.x(0), key_arg(m, 2));
            did_change(m, obj, &key)
        }),
        // Changes to a to-many property (indexes of an ordered one, objects
        // of a set) notify as changes to the property, without the kind
        // and indexes in the change dictionary.
        ("willChange:valuesAtIndexes:forKey:", |m| {
            let (obj, key) = (m.x(0), key_arg(m, 4));
            will_change(m, obj, &key)
        }),
        ("didChange:valuesAtIndexes:forKey:", |m| {
            let (obj, key) = (m.x(0), key_arg(m, 4));
            did_change(m, obj, &key)
        }),
        ("willChangeValueForKey:withSetMutation:usingObjects:", |m| {
            let (obj, key) = (m.x(0), key_arg(m, 2));
            will_change(m, obj, &key)
        }),
        ("didChangeValueForKey:withSetMutation:usingObjects:", |m| {
            let (obj, key) = (m.x(0), key_arg(m, 2));
            did_change(m, obj, &key)
        }),
        ("observeValueForKeyPath:ofObject:change:context:", |m| {
            let reason = format!(
                "{}: An -observeValueForKeyPath:ofObject:change:context: message was received but not handled.",
                objc::class_name(objc::isa(m.x(0)))
            );
            exception::raise(m, "NSInternalInconsistencyException", &reason)
        }),
        ("observationInfo", |m| {
            m.set_x(0, 0);
            Ok(())
        }),
        ("setObservationInfo:", |_| Ok(())),
    ] {
        im(nsobject, sel, f);
    }
    cm(nsobject, "automaticallyNotifiesObserversForKey:", |m| {
        m.set_x(0, 1);
        Ok(())
    });
    cm(nsobject, "keyPathsForValuesAffectingValueForKey:", |m| {
        let s = collections::set(&[]);
        m.set_x(0, s);
        Ok(())
    });
}
