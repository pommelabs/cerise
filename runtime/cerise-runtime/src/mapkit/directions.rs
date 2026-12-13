//! Directions: routes between two places, from OSRM.
//!
//! `MKDirections` asks an OSRM server for the route, then makes the
//! `MKRoute` with its line (an `MKPolyline`, for a map to draw), its
//! distance and time, and a step for each turn. Driving directions come
//! from the OSRM project's demo server (router.project-osrm.org) and
//! walking ones from FOSSGIS's (routing.openstreetmap.de): both free,
//! with no key, for reasonable non-commercial use at most once a second.
//! The `CERISE_ROUTER` setting names another OSRM server (its base URL,
//! asked with the profile `driving` or `foot`) or `off`, which answers
//! as an offline device does.
//!
//! Sources: Apple's public MapKit documentation for MKDirections,
//! MKDirectionsRequest, MKDirectionsResponse, MKETAResponse, MKRoute,
//! MKRouteStep and MKDirectionsTransportType; the OSRM HTTP API
//! documentation.

use cerise_abi::{Machine, Result};

use super::geometry::{self, Coordinate, MapPoint};
use super::search::map_item_coordinate;
use super::service::{self, Failure};
use crate::foundation::json::Json;
use crate::foundation::{self, props, string};
use crate::objc::{self, Id};
use crate::uikit::ret;

const OSRM_DEMO: &str = "https://router.project-osrm.org";
const FOSSGIS_FOOT: &str = "https://routing.openstreetmap.de/routed-foot";

/// `MKDirectionsTransportType`.
const AUTOMOBILE: u64 = 1;
const WALKING: u64 = 2;
const ANY: u64 = 0x0FFF_FFFF;

