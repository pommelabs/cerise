//! NSURL and NSBundle.
//!
//! A URL is kept as its string. File URLs hold the absolute path behind a
//! `file://` scheme, as on iOS. The main bundle is the app's folder on the
//! host, which libSystem's file functions read directly.

use cerise_abi::{Machine, Result};

use super::{ret, ret_bool, returns_self, string, string_value};
use crate::objc::{self, Class, Id, Payload};
use crate::{env, mem};

#[derive(Default)]
pub struct UrlData {
    pub string: String,
    /// For a file URL made relative to a base URL: its path as given and
    /// the base's absolute string, for `relativePath` and `baseURL`.
    pub relative: Option<(String, String)>,
}

impl Payload for UrlData {
    fn references(&self) -> Vec<Id> {
        Vec::new()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// The parts of a URL string (RFC 3986), as NSURL reports them.
#[derive(Debug, Default, PartialEq)]
pub struct Parts {
    pub scheme: Option<String>,
    pub host: Option<String>,
    pub port: Option<u16>,
    /// The user and password of the authority's `user:password@`.
    pub user: Option<String>,
    pub password: Option<String>,
    pub path: String,
    pub query: Option<String>,
    pub fragment: Option<String>,
}

pub fn parse(s: &str) -> Parts {
    let mut p = Parts::default();
    let mut rest = s;
    if let Some(i) = rest.find('#') {
        p.fragment = Some(rest[i + 1..].to_owned());
        rest = &rest[..i];
    }
    if let Some(i) = rest.find('?') {
        p.query = Some(rest[i + 1..].to_owned());
        rest = &rest[..i];
    }
    if let Some(i) = rest.find(':') {
        let scheme = &rest[..i];
        if !scheme.is_empty()
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
        {
            p.scheme = Some(scheme.to_owned());
            rest = &rest[i + 1..];
        }
    }
    if let Some(after) = rest.strip_prefix("//") {
        let end = after.find('/').unwrap_or(after.len());
        let authority = &after[..end];
        rest = &after[end..];
        let hostport = match authority.rsplit_once('@') {
            Some((userinfo, hostport)) => {
                let (user, password) = match userinfo.split_once(':') {
                    Some((u, pw)) => (u, Some(pw)),
                    None => (userinfo, None),
                };
                p.user = Some(percent_decode(user));
                p.password = password.map(percent_decode);
                hostport
            }
            None => authority,
        };
        match hostport.rsplit_once(':') {
            Some((h, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => {
                p.host = Some(h.to_owned());
                p.port = port.parse().ok();
            }
            _ => p.host = Some(hostport.to_owned()),
        }
    }
    p.path = percent_decode(rest);
    p
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 3 <= b.len() {
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("");
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn file_url_string(path: &str, is_dir: bool) -> String {
    let mut path = if path.starts_with('/') {
        path.to_owned()
    } else {
        let cwd = crate::libsystem::cwd::display();
        format!("{}/{path}", cwd.trim_end_matches('/'))
    };
    if is_dir && !path.ends_with('/') {
        path.push('/');
    }
    format!("file://{}", path.replace(' ', "%20"))
}

fn url_class() -> Class {
    objc::class_named("NSURL").expect("NSURL is defined")
}

/// Makes an autoreleased NSURL.
pub fn url(s: &str) -> Id {
    let obj = objc::create_instance(url_class());
    objc::payload(obj, |u: &mut UrlData| u.string = s.to_owned());
    objc::autorelease(obj)
}

pub(crate) fn url_string(obj: Id) -> String {
    objc::try_payload(obj, |u: &mut UrlData| u.string.clone()).unwrap_or_default()
}

fn opt_string(m: &mut dyn Machine, s: Option<String>) -> Result<()> {
    match s {
        Some(s) => ret(m, string(&s)),
        None => ret(m, 0),
    }
}

fn url_with_string(m: &mut dyn Machine) -> Result<()> {
    match string_value(m.x(2)) {
        Some(s) if !s.is_empty() => ret(m, url(&s)),
        _ => ret(m, 0),
    }
}

fn url_init_with_string(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    match string_value(m.x(2)) {
        Some(s) if !s.is_empty() => {
            objc::payload(obj, |u: &mut UrlData| u.string = s);
            ret(m, obj)
        }
        _ => {
            objc::release(m, obj)?;
            ret(m, 0)
        }
    }
}

/// The five parts of a URI reference (RFC 3986, appendix B).
struct Reference<'a> {
    scheme: Option<&'a str>,
    authority: Option<&'a str>,
    path: &'a str,
    query: Option<&'a str>,
    fragment: Option<&'a str>,
}

fn split_reference(s: &str) -> Reference<'_> {
    let (rest, fragment) = match s.find('#') {
        Some(i) => (&s[..i], Some(&s[i + 1..])),
        None => (s, None),
    };
    let (rest, query) = match rest.find('?') {
        Some(i) => (&rest[..i], Some(&rest[i + 1..])),
        None => (rest, None),
    };
    let scheme_end = rest.find(':').filter(|&i| {
        i > 0
            && rest[..i].starts_with(|c: char| c.is_ascii_alphabetic())
            && rest[..i]
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    });
    let (scheme, rest) = match scheme_end {
        Some(i) => (Some(&rest[..i]), &rest[i + 1..]),
        None => (None, rest),
    };
    let (authority, path) = match rest.strip_prefix("//") {
        Some(r) => {
            let end = r.find('/').unwrap_or(r.len());
            (Some(&r[..end]), &r[end..])
        }
        None => (None, rest),
    };
    Reference {
        scheme,
        authority,
        path,
        query,
        fragment,
    }
}

/// RFC 3986 section 5.2.4.
fn remove_dot_segments(path: &str) -> String {
    let mut input = path.to_string();
    let mut out = String::new();
    while !input.is_empty() {
        if let Some(r) = input.strip_prefix("../") {
            input = r.to_string();
        } else if let Some(r) = input.strip_prefix("./") {
            input = r.to_string();
        } else if input.starts_with("/./") {
            input = input[2..].to_string();
        } else if input == "/." {
            input = "/".into();
        } else if input.starts_with("/../") || input == "/.." {
            input = format!("/{}", &input[if input == "/.." { 3 } else { 4 }..]);
            match out.rfind('/') {
                Some(i) => out.truncate(i),
                None => out.clear(),
            }
        } else if input == "." || input == ".." {
            input.clear();
        } else {
            let start = usize::from(input.starts_with('/'));
            let end = input[start..].find('/').map_or(input.len(), |i| i + start);
            out.push_str(&input[..end]);
            input = input[end..].to_string();
        }
    }
    out
}

/// `standardizedURL`'s string: dot segments removed from a hierarchical
/// URL's path, and an empty authority given the path `/`, as Foundation
/// does (`x://?a` becomes `x:///?a`, `http://h/a/./b/../c` becomes
/// `http://h/a/c`). Opaque URLs such as `mailto:a` are left alone, as is
/// `x://h` with a host and no path. A path that ends in `..` keeps the
/// slash RFC 3986 leaves (`x://h/a/..` is `x://h/`), where Foundation
/// drops it.
pub(crate) fn standardize(s: &str) -> String {
    let r = split_reference(s);
    if r.scheme.is_some() && r.authority.is_none() {
        return s.to_owned();
    }
    let mut path = remove_dot_segments(r.path);
    // A relative path stays relative: `rel/../x` is `x`, not `/x`.
    if !r.path.starts_with('/') && path.starts_with('/') {
        path.remove(0);
    }
    if r.authority == Some("") && path.is_empty() {
        path.push('/');
    }
    let mut out = String::new();
    if let Some(scheme) = r.scheme {
        out.push_str(scheme);
        out.push(':');
    }
    if let Some(a) = r.authority {
        out.push_str("//");
        out.push_str(a);
    }
    out.push_str(&path);
    if let Some(q) = r.query {
        out.push('?');
        out.push_str(q);
    }
    if let Some(f) = r.fragment {
        out.push('#');
        out.push_str(f);
    }
    out
}

/// `-URLByStandardizingPath`: a file URL with `.`, `..` and `~` resolved
/// and `/private` dropped from `/private/var` and `/private/tmp`, as
/// `-stringByStandardizingPath` does; any other URL is returned as is.
fn standardizing_path(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let s = url_string(obj);
    let Some(path) = file_path(obj).filter(|_| s.starts_with("file:")) else {
        return ret(m, obj);
    };
    let mut p = super::nsstring::standardized(&path);
    for alias in ["/private/var", "/private/tmp"] {
        if p == alias || p.starts_with(&format!("{alias}/")) {
            p = p["/private".len()..].to_owned();
        }
    }
    let dir = path.ends_with('/') || is_directory(&p);
    ret(m, url(&file_url_string(&p, dir)))
}

fn standardized_url(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let s = url_string(obj);
    let standard = standardize(&s);
    if standard == s {
        return ret(m, obj);
    }
    ret(m, url(&standard))
}

/// Resolves a URL string against a base URL string (RFC 3986, section 5.2).
pub(crate) fn resolve_reference(reference: &str, base: &str) -> String {
    let r = split_reference(reference);
    let b = split_reference(base);
    let (scheme, authority, path, query);
    if r.scheme.is_some() {
        scheme = r.scheme;
        authority = r.authority;
        path = remove_dot_segments(r.path);
        query = r.query;
    } else {
        scheme = b.scheme;
        if r.authority.is_some() {
            authority = r.authority;
            path = remove_dot_segments(r.path);
            query = r.query;
        } else {
            authority = b.authority;
            if r.path.is_empty() {
                path = b.path.to_string();
                query = r.query.or(b.query);
            } else {
                let merged = if r.path.starts_with('/') {
                    r.path.to_string()
                } else if b.authority.is_some() && b.path.is_empty() {
                    format!("/{}", r.path)
                } else {
                    match b.path.rfind('/') {
                        Some(i) => format!("{}{}", &b.path[..=i], r.path),
                        None => r.path.to_string(),
                    }
                };
                path = remove_dot_segments(&merged);
                query = r.query;
            }
        }
    }
    let mut out = String::new();
    if let Some(s) = scheme {
        out.push_str(s);
        out.push(':');
    }
    if let Some(a) = authority {
        out.push_str("//");
        out.push_str(a);
    }
    out.push_str(&path);
    if let Some(q) = query {
        out.push('?');
        out.push_str(q);
    }
    if let Some(f) = r.fragment {
        out.push('#');
        out.push_str(f);
    }
    out
}

/// `URLWithString:relativeToURL:` and `initWithString:relativeToURL:`: the
/// string resolved against the base, or `None` for no string.
fn relative_string(m: &dyn Machine) -> Option<String> {
    let s = string_value(m.x(2))?;
    let base = m.x(3);
    if base == 0 {
        return (!s.is_empty()).then_some(s);
    }
    Some(resolve_reference(&s, &url_string(base)))
}

/// Whether `path` names a directory, which `fileURLWithPath:` and the
/// other forms without `isDirectory:` check the file system for, as on
/// iOS, to end the URL with a slash. Relative URLs then resolve inside it.
fn is_directory(path: &str) -> bool {
    let path = crate::libsystem::cwd::absolute(path);
    crate::host::files()
        .stat(path.as_ref())
        .is_ok_and(|md| md.kind == crate::host::files::Kind::Directory)
}

fn file_url_with_path(m: &mut dyn Machine) -> Result<()> {
    let path = string_value(m.x(2)).unwrap_or_default();
    let obj = url(&file_url_string(&path, is_directory(&path)));
    relative_to_cwd(obj, &path);
    ret(m, obj)
}

fn file_url_with_path_is_dir(m: &mut dyn Machine) -> Result<()> {
    let path = string_value(m.x(2)).unwrap_or_default();
    let is_dir = m.x(3) & 0xff != 0;
    let obj = url(&file_url_string(&path, is_dir));
    relative_to_cwd(obj, &path);
    ret(m, obj)
}

/// A relative `path` makes a URL relative to the current directory, as
/// on iOS: `relativePath` gives the path as written (to be resolved
/// wherever the app is when it uses it), `path` the absolute one.
fn relative_to_cwd(obj: Id, path: &str) {
    if path.is_empty() || path.starts_with('/') {
        return;
    }
    let base = file_url_string(&crate::libsystem::cwd::display(), true);
    let path = path.to_owned();
    objc::payload(obj, |u: &mut UrlData| u.relative = Some((path, base)));
}

fn init_file_url_with_path(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let path = string_value(m.x(2)).unwrap_or_default();
    let is_dir = is_directory(&path);
    objc::payload(obj, |u: &mut UrlData| {
        u.string = file_url_string(&path, is_dir)
    });
    relative_to_cwd(obj, &path);
    ret(m, obj)
}

fn init_file_url_with_path_is_dir(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let path = string_value(m.x(2)).unwrap_or_default();
    let is_dir = m.x(3) & 0xff != 0;
    objc::payload(obj, |u: &mut UrlData| {
        u.string = file_url_string(&path, is_dir)
    });
    relative_to_cwd(obj, &path);
    ret(m, obj)
}

/// A file URL for `path` resolved against `base`, as RFC 3986 does: a relative
/// path replaces the last component of the base path unless the base names a
/// directory (ends in `/`). An absolute path, or no base, ignores the base.
fn file_url_relative(path: &str, is_dir: bool, base: Id) -> String {
    if path.starts_with('/') || base == 0 {
        return file_url_string(path, is_dir);
    }
    file_url_string(&resolve_file_path(path, &url_string(base)), is_dir)
}

/// Relative `path` resolved against the URL string `base`: in the base's
/// directory, which is the base itself when its path ends in `/`.
fn resolve_file_path(path: &str, base: &str) -> String {
    // The path as written: `path_of` drops the trailing `/` that marks a
    // directory.
    let base_path = parse(base).path;
    let dir = match base_path.rfind('/') {
        Some(i) => &base_path[..=i],
        None => "/",
    };
    let dir = super::nsstring::remove_percent_encoding(dir).unwrap_or_else(|| dir.to_owned());
    format!("{dir}{path}")
}

/// `+fileURLWithPath:relativeToURL:` and `+fileURLWithPath:isDirectory:relativeToURL:`.
fn file_url_with_path_relative(m: &mut dyn Machine, is_dir: bool, base: Id) -> Result<()> {
    let path = string_value(m.x(2)).unwrap_or_default();
    let obj = url(&file_url_relative(&path, is_dir, base));
    set_relative(obj, &path, base);
    ret(m, obj)
}

/// Remembers that `obj` was made from relative `path` and `base`.
fn set_relative(obj: Id, path: &str, base: Id) {
    if path.starts_with('/') || base == 0 {
        return;
    }
    let base = url_string(base);
    let path = path.to_owned();
    objc::payload(obj, |u: &mut UrlData| u.relative = Some((path, base)));
}

/// A file URL for `relative` (a path under `base`), as
/// `fileURLWithPath:relativeToURL:` makes it.
pub(crate) fn file_url_relative_to(relative: &str, is_dir: bool, base: Id) -> Id {
    let obj = url(&file_url_relative(relative, is_dir, base));
    set_relative(obj, relative, base);
    obj
}

fn relative_of(obj: Id) -> Option<(String, String)> {
    objc::try_payload(obj, |u: &mut UrlData| u.relative.clone()).flatten()
}

/// `-initFileURLWithPath:relativeToURL:` and its `isDirectory:` form.
fn init_file_url_with_path_relative(m: &mut dyn Machine, is_dir: bool, base: Id) -> Result<()> {
    let obj = m.x(0);
    let path = string_value(m.x(2)).unwrap_or_default();
    objc::payload(obj, |u: &mut UrlData| {
        u.string = file_url_relative(&path, is_dir, base)
    });
    set_relative(obj, &path, base);
    ret(m, obj)
}

fn absolute_string(m: &mut dyn Machine) -> Result<()> {
    let s = url_string(m.x(0));
    ret(m, string(&s))
}

fn parts(m: &dyn Machine) -> Parts {
    parse(&url_string(m.x(0)))
}

fn scheme(m: &mut dyn Machine) -> Result<()> {
    let p = parts(m);
    opt_string(m, p.scheme)
}

fn host(m: &mut dyn Machine) -> Result<()> {
    let p = parts(m);
    opt_string(m, p.host)
}

/// The port as an NSNumber, or nil when the URL names none.
fn port(m: &mut dyn Machine) -> Result<()> {
    let v = parts(m).port.map_or(0, |p| {
        super::value::number(super::value::Number::int(i64::from(p)))
    });
    ret(m, v)
}

fn user(m: &mut dyn Machine) -> Result<()> {
    let p = parts(m);
    opt_string(m, p.user)
}

fn password(m: &mut dyn Machine) -> Result<()> {
    let p = parts(m);
    opt_string(m, p.password)
}

fn query(m: &mut dyn Machine) -> Result<()> {
    let p = parts(m);
    opt_string(m, p.query)
}

fn fragment(m: &mut dyn Machine) -> Result<()> {
    let p = parts(m);
    opt_string(m, p.fragment)
}

/// The path, without the trailing slash of a directory, as NSURL's `path`.
fn path_of(p: &Parts) -> String {
    let path = &p.path;
    if path.len() > 1 {
        path.trim_end_matches('/').to_owned()
    } else {
        path.clone()
    }
}

/// The file-system path of a URL object (percent-decoded), or `None` if
/// it isn't an NSURL.
pub fn file_path(url: Id) -> Option<String> {
    let s = objc::try_payload(url, |u: &mut UrlData| u.string.clone())?;
    let p = path_of(&parse(&s));
    Some(super::nsstring::remove_percent_encoding(&p).unwrap_or(p))
}

fn path(m: &mut dyn Machine) -> Result<()> {
    let p = parts(m);
    let path = path_of(&p);
    ret(m, string(&path))
}

fn last_path_component(m: &mut dyn Machine) -> Result<()> {
    let p = path_of(&parts(m));
    let last = if p == "/" {
        "/"
    } else {
        p.rsplit('/').next().unwrap_or("")
    };
    ret(m, string(last))
}

fn path_extension(m: &mut dyn Machine) -> Result<()> {
    let p = path_of(&parts(m));
    let last = p.rsplit('/').next().unwrap_or("");
    let ext = match last.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => ext,
        _ => "",
    };
    ret(m, string(ext))
}

fn is_file_url(m: &mut dyn Machine) -> Result<()> {
    let p = parts(m);
    ret_bool(m, p.scheme.as_deref() == Some("file"))
}

/// `checkResourceIsReachableAndReturnError:`: whether a file URL's file
/// exists. Other URLs, and missing files, give NO and a Cocoa error
/// (`NSFileReadNoSuchFileError`, 260), as on iOS.
fn check_resource_is_reachable(m: &mut dyn Machine) -> Result<()> {
    let (obj, out) = (m.x(0), m.x(2));
    let file = parts(m).scheme.as_deref() == Some("file");
    let reachable = file && file_path(obj).is_some_and(|p| crate::host::files::exists(p.as_ref()));
    if !reachable && out != 0 {
        let e = super::error::error(m, super::error::COCOA_DOMAIN, 260, None)?;
        // SAFETY: an `NSError **`.
        unsafe { mem::write(out, objc::autorelease(e)) };
    }
    ret_bool(m, reachable)
}

fn has_directory_path(m: &mut dyn Machine) -> Result<()> {
    let p = parts(m);
    ret_bool(m, p.path.ends_with('/'))
}

fn file_system_representation(m: &mut dyn Machine) -> Result<()> {
    let p = path_of(&parts(m));
    let holder = super::new_string(&p);
    objc::autorelease(holder);
    // SAFETY: run-time strings are NUL-terminated.
    let ptr: u64 = unsafe { mem::read(holder + 16) };
    ret(m, ptr)
}

/// Replaces the URL's path, keeping everything around it.
fn with_path(s: &str, new_path: &str) -> String {
    let p = parse(s);
    let mut out = String::new();
    if let Some(scheme) = &p.scheme {
        out.push_str(scheme);
        out.push(':');
    }
    if let Some(host) = &p.host {
        out.push_str("//");
        out.push_str(host);
        if let Some(port) = p.port {
            out.push_str(&format!(":{port}"));
        }
    }
    out.push_str(&new_path.replace(' ', "%20"));
    if let Some(q) = &p.query {
        out.push('?');
        out.push_str(q);
    }
    if let Some(f) = &p.fragment {
        out.push('#');
        out.push_str(f);
    }
    out
}

fn appending_path_component(m: &mut dyn Machine) -> Result<()> {
    let s = url_string(m.x(0));
    let component = string_value(m.x(2)).unwrap_or_default();
    let path = parse(&s).path;
    let joined = if path.ends_with('/') || path.is_empty() {
        format!("{path}{component}")
    } else {
        format!("{path}/{component}")
    };
    ret(m, url(&with_path(&s, &joined)))
}

/// `URLByAppendingPathComponent:isDirectory:`: a directory gets a
/// trailing slash.
fn appending_path_component_is_directory(m: &mut dyn Machine) -> Result<()> {
    let s = url_string(m.x(0));
    let component = string_value(m.x(2)).unwrap_or_default();
    let dir = m.x(3) & 0xff != 0;
    let path = parse(&s).path;
    let mut joined = if path.ends_with('/') || path.is_empty() {
        format!("{path}{component}")
    } else {
        format!("{path}/{component}")
    };
    if dir && !joined.ends_with('/') {
        joined.push('/');
    }
    ret(m, url(&with_path(&s, &joined)))
}

fn appending_path_extension(m: &mut dyn Machine) -> Result<()> {
    let s = url_string(m.x(0));
    let ext = string_value(m.x(2)).unwrap_or_default();
    let path = path_of(&parse(&s));
    ret(m, url(&with_path(&s, &format!("{path}.{ext}"))))
}

fn deleting_last_path_component(m: &mut dyn Machine) -> Result<()> {
    let s = url_string(m.x(0));
    let path = path_of(&parse(&s));
    let parent = match path.rfind('/') {
        Some(0) | None => "/".to_owned(),
        Some(i) => format!("{}/", &path[..i]),
    };
    ret(m, url(&with_path(&s, &parent)))
}

fn deleting_path_extension(m: &mut dyn Machine) -> Result<()> {
    let s = url_string(m.x(0));
    let path = path_of(&parse(&s));
    let stem = match path.rsplit_once('.') {
        Some((stem, _)) if !stem.ends_with('/') && !stem.is_empty() => stem.to_owned(),
        _ => path.clone(),
    };
    ret(m, url(&with_path(&s, &stem)))
}

fn url_is_equal(m: &mut dyn Machine) -> Result<()> {
    let other = m.x(2);
    let equal = other != 0
        && objc::try_payload(other, |u: &mut UrlData| u.string.clone())
            .is_some_and(|s| s == url_string(m.x(0)));
    ret_bool(m, equal)
}

fn url_hash(m: &mut dyn Machine) -> Result<()> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    url_string(m.x(0)).hash(&mut h);
    ret(m, h.finish())
}

fn null(m: &mut dyn Machine) -> Result<()> {
    ret(m, 0)
}

// ---- NSBundle --------------------------------------------------------------

crate::process_local! {
    static MAIN_BUNDLE: crate::process::Cell<Id> = const { crate::process::Cell::new(0) };
}

/// Forgets the main bundle, between runs.
pub fn reset() {
    MAIN_BUNDLE.with(|b| b.set(0));
    BUNDLES.with(|b| b.borrow_mut().clear());
}

/// An `NSBundle`: a folder, or the app itself when `path` is `None`.
#[derive(Default)]
struct BundleData {
    path: Option<std::path::PathBuf>,
}

impl objc::Payload for BundleData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn main_bundle_path() -> std::path::PathBuf {
    env::with(|e| e.bundle_path.clone())
}

/// The folder of bundle `b`.
fn bundle_dir_of(b: Id) -> std::path::PathBuf {
    objc::try_payload(b, |d: &mut BundleData| d.path.clone())
        .flatten()
        .unwrap_or_else(main_bundle_path)
}

fn bundle_path_string_of(b: Id) -> String {
    bundle_dir_of(b).display().to_string()
}

/// The Info.plist of bundle `b`: the app's for the main bundle.
fn info_of(b: Id) -> plist::Dictionary {
    match objc::try_payload(b, |d: &mut BundleData| d.path.clone()).flatten() {
        None => env::info(),
        Some(p) => crate::host::files::read_plist(&p.join("Info.plist"))
            .and_then(|v| v.into_dictionary())
            .unwrap_or_default(),
    }
}

fn main_bundle(m: &mut dyn Machine) -> Result<()> {
    let b = MAIN_BUNDLE.with(|b| b.get());
    let b = if b == 0 {
        let cls = objc::class_named("NSBundle").expect("NSBundle is defined");
        let b = objc::make_immortal(objc::create_instance(cls));
        MAIN_BUNDLE.with(|c| c.set(b));
        b
    } else {
        b
    };
    ret(m, b)
}

crate::process_local! {
    static BUNDLES: crate::process::RefCell<Vec<(std::path::PathBuf, Id)>> = const { crate::process::RefCell::new(Vec::new()) };
}

/// The bundle for folder `path`, one object per folder as in Foundation.
fn bundle_at(m: &mut dyn Machine, path: std::path::PathBuf) -> Result<Id> {
    if path == main_bundle_path() {
        main_bundle(m)?;
        return Ok(m.x(0));
    }
    let known = BUNDLES.with(|b| b.borrow().iter().find(|(p, _)| *p == path).map(|(_, o)| *o));
    if let Some(o) = known {
        return Ok(o);
    }
    if !crate::host::files::is_dir(&path) {
        return Ok(0);
    }
    let cls = objc::class_named("NSBundle").expect("NSBundle is defined");
    let b = objc::make_immortal(objc::create_instance(cls));
    objc::payload(b, |d: &mut BundleData| d.path = Some(path.clone()));
    BUNDLES.with(|c| c.borrow_mut().push((path, b)));
    Ok(b)
}

/// The bundle an image (by file path) belongs to: its framework, or the app.
fn bundle_of_image(path: Option<String>) -> std::path::PathBuf {
    let Some(p) = path else {
        return main_bundle_path();
    };
    let dir = std::path::Path::new(&p).parent().map(|d| d.to_path_buf());
    match dir {
        Some(d)
            if d.extension()
                .is_some_and(|e| e == "framework" || e == "bundle") =>
        {
            d
        }
        _ => main_bundle_path(),
    }
}

fn bundle_path(m: &mut dyn Machine) -> Result<()> {
    let s = bundle_path_string_of(m.x(0));
    ret(m, string(&s))
}

fn bundle_url(m: &mut dyn Machine) -> Result<()> {
    let s = bundle_path_string_of(m.x(0));
    ret(m, url(&file_url_string(&s, true)))
}

/// The file `name.ext` (in `dir`, if given) in the bundle, if it exists.
fn resource(bundle: Id, name: Id, ext: Id, dir: Id) -> Option<String> {
    let name = string_value(name)?;
    let ext = string_value(ext).unwrap_or_default();
    let file = match ext.trim_start_matches('.') {
        "" => name,
        e => format!("{name}.{e}"),
    };
    let mut path = bundle_dir_of(bundle);
    if let Some(d) = string_value(dir) {
        path = path.join(d);
    }
    let path = path.join(file);
    crate::host::files::exists(&path).then(|| path.display().to_string())
}

fn path_for_resource(m: &mut dyn Machine) -> Result<()> {
    // pathForResource:ofType: and pathForResource:ofType:inDirectory:
    let dir = if objc::sel_name(m.x(1)).ends_with("inDirectory:") {
        m.x(4)
    } else {
        0
    };
    match resource(m.x(0), m.x(2), m.x(3), dir) {
        Some(p) => ret(m, string(&p)),
        None => ret(m, 0),
    }
}

fn url_for_resource(m: &mut dyn Machine) -> Result<()> {
    // URLForResource:withExtension: and URLForResource:withExtension:subdirectory:
    let dir = if objc::sel_name(m.x(1)).ends_with("subdirectory:") {
        m.x(4)
    } else {
        0
    };
    match resource(m.x(0), m.x(2), m.x(3), dir) {
        Some(p) => ret(m, url(&file_url_string(&p, false))),
        None => ret(m, 0),
    }
}

/// A property-list value as Foundation objects (autoreleased).
pub fn from_plist(m: &mut dyn Machine, v: &plist::Value) -> Result<Id> {
    use super::value::{boolean, number, Number};
    Ok(match v {
        plist::Value::String(s) => string(s),
        plist::Value::Boolean(b) => boolean(*b),
        plist::Value::Integer(i) => number(Number::int(
            i.as_signed()
                .unwrap_or_else(|| i.as_unsigned().unwrap_or(0) as i64),
        )),
        plist::Value::Real(r) => number(Number::double(*r)),
        plist::Value::Data(d) => super::data::data(d),
        plist::Value::Date(d) => {
            let t: std::time::SystemTime = (*d).into();
            let secs = match t.duration_since(std::time::UNIX_EPOCH) {
                Ok(d) => d.as_secs_f64(),
                Err(e) => -e.duration().as_secs_f64(),
            };
            super::date::date(secs - 978_307_200.0)
        }
        plist::Value::Array(a) => {
            let mut items = Vec::with_capacity(a.len());
            for x in a {
                items.push(from_plist(m, x)?);
            }
            super::array(&items)
        }
        plist::Value::Dictionary(d) => {
            let mut pairs = Vec::with_capacity(d.len());
            for (k, x) in d {
                pairs.push((string(k), from_plist(m, x)?));
            }
            super::collections::dictionary(m, &pairs)?
        }
        _ => 0,
    })
}

fn info_value(m: &mut dyn Machine) -> Result<()> {
    let Some(key) = string_value(m.x(2)) else {
        return ret(m, 0);
    };
    let v = info_of(m.x(0)).get(&key).cloned();
    match v {
        Some(v) => {
            let obj = from_plist(m, &v)?;
            ret(m, obj)
        }
        None => ret(m, 0),
    }
}

fn info_dictionary(m: &mut dyn Machine) -> Result<()> {
    let info = plist::Value::Dictionary(info_of(m.x(0)));
    let obj = from_plist(m, &info)?;
    ret(m, obj)
}

fn bundle_identifier(m: &mut dyn Machine) -> Result<()> {
    let id = info_of(m.x(0))
        .get("CFBundleIdentifier")
        .and_then(|v| v.as_string().map(str::to_owned));
    opt_string(m, id)
}

/// `localizedStringForKey:value:table:`: the key's string in the table
/// (`Localizable` when nil) of the development region's `.lproj`, or, as
/// on iOS, `value` when the key isn't there and `value` isn't empty, or
/// else the key.
/// A `.strings` table: a compiled one (a binary or XML property list), or
/// the text format apps ship uncompiled inside a folder (a Settings.bundle's
/// `Root.strings`), in UTF-8 or UTF-16.
fn read_strings(path: &std::path::Path) -> Option<std::collections::HashMap<String, String>> {
    let bytes = crate::host::files().read(path).ok()?;
    if let Ok(v) = plist::Value::from_reader(std::io::Cursor::new(&bytes)) {
        if let Some(d) = v.as_dictionary() {
            return Some(
                d.iter()
                    .filter_map(|(k, v)| v.as_string().map(|s| (k.clone(), s.to_owned())))
                    .collect(),
            );
        }
    }
    let text = decode_text(&bytes)?;
    Some(parse_strings(&text))
}

/// Text in UTF-16 (either order, by its byte order mark) or UTF-8.
fn decode_text(bytes: &[u8]) -> Option<String> {
    let utf16 = |be: bool| {
        let body = &bytes[2..];
        let units: Vec<u16> = (0..body.len() / 2)
            .map(|i| {
                let pair = [body[2 * i], body[2 * i + 1]];
                if be {
                    u16::from_be_bytes(pair)
                } else {
                    u16::from_le_bytes(pair)
                }
            })
            .collect();
        String::from_utf16(&units).ok()
    };
    match bytes {
        [0xfe, 0xff, ..] => utf16(true),
        [0xff, 0xfe, ..] => utf16(false),
        [0xef, 0xbb, 0xbf, rest @ ..] => String::from_utf8(rest.to_vec()).ok(),
        _ => String::from_utf8(bytes.to_vec()).ok(),
    }
}

/// The pairs of a text `.strings` file: `"key" = "value";`, with C
/// comments, unquoted keys and values made of word characters, and the
/// escapes `\n`, `\t`, `\"`, `\\` and `\Uxxxx`.
pub(crate) fn parse_strings(text: &str) -> std::collections::HashMap<String, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut out = std::collections::HashMap::new();
    let skip = |i: &mut usize| loop {
        while *i < chars.len() && chars[*i].is_whitespace() {
            *i += 1;
        }
        if chars.get(*i) == Some(&'/') && chars.get(*i + 1) == Some(&'*') {
            *i += 2;
            while *i + 1 < chars.len() && !(chars[*i] == '*' && chars[*i + 1] == '/') {
                *i += 1;
            }
            *i += 2;
        } else if chars.get(*i) == Some(&'/') && chars.get(*i + 1) == Some(&'/') {
            while *i < chars.len() && chars[*i] != '\n' {
                *i += 1;
            }
        } else {
            break;
        }
    };
    let token = |i: &mut usize| -> Option<String> {
        if chars.get(*i) == Some(&'"') {
            *i += 1;
            let mut s = String::new();
            while *i < chars.len() && chars[*i] != '"' {
                if chars[*i] == '\\' && *i + 1 < chars.len() {
                    *i += 1;
                    match chars[*i] {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        'r' => s.push('\r'),
                        'U' | 'u' => {
                            let hex: String =
                                chars[*i + 1..(*i + 5).min(chars.len())].iter().collect();
                            if let Some(c) =
                                u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32)
                            {
                                s.push(c);
                                *i += 4;
                            }
                        }
                        c => s.push(c),
                    }
                } else {
                    s.push(chars[*i]);
                }
                *i += 1;
            }
            *i += 1;
            Some(s)
        } else {
            let start = *i;
            while *i < chars.len()
                && (chars[*i].is_alphanumeric()
                    || matches!(chars[*i], '_' | '.' | '-' | '$' | ':' | '/'))
            {
                *i += 1;
            }
            (*i > start).then(|| chars[start..*i].iter().collect())
        }
    };
    loop {
        skip(&mut i);
        let Some(key) = token(&mut i) else { break };
        skip(&mut i);
        let value = if chars.get(i) == Some(&'=') {
            i += 1;
            skip(&mut i);
            token(&mut i).unwrap_or_default()
        } else {
            key.clone()
        };
        skip(&mut i);
        if chars.get(i) == Some(&';') {
            i += 1;
        }
        out.insert(key, value);
    }
    out
}

