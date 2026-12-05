//! System services an app asks about at launch, answered as a device
//! without them would: no App Attest, no cellular radio, no biometrics, no
//! hardware keyboard, background tasks registered but never run, metrics
//! and diagnostics never delivered, no Siri shortcuts, no AutoFill
//! provider, and haptics and audio session changes that succeed silently.
//!
//! The classes are declared in declared.rs; this adds their methods.

use cerise_abi::{HostFn, Machine, Result};

use crate::foundation::{self, props};
use crate::objc::{self, Class, Id};

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn ret_bool(m: &mut dyn Machine, v: bool) -> Result<()> {
    ret(m, v as u64)
}

fn class(name: &str) -> Option<Class> {
    objc::class_named(name)
}

/// A shared instance per class, made on first use.
fn shared(m: &mut dyn Machine) -> Result<()> {
    crate::process_local! {
        static SHARED: std::sync::Mutex<std::collections::HashMap<Class, Id>> =
            std::sync::Mutex::new(std::collections::HashMap::new());
    }
    let cls = m.x(0);
    if let Some(o) = SHARED.with(|s| s.lock().unwrap().get(&cls).copied()) {
        return ret(m, o);
    }
    let obj = objc::make_immortal(objc::send(m, cls, "new", &[])?);
    SHARED.with(|s| s.lock().unwrap().insert(cls, obj));
    ret(m, obj)
}

fn yes(m: &mut dyn Machine) -> Result<()> {
    ret_bool(m, true)
}

fn no(m: &mut dyn Machine) -> Result<()> {
    ret_bool(m, false)
}

fn nil(m: &mut dyn Machine) -> Result<()> {
    ret(m, 0)
}

fn nothing(_: &mut dyn Machine) -> Result<()> {
    Ok(())
}

fn this(m: &mut dyn Machine) -> Result<()> {
    let o = m.x(0);
    ret(m, o)
}

/// Clears an `NSError **` at `reg`, for a call that reports success.
fn no_error(m: &mut dyn Machine, reg: usize) {
    let p = m.x(reg);
    if p != 0 {
        // SAFETY: an `NSError **`.
        unsafe { crate::mem::write(p, 0u64) };
    }
}

/// Calls the completion block at `reg` with `args`, if there is one.
fn complete(m: &mut dyn Machine, reg: usize, args: &[u64]) -> Result<()> {
    let block = m.x(reg);
    if block != 0 {
        crate::blocks::invoke(m, block, args)?;
    }
    Ok(())
}

fn methods(cls: &str, class_methods: &[(&str, HostFn)], instance: &[(&str, HostFn)]) {
    let Some(c) = class(cls) else {
        return;
    };
    for &(sel, f) in class_methods {
        objc::add_class_method(c, sel, f);
    }
    for &(sel, f) in instance {
        objc::add_method(c, sel, f);
    }
}

