//! The network side of URL loading: runs one request on a host thread of
//! its own and reports what happens as [`Event`]s, in order.
//!
//! Nothing here touches app code or Objective-C objects, so a slow server
//! never holds up an app thread: URLSession and NSURLConnection turn the
//! events into delegate calls and completion handlers on the queues and
//! run loops the app chose, as iOS does.
//!
//! HTTP and HTTPS go through `ureq` with rustls. Certificates are checked
//! against the host's trust store, as Apple's Simulator trusts the Mac's,
//! and the host's proxy settings (`HTTPS_PROXY` and so on) apply. Redirects
//! are followed and gzip and Brotli bodies decoded, as CFNetwork does.
//! `data:` and `file:` URLs are answered locally.

use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

/// A request, copied out of an NSURLRequest.
#[derive(Clone, Debug, Default)]
pub struct Request {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    /// Seconds without progress before the request fails.
    pub timeout: f64,
}

/// What an [`Error`] is, as an `NSURLErrorDomain` code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    Cancelled = -999,
    BadUrl = -1000,
    TimedOut = -1001,
    UnsupportedUrl = -1002,
    CannotFindHost = -1003,
    CannotConnectToHost = -1004,
    ConnectionLost = -1005,
    TooManyRedirects = -1007,
    ResourceUnavailable = -1008,
    BadServerResponse = -1011,
    CannotDecodeContentData = -1016,
    FileDoesNotExist = -1100,
    SecureConnectionFailed = -1200,
    ServerCertificateUntrusted = -1202,
}

impl ErrorKind {
    /// `NSURLErrorDomain`'s code.
    pub fn code(self) -> i64 {
        self as i64
    }

    /// The localized description iOS gives (in English).
    pub fn description(self) -> &'static str {
        match self {
            ErrorKind::Cancelled => "cancelled",
            ErrorKind::BadUrl => "unsupported URL",
            ErrorKind::TimedOut => "The request timed out.",
            ErrorKind::UnsupportedUrl => "unsupported URL",
            ErrorKind::CannotFindHost => "A server with the specified hostname could not be found.",
            ErrorKind::CannotConnectToHost => "Could not connect to the server.",
            ErrorKind::ConnectionLost => "The network connection was lost.",
            ErrorKind::TooManyRedirects => "too many HTTP redirects",
            ErrorKind::ResourceUnavailable => "resource unavailable",
            ErrorKind::BadServerResponse => "bad server response",
            ErrorKind::CannotDecodeContentData => "cannot decode raw data",
            ErrorKind::FileDoesNotExist => "The requested URL was not found on this server.",
            ErrorKind::SecureConnectionFailed => {
                "An SSL error has occurred and a secure connection to the server cannot be made."
            }
            ErrorKind::ServerCertificateUntrusted => "The certificate for this server is invalid.",
        }
    }
}

/// Why a request failed.
#[derive(Clone, Debug)]
pub struct Error {
    pub kind: ErrorKind,
    /// The host's own account, for logs.
    pub detail: String,
}

impl Error {
    fn new(kind: ErrorKind, detail: impl Into<String>) -> Error {
        Error {
            kind,
            detail: detail.into(),
        }
    }
}

/// The head of a response.
#[derive(Clone, Debug)]
pub struct Head {
    /// The URL the response came from, after redirects.
    pub url: String,
    /// 0 for a URL that isn't HTTP.
    pub status: u16,
    pub headers: Vec<(String, String)>,
    /// From `Content-Length`, or -1.
    pub expected_length: i64,
    /// The MIME type, lowercased, without parameters.
    pub mime_type: Option<String>,
    /// The `charset` parameter of `Content-Type`.
    pub text_encoding: Option<String>,
}

/// What happened to a request, in order: once `Sent`, at most one `Head`,
/// any number of `Data`, then exactly one `Done`.
#[derive(Debug)]
pub enum Event {
    /// The request body went out: bytes sent, of how many.
    Sent(u64, u64),
    Head(Head),
    Data(Vec<u8>),
    Done(std::result::Result<(), Error>),
}