fn localized_string(m: &mut dyn Machine) -> Result<()> {
    let (bundle, key, value, table) = (m.x(0), m.x(2), m.x(3), m.x(4));
    let Some(k) = string_value(key) else {
        let v = string_value(value).unwrap_or_default();
        return ret(m, string(&v));
    };
    let table = string_value(table).unwrap_or_else(|| "Localizable".into());
    let region = info_of(bundle)
        .get("CFBundleDevelopmentRegion")
        .and_then(|v| v.as_string().map(str::to_owned));
    let dir = bundle_dir_of(bundle);
    let found = region
        .iter()
        .map(String::as_str)
        .chain(["en", "Base"])
        .filter_map(|lang| read_strings(&dir.join(format!("{lang}.lproj/{table}.strings"))))
        .find_map(|strings| strings.get(&k).cloned());
    let s = found
        .or_else(|| string_value(value).filter(|v| !v.is_empty()))
        .unwrap_or(k);
    ret(m, string(&s))
}

/// `-setResourceValue:forKey:error:`. Apps set keys such as
/// NSURLIsExcludedFromBackupKey, which mean nothing without iCloud backups or
/// Spotlight, so setting one succeeds and changes nothing.
fn set_resource_value(m: &mut dyn Machine) -> Result<()> {
    ret_bool(m, true)
}