pub(crate) fn setup() {
    setup_credentials();
    setup_notifications();
    // DeviceCheck: App Attest isn't supported (as in the Simulator).
    methods(
        "DCAppAttestService",
        &[("sharedService", shared)],
        &[("isSupported", no)],
    );

    // BackgroundTasks: registrations succeed; tasks never run.
    methods(
        "BGTaskScheduler",
        &[("sharedScheduler", shared)],
        &[
            (
                "registerForTaskWithIdentifier:usingQueue:launchHandler:",
                yes,
            ),
            ("submitTaskRequest:error:", |m| {
                no_error(m, 3);
                ret_bool(m, true)
            }),
            ("cancelTaskRequestWithIdentifier:", nothing),
            ("cancelAllTaskRequests", nothing),
            ("getPendingTaskRequestsWithCompletionHandler:", |m| {
                let empty = foundation::empty_array();
                complete(m, 2, &[empty])
            }),
        ],
    );
    if let Some(c) = class("BGTaskRequest") {
        props::copies(c, &["identifier"]);
        props::objects(c, &["earliestBeginDate"]);
        objc::add_method(c, "initWithIdentifier:", |m| {
            let (obj, id) = (m.x(0), m.x(2));
            props::set_object(m, obj, "identifier", id)?;
            ret(m, obj)
        });
    }
    if let Some(c) = class("BGProcessingTaskRequest") {
        props::scalars(
            c,
            &[
                ("requiresNetworkConnectivity", 0),
                ("requiresExternalPower", 0),
            ],
        );
    }

    // MetricKit: subscribers are kept but never get payloads.
    methods(
        "MXMetricManager",
        &[
            ("sharedManager", shared),
            ("makeLogHandleWithCategory:", |m| {
                // Logging is off: a handle that logs nowhere.
                let h = objc::create_instance(foundation::nsobject());
                ret(m, objc::autorelease(h))
            }),
        ],
        &[
            ("addSubscriber:", nothing),
            ("removeSubscriber:", nothing),
            ("pastPayloads", |m| ret(m, foundation::empty_array())),
            ("pastDiagnosticPayloads", |m| {
                ret(m, foundation::empty_array())
            }),
        ],
    );

    // CoreTelephony: no cellular radio.
    methods(
        "CTTelephonyNetworkInfo",
        &[],
        &[
            ("serviceCurrentRadioAccessTechnology", nil),
            ("currentRadioAccessTechnology", nil),
            ("serviceSubscriberCellularProviders", nil),
            ("subscriberCellularProvider", nil),
            ("dataServiceIdentifier", nil),
            ("delegate", nil),
            ("setDelegate:", nothing),
            ("serviceSubscriberCellularProvidersDidUpdateNotifier", nil),
            (
                "setServiceSubscriberCellularProvidersDidUpdateNotifier:",
                nothing,
            ),
        ],
    );
    if let Some(c) = class("CTCellularData") {
        // kCTCellularDataNotRestricted.
        props::scalars(c, &[("restrictedState", 2)]);
        props::objects(c, &["cellularDataRestrictionDidUpdateNotifier"]);
    }

    // LocalAuthentication: no biometrics or passcode to evaluate.
    methods(
        "LAContext",
        &[],
        &[
            ("canEvaluatePolicy:error:", |m| {
                no_error(m, 3);
                ret_bool(m, false)
            }),
            ("evaluatePolicy:localizedReason:reply:", |m| {
                complete(m, 4, &[0, 0])
            }),
            ("biometryType", nil),
            ("invalidate", nothing),
            ("setLocalizedFallbackTitle:", nothing),
            ("setLocalizedCancelTitle:", nothing),
            ("evaluatedPolicyDomainState", nil),
        ],
    );

    // GameController: no hardware keyboard.
    methods("GCKeyboard", &[("coalescedKeyboard", nil)], &[]);

    // Intents: no Siri shortcuts.
    methods(
        "INVoiceShortcutCenter",
        &[("sharedCenter", shared)],
        &[
            ("getAllVoiceShortcutsWithCompletion:", |m| {
                let empty = foundation::empty_array();
                complete(m, 2, &[empty, 0])
            }),
            ("setShortcutSuggestions:", nothing),
        ],
    );

    // AuthenticationServices: not the AutoFill provider.
    let state = class("ASCredentialIdentityStoreState").unwrap_or_else(|| {
        objc::define_class(
            "ASCredentialIdentityStoreState",
            Some(foundation::nsobject()),
            true,
        )
    });
    props::scalars(
        state,
        &[("isEnabled", 0), ("supportsIncrementalUpdates", 0)],
    );
    methods(
        "ASCredentialIdentityStore",
        &[("sharedStore", shared)],
        &[
            ("getCredentialIdentityStoreStateWithCompletion:", |m| {
                let cls = class("ASCredentialIdentityStoreState").unwrap_or(0);
                let state = objc::autorelease(objc::create_instance(cls));
                complete(m, 2, &[state])
            }),
            ("saveCredentialIdentities:completion:", |m| {
                complete(m, 3, &[1, 0])
            }),
            (
                "replaceCredentialIdentitiesWithIdentities:completion:",
                |m| complete(m, 3, &[1, 0]),
            ),
            ("removeCredentialIdentities:completion:", |m| {
                complete(m, 3, &[1, 0])
            }),
            ("removeAllCredentialIdentitiesWithCompletion:", |m| {
                complete(m, 2, &[1, 0])
            }),
        ],
    );

    // StoreKit: ad attribution postbacks go nowhere.
    methods(
        "SKAdNetwork",
        &[
            ("registerAppForAdNetworkAttribution", nothing),
            ("updateConversionValue:", nothing),
            ("updatePostbackConversionValue:completionHandler:", |m| {
                complete(m, 3, &[0])
            }),
            (
                "updatePostbackConversionValue:coarseValue:completionHandler:",
                |m| complete(m, 4, &[0]),
            ),
            (
                "updatePostbackConversionValue:coarseValue:lockWindow:completionHandler:",
                |m| complete(m, 5, &[0]),
            ),
        ],
        &[],
    );
    methods(
        "SKStoreReviewController",
        &[
            ("requestReview", nothing),
            ("requestReviewInScene:", nothing),
        ],
        &[],
    );

    // AVFoundation: the audio session takes every setting.
    methods(
        "AVAudioSession",
        &[("sharedInstance", shared)],
        &[
            ("setCategory:error:", |m| {
                no_error(m, 3);
                ret_bool(m, true)
            }),
            ("setCategory:mode:options:error:", |m| {
                no_error(m, 5);
                ret_bool(m, true)
            }),
            ("setCategory:withOptions:error:", |m| {
                no_error(m, 4);
                ret_bool(m, true)
            }),
            ("setMode:error:", |m| {
                no_error(m, 3);
                ret_bool(m, true)
            }),
            ("setActive:error:", |m| {
                no_error(m, 3);
                ret_bool(m, true)
            }),
            ("setActive:withOptions:error:", |m| {
                no_error(m, 4);
                ret_bool(m, true)
            }),
            ("category", |m| {
                ret(m, foundation::string("AVAudioSessionCategorySoloAmbient"))
            }),
            ("isOtherAudioPlaying", no),
            ("secondaryAudioShouldBeSilencedHint", no),
            ("outputVolume", |m| {
                m.set_d(0, f64::from_bits(1.0f32.to_bits() as u64));
                Ok(())
            }),
            ("recordPermission", |m| ret(m, 0x756e6474)), // 'undt'
            ("requestRecordPermission:", |m| complete(m, 2, &[0])),
        ],
    );

    // UIKit: never the default browser or mail app, as the Simulator
    // reports.
    methods(
        "UIApplication",
        &[],
        &[("isDefaultApplicationForCategory:error:", |m| {
            no_error(m, 3);
            ret_bool(m, false)
        })],
    );

    // UIKit menu items and Home Screen quick actions: kept as given.
    if let Some(c) = class("UIMenuItem") {
        props::copies(c, &["title"]);
        props::scalars(c, &[("action", 0)]);
        objc::add_method(c, "initWithTitle:action:", |m| {
            let (obj, title, action) = (m.x(0), m.x(2), m.x(3));
            props::set_object(m, obj, "title", title)?;
            props::set_raw(obj, "action", action);
            ret(m, obj)
        });
    }
    if let Some(c) = class("UIMenuController") {
        props::copies(c, &["menuItems"]);
        props::scalars(c, &[("menuVisible", 0), ("arrowDirection", 0)]);
        objc::add_class_method(c, "sharedMenuController", shared);
        for sel in [
            "update",
            "showMenuFromView:rect:",
            "hideMenuFromView:",
            "hideMenu",
            "setMenuVisible:animated:",
            "setTargetRect:inView:",
        ] {
            objc::add_method(c, sel, nothing);
        }
    }
    for name in [
        "UIApplicationShortcutItem",
        "UIMutableApplicationShortcutItem",
    ] {
        let Some(c) = class(name) else { continue };
        props::copies(
            c,
            &[
                "type",
                "localizedTitle",
                "localizedSubtitle",
                "userInfo",
                "targetContentIdentifier",
            ],
        );
        props::objects(c, &["icon"]);
        objc::add_method(
            c,
            "initWithType:localizedTitle:localizedSubtitle:icon:userInfo:",
            |m| {
                let obj = m.x(0);
                let vals = [m.x(2), m.x(3), m.x(4), m.x(5), m.x(6)];
                for (k, v) in [
                    "type",
                    "localizedTitle",
                    "localizedSubtitle",
                    "icon",
                    "userInfo",
                ]
                .into_iter()
                .zip(vals)
                {
                    props::set_object(m, obj, k, v)?;
                }
                ret(m, obj)
            },
        );
        objc::add_method(c, "initWithType:localizedTitle:", |m| {
            let (obj, t, title) = (m.x(0), m.x(2), m.x(3));
            props::set_object(m, obj, "type", t)?;
            props::set_object(m, obj, "localizedTitle", title)?;
            ret(m, obj)
        });
        objc::add_method(c, "mutableCopyWithZone:", |m| {
            let src = m.x(0);
            let cls = class("UIMutableApplicationShortcutItem").unwrap_or(objc::isa(src));
            let copy = objc::create_instance(cls);
            props::copy_all(src, copy);
            ret(m, copy)
        });
        objc::add_method(c, "copyWithZone:", |m| {
            let v = objc::retain(m.x(0));
            ret(m, v)
        });
    }
    if let Some(c) = class("UIApplicationShortcutIcon") {
        props::copies(c, &["name"]);
        props::scalars(c, &[("iconType", 0)]);
        for sel in [
            "iconWithTemplateImageName:",
            "iconWithSystemImageName:",
            "iconWithType:",
            "iconWithContact:",
        ] {
            objc::add_class_method(c, sel, |m| {
                let (cls, arg) = (m.x(0), m.x(2));
                let obj = objc::autorelease(objc::create_instance(cls));
                if foundation::string_value(arg).is_some() {
                    props::set_object(m, obj, "name", arg)?;
                } else {
                    props::set_raw(obj, "iconType", arg);
                }
                ret(m, obj)
            });
        }
    }
    if let Some(c) = class("UIApplication") {
        props::copies(c, &["shortcutItems"]);
    }

    // UIKit haptics: nothing to feel.
    methods(
        "UIFeedbackGenerator",
        &[],
        &[
            ("prepare", nothing),
            ("initWithStyle:", this),
            ("impactOccurred", nothing),
            ("impactOccurredWithIntensity:", nothing),
            ("selectionChanged", nothing),
            ("notificationOccurred:", nothing),
        ],
    );
}

