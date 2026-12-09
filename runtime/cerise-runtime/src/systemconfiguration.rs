//! SystemConfiguration's network reachability (`SCNetworkReachability`).
//!
//! The emulated device reaches the network through the host, which is
//! always online, so every target is reachable without first setting up a
//! connection (`kSCNetworkReachabilityFlagsReachable`). Loopback addresses
//! and `localhost` are also local and direct. Reachability never changes,
//! so a scheduled callback is never called, as on a device whose network
//! stays up; apps read the current state with
//! `SCNetworkReachabilityGetFlags`.
//!
//! Behaviour follows Apple's SystemConfiguration reference documentation
//! for `SCNetworkReachability` and `SCNetworkReachabilityFlags`.
//!
//! CFNetwork's proxy settings are here too: the device connects directly,
//! so the system settings name no proxy and every URL's proxy list is the
//! single entry `{kCFProxyTypeKey: kCFProxyTypeNone}`, as Apple's CFProxySupport
//! documentation describes for a direct connection.

use cerise_abi::{HostFn, Machine, Result};

use crate::foundation::{self, props};
use crate::mem;
use crate::objc::{self, Class, Id};

/// `kSCNetworkReachabilityFlagsReachable`.
const FLAG_REACHABLE: u32 = 1 << 1;
/// `kSCNetworkReachabilityFlagsIsLocalAddress`.
const FLAG_IS_LOCAL_ADDRESS: u32 = 1 << 16;
/// `kSCNetworkReachabilityFlagsIsDirect`.
const FLAG_IS_DIRECT: u32 = 1 << 17;

/// `AF_INET` and `AF_INET6` on Apple platforms.
const AF_INET: u8 = 2;
const AF_INET6: u8 = 30;

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

crate::process_local! {
    static CLASS: crate::process::Cell<Option<Class>> = const { crate::process::Cell::new(None) };
}

fn class() -> Class {
    CLASS.with(|c| {
        if let Some(cls) = c.get() {
            return cls;
        }
        let cls = objc::define_class("_SCNetworkReachability", Some(foundation::nsobject()), true);
        objc::add_method(cls, "dealloc", dealloc);
        c.set(Some(cls));
        cls
    })
}

pub(crate) fn is_reachability(obj: Id) -> bool {
    obj != 0 && objc::is_kind_of(obj, "_SCNetworkReachability")
}

/// The flags for a `sockaddr` of `family` whose address bytes are `addr`
/// (4 for IPv4, 16 for IPv6).
fn address_flags(family: u8, addr: &[u8]) -> u32 {
    let loopback = match family {
        AF_INET => addr.first() == Some(&127),
        AF_INET6 => addr.len() == 16 && addr[..15].iter().all(|&b| b == 0) && addr[15] == 1,
        _ => false,
    };
    if loopback {
        FLAG_REACHABLE | FLAG_IS_LOCAL_ADDRESS | FLAG_IS_DIRECT
    } else {
        FLAG_REACHABLE
    }
}

/// The flags for a host name.
fn name_flags(name: &str) -> u32 {
    let name = name.trim_end_matches('.').to_ascii_lowercase();
    if name == "localhost" || name.ends_with(".localhost") {
        return FLAG_REACHABLE | FLAG_IS_LOCAL_ADDRESS | FLAG_IS_DIRECT;
    }
    match name.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(a)) => address_flags(AF_INET, &a.octets()),
        Ok(std::net::IpAddr::V6(a)) => address_flags(AF_INET6, &a.octets()),
        Err(_) => FLAG_REACHABLE,
    }
}

/// The flags for the `sockaddr` at `addr`.
fn sockaddr_flags(addr: u64) -> u32 {
    // SAFETY: the caller passes a sockaddr; sa_family is its second byte,
    // and the address follows at the offset its family puts it.
    unsafe {
        let family: u8 = mem::read(addr + 1);
        match family {
            AF_INET => address_flags(AF_INET, &mem::bytes(addr + 4, 4)),
            AF_INET6 => address_flags(AF_INET6, &mem::bytes(addr + 8, 16)),
            _ => FLAG_REACHABLE,
        }
    }
}

fn create(m: &mut dyn Machine, flags: u32) -> Result<()> {
    let obj = objc::send(m, class(), "new", &[])?;
    props::set_raw(obj, "_flags", flags as u64);
    ret(m, obj)
}

/// Calls the context's release callback on its info, if both are set.
fn release_info(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let (info, release) = (props::get(obj, "_info"), props::get(obj, "_release"));
    props::set_raw(obj, "_info", 0);
    props::set_raw(obj, "_release", 0);
    if release != 0 {
        m.call(release, &[info], &[])?;
    }
    Ok(())
}

fn dealloc(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    release_info(m, obj)?;
    objc::send_super(m, obj, foundation::nsobject(), "dealloc", &[], &[])?;
    Ok(())
}