/// The value of one resource key for the file at `path`, or nil when the
/// key is unknown or the file is missing. The keys' string values are their
/// names, as in Foundation (`NSURLIsDirectoryKey` is @"NSURLIsDirectoryKey").
fn resource_value(m: &mut dyn Machine, path: &str, key: &str) -> Result<Id> {
    use super::value::{boolean, number, Number};
    use crate::host::files::Kind;
    let p = std::path::Path::new(path);
    let name = p
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "/".to_owned());
    let is_volume_key = key.starts_with("NSURLVolume");
    let st = crate::host::files().stat(p).ok();
    let Some(st) = st else {
        // Volume figures still make sense for a path that isn't there yet.
        return Ok(if is_volume_key {
            volume_value(m, key)
        } else {
            0
        });
    };
    let date = |t: crate::host::files::Time| {
        super::date::date(t.0 as f64 + t.1 as f64 / 1e9 - super::date::UNIX_TO_REFERENCE)
    };
    let n = |v: u64| number(Number::int(v as i64));
    // Sizes on disk round up to 4 KiB blocks, as APFS reports them.
    let allocated = st.len.div_ceil(4096) * 4096;
    Ok(match key {
        "NSURLIsDirectoryKey" => boolean(st.kind == Kind::Directory),
        "NSURLIsRegularFileKey" => boolean(st.kind == Kind::File),
        "NSURLIsSymbolicLinkKey" => boolean(st.kind == Kind::Symlink),
        "NSURLIsPackageKey" | "NSURLIsAliasFileKey" | "NSURLIsVolumeKey" => boolean(false),
        "NSURLIsHiddenKey" => boolean(name.starts_with('.')),
        "NSURLIsReadableKey" | "NSURLIsWritableKey" => boolean(true),
        "NSURLIsExecutableKey" => boolean(st.mode & 0o111 != 0),
        "NSURLIsExcludedFromBackupKey" => boolean(false),
        "NSURLNameKey" | "NSURLLocalizedNameKey" => string(&name),
        "NSURLPathKey" | "NSURLCanonicalPathKey" => string(path),
        "NSURLFileSizeKey" => n(st.len),
        "NSURLFileAllocatedSizeKey"
        | "NSURLTotalFileSizeKey"
        | "NSURLTotalFileAllocatedSizeKey" => n(allocated),
        "NSURLContentModificationDateKey" | "NSURLAttributeModificationDateKey" => {
            date(st.modified)
        }
        "NSURLCreationDateKey" => date(st.changed),
        "NSURLContentAccessDateKey" => date(st.accessed),
        "NSURLLinkCountKey" => n(st.links as u64),
        // An object that is equal for the same file: its inode number.
        "NSURLFileResourceIdentifierKey" => n(st.inode),
        "NSURLFileResourceTypeKey" => string(match st.kind {
            Kind::Directory => "NSURLFileResourceTypeDirectory",
            Kind::Symlink => "NSURLFileResourceTypeSymbolicLink",
            _ => "NSURLFileResourceTypeRegular",
        }),
        k if k.starts_with("NSURLVolume") => volume_value(m, k),
        _ => 0,
    })
}

