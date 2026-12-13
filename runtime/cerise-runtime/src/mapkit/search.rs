//! Geocoding and search: addresses for places and places for addresses.
//!
//! `CLGeocoder`, the older `MKReverseGeocoder` and `MKLocalSearch` ask a
//! geocoding service built on OpenStreetMap. By default that's Nominatim
//! (nominatim.openstreetmap.org: free, with no key, at most one request a
//! second, with OpenStreetMap credited). The `CERISE_GEOCODER` setting
//! names another Nominatim, a Photon server (a URL with `photon` in it,
//! such as https://photon.komoot.io), or `off`, which answers as an
//! offline device does.
//!
//! Answers become `CLPlacemark`s (`MKPlacemark`s for MapKit), with their
//! parts of the address and the AddressBook-style `addressDictionary`
//! older apps read.
//!
//! Sources: Apple's public documentation for CLGeocoder, CLPlacemark,
//! MKPlacemark, MKReverseGeocoder, MKReverseGeocoderDelegate, MKMapItem,
//! MKLocalSearch, MKLocalSearchRequest, MKLocalSearchResponse and
//! CLError; Nominatim's and Photon's API documentation.

use cerise_abi::{Machine, Result};

use super::geometry::{self, Coordinate, Region};
use super::service::{self, Failure};
use crate::foundation::json::Json;
use crate::foundation::{self, props, string};
use crate::objc::{self, Id};
use crate::uikit::{bool_arg, ret, ret_bool};

const NOMINATIM: &str = "https://nominatim.openstreetmap.org";

/// `kCLErrorNetwork`, `kCLErrorGeocodeFoundNoResult` and
/// `kCLErrorGeocodeCanceled`.
const CL_NETWORK: i64 = 2;
const CL_NO_RESULT: i64 = 8;
const CL_CANCELED: i64 = 10;
/// `MKErrorServerFailure` and `MKErrorPlacemarkNotFound`.
const MK_SERVER_FAILURE: i64 = 2;
const MK_PLACEMARK_NOT_FOUND: i64 = 4;

/// A place a geocoding service found.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Place {
    pub name: Option<String>,
    pub house_number: Option<String>,
    pub street: Option<String>,
    pub locality: Option<String>,
    pub sub_locality: Option<String>,
    pub county: Option<String>,
    pub state: Option<String>,
    pub postcode: Option<String>,
    pub country: Option<String>,
    pub country_code: Option<String>,
    pub coordinate: Coordinate,
    /// South, north, west and east edges, in degrees.
    pub bounds: Option<[f64; 4]>,
}

#[derive(Debug, Clone, PartialEq)]
enum Geocoder {
    Nominatim(String),
    Photon(String),
}

fn geocoder() -> Option<Geocoder> {
    let base = service::base_url("CERISE_GEOCODER", NOMINATIM)?;
    Some(if base.contains("photon") {
        Geocoder::Photon(base)
    } else {
        Geocoder::Nominatim(base)
    })
}

