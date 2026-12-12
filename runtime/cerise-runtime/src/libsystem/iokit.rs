//! IOKit. An app can't reach the I/O Registry's services from the sandbox:
//! matching succeeds but finds no services, as on a device with nothing
//! attached, and the device notifications an app asks for never arrive.

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use crate::mem;

const NOT_FOUND: u64 = 0xe000_02f0;
const NOT_PERMITTED: u64 = 0xe000_02e2;
const UNSUPPORTED: u64 = 0xe000_02c7;

/// Clears the 32-bit `io_object_t` (or other handle) at `out`.
fn clear_handle(out: u64) {
    if out != 0 {
        // SAFETY: the app passes a pointer to a handle to fill in.
        unsafe { mem::write(out, 0u32) };
    }
}

fn clear_pointer(out: u64) {
    if out != 0 {
        // SAFETY: the app passes a pointer to a pointer to fill in.
        unsafe { mem::write(out, 0u64) };
    }
}

/// Fails with `code`, clearing the handle the app passed in argument `arg`.
fn none(m: &mut dyn Machine, arg: usize, code: u64) -> Result<()> {
    clear_handle(m.x(arg));
    ret(m, code)
}

/// A matching dictionary (`IOServiceMatching` and friends): an empty
/// mutable dictionary the app may add keys to.
fn matching(m: &mut dyn Machine) -> Result<()> {
    let Some(cls) = crate::objc::class_named("NSMutableDictionary") else {
        return ret(m, 0);
    };
    let dict = crate::objc::send(m, cls, "new", &[])?;
    ret(m, dict)
}

/// Releases the matching dictionary in argument `arg`, which IOKit's
/// lookups consume.
fn consume(m: &mut dyn Machine, arg: usize) -> Result<()> {
    let dict = m.x(arg);
    if dict != 0 {
        crate::objc::release(m, dict)?;
    }
    Ok(())
}

/// `IONotificationPortCreate`: a port that is never posted to. Its first
/// word holds the run loop source, made when the app asks for it.
fn notification_port_create(m: &mut dyn Machine) -> Result<()> {
    ret(m, mem::leak(16))
}