/// Cancels a request in flight. The request then ends with
/// [`ErrorKind::Cancelled`] unless it has already ended.
#[derive(Clone, Default, Debug)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Runs `request` on a new host thread. `sink` gets each event on that
/// thread; it must not block for long.
pub fn start(request: Request, cancel: Cancel, mut sink: impl FnMut(Event) + Send + 'static) {
    let process = crate::process::current();
    std::thread::Builder::new()
        .name("com.apple.CFNetwork.CustomProtocols".into())
        .spawn(move || {
            crate::process::enter(process);
            let result = run(&request, &cancel, &mut sink);
            let result = if cancel.is_cancelled() {
                Err(Error::new(ErrorKind::Cancelled, "cancelled"))
            } else {
                result
            };
            sink(Event::Done(result));
        })
        .expect("start a network thread");
}

/// Runs `request` on this thread, returning everything at once, as
/// `+[NSURLConnection sendSynchronousRequest:returningResponse:error:]`.
#[allow(clippy::result_large_err)]
pub fn fetch(request: &Request) -> std::result::Result<(Head, Vec<u8>), (Option<Head>, Error)> {
    let mut head = None;
    let mut body = Vec::new();
    let r = run(request, &Cancel::default(), &mut |e| match e {
        Event::Head(h) => head = Some(h),
        Event::Data(d) => body.extend_from_slice(&d),
        _ => {}
    });
    match (r, head) {
        (Ok(()), Some(h)) => Ok((h, body)),
        (Ok(()), None) => Err((
            None,
            Error::new(ErrorKind::BadServerResponse, "no response"),
        )),
        (Err(e), h) => Err((h, e)),
    }
}

fn run(
    request: &Request,
    cancel: &Cancel,
    sink: &mut dyn FnMut(Event),
) -> std::result::Result<(), Error> {
    let scheme = request
        .url
        .split_once(':')
        .map(|(s, _)| s.to_ascii_lowercase())
        .unwrap_or_default();
    match scheme.as_str() {
        "http" | "https" => run_http(request, cancel, sink),
        "data" => run_data(request, sink),
        "file" => run_file(request, sink),
        "" => Err(Error::new(ErrorKind::BadUrl, "no scheme")),
        _ => Err(Error::new(ErrorKind::UnsupportedUrl, scheme)),
    }
}

/// How much to read before handing data on.
const CHUNK: usize = 64 * 1024;

fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        let tls = ureq::tls::TlsConfig::builder()
            .root_certs(ureq::tls::RootCerts::PlatformVerifier)
            .build();
        ureq::Agent::new_with_config(
            ureq::Agent::config_builder()
                .http_status_as_error(false)
                // CFNetwork gives up after 16 redirects.
                .max_redirects(16)
                .save_redirect_history(false)
                .tls_config(tls)
                .proxy(ureq::Proxy::try_from_env())
                // The app's request sets these; see `run_http`.
                .user_agent(ureq::config::AutoHeaderValue::None)
                .build(),
        )
    })
}