/// `SCNetworkReachabilitySetCallback(target, callout, context)`: keeps
/// the callout and the context's info (retained with its retain callback,
/// released with its release callback when replaced or when the target
/// goes).
fn set_callback(m: &mut dyn Machine) -> Result<()> {
    let (obj, callout, context) = (m.x(0), m.x(1), m.x(2));
    if !is_reachability(obj) {
        return ret(m, 0);
    }
    release_info(m, obj)?;
    props::set_raw(obj, "_callout", callout);
    if callout != 0 && context != 0 {
        // SAFETY: SCNetworkReachabilityContext is { CFIndex version;
        // void *info; retain; release; copyDescription }.
        let (mut info, retain, release): (u64, u64, u64) = unsafe {
            (
                mem::read(context + 8),
                mem::read(context + 16),
                mem::read(context + 24),
            )
        };
        if retain != 0 {
            m.call(retain, &[info], &[])?;
            info = m.x(0);
        }
        props::set_raw(obj, "_info", info);
        props::set_raw(obj, "_release", release);
    }
    ret(m, 1)
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_SCNetworkReachabilityCreateWithAddress", |m| {
            let addr = m.x(1);
            if addr == 0 {
                return ret(m, 0);
            }
            create(m, sockaddr_flags(addr))
        }),
        ("_SCNetworkReachabilityCreateWithAddressPair", |m| {
            let (local, remote) = (m.x(1), m.x(2));
            match (local, remote) {
                (0, 0) => ret(m, 0),
                (l, 0) => create(m, sockaddr_flags(l)),
                (_, r) => create(m, sockaddr_flags(r)),
            }
        }),
        ("_SCNetworkReachabilityCreateWithName", |m| {
            let name = m.x(1);
            if name == 0 {
                return ret(m, 0);
            }
            // SAFETY: a NUL-terminated host name.
            let name = unsafe { mem::cstr(name) };
            create(m, name_flags(&name))
        }),
        ("_SCNetworkReachabilityGetFlags", |m| {
            let (obj, out) = (m.x(0), m.x(1));
            if !is_reachability(obj) || out == 0 {
                return ret(m, 0);
            }
            let flags = props::get(obj, "_flags") as u32;
            // SAFETY: room for an SCNetworkReachabilityFlags (uint32_t).
            unsafe { mem::write(out, flags) };
            ret(m, 1)
        }),
        ("_SCNetworkReachabilityGetTypeID", |m| {
            ret(m, crate::corefoundation::TYPE_SC_REACHABILITY)
        }),
        ("_SCNetworkReachabilitySetCallback", set_callback),
        // Reachability never changes, so there is nothing to deliver on a
        // run loop or queue; scheduling succeeds.
        ("_SCNetworkReachabilityScheduleWithRunLoop", |m| {
            let ok = is_reachability(m.x(0));
            ret(m, ok as u64)
        }),
        ("_SCNetworkReachabilityUnscheduleFromRunLoop", |m| {
            let ok = is_reachability(m.x(0));
            ret(m, ok as u64)
        }),
        // CFNetwork: no proxies (see the module docs). Both return +1.
        ("_CFNetworkCopySystemProxySettings", |m| {
            let cls = objc::class_named("NSDictionary").expect("NSDictionary");
            let d = foundation::collections::new_dictionary_of(m, cls, &[])?;
            ret(m, d)
        }),
        ("_CFNetworkCopyProxiesForURL", |m| {
            let cls = objc::class_named("NSDictionary").expect("NSDictionary");
            let direct = foundation::collections::new_dictionary_of(
                m,
                cls,
                &[(
                    foundation::static_string("kCFProxyTypeKey"),
                    foundation::static_string("kCFProxyTypeNone"),
                )],
            )?;
            let list = objc::retain(foundation::collections::array(&[direct]));
            objc::release(m, direct)?;
            ret(m, list)
        }),
        ("_SCNetworkReachabilitySetDispatchQueue", |m| {
            let ok = is_reachability(m.x(0));
            ret(m, ok as u64)
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_is_local_and_direct() {
        let local = FLAG_REACHABLE | FLAG_IS_LOCAL_ADDRESS | FLAG_IS_DIRECT;
        assert_eq!(address_flags(AF_INET, &[127, 0, 0, 1]), local);
        let mut v6 = [0u8; 16];
        v6[15] = 1;
        assert_eq!(address_flags(AF_INET6, &v6), local);
        assert_eq!(name_flags("localhost"), local);
        assert_eq!(name_flags("::1"), local);
    }

    #[test]
    fn everything_else_is_reachable() {
        assert_eq!(address_flags(AF_INET, &[0, 0, 0, 0]), FLAG_REACHABLE);
        assert_eq!(address_flags(AF_INET, &[93, 184, 216, 34]), FLAG_REACHABLE);
        assert_eq!(name_flags("www.mozilla.org"), FLAG_REACHABLE);
    }
}
