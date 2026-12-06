//! LinkPresentation's metadata fetching, and the `NSItemProvider` it hands
//! images out through.
//!
//! `LPMetadataProvider` loads a page and reads from its HTML what Apple
//! documents it reads: the title (`og:title`, else `<title>`), the preview
//! image (`og:image` and the Twitter card tags) and the icon (`<link
//! rel="icon">` or `apple-touch-icon`, else `/favicon.ico`). A URL that is
//! itself an image becomes the preview image. The image and icon come as
//! item providers that download them when they are loaded.
//!
//! The classes are declared in declared.rs; this adds their methods.

use cerise_abi::{HostFn, Machine, Result};

use crate::foundation::{self, props, string, string_value};
use crate::host::http::{ErrorKind, Request};
use crate::objc::{self, Class, Id};

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

const LP_ERROR_DOMAIN: &str = "LPErrorDomain";
const LP_ERROR_FETCH_FAILED: i64 = 2;
const LP_ERROR_FETCH_CANCELLED: i64 = 3;
const LP_ERROR_FETCH_TIMED_OUT: i64 = 4;

/// LinkPresentation fetches as Safari on the device does.
const USER_AGENT: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_6 like Mac OS X) \
     AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.6 Mobile/15E148 Safari/604.1";

/// What a page says about itself.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct PageInfo {
    pub title: Option<String>,
    pub image: Option<String>,
    pub icon: Option<String>,
}

/// A tag's attributes, names lowercased, values with the common entities
/// decoded.
fn attributes(tag: &str) -> Vec<(String, String)> {
    let b = tag.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b'/') {
            i += 1;
        }
        let start = i;
        while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'=' && b[i] != b'/' {
            i += 1;
        }
        if start == i {
            i += 1;
            continue;
        }
        let name = tag[start..i].to_ascii_lowercase();
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < b.len() && b[i] == b'=' {
            i += 1;
            while i < b.len() && b[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < b.len() && (b[i] == b'"' || b[i] == b'\'') {
                let q = b[i];
                let s = i + 1;
                i = s;
                while i < b.len() && b[i] != q {
                    i += 1;
                }
                value = tag[s..i.min(b.len())].to_string();
                i += 1;
            } else {
                let s = i;
                while i < b.len() && !b[i].is_ascii_whitespace() {
                    i += 1;
                }
                value = tag[s..i].to_string();
            }
        }
        out.push((name, decode_entities(value.trim())));
    }
    out
}

fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(end) = rest[..rest.len().min(12)].find(';') else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..end];
        let c = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some('\u{a0}'),
            _ => entity
                .strip_prefix("#x")
                .or_else(|| entity.strip_prefix("#X"))
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| entity.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match c {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Reads a page's title, preview image and icon, as URLs resolved against
/// `base`.
pub(crate) fn page_info(html: &str, base: &str) -> PageInfo {
    let lower = html.to_ascii_lowercase();
    // The head is enough, and stops a long page from being scanned.
    let end = lower.find("</head").unwrap_or(lower.len().min(512 * 1024));
    let (html, lower) = (&html[..end], &lower[..end]);
    let mut metas: Vec<(String, String)> = Vec::new();
    let mut icons: Vec<(bool, String)> = Vec::new();
    let mut title = None;
    let mut at = 0;
    while let Some(open) = lower[at..].find('<').map(|p| p + at) {
        let Some(close) = lower[open..].find('>').map(|p| p + open) else {
            break;
        };
        let tag = &html[open + 1..close];
        let name_end = tag
            .find(|c: char| c.is_ascii_whitespace() || c == '/' || c == '>')
            .unwrap_or(tag.len());
        let name = tag[..name_end].to_ascii_lowercase();
        at = close + 1;
        match name.as_str() {
            "meta" => {
                let a = attributes(&tag[name_end..]);
                let get = |k: &str| a.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
                if let (Some(key), Some(content)) =
                    (get("property").or_else(|| get("name")), get("content"))
                {
                    metas.push((key.to_ascii_lowercase(), content));
                }
            }
            "link" => {
                let a = attributes(&tag[name_end..]);
                let get = |k: &str| a.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
                if let (Some(rel), Some(href)) = (get("rel"), get("href")) {
                    let rels: Vec<String> = rel
                        .split_whitespace()
                        .map(|r| r.to_ascii_lowercase())
                        .collect();
                    let touch = rels.iter().any(|r| r.starts_with("apple-touch-icon"));
                    if touch || rels.iter().any(|r| r == "icon") {
                        icons.push((touch, href));
                    }
                }
            }
            "title" if title.is_none() => {
                if let Some(e) = lower[at..].find("</title") {
                    let t = decode_entities(html[at..at + e].trim());
                    title = Some(t.split_whitespace().collect::<Vec<_>>().join(" "));
                    at += e;
                }
            }
            "script" | "style" => {
                if let Some(e) = lower[at..].find(&format!("</{name}")) {
                    at += e;
                }
            }
            _ => {}
        }
    }
    let meta = |keys: &[&str]| {
        keys.iter()
            .find_map(|k| metas.iter().find(|(n, v)| n == k && !v.is_empty()))
            .map(|(_, v)| v.clone())
    };
    let resolve = |u: String| foundation::url::resolve_reference(&u, base);
    let icon = icons
        .iter()
        .find(|(touch, _)| *touch)
        .or(icons.first())
        .map(|(_, h)| resolve(h.clone()))
        .or_else(|| {
            let p = foundation::url::parse(base);
            let scheme = p.scheme.as_deref().unwrap_or("https");
            p.host
                .as_ref()
                .map(|h| format!("{scheme}://{h}/favicon.ico"))
        });
    PageInfo {
        title: meta(&["og:title", "twitter:title"])
            .or(title)
            .filter(|t| !t.is_empty()),
        image: meta(&[
            "og:image",
            "og:image:url",
            "og:image:secure_url",
            "twitter:image",
            "twitter:image:src",
        ])
        .map(resolve),
        icon,
    }
}

fn get_request(url: &str, timeout: f64) -> Request {
    Request {
        method: "GET".into(),
        url: url.into(),
        headers: vec![
            ("User-Agent".into(), USER_AGENT.into()),
            ("Accept".into(), "*/*".into()),
            ("Accept-Language".into(), "en-US,en;q=0.9".into()),
        ],
        body: None,
        timeout,
    }
}

/// Runs `work` on a thread of its own, then `done` with its result on the
/// main queue.
fn in_background<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    done: impl FnOnce(&mut dyn Machine, T) -> Result<()> + Send + 'static,
) {
    crate::host::platform::spawn("com.apple.LinkPresentation", move || {
        let v = work();
        let job: crate::dispatch::HostJob = Box::new(move |m| done(m, v));
        if let Err(e) = crate::dispatch::async_host(crate::dispatch::main_queue(), job) {
            crate::host::current()
                .environment()
                .log(&format!("cerise: can't deliver link metadata: {e:?}"));
        }
    });
}

