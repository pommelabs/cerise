//! CFNetwork's `CFHTTPMessage`, after Apple's CFHTTPMessage reference: an
//! HTTP request or response that apps build and serialize themselves, or
//! fill from bytes they read off a socket. WebSocket libraries such as
//! SocketRocket write their opening handshake with it and parse the
//! server's answer.
//!
//! A message keeps its headers in the order they were set; looking one up
//! ignores case, as HTTP field names do. Serializing a request writes the
//! URL's path and query (`GET /path?q HTTP/1.1`), then the headers, a
//! blank line and the body.

use cerise_abi::{HostFn, Machine, Result};

use super::{data, ret, string, string_value};
use crate::objc::{self, Class, Id, Payload};

#[derive(Default)]
struct Message {
    request: bool,
    method: String,
    url: String,
    version: String,
    status: i64,
    reason: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    /// Bytes appended and not yet parsed, until the header is complete.
    pending: Vec<u8>,
    header_complete: bool,
}

impl Payload for Message {
    fn references(&self) -> Vec<Id> {
        Vec::new()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl Message {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    fn set_header(&mut self, name: &str, value: Option<String>) {
        let at = self
            .headers
            .iter()
            .position(|(k, _)| k.eq_ignore_ascii_case(name));
        match (at, value) {
            (Some(i), Some(v)) => self.headers[i].1 = v,
            (Some(i), None) => {
                self.headers.remove(i);
            }
            (None, Some(v)) => self.headers.push((name.to_owned(), v)),
            (None, None) => {}
        }
    }

    fn serialize(&self) -> Vec<u8> {
        let first = if self.request {
            format!(
                "{} {} {}",
                self.method,
                request_target(&self.url),
                self.version
            )
        } else {
            let reason = if self.reason.is_empty() {
                reason_phrase(self.status)
            } else {
                &self.reason
            };
            format!("{} {} {}", self.version, self.status, reason)
        };
        let mut out = first.into_bytes();
        out.extend_from_slice(b"\r\n");
        for (k, v) in &self.headers {
            out.extend_from_slice(format!("{k}: {v}\r\n").as_bytes());
        }
        out.extend_from_slice(b"\r\n");
        out.extend_from_slice(&self.body);
        out
    }

    /// `CFHTTPMessageAppendBytes`: parses the start line and headers once
    /// they're all there; what follows is body. False if they can't be
    /// parsed.
    fn append(&mut self, bytes: &[u8]) -> bool {
        if self.header_complete {
            self.body.extend_from_slice(bytes);
            return true;
        }
        self.pending.extend_from_slice(bytes);
        let Some(end) = self.pending.windows(4).position(|w| w == b"\r\n\r\n") else {
            return true;
        };
        let head = String::from_utf8_lossy(&self.pending[..end]).into_owned();
        let rest = self.pending[end + 4..].to_vec();
        self.pending.clear();
        let mut lines = head.split("\r\n");
        let start = lines.next().unwrap_or_default();
        let mut parts = start.splitn(3, ' ');
        let (a, b, c) = (
            parts.next().unwrap_or_default(),
            parts.next().unwrap_or_default(),
            parts.next().unwrap_or_default(),
        );
        if self.request {
            if a.is_empty() || b.is_empty() || !c.starts_with("HTTP/") {
                return false;
            }
            self.method = a.to_owned();
            self.url = b.to_owned();
            self.version = c.to_owned();
        } else {
            let Ok(status) = b.parse() else {
                return false;
            };
            if !a.starts_with("HTTP/") {
                return false;
            }
            self.version = a.to_owned();
            self.status = status;
            self.reason = c.to_owned();
        }
        for line in lines {
            if let Some((k, v)) = line.split_once(':') {
                let v = v.trim().to_owned();
                // A repeated field joins its values, as CFNetwork does.
                match self.header(k.trim()).map(str::to_owned) {
                    Some(old) => self.set_header(k.trim(), Some(format!("{old}, {v}"))),
                    None => self.set_header(k.trim(), Some(v)),
                }
            }
        }
        self.header_complete = true;
        self.body = rest;
        true
    }
}

/// The path and query of `url`, as a request line names its target; `/`
/// when the URL has no path.
fn request_target(url: &str) -> String {
    let after_scheme = url.split_once("://").map_or(url, |(_, r)| r);
    let target = match after_scheme.find('/') {
        Some(i) => &after_scheme[i..],
        None => match after_scheme.find('?') {
            Some(i) => return format!("/{}", &after_scheme[i..]),
            None => "/",
        },
    };
    target.split('#').next().unwrap_or("/").to_owned()
}

fn reason_phrase(status: i64) -> &'static str {
    match status {
        101 => "Switching Protocols",
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        304 => "Not Modified",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "",
    }
}

crate::process_local! {
    static CLASS: crate::process::Cell<Class> = const { crate::process::Cell::new(0) };
}

fn new_message(f: impl FnOnce(&mut Message)) -> Id {
    let obj = objc::create_instance(CLASS.with(|c| c.get()));
    objc::payload(obj, f);
    obj
}

fn with<R>(obj: Id, f: impl FnOnce(&mut Message) -> R) -> Option<R> {
    if obj == 0 {
        return None;
    }
    objc::try_payload(obj, f)
}

fn retained_string(s: &str) -> Id {
    objc::retain(string(s))
}

fn create_request(m: &mut dyn Machine) -> Result<()> {
    let (method, url, version) = (m.x(1), m.x(2), m.x(3));
    let url = super::url::url_string(url);
    let obj = new_message(|msg| {
        msg.request = true;
        msg.method = string_value(method).unwrap_or_else(|| "GET".into());
        msg.url = url;
        msg.version = string_value(version).unwrap_or_else(|| "HTTP/1.1".into());
    });
    ret(m, obj)
}

fn create_response(m: &mut dyn Machine) -> Result<()> {
    let (status, reason, version) = (m.x(1) as i64, m.x(2), m.x(3));
    let obj = new_message(|msg| {
        msg.status = status;
        msg.reason = string_value(reason).unwrap_or_default();
        msg.version = string_value(version).unwrap_or_else(|| "HTTP/1.1".into());
    });
    ret(m, obj)
}

fn create_empty(m: &mut dyn Machine) -> Result<()> {
    let request = m.x(1) & 0xff != 0;
    let obj = new_message(|msg| msg.request = request);
    ret(m, obj)
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CFHTTPMessageCreateRequest", create_request),
        ("_CFHTTPMessageCreateResponse", create_response),
        ("_CFHTTPMessageCreateEmpty", create_empty),
        ("_CFHTTPMessageIsRequest", |m| {
            let v = with(m.x(0), |msg| msg.request).unwrap_or(false);
            ret(m, v as u64)
        }),
        ("_CFHTTPMessageSetHeaderFieldValue", |m| {
            let (obj, field, value) = (m.x(0), m.x(1), m.x(2));
            let field = string_value(field).unwrap_or_default();
            let value = string_value(value);
            with(obj, |msg| msg.set_header(&field, value));
            Ok(())
        }),
        ("_CFHTTPMessageCopyHeaderFieldValue", |m| {
            let (obj, field) = (m.x(0), m.x(1));
            let field = string_value(field).unwrap_or_default();
            let v = with(obj, |msg| msg.header(&field).map(str::to_owned)).flatten();
            ret(m, v.map_or(0, |v| retained_string(&v)))
        }),
        ("_CFHTTPMessageCopyAllHeaderFields", |m| {
            let headers = with(m.x(0), |msg| msg.headers.clone()).unwrap_or_default();
            let entries: Vec<(Id, Id)> = headers
                .iter()
                .map(|(k, v)| (string(k), string(v)))
                .collect();
            let cls = objc::class_named("NSDictionary").expect("NSDictionary");
            let d = super::collections::new_dictionary_of(m, cls, &entries)?;
            ret(m, d)
        }),
        ("_CFHTTPMessageSetBody", |m| {
            let (obj, body) = (m.x(0), m.x(1));
            let bytes = if body == 0 {
                Vec::new()
            } else {
                data::bytes(m, body)?
            };
            with(obj, |msg| msg.body = bytes);
            Ok(())
        }),
        ("_CFHTTPMessageCopyBody", |m| {
            let body = with(m.x(0), |msg| msg.body.clone());
            ret(m, body.map_or(0, |b| data::new_data(&b)))
        }),
        ("_CFHTTPMessageCopySerializedMessage", |m| {
            let bytes = with(m.x(0), |msg| msg.serialize());
            ret(m, bytes.map_or(0, |b| data::new_data(&b)))
        }),
        ("_CFHTTPMessageAppendBytes", |m| {
            let (obj, bytes, len) = (m.x(0), m.x(1), m.x(2) as usize);
            // SAFETY: the app passes `len` bytes.
            let bytes = unsafe { std::slice::from_raw_parts(bytes as *const u8, len) }.to_vec();
            let ok = with(obj, |msg| msg.append(&bytes)).unwrap_or(false);
            ret(m, ok as u64)
        }),
        ("_CFHTTPMessageIsHeaderComplete", |m| {
            let v = with(m.x(0), |msg| msg.header_complete).unwrap_or(false);
            ret(m, v as u64)
        }),
        ("_CFHTTPMessageGetResponseStatusCode", |m| {
            let v = with(m.x(0), |msg| msg.status).unwrap_or(0);
            ret(m, v as u64)
        }),
        ("_CFHTTPMessageCopyResponseStatusLine", |m| {
            let line = with(m.x(0), |msg| {
                format!("{} {} {}", msg.version, msg.status, msg.reason)
                    .trim_end()
                    .to_owned()
            });
            ret(m, line.map_or(0, |l| retained_string(&l)))
        }),
        ("_CFHTTPMessageCopyRequestMethod", |m| {
            let v = with(m.x(0), |msg| msg.method.clone());
            ret(m, v.map_or(0, |v| retained_string(&v)))
        }),
        ("_CFHTTPMessageCopyRequestURL", |m| {
            let v = with(m.x(0), |msg| msg.url.clone());
            ret(m, v.map_or(0, |v| objc::retain(super::url::url(&v))))
        }),
        ("_CFHTTPMessageCopyVersion", |m| {
            let v = with(m.x(0), |msg| msg.version.clone());
            ret(m, v.map_or(0, |v| retained_string(&v)))
        }),
    ]
}