/// The simulated device's storage: 128 GB, of which 64 GB is free.
fn volume_value(_m: &mut dyn Machine, key: &str) -> Id {
    use super::value::{boolean, number, Number};
    const TOTAL: i64 = 128_000_000_000;
    const FREE: i64 = 64_000_000_000;
    match key {
        "NSURLVolumeTotalCapacityKey" => number(Number::int(TOTAL)),
        "NSURLVolumeAvailableCapacityKey"
        | "NSURLVolumeAvailableCapacityForImportantUsageKey"
        | "NSURLVolumeAvailableCapacityForOpportunisticUsageKey" => number(Number::int(FREE)),
        "NSURLVolumeNameKey" | "NSURLVolumeLocalizedNameKey" => string("Data"),
        "NSURLVolumeIsLocalKey" | "NSURLVolumeIsInternalKey" => boolean(true),
        "NSURLVolumeIsReadOnlyKey" | "NSURLVolumeIsRemovableKey" | "NSURLVolumeIsEjectableKey" => {
            boolean(false)
        }
        _ => 0,
    }
}

/// `-resourceValuesForKeys:error:`: a dictionary with a value for each key
/// that has one, or nil for a URL that isn't a file URL.
fn resource_values_for_keys(m: &mut dyn Machine) -> Result<()> {
    let (url, keys) = (m.x(0), m.x(2));
    let s = url_string(url);
    if !s.starts_with("file:") {
        return ret(m, 0);
    }
    let Some(path) = file_path(url) else {
        return ret(m, 0);
    };
    let mut pairs = Vec::new();
    for key in super::collections::items(keys) {
        let Some(k) = string_value(key) else { continue };
        let v = resource_value(m, &path, &k)?;
        if v != 0 {
            pairs.push((key, v));
        }
    }
    let d = super::collections::dictionary(m, &pairs)?;
    ret(m, d)
}