/// A new item provider that loads an image: from `bytes` if it has them,
/// else by downloading `url`.
fn new_image_provider(m: &mut dyn Machine, url: Option<&str>, bytes: Option<&[u8]>) -> Result<Id> {
    let cls = objc::class_named("NSItemProvider").unwrap_or(0);
    let p = objc::send(m, cls, "new", &[])?;
    if let Some(u) = url {
        props::set_object(m, p, "_url", foundation::url::url(u))?;
    }
    if let Some(b) = bytes {
        props::set_object(m, p, "_data", foundation::data::data(b))?;
    }
    props::set_object(m, p, "_type", string("public.image"))?;
    Ok(objc::autorelease(p))
}

/// Ends a fetch: calls `handler` with the metadata or an error, then lets
/// go of the handler and the provider.
fn finish(m: &mut dyn Machine, provider: Id, handler: Id, metadata: Id, error: Id) -> Result<()> {
    let r = crate::blocks::invoke(m, handler, &[metadata, error]);
    objc::release(m, handler)?;
    objc::release(m, provider)?;
    r
}

type Fetched = std::result::Result<(crate::host::http::Head, Vec<u8>), ErrorKind>;

fn start_fetching(m: &mut dyn Machine, provider: Id, url: String, handler: Id) -> Result<()> {
    if props::get(provider, "_started") != 0 {
        crate::host::current()
            .environment()
            .log("cerise: an LPMetadataProvider can only fetch once; this fetch fails");
        let e = foundation::error::error(m, LP_ERROR_DOMAIN, LP_ERROR_FETCH_FAILED, None)?;
        return crate::blocks::invoke(m, handler, &[0, e]);
    }
    props::set_raw(provider, "_started", 1);
    let handler = crate::blocks::copy(m, handler)?;
    objc::retain(provider);
    let timeout = match props::get_f64(provider, "timeout") {
        t if t > 0.0 => t,
        _ => 30.0,
    };
    let original = url.clone();
    in_background(
        move || -> Fetched {
            crate::foundation::http::fetch(&get_request(&url, timeout)).map_err(|(_, e)| e.kind)
        },
        move |m, fetched| {
            if props::get(provider, "_cancelled") != 0 {
                let e = foundation::error::error(
                    m,
                    LP_ERROR_DOMAIN,
                    LP_ERROR_FETCH_CANCELLED,
                    Some("The metadata fetch was cancelled."),
                )?;
                return finish(m, provider, handler, 0, e);
            }
            let (head, body) = match fetched {
                Ok((h, b)) if h.status < 400 => (h, b),
                Ok(_) | Err(_) => {
                    let code = if matches!(fetched, Err(ErrorKind::TimedOut)) {
                        LP_ERROR_FETCH_TIMED_OUT
                    } else {
                        LP_ERROR_FETCH_FAILED
                    };
                    let e = foundation::error::error(
                        m,
                        LP_ERROR_DOMAIN,
                        code,
                        Some("The metadata could not be fetched."),
                    )?;
                    return finish(m, provider, handler, 0, e);
                }
            };
            let cls = objc::class_named("LPLinkMetadata").unwrap_or(0);
            let md = objc::autorelease(objc::send(m, cls, "new", &[])?);
            let final_url = if head.url.is_empty() {
                original.clone()
            } else {
                head.url.clone()
            };
            props::set_object(m, md, "originalURL", foundation::url::url(&original))?;
            props::set_object(m, md, "URL", foundation::url::url(&final_url))?;
            let is_image = head
                .mime_type
                .as_deref()
                .is_some_and(|t| t.starts_with("image/"));
            if is_image {
                let p = new_image_provider(m, None, Some(&body))?;
                props::set_object(m, md, "imageProvider", p)?;
            } else {
                let info = page_info(&String::from_utf8_lossy(&body), &final_url);
                if let Some(t) = &info.title {
                    props::set_object(m, md, "title", string(t))?;
                }
                if props::get(provider, "shouldFetchSubresources") != 0 {
                    if let Some(u) = &info.image {
                        let p = new_image_provider(m, Some(u), None)?;
                        props::set_object(m, md, "imageProvider", p)?;
                    }
                    if let Some(u) = &info.icon {
                        let p = new_image_provider(m, Some(u), None)?;
                        props::set_object(m, md, "iconProvider", p)?;
                    }
                }
            }
            finish(m, provider, handler, md, 0)
        },
    );
    Ok(())
}

