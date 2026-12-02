//! NSHTTPCookie and NSHTTPCookieStorage, and the cookie handling URL
//! loading does with them: `Set-Cookie` headers are stored, and matching
//! cookies go out in a `Cookie` header (RFC 6265, simplified: no public
//! suffix list).
//!
//! The shared storage lives for the app's run; it isn't saved to disk.

use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use cerise_abi::{HostFn, Machine, Result};

use super::{collections, props, ret, string, string_value};
use crate::objc::{self, Class, Id};

/// One cookie.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cookie {
    pub name: String,
    pub value: String,
    /// Lowercase; a leading dot means subdomains match too.
    pub domain: String,
    pub path: String,
    pub secure: bool,
    pub http_only: bool,
    /// Seconds since 1970; `None` for a session cookie.
    pub expires: Option<f64>,
    pub same_site: Option<String>,
}

impl Cookie {
    fn expired(&self) -> bool {
        self.expires.is_some_and(|e| e <= now())
    }

    fn same(&self, other: &Cookie) -> bool {
        self.name == other.name && self.domain == other.domain && self.path == other.path
    }

    /// Whether it goes with a request to `url`.
    fn matches(&self, url: &str) -> bool {
        let p = super::url::parse(url);
        let host = p.host.unwrap_or_default().to_ascii_lowercase();
        let domain_ok = match self.domain.strip_prefix('.') {
            Some(d) => host == d || host.ends_with(&format!(".{d}")),
            None => host == self.domain,
        };
        let path = if p.path.is_empty() { "/" } else { &p.path };
        let path_ok = path == self.path
            || path.starts_with(&self.path)
                && (self.path.ends_with('/') || path[self.path.len()..].starts_with('/'));
        let secure_ok = !self.secure || p.scheme.as_deref() == Some("https");
        domain_ok && path_ok && secure_ok && !self.expired()
    }
}

fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

/// Parses one `Set-Cookie` value received from `url`.
pub fn parse_set_cookie(header: &str, url: &str) -> Option<Cookie> {
    let p = super::url::parse(url);
    let host = p.host.unwrap_or_default().to_ascii_lowercase();
    let mut parts = header.split(';');
    let (name, value) = parts.next()?.split_once('=')?;
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    // The default path is the request path up to its last slash.
    let default_path = match p.path.rfind('/') {
        Some(0) | None => "/".to_owned(),
        Some(i) => p.path[..i].to_owned(),
    };
    let mut c = Cookie {
        name: name.to_owned(),
        value: value.trim().trim_matches('"').to_owned(),
        domain: host.clone(),
        path: default_path,
        ..Default::default()
    };
    for attr in parts {
        let (k, v) = attr.split_once('=').unwrap_or((attr, ""));
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
        match k.as_str() {
            "domain" if !v.is_empty() => {
                let d = v.trim_start_matches('.').to_ascii_lowercase();
                // A server can't set cookies for another site.
                if host != d && !host.ends_with(&format!(".{d}")) {
                    return None;
                }
                c.domain = format!(".{d}");
            }
            "path" if v.starts_with('/') => c.path = v.to_owned(),
            "secure" => c.secure = true,
            "httponly" => c.http_only = true,
            "samesite" => c.same_site = Some(v.to_owned()),
            "max-age" => {
                if let Ok(s) = v.parse::<f64>() {
                    c.expires = Some(now() + s);
                }
            }
            "expires" if c.expires.is_none() => c.expires = parse_http_date(v),
            _ => {}
        }
    }
    Some(c)
}

/// `Wed, 21 Oct 2015 07:28:00 GMT` (and the `21-Oct-2015` form) as seconds
/// since 1970.
fn parse_http_date(s: &str) -> Option<f64> {
    let s = s.replace('-', " ");
    let mut it = s.split_whitespace().skip(1);
    let day: i64 = it.next()?.parse().ok()?;
    let month = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ]
    .iter()
    .position(|m| {
        it.clone()
            .next()
            .is_some_and(|x| x.to_ascii_lowercase().starts_with(m))
    })? as i64
        + 1;
    it.next();
    let mut year: i64 = it.next()?.parse().ok()?;
    if year < 100 {
        year += if year < 70 { 2000 } else { 1900 };
    }
    let mut hms = it.next()?.split(':').map(|x| x.parse::<i64>().ok());
    let (h, mi, se) = (hms.next()??, hms.next()??, hms.next()??);
    // Days from civil (Howard Hinnant's algorithm).
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some((days * 86400 + h * 3600 + mi * 60 + se) as f64)
}