/// `-getResourceValue:forKey:error:`: stores the value (nil when there is
/// none) and succeeds for any file URL.
fn get_resource_value(m: &mut dyn Machine) -> Result<()> {
    let (url, out, key) = (m.x(0), m.x(2), m.x(3));
    let s = url_string(url);
    let (Some(path), Some(k)) = (
        file_path(url).filter(|_| s.starts_with("file:")),
        string_value(key),
    ) else {
        return ret_bool(m, false);
    };
    let v = resource_value(m, &path, &k)?;
    if out != 0 {
        // SAFETY: the caller passes an `id *` (autoreleasing) out-parameter.
        unsafe { mem::write::<u64>(out, v) };
    }
    ret_bool(m, true)
}

/// Bookmark data: this prefix, then the URL's absolute string. The bytes
/// are opaque to apps, which only store them and resolve them later.
const BOOKMARK_PREFIX: &[u8] = b"cerise-bookmark:";

/// `-bookmarkDataWithOptions:includingResourceValuesForKeys:relativeToURL:error:`.
fn bookmark_data(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let s = url_string(obj);
    let s = match file_path(obj).filter(|_| s.starts_with("file:")) {
        Some(path) => file_url_string(&path, is_directory(&path)),
        None => s,
    };
    let mut bytes = BOOKMARK_PREFIX.to_vec();
    bytes.extend_from_slice(s.as_bytes());
    ret(m, super::data::data(&bytes))
}

