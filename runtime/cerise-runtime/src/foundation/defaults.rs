//! NSUserDefaults: the app's own values over registered defaults.
//!
//! Values are kept for the run; there is no app container on disk yet to
//! persist them in.

use cerise_abi::{HostFn, Machine, Result};

use super::value::{self, Number};
use super::{props, ret, ret_bool, string, string_value};
use crate::objc::{self, Class, Id};

crate::process_local! {
    static STANDARD: std::sync::Mutex<Id> = std::sync::Mutex::new(0);
}

fn mutable_dictionary(m: &mut dyn Machine) -> Result<Id> {
    let cls = objc::class_named("NSMutableDictionary").unwrap_or(0);
    let d = objc::send(m, cls, "alloc", &[])?;
    objc::send(m, d, "init", &[])
}

fn init(m: &mut dyn Machine, obj: Id) -> Result<()> {
    for name in ["values", "registered"] {
        let d = mutable_dictionary(m)?;
        props::set_object(m, obj, name, d)?;
        objc::release(m, d)?;
    }
    Ok(())
}

/// The value for `key`: the app's own, else the registered default.
fn lookup(m: &mut dyn Machine, obj: Id, key: Id) -> Result<Id> {
    for name in ["values", "registered"] {
        let d = props::get(obj, name);
        let v = objc::send(m, d, "objectForKey:", &[key])?;
        if v != 0 {
            return Ok(v);
        }
    }
    Ok(0)
}

fn set(m: &mut dyn Machine, obj: Id, value: Id, key: Id) -> Result<()> {
    let d = props::get(obj, "values");
    if value == 0 {
        objc::send(m, d, "removeObjectForKey:", &[key])?;
    } else {
        let copy = objc::send(m, value, "copy", &[])?;
        objc::send(m, d, "setObject:forKey:", &[copy, key])?;
        objc::release(m, copy)?;
    }
    let center = objc::class_named("NSNotificationCenter").unwrap_or(0);
    let center = objc::send(m, center, "defaultCenter", &[])?;
    let name = string("NSUserDefaultsDidChangeNotification");
    objc::send(m, center, "postNotificationName:object:", &[name, obj])?;
    Ok(())
}

fn is_kind(obj: Id, name: &str) -> bool {
    obj != 0 && objc::is_kind_of(obj, name)
}

/// `-integerForKey:` and friends: numbers as they are, strings parsed.
fn number_of(v: Id) -> Option<Number> {
    if let Some(n) = value::number_value(v) {
        return Some(n);
    }
    string_value(v).map(|s| Number::double(super::nsstring::double_value(&s)))
}

