//! NSProcessInfo: the running process, its arguments and environment, and
//! the system it runs on.

use std::sync::atomic::{AtomicU64, Ordering};

use cerise_abi::{HostFn, Machine, Result};

use crate::libsystem::process;
use crate::objc::{self, Id};
use crate::{foundation, mem};

/// The OS version the process reports: the version cerise's SDK targets.
const OS_VERSION: [u64; 3] = [27, 2, 0];
/// What a recent iPhone has.
const PROCESSORS: u64 = 6;
const PHYSICAL_MEMORY: u64 = 8 << 30;

crate::process_local! {
    static SHARED: std::sync::Mutex<Id> = std::sync::Mutex::new(0);
    static NEXT_UNIQUE: AtomicU64 = AtomicU64::new(1);
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn process_info(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    let obj = SHARED.with(|c| {
        let mut c = c.lock().unwrap();
        if *c == 0 {
            *c = objc::make_immortal(objc::create_instance(cls));
        }
        *c
    });
    ret(m, obj)
}

fn process_name() -> String {
    process::arguments()
        .first()
        .and_then(|p| p.rsplit('/').next().map(str::to_owned))
        .unwrap_or_else(|| "app".to_owned())
}

fn arguments(m: &mut dyn Machine) -> Result<()> {
    let items: Vec<Id> = process::arguments()
        .iter()
        .map(|a| foundation::string(a))
        .collect();
    ret(m, foundation::collections::array(&items))
}

fn environment(m: &mut dyn Machine) -> Result<()> {
    let entries: Vec<(Id, Id)> = process::environment()
        .iter()
        .filter_map(|e| e.split_once('='))
        .map(|(k, v)| (foundation::string(k), foundation::string(v)))
        .collect();
    let d = foundation::collections::dictionary(m, &entries)?;
    ret(m, d)
}

/// A string unique to this process and call, in the shape iOS uses: a UUID,
/// then the process id and a counter.
fn unique_string(m: &mut dyn Machine) -> Result<()> {
    let (a, b) = (process::random(), process::random());
    let n = NEXT_UNIQUE.with(|c| c.fetch_add(1, Ordering::Relaxed));
    let s = format!(
        "{:08X}-{:04X}-4{:03X}-{:04X}-{:012X}-{}-{:016X}",
        a >> 32,
        (a >> 16) & 0xffff,
        a & 0xfff,
        0x8000 | ((b >> 48) & 0x3fff),
        b & 0xffff_ffff_ffff,
        std::process::id(),
        n
    );
    ret(m, foundation::string(&s))
}

/// `-operatingSystemVersion` returns a 24-byte struct, through `x8`.
fn os_version(m: &mut dyn Machine) -> Result<()> {
    let out = m.x(8);
    for (i, v) in OS_VERSION.into_iter().enumerate() {
        // SAFETY: the caller passes room for an NSOperatingSystemVersion.
        unsafe { mem::write(out + i as u64 * 8, v) };
    }
    Ok(())
}

/// `-isOperatingSystemAtLeastVersion:` takes its 24-byte struct by reference.
fn at_least(m: &mut dyn Machine) -> Result<()> {
    let p = m.x(2);
    // SAFETY: the caller passes a pointer to an NSOperatingSystemVersion.
    let want: [u64; 3] = unsafe { [mem::read(p), mem::read(p + 8), mem::read(p + 16)] };
    ret(m, (want <= OS_VERSION) as u64)
}

fn begin_activity(m: &mut dyn Machine) -> Result<()> {
    // The token only has to be an object the app hands back.
    let token = objc::create_instance(foundation::nsobject());
    ret(m, objc::autorelease(token))
}

fn perform_activity(m: &mut dyn Machine) -> Result<()> {
    let block = m.x(4);
    crate::blocks::invoke(m, block, &[])
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSProcessInfo", Some(foundation::nsobject()), true);
    cm(cls, "processInfo", process_info);
    for (sel, f) in [
        ("arguments", arguments as HostFn),
        ("environment", environment),
        ("processName", |m| {
            ret(m, foundation::string(&process_name()))
        }),
        ("setProcessName:", |_| Ok(())),
        ("processIdentifier", |m| ret(m, std::process::id() as u64)),
        ("globallyUniqueString", unique_string),
        ("hostName", |m| ret(m, foundation::string("localhost"))),
        ("operatingSystem", |m| ret(m, 5)),
        ("operatingSystemName", |m| {
            ret(m, foundation::string("NSMACHOperatingSystem"))
        }),
        ("operatingSystemVersion", os_version),
        ("operatingSystemVersionString", |m| {
            let [a, b, _] = OS_VERSION;
            ret(m, foundation::string(&format!("Version {a}.{b}")))
        }),
        ("isOperatingSystemAtLeastVersion:", at_least),
        ("processorCount", |m| ret(m, PROCESSORS)),
        ("activeProcessorCount", |m| ret(m, PROCESSORS)),
        ("physicalMemory", |m| ret(m, PHYSICAL_MEMORY)),
        ("systemUptime", |m| {
            m.set_d(0, crate::libsystem::uptime_seconds());
            Ok(())
        }),
        ("thermalState", |m| ret(m, 0)),
        ("isLowPowerModeEnabled", |m| ret(m, 0)),
        ("isMacCatalystApp", |m| ret(m, 0)),
        ("isiOSAppOnMac", |m| ret(m, 0)),
        ("beginActivityWithOptions:reason:", begin_activity),
        ("endActivity:", |_| Ok(())),
        (
            "performActivityWithOptions:reason:usingBlock:",
            perform_activity,
        ),
        ("disableSuddenTermination", |_| Ok(())),
        ("enableSuddenTermination", |_| Ok(())),
        ("disableAutomaticTermination:", |_| Ok(())),
        ("enableAutomaticTermination:", |_| Ok(())),
    ] {
        im(cls, sel, f);
    }
}