fn run_http(
    request: &Request,
    cancel: &Cancel,
    sink: &mut dyn FnMut(Event),
) -> std::result::Result<(), Error> {
    let timeout = (request.timeout.is_finite() && request.timeout > 0.0)
        .then(|| Duration::from_secs_f64(request.timeout));
    let mut b = ureq::http::Request::builder()
        .method(request.method.as_str())
        .uri(request.url.as_str());
    for (k, v) in &request.headers {
        b = b.header(k.as_str(), v.as_str());
    }
    let body = request.body.clone().unwrap_or_default();
    let sent = body.len() as u64;
    let req = b
        .body(body)
        .map_err(|e| Error::new(ErrorKind::BadUrl, e.to_string()))?;
    let req = agent()
        .configure_request(req)
        .timeout_resolve(timeout)
        .timeout_connect(timeout)
        .timeout_recv_response(timeout)
        .timeout_per_read(timeout)
        .build();
    if cancel.is_cancelled() {
        return Ok(());
    }
    let response = agent().run(req).map_err(map_error)?;
    if sent > 0 {
        sink(Event::Sent(sent, sent));
    }
    if cancel.is_cancelled() {
        return Ok(());
    }
    use ureq::ResponseExt;
    let url = response.get_uri().to_string();
    let status = response.status().as_u16();
    let headers: Vec<(String, String)> = response
        .headers()
        .iter()
        .map(|(k, v)| {
            (
                title_case(k.as_str()),
                String::from_utf8_lossy(v.as_bytes()).into_owned(),
            )
        })
        .collect();
    let mut head = head(url, status, headers);
    head.expected_length = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok()?.trim().parse().ok())
        .unwrap_or(-1);
    sink(Event::Head(head));

    let mut reader = response
        .into_body()
        .into_with_config()
        .limit(u64::MAX)
        .reader();
    let mut buf = vec![0u8; CHUNK];
    loop {
        if cancel.is_cancelled() {
            return Ok(());
        }
        match reader.read(&mut buf) {
            Ok(0) => return Ok(()),
            Ok(n) => sink(Event::Data(buf[..n].to_vec())),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(map_io(&e)),
        }
    }
}

/// Header names as servers usually spell them (`content-type` becomes
/// `Content-Type`): HTTP/2 and the `http` crate lowercase them, but iOS
/// apps see them as sent over HTTP/1.1.
fn title_case(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut upper = true;
    for c in name.chars() {
        out.push(if upper { c.to_ascii_uppercase() } else { c });
        upper = c == '-';
    }
    out
}

fn head(url: String, status: u16, headers: Vec<(String, String)>) -> Head {
    let content_type = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
        .map(|(_, v)| v.clone());
    let (mime_type, text_encoding) = match content_type {
        Some(ct) => parse_content_type(&ct),
        None => (None, None),
    };
    Head {
        url,
        status,
        headers,
        expected_length: -1,
        mime_type,
        text_encoding,
    }
}

/// `text/html; charset="UTF-8"` as (`text/html`, `utf-8`).
pub fn parse_content_type(ct: &str) -> (Option<String>, Option<String>) {
    let mut parts = ct.split(';');
    let mime = parts
        .next()
        .map(|m| m.trim().to_ascii_lowercase())
        .filter(|m| !m.is_empty());
    let charset = parts.find_map(|p| {
        let (k, v) = p.split_once('=')?;
        k.trim()
            .eq_ignore_ascii_case("charset")
            .then(|| v.trim().trim_matches('"').to_ascii_lowercase())
    });
    (mime, charset)
}

fn map_error(e: ureq::Error) -> Error {
    let detail = e.to_string();
    let kind = match &e {
        ureq::Error::Timeout(_) => ErrorKind::TimedOut,
        ureq::Error::HostNotFound => ErrorKind::CannotFindHost,
        ureq::Error::ConnectionFailed | ureq::Error::ConnectProxyFailed(_) => {
            ErrorKind::CannotConnectToHost
        }
        ureq::Error::TooManyRedirects | ureq::Error::RedirectFailed => ErrorKind::TooManyRedirects,
        ureq::Error::BadUri(_) | ureq::Error::Http(_) => ErrorKind::BadUrl,
        ureq::Error::Io(io) => return map_io(io),
        ureq::Error::Rustls(_) | ureq::Error::Tls(_) | ureq::Error::TlsRequired => {
            if detail.to_ascii_lowercase().contains("certificate") {
                ErrorKind::ServerCertificateUntrusted
            } else {
                ErrorKind::SecureConnectionFailed
            }
        }
        ureq::Error::Decompress(..) => ErrorKind::CannotDecodeContentData,
        ureq::Error::Protocol(_) | ureq::Error::LargeResponseHeader(..) => {
            ErrorKind::BadServerResponse
        }
        _ => ErrorKind::ConnectionLost,
    };
    Error::new(kind, detail)
}