/// The URL string in the bookmark data in `x2`, clearing the
/// `bookmarkDataIsStale` out-parameter (`x5`): a path stays valid.
fn resolve_bookmark(m: &mut dyn Machine) -> Option<String> {
    let stale = m.x(5);
    if stale != 0 {
        // SAFETY: the caller passes a `BOOL *`.
        unsafe { mem::write(stale, 0u8) };
    }
    let bytes = super::data::bytes_of(m.x(2));
    let rest = bytes.strip_prefix(BOOKMARK_PREFIX)?;
    String::from_utf8(rest.to_vec()).ok()
}

pub(super) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let url_cls = define_class("NSURL", Some(nsobject), true);
    for (sel, f) in [
        ("URLWithString:", url_with_string as cerise_abi::HostFn),
        ("URLWithString:relativeToURL:", |m| {
            match relative_string(m) {
                Some(s) => ret(m, url(&s)),
                None => ret(m, 0),
            }
        }),
        ("fileURLWithPath:", file_url_with_path),
        ("fileURLWithPath:isDirectory:", file_url_with_path_is_dir),
        ("fileURLWithPath:relativeToURL:", |m| {
            let base = m.x(3);
            file_url_with_path_relative(m, false, base)
        }),
        ("fileURLWithPath:isDirectory:relativeToURL:", |m| {
            let (is_dir, base) = (m.x(3) & 0xff != 0, m.x(4));
            file_url_with_path_relative(m, is_dir, base)
        }),
    ] {
        cm(url_cls, sel, f);
    }
    for (sel, f) in [
        (
            "initWithString:",
            url_init_with_string as cerise_abi::HostFn,
        ),
        ("initWithString:relativeToURL:", |m| {
            let obj = m.x(0);
            match relative_string(m) {
                Some(s) => {
                    objc::payload(obj, |u: &mut UrlData| u.string = s);
                    ret(m, obj)
                }
                None => {
                    objc::release(m, obj)?;
                    ret(m, 0)
                }
            }
        }),
        ("initFileURLWithPath:", init_file_url_with_path),
        (
            "initFileURLWithPath:isDirectory:",
            init_file_url_with_path_is_dir,
        ),
        ("initFileURLWithPath:relativeToURL:", |m| {
            let base = m.x(3);
            init_file_url_with_path_relative(m, false, base)
        }),
        ("initFileURLWithPath:isDirectory:relativeToURL:", |m| {
            let (is_dir, base) = (m.x(3) & 0xff != 0, m.x(4));
            init_file_url_with_path_relative(m, is_dir, base)
        }),
        ("absoluteString", absolute_string),
        ("relativeString", |m| match relative_of(m.x(0)) {
            Some((rel, _)) => ret(m, string(&rel)),
            None => absolute_string(m),
        }),
        ("description", absolute_string),
        // A relative URL's absolute form is a URL of its own, without
        // the base.
        ("absoluteURL", |m| match relative_of(m.x(0)) {
            Some(_) => {
                let s = url_string(m.x(0));
                ret(m, url(&s))
            }
            None => returns_self(m),
        }),
        ("standardizedURL", standardized_url),
        // A file URL is already a path-based file URL here (there are no
        // file reference URLs); anything else has none.
        ("filePathURL", |m| {
            let obj = m.x(0);
            let v = if file_path(obj).is_some() { obj } else { 0 };
            ret(m, v)
        }),
        ("fileReferenceURL", |m| {
            let obj = m.x(0);
            let v = if file_path(obj).is_some() { obj } else { 0 };
            ret(m, v)
        }),
        ("baseURL", |m| match relative_of(m.x(0)) {
            Some((_, base)) => ret(m, url(&base)),
            None => null(m),
        }),
        ("scheme", scheme),
        ("host", host),
        ("port", port),
        ("user", user),
        ("password", password),
        ("query", query),
        ("fragment", fragment),
        ("path", path),
        ("relativePath", |m| match relative_of(m.x(0)) {
            Some((rel, _)) => ret(m, string(rel.trim_end_matches('/'))),
            None => path(m),
        }),
        ("lastPathComponent", last_path_component),
        ("pathExtension", path_extension),
        ("isFileURL", is_file_url),
        (
            "checkResourceIsReachableAndReturnError:",
            check_resource_is_reachable,
        ),
        (
            "checkPromisedItemIsReachableAndReturnError:",
            check_resource_is_reachable,
        ),
        ("URLByStandardizingPath", standardizing_path),
        // The app's sandbox has no symbolic links of its own to resolve,
        // so this is the standardized path.
        ("URLByResolvingSymlinksInPath", standardizing_path),
        ("pathComponents", |m| {
            let path = path_of(&parts(m));
            let items: Vec<Id> = super::nsstring::path_components(&path)
                .iter()
                .map(|p| string(p))
                .collect();
            ret(m, super::array(&items))
        }),
        ("isFileReferenceURL", |m| ret_bool(m, false)),
        ("resourceSpecifier", |m| {
            let s = url_string(m.x(0));
            let rest = match s.split_once(':') {
                Some((scheme, rest)) if !scheme.contains('/') => rest.to_owned(),
                _ => s,
            };
            ret(m, string(&rest))
        }),
        ("dataRepresentation", |m| {
            let s = url_string(m.x(0));
            ret(m, super::data::data(s.as_bytes()))
        }),
        ("hasDirectoryPath", has_directory_path),
        ("fileSystemRepresentation", file_system_representation),
        ("URLByAppendingPathComponent:", appending_path_component),
        (
            "URLByAppendingPathComponent:isDirectory:",
            appending_path_component_is_directory,
        ),
        ("URLByAppendingPathExtension:", appending_path_extension),
        (
            "URLByDeletingLastPathComponent",
            deleting_last_path_component,
        ),
        ("URLByDeletingPathExtension", deleting_path_extension),
        ("isEqual:", url_is_equal),
        ("hash", url_hash),
        ("copyWithZone:", super::obj_retain),
        ("setResourceValue:forKey:error:", set_resource_value),
        ("setResourceValues:error:", set_resource_value),
        ("resourceValuesForKeys:error:", resource_values_for_keys),
        ("getResourceValue:forKey:error:", get_resource_value),
        ("removeAllCachedResourceValues", |m| ret(m, 0)),
        ("removeCachedResourceValueForKey:", |m| ret(m, 0)),
        // An app's own container needs no security scope; as on iOS for
        // such URLs, starting access reports NO and stopping does nothing.
        ("startAccessingSecurityScopedResource", |m| {
            ret_bool(m, false)
        }),
        ("stopAccessingSecurityScopedResource", |m| ret(m, 0)),
        (
            "bookmarkDataWithOptions:includingResourceValuesForKeys:relativeToURL:error:",
            bookmark_data,
        ),
        (
            "initByResolvingBookmarkData:options:relativeToURL:bookmarkDataIsStale:error:",
            |m| {
                let obj = m.x(0);
                match resolve_bookmark(m) {
                    Some(s) => {
                        objc::payload(obj, |u: &mut UrlData| u.string = s);
                        ret(m, obj)
                    }
                    None => {
                        objc::release(m, obj)?;
                        ret(m, 0)
                    }
                }
            },
        ),
    ] {
        im(url_cls, sel, f);
    }
    cm(
        url_cls,
        "URLByResolvingBookmarkData:options:relativeToURL:bookmarkDataIsStale:error:",
        |m| match resolve_bookmark(m) {
            Some(s) => ret(m, url(&s)),
            None => ret(m, 0),
        },
    );

    let bundle = define_class("NSBundle", Some(nsobject), true);
    cm(bundle, "mainBundle", main_bundle);
    for (sel, f) in [
        ("bundlePath", bundle_path as cerise_abi::HostFn),
        ("resourcePath", bundle_path),
        ("bundleURL", bundle_url),
        ("resourceURL", bundle_url),
        ("pathForResource:ofType:", path_for_resource),
        ("URLForResource:withExtension:", url_for_resource),
        ("objectForInfoDictionaryKey:", info_value),
        ("infoDictionary", info_dictionary),
        ("localizedInfoDictionary", info_dictionary),
        ("bundleIdentifier", bundle_identifier),
        ("localizedStringForKey:value:table:", localized_string),
        ("pathForResource:ofType:inDirectory:", path_for_resource),
        (
            "URLForResource:withExtension:subdirectory:",
            url_for_resource,
        ),
        ("executablePath", |m| {
            let b = m.x(0);
            let exe = info_of(b)
                .get("CFBundleExecutable")
                .and_then(|v| v.as_string().map(str::to_owned));
            let p = exe.map(|e| bundle_dir_of(b).join(e).display().to_string());
            opt_string(m, p)
        }),
        ("privateFrameworksPath", |m| {
            let p = bundle_dir_of(m.x(0))
                .join("Frameworks")
                .display()
                .to_string();
            ret(m, string(&p))
        }),
        ("isLoaded", |m| ret(m, 1)),
        ("load", |m| ret(m, 1)),
    ] {
        im(bundle, sel, f);
    }
    cm(bundle, "bundleWithPath:", |m| {
        let Some(p) = string_value(m.x(2)) else {
            return ret(m, 0);
        };
        let b = bundle_at(m, std::path::PathBuf::from(p))?;
        ret(m, b)
    });
    cm(bundle, "bundleWithURL:", |m| {
        let u = m.x(2);
        let path = objc::send(m, u, "path", &[])?;
        let Some(p) = string_value(path) else {
            return ret(m, 0);
        };
        let b = bundle_at(m, std::path::PathBuf::from(p))?;
        ret(m, b)
    });
    // Bundles are shared, one for each folder, as on iOS: the allocated
    // receiver gives way to it, and nil when there's no such folder.
    im(bundle, "initWithPath:", |m| {
        let (obj, p) = (m.x(0), string_value(m.x(2)));
        objc::release(m, obj)?;
        let b = match p {
            Some(p) => bundle_at(m, std::path::PathBuf::from(p))?,
            None => 0,
        };
        ret(m, b)
    });
    im(bundle, "initWithURL:", |m| {
        let (obj, u) = (m.x(0), m.x(2));
        objc::release(m, obj)?;
        let path = if u == 0 {
            0
        } else {
            objc::send(m, u, "path", &[])?
        };
        let b = match string_value(path) {
            Some(p) => bundle_at(m, std::path::PathBuf::from(p))?,
            None => 0,
        };
        ret(m, b)
    });
    cm(bundle, "bundleForClass:", |m| {
        let path = bundle_of_image(crate::libsystem::dyld::image_path_containing(m.x(2)));
        let b = bundle_at(m, path)?;
        ret(m, b)
    });
    // The frameworks the app embeds; the system's are host code, not bundles.
    cm(bundle, "allFrameworks", |m| {
        let frameworks = main_bundle_path().join("Frameworks");
        let mut items = Vec::new();
        if let Ok(entries) = crate::host::files().read_dir(&frameworks) {
            for e in entries {
                if e.name.ends_with(".framework") {
                    let b = bundle_at(m, crate::host::names::join(&frameworks, &e.name))?;
                    items.push(b);
                }
            }
        }
        ret(m, super::collections::array(&items))
    });
    cm(bundle, "allBundles", |m| {
        main_bundle(m)?;
        let main = m.x(0);
        ret(m, super::collections::array(&[main]))
    });
    cm(bundle, "bundleWithIdentifier:", |m| {
        let Some(id) = string_value(m.x(2)) else {
            return ret(m, 0);
        };
        // The app and the frameworks it embeds.
        let main = main_bundle_path();
        let mut dirs = vec![main.clone()];
        let frameworks = main.join("Frameworks");
        if let Ok(entries) = crate::host::files().read_dir(&frameworks) {
            dirs.extend(
                entries
                    .into_iter()
                    .map(|e| crate::host::names::join(&frameworks, &e.name)),
            );
        }
        for d in dirs {
            let info = crate::host::files::read_plist(&d.join("Info.plist"));
            let found = info
                .as_ref()
                .and_then(|v| v.as_dictionary())
                .and_then(|i| i.get("CFBundleIdentifier"))
                .and_then(|v| v.as_string())
                == Some(id.as_str());
            if found {
                let b = bundle_at(m, d)?;
                return ret(m, b);
            }
        }
        ret(m, 0)
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn standardizes_as_foundation_does() {
        // Pairs from Foundation's standardizedURL on macOS 27.
        for (s, want) in [
            ("x://?a", "x:///?a"),
            ("x://", "x:///"),
            ("x://#f", "x:///#f"),
            ("x://h", "x://h"),
            ("x://h?a", "x://h?a"),
            ("x:///", "x:///"),
            ("x:", "x:"),
            ("a:b/../c", "a:b/../c"),
            ("http://h/a/./b/../c", "http://h/a/c"),
            ("file:///a/../b", "file:///b"),
            ("x://u@h:80/./p", "x://u@h:80/p"),
            ("x://h/a//b/../c", "x://h/a//c"),
            ("x://h/..", "x://h/"),
            ("rel/../x", "x"),
            (
                "helloexpo://?__expo_url=http%3A%2F%2F10.0.0.2%3A8081",
                "helloexpo:///?__expo_url=http%3A%2F%2F10.0.0.2%3A8081",
            ),
        ] {
            assert_eq!(super::standardize(s), want, "{s}");
        }
    }

    #[test]
    fn text_strings_files_parse() {
        let t = "/* c */\n\"A\" = \"one\";\n// line\nB = \"two\\n\\\"x\\\"\";\n";
        let d = super::parse_strings(t);
        assert_eq!(d["A"], "one");
        assert_eq!(d["B"], "two\n\"x\"");
    }

    use super::*;

    #[test]
    fn resolves_rfc3986_examples() {
        // RFC 3986, section 5.4.
        let base = "http://a/b/c/d;p?q";
        for (r, want) in [
            ("g:h", "g:h"),
            ("g", "http://a/b/c/g"),
            ("./g", "http://a/b/c/g"),
            ("g/", "http://a/b/c/g/"),
            ("/g", "http://a/g"),
            ("//g", "http://g"),
            ("?y", "http://a/b/c/d;p?y"),
            ("g?y", "http://a/b/c/g?y"),
            ("#s", "http://a/b/c/d;p?q#s"),
            ("", "http://a/b/c/d;p?q"),
            (".", "http://a/b/c/"),
            ("..", "http://a/b/"),
            ("../g", "http://a/b/g"),
            ("../..", "http://a/"),
            ("../../../g", "http://a/g"),
            ("/./g", "http://a/g"),
            ("g;x=1/../y", "http://a/b/c/y"),
        ] {
            assert_eq!(resolve_reference(r, base), want, "{r}");
        }
        assert_eq!(
            resolve_reference("about:home", "internal://local/"),
            "about:home"
        );
    }

    #[test]
    fn parses_user_password_and_port() {
        let p = parse("https://me:p%40ss@example.com:8443/x%2Fy%41");
        assert_eq!(p.user.as_deref(), Some("me"));
        assert_eq!(p.password.as_deref(), Some("p@ss"));
        assert_eq!(p.host.as_deref(), Some("example.com"));
        assert_eq!(p.port, Some(8443));
        assert_eq!(p.path, "/x/yA");
        let q = parse("https://example.com/");
        assert_eq!((q.user, q.password, q.port), (None, None, None));
    }

    #[test]
    fn parses_urls() {
        let p = parse("http://user@localhost:8081/index.bundle?platform=ios#top");
        assert_eq!(p.scheme.as_deref(), Some("http"));
        assert_eq!(p.host.as_deref(), Some("localhost"));
        assert_eq!(p.port, Some(8081));
        assert_eq!(p.path, "/index.bundle");
        assert_eq!(p.query.as_deref(), Some("platform=ios"));
        assert_eq!(p.fragment.as_deref(), Some("top"));
        let f = parse("file:///App.app/main%20file.jsbundle");
        assert_eq!(f.host.as_deref(), Some(""));
        assert_eq!(f.path, "/App.app/main file.jsbundle");
        assert_eq!(file_url_string("/a b", true), "file:///a%20b/");
        assert_eq!(with_path("http://h:1/x?q", "/y"), "http://h:1/y?q");
    }
}

#[cfg(test)]
mod relative_tests {
    use super::resolve_file_path;

    #[test]
    fn resolves_in_a_directory_base_or_beside_a_file_base() {
        assert_eq!(
            resolve_file_path("bios.bin", "file:///app/qemu/"),
            "/app/qemu/bios.bin"
        );
        assert_eq!(
            resolve_file_path("a/b", "file:///app/qemu/"),
            "/app/qemu/a/b"
        );
        assert_eq!(
            resolve_file_path("bios.bin", "file:///app/qemu"),
            "/app/bios.bin"
        );
        assert_eq!(resolve_file_path("x", "file:///My%20Docs/"), "/My Docs/x");
    }
}
