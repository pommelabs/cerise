//! Scene accessories (iOS 27): `UISceneAccessory`,
//! `UISceneAccessoryRegistration` and `-[UIViewController
//! registerSceneAccessory:]`, with which a view controller asks the system
//! to show another scene beside it while it is on screen, such as a video
//! player's picture on an external display.
//!
//! Written from Apple's UIKit documentation. cerise has no external display
//! or camera capture to show one on, so a registration is never available:
//! `isAvailable` is NO, and the accessory's scene is never connected.

use cerise_abi::{Machine, Result};

use super::ret;
use crate::foundation::props;
use crate::objc;

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let nsobject = crate::foundation::nsobject();

    let accessory = define_class("UISceneAccessory", Some(nsobject), false);
    for sel in [
        "externalNonInteractiveSceneAccessoryWithConfiguration:",
        "externalNonInteractiveSceneAccessoryWithConfiguration:userInfo:",
        "cameraCaptureSceneAccessoryWithConfiguration:",
        "cameraCaptureSceneAccessoryWithConfiguration:userInfo:",
    ] {
        cm(accessory, sel, |m| {
            let (cls, config) = (m.x(0), m.x(2));
            let a = objc::send(m, cls, "new", &[])?;
            props::set_object(m, a, "_sceneConfiguration", config)?;
            ret(m, objc::autorelease(a))
        });
    }

    let registration = define_class("UISceneAccessoryRegistration", Some(nsobject), false);
    im(registration, "isAvailable", |m| ret(m, 0));
    im(registration, "isEnabled", |m| {
        let r = m.x(0);
        ret(m, props::get(r, "_enabled"))
    });
    im(registration, "setEnabled:", |m| {
        let (r, on) = (m.x(0), m.x(2) & 0xff);
        props::set_raw(r, "_enabled", u64::from(on != 0));
        Ok(())
    });

    if let Some(vc) = objc::class_named("UIViewController") {
        im(
            vc,
            "registerSceneAccessory:",
            |m: &mut dyn Machine| -> Result<()> {
                let Some(cls) = objc::class_named("UISceneAccessoryRegistration") else {
                    return ret(m, 0);
                };
                let r = objc::send(m, cls, "new", &[])?;
                props::set_raw(r, "_enabled", 1);
                ret(m, objc::autorelease(r))
            },
        );
        im(vc, "unregisterSceneAccessory:", |_| Ok(()));
    }
}