pub(crate) fn setup(nsobject: Class) {
    let cls = objc::define_class("_CeriseHTTPMessage", Some(nsobject), true);
    CLASS.with(|c| c.set(cls));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_a_websocket_handshake() {
        let mut msg = Message {
            request: true,
            method: "GET".into(),
            url: "http://localhost:8081/message?device=x&app=y".into(),
            version: "HTTP/1.1".into(),
            ..Default::default()
        };
        msg.set_header("Host", Some("localhost:8081".into()));
        msg.set_header("Upgrade", Some("websocket".into()));
        msg.set_header("host", Some("localhost:8082".into()));
        assert_eq!(
            String::from_utf8(msg.serialize()).unwrap(),
            "GET /message?device=x&app=y HTTP/1.1\r\nHost: localhost:8082\r\n\
             Upgrade: websocket\r\n\r\n"
        );
        assert_eq!(request_target("ws://h:1"), "/");
        assert_eq!(request_target("ws://h:1?a=b"), "/?a=b");
    }

    #[test]
    fn parses_a_response_in_pieces() {
        let mut msg = Message::default();
        assert!(msg.append(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n"));
        assert!(!msg.header_complete);
        assert!(msg.append(b"Sec-WebSocket-Accept: abc=\r\n\r\n\x81\x00"));
        assert!(msg.header_complete);
        assert_eq!(msg.status, 101);
        assert_eq!(msg.header("upgrade"), Some("websocket"));
        assert_eq!(msg.header("Sec-WebSocket-Accept"), Some("abc="));
        assert_eq!(msg.body, b"\x81\x00");
        let mut bad = Message::default();
        assert!(!bad.append(b"garbage\r\n\r\n"));
    }
}