/// `MKErrorServerFailure` and `MKErrorDirectionsNotFound`.
const MK_SERVER_FAILURE: i64 = 2;
const MK_DIRECTIONS_NOT_FOUND: i64 = 5;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Step {
    pub instructions: String,
    pub distance: f64,
    pub points: Vec<Coordinate>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Route {
    pub name: String,
    pub distance: f64,
    pub time: f64,
    pub points: Vec<Coordinate>,
    pub steps: Vec<Step>,
}

/// Decodes an encoded polyline with `precision` decimal places (OSRM's
/// `polyline6` has six).
pub(super) fn decode_polyline(s: &str, precision: u32) -> Vec<Coordinate> {
    let factor = 10f64.powi(precision as i32);
    let mut out = Vec::new();
    let (mut lat, mut lon) = (0i64, 0i64);
    let mut bytes = s.bytes().peekable();
    let mut next = || -> Option<i64> {
        let (mut result, mut shift) = (0i64, 0);
        loop {
            let b = bytes.next()? as i64 - 63;
            result |= (b & 0x1f) << shift;
            shift += 5;
            if b < 0x20 {
                break;
            }
        }
        Some(if result & 1 != 0 {
            !(result >> 1)
        } else {
            result >> 1
        })
    };
    while let (Some(dlat), Some(dlon)) = (next(), next()) {
        lat += dlat;
        lon += dlon;
        out.push(Coordinate {
            latitude: lat as f64 / factor,
            longitude: lon as f64 / factor,
        });
    }
    out
}

/// A step's instructions, from its OSRM maneuver.
fn instructions(step: &Json, last: bool) -> String {
    let man = step.get("maneuver");
    let kind = man
        .and_then(|m| m.get("type"))
        .and_then(Json::str)
        .unwrap_or("");
    let modifier = man
        .and_then(|m| m.get("modifier"))
        .and_then(Json::str)
        .unwrap_or("");
    let name = step
        .get("name")
        .and_then(Json::str)
        .filter(|n| !n.is_empty());
    let onto = |verb: String| match name {
        Some(n) => format!("{verb} onto {n}"),
        None => verb,
    };
    let turn = match modifier {
        "left" => "Turn left",
        "right" => "Turn right",
        "slight left" => "Bear left",
        "slight right" => "Bear right",
        "sharp left" => "Turn sharply left",
        "sharp right" => "Turn sharply right",
        "uturn" => "Make a U-turn",
        _ => "Continue",
    };
    match kind {
        "depart" => match name {
            Some(n) => format!("Start on {n}"),
            None => "Start".into(),
        },
        "arrive" if last => "Arrive at the destination".into(),
        "arrive" => "Arrive at the waypoint".into(),
        "merge" => onto("Merge".into()),
        "on ramp" => onto("Take the ramp".into()),
        "off ramp" => onto("Take the exit".into()),
        "fork" => onto(if modifier.contains("left") {
            "Keep left".into()
        } else {
            "Keep right".into()
        }),
        "roundabout" | "rotary" => {
            let exit = man
                .and_then(|m| m.get("exit"))
                .and_then(Json::f64)
                .map(|e| e as u32);
            match exit {
                Some(e) => onto(format!("At the roundabout, take exit {e}")),
                None => onto("Enter the roundabout".into()),
            }
        }
        "end of road" => onto(turn.to_string()),
        "new name" | "continue" if modifier == "straight" || modifier.is_empty() => {
            onto("Continue".into())
        }
        _ => onto(turn.to_string()),
    }
}

/// Reads OSRM's routes.
fn routes(j: &Json) -> std::result::Result<Vec<Route>, Failure> {
    match j.get("code").and_then(Json::str) {
        Some("Ok") => {}
        Some(_) => return Ok(Vec::new()),
        None => return Err(Failure::BadAnswer),
    }
    let mut out = Vec::new();
    for r in j.get("routes").map(Json::array).unwrap_or_default() {
        let points = r
            .get("geometry")
            .and_then(Json::str)
            .map(|g| decode_polyline(g, 6))
            .unwrap_or_default();
        let legs = r.get("legs").map(Json::array).unwrap_or_default();
        let name = legs
            .iter()
            .filter_map(|l| l.get("summary").and_then(Json::str))
            .find(|s| !s.is_empty())
            .unwrap_or("")
            .to_owned();
        let all: Vec<&Json> = legs
            .iter()
            .flat_map(|l| l.get("steps").map(Json::array).unwrap_or_default())
            .collect();
        let steps = all
            .iter()
            .enumerate()
            .map(|(i, s)| Step {
                instructions: instructions(s, i + 1 == all.len()),
                distance: s.get("distance").and_then(Json::f64).unwrap_or(0.0),
                points: s
                    .get("geometry")
                    .and_then(Json::str)
                    .map(|g| decode_polyline(g, 6))
                    .unwrap_or_default(),
            })
            .collect();
        out.push(Route {
            name,
            distance: r.get("distance").and_then(Json::f64).unwrap_or(0.0),
            time: r.get("duration").and_then(Json::f64).unwrap_or(0.0),
            points,
            steps,
        });
    }
    Ok(out)
}

/// The routes from `from` to `to`. Blocks.
fn find(
    from: Coordinate,
    to: Coordinate,
    walking: bool,
    alternatives: bool,
) -> std::result::Result<Vec<Route>, Failure> {
    let Some(base) = service::base_url("CERISE_ROUTER", OSRM_DEMO) else {
        return Err(Failure::Network);
    };
    let (base, profile) = match (walking, base == OSRM_DEMO) {
        (true, true) => (FOSSGIS_FOOT.to_owned(), "foot"),
        (true, false) => (base, "foot"),
        (false, _) => (base, "driving"),
    };
    let url = format!(
        "{base}/route/v1/{profile}/{:.6},{:.6};{:.6},{:.6}?overview=full&geometries=polyline6&steps=true&alternatives={alternatives}",
        from.longitude, from.latitude, to.longitude, to.latitude
    );
    routes(&service::get_json(&url)?)
}

fn polyline(m: &mut dyn Machine, points: &[Coordinate]) -> Result<Id> {
    let pts: Vec<MapPoint> = points.iter().map(|c| geometry::point_for(*c)).collect();
    super::overlay::new_shape(m, "MKPolyline", pts, Vec::new())
}

fn new_route(m: &mut dyn Machine, r: &Route, transport: u64) -> Result<Id> {
    let cls = objc::class_named("MKRoute").expect("MKRoute");
    let route = objc::send(m, cls, "new", &[])?;
    let line = polyline(m, &r.points)?;
    props::set_object(m, route, "polyline", line)?;
    props::set_object(m, route, "name", string(&r.name))?;
    props::set_raw(route, "distance", r.distance.to_bits());
    props::set_raw(route, "expectedTravelTime", r.time.to_bits());
    props::set_raw(route, "transportType", transport);
    props::set_object(
        m,
        route,
        "advisoryNotices",
        foundation::collections::array(&[]),
    )?;
    let step_cls = objc::class_named("MKRouteStep").expect("MKRouteStep");
    let mut steps = Vec::new();
    for s in &r.steps {
        let step = objc::send(m, step_cls, "new", &[])?;
        props::set_object(m, step, "instructions", string(&s.instructions))?;
        let line = polyline(m, &s.points)?;
        props::set_object(m, step, "polyline", line)?;
        props::set_raw(step, "distance", s.distance.to_bits());
        props::set_raw(step, "transportType", transport);
        steps.push(objc::autorelease(step));
    }
    props::set_object(m, route, "steps", foundation::collections::array(&steps))?;
    Ok(objc::autorelease(route))
}

fn setup_classes() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let nsobject = objc::class_named("NSObject").expect("NSObject");

    let request = define_class("MKDirectionsRequest", Some(nsobject), true);
    props::objects(
        request,
        &["source", "destination", "departureDate", "arrivalDate"],
    );
    props::scalars(
        request,
        &[("transportType", ANY), ("requestsAlternateRoutes", 0)],
    );
    im(request, "setSource:", |m| {
        let (obj, v) = (m.x(0), m.x(2));
        props::set_object(m, obj, "source", v)
    });
    im(request, "setDestination:", |m| {
        let (obj, v) = (m.x(0), m.x(2));
        props::set_object(m, obj, "destination", v)
    });
    cm(request, "isDirectionsRequestURL:", |m| ret(m, 0));

    let route = define_class("MKRoute", Some(nsobject), true);
    props::objects(route, &["polyline", "steps", "advisoryNotices", "name"]);
    props::doubles(route, &[("distance", 0.0), ("expectedTravelTime", 0.0)]);
    props::scalars(route, &[("transportType", AUTOMOBILE)]);

    let step = define_class("MKRouteStep", Some(nsobject), true);
    props::objects(step, &["instructions", "notice", "polyline"]);
    props::doubles(step, &[("distance", 0.0)]);
    props::scalars(step, &[("transportType", AUTOMOBILE)]);

    let response = define_class("MKDirectionsResponse", Some(nsobject), true);
    props::objects(response, &["source", "destination", "routes"]);

    let eta = define_class("MKETAResponse", Some(nsobject), true);
    props::objects(
        eta,
        &[
            "source",
            "destination",
            "expectedArrivalDate",
            "expectedDepartureDate",
        ],
    );
    props::doubles(eta, &[("expectedTravelTime", 0.0), ("distance", 0.0)]);
    props::scalars(eta, &[("transportType", AUTOMOBILE)]);

    let directions = define_class("MKDirections", Some(nsobject), true);
    props::objects(directions, &["_request"]);
    props::scalars(directions, &[("calculating", 0), ("_cancelled", 0)]);
    im(directions, "initWithRequest:", |m| {
        let (obj, req) = (m.x(0), m.x(2));
        let obj = objc::send(m, obj, "init", &[])?;
        if obj != 0 {
            props::set_object(m, obj, "_request", req)?;
        }
        ret(m, obj)
    });
    im(directions, "isCalculating", |m| {
        let v = props::get(m.x(0), "calculating");
        ret(m, v)
    });
    im(directions, "cancel", |m| {
        let d = m.x(0);
        if props::get(d, "calculating") != 0 {
            props::set_raw(d, "_cancelled", 1);
        }
        Ok(())
    });
    im(
        directions,
        "calculateDirectionsWithCompletionHandler:",
        |m| {
            let (d, h) = (m.x(0), m.x(2));
            calculate(m, d, h, false)
        },
    );
    im(directions, "calculateETAWithCompletionHandler:", |m| {
        let (d, h) = (m.x(0), m.x(2));
        calculate(m, d, h, true)
    });
}