/// `-[NSItemProvider loadObjectOfClass:completionHandler:]` for images:
/// decodes the provider's data, downloading it first if it has a URL.
fn load_image(m: &mut dyn Machine, provider: Id, handler: Id) -> Result<()> {
    let handler = crate::blocks::copy(m, handler)?;
    objc::retain(provider);
    let data = props::get(provider, "_data");
    let bytes = (data != 0).then(|| foundation::data::bytes_of(data));
    let url = foundation::url::url_string(props::get(provider, "_url"));
    in_background(
        move || -> Option<Vec<u8>> {
            match bytes {
                Some(b) => Some(b),
                None if !url.is_empty() => crate::foundation::http::fetch(&get_request(&url, 30.0))
                    .ok()
                    .filter(|(h, _)| h.status < 400)
                    .map(|(_, b)| b),
                None => None,
            }
        },
        move |m, bytes| {
            let bitmap = bytes.as_deref().and_then(crate::uikit::image::decode_image);
            let (image, error) = match bitmap {
                Some(b) => (
                    objc::autorelease(crate::uikit::image::new_bitmap_image(
                        std::sync::Arc::new(b),
                        1.0,
                        None,
                    )),
                    0,
                ),
                None => (
                    0,
                    foundation::error::error(
                        m,
                        "NSItemProviderErrorDomain",
                        -1000,
                        Some("Cannot load representation of type public.image"),
                    )?,
                ),
            };
            let r = crate::blocks::invoke(m, handler, &[image, error]);
            objc::release(m, handler)?;
            objc::release(m, provider)?;
            r
        },
    );
    Ok(())
}

fn is_image_class(cls: Id) -> bool {
    objc::class_named("UIImage").is_some_and(|c| c == cls)
}

