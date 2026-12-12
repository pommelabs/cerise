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
    setup_measurements();
    setup_file_coordination();
    setup_pdf();
    setup_screenshot_service();
    setup_appearance();
    setup_notifications();
    setup_spotlight();
    setup_byte_count();
    setup_bonjour();
    setup_media_player();
    setup_date_components_formatter();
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

    // CoreLocation: location services are off, so the app is never
    // authorized and updates never arrive.
    methods(
        "CLLocationManager",
        &[
            ("locationServicesEnabled", no),
            ("headingAvailable", no),
            ("significantLocationChangeMonitoringAvailable", no),
            // kCLAuthorizationStatusDenied.
            ("authorizationStatus", |m| ret(m, 2)),
        ],
        &[
            ("authorizationStatus", |m| ret(m, 2)),
            ("location", nil),
            ("heading", nil),
            ("requestWhenInUseAuthorization", nothing),
            ("requestAlwaysAuthorization", nothing),
            ("startUpdatingLocation", nothing),
            ("stopUpdatingLocation", nothing),
            ("requestLocation", nothing),
            ("startUpdatingHeading", nothing),
            ("stopUpdatingHeading", nothing),
            ("dismissHeadingCalibrationDisplay", nothing),
            ("startMonitoringSignificantLocationChanges", nothing),
            ("stopMonitoringSignificantLocationChanges", nothing),
        ],
    );
    if let Some(c) = class("CLLocationManager") {
        props::objects(c, &["delegate"]);
        props::copies(c, &["purpose"]);
        props::doubles(
            c,
            &[
                ("distanceFilter", -1.0),
                ("desiredAccuracy", -1.0),
                ("headingFilter", 1.0),
            ],
        );
        props::scalars(
            c,
            &[
                ("activityType", 1),
                ("pausesLocationUpdatesAutomatically", 1),
                ("allowsBackgroundLocationUpdates", 0),
                ("showsBackgroundLocationIndicator", 0),
                ("headingOrientation", 1),
            ],
        );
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

    // GameController: no game controller, hardware keyboard or mouse.
    methods(
        "GCController",
        &[
            ("controllers", |m| ret(m, foundation::empty_array())),
            ("current", nil),
            (
                "startWirelessControllerDiscoveryWithCompletionHandler:",
                |m| {
                    // Discovery finds nothing and ends at once.
                    complete(m, 2, &[])
                },
            ),
            ("stopWirelessControllerDiscovery", nothing),
            ("shouldMonitorBackgroundEvents", |m| ret_bool(m, false)),
            ("setShouldMonitorBackgroundEvents:", nothing),
        ],
        &[],
    );
    methods("GCKeyboard", &[("coalescedKeyboard", nil)], &[]);
    methods(
        "GCMouse",
        &[
            ("current", nil),
            ("mice", |m| ret(m, foundation::empty_array())),
        ],
        &[],
    );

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
            ("setCategory:mode:error:", |m| {
                no_error(m, 4);
                ret_bool(m, true)
            }),
            // VLC's audio player sets its route sharing policy too.
            ("setCategory:mode:routeSharingPolicy:options:error:", |m| {
                no_error(m, 6);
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
            // The built-in speaker, the route with nothing plugged in.
            ("currentRoute", |m| {
                let port_cls = class("AVAudioSessionPortDescription").unwrap_or(0);
                let port = objc::send(m, port_cls, "new", &[])?;
                // The constant's value: constants.rs names it after itself.
                props::set_raw(
                    port,
                    "portType",
                    foundation::static_string("AVAudioSessionPortBuiltInSpeaker"),
                );
                props::set_raw(port, "portName", foundation::static_string("Speaker"));
                props::set_raw(port, "UID", foundation::static_string("Speaker"));
                let route_cls = class("AVAudioSessionRouteDescription").unwrap_or(0);
                let route = objc::send(m, route_cls, "new", &[])?;
                let outputs = foundation::array(&[port]);
                props::set_object(m, route, "outputs", outputs)?;
                props::set_object(m, route, "inputs", foundation::array(&[]))?;
                objc::release(m, port)?;
                ret(m, objc::autorelease(route))
            }),
            ("mode", |m| {
                ret(m, foundation::string("AVAudioSessionModeDefault"))
            }),
            ("sampleRate", |m| {
                m.set_d(0, 48000.0);
                Ok(())
            }),
            ("preferredSampleRate", |m| {
                m.set_d(0, 0.0);
                Ok(())
            }),
            ("outputLatency", |m| {
                m.set_d(0, 0.01);
                Ok(())
            }),
            ("IOBufferDuration", |m| {
                m.set_d(0, 0.02);
                Ok(())
            }),
            ("outputNumberOfChannels", |m| ret(m, 2)),
            ("maximumOutputNumberOfChannels", |m| ret(m, 2)),
            ("routeSharingPolicy", |m| ret(m, 0)),
            ("setPreferredSampleRate:error:", |m| {
                no_error(m, 2);
                ret_bool(m, true)
            }),
            ("setPreferredIOBufferDuration:error:", |m| {
                no_error(m, 2);
                ret_bool(m, true)
            }),
            ("setPreferredOutputNumberOfChannels:error:", |m| {
                no_error(m, 3);
                ret_bool(m, true)
            }),
            ("setSupportsMultichannelContent:error:", |m| {
                no_error(m, 3);
                ret_bool(m, true)
            }),
            ("requestRecordPermission:", |m| complete(m, 2, &[0])),
        ],
    );

    // Bonjour TXT records: `+[NSNetService dataFromTXTRecordDictionary:]`
    // packs each entry as a length byte then `key=value`, and
    // `dictionaryFromTXTRecordData:` reads them back, values as NSData.
    if let Some(c) = class("NSNetService") {
        objc::add_class_method(c, "dataFromTXTRecordDictionary:", |m| {
            let mut out = Vec::new();
            for (k, v) in foundation::collections::entries(m.x(2)) {
                let key = foundation::string_value(k).unwrap_or_default();
                let value = match foundation::string_value(v) {
                    Some(s) => s.into_bytes(),
                    None => foundation::data::bytes(m, v)?,
                };
                let mut entry = key.into_bytes();
                entry.push(b'=');
                entry.extend(value);
                entry.truncate(255);
                out.push(entry.len() as u8);
                out.extend(entry);
            }
            ret(m, objc::autorelease(foundation::data::new_data(&out)))
        });
        objc::add_class_method(c, "dictionaryFromTXTRecordData:", |m| {
            let obj = m.x(2);
            let bytes = foundation::data::bytes(m, obj)?;
            let mut entries = Vec::new();
            let mut i = 0;
            while i < bytes.len() {
                let n = bytes[i] as usize;
                let entry = &bytes[i + 1..(i + 1 + n).min(bytes.len())];
                i += 1 + n;
                let (k, v) = match entry.iter().position(|&b| b == b'=') {
                    Some(e) => (&entry[..e], &entry[e + 1..]),
                    None => (entry, &[][..]),
                };
                let key = foundation::string(&String::from_utf8_lossy(k));
                entries.push((key, foundation::data::new_data(v)));
            }
            let d = foundation::collections::dictionary(m, &entries)?;
            ret(m, d)
        });
    }
    // Scene geometry requests: the preferences are kept; the scene stays
    // as it is (pomme shows one portrait screen), so requests succeed
    // without calling their error handler.
    if let Some(c) = class("UIWindowSceneGeometryPreferencesIOS") {
        props::scalars(c, &[("interfaceOrientations", 0)]);
        objc::add_method(c, "initWithInterfaceOrientations:", |m| {
            let (obj, o) = (m.x(0), m.x(2));
            let base = class("NSObject").unwrap_or(0);
            let obj = objc::send_super(m, obj, base, "init", &[], &[])?;
            props::set_raw(obj, "interfaceOrientations", o);
            ret(m, obj)
        });
    }
    if let Some(c) = class("UIWindowScene") {
        objc::add_method(
            c,
            "requestGeometryUpdateWithPreferences:errorHandler:",
            |_| Ok(()),
        );
    }
    // AVKit's AirPlay route button: kept settings; it draws nothing here
    // (there is nowhere to route to).
    if let Some(c) = class("AVRoutePickerView") {
        props::objects(c, &["activeTintColor", "customRoutingController"]);
        props::scalars(
            c,
            &[
                ("delegate", 0),
                ("prioritizesVideoDevices", 0),
                ("routePickerButtonStyle", 0),
            ],
        );
    }
    for (name, objects) in [
        (
            "AVAudioSessionPortDescription",
            &["portType", "portName", "UID", "channels", "dataSources"][..],
        ),
        ("AVAudioSessionRouteDescription", &["inputs", "outputs"][..]),
    ] {
        if let Some(c) = class(name) {
            props::objects(c, objects);
        }
    }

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
            "iconWithContact:",
        ] {
            objc::add_class_method(c, sel, |m| {
                let (cls, arg) = (m.x(0), m.x(2));
                let obj = objc::autorelease(objc::create_instance(cls));
                props::set_object(m, obj, "name", arg)?;
                ret(m, obj)
            });
        }
        // The argument is a UIApplicationShortcutIconType, not an object.
        objc::add_class_method(c, "iconWithType:", |m| {
            let (cls, ty) = (m.x(0), m.x(2));
            let obj = objc::autorelease(objc::create_instance(cls));
            props::set_raw(obj, "iconType", ty);
            ret(m, obj)
        });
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
        (
            "allCredentials",
            (|m: &mut dyn Machine| {
                let d = foundation::empty_dictionary();
                ret(m, d)
            }) as HostFn,
        ),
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
        ("addNotificationRequest:withCompletionHandler:", |m| {
            complete(m, 3, &[0])
        }),
        (
            "getPendingNotificationRequestsWithCompletionHandler:",
            |m| {
                let empty = foundation::empty_array();
                complete(m, 2, &[empty])
            },
        ),
        ("getDeliveredNotificationsWithCompletionHandler:", |m| {
            let empty = foundation::empty_array();
            complete(m, 2, &[empty])
        }),
        ("removePendingNotificationRequestsWithIdentifiers:", nothing),
        ("removeDeliveredNotificationsWithIdentifiers:", nothing),
        ("removeAllPendingNotificationRequests", nothing),
        ("removeAllDeliveredNotifications", nothing),
        ("setBadgeCount:withCompletionHandler:", |m| {
            complete(m, 3, &[0])
        }),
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
        factory!(
            c,
            "requestWithIdentifier:content:trigger:",
            ["identifier", "content", "trigger"]
        );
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
        factory!(
            c,
            "triggerWithDateMatchingComponents:repeats:",
            ["dateComponents", "#repeats"]
        );
        objc::add_method(c, "nextTriggerDate", nil);
    }
    if let Some(c) = class("UNNotificationAction") {
        props::copies(c, &["identifier", "title"]);
        props::scalars(c, &[("options", 0)]);
        props::objects(c, &["icon"]);
        factory!(
            c,
            "actionWithIdentifier:title:options:",
            ["identifier", "title", "#options"]
        );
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

/// Foundation measurements: units keep their symbol, measurements their
/// value and unit, and NSMeasurementFormatter writes "value symbol" as the
/// "en_US_POSIX" locale with the provided unit would.
fn setup_measurements() {
    if let Some(c) = class("NSUnit") {
        props::copies(c, &["symbol"]);
        objc::add_method(c, "initWithSymbol:", |m| {
            let (obj, symbol) = (m.x(0), m.x(2));
            props::set_object(m, obj, "symbol", symbol)?;
            ret(m, obj)
        });
    }
    if let Some(c) = class("NSDimension") {
        props::objects(c, &["converter"]);
        objc::add_method(c, "initWithSymbol:converter:", |m| {
            let (obj, symbol, converter) = (m.x(0), m.x(2), m.x(3));
            props::set_object(m, obj, "symbol", symbol)?;
            props::set_object(m, obj, "converter", converter)?;
            ret(m, obj)
        });
    }
    if let Some(c) = class("NSMeasurement") {
        props::objects(c, &["unit"]);
        props::doubles(c, &[("doubleValue", 0.0)]);
        objc::add_method(c, "initWithDoubleValue:unit:", |m| {
            let (obj, value, unit) = (m.x(0), m.d(0), m.x(2));
            props::set_raw(obj, "doubleValue", value.to_bits());
            props::set_object(m, obj, "unit", unit)?;
            ret(m, obj)
        });
    }
    if let Some(c) = class("NSMeasurementFormatter") {
        props::objects(c, &["locale", "numberFormatter"]);
        props::scalars(c, &[("unitOptions", 0), ("unitStyle", 2)]);
        fn symbol(unit: Id) -> String {
            let s = props::get(unit, "symbol");
            foundation::string_value(s).unwrap_or_default()
        }
        fn number(v: f64) -> String {
            if v.fract() == 0.0 && v.abs() < 1e15 {
                format!("{}", v as i64)
            } else {
                let s = format!("{v:.3}");
                s.trim_end_matches('0').trim_end_matches('.').to_string()
            }
        }
        objc::add_method(c, "stringFromMeasurement:", |m| {
            let meas = m.x(2);
            if meas == 0 {
                return ret(m, foundation::string(""));
            }
            let v = props::get_f64(meas, "doubleValue");
            let unit = props::get(meas, "unit");
            let text = format!("{} {}", number(v), symbol(unit));
            ret(m, foundation::string(text.trim_end()))
        });
        objc::add_method(c, "stringFromUnit:", |m| {
            let unit = m.x(2);
            ret(m, foundation::string(&symbol(unit)))
        });
        objc::add_method(c, "stringForObjectValue:", |m| {
            let (obj, value) = (m.x(0), m.x(2));
            let s = objc::send(m, obj, "stringFromMeasurement:", &[value])?;
            ret(m, s)
        });
    }
}

/// NSFileCoordinator: no other process shares the app's files, so each
/// coordinated read or write runs its accessor at once, with the URLs as
/// given. Presenters are kept but never told of changes.
fn setup_file_coordination() {
    let Some(c) = class("NSFileCoordinator") else {
        return;
    };
    crate::process_local! {
        static PRESENTERS: std::sync::Mutex<Vec<Id>> = std::sync::Mutex::new(Vec::new());
    }
    props::objects(c, &["filePresenter"]);
    props::copies(c, &["purposeIdentifier"]);
    objc::add_method(c, "initWithFilePresenter:", |m| {
        let (obj, presenter) = (m.x(0), m.x(2));
        props::set_object(m, obj, "filePresenter", presenter)?;
        ret(m, obj)
    });
    objc::add_method(c, "cancel", nothing);
    // (url, options, error, accessor): accessor(url).
    for sel in [
        "coordinateReadingItemAtURL:options:error:byAccessor:",
        "coordinateWritingItemAtURL:options:error:byAccessor:",
    ] {
        objc::add_method(c, sel, |m| {
            let (url, block) = (m.x(2), m.x(5));
            no_error(m, 4);
            if block != 0 {
                crate::blocks::invoke(m, block, &[url])?;
            }
            Ok(())
        });
    }
    // (url1, options1, url2, options2, error, accessor): accessor(url1, url2).
    for sel in [
        "coordinateReadingItemAtURL:options:writingItemAtURL:options:error:byAccessor:",
        "coordinateWritingItemAtURL:options:writingItemAtURL:options:error:byAccessor:",
    ] {
        objc::add_method(c, sel, |m| {
            let (a, b, block) = (m.x(2), m.x(4), m.x(7));
            no_error(m, 6);
            if block != 0 {
                crate::blocks::invoke(m, block, &[a, b])?;
            }
            Ok(())
        });
    }
    // coordinateAccessWithIntents:queue:byAccessor: calls back with no error.
    objc::add_method(c, "coordinateAccessWithIntents:queue:byAccessor:", |m| {
        complete(m, 4, &[0])
    });
    objc::add_method(c, "itemAtURL:didMoveToURL:", nothing);
    objc::add_method(c, "itemAtURL:willMoveToURL:", nothing);
    objc::add_class_method(c, "addFilePresenter:", |m| {
        let p = objc::retain(m.x(2));
        PRESENTERS.with(|v| v.lock().unwrap().push(p));
        Ok(())
    });
    objc::add_class_method(c, "removeFilePresenter:", |m| {
        let p = m.x(2);
        let found = PRESENTERS.with(|v| {
            let mut v = v.lock().unwrap();
            v.iter().position(|&x| x == p).map(|i| v.remove(i))
        });
        if let Some(p) = found {
            objc::release(m, p)?;
        }
        Ok(())
    });
    objc::add_class_method(c, "filePresenters", |m| {
        let items = PRESENTERS.with(|v| v.lock().unwrap().clone());
        let array = crate::foundation::collections::array(&items);
        ret(m, array)
    });
}

/// The number of pages a PDF's bytes declare: its `/Type /Page` objects
/// (not `/Pages` tree nodes). Nil-worthy data has no "%PDF-" header.
fn pdf_page_count(bytes: &[u8]) -> Option<u64> {
    if !bytes.starts_with(b"%PDF-") {
        return None;
    }
    let mut count = 0;
    let mut i = 0;
    while let Some(at) = bytes[i..].windows(5).position(|w| w == b"/Type") {
        let mut j = i + at + 5;
        while j < bytes.len() && matches!(bytes[j], b' ' | b'\r' | b'\n' | b'\t') {
            j += 1;
        }
        if bytes[j..].starts_with(b"/Page") && !bytes[j..].starts_with(b"/Pages") {
            count += 1;
        }
        i = j;
    }
    Some(count)
}

/// The parsed document behind a PDFDocument, read from its bytes.
fn pdf_document(
    m: &mut dyn Machine,
    doc: Id,
) -> Result<Option<crate::coregraphics::pdf::Document>> {
    let data = props::get(doc, "dataRepresentation");
    if data == 0 {
        return Ok(None);
    }
    let bytes = crate::foundation::data::bytes(m, data)?;
    Ok(crate::coregraphics::pdf::Document::parse(&bytes))
}

/// PDFKit's PDFPage: a page of its document, whose boxes it reports and
/// which it draws into a Core Graphics context.
fn setup_pdf_page() {
    let Some(c) = class("PDFPage") else {
        return;
    };
    // The document owns its pages; a page points back without retaining.
    props::scalars(
        c,
        &[
            ("document", 0),
            ("_index", 0),
            ("rotation", 0),
            ("displaysAnnotations", 1),
        ],
    );
    objc::add_method(c, "init", this);
    objc::add_method(c, "pageRef", nil);
    objc::add_method(c, "annotations", |m| {
        let cls = class("NSArray").unwrap_or(0);
        let a = objc::send(m, cls, "array", &[])?;
        ret(m, a)
    });
    objc::add_method(c, "label", |m| {
        let i = props::get(m.x(0), "_index");
        ret(m, foundation::string(&(i + 1).to_string()))
    });
    // `-boundsForBox:`: the box in the page's own space.
    objc::add_method(c, "boundsForBox:", |m| {
        let (obj, which) = (m.x(0), m.x(2));
        let doc = props::get(obj, "document");
        let r = pdf_document(m, doc)?
            .and_then(|d| d.page_box(props::get(obj, "_index") as usize, which))
            .unwrap_or_default();
        crate::uikit::ret_rect(m, r)
    });
    fn draw(m: &mut dyn Machine, page: Id, which: u64, ctx: Id) -> Result<()> {
        if ctx == 0 {
            return Ok(());
        }
        let doc = props::get(page, "document");
        let Some(d) = pdf_document(m, doc)? else {
            return Ok(());
        };
        let index = props::get(page, "_index") as usize;
        let Some(b) = d.page_box(index, which) else {
            return Ok(());
        };
        use crate::coregraphics::pdf::Sink;
        let mut sink = crate::coregraphics::context::PdfSink(ctx);
        // The box's origin at the context's origin, clipped to the box.
        sink.save();
        sink.concat(crate::coregraphics::path::Affine([
            1.0, 0.0, 0.0, 1.0, -b.x, -b.y,
        ]));
        let (x, y, w, h) = (b.x, b.y, b.width, b.height);
        use crate::graphics::{PathEl, Point};
        sink.clip(
            vec![
                PathEl::MoveTo(Point { x, y }),
                PathEl::LineTo(Point { x: x + w, y }),
                PathEl::LineTo(Point { x: x + w, y: y + h }),
                PathEl::LineTo(Point { x, y: y + h }),
                PathEl::Close,
            ],
            false,
        );
        d.draw_page(index, &mut sink);
        sink.restore();
        Ok(())
    }
    objc::add_method(c, "drawWithBox:toContext:", |m| {
        let (obj, which, ctx) = (m.x(0), m.x(2), m.x(3));
        draw(m, obj, which, ctx)
    });
    objc::add_method(c, "drawWithBox:", |m| {
        let (obj, which) = (m.x(0), m.x(2));
        let ctx = crate::coregraphics::context::current();
        draw(m, obj, which, ctx)
    });
}

/// PDFKit's PDFDocument: whether data is a PDF, its page count, bytes and
/// URL, and its pages.
fn setup_pdf() {
    setup_pdf_page();
    let Some(c) = class("PDFDocument") else {
        return;
    };
    props::objects(c, &["documentURL", "dataRepresentation", "delegate"]);
    props::scalars(c, &[("pageCount", 0), ("isLocked", 0), ("isEncrypted", 0)]);
    props::copies(c, &["documentAttributes"]);
    fn init(m: &mut dyn Machine, obj: Id, data: Id, url: Id) -> Result<()> {
        let bytes = crate::foundation::data::bytes(m, data)?;
        let Some(pages) = pdf_page_count(&bytes) else {
            objc::release(m, obj)?;
            return ret(m, 0);
        };
        props::set_object(m, obj, "dataRepresentation", data)?;
        props::set_object(m, obj, "documentURL", url)?;
        props::set_raw(obj, "pageCount", pages);
        ret(m, obj)
    }
    objc::add_method(c, "initWithData:", |m| {
        let (obj, data) = (m.x(0), m.x(2));
        if data == 0 {
            objc::release(m, obj)?;
            return ret(m, 0);
        }
        init(m, obj, data, 0)
    });
    objc::add_method(c, "initWithURL:", |m| {
        let (obj, url) = (m.x(0), m.x(2));
        let data_class = class("NSData").unwrap_or(0);
        let data = if url != 0 {
            objc::send(m, data_class, "dataWithContentsOfURL:", &[url])?
        } else {
            0
        };
        if data == 0 {
            objc::release(m, obj)?;
            return ret(m, 0);
        }
        init(m, obj, data, url)
    });
    objc::add_method(c, "init", this);
    objc::add_method(c, "unlockWithPassword:", no);
    // The same page object each time, owned by the document.
    objc::add_method(c, "pageAtIndex:", |m| {
        let (obj, i) = (m.x(0), m.x(2));
        if i >= props::get(obj, "pageCount") {
            return ret(m, 0);
        }
        let key = format!("_page.{i}");
        let existing = props::get(obj, &key);
        if existing != 0 {
            return ret(m, existing);
        }
        let Some(cls) = class("PDFPage") else {
            return ret(m, 0);
        };
        let page = objc::create_instance(cls);
        props::set_raw(page, "document", obj);
        props::set_raw(page, "_index", i);
        props::set_raw(obj, &key, page);
        ret(m, page)
    });
    objc::add_method(c, "indexForPage:", |m| {
        let (obj, page) = (m.x(0), m.x(2));
        let i = if page != 0 && props::get(page, "document") == obj {
            props::get(page, "_index")
        } else {
            u64::MAX
        };
        ret(m, i)
    });
    objc::add_method(c, "string", nil);
    objc::add_method(c, "writeToURL:", |m| {
        let (obj, url) = (m.x(0), m.x(2));
        let data = props::get(obj, "dataRepresentation");
        if data == 0 {
            return ret_bool(m, false);
        }
        let ok = objc::send(m, data, "writeToURL:atomically:", &[url, 1])?;
        ret(m, ok & 0xff)
    });
}

/// UIScreenshotService: each window scene has one, whose delegate is asked
/// for full-page PDFs when the user takes a screenshot (which never
/// happens here).
fn setup_screenshot_service() {
    let (Some(service), Some(scene)) = (class("UIScreenshotService"), class("UIWindowScene"))
    else {
        return;
    };
    props::scalars(service, &[("delegate", 0), ("windowScene", 0)]);
    props::objects(scene, &["_screenshotService"]);
    objc::add_method(scene, "screenshotService", |m| {
        let obj = m.x(0);
        let existing = props::get(obj, "_screenshotService");
        if existing != 0 {
            return ret(m, existing);
        }
        let Some(cls) = class("UIScreenshotService") else {
            return ret(m, 0);
        };
        let s = objc::create_instance(cls);
        props::set_raw(s, "windowScene", obj);
        props::set_object(m, obj, "_screenshotService", s)?;
        objc::release(m, s)?;
        ret(m, s)
    });
}

/// How a recorded appearance setter takes its value.
#[derive(Clone, Copy, PartialEq)]
enum AppearanceArg {
    Object,
    Int,
}

/// The appearance setters that are recorded and applied, with how each
/// takes its value. Other customizations are accepted and ignored (iOS
/// 26's glass tab bar, for one, draws unselected items in the label
/// colour whatever `unselectedItemTintColor` says).
const APPEARANCE_SETTERS: &[(&str, AppearanceArg)] = &[
    ("setPrefersLargeTitles:", AppearanceArg::Int),
    ("setTintColor:", AppearanceArg::Object),
    ("setBarTintColor:", AppearanceArg::Object),
    ("setTitleTextAttributes:", AppearanceArg::Object),
    ("setLargeTitleTextAttributes:", AppearanceArg::Object),
    ("setOnTintColor:", AppearanceArg::Object),
    ("setThumbTintColor:", AppearanceArg::Object),
    ("setPageIndicatorTintColor:", AppearanceArg::Object),
    ("setCurrentPageIndicatorTintColor:", AppearanceArg::Object),
    ("setSeparatorColor:", AppearanceArg::Object),
    ("setSectionIndexColor:", AppearanceArg::Object),
    ("setKeyboardAppearance:", AppearanceArg::Int),
];

crate::process_local! {
    /// Each class's recorded appearance: setter, how it takes its value,
    /// and the value (an object retained for good).
    static APPEARANCE: std::sync::Mutex<
        std::collections::HashMap<Class, Vec<(&'static str, AppearanceArg, u64)>>,
    > = std::sync::Mutex::new(std::collections::HashMap::new());
}

/// Gives a new view the appearance recorded for its class and its
/// superclasses, superclasses first, as `+appearance` customizes every
/// instance. Applied as the view is made, so what the app sets on it
/// afterwards stands (VLC's library turns large titles off for its tabs
/// after turning them on for every navigation bar).
pub(crate) fn apply_appearance(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let mut chain = Vec::new();
    let mut cls = objc::isa(obj);
    while cls != 0 {
        chain.push(cls);
        cls = objc::superclass(cls);
    }
    let calls: Vec<_> = APPEARANCE.with(|a| {
        let a = a.lock().unwrap();
        if a.is_empty() {
            return Vec::new();
        }
        chain
            .iter()
            .rev()
            .filter_map(|c| a.get(c))
            .flatten()
            .copied()
            .collect()
    });
    for (sel, _, value) in calls {
        objc::send(m, obj, sel, &[value])?;
    }
    Ok(())
}

/// A recorded setter sent to a class's appearance proxy: keeps its value
/// for the views of that class made afterwards.
fn record_appearance(m: &mut dyn Machine) -> Result<()> {
    let (obj, sel, v) = (m.x(0), m.x(1), m.x(2));
    let target = props::get(obj, "_appearanceClass");
    let name = objc::sel_name(sel);
    let Some(&(setter, arg)) = APPEARANCE_SETTERS.iter().find(|(s, _)| *s == name) else {
        return Ok(());
    };
    if target == 0 {
        return Ok(());
    }
    let v = match arg {
        AppearanceArg::Object => objc::retain(v),
        // A BOOL or enum: only its low 32 bits are the argument.
        AppearanceArg::Int => v & 0xffff_ffff,
    };
    APPEARANCE.with(|a| {
        let mut a = a.lock().unwrap();
        let list = a.entry(target).or_default();
        list.retain(|(s, _, _)| *s != setter);
        list.push((setter, arg, v));
    });
    Ok(())
}

/// UIAppearance: `+appearance` returns a proxy for the class that records
/// the setters in APPEARANCE_SETTERS, given to each view made afterwards.
/// The contained-in and trait-collection forms, and other messages, are
/// accepted and ignored.
fn setup_appearance() {
    use crate::foundation::nsobject;
    let proxy = objc::define_class("_UIAppearance", Some(nsobject()), true);
    // Any message the proxy doesn't know gets a method: a recorded setter
    // records its value for the proxy's class; anything else is ignored
    // and returns nil (zero).
    objc::add_class_method(proxy, "resolveInstanceMethod:", |m| {
        let (cls, sel) = (m.x(0), m.x(2));
        let name = objc::sel_name(sel);
        if APPEARANCE_SETTERS.iter().any(|(s, _)| *s == name) {
            objc::add_method(cls, &name, record_appearance);
        } else {
            objc::add_method(cls, &name, |m| {
                m.set_x(0, 0);
                m.set_d(0, 0.0);
                Ok(())
            });
        }
        ret_bool(m, true)
    });
    fn make_proxy(m: &mut dyn Machine, recording: bool) -> Result<()> {
        crate::process_local! {
            static PROXIES: std::sync::Mutex<std::collections::HashMap<(Class, bool), Id>> =
                std::sync::Mutex::new(std::collections::HashMap::new());
        }
        let cls = m.x(0);
        if let Some(p) = PROXIES.with(|p| p.lock().unwrap().get(&(cls, recording)).copied()) {
            return ret(m, p);
        }
        let Some(proxy_class) = class("_UIAppearance") else {
            return ret(m, 0);
        };
        let p = objc::make_immortal(objc::create_instance(proxy_class));
        if recording {
            props::set_raw(p, "_appearanceClass", cls);
        }
        PROXIES.with(|t| t.lock().unwrap().insert((cls, recording), p));
        ret(m, p)
    }
    let Some(view) = class("UIView") else {
        return;
    };
    objc::add_class_method(view, "appearance", |m| make_proxy(m, true));
    for sel in [
        "appearanceWhenContainedInInstancesOfClasses:",
        "appearanceForTraitCollection:",
        "appearanceForTraitCollection:whenContainedInInstancesOfClasses:",
    ] {
        objc::add_class_method(view, sel, |m| make_proxy(m, false));
    }
    for name in ["UIBarItem", "UIBarButtonItem", "UITabBarItem"] {
        if let Some(c) = class(name) {
            for sel in ["appearance", "appearanceWhenContainedInInstancesOfClasses:"] {
                objc::add_class_method(c, sel, |m| make_proxy(m, false));
            }
        }
    }
}

/// Bonjour (`NSNetServiceBrowser`, `NSNetService`). There is no network
/// discovery here: browsers search and find nothing, services keep what
/// they were made with, and publishing and resolving never complete.
fn setup_bonjour() {
    let (Some(browser), Some(service)) = (class("NSNetServiceBrowser"), class("NSNetService"))
    else {
        return;
    };
    // Delegates are weak, as in Foundation.
    props::scalars(browser, &[("delegate", 0), ("includesPeerToPeer", 0)]);
    methods(
        "NSNetServiceBrowser",
        &[],
        &[
            ("init", this),
            ("searchForServicesOfType:inDomain:", nothing),
            ("searchForBrowsableDomains", nothing),
            ("searchForRegistrationDomains", nothing),
            ("stop", nothing),
            ("scheduleInRunLoop:forMode:", nothing),
            ("removeFromRunLoop:forMode:", nothing),
        ],
    );
    props::copies(service, &["domain", "type", "name", "hostName"]);
    props::objects(service, &["TXTRecordData", "addresses"]);
    props::scalars(
        service,
        &[("delegate", 0), ("port", 0), ("includesPeerToPeer", 0)],
    );
    methods(
        "NSNetService",
        &[],
        &[
            ("initWithDomain:type:name:port:", |m| {
                let (obj, d, t, n, p) = (m.x(0), m.x(2), m.x(3), m.x(4), m.x(5));
                for (k, v) in [("domain", d), ("type", t), ("name", n)] {
                    let c = if v == 0 {
                        0
                    } else {
                        objc::send(m, v, "copy", &[])?
                    };
                    props::set_object(m, obj, k, c)?;
                    objc::release(m, c)?;
                }
                props::set_raw(obj, "port", p & 0xffff_ffff);
                ret(m, obj)
            }),
            ("initWithDomain:type:name:", |m| {
                let (obj, d, t, n) = (m.x(0), m.x(2), m.x(3), m.x(4));
                let o = objc::send(m, obj, "initWithDomain:type:name:port:", &[d, t, n, 0])?;
                ret(m, o)
            }),
            ("setTXTRecordData:", |m| {
                let (obj, d) = (m.x(0), m.x(2));
                props::set_object(m, obj, "TXTRecordData", d)?;
                ret_bool(m, true)
            }),
            ("publish", nothing),
            ("publishWithOptions:", nothing),
            ("resolveWithTimeout:", nothing),
            ("startMonitoring", nothing),
            ("stopMonitoring", nothing),
            ("stop", nothing),
            ("scheduleInRunLoop:forMode:", nothing),
            ("removeFromRunLoop:forMode:", nothing),
        ],
    );
}

/// Core Spotlight. There is no system search here, so each index keeps
/// the items an app gives it, by unique identifier, until the app deletes
/// them; indexing succeeds and completion handlers report no error.
fn setup_spotlight() {
    let (Some(index), Some(attributes), Some(item), Some(person)) = (
        class("CSSearchableIndex"),
        class("CSSearchableItemAttributeSet"),
        class("CSSearchableItem"),
        class("CSPerson"),
    ) else {
        return;
    };

    props::objects(index, &["indexDelegate"]);
    props::copies(index, &["name"]);
    objc::add_class_method(index, "defaultSearchableIndex", shared);
    objc::add_class_method(index, "isIndexingAvailable", yes);
    for (sel, f) in [
        (
            "initWithName:",
            (|m| {
                let (obj, name) = (m.x(0), m.x(2));
                props::set_object(m, obj, "name", name)?;
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithName:protectionClass:", |m| {
            let (obj, name) = (m.x(0), m.x(2));
            props::set_object(m, obj, "name", name)?;
            ret(m, obj)
        }),
        ("indexSearchableItems:completionHandler:", |m| {
            let (obj, items) = (m.x(0), m.x(2));
            for it in foundation::collections::items(items) {
                let id = foundation::string_value(props::get(it, "uniqueIdentifier"))
                    .unwrap_or_default();
                let old = spotlight_items(|t| t.insert((obj, id), objc::retain(it)));
                if let Some(old) = old {
                    objc::release(m, old)?;
                }
            }
            complete(m, 3, &[0])
        }),
        (
            "deleteSearchableItemsWithIdentifiers:completionHandler:",
            |m| {
                let (obj, ids) = (m.x(0), m.x(2));
                let ids: Vec<String> = foundation::collections::items(ids)
                    .into_iter()
                    .filter_map(foundation::string_value)
                    .collect();
                spotlight_delete(m, |(o, id), _| *o == obj && ids.contains(id))?;
                complete(m, 3, &[0])
            },
        ),
        (
            "deleteSearchableItemsWithDomainIdentifiers:completionHandler:",
            |m| {
                let (obj, domains) = (m.x(0), m.x(2));
                let domains: Vec<String> = foundation::collections::items(domains)
                    .into_iter()
                    .filter_map(foundation::string_value)
                    .collect();
                // A domain covers its subdomains: "a.b" is in domain "a".
                spotlight_delete(m, |(o, _), item| {
                    let d = foundation::string_value(props::get(item, "domainIdentifier"))
                        .unwrap_or_default();
                    *o == obj
                        && domains
                            .iter()
                            .any(|p| d == *p || d.starts_with(&format!("{p}.")))
                })?;
                complete(m, 3, &[0])
            },
        ),
        ("deleteAllSearchableItemsWithCompletionHandler:", |m| {
            let obj = m.x(0);
            spotlight_delete(m, |(o, _), _| *o == obj)?;
            complete(m, 2, &[0])
        }),
    ] {
        objc::add_method(index, sel, f);
    }

    props::copies(
        attributes,
        &[
            "contentType",
            "displayName",
            "alternateNames",
            "title",
            "contentDescription",
            "textContent",
            "keywords",
            "authors",
            "authorNames",
            "thumbnailData",
            "thumbnailURL",
            "htmlContentData",
            "contentURL",
            "relatedUniqueIdentifier",
            "domainIdentifier",
            "identifier",
            "path",
            "URL",
            "rankingHint",
            "contentTypeTree",
            // Media attributes (VLC indexes its library with them).
            "album",
            "artist",
            "genre",
            "musicalGenre",
            "codecs",
            "languages",
            "performers",
            "duration",
            "fileSize",
            "audioBitRate",
            "audioChannelCount",
            "audioSampleRate",
            "audioTrackNumber",
            "videoBitRate",
            "pixelHeight",
            "pixelWidth",
            "playCount",
            "deliveryType",
            "local",
            "streamable",
        ],
    );
    props::objects(
        attributes,
        &[
            "lastUsedDate",
            "contentCreationDate",
            "contentModificationDate",
            "metadataModificationDate",
            "addedDate",
            "dueDate",
            "startDate",
            "endDate",
        ],
    );
    objc::add_method(attributes, "initWithItemContentType:", |m| {
        let (obj, kind) = (m.x(0), m.x(2));
        props::set_object(m, obj, "contentType", kind)?;
        ret(m, obj)
    });
    objc::add_method(attributes, "initWithContentType:", |m| {
        let (obj, kind) = (m.x(0), m.x(2));
        let identifier = if kind != 0 {
            objc::send(m, kind, "identifier", &[])?
        } else {
            0
        };
        props::set_object(m, obj, "contentType", identifier)?;
        ret(m, obj)
    });
    objc::add_method(attributes, "copyWithZone:", |m| {
        let obj = m.x(0);
        let copy = objc::create_instance(objc::isa(obj));
        props::copy_all(obj, copy);
        ret(m, copy)
    });

    props::copies(item, &["uniqueIdentifier", "domainIdentifier"]);
    props::objects(item, &["attributeSet", "expirationDate"]);
    props::scalars(item, &[("isUpdate", 0)]);
    objc::add_method(
        item,
        "initWithUniqueIdentifier:domainIdentifier:attributeSet:",
        |m| {
            let (obj, id, domain, set) = (m.x(0), m.x(2), m.x(3), m.x(4));
            // An item made without an identifier gets a unique one.
            let id = if id != 0 {
                id
            } else {
                let uuid = objc::send(m, class("NSUUID").unwrap_or(0), "UUID", &[])?;
                objc::send(m, uuid, "UUIDString", &[])?
            };
            props::set_object(m, obj, "uniqueIdentifier", id)?;
            props::set_object(m, obj, "domainIdentifier", domain)?;
            props::set_object(m, obj, "attributeSet", set)?;
            ret(m, obj)
        },
    );
    objc::add_method(item, "setIsUpdate:", |m| {
        let (obj, v) = (m.x(0), m.x(2));
        props::set_raw(obj, "isUpdate", v & 1);
        Ok(())
    });

    props::copies(
        person,
        &[
            "displayName",
            "handles",
            "handleIdentifier",
            "contactIdentifier",
        ],
    );
    objc::add_method(
        person,
        "initWithDisplayName:handles:handleIdentifier:",
        |m| {
            let (obj, name, handles, kind) = (m.x(0), m.x(2), m.x(3), m.x(4));
            props::set_object(m, obj, "displayName", name)?;
            props::set_object(m, obj, "handles", handles)?;
            props::set_object(m, obj, "handleIdentifier", kind)?;
            ret(m, obj)
        },
    );
}

type SpotlightItems = std::collections::HashMap<(Id, String), Id>;

/// Runs `f` on the items every index holds, keyed by index and identifier.
fn spotlight_items<R>(f: impl FnOnce(&mut SpotlightItems) -> R) -> R {
    crate::process_local! {
        static ITEMS: std::sync::Mutex<SpotlightItems> =
            std::sync::Mutex::new(std::collections::HashMap::new());
    }
    ITEMS.with(|t| f(&mut t.lock().unwrap()))
}

/// Removes, and releases, the indexed items `matches` picks.
fn spotlight_delete(
    m: &mut dyn Machine,
    matches: impl Fn(&(Id, String), Id) -> bool,
) -> Result<()> {
    let gone: Vec<Id> = spotlight_items(|t| {
        let keys: Vec<(Id, String)> = t
            .iter()
            .filter(|(k, &v)| matches(k, v))
            .map(|(k, _)| k.clone())
            .collect();
        keys.into_iter().filter_map(|k| t.remove(&k)).collect()
    });
    for item in gone {
        objc::release(m, item)?;
    }
    Ok(())
}

#[cfg(test)]
mod pdf_tests {
    #[test]
    fn counts_pages_not_page_trees() {
        let pdf = b"%PDF-1.4\n1 0 obj << /Type /Pages /Count 2 >> endobj\n2 0 obj << /Type /Page >> endobj\n3 0 obj <</Type/Page>> endobj";
        assert_eq!(super::pdf_page_count(pdf), Some(2));
        assert_eq!(super::pdf_page_count(b"<html>"), None);
    }
}

/// A byte count as NSByteCountFormatter writes it in English: bytes under
/// a kilobyte, whole kilobytes, then megabytes with one decimal and larger
/// units with two (trailing zeros dropped). File and decimal styles count
/// in thousands, memory and binary styles in 1024s.
fn byte_count_string(count: i64, style: u64) -> String {
    let base = if matches!(style, 2 | 3) {
        1024.0
    } else {
        1000.0
    };
    let n = count.unsigned_abs() as f64;
    let sign = if count < 0 { "-" } else { "" };
    if count == 0 {
        return "Zero KB".into();
    }
    if n < base {
        return format!("{sign}{} byte{}", n, if n == 1.0 { "" } else { "s" });
    }
    let units = ["KB", "MB", "GB", "TB", "PB"];
    let (mut v, mut i) = (n / base, 0);
    while v >= base && i + 1 < units.len() {
        v /= base;
        i += 1;
    }
    let digits = match i {
        0 => 0,
        1 => 1,
        _ => 2,
    };
    let mut text = format!("{v:.digits$}");
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    format!("{sign}{text} {}", units[i])
}

fn setup_byte_count() {
    let Some(cls) = class("NSByteCountFormatter") else {
        return;
    };
    props::scalars(
        cls,
        &[
            ("countStyle", 0),
            ("allowedUnits", 0),
            ("allowsNonnumericFormatting", 1),
            ("includesUnit", 1),
            ("includesCount", 1),
            ("adaptive", 1),
        ],
    );
    objc::add_class_method(cls, "stringFromByteCount:countStyle:", |m| {
        let s = byte_count_string(m.x(2) as i64, m.x(3));
        ret(m, foundation::string(&s))
    });
    objc::add_method(cls, "stringFromByteCount:", |m| {
        let style = props::get(m.x(0), "countStyle");
        let s = byte_count_string(m.x(2) as i64, style);
        ret(m, foundation::string(&s))
    });
    objc::add_method(cls, "stringForObjectValue:", |m| {
        let (obj, v) = (m.x(0), m.x(2));
        let n = objc::send(m, v, "longLongValue", &[])? as i64;
        let style = props::get(obj, "countStyle");
        ret(m, foundation::string(&byte_count_string(n, style)))
    });
}

// ---- NSDateComponentsFormatter --------------------------------------------------

/// `NSCalendarUnit` bits for days, hours, minutes and seconds.
const UNIT_DAY: u64 = 1 << 4;
const UNIT_HOUR: u64 = 1 << 5;
const UNIT_MINUTE: u64 = 1 << 6;
const UNIT_SECOND: u64 = 1 << 7;
/// `NSDateComponentsFormatterZeroFormattingBehaviorPad`.
const ZERO_PAD: u64 = 1 << 16;

/// A duration as `NSDateComponentsFormatter` writes it in English:
/// `units` (NSCalendarUnit bits; days, hours, minutes and seconds count,
/// none meaning all four), `style` (positional, abbreviated, short, full,
/// spell-out, brief), `zero` (the zero formatting behaviour) and at most
/// `max_units` units (0 for no limit).
fn duration_string(secs: f64, units: u64, style: u64, zero: u64, max_units: u64) -> String {
    let units = if units & (UNIT_DAY | UNIT_HOUR | UNIT_MINUTE | UNIT_SECOND) == 0 {
        UNIT_DAY | UNIT_HOUR | UNIT_MINUTE | UNIT_SECOND
    } else {
        units
    };
    let negative = secs < 0.0;
    let mut left = secs.abs().round() as u64;
    // (bit, seconds in one, abbreviated, short, full singular, brief)
    type Unit = (
        u64,
        u64,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
    );
    let all: [Unit; 4] = [
        (UNIT_DAY, 86_400, "d", "day", "day", "d"),
        (UNIT_HOUR, 3_600, "h", "hr", "hour", "hr"),
        (UNIT_MINUTE, 60, "m", "min", "minute", "min"),
        (UNIT_SECOND, 1, "s", "sec", "second", "sec"),
    ];
    let chosen: Vec<_> = all.iter().filter(|u| units & u.0 != 0).collect();
    let mut values: Vec<u64> = Vec::new();
    for (i, u) in chosen.iter().enumerate() {
        if i + 1 == chosen.len() {
            values.push(left / u.1);
        } else {
            values.push(left / u.1);
            left %= u.1;
        }
    }
    let pad = zero & ZERO_PAD != 0;
    let sign = if negative { "-" } else { "" };
    if style == 0 {
        // Positional: leading zero units drop (keeping the last two)
        // unless padded; the first unit isn't zero-filled.
        let mut start = 0;
        if !pad {
            while start + 2 < values.len() && values[start] == 0 {
                start += 1;
            }
        }
        let parts: Vec<String> = values[start..]
            .iter()
            .enumerate()
            .map(|(i, v)| {
                if i == 0 && !pad {
                    v.to_string()
                } else {
                    format!("{v:02}")
                }
            })
            .collect();
        return format!("{sign}{}", parts.join(":"));
    }
    let mut picked: Vec<(u64, &&Unit)> = chosen
        .iter()
        .zip(&values)
        .filter(|(_, &v)| pad || v != 0)
        .map(|(u, &v)| (v, u))
        .collect();
    if picked.is_empty() {
        if let (Some(u), Some(&v)) = (chosen.last(), values.last()) {
            picked.push((v, u));
        }
    }
    if max_units > 0 {
        picked.truncate(max_units as usize);
    }
    let words: Vec<String> = picked
        .iter()
        .map(|(v, u)| match style {
            1 => format!("{v}{}", u.2),
            2 => format!("{v} {}", u.3),
            5 => format!("{v}{}", u.5),
            _ => format!("{v} {}{}", u.4, if *v == 1 { "" } else { "s" }),
        })
        .collect();
    let joined = match style {
        1 | 5 => words.join(" "),
        _ => words.join(", "),
    };
    format!("{sign}{joined}")
}

/// `NSDateComponentsFormatter`, in English: durations from seconds or
/// date components.
fn setup_date_components_formatter() {
    let Some(cls) = class("NSDateComponentsFormatter") else {
        return;
    };
    props::scalars(
        cls,
        &[
            ("allowedUnits", 0),
            ("unitsStyle", 0),
            ("zeroFormattingBehavior", 1),
            ("maximumUnitCount", 0),
            ("allowsFractionalUnits", 0),
            ("collapsesLargestUnit", 0),
            ("includesApproximationPhrase", 0),
            ("includesTimeRemainingPhrase", 0),
            ("formattingContext", 0),
        ],
    );
    props::objects(cls, &["calendar", "referenceDate"]);
    fn format(obj: Id, secs: f64, units: Option<u64>) -> String {
        duration_string(
            secs,
            units.unwrap_or_else(|| props::get(obj, "allowedUnits")),
            props::get(obj, "unitsStyle"),
            props::get(obj, "zeroFormattingBehavior"),
            props::get(obj, "maximumUnitCount"),
        )
    }
    /// The seconds in an NSDateComponents' days, hours, minutes and
    /// seconds, and which of them it sets.
    fn components(m: &mut dyn Machine, c: Id) -> Result<(f64, u64)> {
        const UNDEFINED: i64 = i64::MAX;
        let mut secs = 0.0;
        let mut units = 0;
        for (sel, bit, k) in [
            ("day", UNIT_DAY, 86_400.0),
            ("hour", UNIT_HOUR, 3_600.0),
            ("minute", UNIT_MINUTE, 60.0),
            ("second", UNIT_SECOND, 1.0),
        ] {
            let v = objc::send(m, c, sel, &[])? as i64;
            if v != UNDEFINED {
                secs += v as f64 * k;
                units |= bit;
            }
        }
        Ok((secs, units))
    }
    objc::add_method(cls, "stringFromTimeInterval:", |m| {
        let (obj, t) = (m.x(0), m.d(0));
        let s = format(obj, t, None);
        ret(m, foundation::string(&s))
    });
    objc::add_method(cls, "stringFromDateComponents:", |m| {
        let (obj, c) = (m.x(0), m.x(2));
        if c == 0 {
            return ret(m, 0);
        }
        let (secs, units) = components(m, c)?;
        let allowed = props::get(obj, "allowedUnits");
        let s = format(obj, secs, Some(if allowed != 0 { allowed } else { units }));
        ret(m, foundation::string(&s))
    });
    objc::add_method(cls, "stringForObjectValue:", |m| {
        let (obj, v) = (m.x(0), m.x(2));
        if v == 0 {
            return ret(m, 0);
        }
        objc::send(m, v, "doubleValue", &[])?;
        let t = m.d(0);
        let s = format(obj, t, None);
        ret(m, foundation::string(&s))
    });
    objc::add_class_method(cls, "localizedStringFromDateComponents:unitsStyle:", |m| {
        let (c, style) = (m.x(2), m.x(3));
        if c == 0 {
            return ret(m, 0);
        }
        let (secs, units) = components(m, c)?;
        let s = duration_string(secs, units, style, 1, 0);
        ret(m, foundation::string(&s))
    });
}

#[cfg(test)]
mod duration_tests {
    use super::*;

    #[test]
    fn durations_read_as_in_english() {
        let hms = UNIT_HOUR | UNIT_MINUTE | UNIT_SECOND;
        assert_eq!(
            duration_string(63.0, UNIT_MINUTE | UNIT_SECOND, 0, ZERO_PAD, 0),
            "01:03"
        );
        assert_eq!(duration_string(3723.0, hms, 0, 1, 0), "1:02:03");
        assert_eq!(duration_string(63.0, hms, 0, 1, 0), "1:03");
        assert_eq!(duration_string(3723.0, hms, 1, 1, 0), "1h 2m 3s");
        assert_eq!(
            duration_string(3720.0, UNIT_HOUR | UNIT_MINUTE, 2, 2, 0),
            "1 hr, 2 min"
        );
        assert_eq!(duration_string(3601.0, hms, 3, 1, 0), "1 hour, 1 second");
        assert_eq!(duration_string(0.0, hms, 3, 1, 0), "0 seconds");
        assert_eq!(duration_string(7322.0, hms, 3, 1, 1), "2 hours");
    }
}

#[cfg(test)]
mod byte_count_tests {
    #[test]
    fn counts_read_as_in_english() {
        assert_eq!(super::byte_count_string(1_228_269, 0), "1.2 MB");
        assert_eq!(super::byte_count_string(416_263, 0), "416 KB");
        assert_eq!(super::byte_count_string(512, 0), "512 bytes");
        assert_eq!(super::byte_count_string(0, 0), "Zero KB");
    }
}

// ---- MediaPlayer: remote commands and now-playing info --------------------------

/// The remote command center's commands, by property, and each one's class
/// (Apple's public MPRemoteCommandCenter documentation).
const REMOTE_COMMANDS: &[(&str, &str)] = &[
    ("pauseCommand", "MPRemoteCommand"),
    ("playCommand", "MPRemoteCommand"),
    ("stopCommand", "MPRemoteCommand"),
    ("togglePlayPauseCommand", "MPRemoteCommand"),
    ("nextTrackCommand", "MPRemoteCommand"),
    ("previousTrackCommand", "MPRemoteCommand"),
    ("seekForwardCommand", "MPRemoteCommand"),
    ("seekBackwardCommand", "MPRemoteCommand"),
    ("skipForwardCommand", "MPSkipIntervalCommand"),
    ("skipBackwardCommand", "MPSkipIntervalCommand"),
    ("changePlaybackRateCommand", "MPChangePlaybackRateCommand"),
    (
        "changePlaybackPositionCommand",
        "MPChangePlaybackPositionCommand",
    ),
    ("changeRepeatModeCommand", "MPChangeRepeatModeCommand"),
    ("changeShuffleModeCommand", "MPChangeShuffleModeCommand"),
    ("ratingCommand", "MPRatingCommand"),
    ("likeCommand", "MPFeedbackCommand"),
    ("dislikeCommand", "MPFeedbackCommand"),
    ("bookmarkCommand", "MPFeedbackCommand"),
    ("enableLanguageOptionCommand", "MPRemoteCommand"),
    ("disableLanguageOptionCommand", "MPRemoteCommand"),
];

/// `MPRemoteCommandCenter` and its commands, and `MPNowPlayingInfoCenter`.
/// Nothing here sends remote events (there is no lock screen or Control
/// Center), so commands keep their settings and targets and never fire;
/// the now-playing info is kept for whoever reads it back.
fn setup_media_player() {
    use objc::define_class;
    let Some(nsobject) = class("NSObject") else {
        return;
    };
    let get_or_define = |name: &str, sup: Class| {
        class(name).unwrap_or_else(|| define_class(name, Some(sup), false))
    };
    let command = get_or_define("MPRemoteCommand", nsobject);
    props::scalars(command, &[("isEnabled", 1)]);
    objc::add_method(command, "setEnabled:", |m| {
        let v = m.x(2) & 0xff;
        props::set_raw(m.x(0), "isEnabled", v);
        Ok(())
    });
    for (sel, f) in [
        ("addTarget:action:", nothing as HostFn),
        ("removeTarget:", nothing),
        ("removeTarget:action:", nothing),
        // The handler's token: an object to hand back to removeTarget:.
        ("addTargetWithHandler:", |m| {
            let token = objc::send(m, class("NSObject").unwrap_or(0), "new", &[])?;
            ret(m, objc::autorelease(token))
        }),
    ] {
        objc::add_method(command, sel, f);
    }
    let skip = get_or_define("MPSkipIntervalCommand", command);
    props::copies(skip, &["preferredIntervals"]);
    let rate = get_or_define("MPChangePlaybackRateCommand", command);
    props::copies(rate, &["supportedPlaybackRates"]);
    get_or_define("MPChangePlaybackPositionCommand", command);
    let repeat = get_or_define("MPChangeRepeatModeCommand", command);
    props::scalars(repeat, &[("currentRepeatType", 0)]);
    let shuffle = get_or_define("MPChangeShuffleModeCommand", command);
    props::scalars(shuffle, &[("currentShuffleType", 0)]);
    let rating = get_or_define("MPRatingCommand", command);
    props::floats(rating, &[("minimumRating", 0.0), ("maximumRating", 0.0)]);
    let feedback = get_or_define("MPFeedbackCommand", command);
    props::scalars(feedback, &[("isActive", 0)]);
    props::copies(feedback, &["localizedTitle", "localizedShortTitle"]);
    objc::add_method(feedback, "setActive:", |m| {
        let v = m.x(2) & 0xff;
        props::set_raw(m.x(0), "isActive", v);
        Ok(())
    });

    let center = get_or_define("MPRemoteCommandCenter", nsobject);
    objc::add_class_method(center, "sharedCommandCenter", shared);
    let keys: Vec<&str> = REMOTE_COMMANDS.iter().map(|&(k, _)| k).collect();
    props::objects(center, &keys);
    /// A command property: its command, made on first use.
    fn command_getter(m: &mut dyn Machine) -> Result<()> {
        let (obj, sel) = (m.x(0), m.x(1));
        let name = objc::sel_name(sel);
        let existing = props::get(obj, &name);
        if existing != 0 {
            return ret(m, existing);
        }
        let cls_name = REMOTE_COMMANDS
            .iter()
            .find(|&&(k, _)| k == name)
            .map(|&(_, c)| c)
            .unwrap_or("MPRemoteCommand");
        let cls = class(cls_name).unwrap_or(0);
        let c = objc::send(m, cls, "new", &[])?;
        props::set_object(m, obj, &name, c)?;
        objc::release(m, c)?;
        ret(m, c)
    }
    for &(k, _) in REMOTE_COMMANDS {
        objc::add_method(center, k, command_getter);
    }

    let info = get_or_define("MPNowPlayingInfoCenter", nsobject);
    objc::add_class_method(info, "defaultCenter", shared);
    props::copies(info, &["nowPlayingInfo"]);
    props::scalars(info, &[("playbackState", 0)]);

    // MPMediaItemArtwork: its size, and the image its handler draws.
    let artwork = get_or_define("MPMediaItemArtwork", nsobject);
    props::objects(artwork, &["_image", "_handler"]);
    props::doubles(artwork, &[("_w", 0.0), ("_h", 0.0)]);
    for (sel, f) in [
        (
            "initWithBoundsSize:requestHandler:",
            (|m: &mut dyn Machine| {
                let (obj, w, h, handler) = (m.x(0), m.d(0), m.d(1), m.x(2));
                props::set_raw(obj, "_w", w.to_bits());
                props::set_raw(obj, "_h", h.to_bits());
                let copy = if handler == 0 {
                    0
                } else {
                    objc::send(m, handler, "copy", &[])?
                };
                props::set_object(m, obj, "_handler", copy)?;
                objc::release(m, copy)?;
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithImage:", |m| {
            let (obj, img) = (m.x(0), m.x(2));
            props::set_object(m, obj, "_image", img)?;
            if img != 0 {
                objc::send(m, img, "size", &[])?;
                let (w, h) = (m.d(0), m.d(1));
                props::set_raw(obj, "_w", w.to_bits());
                props::set_raw(obj, "_h", h.to_bits());
            }
            ret(m, obj)
        }),
        ("bounds", |m| {
            let obj = m.x(0);
            let (w, h) = (props::get_f64(obj, "_w"), props::get_f64(obj, "_h"));
            for (i, v) in [0.0, 0.0, w, h].into_iter().enumerate() {
                m.set_d(i, v);
            }
            Ok(())
        }),
        ("imageWithSize:", |m| {
            let (obj, w, h) = (m.x(0), m.d(0), m.d(1));
            let handler = props::get(obj, "_handler");
            if handler != 0 {
                crate::blocks::invoke_f(m, handler, &[], &[w, h])?;
                let v = m.x(0);
                return ret(m, v);
            }
            let img = props::get(obj, "_image");
            ret(m, img)
        }),
    ] {
        objc::add_method(artwork, sel, f);
    }
}