fn calculate(m: &mut dyn Machine, directions: Id, handler: Id, eta: bool) -> Result<()> {
    if handler == 0 {
        return Ok(());
    }
    let req = props::get(directions, "_request");
    let (source, destination) = (props::get(req, "source"), props::get(req, "destination"));
    // No source means the device's location.
    let from = if source == 0 {
        let loc = crate::corelocation::current_location(m)?;
        crate::corelocation::coordinate(loc)
    } else {
        map_item_coordinate(m, source)?
    };
    let to = map_item_coordinate(m, destination)?;
    let transport = props::get(req, "transportType");
    let walking = transport & AUTOMOBILE == 0 && transport & WALKING != 0;
    let alternatives = props::get(req, "requestsAlternateRoutes") != 0;
    let (Some(from), Some(to)) = (from, to) else {
        let e = crate::foundation::error::error(m, "MKErrorDomain", MK_DIRECTIONS_NOT_FOUND, None)?;
        return crate::blocks::invoke(m, handler, &[0, e]);
    };
    if props::get(directions, "calculating") != 0 {
        let e = crate::foundation::error::error(m, "MKErrorDomain", MK_SERVER_FAILURE, None)?;
        return crate::blocks::invoke(m, handler, &[0, e]);
    }
    props::set_raw(directions, "calculating", 1);
    let handler = crate::blocks::copy(m, handler)?;
    objc::retain(directions);
    let mode = if walking { WALKING } else { AUTOMOBILE };
    service::in_background(
        move || find(from, to, walking, alternatives && !eta),
        move |m, found| {
            let cancelled = props::get(directions, "_cancelled") != 0;
            props::set_raw(directions, "calculating", 0);
            props::set_raw(directions, "_cancelled", 0);
            let req = props::get(directions, "_request");
            let r = match found {
                Ok(routes) if !routes.is_empty() && !cancelled => {
                    let source = match props::get(req, "source") {
                        0 => {
                            let cls = objc::class_named("MKMapItem").expect("MKMapItem");
                            objc::send(m, cls, "mapItemForCurrentLocation", &[])?
                        }
                        s => s,
                    };
                    let destination = props::get(req, "destination");
                    let resp = if eta {
                        let cls = objc::class_named("MKETAResponse").expect("MKETAResponse");
                        let resp = objc::send(m, cls, "new", &[])?;
                        let r = &routes[0];
                        props::set_raw(resp, "expectedTravelTime", r.time.to_bits());
                        props::set_raw(resp, "distance", r.distance.to_bits());
                        props::set_raw(resp, "transportType", mode);
                        let now = crate::host::platform::since_epoch().as_secs_f64();
                        let date_cls = objc::class_named("NSDate").expect("NSDate");
                        let dep = objc::send_f(
                            m,
                            date_cls,
                            "dateWithTimeIntervalSince1970:",
                            &[],
                            &[now],
                        )?;
                        let arr = objc::send_f(
                            m,
                            date_cls,
                            "dateWithTimeIntervalSince1970:",
                            &[],
                            &[now + r.time],
                        )?;
                        props::set_object(m, resp, "expectedDepartureDate", dep)?;
                        props::set_object(m, resp, "expectedArrivalDate", arr)?;
                        resp
                    } else {
                        let cls = objc::class_named("MKDirectionsResponse")
                            .expect("MKDirectionsResponse");
                        let resp = objc::send(m, cls, "new", &[])?;
                        let mut list = Vec::new();
                        for r in &routes {
                            list.push(new_route(m, r, mode)?);
                        }
                        props::set_object(
                            m,
                            resp,
                            "routes",
                            foundation::collections::array(&list),
                        )?;
                        resp
                    };
                    props::set_object(m, resp, "source", source)?;
                    props::set_object(m, resp, "destination", destination)?;
                    crate::blocks::invoke(m, handler, &[objc::autorelease(resp), 0])
                }
                other => {
                    let code = match other {
                        Err(_) => MK_SERVER_FAILURE,
                        _ => MK_DIRECTIONS_NOT_FOUND,
                    };
                    let e = crate::foundation::error::error(m, "MKErrorDomain", code, None)?;
                    crate::blocks::invoke(m, handler, &[0, e])
                }
            };
            crate::blocks::release(m, handler)?;
            objc::release(m, directions)?;
            r
        },
    );
    Ok(())
}