pub(crate) fn setup() {
    let nsobject = foundation::nsobject();
    let class = |name: &str| -> Class {
        objc::class_named(name).unwrap_or_else(|| objc::define_class(name, Some(nsobject), true))
    };

    let provider = class("LPMetadataProvider");
    props::scalars(provider, &[("shouldFetchSubresources", 1)]);
    props::doubles(provider, &[("timeout", 30.0)]);
    let provider_methods: &[(&str, HostFn)] = &[
        ("startFetchingMetadataForURL:completionHandler:", |m| {
            let (p, u, h) = (m.x(0), m.x(2), m.x(3));
            let url = foundation::url::url_string(u);
            start_fetching(m, p, url, h)
        }),
        ("startFetchingMetadataForRequest:completionHandler:", |m| {
            let (p, r, h) = (m.x(0), m.x(2), m.x(3));
            let u = objc::send(m, r, "URL", &[])?;
            let url = foundation::url::url_string(u);
            start_fetching(m, p, url, h)
        }),
        ("cancel", |m| {
            props::set_raw(m.x(0), "_cancelled", 1);
            Ok(())
        }),
    ];
    for &(sel, f) in provider_methods {
        objc::add_method(provider, sel, f);
    }

    let metadata = class("LPLinkMetadata");
    props::objects(
        metadata,
        &[
            "originalURL",
            "URL",
            "iconProvider",
            "imageProvider",
            "videoProvider",
            "remoteVideoURL",
        ],
    );
    props::copies(metadata, &["title"]);
    objc::add_method(metadata, "copyWithZone:", |m| {
        let obj = m.x(0);
        let copy = objc::create_instance(objc::isa(obj));
        props::copy_all(obj, copy);
        ret(m, copy)
    });
    objc::add_class_method(metadata, "supportsSecureCoding", |m| ret(m, 1));

    let item = class("NSItemProvider");
    props::objects(item, &["_url", "_data", "_object", "_type"]);
    let item_methods: &[(&str, HostFn)] = &[
        ("initWithContentsOfURL:", |m| {
            let (obj, u) = (m.x(0), m.x(2));
            props::set_object(m, obj, "_url", u)?;
            ret(m, obj)
        }),
        ("initWithObject:", |m| {
            let (obj, o) = (m.x(0), m.x(2));
            props::set_object(m, obj, "_object", o)?;
            ret(m, obj)
        }),
        ("canLoadObjectOfClass:", |m| {
            let (obj, cls) = (m.x(0), m.x(2));
            let held = props::get(obj, "_object");
            let v = if held != 0 {
                objc::is_subclass(objc::isa(held), cls)
            } else {
                is_image_class(cls)
                    && (props::get(obj, "_data") != 0 || props::get(obj, "_url") != 0)
            };
            ret(m, v as u64)
        }),
        ("hasItemConformingToTypeIdentifier:", |m| {
            let (obj, t) = (m.x(0), m.x(2));
            let held = string_value(props::get(obj, "_type")).unwrap_or_default();
            let asked = string_value(t).unwrap_or_default();
            let v = !held.is_empty()
                && (held == asked || asked == "public.data" || asked == "public.item");
            ret(m, v as u64)
        }),
        ("registeredTypeIdentifiers", |m| {
            let t = props::get(m.x(0), "_type");
            let v = if t != 0 {
                foundation::array(&[t])
            } else {
                foundation::array(&[])
            };
            ret(m, v)
        }),
        ("loadObjectOfClass:completionHandler:", |m| {
            let (obj, cls, h) = (m.x(0), m.x(2), m.x(3));
            let held = props::get(obj, "_object");
            if held != 0 {
                objc::retain(held);
                let block = crate::blocks::copy(m, h)?;
                let job: crate::dispatch::HostJob = Box::new(move |m| {
                    let r = crate::blocks::invoke(m, block, &[held, 0]);
                    objc::release(m, held)?;
                    objc::release(m, block)?;
                    r
                });
                crate::dispatch::async_host(crate::dispatch::main_queue(), job)?;
            } else if is_image_class(cls) {
                load_image(m, obj, h)?;
            } else {
                let e = foundation::error::error(
                    m,
                    "NSItemProviderErrorDomain",
                    -1000,
                    Some("Cannot load an object of this class"),
                )?;
                crate::blocks::invoke(m, h, &[0, e])?;
            }
            // The NSProgress UIKit returns isn't tracked.
            ret(m, 0)
        }),
    ];
    for &(sel, f) in item_methods {
        objc::add_method(item, sel, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_open_graph_title_image_and_icon() {
        let html = r#"<!doctype html><html><head>
            <title>  Plain &amp; simple
              title </title>
            <meta property="og:title" content="Open Graph &quot;title&quot;">
            <meta name='twitter:image' content='/twitter.png'>
            <meta property=og:image content="https://cdn.example.com/hero.jpg">
            <link rel="shortcut icon" href="/favicon.png">
            <link rel="apple-touch-icon" sizes="180x180" href="touch.png">
            <script>var s = "<meta property='og:image' content='nope'>";</script>
            </head><body><meta property="og:image" content="late"></body></html>"#;
        let info = page_info(html, "https://www.example.com/news/story");
        assert_eq!(info.title.as_deref(), Some("Open Graph \"title\""));
        assert_eq!(
            info.image.as_deref(),
            Some("https://cdn.example.com/hero.jpg")
        );
        assert_eq!(
            info.icon.as_deref(),
            Some("https://www.example.com/news/touch.png")
        );
    }

    #[test]
    fn falls_back_to_the_title_tag_and_favicon() {
        let html = "<html><head><TITLE>Hello\n  world</TITLE></head></html>";
        let info = page_info(html, "https://example.org/a/b");
        assert_eq!(info.title.as_deref(), Some("Hello world"));
        assert_eq!(info.image, None);
        assert_eq!(
            info.icon.as_deref(),
            Some("https://example.org/favicon.ico")
        );
    }

    #[test]
    fn decodes_numeric_entities() {
        assert_eq!(decode_entities("caf&#233; &#x2014; a&b"), "café — a&b");
    }
}
