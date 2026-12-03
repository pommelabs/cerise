//! The network side of URL loading: runs one request on a host thread of
//! its own and reports what happens as [`Event`]s, in order.
//!
//! Nothing here touches app code or Objective-C objects, so a slow server
//! never holds up an app thread: URLSession and NSURLConnection turn the
//! events into delegate calls and completion handlers on the queues and
//! run loops the app chose, as iOS does.
//!
//! HTTP and HTTPS go to the host's [`Http`](crate::host::http::Http)
//! (`ureq` by default). `data:` and `file:` URLs are answered here.

pub use crate::host::http::{parse_content_type, Cancel, Error, ErrorKind, Event, Head, Request};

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
        "http" | "https" => crate::host::current().http().run(request, cancel, sink),
        "data" => run_data(request, sink),
        "file" => run_file(request, sink),
        "" => Err(Error::new(ErrorKind::BadUrl, "no scheme")),
        _ => Err(Error::new(ErrorKind::UnsupportedUrl, scheme)),
    }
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
    let mut h = Head::new(request.url.clone(), 0, Vec::new());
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
    let mut h = Head::new(request.url.clone(), 0, Vec::new());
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
    use std::io::Read;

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