fn typed(m: &mut dyn Machine, kind: &str) -> Result<()> {
    let (obj, key) = (m.x(0), m.x(2));
    let v = lookup(m, obj, key)?;
    ret(m, if is_kind(v, kind) { v } else { 0 })
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSUserDefaults", Some(nsobject), false);
    props::objects(cls, &["values", "registered"]);
    for (sel, f) in [
        (
            "standardUserDefaults",
            (|m: &mut dyn Machine| {
                let cls = m.x(0);
                let existing = STANDARD.with(|s| *s.lock().unwrap());
                if existing != 0 {
                    return ret(m, existing);
                }
                let obj = objc::make_immortal(objc::create_instance(cls));
                init(m, obj)?;
                STANDARD.with(|s| *s.lock().unwrap() = obj);
                ret(m, obj)
            }) as HostFn,
        ),
        ("resetStandardUserDefaults", |_| Ok(())),
    ] {
        cm(cls, sel, f);
    }
    for (sel, f) in [
        (
            "init",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                init(m, obj)?;
                ret(m, obj)
            }) as HostFn,
        ),
        // KVC on defaults reads and writes the defaults themselves.
        ("valueForKey:", |m| {
            let (obj, key) = (m.x(0), m.x(2));
            let v = objc::send(m, obj, "objectForKey:", &[key])?;
            ret(m, v)
        }),
        ("setValue:forKey:", |m| {
            let (obj, v, key) = (m.x(0), m.x(2), m.x(3));
            objc::send(m, obj, "setObject:forKey:", &[v, key])?;
            Ok(())
        }),
        ("initWithSuiteName:", |m| {
            let obj = m.x(0);
            init(m, obj)?;
            ret(m, obj)
        }),
        ("objectForKey:", |m| {
            let (obj, key) = (m.x(0), m.x(2));
            let v = lookup(m, obj, key)?;
            ret(m, v)
        }),
        ("setObject:forKey:", |m| {
            let (obj, v, key) = (m.x(0), m.x(2), m.x(3));
            set(m, obj, v, key)
        }),
        ("removeObjectForKey:", |m| {
            let (obj, key) = (m.x(0), m.x(2));
            set(m, obj, 0, key)
        }),
        ("stringForKey:", |m| {
            let (obj, key) = (m.x(0), m.x(2));
            let v = lookup(m, obj, key)?;
            if is_kind(v, "NSString") {
                return ret(m, v);
            }
            // Numbers read as their description.
            if value::number_value(v).is_some() {
                let d = objc::send(m, v, "description", &[])?;
                return ret(m, d);
            }
            ret(m, 0)
        }),
        ("arrayForKey:", |m| typed(m, "NSArray")),
        ("dictionaryForKey:", |m| typed(m, "NSDictionary")),
        ("dataForKey:", |m| typed(m, "NSData")),
        ("stringArrayForKey:", |m| typed(m, "NSArray")),
        ("URLForKey:", |m| {
            let (obj, key) = (m.x(0), m.x(2));
            let v = lookup(m, obj, key)?;
            if is_kind(v, "NSURL") {
                return ret(m, v);
            }
            match string_value(v) {
                Some(s) => ret(m, super::url::url(&s)),
                None => ret(m, 0),
            }
        }),
        ("boolForKey:", |m| {
            let (obj, key) = (m.x(0), m.x(2));
            let v = lookup(m, obj, key)?;
            let b = match string_value(v) {
                Some(s) => matches!(s.to_ascii_lowercase().as_str(), "yes" | "true" | "1"),
                None => number_of(v).is_some_and(Number::as_bool),
            };
            ret_bool(m, b)
        }),
        ("integerForKey:", |m| {
            let (obj, key) = (m.x(0), m.x(2));
            let v = lookup(m, obj, key)?;
            ret(m, number_of(v).map_or(0, |n| n.as_f64() as i64) as u64)
        }),
        ("doubleForKey:", |m| {
            let (obj, key) = (m.x(0), m.x(2));
            let v = lookup(m, obj, key)?;
            m.set_d(0, number_of(v).map_or(0.0, Number::as_f64));
            Ok(())
        }),
        ("floatForKey:", |m| {
            let (obj, key) = (m.x(0), m.x(2));
            let v = lookup(m, obj, key)?;
            let f = number_of(v).map_or(0.0, Number::as_f64) as f32;
            m.set_d(0, f64::from_bits(f.to_bits() as u64));
            Ok(())
        }),
        ("setBool:forKey:", |m| {
            let (obj, b, key) = (m.x(0), m.x(2) & 0xff != 0, m.x(3));
            set(m, obj, value::boolean(b), key)
        }),
        ("setInteger:forKey:", |m| {
            let (obj, i, key) = (m.x(0), m.x(2) as i64, m.x(3));
            set(m, obj, value::number(Number::int(i)), key)
        }),
        ("setDouble:forKey:", |m| {
            let (obj, d, key) = (m.x(0), m.d(0), m.x(2));
            set(m, obj, value::number(Number::double(d)), key)
        }),
        ("setFloat:forKey:", |m| {
            let (obj, f, key) = (m.x(0), f32::from_bits(m.d(0).to_bits() as u32), m.x(2));
            set(m, obj, value::number(Number::double(f as f64)), key)
        }),
        ("setURL:forKey:", |m| {
            let (obj, url, key) = (m.x(0), m.x(2), m.x(3));
            let s = objc::send(m, url, "absoluteString", &[])?;
            set(m, obj, s, key)
        }),
        ("registerDefaults:", |m| {
            let (obj, dict) = (m.x(0), m.x(2));
            let d = props::get(obj, "registered");
            objc::send(m, d, "addEntriesFromDictionary:", &[dict])?;
            Ok(())
        }),
        ("dictionaryRepresentation", |m| {
            let obj = m.x(0);
            let d = mutable_dictionary(m)?;
            let reg = props::get(obj, "registered");
            let vals = props::get(obj, "values");
            objc::send(m, d, "addEntriesFromDictionary:", &[reg])?;
            objc::send(m, d, "addEntriesFromDictionary:", &[vals])?;
            ret(m, objc::autorelease(d))
        }),
        ("persistentDomainForName:", |m| {
            let obj = m.x(0);
            let vals = props::get(obj, "values");
            let c = objc::send(m, vals, "copy", &[])?;
            ret(m, objc::autorelease(c))
        }),
        ("removePersistentDomainForName:", |m| {
            let obj = m.x(0);
            let vals = props::get(obj, "values");
            objc::send(m, vals, "removeAllObjects", &[])?;
            Ok(())
        }),
        ("synchronize", |m| ret_bool(m, true)),
        ("addSuiteNamed:", |_| Ok(())),
        ("removeSuiteNamed:", |_| Ok(())),
    ] {
        im(cls, sel, f);
    }
    setup_ubiquitous(cls);
}

crate::process_local! {
    static UBIQUITOUS: std::sync::Mutex<Id> = std::sync::Mutex::new(0);
}

/// `NSUbiquitousKeyValueStore`: iCloud's key-value store. There is no
/// iCloud here, so the default store keeps its values for the run, like
/// a set of defaults of its own, and never changes from elsewhere.
fn setup_ubiquitous(defaults: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSUbiquitousKeyValueStore", Some(defaults), false);
    cm(cls, "defaultStore", |m| {
        let cls = m.x(0);
        let existing = UBIQUITOUS.with(|s| *s.lock().unwrap());
        if existing != 0 {
            return ret(m, existing);
        }
        let obj = objc::make_immortal(objc::create_instance(cls));
        init(m, obj)?;
        UBIQUITOUS.with(|s| *s.lock().unwrap() = obj);
        ret(m, obj)
    });
    // Its typed setters store objects as setObject:forKey: does.
    for sel in [
        "setString:forKey:",
        "setArray:forKey:",
        "setDictionary:forKey:",
        "setData:forKey:",
    ] {
        im(cls, sel, |m| {
            let (obj, v, key) = (m.x(0), m.x(2), m.x(3));
            objc::send(m, obj, "setObject:forKey:", &[v, key])?;
            Ok(())
        });
    }
    im(cls, "longLongForKey:", |m| {
        let (obj, key) = (m.x(0), m.x(2));
        let v = objc::send(m, obj, "integerForKey:", &[key])?;
        ret(m, v)
    });
    im(cls, "setLongLong:forKey:", |m| {
        let (obj, v, key) = (m.x(0), m.x(2), m.x(3));
        objc::send(m, obj, "setInteger:forKey:", &[v, key])?;
        Ok(())
    });
}