fn map_io(e: &std::io::Error) -> Error {
    use std::io::ErrorKind as K;
    let kind = match e.kind() {
        K::TimedOut | K::WouldBlock => ErrorKind::TimedOut,
        K::ConnectionRefused | K::AddrNotAvailable | K::NetworkUnreachable | K::HostUnreachable => {
            ErrorKind::CannotConnectToHost
        }
        K::InvalidData => {
            // rustls reports certificate problems as invalid data.
            if e.to_string().to_ascii_lowercase().contains("certificate") {
                ErrorKind::ServerCertificateUntrusted
            } else {
                ErrorKind::SecureConnectionFailed
            }
        }
        _ => ErrorKind::ConnectionLost,
    };
    Error::new(kind, e.to_string())
}

fn run_data(request: &Request, sink: &mut dyn FnMut(Event)) -> std::result::Result<(), Error> {
    // data:[<mediatype>][;base64],<data>
    let rest = &request.url["data:".len()..];
    let (meta, payload) = rest
        .split_once(',')
        .ok_or_else(|| Error::new(ErrorKind::BadUrl, "data URL without a comma"))?;
    let base64 = meta.ends_with(";base64");
    let meta = meta.strip_suffix(";base64").unwrap_or(meta);
    let meta = if meta.is_empty() {
        "text/plain;charset=US-ASCII"
    } else {
        meta
    };
    let decoded = percent_decode(payload);
    let bytes = if base64 {
        let text: String = String::from_utf8_lossy(&decoded)
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        super::data::base64_decode(&text, true)
            .ok_or_else(|| Error::new(ErrorKind::BadUrl, "bad base64 in data URL"))?
    } else {
        decoded
    };
    let mut h = head(request.url.clone(), 0, Vec::new());
    let (mime, charset) = parse_content_type(meta);
    h.mime_type = mime;
    h.text_encoding = charset;
    h.expected_length = bytes.len() as i64;
    sink(Event::Head(h));
    if !bytes.is_empty() {
        sink(Event::Data(bytes));
    }
    Ok(())
}

fn percent_decode(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

fn run_file(request: &Request, sink: &mut dyn FnMut(Event)) -> std::result::Result<(), Error> {
    let path = super::url::parse(&request.url).path;
    let path = String::from_utf8_lossy(&percent_decode(&path)).into_owned();
    let bytes = crate::host::files()
        .read(path.as_ref())
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => Error::new(ErrorKind::FileDoesNotExist, path.clone()),
            _ => Error::new(ErrorKind::ResourceUnavailable, e.to_string()),
        })?;
    let mut h = head(request.url.clone(), 0, Vec::new());
    h.mime_type = Some(mime_for_path(&path).to_owned());
    h.expected_length = bytes.len() as i64;
    sink(Event::Head(h));
    if !bytes.is_empty() {
        sink(Event::Data(bytes));
    }
    Ok(())
}