/// NSURLCredential as the values it was made with, and
/// NSURLCredentialStorage as a store that keeps nothing (there is no
/// keychain-backed credential store).
fn setup_credentials() {
    let nsobject = foundation::nsobject();
    let cred = class("NSURLCredential")
        .unwrap_or_else(|| objc::define_class("NSURLCredential", Some(nsobject), true));
    props::copies(cred, &["user", "password"]);
    props::scalars(cred, &[("persistence", 0)]);
    props::objects(cred, &["trust"]);
    fn init_user(m: &mut dyn Machine, obj: Id) -> Result<Id> {
        let (user, password, persistence) = (m.x(2), m.x(3), m.x(4));
        props::set_object(m, obj, "user", user)?;
        props::set_object(m, obj, "password", password)?;
        props::set_raw(obj, "persistence", persistence);
        Ok(obj)
    }
    objc::add_method(cred, "initWithUser:password:persistence:", |m| {
        let obj = m.x(0);
        let o = init_user(m, obj)?;
        ret(m, o)
    });
    objc::add_class_method(cred, "credentialWithUser:password:persistence:", |m| {
        let obj = objc::autorelease(objc::create_instance(m.x(0)));
        let o = init_user(m, obj)?;
        ret(m, o)
    });
    objc::add_method(cred, "initWithTrust:", |m| {
        let (obj, trust) = (m.x(0), m.x(2));
        props::set_object(m, obj, "trust", trust)?;
        ret(m, obj)
    });
    objc::add_class_method(cred, "credentialForTrust:", |m| {
        let (cls, trust) = (m.x(0), m.x(2));
        let obj = objc::autorelease(objc::create_instance(cls));
        props::set_object(m, obj, "trust", trust)?;
        ret(m, obj)
    });
    objc::add_method(cred, "hasPassword", |m| {
        let has = props::get(m.x(0), "password") != 0;
        ret_bool(m, has)
    });
    objc::add_method(cred, "copyWithZone:", |m| {
        let v = objc::retain(m.x(0));
        ret(m, v)
    });
    let storage = class("NSURLCredentialStorage")
        .unwrap_or_else(|| objc::define_class("NSURLCredentialStorage", Some(nsobject), true));
    objc::add_class_method(storage, "sharedCredentialStorage", shared);
    for (sel, f) in [
        ("allCredentials", (|m: &mut dyn Machine| {
            let d = foundation::empty_dictionary();
            ret(m, d)
        }) as HostFn),
        ("credentialsForProtectionSpace:", nil),
        ("defaultCredentialForProtectionSpace:", nil),
        ("setCredential:forProtectionSpace:", nothing),
        ("setDefaultCredential:forProtectionSpace:", nothing),
        ("removeCredential:forProtectionSpace:", nothing),
    ] {
        objc::add_method(storage, sel, f);
    }
}

