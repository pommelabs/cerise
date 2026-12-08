//! NSURLComponents and NSURLQueryItem (RFC 3986).
//!
//! Components are kept percent-encoded, as in the URL string; the plain
//! accessors decode on the way out and encode on the way in with the
//! characters each component allows. Parsing percent-encodes characters a
//! URL can't hold (a space becomes `%20`), as iOS 17 and later do.
//!
//! This is the one URL parser: NSURL parses and normalises its strings
//! with it too, as on iOS, where both follow RFC 3986.

use cerise_abi::{HostFn, Machine, Result};

use super::value::{number, number_value, Number};
use super::{collections, props, string, string_value};
use crate::objc::{self, Class, Id};

/// The parts of a URL, percent-encoded.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Components {
    pub scheme: Option<String>,
    pub user: Option<String>,
    pub password: Option<String>,
    pub host: Option<String>,
    pub port: Option<i64>,
    /// The port as the parsed string wrote it ("" for `host:`, or with
    /// leading zeros), kept while it still names `port`.
    pub port_text: Option<String>,
    pub path: String,
    pub query: Option<String>,
    pub fragment: Option<String>,
}

const UNRESERVED: &str = "-._~";
const SUB_DELIMS: &str = "!$&'()*+,;=";

/// Characters a component keeps as they are.
#[derive(Clone, Copy)]
pub(crate) enum Part {
    User,
    Password,
    Host,
    Path,
    Query,
    Fragment,
    /// A query item's name or value: the query's characters but `&`, `=`
    /// and `+`.
    QueryItem,
}

fn allowed(c: u8, part: Part) -> bool {
    let c = c as char;
    if c.is_ascii_alphanumeric() || UNRESERVED.contains(c) {
        return true;
    }
    match part {
        Part::User | Part::Password => SUB_DELIMS.contains(c),
        Part::Host => SUB_DELIMS.contains(c) || "[]:".contains(c),
        Part::Path => SUB_DELIMS.contains(c) || ":@/".contains(c),
        Part::Query | Part::Fragment => SUB_DELIMS.contains(c) || ":@/?".contains(c),
        Part::QueryItem => (SUB_DELIMS.contains(c) && !"&=+".contains(c)) || ":@/?".contains(c),
    }
}

