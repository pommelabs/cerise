//! NSPropertyListSerialization: property lists to and from XML and binary
//! data. Swift's PropertyListDecoder and PropertyListEncoder go through it.

use cerise_abi::{Machine, Result};
use plist::Value;

use super::archiver::{is_kind, plain};
use super::{collections, data as nsdata, ret, ret_bool};
use crate::mem;
use crate::objc::{self, Id};

/// `NSPropertyListFormat` values.
const OPENSTEP: u64 = 1;
const XML: u64 = 100;
const BINARY: u64 = 200;
/// `NSPropertyListReadCorruptError` and `NSPropertyListWriteInvalidError`.
const READ_CORRUPT: i64 = 3840;
const WRITE_INVALID: i64 = 3852;

/// The property-list value of `obj`, or None if something in it isn't a
/// property-list type (or a dictionary key isn't a string).
fn to_plist(m: &mut dyn Machine, obj: Id) -> Result<Option<Value>> {
    if obj == 0 {
        return Ok(None);
    }
    if let Some(v) = plain(m, obj)? {
        return Ok(Some(v));
    }
    if let Some(t) = super::date::time_of(obj) {
        let unix = t + 978_307_200.0;
        let when = if unix >= 0.0 {
            std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(unix)
        } else {
            std::time::UNIX_EPOCH - std::time::Duration::from_secs_f64(-unix)
        };
        return Ok(Some(Value::Date(when.into())));
    }
    if is_kind(m, obj, "NSDictionary")? {
        let mut d = plist::Dictionary::new();
        for (k, v) in collections::entries(obj) {
            let (Some(k), Some(v)) = (super::string_value(k), to_plist(m, v)?) else {
                return Ok(None);
            };
            d.insert(k, v);
        }
        return Ok(Some(Value::Dictionary(d)));
    }
    if is_kind(m, obj, "NSArray")? {
        let mut a = Vec::new();
        for i in collections::items(obj) {
            match to_plist(m, i)? {
                Some(v) => a.push(v),
                None => return Ok(None),
            }
        }
        return Ok(Some(Value::Array(a)));
    }
    Ok(None)
}

fn set_error(m: &mut dyn Machine, out: u64, code: i64, why: &str) -> Result<()> {
    if out != 0 {
        let e = super::error::error(m, "NSCocoaErrorDomain", code, Some(why))?;
        // SAFETY: an `NSError **`.
        unsafe { mem::write(out, e) };
    }
    Ok(())
}

/// `+propertyListWithData:options:format:error:`: XML or binary data to
/// Foundation objects, storing the format the data was in.
fn read(m: &mut dyn Machine) -> Result<()> {
    let (data, format, err) = (m.x(2), m.x(4), m.x(5));
    let bytes = nsdata::bytes(m, data)?;
    let kind = if bytes.starts_with(b"bplist") {
        BINARY
    } else {
        XML
    };
    match Value::from_reader(std::io::Cursor::new(bytes)) {
        Ok(v) => {
            if format != 0 {
                // SAFETY: an `NSPropertyListFormat *`.
                unsafe { mem::write(format, kind) };
            }
            let obj = super::url::from_plist(m, &v)?;
            ret(m, obj)
        }
        Err(e) => {
            let why =
                format!("The data couldn't be read because it isn't in the correct format: {e}");
            set_error(m, err, READ_CORRUPT, &why)?;
            ret(m, 0)
        }
    }
}

/// `+dataWithPropertyList:format:options:error:`.
fn write(m: &mut dyn Machine) -> Result<()> {
    let (obj, format, err) = (m.x(2), m.x(3), m.x(5));
    let Some(v) = to_plist(m, obj)? else {
        set_error(
            m,
            err,
            WRITE_INVALID,
            "The data couldn't be written because it isn't a property list.",
        )?;
        return ret(m, 0);
    };
    let mut out = Vec::new();
    let ok = match format {
        BINARY => plist::to_writer_binary(&mut out, &v).is_ok(),
        XML => plist::to_writer_xml(&mut out, &v).is_ok(),
        // OpenStep plists can be read on iOS but not written.
        _ => false,
    };
    if !ok {
        set_error(
            m,
            err,
            WRITE_INVALID,
            "The property list format isn't supported for writing.",
        )?;
        return ret(m, 0);
    }
    ret(m, nsdata::data(&out))
}

/// `+propertyList:isValidForFormat:`.
fn is_valid(m: &mut dyn Machine) -> Result<()> {
    let (obj, format) = (m.x(2), m.x(3));
    let valid = format != OPENSTEP && to_plist(m, obj)?.is_some();
    ret_bool(m, valid)
}

pub(super) fn setup(nsobject: objc::Class) {
    let cls = objc::define_class("NSPropertyListSerialization", Some(nsobject), true);
    objc::add_class_method(cls, "propertyListWithData:options:format:error:", read);
    objc::add_class_method(cls, "dataWithPropertyList:format:options:error:", write);
    objc::add_class_method(cls, "propertyList:isValidForFormat:", is_valid);
}