crate::process_local! {
    /// The shared storage's cookies.
    static JAR: Mutex<Vec<Cookie>> = Mutex::new(Vec::new());
    static ACCEPT: Mutex<u64> = Mutex::new(ACCEPT_ONLY_FROM_MAIN_DOCUMENT_DOMAIN);
    static SHARED: Mutex<Id> = Mutex::new(0);
    static COOKIE_CLASS: crate::process::Cell<Class> = const { crate::process::Cell::new(0) };
}

const ACCEPT_NEVER: u64 = 1;
const ACCEPT_ONLY_FROM_MAIN_DOCUMENT_DOMAIN: u64 = 2;

/// Stores a cookie, replacing one with the same name, domain and path; an
/// expired one deletes it.
pub fn store(c: Cookie) {
    JAR.with(|j| {
        let mut j = j.lock().unwrap();
        j.retain(|o| !o.same(&c));
        if !c.expired() {
            j.push(c);
        }
    });
}

/// Stores the cookies a response from `url` sets, unless the policy says
/// never.
pub fn store_from_response(url: &str, headers: &[(String, String)]) {
    if ACCEPT.with(|a| *a.lock().unwrap()) == ACCEPT_NEVER {
        return;
    }
    for (k, v) in headers {
        if k.eq_ignore_ascii_case("set-cookie") {
            if let Some(c) = parse_set_cookie(v, url) {
                store(c);
            }
        }
    }
}

/// The cookies to send to `url`, longest path first.
pub fn for_url(url: &str) -> Vec<Cookie> {
    let mut v: Vec<Cookie> = JAR.with(|j| {
        j.lock()
            .unwrap()
            .iter()
            .filter(|c| c.matches(url))
            .cloned()
            .collect()
    });
    v.sort_by_key(|c| std::cmp::Reverse(c.path.len()));
    v
}

/// The `Cookie` header for `url`, if any cookie matches.
pub fn header_for(url: &str) -> Option<String> {
    let v = for_url(url);
    (!v.is_empty()).then(|| {
        v.iter()
            .map(|c| format!("{}={}", c.name, c.value))
            .collect::<Vec<_>>()
            .join("; ")
    })
}

// ---- NSHTTPCookie -------------------------------------------------------------------

const NAME: &str = "Name";
const VALUE: &str = "Value";
const DOMAIN: &str = "Domain";
const PATH: &str = "Path";
const SECURE: &str = "Secure";
const EXPIRES: &str = "Expires";
const MAX_AGE: &str = "Max-Age";
const ORIGIN_URL: &str = "OriginURL";
const HTTP_ONLY: &str = "HttpOnly";
const SAME_SITE: &str = "SameSite";

fn cookie_class() -> Class {
    COOKIE_CLASS.with(|c| c.get())
}

/// An autoreleased NSHTTPCookie for `c`.
fn object(c: &Cookie) -> Id {
    let obj = objc::create_instance(cookie_class());
    objc::payload(obj, |d: &mut CookieData| d.0 = c.clone());
    objc::autorelease(obj)
}

#[derive(Default)]
struct CookieData(Cookie);