/// Percent-encodes every byte of `s` that `part` doesn't allow.
pub(crate) fn encode(s: &str, part: Part) -> String {
    let mut out = String::with_capacity(s.len());
    for &b in s.as_bytes() {
        if allowed(b, part) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Percent-encodes the bytes of an already-encoded component that a URL
/// can't hold, keeping valid `%XX` escapes and the characters `part`
/// allows or that are reserved delimiters inside it.
fn encode_invalid(s: &str, part: Part, keep: &str) -> String {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'%'
            && i + 2 < b.len()
            && b[i + 1].is_ascii_hexdigit()
            && b[i + 2].is_ascii_hexdigit()
        {
            out.push_str(&s[i..i + 3]);
            i += 3;
            continue;
        }
        if allowed(c, part) || keep.contains(c as char) {
            out.push(c as char);
        } else {
            out.push_str(&format!("%{c:02X}"));
        }
        i += 1;
    }
    out
}

/// Decodes the `%XX` escapes of a URL component, leaving any `%` that
/// doesn't start one as it is.
pub(crate) fn percent_decode(s: &str) -> String {
    String::from_utf8_lossy(&percent_decode_bytes(s, "")).into_owned()
}

/// A path, decoded as NSURL's and NSURLComponents' `path` decode it: every
/// escape but `%2F`, which would otherwise read as a separator.
pub(crate) fn decode_path(s: &str) -> String {
    String::from_utf8_lossy(&percent_decode_bytes(s, "/")).into_owned()
}

/// The bytes of `s` with its `%XX` escapes decoded, except those that
/// decode to a character in `keep`.
pub(crate) fn percent_decode_bytes(s: &str, keep: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                if keep.as_bytes().contains(&v) {
                    out.extend_from_slice(&b[i..i + 3]);
                } else {
                    out.push(v);
                }
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

/// A file-system path as `fileURLWithPath:` writes it into a URL: the
/// path's characters, with `;` escaped too.
pub(crate) fn encode_file_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for &b in path.as_bytes() {
        if b != b';' && allowed(b, Part::Path) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Whether `host` (outside brackets) has only characters a host can: those
/// it allows, escapes, and non-ASCII (which is escaped). iOS rejects a URL
/// whose host has a space or other ASCII it doesn't allow.
fn valid_host(host: &str) -> bool {
    host.bytes()
        .all(|b| !b.is_ascii() || b == b'%' || allowed(b, Part::Host))
}

impl Components {
    /// Parses a URL string; `None` if it can't be one (a bad scheme or
    /// port).
    pub(crate) fn parse(s: &str) -> Option<Components> {
        let mut c = Components::default();
        let mut rest = s;
        if let Some(i) = rest.find('#') {
            c.fragment = Some(encode_invalid(&rest[i + 1..], Part::Fragment, ""));
            rest = &rest[..i];
        }
        if let Some(i) = rest.find('?') {
            c.query = Some(encode_invalid(&rest[i + 1..], Part::Query, ""));
            rest = &rest[..i];
        }
        if let Some(i) = rest.find(':') {
            let scheme = &rest[..i];
            let before_path = !scheme.contains('/');
            if before_path {
                let valid = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
                    && scheme
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c));
                if valid {
                    c.scheme = Some(scheme.to_owned());
                    rest = &rest[i + 1..];
                }
            }
        }
        if let Some(after) = rest.strip_prefix("//") {
            let end = after.find('/').unwrap_or(after.len());
            let authority = &after[..end];
            rest = &after[end..];
            let (userinfo, hostport) = match authority.rfind('@') {
                Some(i) => (Some(&authority[..i]), &authority[i + 1..]),
                None => (None, authority),
            };
            if let Some(u) = userinfo {
                match u.split_once(':') {
                    Some((user, password)) => {
                        c.user = Some(encode_invalid(user, Part::User, ""));
                        c.password = Some(encode_invalid(password, Part::Password, ":"));
                    }
                    None => c.user = Some(encode_invalid(u, Part::User, "")),
                }
            }
            let (host, port) = if hostport.starts_with('[') {
                let i = hostport.find(']')?;
                (&hostport[..=i], hostport[i + 1..].strip_prefix(':'))
            } else {
                match hostport.rsplit_once(':') {
                    Some((h, p)) => (h, Some(p)),
                    None => (hostport, None),
                }
            };
            if !host.starts_with('[') && !valid_host(host) {
                return None;
            }
            c.host = Some(encode_invalid(host, Part::Host, ""));
            if let Some(p) = port {
                if !p.is_empty() {
                    if !p.bytes().all(|b| b.is_ascii_digit()) {
                        return None;
                    }
                    c.port = Some(p.parse().ok()?);
                }
                c.port_text = Some(p.to_owned());
            }
        }
        c.path = encode_invalid(rest, Part::Path, "");
        Some(c)
    }

    fn has_authority(&self) -> bool {
        self.host.is_some()
            || self.user.is_some()
            || self.password.is_some()
            || self.port.is_some()
            || self.port_text.is_some()
    }

    /// The URL string, with the ranges of its parts (start, length) in
    /// the order scheme, user, password, host, port, path, query,
    /// fragment.
    pub(crate) fn string_and_ranges(&self) -> (String, [Option<(usize, usize)>; 8]) {
        let mut s = String::new();
        let mut ranges = [None; 8];
        let mut put = |s: &mut String, i: usize, text: &str| {
            ranges[i] = Some((s.len(), text.len()));
            s.push_str(text);
        };
        if let Some(scheme) = &self.scheme {
            put(&mut s, 0, scheme);
            s.push(':');
        }
        if self.has_authority() {
            s.push_str("//");
            if let Some(user) = &self.user {
                put(&mut s, 1, user);
            }
            if let Some(password) = &self.password {
                s.push(':');
                put(&mut s, 2, password);
            }
            if self.user.is_some() || self.password.is_some() {
                s.push('@');
            }
            if let Some(host) = &self.host {
                put(&mut s, 3, host);
            }
            match (self.port_text.as_deref(), self.port) {
                (Some(""), None) => s.push(':'),
                (Some(t), Some(port)) if t.parse::<i64>().ok() == Some(port) => {
                    s.push(':');
                    put(&mut s, 4, t);
                }
                (_, Some(port)) => {
                    s.push(':');
                    put(&mut s, 4, &port.to_string());
                }
                _ => {}
            }
        }
        put(&mut s, 5, &self.path.clone());
        if let Some(q) = &self.query {
            s.push('?');
            put(&mut s, 6, q);
        }
        if let Some(f) = &self.fragment {
            s.push('#');
            put(&mut s, 7, f);
        }
        (s, ranges)
    }

    /// The URL string, or `None` when the parts can't make one (a path
    /// that doesn't start with "/" after an authority, or one whose first
    /// segment holds a colon without a scheme or authority).
    pub(crate) fn string(&self) -> Option<String> {
        if self.has_authority() && !self.path.is_empty() && !self.path.starts_with('/') {
            return None;
        }
        if !self.has_authority() && self.path.starts_with("//") {
            return None;
        }
        if self.scheme.is_none() && !self.has_authority() {
            let first = self.path.split('/').next().unwrap_or("");
            if first.contains(':') {
                return None;
            }
        }
        Some(self.string_and_ranges().0)
    }
}

/// Splits an encoded query into its (encoded) items.
pub(crate) fn query_items(query: &str) -> Vec<(String, Option<String>)> {
    if query.is_empty() {
        return Vec::new();
    }
    query
        .split('&')
        .map(|item| match item.split_once('=') {
            Some((n, v)) => (n.to_owned(), Some(v.to_owned())),
            None => (item.to_owned(), None),
        })
        .collect()
}

// ---- The classes --------------------------------------------------------------

const FIELDS: [&str; 8] = [
    "scheme", "user", "password", "host", "port", "path", "query", "fragment",
];

crate::process_local! {
    static CLASSES: crate::process::Cell<(Class, Class)> = const { crate::process::Cell::new((0, 0)) };
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn text(obj: Id) -> Option<String> {
    string_value(obj)
}

fn opt_string(s: Option<&str>) -> Id {
    s.map(string).unwrap_or(0)
}

/// The components an NSURLComponents holds.
fn get(obj: Id) -> Components {
    let s = |name: &str| text(props::get(obj, &format!("_{name}")));
    Components {
        scheme: s("scheme"),
        user: s("user"),
        password: s("password"),
        host: s("host"),
        port: number_value(props::get(obj, "_port")).map(|n| n.as_f64() as i64),
        port_text: s("portText"),
        path: s("path").unwrap_or_default(),
        query: s("query"),
        fragment: s("fragment"),
    }
}

fn set(m: &mut dyn Machine, obj: Id, c: &Components) -> Result<()> {
    let values = [
        c.scheme.as_deref(),
        c.user.as_deref(),
        c.password.as_deref(),
        c.host.as_deref(),
        None,
        Some(c.path.as_str()),
        c.query.as_deref(),
        c.fragment.as_deref(),
    ];
    for (name, v) in FIELDS.iter().zip(values) {
        if *name == "port" {
            continue;
        }
        props::set_object(m, obj, &format!("_{name}"), opt_string(v))?;
    }
    props::set_object(m, obj, "_portText", opt_string(c.port_text.as_deref()))?;
    let port = c.port.map(|p| number(Number::int(p))).unwrap_or(0);
    props::set_object(m, obj, "_port", port)
}

fn update(m: &mut dyn Machine, obj: Id, f: impl FnOnce(&mut Components)) -> Result<()> {
    let mut c = get(obj);
    f(&mut c);
    set(m, obj, &c)
}

fn init_with_string(m: &mut dyn Machine, obj: Id, s: Option<String>) -> Result<Id> {
    match s.as_deref().and_then(Components::parse) {
        Some(c) => {
            set(m, obj, &c)?;
            Ok(obj)
        }
        None => {
            objc::release(m, obj)?;
            Ok(0)
        }
    }
}

/// The string of an NSURL, made absolute if `resolve` asks.
fn url_text(m: &mut dyn Machine, url: Id, resolve: bool) -> Result<Option<String>> {
    if url == 0 {
        return Ok(None);
    }
    let sel = if resolve {
        "absoluteString"
    } else {
        "relativeString"
    };
    let s = objc::send(m, url, sel, &[])?;
    Ok(text(s))
}

fn make_item(cls: Class, m: &mut dyn Machine, name: Id, value: Id) -> Result<Id> {
    let obj = objc::create_instance(cls);
    props::set_object(m, obj, "name", name)?;
    props::set_object(m, obj, "value", value)?;
    Ok(obj)
}

fn items_array(
    m: &mut dyn Machine,
    items: Vec<(String, Option<String>)>,
    decode: bool,
) -> Result<Id> {
    let item_class = CLASSES.with(|c| c.get()).1;
    let mut objs = Vec::new();
    for (n, v) in items {
        let (n, v) = if decode {
            (percent_decode(&n), v.map(|v| percent_decode(&v)))
        } else {
            (n, v)
        };
        let item = make_item(item_class, m, string(&n), opt_string(v.as_deref()))?;
        objs.push(objc::autorelease(item));
    }
    Ok(collections::array(&objs))
}

/// The (name, value) pairs of an array of NSURLQueryItem.
fn items_of(array: Id) -> Vec<(String, Option<String>)> {
    collections::items(array)
        .into_iter()
        .map(|i| {
            (
                text(props::get(i, "name")).unwrap_or_default(),
                text(props::get(i, "value")),
            )
        })
        .collect()
}

fn join_items(items: &[(String, Option<String>)]) -> String {
    items
        .iter()
        .map(|(n, v)| match v {
            Some(v) => format!("{n}={v}"),
            None => n.clone(),
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn range(m: &mut dyn Machine, obj: Id, i: usize) -> Result<()> {
    let (_, ranges) = get(obj).string_and_ranges();
    let (loc, len) = ranges[i].map_or((i64::MAX as u64, 0), |(l, n)| (l as u64, n as u64));
    m.set_x(1, len);
    ret(m, loc)
}

/// A decoded getter for an encoded component.
macro_rules! decoded {
    ($field:ident) => {
        (|m: &mut dyn Machine| {
            let v = get(m.x(0)).$field.map(|s| percent_decode(&s));
            ret(m, opt_string(v.as_deref()))
        }) as HostFn
    };
}

/// An encoded getter.
macro_rules! encoded {
    ($field:ident) => {
        (|m: &mut dyn Machine| {
            let v = get(m.x(0)).$field;
            ret(m, opt_string(v.as_deref()))
        }) as HostFn
    };
}

/// A setter that encodes with `$part`'s characters.
macro_rules! set_decoded {
    ($field:ident, $part:expr) => {
        (|m: &mut dyn Machine| {
            let (obj, v) = (m.x(0), text(m.x(2)));
            update(m, obj, |c| c.$field = v.map(|v| encode(&v, $part)))
        }) as HostFn
    };
}

/// A setter for an already-encoded value.
macro_rules! set_encoded {
    ($field:ident) => {
        (|m: &mut dyn Machine| {
            let (obj, v) = (m.x(0), text(m.x(2)));
            update(m, obj, |c| c.$field = v)
        }) as HostFn
    };
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSURLComponents", Some(nsobject), true);
    props::copies(
        cls,
        &[
            "_scheme",
            "_user",
            "_password",
            "_host",
            "_path",
            "_query",
            "_fragment",
        ],
    );
    props::objects(cls, &["_port"]);
    let item = define_class("NSURLQueryItem", Some(nsobject), true);
    props::copies(item, &["name", "value"]);
    CLASSES.with(|c| c.set((cls, item)));

    for (sel, f) in [
        (
            "componentsWithString:",
            (|m: &mut dyn Machine| {
                let (cls, s) = (m.x(0), text(m.x(2)));
                let obj = objc::create_instance(cls);
                let v = init_with_string(m, obj, s)?;
                ret(m, objc::autorelease(v))
            }) as HostFn,
        ),
        ("componentsWithString:encodingInvalidCharacters:", |m| {
            let (cls, s) = (m.x(0), text(m.x(2)));
            let obj = objc::create_instance(cls);
            let v = init_with_string(m, obj, s)?;
            ret(m, objc::autorelease(v))
        }),
        ("componentsWithURL:resolvingAgainstBaseURL:", |m| {
            let (cls, url, resolve) = (m.x(0), m.x(2), m.x(3) & 0xff != 0);
            let s = url_text(m, url, resolve)?;
            let obj = objc::create_instance(cls);
            let v = init_with_string(m, obj, s)?;
            ret(m, objc::autorelease(v))
        }),
    ] {
        cm(cls, sel, f);
    }

    for (sel, f) in [
        (
            "init",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                set(m, obj, &Components::default())?;
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithString:", |m| {
            let (obj, s) = (m.x(0), text(m.x(2)));
            let v = init_with_string(m, obj, s)?;
            ret(m, v)
        }),
        ("initWithString:encodingInvalidCharacters:", |m| {
            let (obj, s) = (m.x(0), text(m.x(2)));
            let v = init_with_string(m, obj, s)?;
            ret(m, v)
        }),
        ("initWithURL:resolvingAgainstBaseURL:", |m| {
            let (obj, url, resolve) = (m.x(0), m.x(2), m.x(3) & 0xff != 0);
            let s = url_text(m, url, resolve)?;
            let v = init_with_string(m, obj, s)?;
            ret(m, v)
        }),
        ("copyWithZone:", |m| {
            let obj = m.x(0);
            let copy = objc::create_instance(objc::isa(obj));
            let c = get(obj);
            set(m, copy, &c)?;
            ret(m, copy)
        }),
        ("string", |m| {
            let s = get(m.x(0)).string();
            ret(m, opt_string(s.as_deref()))
        }),
        ("URL", |m| {
            let Some(s) = get(m.x(0)).string() else {
                return ret(m, 0);
            };
            let cls = objc::class_named("NSURL").unwrap_or(0);
            let u = objc::send(m, cls, "URLWithString:", &[string(&s)])?;
            ret(m, u)
        }),
        ("URLRelativeToURL:", |m| {
            let (obj, base) = (m.x(0), m.x(2));
            let Some(s) = get(obj).string() else {
                return ret(m, 0);
            };
            let cls = objc::class_named("NSURL").unwrap_or(0);
            let u = objc::send(m, cls, "URLWithString:relativeToURL:", &[string(&s), base])?;
            ret(m, u)
        }),
        ("description", |m| {
            let s = get(m.x(0)).string().unwrap_or_default();
            ret(m, string(&s))
        }),
        ("scheme", encoded!(scheme)),
        ("setScheme:", |m| {
            let (obj, v) = (m.x(0), text(m.x(2)));
            update(m, obj, |c| c.scheme = v)
        }),
        ("user", decoded!(user)),
        ("password", decoded!(password)),
        ("host", decoded!(host)),
        ("fragment", decoded!(fragment)),
        ("query", decoded!(query)),
        ("path", |m| {
            let v = decode_path(&get(m.x(0)).path);
            ret(m, string(&v))
        }),
        ("percentEncodedUser", encoded!(user)),
        ("percentEncodedPassword", encoded!(password)),
        ("percentEncodedHost", encoded!(host)),
        ("encodedHost", encoded!(host)),
        ("percentEncodedQuery", encoded!(query)),
        ("percentEncodedFragment", encoded!(fragment)),
        ("percentEncodedPath", |m| {
            let v = get(m.x(0)).path;
            ret(m, string(&v))
        }),
        ("setUser:", set_decoded!(user, Part::User)),
        ("setPassword:", set_decoded!(password, Part::Password)),
        ("setHost:", set_decoded!(host, Part::Host)),
        ("setQuery:", set_decoded!(query, Part::Query)),
        ("setFragment:", set_decoded!(fragment, Part::Fragment)),
        ("setPath:", |m| {
            let (obj, v) = (m.x(0), text(m.x(2)));
            update(m, obj, |c| {
                c.path = encode(&v.unwrap_or_default(), Part::Path)
            })
        }),
        ("setPercentEncodedUser:", set_encoded!(user)),
        ("setPercentEncodedPassword:", set_encoded!(password)),
        ("setPercentEncodedHost:", set_encoded!(host)),
        ("setEncodedHost:", set_encoded!(host)),
        ("setPercentEncodedQuery:", set_encoded!(query)),
        ("setPercentEncodedFragment:", set_encoded!(fragment)),
        ("setPercentEncodedPath:", |m| {
            let (obj, v) = (m.x(0), text(m.x(2)));
            update(m, obj, |c| c.path = v.unwrap_or_default())
        }),
        ("port", |m| {
            let v = props::get(m.x(0), "_port");
            ret(m, v)
        }),
        ("setPort:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            let port = number_value(v).map(|n| n.as_f64() as i64);
            update(m, obj, |c| {
                c.port = port;
                c.port_text = None;
            })
        }),
        ("queryItems", |m| {
            let q = get(m.x(0)).query;
            match q {
                Some(q) => {
                    let a = items_array(m, query_items(&q), true)?;
                    ret(m, a)
                }
                None => ret(m, 0),
            }
        }),
        ("percentEncodedQueryItems", |m| {
            let q = get(m.x(0)).query;
            match q {
                Some(q) => {
                    let a = items_array(m, query_items(&q), false)?;
                    ret(m, a)
                }
                None => ret(m, 0),
            }
        }),
        ("setQueryItems:", |m| {
            let (obj, array) = (m.x(0), m.x(2));
            let q = (array != 0).then(|| {
                let items: Vec<_> = items_of(array)
                    .into_iter()
                    .map(|(n, v)| {
                        (
                            encode(&n, Part::QueryItem),
                            v.map(|v| encode(&v, Part::QueryItem)),
                        )
                    })
                    .collect();
                join_items(&items)
            });
            update(m, obj, |c| c.query = q)
        }),
        ("setPercentEncodedQueryItems:", |m| {
            let (obj, array) = (m.x(0), m.x(2));
            let q = (array != 0).then(|| join_items(&items_of(array)));
            update(m, obj, |c| c.query = q)
        }),
        ("rangeOfScheme", |m| {
            let obj = m.x(0);
            range(m, obj, 0)
        }),
        ("rangeOfUser", |m| {
            let obj = m.x(0);
            range(m, obj, 1)
        }),
        ("rangeOfPassword", |m| {
            let obj = m.x(0);
            range(m, obj, 2)
        }),
        ("rangeOfHost", |m| {
            let obj = m.x(0);
            range(m, obj, 3)
        }),
        ("rangeOfPort", |m| {
            let obj = m.x(0);
            range(m, obj, 4)
        }),
        ("rangeOfPath", |m| {
            let obj = m.x(0);
            range(m, obj, 5)
        }),
        ("rangeOfQuery", |m| {
            let obj = m.x(0);
            range(m, obj, 6)
        }),
        ("rangeOfFragment", |m| {
            let obj = m.x(0);
            range(m, obj, 7)
        }),
        ("isEqual:", |m| {
            let (a, b) = (m.x(0), m.x(2));
            let same = b != 0 && objc::isa(b) == objc::isa(a) && get(a) == get(b);
            ret(m, same as u64)
        }),
        ("hash", |m| {
            let s = get(m.x(0)).string().unwrap_or_default();
            ret(m, collections::string_hash(&s))
        }),
    ] {
        im(cls, sel, f);
    }

    cm(item, "queryItemWithName:value:", |m| {
        let (cls, n, v) = (m.x(0), m.x(2), m.x(3));
        let obj = make_item(cls, m, n, v)?;
        ret(m, objc::autorelease(obj))
    });
    for (sel, f) in [
        (
            "initWithName:value:",
            (|m: &mut dyn Machine| {
                let (obj, n, v) = (m.x(0), m.x(2), m.x(3));
                props::set_object(m, obj, "name", n)?;
                props::set_object(m, obj, "value", v)?;
                ret(m, obj)
            }) as HostFn,
        ),
        ("copyWithZone:", |m| {
            let v = objc::retain(m.x(0));
            ret(m, v)
        }),
        ("isEqual:", |m| {
            let (a, b) = (m.x(0), m.x(2));
            let same = b != 0
                && objc::isa(b) == objc::isa(a)
                && text(props::get(a, "name")) == text(props::get(b, "name"))
                && text(props::get(a, "value")) == text(props::get(b, "value"));
            ret(m, same as u64)
        }),
        ("hash", |m| {
            let n = text(props::get(m.x(0), "name")).unwrap_or_default();
            ret(m, collections::string_hash(&n))
        }),
        ("description", |m| {
            let obj = m.x(0);
            let n = text(props::get(obj, "name")).unwrap_or_default();
            let s = match text(props::get(obj, "value")) {
                Some(v) => format!("{n}={v}"),
                None => n,
            };
            ret(m, string(&s))
        }),
    ] {
        im(item, sel, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_rebuilds() {
        let s = "https://user:pw@example.com:8080/a/b?q=1&r#frag";
        let c = Components::parse(s).unwrap();
        assert_eq!(c.scheme.as_deref(), Some("https"));
        assert_eq!(c.user.as_deref(), Some("user"));
        assert_eq!(c.password.as_deref(), Some("pw"));
        assert_eq!(c.host.as_deref(), Some("example.com"));
        assert_eq!(c.port, Some(8080));
        assert_eq!(c.path, "/a/b");
        assert_eq!(c.query.as_deref(), Some("q=1&r"));
        assert_eq!(c.fragment.as_deref(), Some("frag"));
        assert_eq!(c.string().as_deref(), Some(s));
        assert_eq!(
            query_items("q=1&r&=x"),
            vec![
                ("q".into(), Some("1".into())),
                ("r".into(), None),
                ("".into(), Some("x".into()))
            ]
        );
    }

    #[test]
    fn encodes_invalid_characters() {
        let c = Components::parse("https://a.com/a b?x=a b").unwrap();
        assert_eq!(c.path, "/a%20b");
        assert_eq!(c.query.as_deref(), Some("x=a%20b"));
        assert_eq!(percent_decode("a%20b%2"), "a b%2");
        assert_eq!(percent_decode("a%20"), "a ");
    }

    #[test]
    fn other_forms() {
        let c = Components::parse("about:blank").unwrap();
        assert_eq!(c.scheme.as_deref(), Some("about"));
        assert_eq!(c.path, "blank");
        assert_eq!(c.host, None);
        let c = Components::parse("internal://local/about/home#panel=0").unwrap();
        assert_eq!(c.host.as_deref(), Some("local"));
        assert_eq!(c.path, "/about/home");
        let c = Components::parse("http://[::1]:80/").unwrap();
        assert_eq!(c.host.as_deref(), Some("[::1]"));
        assert_eq!(c.port, Some(80));
        assert!(Components::parse("http://a:b/").is_none());
        let c = Components::parse("/relative/path?x").unwrap();
        assert_eq!(c.scheme, None);
        assert_eq!(c.path, "/relative/path");
    }
}
