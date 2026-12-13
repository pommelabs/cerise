//! Requests to the free web services behind geocoding, search and
//! directions, made off the app's thread.
//!
//! The public services ask clients to identify themselves and to send at
//! most one request a second (Nominatim's usage policy, and the OSRM demo
//! server's), so requests here go one at a time, a second apart, with a
//! `User-Agent` naming cerise. Answers are kept for the run, so asking the
//! same thing twice asks the service once.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use cerise_abi::{Machine, Result};

use crate::foundation::json::{self, Json};

pub(super) const USER_AGENT: &str = "cerise-mapkit/1.0 (+https://github.com/pommelabs/cerise)";

/// The least time between two requests, in seconds.
const SPACING: f64 = 1.0;

/// Why a request failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Failure {
    /// The service couldn't be reached, or answered with an error.
    Network,
    /// The answer wasn't what the service sends.
    BadAnswer,
}

/// The time of the last request, which also makes requests take turns.
static LAST: Mutex<f64> = Mutex::new(0.0);
static ANSWERS: LazyLock<Mutex<HashMap<String, Json>>> = LazyLock::new(Default::default);

fn now() -> f64 {
    crate::host::platform::since_epoch().as_secs_f64()
}

/// GETs `url` and parses its JSON answer. Blocks: call it off the app's
/// thread.
pub(super) fn get_json(url: &str) -> std::result::Result<Json, Failure> {
    if let Some(j) = ANSWERS.lock().unwrap().get(url) {
        return Ok(j.clone());
    }
    let body = {
        let mut last = LAST.lock().unwrap();
        let wait = *last + SPACING - now();
        if wait > 0.0 {
            std::thread::sleep(std::time::Duration::from_secs_f64(wait));
        }
        let r = fetch(url);
        *last = now();
        r?
    };
    let text = String::from_utf8_lossy(&body);
    let j = json::parse(&text).ok_or(Failure::BadAnswer)?;
    ANSWERS.lock().unwrap().insert(url.to_owned(), j.clone());
    Ok(j)
}

fn fetch(url: &str) -> std::result::Result<Vec<u8>, Failure> {
    use crate::host::http::{Cancel, Event, Request};
    let request = Request {
        method: "GET".into(),
        url: url.to_owned(),
        headers: vec![
            ("User-Agent".into(), USER_AGENT.into()),
            ("Accept".into(), "application/json".into()),
            ("Accept-Language".into(), "en".into()),
        ],
        body: None,
        timeout: 30.0,
    };
    let mut status = 0;
    let mut body = Vec::new();
    let r = crate::host::current()
        .http()
        .run(&request, &Cancel::default(), &mut |e| match e {
            Event::Head(h) => status = h.status,
            Event::Data(d) => body.extend_from_slice(&d),
            _ => {}
        });
    if r.is_err() || !(200..300).contains(&status) {
        return Err(Failure::Network);
    }
    Ok(body)
}

/// Runs `work` on a thread of its own, then `done` with its result on the
/// main queue.
pub(super) fn in_background<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    done: impl FnOnce(&mut dyn Machine, T) -> Result<()> + Send + 'static,
) {
    crate::host::platform::spawn("com.apple.MapKit.service", move || {
        let v = work();
        let job: crate::dispatch::HostJob = Box::new(move |m| done(m, v));
        if let Err(e) = crate::dispatch::async_host(crate::dispatch::main_queue(), job) {
            crate::host::current()
                .environment()
                .log(&format!("cerise: can't deliver a MapKit answer: {e:?}"));
        }
    });
}

/// `s`, escaped for a URL's query.
pub(super) fn query_escape(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// A service's base URL from `setting`, or `default`; `None` when the
/// setting is `off`.
pub(super) fn base_url(setting: &str, default: &str) -> Option<String> {
    let s = crate::host::setting(setting).unwrap_or_default();
    let s = s.trim();
    match s {
        "" => Some(default.to_owned()),
        "off" | "none" => None,
        _ => Some(s.trim_end_matches('/').to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_are_escaped() {
        assert_eq!(query_escape("Big Chicken, GA"), "Big+Chicken%2C+GA");
        assert_eq!(query_escape("café"), "caf%C3%A9");
    }
}
