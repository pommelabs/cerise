//! Core Location: `CLLocation` and `CLLocationManager`.
//!
//! A device without a location has location services off: the app is
//! never authorized and updates never arrive. A host can give the device a
//! location with the `CERISE_LOCATION` setting, `latitude,longitude` in
//! degrees (as the Simulator's Features > Location > Custom Location
//! does); then location services are on, the app is authorized while in
//! use, and updates report that place, accurate to 5 m.
//!
//! Sources: Apple's public Core Location documentation for CLLocation,
//! CLLocationManager, CLLocationManagerDelegate, CLRegion and
//! CLCircularRegion.

use cerise_abi::{HostFn, Machine, Result};

use crate::foundation::{self, props};
use crate::mapkit::geometry::{self, Coordinate};
use crate::objc::{self, Id};

/// `kCLAuthorizationStatusDenied` and `kCLAuthorizationStatusAuthorizedWhenInUse`.
const DENIED: u64 = 2;
const AUTHORIZED_WHEN_IN_USE: u64 = 4;
/// How accurate the simulated location says it is, in meters.
const ACCURACY: f64 = 5.0;

/// The location the host gives the device, if any.
pub(crate) fn simulated() -> Option<Coordinate> {
    let s = crate::host::setting("CERISE_LOCATION")?;
    let mut parts = s.split(',').map(|p| p.trim().parse::<f64>());
    let (Some(Ok(latitude)), Some(Ok(longitude))) = (parts.next(), parts.next()) else {
        return None;
    };
    ((-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude)).then_some(
        Coordinate {
            latitude,
            longitude,
        },
    )
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn ret_f(m: &mut dyn Machine, v: f64) -> Result<()> {
    m.set_d(0, v);
    Ok(())
}

/// A location's coordinate, if `loc` is a `CLLocation`.
pub(crate) fn coordinate(loc: Id) -> Option<Coordinate> {
    (loc != 0 && objc::is_kind_of(loc, "CLLocation")).then(|| Coordinate {
        latitude: props::get_f64(loc, "_latitude"),
        longitude: props::get_f64(loc, "_longitude"),
    })
}

pub(crate) fn new_location(m: &mut dyn Machine, c: Coordinate) -> Result<Id> {
    let cls = objc::class_named("CLLocation").expect("CLLocation");
    let loc = objc::send(m, cls, "alloc", &[])?;
    objc::send_f(
        m,
        loc,
        "initWithCoordinate:altitude:horizontalAccuracy:verticalAccuracy:timestamp:",
        &[0],
        &[c.latitude, c.longitude, 0.0, ACCURACY, ACCURACY],
    )
}

/// The device's location now, autoreleased, or nil without one.
pub(crate) fn current_location(m: &mut dyn Machine) -> Result<Id> {
    match simulated() {
        Some(c) => {
            let loc = new_location(m, c)?;
            Ok(objc::autorelease(loc))
        }
        None => Ok(0),
    }
}

fn status() -> u64 {
    if simulated().is_some() {
        AUTHORIZED_WHEN_IN_USE
    } else {
        DENIED
    }
}

fn setup_location() {
    use objc::add_method as im;
    let nsobject = objc::class_named("NSObject").expect("NSObject");
    let cls = objc::define_class("CLLocation", Some(nsobject), true);
    props::doubles(
        cls,
        &[
            ("_latitude", 0.0),
            ("_longitude", 0.0),
            ("altitude", 0.0),
            ("horizontalAccuracy", 0.0),
            ("verticalAccuracy", -1.0),
            ("course", -1.0),
            ("speed", -1.0),
            ("courseAccuracy", -1.0),
            ("speedAccuracy", -1.0),
            ("ellipsoidalAltitude", 0.0),
        ],
    );
    props::objects(cls, &["timestamp", "floor", "sourceInformation"]);
    fn init(
        m: &mut dyn Machine,
        c: Coordinate,
        alt: f64,
        h: f64,
        v: f64,
        timestamp: Id,
    ) -> Result<()> {
        let obj = m.x(0);
        props::set_raw(obj, "_latitude", c.latitude.to_bits());
        props::set_raw(obj, "_longitude", c.longitude.to_bits());
        props::set_raw(obj, "altitude", alt.to_bits());
        props::set_raw(obj, "horizontalAccuracy", h.to_bits());
        props::set_raw(obj, "verticalAccuracy", v.to_bits());
        let ts = if timestamp != 0 {
            timestamp
        } else {
            let date = objc::class_named("NSDate").expect("NSDate");
            objc::send(m, date, "date", &[])?
        };
        props::set_object(m, obj, "timestamp", ts)?;
        ret(m, obj)
    }
    for (sel, f) in [
        (
            "initWithLatitude:longitude:",
            (|m: &mut dyn Machine| {
                let c = geometry::coord_arg(m, 0);
                init(m, c, 0.0, 0.0, -1.0, 0)
            }) as HostFn,
        ),
        (
            "initWithCoordinate:altitude:horizontalAccuracy:verticalAccuracy:timestamp:",
            |m| {
                let c = geometry::coord_arg(m, 0);
                let (alt, h, v, ts) = (m.d(2), m.d(3), m.d(4), m.x(2));
                init(m, c, alt, h, v, ts)
            },
        ),
        (
            "initWithCoordinate:altitude:horizontalAccuracy:verticalAccuracy:course:speed:timestamp:",
            |m| {
                let obj = m.x(0);
                let c = geometry::coord_arg(m, 0);
                let (alt, h, v, course, speed, ts) = (m.d(2), m.d(3), m.d(4), m.d(5), m.d(6), m.x(2));
                props::set_raw(obj, "course", course.to_bits());
                props::set_raw(obj, "speed", speed.to_bits());
                init(m, c, alt, h, v, ts)
            },
        ),
        ("coordinate", |m| {
            let c = coordinate(m.x(0)).unwrap_or_default();
            geometry::ret_coord(m, c)
        }),
        ("distanceFromLocation:", |m| {
            let (a, b) = (coordinate(m.x(0)), coordinate(m.x(2)));
            let d = match (a, b) {
                (Some(a), Some(b)) => geometry::distance(a, b),
                _ => -1.0,
            };
            ret_f(m, d)
        }),
        ("getDistanceFrom:", |m| {
            let (a, b) = (coordinate(m.x(0)), coordinate(m.x(2)));
            let d = match (a, b) {
                (Some(a), Some(b)) => geometry::distance(a, b),
                _ => -1.0,
            };
            ret_f(m, d)
        }),
        ("copyWithZone:", |m| {
            let obj = m.x(0);
            ret(m, objc::retain(obj))
        }),
        ("description", |m| {
            let obj = m.x(0);
            let c = coordinate(obj).unwrap_or_default();
            let s = format!(
                "<{:+.8},{:+.8}> +/- {:.2}m (speed {:.2} mps / course {:.2})",
                c.latitude,
                c.longitude,
                props::get_f64(obj, "horizontalAccuracy"),
                props::get_f64(obj, "speed"),
                props::get_f64(obj, "course"),
            );
            ret(m, objc::autorelease(foundation::new_string(&s)))
        }),
    ] {
        im(cls, sel, f);
    }
    for name in ["CLHeading", "CLPlacemark"] {
        if objc::class_named(name).is_none() {
            objc::define_class(name, Some(nsobject), true);
        }
    }
}

/// Tells a manager's delegate where the device is, if it's still
/// updating.
fn deliver(m: &mut dyn Machine) -> Result<()> {
    let manager = m.x(0);
    if props::get(manager, "_updating") == 0 {
        return Ok(());
    }
    if props::get(manager, "_once") != 0 {
        props::set_raw(manager, "_updating", 0);
        props::set_raw(manager, "_once", 0);
    }
    let loc = current_location(m)?;
    if loc == 0 {
        return Ok(());
    }
    let previous = props::get(manager, "location");
    objc::retain(previous);
    props::set_object(m, manager, "location", loc)?;
    let delegate = props::get(manager, "delegate");
    if delegate != 0 {
        if objc::responds_to(delegate, objc::sel("locationManager:didUpdateLocations:")) {
            let list = foundation::collections::array(&[loc]);
            objc::send(
                m,
                delegate,
                "locationManager:didUpdateLocations:",
                &[manager, list],
            )?;
        } else {
            objc::send_if_responds(
                m,
                delegate,
                "locationManager:didUpdateToLocation:fromLocation:",
                &[manager, loc, previous],
            )?;
        }
    }
    objc::release(m, previous)
}

/// Delivers on a later turn of the run loop, as Core Location does.
fn schedule(m: &mut dyn Machine, manager: Id, selector: &str) -> Result<()> {
    let sel = objc::sel(selector);
    objc::send_f(
        m,
        manager,
        "performSelector:withObject:afterDelay:",
        &[sel, 0],
        &[0.0],
    )?;
    Ok(())
}

fn start(m: &mut dyn Machine, once: bool) -> Result<()> {
    let manager = m.x(0);
    let delegate = props::get(manager, "delegate");
    if simulated().is_none() {
        // Denied: the delegate hears so, once asked.
        if once && delegate != 0 {
            let err = crate::foundation::error::error(m, "kCLErrorDomain", 1, None)?;
            objc::send_if_responds(
                m,
                delegate,
                "locationManager:didFailWithError:",
                &[manager, err],
            )?;
        }
        return Ok(());
    }
    props::set_raw(manager, "_updating", 1);
    props::set_raw(manager, "_once", once as u64);
    schedule(m, manager, "_ceriseDeliverLocation")
}

fn tell_authorization(m: &mut dyn Machine) -> Result<()> {
    let manager = m.x(0);
    let delegate = props::get(manager, "delegate");
    if delegate == 0 {
        return Ok(());
    }
    if objc::responds_to(
        delegate,
        objc::sel("locationManagerDidChangeAuthorization:"),
    ) {
        objc::send(
            m,
            delegate,
            "locationManagerDidChangeAuthorization:",
            &[manager],
        )?;
    } else {
        objc::send_if_responds(
            m,
            delegate,
            "locationManager:didChangeAuthorizationStatus:",
            &[manager, status()],
        )?;
    }
    Ok(())
}

fn setup_manager() {
    use objc::{add_class_method as cm, add_method as im};
    let nsobject = objc::class_named("NSObject").expect("NSObject");
    let cls = objc::define_class("CLLocationManager", Some(nsobject), true);
    props::objects(cls, &["delegate", "location", "heading"]);
    props::copies(cls, &["purpose"]);
    props::doubles(
        cls,
        &[
            ("distanceFilter", -1.0),
            ("desiredAccuracy", -1.0),
            ("headingFilter", 1.0),
        ],
    );
    props::scalars(
        cls,
        &[
            ("activityType", 1),
            ("pausesLocationUpdatesAutomatically", 1),
            ("allowsBackgroundLocationUpdates", 0),
            ("showsBackgroundLocationIndicator", 0),
            ("headingOrientation", 1),
            ("accuracyAuthorization", 0),
            ("_updating", 0),
            ("_once", 0),
        ],
    );
    let enabled: HostFn = |m| ret(m, simulated().is_some() as u64);
    let no: HostFn = |m| ret(m, 0);
    let status_fn: HostFn = |m| ret(m, status());
    for (sel, f) in [
        ("locationServicesEnabled", enabled),
        ("headingAvailable", no),
        ("significantLocationChangeMonitoringAvailable", enabled),
        ("authorizationStatus", status_fn),
    ] {
        cm(cls, sel, f);
        // iPhone OS 3 asked the manager itself.
        im(cls, sel, f);
    }
    let nothing: HostFn = |_| Ok(());
    for (sel, f) in [
        (
            "startUpdatingLocation",
            (|m: &mut dyn Machine| start(m, false)) as HostFn,
        ),
        ("requestLocation", |m| start(m, true)),
        ("startMonitoringSignificantLocationChanges", |m| {
            start(m, false)
        }),
        ("stopUpdatingLocation", |m| {
            props::set_raw(m.x(0), "_updating", 0);
            Ok(())
        }),
        ("stopMonitoringSignificantLocationChanges", |m| {
            props::set_raw(m.x(0), "_updating", 0);
            Ok(())
        }),
        ("_ceriseDeliverLocation", deliver),
        ("_ceriseTellAuthorization", tell_authorization),
        ("requestWhenInUseAuthorization", |m| {
            let manager = m.x(0);
            schedule(m, manager, "_ceriseTellAuthorization")
        }),
        ("requestAlwaysAuthorization", |m| {
            let manager = m.x(0);
            schedule(m, manager, "_ceriseTellAuthorization")
        }),
        ("startUpdatingHeading", nothing),
        ("stopUpdatingHeading", nothing),
        ("dismissHeadingCalibrationDisplay", nothing),
    ] {
        im(cls, sel, f);
    }
}

/// `CLRegion` and `CLCircularRegion`: areas given to the geocoder.
fn setup_regions() {
    use objc::{add_method as im, define_class};
    let nsobject = objc::class_named("NSObject").expect("NSObject");
    let region = define_class("CLRegion", Some(nsobject), true);
    props::copies(region, &["identifier"]);
    props::scalars(region, &[("notifyOnEntry", 1), ("notifyOnExit", 1)]);
    im(region, "copyWithZone:", |m| {
        let obj = objc::retain(m.x(0));
        ret(m, obj)
    });
    let circle = define_class("CLCircularRegion", Some(region), true);
    props::doubles(
        circle,
        &[("_latitude", 0.0), ("_longitude", 0.0), ("radius", 0.0)],
    );
    im(circle, "initWithCenter:radius:identifier:", |m| {
        let (obj, id) = (m.x(0), m.x(2));
        let (c, r) = (geometry::coord_arg(m, 0), m.d(2));
        let obj = objc::send(m, obj, "init", &[])?;
        if obj != 0 {
            props::set_raw(obj, "_latitude", c.latitude.to_bits());
            props::set_raw(obj, "_longitude", c.longitude.to_bits());
            props::set_raw(obj, "radius", r.to_bits());
            objc::send(m, obj, "setIdentifier:", &[id])?;
        }
        ret(m, obj)
    });
    im(circle, "center", |m| {
        let obj = m.x(0);
        geometry::ret_coord(
            m,
            Coordinate {
                latitude: props::get_f64(obj, "_latitude"),
                longitude: props::get_f64(obj, "_longitude"),
            },
        )
    });
    im(circle, "containsCoordinate:", |m| {
        let obj = m.x(0);
        let c = geometry::coord_arg(m, 0);
        let center = Coordinate {
            latitude: props::get_f64(obj, "_latitude"),
            longitude: props::get_f64(obj, "_longitude"),
        };
        let inside = geometry::distance(center, c) <= props::get_f64(obj, "radius");
        ret(m, inside as u64)
    });
}

pub(crate) fn setup() {
    setup_location();
    setup_manager();
    setup_regions();
}

/// `kCLLocationCoordinate2DInvalid` and the coordinate functions.
pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CLLocationCoordinate2DIsValid", |m| {
            let (lat, lon) = (m.d(0), m.d(1));
            let ok = (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon);
            ret(m, ok as u64)
        }),
        ("_CLLocationCoordinate2DMake", |m| {
            let c = geometry::coord_arg(m, 0);
            geometry::ret_coord(m, c)
        }),
    ]
}
