//! UIDevice: what the app learns about the phone it runs on.

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, ret, ret_bool};
use crate::foundation;
use crate::objc::{self, Id};

/// The iOS version cerise reports, matching its SDK.
pub const SYSTEM_VERSION: &str = "27.2";

#[derive(Default)]
struct DeviceData {
    battery_monitoring: bool,
    proximity_monitoring: bool,
    orientation_notifications: u32,
}

impl objc::Payload for DeviceData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

crate::process_local! {
    static CURRENT: std::sync::Mutex<Id> = std::sync::Mutex::new(0);
}

fn current(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    let obj = CURRENT.with(|c| {
        let mut c = c.lock().unwrap();
        if *c == 0 {
            *c = objc::make_immortal(objc::create_instance(cls));
        }
        *c
    });
    ret(m, obj)
}

fn text(m: &mut dyn Machine, s: &str) -> Result<()> {
    ret(m, foundation::string(s))
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("UIDevice", Some(foundation::nsobject()), true);
    cm(cls, "currentDevice", current);
    for (sel, f) in [
        ("name", (|m: &mut dyn Machine| text(m, "iPhone")) as HostFn),
        ("model", |m| text(m, "iPhone")),
        ("localizedModel", |m| text(m, "iPhone")),
        ("systemName", |m| text(m, "iOS")),
        ("systemVersion", |m| text(m, SYSTEM_VERSION)),
        ("identifierForVendor", |m| {
            let cls = objc::class_named("NSUUID").unwrap_or(0);
            if cls == 0 || !objc::responds_to(cls, objc::sel("UUID")) {
                return ret(m, 0);
            }
            let v = objc::send(m, cls, "UUID", &[])?;
            ret(m, v)
        }),
        // UIUserInterfaceIdiomPhone.
        ("userInterfaceIdiom", |m| ret(m, 0)),
        // UIDeviceOrientationPortrait.
        ("orientation", |m| ret(m, 1)),
        ("isMultitaskingSupported", |m| ret_bool(m, true)),
        ("isBatteryMonitoringEnabled", |m| {
            let v = objc::payload(m.x(0), |d: &mut DeviceData| d.battery_monitoring);
            ret_bool(m, v)
        }),
        ("setBatteryMonitoringEnabled:", |m| {
            let v = bool_arg(m, 2);
            objc::payload(m.x(0), |d: &mut DeviceData| d.battery_monitoring = v);
            Ok(())
        }),
        // -1.0 and UIDeviceBatteryStateUnknown unless monitoring is on.
        ("batteryLevel", |m| {
            let on = objc::payload(m.x(0), |d: &mut DeviceData| d.battery_monitoring);
            let v: f32 = if on { 1.0 } else { -1.0 };
            m.set_d(0, f64::from_bits(v.to_bits() as u64));
            Ok(())
        }),
        ("batteryState", |m| {
            let on = objc::payload(m.x(0), |d: &mut DeviceData| d.battery_monitoring);
            // UIDeviceBatteryStateFull while monitored.
            ret(m, if on { 3 } else { 0 })
        }),
        ("isProximityMonitoringEnabled", |m| {
            let v = objc::payload(m.x(0), |d: &mut DeviceData| d.proximity_monitoring);
            ret_bool(m, v)
        }),
        ("setProximityMonitoringEnabled:", |m| {
            let v = bool_arg(m, 2);
            objc::payload(m.x(0), |d: &mut DeviceData| d.proximity_monitoring = v);
            Ok(())
        }),
        ("proximityState", |m| ret_bool(m, false)),
        ("isGeneratingDeviceOrientationNotifications", |m| {
            let v = objc::payload(m.x(0), |d: &mut DeviceData| d.orientation_notifications);
            ret_bool(m, v > 0)
        }),
        ("beginGeneratingDeviceOrientationNotifications", |m| {
            objc::payload(m.x(0), |d: &mut DeviceData| {
                d.orientation_notifications += 1
            });
            Ok(())
        }),
        ("endGeneratingDeviceOrientationNotifications", |m| {
            objc::payload(m.x(0), |d: &mut DeviceData| {
                d.orientation_notifications = d.orientation_notifications.saturating_sub(1)
            });
            Ok(())
        }),
        ("playInputClick", |_| Ok(())),
    ] {
        im(cls, sel, f);
    }
}