pub(super) fn setup() {
    setup_classes();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::json;

    #[test]
    fn decodes_google_example_polyline() {
        // The example in Google's encoded polyline documentation.
        let p = decode_polyline("_p~iF~ps|U_ulLnnqC_mqNvxq`@", 5);
        let want = [(38.5, -120.2), (40.7, -120.95), (43.252, -126.453)];
        assert_eq!(p.len(), 3);
        for (c, (lat, lon)) in p.iter().zip(want) {
            assert!((c.latitude - lat).abs() < 1e-9 && (c.longitude - lon).abs() < 1e-9);
        }
    }

    #[test]
    fn reads_an_osrm_route() {
        let j = json::parse(
            r#"{"code":"Ok","routes":[{"distance":2914.8,"duration":296.3,
            "geometry":"_p~iF~ps|U_ulLnnqC","legs":[{"summary":"Wolfe Road","steps":[
            {"name":"Infinite Loop","distance":72,"geometry":"","maneuver":{"type":"depart"}},
            {"name":"Wolfe Road","distance":800,"geometry":"","maneuver":{"type":"turn","modifier":"left"}},
            {"name":"","distance":0,"geometry":"","maneuver":{"type":"arrive"}}]}]}]}"#,
        )
        .unwrap();
        let r = routes(&j).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].name, "Wolfe Road");
        assert_eq!(r[0].distance, 2914.8);
        let steps: Vec<&str> = r[0].steps.iter().map(|s| s.instructions.as_str()).collect();
        assert_eq!(
            steps,
            [
                "Start on Infinite Loop",
                "Turn left onto Wolfe Road",
                "Arrive at the destination"
            ]
        );
    }

    #[test]
    fn no_route_is_no_routes() {
        let j = json::parse(r#"{"code":"NoRoute","message":"none"}"#).unwrap();
        assert_eq!(routes(&j), Ok(Vec::new()));
    }
}