/// A class method that makes an autoreleased instance and stores its
/// arguments, from `x2` on, as the named properties (objects, or scalars
/// for names starting with `#`).
macro_rules! factory {
    ($cls:expr, $sel:expr, [$($name:expr),*]) => {
        objc::add_class_method($cls, $sel, |m| {
            let obj = objc::autorelease(objc::create_instance(m.x(0)));
            let names: &[&str] = &[$($name),*];
            let args: Vec<u64> = (0..names.len()).map(|i| m.x(2 + i)).collect();
            for (n, v) in names.iter().zip(args) {
                match n.strip_prefix('#') {
                    Some(n) => props::set_raw(obj, n, v),
                    None => props::set_object(m, obj, n, v)?,
                }
            }
            ret(m, obj)
        });
    };
}

/// UserNotifications with no permission yet: authorization is never
/// granted, requests are accepted and never delivered.
fn setup_notifications() {
    let (Some(center), Some(settings)) = (
        class("UNUserNotificationCenter"),
        class("UNNotificationSettings"),
    ) else {
        return;
    };
    props::objects(center, &["delegate"]);
    objc::add_class_method(center, "currentNotificationCenter", shared);
    // Everything not determined (0) or not supported (0).
    props::scalars(
        settings,
        &[
            ("authorizationStatus", 0),
            ("soundSetting", 0),
            ("badgeSetting", 0),
            ("alertSetting", 0),
            ("notificationCenterSetting", 0),
            ("lockScreenSetting", 0),
            ("carPlaySetting", 0),
            ("alertStyle", 0),
            ("showPreviewsSetting", 0),
            ("criticalAlertSetting", 0),
            ("providesAppNotificationSettings", 0),
            ("announcementSetting", 0),
            ("timeSensitiveSetting", 0),
            ("scheduledDeliverySetting", 0),
            ("directMessagesSetting", 0),
        ],
    );
    for (sel, f) in [
        (
            "getNotificationSettingsWithCompletionHandler:",
            (|m: &mut dyn Machine| {
                let cls = class("UNNotificationSettings").unwrap_or(0);
                let s = objc::autorelease(objc::create_instance(cls));
                complete(m, 2, &[s])
            }) as HostFn,
        ),
        ("requestAuthorizationWithOptions:completionHandler:", |m| {
            complete(m, 3, &[0, 0])
        }),
        ("setNotificationCategories:", nothing),
        ("getNotificationCategoriesWithCompletionHandler:", |m| {
            let set = foundation::collections::set(&[]);
            complete(m, 2, &[set])
        }),
        ("addNotificationRequest:withCompletionHandler:", |m| complete(m, 3, &[0])),
        ("getPendingNotificationRequestsWithCompletionHandler:", |m| {
            let empty = foundation::empty_array();
            complete(m, 2, &[empty])
        }),
        ("getDeliveredNotificationsWithCompletionHandler:", |m| {
            let empty = foundation::empty_array();
            complete(m, 2, &[empty])
        }),
        ("removePendingNotificationRequestsWithIdentifiers:", nothing),
        ("removeDeliveredNotificationsWithIdentifiers:", nothing),
        ("removeAllPendingNotificationRequests", nothing),
        ("removeAllDeliveredNotifications", nothing),
        ("setBadgeCount:withCompletionHandler:", |m| complete(m, 3, &[0])),
        ("supportsContentExtensions", no),
    ] {
        objc::add_method(center, sel, f);
    }

    if let Some(c) = class("UNNotificationContent") {
        props::copies(
            c,
            &[
                "title",
                "subtitle",
                "body",
                "userInfo",
                "categoryIdentifier",
                "threadIdentifier",
                "targetContentIdentifier",
                "attachments",
                "launchImageName",
                "summaryArgument",
            ],
        );
        props::objects(c, &["badge", "sound"]);
        props::scalars(c, &[("interruptionLevel", 1), ("relevanceScore", 0)]);
        objc::add_method(c, "copyWithZone:", |m| {
            let src = m.x(0);
            let cls = class("UNNotificationContent").unwrap_or(objc::isa(src));
            let copy = objc::create_instance(cls);
            props::copy_all(src, copy);
            ret(m, copy)
        });
        objc::add_method(c, "mutableCopyWithZone:", |m| {
            let src = m.x(0);
            let cls = class("UNMutableNotificationContent").unwrap_or(objc::isa(src));
            let copy = objc::create_instance(cls);
            props::copy_all(src, copy);
            ret(m, copy)
        });
    }
    if let Some(c) = class("UNNotificationSound") {
        props::copies(c, &["name"]);
        objc::add_class_method(c, "defaultSound", shared);
        objc::add_class_method(c, "defaultCriticalSound", shared);
        factory!(c, "soundNamed:", ["name"]);
    }
    if let Some(c) = class("UNNotificationRequest") {
        props::copies(c, &["identifier", "content"]);
        props::objects(c, &["trigger"]);
        factory!(c, "requestWithIdentifier:content:trigger:", ["identifier", "content", "trigger"]);
    }
    if let Some(c) = class("UNNotificationTrigger") {
        props::scalars(c, &[("repeats", 0)]);
    }
    if let Some(c) = class("UNTimeIntervalNotificationTrigger") {
        props::doubles(c, &[("timeInterval", 0.0)]);
        objc::add_class_method(c, "triggerWithTimeInterval:repeats:", |m| {
            let obj = objc::autorelease(objc::create_instance(m.x(0)));
            props::set_raw(obj, "timeInterval", m.d(0).to_bits());
            props::set_raw(obj, "repeats", m.x(2) & 0xff);
            ret(m, obj)
        });
        objc::add_method(c, "nextTriggerDate", nil);
    }
    if let Some(c) = class("UNCalendarNotificationTrigger") {
        props::copies(c, &["dateComponents"]);
        factory!(c, "triggerWithDateMatchingComponents:repeats:", ["dateComponents", "#repeats"]);
        objc::add_method(c, "nextTriggerDate", nil);
    }
    if let Some(c) = class("UNNotificationAction") {
        props::copies(c, &["identifier", "title"]);
        props::scalars(c, &[("options", 0)]);
        props::objects(c, &["icon"]);
        factory!(c, "actionWithIdentifier:title:options:", ["identifier", "title", "#options"]);
        factory!(
            c,
            "actionWithIdentifier:title:options:icon:",
            ["identifier", "title", "#options", "icon"]
        );
    }
    if let Some(c) = class("UNNotificationCategory") {
        props::copies(
            c,
            &[
                "identifier",
                "actions",
                "intentIdentifiers",
                "hiddenPreviewsBodyPlaceholder",
                "categorySummaryFormat",
            ],
        );
        props::scalars(c, &[("options", 0)]);
        factory!(
            c,
            "categoryWithIdentifier:actions:intentIdentifiers:options:",
            ["identifier", "actions", "intentIdentifiers", "#options"]
        );
        factory!(
            c,
            "categoryWithIdentifier:actions:intentIdentifiers:hiddenPreviewsBodyPlaceholder:options:",
            ["identifier", "actions", "intentIdentifiers", "hiddenPreviewsBodyPlaceholder", "#options"]
        );
    }
}