fn text(j: Option<&Json>) -> Option<String> {
    j.and_then(Json::str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// A place from one of Nominatim's `jsonv2` results.
fn nominatim_place(j: &Json) -> Option<Place> {
    let a = j.get("address");
    let field = |keys: &[&str]| keys.iter().find_map(|k| text(a.and_then(|a| a.get(k))));
    let coordinate = Coordinate {
        latitude: j.get("lat")?.f64()?,
        longitude: j.get("lon")?.f64()?,
    };
    let bounds = j.get("boundingbox").and_then(|b| {
        let v: Vec<f64> = b.array().iter().filter_map(Json::f64).collect();
        <[f64; 4]>::try_from(v).ok()
    });
    let street = field(&["road", "pedestrian", "footway", "path", "square"]);
    let house_number = field(&["house_number"]);
    let name = text(j.get("name")).or_else(|| match (&house_number, &street) {
        (Some(n), Some(s)) => Some(format!("{n} {s}")),
        (None, Some(s)) => Some(s.clone()),
        _ => None,
    });
    Some(Place {
        name,
        house_number,
        street,
        locality: field(&["city", "town", "village", "hamlet", "municipality"]),
        sub_locality: field(&["suburb", "neighbourhood", "quarter", "city_district"]),
        county: field(&["county", "state_district"]),
        state: field(&["state", "region", "province"]),
        postcode: field(&["postcode"]),
        country: field(&["country"]),
        country_code: field(&["country_code"]).map(|c| c.to_uppercase()),
        coordinate,
        bounds,
    })
}

/// A place from one of Photon's GeoJSON features.
fn photon_place(f: &Json) -> Option<Place> {
    let p = f.get("properties")?;
    let field = |k: &str| text(p.get(k));
    let c = f.get("geometry")?.get("coordinates")?.array();
    let coordinate = Coordinate {
        latitude: c.get(1)?.f64()?,
        longitude: c.first()?.f64()?,
    };
    // Photon's extent is west, north, east, south.
    let bounds = p.get("extent").and_then(|e| {
        let v: Vec<f64> = e.array().iter().filter_map(Json::f64).collect();
        (v.len() == 4).then(|| [v[3], v[1], v[0], v[2]])
    });
    let street = field("street");
    let house_number = field("housenumber");
    let name = field("name").or_else(|| match (&house_number, &street) {
        (Some(n), Some(s)) => Some(format!("{n} {s}")),
        (None, Some(s)) => Some(s.clone()),
        _ => None,
    });
    Some(Place {
        name,
        house_number,
        street,
        locality: field("city"),
        sub_locality: field("district").or_else(|| field("locality")),
        county: field("county"),
        state: field("state"),
        postcode: field("postcode"),
        country: field("country"),
        country_code: field("countrycode").map(|c| c.to_uppercase()),
        coordinate,
        bounds,
    })
}

type Found = std::result::Result<Vec<Place>, Failure>;

/// The address at `c`. Blocks.
fn reverse(c: Coordinate) -> Found {
    let Some(g) = geocoder() else {
        return Err(Failure::Network);
    };
    match g {
        Geocoder::Nominatim(base) => {
            let url = format!(
                "{base}/reverse?format=jsonv2&addressdetails=1&lat={:.6}&lon={:.6}",
                c.latitude, c.longitude
            );
            let j = service::get_json(&url)?;
            Ok(nominatim_place(&j).into_iter().collect())
        }
        Geocoder::Photon(base) => {
            let url = format!(
                "{base}/reverse?lat={:.6}&lon={:.6}&limit=1",
                c.latitude, c.longitude
            );
            let j = service::get_json(&url)?;
            Ok(j.get("features")
                .map(|f| f.array().iter().filter_map(photon_place).collect())
                .unwrap_or_default())
        }
    }
}

/// Places matching `query`, those in `near` first. Blocks.
fn search(query: &str, near: Option<Region>, limit: usize) -> Found {
    let Some(g) = geocoder() else {
        return Err(Failure::Network);
    };
    let q = service::query_escape(query);
    match g {
        Geocoder::Nominatim(base) => {
            let mut url =
                format!("{base}/search?format=jsonv2&addressdetails=1&limit={limit}&q={q}");
            if let Some(r) = near.filter(|r| r.latitude_delta > 0.0 && r.longitude_delta > 0.0) {
                let (w, e) = (
                    r.center.longitude - r.longitude_delta / 2.0,
                    r.center.longitude + r.longitude_delta / 2.0,
                );
                let (n, s) = (
                    (r.center.latitude + r.latitude_delta / 2.0).min(90.0),
                    (r.center.latitude - r.latitude_delta / 2.0).max(-90.0),
                );
                url.push_str(&format!("&viewbox={w:.5},{n:.5},{e:.5},{s:.5}"));
            }
            let j = service::get_json(&url)?;
            Ok(j.array().iter().filter_map(nominatim_place).collect())
        }
        Geocoder::Photon(base) => {
            let mut url = format!("{base}/api/?limit={limit}&q={q}");
            if let Some(r) = near {
                url.push_str(&format!(
                    "&lat={:.5}&lon={:.5}",
                    r.center.latitude, r.center.longitude
                ));
            }
            let j = service::get_json(&url)?;
            Ok(j.get("features")
                .map(|f| f.array().iter().filter_map(photon_place).collect())
                .unwrap_or_default())
        }
    }
}

// ---- Placemarks ----------------------------------------------------------------

/// The AddressBook keys of `addressDictionary`.
fn address_dictionary(m: &mut dyn Machine, p: &Place) -> Result<Id> {
    let street = match (&p.house_number, &p.street) {
        (Some(n), Some(s)) => Some(format!("{n} {s}")),
        (None, Some(s)) => Some(s.clone()),
        _ => None,
    };
    let mut lines = Vec::new();
    if let Some(n) = &p.name {
        if Some(n) != street.as_ref() {
            lines.push(n.clone());
        }
    }
    lines.extend(street.clone());
    let city_line = [p.locality.clone(), p.state.clone(), p.postcode.clone()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    if !city_line.is_empty() {
        lines.push(city_line);
    }
    lines.extend(p.country.clone());
    let mut entries = Vec::new();
    for (k, v) in [
        ("Name", p.name.clone()),
        ("Street", street),
        ("Thoroughfare", p.street.clone()),
        ("SubThoroughfare", p.house_number.clone()),
        ("City", p.locality.clone()),
        ("SubLocality", p.sub_locality.clone()),
        ("State", p.state.clone()),
        ("SubAdministrativeArea", p.county.clone()),
        ("ZIP", p.postcode.clone()),
        ("Country", p.country.clone()),
        ("CountryCode", p.country_code.clone()),
    ] {
        if let Some(v) = v {
            entries.push((string(k), string(&v)));
        }
    }
    let line_ids: Vec<Id> = lines.iter().map(|l| string(l)).collect();
    entries.push((
        string("FormattedAddressLines"),
        foundation::collections::array(&line_ids),
    ));
    foundation::collections::dictionary(m, &entries)
}

/// Sets a placemark's properties from `p`.
fn fill_placemark(m: &mut dyn Machine, obj: Id, p: &Place) -> Result<()> {
    for (prop, v) in [
        ("name", &p.name),
        ("thoroughfare", &p.street),
        ("subThoroughfare", &p.house_number),
        ("locality", &p.locality),
        ("subLocality", &p.sub_locality),
        ("administrativeArea", &p.state),
        ("subAdministrativeArea", &p.county),
        ("postalCode", &p.postcode),
        ("country", &p.country),
        ("ISOcountryCode", &p.country_code),
    ] {
        let s = v.as_deref().map(string).unwrap_or(0);
        props::set_object(m, obj, prop, s)?;
    }
    let d = address_dictionary(m, p)?;
    props::set_object(m, obj, "addressDictionary", d)?;
    let loc = crate::corelocation::new_location(m, p.coordinate)?;
    props::set_object(m, obj, "location", objc::autorelease(loc))?;
    props::set_raw(obj, "_latitude", p.coordinate.latitude.to_bits());
    props::set_raw(obj, "_longitude", p.coordinate.longitude.to_bits());
    Ok(())
}

/// A new autoreleased placemark of class `cls` for `p`.
fn new_placemark(m: &mut dyn Machine, cls: &str, p: &Place) -> Result<Id> {
    let c = objc::class_named(cls).expect("placemark class");
    let obj = objc::send(m, c, "alloc", &[])?;
    let obj = objc::send(m, obj, "init", &[])?;
    fill_placemark(m, obj, p)?;
    Ok(objc::autorelease(obj))
}

/// A `Place` from a placemark's properties.
fn place_of(m: &mut dyn Machine, pm: Id) -> Result<Place> {
    let get = |k| foundation::string_value(props::get(pm, k));
    let c = if objc::responds_to(pm, objc::sel("coordinate")) {
        objc::send(m, pm, "coordinate", &[])?;
        Coordinate {
            latitude: m.d(0),
            longitude: m.d(1),
        }
    } else {
        Coordinate::default()
    };
    Ok(Place {
        name: get("name"),
        house_number: get("subThoroughfare"),
        street: get("thoroughfare"),
        locality: get("locality"),
        sub_locality: get("subLocality"),
        county: get("subAdministrativeArea"),
        state: get("administrativeArea"),
        postcode: get("postalCode"),
        country: get("country"),
        country_code: get("ISOcountryCode"),
        coordinate: c,
        bounds: None,
    })
}

/// A `Place` from an AddressBook-style address dictionary.
fn place_from_dictionary(m: &mut dyn Machine, c: Coordinate, dict: Id) -> Result<Place> {
    let mut p = Place {
        coordinate: c,
        ..Place::default()
    };
    if dict == 0 {
        return Ok(p);
    }
    for (k, v) in foundation::collections::dictionary_entries(m, dict)? {
        let (Some(k), Some(v)) = (foundation::string_value(k), foundation::string_value(v)) else {
            continue;
        };
        match k.as_str() {
            "Name" => p.name = Some(v),
            "Thoroughfare" => p.street = Some(v),
            "SubThoroughfare" => p.house_number = Some(v),
            "Street" if p.street.is_none() => p.street = Some(v),
            "City" => p.locality = Some(v),
            "SubLocality" => p.sub_locality = Some(v),
            "State" => p.state = Some(v),
            "SubAdministrativeArea" => p.county = Some(v),
            "ZIP" => p.postcode = Some(v),
            "Country" => p.country = Some(v),
            "CountryCode" => p.country_code = Some(v),
            _ => {}
        }
    }
    Ok(p)
}

/// The one-line address a placemark's title shows.
fn one_line(p: &Place) -> Option<String> {
    let street = match (&p.house_number, &p.street) {
        (Some(n), Some(s)) => Some(format!("{n} {s}")),
        (None, Some(s)) => Some(s.clone()),
        _ => None,
    };
    let parts: Vec<String> = [
        street,
        p.locality.clone(),
        p.state.clone(),
        p.country.clone(),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

fn setup_placemarks() {
    use objc::{add_method as im, define_class};
    let nsobject = objc::class_named("NSObject").expect("NSObject");
    let placemark = objc::class_named("CLPlacemark")
        .unwrap_or_else(|| define_class("CLPlacemark", Some(nsobject), true));
    props::copies(
        placemark,
        &[
            "name",
            "thoroughfare",
            "subThoroughfare",
            "locality",
            "subLocality",
            "administrativeArea",
            "subAdministrativeArea",
            "postalCode",
            "country",
            "ISOcountryCode",
            "inlandWater",
            "ocean",
        ],
    );
    props::objects(
        placemark,
        &[
            "addressDictionary",
            "location",
            "region",
            "timeZone",
            "areasOfInterest",
            "postalAddress",
        ],
    );
    props::doubles(placemark, &[("_latitude", 0.0), ("_longitude", 0.0)]);
    im(placemark, "initWithPlacemark:", |m| {
        let (obj, other) = (m.x(0), m.x(2));
        let obj = objc::send(m, obj, "init", &[])?;
        if obj != 0 && other != 0 {
            let p = place_of(m, other)?;
            fill_placemark(m, obj, &p)?;
            let d = props::get(other, "addressDictionary");
            props::set_object(m, obj, "addressDictionary", d)?;
        }
        ret(m, obj)
    });
    im(placemark, "copyWithZone:", |m| {
        let obj = objc::retain(m.x(0));
        ret(m, obj)
    });
    im(placemark, "description", |m| {
        let obj = m.x(0);
        let p = place_of(m, obj)?;
        let s = format!(
            "{}, {} @ <{:+.8},{:+.8}>",
            p.name.clone().unwrap_or_default(),
            one_line(&p).unwrap_or_default(),
            props::get_f64(obj, "_latitude"),
            props::get_f64(obj, "_longitude"),
        );
        ret(m, string(&s))
    });

    let mk = objc::class_named("MKPlacemark")
        .unwrap_or_else(|| define_class("MKPlacemark", Some(placemark), true));
    im(mk, "coordinate", |m| {
        let obj = m.x(0);
        geometry::ret_coord(
            m,
            Coordinate {
                latitude: props::get_f64(obj, "_latitude"),
                longitude: props::get_f64(obj, "_longitude"),
            },
        )
    });
    fn init_mk(m: &mut dyn Machine, dict: Id) -> Result<()> {
        let obj = m.x(0);
        let c = geometry::coord_arg(m, 0);
        let obj = objc::send(m, obj, "init", &[])?;
        if obj != 0 {
            let p = place_from_dictionary(m, c, dict)?;
            fill_placemark(m, obj, &p)?;
            if dict != 0 {
                props::set_object(m, obj, "addressDictionary", dict)?;
            }
        }
        ret(m, obj)
    }
    im(mk, "initWithCoordinate:addressDictionary:", |m| {
        let dict = m.x(2);
        init_mk(m, dict)
    });
    im(mk, "initWithCoordinate:", |m| init_mk(m, 0));
    im(mk, "initWithCoordinate:postalAddress:", |m| init_mk(m, 0));
    im(mk, "title", |m| {
        let obj = m.x(0);
        let p = place_of(m, obj)?;
        let t = p.name.clone().or_else(|| one_line(&p));
        ret(m, t.as_deref().map(string).unwrap_or(0))
    });
    im(mk, "subtitle", |m| {
        let obj = m.x(0);
        let p = place_of(m, obj)?;
        let t = one_line(&p).filter(|l| Some(l) != p.name.as_ref());
        ret(m, t.as_deref().map(string).unwrap_or(0))
    });
    im(mk, "countryCode", |m| {
        let v = props::get(m.x(0), "ISOcountryCode");
        ret(m, v)
    });
}

// ---- CLGeocoder and MKReverseGeocoder -------------------------------------------

fn cl_error(m: &mut dyn Machine, f: Option<Failure>) -> Result<Id> {
    let code = match f {
        Some(_) => CL_NETWORK,
        None => CL_NO_RESULT,
    };
    crate::foundation::error::error(m, "kCLErrorDomain", code, None)
}

/// Calls a geocoder's completion handler with `found`, then lets go of it.
fn finish_geocode(m: &mut dyn Machine, geocoder: Id, handler: Id, found: Found) -> Result<()> {
    let cancelled = props::get(geocoder, "_cancelled") != 0;
    props::set_raw(geocoder, "geocoding", 0);
    props::set_raw(geocoder, "_cancelled", 0);
    let r = if cancelled {
        let e = crate::foundation::error::error(m, "kCLErrorDomain", CL_CANCELED, None)?;
        crate::blocks::invoke(m, handler, &[0, e])
    } else {
        match found {
            Ok(places) if !places.is_empty() => {
                let mut list = Vec::new();
                for p in &places {
                    list.push(new_placemark(m, "CLPlacemark", p)?);
                }
                let arr = foundation::collections::array(&list);
                crate::blocks::invoke(m, handler, &[arr, 0])
            }
            Ok(_) => {
                let e = cl_error(m, None)?;
                crate::blocks::invoke(m, handler, &[0, e])
            }
            Err(f) => {
                let e = cl_error(m, Some(f))?;
                crate::blocks::invoke(m, handler, &[0, e])
            }
        }
    };
    crate::blocks::release(m, handler)?;
    objc::release(m, geocoder)?;
    r
}

/// Starts a geocode on a thread of its own, calling `handler` on the
/// main queue with what `work` finds.
fn geocode(
    m: &mut dyn Machine,
    geocoder: Id,
    handler: Id,
    work: impl FnOnce() -> Found + Send + 'static,
) -> Result<()> {
    if handler == 0 {
        return Ok(());
    }
    // One geocode at a time per geocoder, as on iOS.
    if props::get(geocoder, "geocoding") != 0 {
        let e = cl_error(m, Some(Failure::Network))?;
        return crate::blocks::invoke(m, handler, &[0, e]);
    }
    props::set_raw(geocoder, "geocoding", 1);
    let handler = crate::blocks::copy(m, handler)?;
    objc::retain(geocoder);
    service::in_background(work, move |m, found| {
        finish_geocode(m, geocoder, handler, found)
    });
    Ok(())
}

fn setup_geocoders() {
    use objc::{add_method as im, define_class};
    let nsobject = objc::class_named("NSObject").expect("NSObject");
    let cl = define_class("CLGeocoder", Some(nsobject), true);
    props::scalars(cl, &[("geocoding", 0), ("_cancelled", 0)]);
    im(cl, "isGeocoding", |m| {
        let v = props::get(m.x(0), "geocoding");
        ret(m, v)
    });
    im(cl, "cancelGeocode", |m| {
        let g = m.x(0);
        if props::get(g, "geocoding") != 0 {
            props::set_raw(g, "_cancelled", 1);
        }
        Ok(())
    });
    fn reverse_location(m: &mut dyn Machine, handler: Id) -> Result<()> {
        let (g, loc) = (m.x(0), m.x(2));
        let Some(c) = crate::corelocation::coordinate(loc) else {
            let e = cl_error(m, None)?;
            return crate::blocks::invoke(m, handler, &[0, e]);
        };
        geocode(m, g, handler, move || reverse(c))
    }
    im(cl, "reverseGeocodeLocation:completionHandler:", |m| {
        let h = m.x(3);
        reverse_location(m, h)
    });
    im(
        cl,
        "reverseGeocodeLocation:preferredLocale:completionHandler:",
        |m| {
            let h = m.x(4);
            reverse_location(m, h)
        },
    );
    fn forward(m: &mut dyn Machine, near: Option<Region>, handler: Id) -> Result<()> {
        let (g, address) = (m.x(0), m.x(2));
        let q = foundation::string_value(address).unwrap_or_default();
        geocode(m, g, handler, move || search(&q, near, 10))
    }
    im(cl, "geocodeAddressString:completionHandler:", |m| {
        let h = m.x(3);
        forward(m, None, h)
    });
    fn region_of(m: &mut dyn Machine, region: Id) -> Result<Option<Region>> {
        // A CLCircularRegion: its center and radius.
        if region == 0 || !objc::responds_to(region, objc::sel("center")) {
            return Ok(None);
        }
        objc::send(m, region, "center", &[])?;
        let c = Coordinate {
            latitude: m.d(0),
            longitude: m.d(1),
        };
        let r = if objc::responds_to(region, objc::sel("radius")) {
            objc::send(m, region, "radius", &[])?;
            m.d(0)
        } else {
            10_000.0
        };
        Ok(Some(geometry::region_with_distance(c, 2.0 * r, 2.0 * r)))
    }
    im(
        cl,
        "geocodeAddressString:inRegion:completionHandler:",
        |m| {
            let (region, h) = (m.x(3), m.x(4));
            let near = region_of(m, region)?;
            forward(m, near, h)
        },
    );
    im(
        cl,
        "geocodeAddressString:inRegion:preferredLocale:completionHandler:",
        |m| {
            let (region, h) = (m.x(3), m.x(5));
            let near = region_of(m, region)?;
            forward(m, near, h)
        },
    );
    im(cl, "geocodeAddressDictionary:completionHandler:", |m| {
        let (g, dict, h) = (m.x(0), m.x(2), m.x(3));
        let p = place_from_dictionary(m, Coordinate::default(), dict)?;
        let street = match (&p.house_number, &p.street) {
            (Some(n), Some(s)) => Some(format!("{n} {s}")),
            (None, Some(s)) => Some(s.clone()),
            _ => None,
        };
        let q = [street, p.locality, p.state, p.postcode, p.country]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(", ");
        geocode(m, g, h, move || search(&q, None, 10))
    });

    // iOS 3's reverse geocoder, with a delegate.
    let old = objc::class_named("MKReverseGeocoder")
        .unwrap_or_else(|| define_class("MKReverseGeocoder", Some(nsobject), true));
    props::objects(old, &["placemark"]);
    props::scalars(old, &[("delegate", 0), ("querying", 0), ("_cancelled", 0)]);
    props::doubles(old, &[("_latitude", 0.0), ("_longitude", 0.0)]);
    im(old, "initWithCoordinate:", |m| {
        let obj = m.x(0);
        let c = geometry::coord_arg(m, 0);
        let obj = objc::send(m, obj, "init", &[])?;
        if obj != 0 {
            props::set_raw(obj, "_latitude", c.latitude.to_bits());
            props::set_raw(obj, "_longitude", c.longitude.to_bits());
        }
        ret(m, obj)
    });
    im(old, "coordinate", |m| {
        let obj = m.x(0);
        geometry::ret_coord(
            m,
            Coordinate {
                latitude: props::get_f64(obj, "_latitude"),
                longitude: props::get_f64(obj, "_longitude"),
            },
        )
    });
    im(old, "isQuerying", |m| {
        let v = props::get(m.x(0), "querying");
        ret(m, v)
    });
    im(old, "cancel", |m| {
        let g = m.x(0);
        if props::get(g, "querying") != 0 {
            props::set_raw(g, "_cancelled", 1);
        }
        Ok(())
    });
    im(old, "start", |m| {
        let g = m.x(0);
        if props::get(g, "querying") != 0 {
            return Ok(());
        }
        props::set_raw(g, "querying", 1);
        let c = Coordinate {
            latitude: props::get_f64(g, "_latitude"),
            longitude: props::get_f64(g, "_longitude"),
        };
        objc::retain(g);
        service::in_background(
            move || reverse(c),
            move |m, found| {
                let cancelled = props::get(g, "_cancelled") != 0;
                props::set_raw(g, "querying", 0);
                props::set_raw(g, "_cancelled", 0);
                let d = props::get(g, "delegate");
                let r = if cancelled || d == 0 {
                    Ok(())
                } else {
                    match found.as_deref() {
                        Ok([p, ..]) => {
                            let pm = new_placemark(m, "MKPlacemark", p)?;
                            props::set_object(m, g, "placemark", pm)?;
                            objc::send_if_responds(
                                m,
                                d,
                                "reverseGeocoder:didFindPlacemark:",
                                &[g, pm],
                            )
                            .map(drop)
                        }
                        other => {
                            let code = if other.is_ok() {
                                MK_PLACEMARK_NOT_FOUND
                            } else {
                                MK_SERVER_FAILURE
                            };
                            let e =
                                crate::foundation::error::error(m, "MKErrorDomain", code, None)?;
                            objc::send_if_responds(
                                m,
                                d,
                                "reverseGeocoder:didFailWithError:",
                                &[g, e],
                            )
                            .map(drop)
                        }
                    }
                };
                objc::release(m, g)?;
                r
            },
        );
        Ok(())
    });
}

// ---- Map items and local search -------------------------------------------------

/// A new autoreleased `MKMapItem` for `p`.
pub(super) fn new_map_item(m: &mut dyn Machine, p: &Place) -> Result<Id> {
    let pm = new_placemark(m, "MKPlacemark", p)?;
    let cls = objc::class_named("MKMapItem").expect("MKMapItem");
    let item = objc::send(m, cls, "alloc", &[])?;
    let item = objc::send(m, item, "initWithPlacemark:", &[pm])?;
    Ok(objc::autorelease(item))
}

/// Where a map item is: its placemark's coordinate, or the device's for
/// the current location.
pub(super) fn map_item_coordinate(m: &mut dyn Machine, item: Id) -> Result<Option<Coordinate>> {
    if item == 0 {
        return Ok(None);
    }
    if props::get(item, "isCurrentLocation") != 0 {
        let loc = crate::corelocation::current_location(m)?;
        return Ok(crate::corelocation::coordinate(loc));
    }
    let pm = props::get(item, "placemark");
    if pm == 0 {
        return Ok(None);
    }
    Ok(Some(Coordinate {
        latitude: props::get_f64(pm, "_latitude"),
        longitude: props::get_f64(pm, "_longitude"),
    }))
}

fn setup_map_items() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let nsobject = objc::class_named("NSObject").expect("NSObject");
    let item = define_class("MKMapItem", Some(nsobject), true);
    props::objects(
        item,
        &["placemark", "url", "timeZone", "pointOfInterestCategory"],
    );
    props::copies(item, &["name", "phoneNumber"]);
    props::scalars(item, &[("isCurrentLocation", 0)]);
    im(item, "initWithPlacemark:", |m| {
        let (obj, pm) = (m.x(0), m.x(2));
        let obj = objc::send(m, obj, "init", &[])?;
        if obj != 0 {
            props::set_object(m, obj, "placemark", pm)?;
            let name = if pm != 0 { props::get(pm, "name") } else { 0 };
            props::set_object(m, obj, "name", name)?;
        }
        ret(m, obj)
    });
    cm(item, "mapItemForCurrentLocation", |m| {
        let cls = m.x(0);
        let obj = objc::send(m, cls, "alloc", &[])?;
        let obj = objc::send(m, obj, "init", &[])?;
        props::set_raw(obj, "isCurrentLocation", 1);
        props::set_object(m, obj, "name", string("Current Location"))?;
        let loc = crate::corelocation::current_location(m)?;
        if let Some(c) = crate::corelocation::coordinate(loc) {
            let pm = new_placemark(
                m,
                "MKPlacemark",
                &Place {
                    coordinate: c,
                    ..Place::default()
                },
            )?;
            props::set_object(m, obj, "placemark", pm)?;
        }
        ret(m, objc::autorelease(obj))
    });
    im(item, "openInMapsWithLaunchOptions:", |m| ret_bool(m, false));
    cm(item, "openMapsWithItems:launchOptions:", |m| {
        ret_bool(m, false)
    });

    let request = define_class("MKLocalSearchRequest", Some(nsobject), true);
    props::copies(request, &["naturalLanguageQuery"]);
    props::objects(request, &["pointOfInterestFilter"]);
    props::scalars(request, &[("resultTypes", 3)]);
    props::doubles(
        request,
        &[
            ("_latitude", 0.0),
            ("_longitude", 0.0),
            ("_latitudeDelta", 0.0),
            ("_longitudeDelta", 0.0),
        ],
    );
    im(request, "initWithNaturalLanguageQuery:", |m| {
        let (obj, q) = (m.x(0), m.x(2));
        let obj = objc::send(m, obj, "init", &[])?;
        if obj != 0 {
            objc::send(m, obj, "setNaturalLanguageQuery:", &[q])?;
        }
        ret(m, obj)
    });
    im(request, "initWithNaturalLanguageQuery:region:", |m| {
        let (obj, q) = (m.x(0), m.x(2));
        let r = geometry::region_arg(m, 0);
        let obj = objc::send(m, obj, "init", &[])?;
        if obj != 0 {
            objc::send(m, obj, "setNaturalLanguageQuery:", &[q])?;
            set_request_region(obj, r);
        }
        ret(m, obj)
    });
    fn set_request_region(obj: Id, r: Region) {
        props::set_raw(obj, "_latitude", r.center.latitude.to_bits());
        props::set_raw(obj, "_longitude", r.center.longitude.to_bits());
        props::set_raw(obj, "_latitudeDelta", r.latitude_delta.to_bits());
        props::set_raw(obj, "_longitudeDelta", r.longitude_delta.to_bits());
    }
    im(request, "setRegion:", |m| {
        let r = geometry::region_arg(m, 0);
        set_request_region(m.x(0), r);
        Ok(())
    });
    im(request, "region", |m| {
        let r = request_region(m.x(0));
        geometry::ret_region(m, r)
    });
    im(request, "copyWithZone:", |m| {
        let obj = m.x(0);
        let cls = objc::isa(obj);
        let c = objc::send(m, cls, "alloc", &[])?;
        let c = objc::send(m, c, "init", &[])?;
        let q = props::get(obj, "naturalLanguageQuery");
        objc::send(m, c, "setNaturalLanguageQuery:", &[q])?;
        set_request_region(c, request_region(obj));
        ret(m, c)
    });

    let response = define_class("MKLocalSearchResponse", Some(nsobject), true);
    props::objects(response, &["mapItems"]);
    props::doubles(
        response,
        &[
            ("_latitude", 0.0),
            ("_longitude", 0.0),
            ("_latitudeDelta", 0.0),
            ("_longitudeDelta", 0.0),
        ],
    );
    im(response, "boundingRegion", |m| {
        let r = request_region(m.x(0));
        geometry::ret_region(m, r)
    });

    let local = define_class("MKLocalSearch", Some(nsobject), true);
    props::objects(local, &["_request"]);
    props::scalars(local, &[("searching", 0), ("_cancelled", 0)]);
    im(local, "initWithRequest:", |m| {
        let (obj, req) = (m.x(0), m.x(2));
        let obj = objc::send(m, obj, "init", &[])?;
        if obj != 0 {
            let copy = objc::send(m, req, "copy", &[])?;
            props::set_object(m, obj, "_request", copy)?;
            objc::release(m, copy)?;
        }
        ret(m, obj)
    });
    im(local, "isSearching", |m| {
        let v = props::get(m.x(0), "searching");
        ret(m, v)
    });
    im(local, "cancel", |m| {
        let s = m.x(0);
        if props::get(s, "searching") != 0 {
            props::set_raw(s, "_cancelled", 1);
        }
        Ok(())
    });
    im(local, "startWithCompletionHandler:", |m| {
        let (s, handler) = (m.x(0), m.x(2));
        if handler == 0 || props::get(s, "searching") != 0 {
            return Ok(());
        }
        let req = props::get(s, "_request");
        let q =
            foundation::string_value(props::get(req, "naturalLanguageQuery")).unwrap_or_default();
        let near = Some(request_region(req)).filter(|r| r.latitude_delta > 0.0);
        props::set_raw(s, "searching", 1);
        let handler = crate::blocks::copy(m, handler)?;
        objc::retain(s);
        service::in_background(
            move || {
                if q.trim().is_empty() {
                    Ok(Vec::new())
                } else {
                    search(&q, near, 10)
                }
            },
            move |m, found| {
                let cancelled = props::get(s, "_cancelled") != 0;
                props::set_raw(s, "searching", 0);
                props::set_raw(s, "_cancelled", 0);
                let r = match found {
                    Ok(places) if !places.is_empty() && !cancelled => {
                        let mut items = Vec::new();
                        let mut rect = geometry::NULL;
                        for p in &places {
                            items.push(new_map_item(m, p)?);
                            let pt = geometry::point_for(p.coordinate);
                            rect = geometry::union(
                                rect,
                                geometry::MapRect {
                                    x: pt.x,
                                    y: pt.y,
                                    width: 0.0,
                                    height: 0.0,
                                },
                            );
                        }
                        let cls = objc::class_named("MKLocalSearchResponse").expect("response");
                        let resp = objc::send(m, cls, "new", &[])?;
                        let arr = foundation::collections::array(&items);
                        props::set_object(m, resp, "mapItems", arr)?;
                        let mut region = geometry::region_for_rect(rect);
                        // One place: a few streets around it.
                        if region.latitude_delta < 0.01 {
                            region = geometry::region_with_distance(region.center, 2000.0, 2000.0);
                        }
                        set_response_region(resp, region);
                        crate::blocks::invoke(m, handler, &[objc::autorelease(resp), 0])
                    }
                    other => {
                        let code = match other {
                            Err(_) => MK_SERVER_FAILURE,
                            _ => MK_PLACEMARK_NOT_FOUND,
                        };
                        let e = crate::foundation::error::error(m, "MKErrorDomain", code, None)?;
                        crate::blocks::invoke(m, handler, &[0, e])
                    }
                };
                crate::blocks::release(m, handler)?;
                objc::release(m, s)?;
                r
            },
        );
        Ok(())
    });
    fn set_response_region(obj: Id, r: Region) {
        props::set_raw(obj, "_latitude", r.center.latitude.to_bits());
        props::set_raw(obj, "_longitude", r.center.longitude.to_bits());
        props::set_raw(obj, "_latitudeDelta", r.latitude_delta.to_bits());
        props::set_raw(obj, "_longitudeDelta", r.longitude_delta.to_bits());
    }
    let _ = bool_arg;
}

fn request_region(obj: Id) -> Region {
    Region {
        center: Coordinate {
            latitude: props::get_f64(obj, "_latitude"),
            longitude: props::get_f64(obj, "_longitude"),
        },
        latitude_delta: props::get_f64(obj, "_latitudeDelta"),
        longitude_delta: props::get_f64(obj, "_longitudeDelta"),
    }
}

pub(super) fn setup() {
    setup_placemarks();
    setup_geocoders();
    setup_map_items();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::json;

    #[test]
    fn reads_a_nominatim_result() {
        let j = json::parse(
            r#"{"lat":"37.3316750","lon":"-122.0082764","name":"Apple Park",
            "address":{"house_number":"1","road":"Apple Park Way","city":"Cupertino",
            "county":"Santa Clara County","state":"California","postcode":"94087",
            "country":"United States","country_code":"us"},
            "boundingbox":["37.3259409","37.3376457","-122.0157","-122.0003"]}"#,
        )
        .unwrap();
        let p = nominatim_place(&j).unwrap();
        assert_eq!(p.name.as_deref(), Some("Apple Park"));
        assert_eq!(p.street.as_deref(), Some("Apple Park Way"));
        assert_eq!(p.house_number.as_deref(), Some("1"));
        assert_eq!(p.locality.as_deref(), Some("Cupertino"));
        assert_eq!(p.country_code.as_deref(), Some("US"));
        assert!((p.coordinate.latitude - 37.331675).abs() < 1e-9);
        assert_eq!(p.bounds.map(|b| b[0]), Some(37.3259409));
    }

    #[test]
    fn reads_a_photon_feature() {
        let j = json::parse(
            r#"{"type":"Feature","geometry":{"type":"Point","coordinates":[-122.0089,37.3345]},
            "properties":{"name":"Apple Stage","street":"Apple Park Way","city":"Cupertino",
            "state":"CA","country":"United States","postcode":"94087","countrycode":"US"}}"#,
        )
        .unwrap();
        let p = photon_place(&j).unwrap();
        assert_eq!(p.name.as_deref(), Some("Apple Stage"));
        assert!((p.coordinate.longitude + 122.0089).abs() < 1e-9);
        assert_eq!(p.state.as_deref(), Some("CA"));
    }

    #[test]
    fn an_address_without_a_name_is_named_by_its_street() {
        let j = json::parse(
            r#"{"lat":"1","lon":"2","name":"","address":{"house_number":"12","road":"Cobb Pkwy"}}"#,
        )
        .unwrap();
        let p = nominatim_place(&j).unwrap();
        assert_eq!(p.name.as_deref(), Some("12 Cobb Pkwy"));
        assert_eq!(one_line(&p).as_deref(), Some("12 Cobb Pkwy"));
    }
}