impl objc::Payload for CookieData {
    fn references(&self) -> Vec<Id> {
        Vec::new()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn cookie_of(obj: Id) -> Cookie {
    objc::try_payload(obj, |d: &mut CookieData| d.0.clone()).unwrap_or_default()
}

/// A cookie from an `NSHTTPCookie` properties dictionary, or `None` when a
/// required key is missing, as `+cookieWithProperties:` returns nil.
fn from_properties(m: &mut dyn Machine, props_dict: Id) -> Result<Option<Cookie>> {
    let mut get = |k: &str| -> Result<Option<Id>> { collections::lookup(m, props_dict, string(k)) };
    let text = |v: Option<Id>| v.and_then(string_value);
    let name = text(get(NAME)?);
    let value = text(get(VALUE)?);
    let origin = get(ORIGIN_URL)?;
    let domain = text(get(DOMAIN)?);
    let path = text(get(PATH)?);
    let secure = text(get(SECURE)?);
    let expires = get(EXPIRES)?;
    let max_age = text(get(MAX_AGE)?);
    let http_only = text(get(HTTP_ONLY)?);
    let same_site = text(get(SAME_SITE)?);
    let (Some(name), Some(value)) = (name, value) else {
        return Ok(None);
    };
    let domain = match domain {
        Some(d) => d.to_ascii_lowercase(),
        None => match origin {
            Some(o) => {
                let s = if super::url::url_string(o).is_empty() {
                    string_value(o).unwrap_or_default()
                } else {
                    super::url::url_string(o)
                };
                super::url::parse(&s)
                    .host
                    .unwrap_or_default()
                    .to_ascii_lowercase()
            }
            None => return Ok(None),
        },
    };
    let expires = match (max_age.and_then(|s| s.parse::<f64>().ok()), expires) {
        (Some(s), _) => Some(now() + s),
        (None, Some(d)) if d != 0 => {
            objc::send_f(m, d, "timeIntervalSince1970", &[], &[])?;
            Some(m.d(0))
        }
        _ => None,
    };
    let truthy = |v: Option<String>| {
        v.is_some_and(|s| !s.is_empty() && !s.eq_ignore_ascii_case("false") && s != "0")
    };
    Ok(Some(Cookie {
        name,
        value,
        domain,
        path: path.unwrap_or_else(|| "/".into()),
        secure: truthy(secure),
        http_only: truthy(http_only),
        expires,
        same_site,
    }))
}

fn properties(m: &mut dyn Machine, c: &Cookie) -> Result<Id> {
    let mut e = vec![
        (string(NAME), string(&c.name)),
        (string(VALUE), string(&c.value)),
        (string(DOMAIN), string(&c.domain)),
        (string(PATH), string(&c.path)),
    ];
    if c.secure {
        e.push((string(SECURE), string("TRUE")));
    }
    if c.http_only {
        e.push((string(HTTP_ONLY), string("TRUE")));
    }
    if let Some(t) = c.expires {
        let date_cls = objc::class_named("NSDate").unwrap_or(0);
        let d = objc::send_f(m, date_cls, "dateWithTimeIntervalSince1970:", &[], &[t])?;
        e.push((string(EXPIRES), d));
    }
    collections::dictionary(m, &e)
}

fn array_of(cookies: &[Cookie]) -> Id {
    let objs: Vec<Id> = cookies.iter().map(object).collect();
    super::array(&objs)
}

fn url_arg(obj: Id) -> String {
    let s = super::url::url_string(obj);
    if s.is_empty() {
        string_value(obj).unwrap_or_default()
    } else {
        s
    }
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cookie = define_class("NSHTTPCookie", Some(nsobject), false);
    COOKIE_CLASS.with(|c| c.set(cookie));
    for (sel, f) in [
        (
            "cookieWithProperties:",
            (|m| {
                let p = m.x(2);
                let c = from_properties(m, p)?;
                ret(m, c.as_ref().map_or(0, object))
            }) as HostFn,
        ),
        ("cookiesWithResponseHeaderFields:forURL:", |m| {
            let (fields, url) = (m.x(2), m.x(3));
            let url = url_arg(url);
            let mut v = Vec::new();
            for (k, val) in collections::entries(fields) {
                let (Some(k), Some(val)) = (string_value(k), string_value(val)) else {
                    continue;
                };
                if k.eq_ignore_ascii_case("set-cookie") {
                    // Several cookies may be folded into one field.
                    for part in split_set_cookie(&val) {
                        v.extend(parse_set_cookie(&part, &url));
                    }
                }
            }
            ret(m, array_of(&v))
        }),
        ("requestHeaderFieldsWithCookies:", |m| {
            let list = m.x(2);
            let pairs: Vec<String> = collections::items(list)
                .into_iter()
                .map(cookie_of)
                .map(|c| format!("{}={}", c.name, c.value))
                .collect();
            let d = if pairs.is_empty() {
                collections::dictionary(m, &[])?
            } else {
                collections::dictionary(m, &[(string("Cookie"), string(&pairs.join("; ")))])?
            };
            ret(m, d)
        }),
    ] {
        cm(cookie, sel, f);
    }
    for (sel, f) in [
        (
            "initWithProperties:",
            (|m| {
                let (obj, p) = (m.x(0), m.x(2));
                match from_properties(m, p)? {
                    Some(c) => {
                        objc::payload(obj, |d: &mut CookieData| d.0 = c);
                        ret(m, obj)
                    }
                    None => {
                        objc::release(m, obj)?;
                        ret(m, 0)
                    }
                }
            }) as HostFn,
        ),
        ("name", |m| {
            let c = m.x(0);
            ret(m, string(&cookie_of(c).name))
        }),
        ("value", |m| {
            let c = m.x(0);
            ret(m, string(&cookie_of(c).value))
        }),
        ("domain", |m| {
            let c = m.x(0);
            ret(m, string(&cookie_of(c).domain))
        }),
        ("path", |m| {
            let c = m.x(0);
            ret(m, string(&cookie_of(c).path))
        }),
        ("isSecure", |m| {
            let c = m.x(0);
            ret(m, cookie_of(c).secure as u64)
        }),
        ("isHTTPOnly", |m| {
            let c = m.x(0);
            ret(m, cookie_of(c).http_only as u64)
        }),
        ("isSessionOnly", |m| {
            let c = m.x(0);
            ret(m, cookie_of(c).expires.is_none() as u64)
        }),
        ("version", |m| ret(m, 0)),
        ("sameSitePolicy", |m| {
            let s = cookie_of(m.x(0)).same_site;
            ret(m, s.map_or(0, |s| string(&s)))
        }),
        ("expiresDate", |m| {
            let Some(t) = cookie_of(m.x(0)).expires else {
                return ret(m, 0);
            };
            let date_cls = objc::class_named("NSDate").unwrap_or(0);
            let d = objc::send_f(m, date_cls, "dateWithTimeIntervalSince1970:", &[], &[t])?;
            ret(m, d)
        }),
        ("properties", |m| {
            let c = cookie_of(m.x(0));
            let d = properties(m, &c)?;
            ret(m, d)
        }),
        ("isEqual:", |m| {
            let (a, b) = (m.x(0), m.x(2));
            let eq = b != 0
                && objc::is_subclass(objc::isa(b), cookie_class())
                && cookie_of(a).same(&cookie_of(b));
            ret(m, eq as u64)
        }),
        ("hash", |m| {
            let c = cookie_of(m.x(0));
            ret(
                m,
                collections::string_hash(&format!("{}{}{}", c.name, c.domain, c.path)),
            )
        }),
        ("description", |m| {
            let c = cookie_of(m.x(0));
            let s = format!(
                "<NSHTTPCookie name:{} value:{} domain:{} path:{}>",
                c.name, c.value, c.domain, c.path
            );
            ret(m, string(&s))
        }),
    ] {
        im(cookie, sel, f);
    }

    let storage = define_class("NSHTTPCookieStorage", Some(nsobject), false);
    cm(storage, "sharedHTTPCookieStorage", |m| {
        let cls = m.x(0);
        let s = SHARED.with(|s| {
            let mut s = s.lock().unwrap();
            if *s == 0 {
                *s = objc::make_immortal(objc::create_instance(cls));
            }
            *s
        });
        ret(m, s)
    });
    cm(
        storage,
        "sharedCookieStorageForGroupContainerIdentifier:",
        |m| {
            let cls = m.x(0);
            let s = objc::send(m, cls, "sharedHTTPCookieStorage", &[])?;
            ret(m, s)
        },
    );
    for (sel, f) in [
        (
            "cookies",
            (|m| {
                let all = JAR.with(|j| j.lock().unwrap().clone());
                ret(m, array_of(&all))
            }) as HostFn,
        ),
        ("cookiesForURL:", |m| {
            let url = url_arg(m.x(2));
            ret(m, array_of(&for_url(&url)))
        }),
        ("setCookie:", |m| {
            if ACCEPT.with(|a| *a.lock().unwrap()) != ACCEPT_NEVER {
                store(cookie_of(m.x(2)));
            }
            Ok(())
        }),
        ("setCookies:forURL:mainDocumentURL:", |m| {
            if ACCEPT.with(|a| *a.lock().unwrap()) != ACCEPT_NEVER {
                for c in collections::items(m.x(2)) {
                    store(cookie_of(c));
                }
            }
            Ok(())
        }),
        ("deleteCookie:", |m| {
            let c = cookie_of(m.x(2));
            JAR.with(|j| j.lock().unwrap().retain(|o| !o.same(&c)));
            Ok(())
        }),
        ("removeCookiesSinceDate:", |m| {
            // Creation dates aren't kept: everything goes.
            let _ = m.x(2);
            JAR.with(|j| j.lock().unwrap().clear());
            Ok(())
        }),
        ("cookieAcceptPolicy", |m| {
            ret(m, ACCEPT.with(|a| *a.lock().unwrap()))
        }),
        ("setCookieAcceptPolicy:", |m| {
            let p = m.x(2);
            ACCEPT.with(|a| *a.lock().unwrap() = p);
            Ok(())
        }),
        ("sortedCookiesUsingDescriptors:", |m| {
            // Unsorted: the descriptors are ignored.
            let all = JAR.with(|j| j.lock().unwrap().clone());
            ret(m, array_of(&all))
        }),
        ("getCookiesForTask:completionHandler:", |m| {
            let (task, h) = (m.x(2), m.x(3));
            let req = props::get(task, "currentRequest");
            let url = props::get(req, "URL");
            let list = array_of(&for_url(&url_arg(url)));
            crate::blocks::invoke(m, h, &[list])
        }),
        ("storeCookies:forTask:", |m| {
            for c in collections::items(m.x(2)) {
                store(cookie_of(c));
            }
            Ok(())
        }),
    ] {
        im(storage, sel, f);
    }
}

/// Splits a `Set-Cookie` field that folds several cookies together with
/// commas, without splitting the comma inside an `Expires` date.
fn split_set_cookie(v: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let parts: Vec<&str> = v.split(',').collect();
    let mut i = 0;
    while i < parts.len() {
        cur.push_str(parts[i]);
        let lower = cur.to_ascii_lowercase();
        let in_expires = lower
            .rfind("expires=")
            .is_some_and(|p| !lower[p..].contains(';') && lower[p..].len() < 14);
        if in_expires && i + 1 < parts.len() {
            cur.push(',');
        } else {
            out.push(std::mem::take(&mut cur).trim().to_owned());
        }
        i += 1;
    }
    out.into_iter().filter(|s| !s.is_empty()).collect()
}

pub(crate) fn data() -> Vec<(&'static str, u64)> {
    super::string_constants(&[
        ("_NSHTTPCookieName", NAME),
        ("_NSHTTPCookieValue", VALUE),
        ("_NSHTTPCookieDomain", DOMAIN),
        ("_NSHTTPCookiePath", PATH),
        ("_NSHTTPCookieSecure", SECURE),
        ("_NSHTTPCookieExpires", EXPIRES),
        ("_NSHTTPCookieMaximumAge", MAX_AGE),
        ("_NSHTTPCookieOriginURL", ORIGIN_URL),
        ("_NSHTTPCookieVersion", "Version"),
        ("_NSHTTPCookieDiscard", "Discard"),
        ("_NSHTTPCookieComment", "Comment"),
        ("_NSHTTPCookieCommentURL", "CommentURL"),
        ("_NSHTTPCookiePort", "Port"),
        ("_NSHTTPCookieSameSitePolicy", SAME_SITE),
        ("_NSHTTPCookieSameSiteLax", "lax"),
        ("_NSHTTPCookieSameSiteStrict", "strict"),
        (
            "_NSHTTPCookieManagerCookiesChangedNotification",
            "NSHTTPCookieManagerCookiesChangedNotification",
        ),
        (
            "_NSHTTPCookieManagerAcceptPolicyChangedNotification",
            "NSHTTPCookieManagerAcceptPolicyChangedNotification",
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_cookie_defaults_and_matching() {
        let c = parse_set_cookie(
            "sid=abc; Path=/; HttpOnly",
            "https://api.example.com/v1/login",
        )
        .unwrap();
        assert_eq!(c.domain, "api.example.com");
        assert!(c.http_only);
        assert!(c.matches("https://api.example.com/other"));
        assert!(!c.matches("https://example.com/"));
        let d =
            parse_set_cookie("a=1; Domain=example.com", "https://api.example.com/v1/x").unwrap();
        assert_eq!(d.domain, ".example.com");
        assert_eq!(d.path, "/v1");
        assert!(d.matches("http://www.example.com/v1/y"));
        assert!(!d.matches("http://www.example.com/v2"));
        assert!(parse_set_cookie("a=1; Domain=evil.com", "https://example.com/").is_none());
    }

    #[test]
    fn dates() {
        assert_eq!(
            parse_http_date("Wed, 21 Oct 2015 07:28:00 GMT"),
            Some(1445412480.0)
        );
        assert_eq!(
            parse_http_date("Wed, 21-Oct-2015 07:28:00 GMT"),
            Some(1445412480.0)
        );
    }

    #[test]
    fn folded_set_cookie() {
        assert_eq!(
            split_set_cookie("a=1; Expires=Wed, 21 Oct 2015 07:28:00 GMT, b=2"),
            vec!["a=1; Expires=Wed, 21 Oct 2015 07:28:00 GMT", "b=2"]
        );
    }
}