fn notification_port_run_loop_source(m: &mut dyn Machine) -> Result<()> {
    let port = m.x(0);
    if port == 0 {
        return ret(m, 0);
    }
    // SAFETY: a port from `IONotificationPortCreate`.
    let mut source: u64 = unsafe { mem::read(port) };
    if source == 0 {
        source = crate::foundation::runloop::idle_source();
        // SAFETY: as above.
        unsafe { mem::write(port, source) };
    }
    ret(m, source)
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_IOMainPort", |m| none(m, 1, 0)),
        ("_IOMasterPort", |m| none(m, 1, 0)),
        ("_IOServiceMatching", matching),
        ("_IOServiceNameMatching", matching),
        ("_IOBSDNameMatching", matching),
        ("_IORegistryEntryIDMatching", matching),
        // Lookups succeed with nothing found: no service, or an iterator
        // with nothing in it.
        ("_IOServiceGetMatchingService", |m| {
            consume(m, 1)?;
            ret(m, 0)
        }),
        ("_IOServiceGetMatchingServices", |m| {
            consume(m, 1)?;
            none(m, 2, 0)
        }),
        // Notifications are registered the same way, so libraries that
        // watch for devices start up and see none.
        ("_IOServiceAddMatchingNotification", |m| {
            consume(m, 2)?;
            none(m, 5, 0)
        }),
        ("_IOServiceAddInterestNotification", |m| {
            none(m, 5, UNSUPPORTED)
        }),
        ("_IONotificationPortCreate", notification_port_create),
        ("_IONotificationPortDestroy", |_| Ok(())),
        (
            "_IONotificationPortGetRunLoopSource",
            notification_port_run_loop_source,
        ),
        ("_IONotificationPortGetMachPort", |m| ret(m, 0)),
        ("_IONotificationPortSetDispatchQueue", |_| Ok(())),
        ("_IOIteratorNext", |m| ret(m, 0)),
        ("_IOIteratorReset", |_| Ok(())),
        ("_IOIteratorIsValid", |m| ret(m, 0)),
        ("_IOObjectRelease", |m| ret(m, 0)),
        ("_IOObjectRetain", |m| ret(m, 0)),
        ("_IOObjectConformsTo", |m| ret(m, 0)),
        ("_IOObjectIsEqualTo", |m| {
            let same = m.x(0) as u32 == m.x(1) as u32;
            ret(m, same as u64)
        }),
        ("_IOObjectGetClass", |m| ret(m, NOT_FOUND)),
        ("_IOObjectCopyClass", |m| ret(m, 0)),
        ("_IORegistryGetRootEntry", |m| ret(m, 0)),
        ("_IORegistryEntryFromPath", |m| ret(m, 0)),
        ("_IORegistryEntryGetChildIterator", |m| {
            none(m, 2, NOT_FOUND)
        }),
        ("_IORegistryEntryGetParentIterator", |m| {
            none(m, 2, NOT_FOUND)
        }),
        ("_IORegistryEntryGetParentEntry", |m| none(m, 2, NOT_FOUND)),
        ("_IORegistryEntryGetChildEntry", |m| none(m, 2, NOT_FOUND)),
        ("_IORegistryEntryGetRegistryEntryID", |m| {
            clear_pointer(m.x(1));
            ret(m, NOT_FOUND)
        }),
        ("_IORegistryEntryGetName", |m| ret(m, NOT_FOUND)),
        ("_IORegistryEntryGetNameInPlane", |m| ret(m, NOT_FOUND)),
        ("_IORegistryEntryGetPath", |m| ret(m, NOT_FOUND)),
        ("_IORegistryEntryCreateCFProperties", |m| {
            clear_pointer(m.x(1));
            ret(m, NOT_FOUND)
        }),
        ("_IORegistryEntryCreateCFProperty", |m| ret(m, 0)),
        ("_IORegistryEntrySearchCFProperty", |m| ret(m, 0)),
        ("_IOServiceOpen", |m| none(m, 3, NOT_PERMITTED)),
        ("_IOServiceClose", |m| ret(m, 0)),
        ("_IOServiceWaitQuiet", |m| ret(m, 0)),
        ("_IOServiceGetBusyState", |m| none(m, 1, 0)),
        ("_IOKitWaitQuiet", |m| ret(m, 0)),
        ("_IOServiceAuthorize", |m| ret(m, NOT_PERMITTED)),
        ("_IOServiceAuthorizeAgent", |m| ret(m, NOT_PERMITTED)),
        ("__IOServiceSetAuthorizationID", |m| ret(m, NOT_PERMITTED)),
        ("_IOCreatePlugInInterfaceForService", |m| {
            clear_pointer(m.x(3));
            clear_handle(m.x(4));
            ret(m, UNSUPPORTED)
        }),
        ("_IODestroyPlugInInterface", |m| ret(m, 0)),
        ("_IOConnectCallMethod", |m| ret(m, UNSUPPORTED)),
        ("_IOConnectCallScalarMethod", |m| ret(m, UNSUPPORTED)),
        ("_IOConnectCallStructMethod", |m| ret(m, UNSUPPORTED)),
        ("_IOConnectCallAsyncMethod", |m| ret(m, UNSUPPORTED)),
    ]
}

pub(super) fn data() -> Vec<(&'static str, u64)> {
    // IOKit's default main port is MACH_PORT_NULL on iOS too.
    let main_port = mem::leak(8);
    // SAFETY: a fresh allocation.
    unsafe { mem::write(main_port, 0u32) };
    vec![
        ("_kIOMasterPortDefault", main_port),
        ("_kIOMainPortDefault", main_port),
    ]
}