/// The MIME type for a file, by extension, as for `file:` URLs.
fn mime_for_path(path: &str) -> &'static str {
    let ext = path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    match ext.as_deref() {
        Some("html" | "htm") => "text/html",
        Some("txt") => "text/plain",
        Some("css") => "text/css",
        Some("js") => "text/javascript",
        Some("json") => "application/json",
        Some("xml") => "application/xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("svg") => "image/svg+xml",
        Some("pdf") => "application/pdf",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_type() {
        assert_eq!(
            parse_content_type("Text/HTML; charset=\"UTF-8\""),
            (Some("text/html".into()), Some("utf-8".into()))
        );
        assert_eq!(
            parse_content_type("application/json"),
            (Some("application/json".into()), None)
        );
    }

    #[test]
    fn header_names() {
        assert_eq!(title_case("content-type"), "Content-Type");
        assert_eq!(title_case("x-request-id"), "X-Request-Id");
    }

    #[test]
    fn data_urls() {
        let r = Request {
            method: "GET".into(),
            url: "data:text/plain;base64,aGVsbG8=".into(),
            ..Default::default()
        };
        let (head, body) = fetch(&r).unwrap();
        assert_eq!(body, b"hello");
        assert_eq!(head.mime_type.as_deref(), Some("text/plain"));
        let r = Request {
            url: "data:,a%20b".into(),
            ..r
        };
        assert_eq!(fetch(&r).unwrap().1, b"a b");
    }

    /// A one-shot HTTP/1.1 server on localhost that answers with `reply`
    /// and hands back the request it got.
    fn serve(reply: &'static str) -> (String, std::thread::JoinHandle<String>) {
        use std::io::Write;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/path?q=1", listener.local_addr().unwrap());
        let t = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut got = Vec::new();
            let mut buf = [0u8; 4096];
            while !got.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = s.read(&mut buf).unwrap();
                got.extend_from_slice(&buf[..n]);
            }
            s.write_all(reply.as_bytes()).unwrap();
            String::from_utf8_lossy(&got).into_owned()
        });
        (url, t)
    }

    #[test]
    fn http_get() {
        let (url, server) = serve(
            "HTTP/1.1 201 Created\r\nContent-Type: text/plain; charset=utf-8\r\n\
             Content-Length: 5\r\nSet-Cookie: a=1\r\nSet-Cookie: b=2\r\nConnection: close\r\n\r\nhello",
        );
        let r = Request {
            method: "GET".into(),
            url,
            headers: vec![("X-Test".into(), "yes".into())],
            body: None,
            timeout: 10.0,
        };
        let (head, body) = fetch(&r).unwrap();
        assert_eq!(body, b"hello");
        assert_eq!(head.status, 201);
        assert_eq!(head.expected_length, 5);
        assert_eq!(head.mime_type.as_deref(), Some("text/plain"));
        assert_eq!(head.text_encoding.as_deref(), Some("utf-8"));
        let cookies: Vec<_> = head
            .headers
            .iter()
            .filter(|(k, _)| k == "Set-Cookie")
            .collect();
        assert_eq!(cookies.len(), 2);
        let request = server.join().unwrap();
        assert!(
            request.starts_with("GET /path?q=1 HTTP/1.1\r\n"),
            "{request}"
        );
        assert!(
            request.to_ascii_lowercase().contains("x-test: yes"),
            "{request}"
        );
    }

    #[test]
    fn events_arrive_in_order_off_thread() {
        let (url, _server) =
            serve("HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
        let r = Request {
            method: "GET".into(),
            url,
            timeout: 10.0,
            ..Default::default()
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let caller = std::thread::current().id();
        start(r, Cancel::default(), move |e| {
            assert_ne!(std::thread::current().id(), caller);
            tx.send(e).unwrap();
        });
        let kinds: Vec<&str> = rx
            .iter()
            .map(|e| match e {
                Event::Sent(..) => "sent",
                Event::Head(_) => "head",
                Event::Data(_) => "data",
                Event::Done(Ok(())) => "done",
                Event::Done(Err(_)) => "error",
            })
            .collect();
        assert_eq!(kinds, ["head", "data", "done"]);
    }

    #[test]
    fn refused_connection() {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let r = Request {
            method: "GET".into(),
            url: format!("http://127.0.0.1:{port}/"),
            timeout: 5.0,
            ..Default::default()
        };
        assert_eq!(
            fetch(&r).unwrap_err().1.kind,
            ErrorKind::CannotConnectToHost
        );
    }

    #[test]
    fn unsupported_scheme() {
        let r = Request {
            url: "gopher://example.com/".into(),
            ..Default::default()
        };
        assert_eq!(fetch(&r).unwrap_err().1.kind, ErrorKind::UnsupportedUrl);
    }
}
