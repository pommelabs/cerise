//! HTTP for the host: what URL loading asks the network for.
//!
//! The runtime answers `data:` and `file:` URLs itself and hands every
//! `http` and `https` request to [`Http::run`] on a thread of its own.
//! [`StdHttp`] runs them with `ureq` and rustls: certificates are checked
//! against the host's trust store, as Apple's Simulator trusts the Mac's,
//! the host's proxy settings (`HTTPS_PROXY` and so on) apply, redirects
//! are followed and gzip and Brotli bodies decoded, as CFNetwork does. A
//! browser host would run them with `fetch`; built for wasm, `StdHttp`
//! has no network and fails every request as offline.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Runs HTTP and HTTPS requests.
pub trait Http: Send + Sync {
    /// Runs `request`, reporting what happens to `sink` in order: at most
    /// one [`Event::Sent`], at most one [`Event::Head`], then any number
    /// of [`Event::Data`]. The caller sends [`Event::Done`] with the
    /// result. Check `cancel` between steps and return `Ok(())` once it
    /// is set; the caller turns that into [`ErrorKind::Cancelled`].
    fn run(
        &self,
        request: &Request,
        cancel: &Cancel,
        sink: &mut dyn FnMut(Event),
    ) -> Result<(), Error> {
        #[cfg(not(target_arch = "wasm32"))]
        return std_http::run(request, cancel, sink);
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (request, cancel, sink);
            Err(Error::new(
                ErrorKind::NotConnectedToInternet,
                "no network in this build".to_string(),
            ))
        }
    }
}

/// [`Http`] on `ureq`.
#[derive(Debug, Default, Clone, Copy)]
pub struct StdHttp;

impl Http for StdHttp {}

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
    NotConnectedToInternet = -1009,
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
            ErrorKind::NotConnectedToInternet => "The Internet connection appears to be offline.",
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
    pub fn new(kind: ErrorKind, detail: impl Into<String>) -> Error {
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

impl Head {
    /// A head with its MIME type and text encoding read from
    /// `Content-Type`.
    pub fn new(url: String, status: u16, headers: Vec<(String, String)>) -> Head {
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

/// [`StdHttp`] on `ureq`.
#[cfg(not(target_arch = "wasm32"))]
mod std_http {
    use std::io::Read;
    use std::sync::OnceLock;
    use std::time::Duration;

    use super::{map_io, Cancel, Error, ErrorKind, Event, Head, Request};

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

    pub(super) fn run(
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
        let mut head = Head::new(url, status, headers);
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
    pub(super) fn title_case(name: &str) -> String {
        let mut out = String::with_capacity(name.len());
        let mut upper = true;
        for c in name.chars() {
            out.push(if upper { c.to_ascii_uppercase() } else { c });
            upper = c == '-';
        }
        out
    }

    fn map_error(e: ureq::Error) -> Error {
        let detail = e.to_string();
        let kind = match &e {
            ureq::Error::Timeout(_) => ErrorKind::TimedOut,
            ureq::Error::HostNotFound => ErrorKind::CannotFindHost,
            ureq::Error::ConnectionFailed | ureq::Error::ConnectProxyFailed(_) => {
                ErrorKind::CannotConnectToHost
            }
            ureq::Error::TooManyRedirects | ureq::Error::RedirectFailed => {
                ErrorKind::TooManyRedirects
            }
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
}

/// An I/O error as URL loading reports it.
pub fn map_io(e: &std::io::Error) -> Error {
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

#[cfg(test)]
mod tests {
    use super::std_http::title_case;

    #[test]
    fn header_names() {
        assert_eq!(title_case("content-type"), "Content-Type");
        assert_eq!(title_case("x-request-id"), "X-Request-Id");
    }
}
