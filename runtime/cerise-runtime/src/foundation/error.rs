//! NSError and the standard error domains and user-info keys.

use cerise_abi::{HostFn, Machine, Result};

use super::{collections, props, ret, string, string_value};
use crate::objc::{self, Class, Id};

pub const URL_DOMAIN: &str = "NSURLErrorDomain";
pub const COCOA_DOMAIN: &str = "NSCocoaErrorDomain";
pub const POSIX_DOMAIN: &str = "NSPOSIXErrorDomain";
pub const LOCALIZED_DESCRIPTION_KEY: &str = "NSLocalizedDescription";

crate::process_local! {
    static CLASS: crate::process::Cell<Class> = const { crate::process::Cell::new(0) };
}

/// A new autoreleased NSError.
pub fn error(
    m: &mut dyn Machine,
    domain: &str,
    code: i64,
    description: Option<&str>,
) -> Result<Id> {
    let obj = objc::create_instance(CLASS.with(|c| c.get()));
    props::set_object(m, obj, "domain", string(domain))?;
    props::set_raw(obj, "code", code as u64);
    if let Some(d) = description {
        let info = collections::dictionary(m, &[(string(LOCALIZED_DESCRIPTION_KEY), string(d))])?;
        props::set_object(m, obj, "userInfo", info)?;
    }
    Ok(objc::autorelease(obj))
}

fn init(m: &mut dyn Machine) -> Result<()> {
    let (obj, domain, code, info) = (m.x(0), m.x(2), m.x(3), m.x(4));
    let domain = objc::send(m, domain, "copy", &[])?;
    props::set_object(m, obj, "domain", domain)?;
    objc::release(m, domain)?;
    props::set_raw(obj, "code", code);
    let info = if info == 0 {
        0
    } else {
        objc::send(m, info, "copy", &[])?
    };
    props::set_object(m, obj, "userInfo", info)?;
    objc::release(m, info)?;
    ret(m, obj)
}

crate::process_local! {
    /// The value providers set with `+setUserInfoValueProviderForDomain:provider:`
    /// (copied blocks), by domain.
    static PROVIDERS: std::sync::Mutex<std::collections::HashMap<String, u64>> =
        std::sync::Mutex::new(std::collections::HashMap::new());
}

/// A user info value: from the dictionary, or else from the domain's value
/// provider (as Swift errors give their descriptions).
fn user_info_string(m: &mut dyn Machine, obj: Id, key: &str) -> Result<Option<Id>> {
    let info = props::get(obj, "userInfo");
    if info != 0 {
        if let Some(v) = collections::lookup(m, info, string(key))? {
            return Ok(Some(v));
        }
    }
    let domain = string_value(props::get(obj, "domain")).unwrap_or_default();
    let provider = PROVIDERS.with(|p| p.lock().unwrap().get(&domain).copied());
    let Some(provider) = provider else {
        return Ok(None);
    };
    crate::blocks::invoke(m, provider, &[obj, string(key)])?;
    let v = m.x(0);
    Ok((v != 0).then_some(v))
}

fn localized_description(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if let Some(d) = user_info_string(m, obj, LOCALIZED_DESCRIPTION_KEY)? {
        return ret(m, d);
    }
    let domain = string_value(props::get(obj, "domain")).unwrap_or_default();
    let code = props::get(obj, "code") as i64;
    ret(
        m,
        string(&format!(
            "The operation couldn\u{2019}t be completed. ({domain} error {code}.)"
        )),
    )
}

fn description(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let domain = string_value(props::get(obj, "domain")).unwrap_or_default();
    let code = props::get(obj, "code") as i64;
    let d = objc::send(m, obj, "localizedDescription", &[])?;
    let d = string_value(d).unwrap_or_default();
    ret(
        m,
        string(&format!("Error Domain={domain} Code={code} \"{d}\"")),
    )
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSError", Some(nsobject), false);
    CLASS.with(|c| c.set(cls));
    props::objects(cls, &["domain", "userInfo"]);
    props::scalars(cls, &[("code", 0)]);
    cm(cls, "errorWithDomain:code:userInfo:", |m| {
        let cls = m.x(0);
        let obj = objc::create_instance(cls);
        m.set_x(0, obj);
        init(m)?;
        ret(m, objc::autorelease(obj))
    });
    cm(cls, "setUserInfoValueProviderForDomain:provider:", |m| {
        let (domain, block) = (string_value(m.x(2)).unwrap_or_default(), m.x(3));
        let block = crate::blocks::copy(m, block)?;
        let old = PROVIDERS.with(|p| {
            let mut p = p.lock().unwrap();
            if block == 0 {
                p.remove(&domain)
            } else {
                p.insert(domain, block)
            }
        });
        if let Some(old) = old {
            crate::blocks::release(m, old)?;
        }
        Ok(())
    });
    cm(cls, "userInfoValueProviderForDomain:", |m| {
        let domain = string_value(m.x(2)).unwrap_or_default();
        let block = PROVIDERS.with(|p| p.lock().unwrap().get(&domain).copied());
        ret(m, block.unwrap_or(0))
    });
    for (sel, f) in [
        ("initWithDomain:code:userInfo:", init as HostFn),
        ("localizedDescription", localized_description),
        ("description", description),
        ("localizedFailureReason", |m| {
            let obj = m.x(0);
            let v = user_info_string(m, obj, "NSLocalizedFailureReason")?.unwrap_or(0);
            ret(m, v)
        }),
        ("localizedRecoverySuggestion", |m| {
            let obj = m.x(0);
            let v = user_info_string(m, obj, "NSLocalizedRecoverySuggestion")?.unwrap_or(0);
            ret(m, v)
        }),
        ("copyWithZone:", |m| {
            let obj = objc::retain(m.x(0));
            ret(m, obj)
        }),
    ] {
        im(cls, sel, f);
    }
}

pub(crate) fn data() -> Vec<(&'static str, u64)> {
    super::string_constants(&[
        ("_NSURLErrorDomain", URL_DOMAIN),
        ("_NSCocoaErrorDomain", COCOA_DOMAIN),
        ("_NSPOSIXErrorDomain", POSIX_DOMAIN),
        ("_NSOSStatusErrorDomain", "NSOSStatusErrorDomain"),
        ("_NSMachErrorDomain", "NSMachErrorDomain"),
        ("_NSLocalizedDescriptionKey", LOCALIZED_DESCRIPTION_KEY),
        (
            "_NSLocalizedFailureReasonErrorKey",
            "NSLocalizedFailureReason",
        ),
        (
            "_NSLocalizedRecoverySuggestionErrorKey",
            "NSLocalizedRecoverySuggestion",
        ),
        ("_NSUnderlyingErrorKey", "NSUnderlyingError"),
        ("_NSFilePathErrorKey", "NSFilePath"),
        ("_NSURLErrorKey", "NSURL"),
        ("_NSURLErrorFailingURLErrorKey", "NSErrorFailingURLKey"),
        (
            "_NSURLErrorFailingURLStringErrorKey",
            "NSErrorFailingURLStringKey",
        ),
        ("_NSHelpAnchorErrorKey", "NSHelpAnchor"),
        ("_NSDebugDescriptionErrorKey", "NSDebugDescription"),
    ])
}
