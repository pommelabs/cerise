//! URL loading: NSURLRequest, NSURLResponse, NSURLSessionConfiguration,
//! NSURLSession and its tasks.
//!
//! Requests, responses and configurations are plain property holders.
//! Sessions make tasks. A resumed task runs on a network thread of its own
//! ([`super::http`]); what happens is handed back, in order, as delegate
//! calls or a completion handler on the session's delegate queue, so the
//! app's threads never wait for the network.

use cerise_abi::{HostFn, Machine, Result};

use super::{collections, http, props, ret, string, string_value};
use crate::objc::{self, Class, Id};

crate::process_local! {
    static CLASSES: crate::process::Cell<(Class, Class, Class, Class, Class)> =
        const { crate::process::Cell::new((0, 0, 0, 0, 0)) };
    static NEXT_TASK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    static SHARED: std::sync::Mutex<Id> = std::sync::Mutex::new(0);
}

fn request_class() -> Class {
    CLASSES.with(|c| c.get()).0
}

fn mutable_request_class() -> Class {
    CLASSES.with(|c| c.get()).1
}

// ---- NSURLRequest -------------------------------------------------------------

fn request_init(m: &mut dyn Machine, obj: Id, url: Id, policy: u64, timeout: f64) -> Result<Id> {
    props::set_object(m, obj, "URL", url)?;
    props::set_raw(obj, "cachePolicy", policy);
    props::set_raw(obj, "timeoutInterval", timeout.to_bits());
    Ok(obj)
}

/// A request's header fields, as a mutable dictionary owned by it.
fn headers(m: &mut dyn Machine, obj: Id, create: bool) -> Result<Id> {
    let h = props::get(obj, "allHTTPHeaderFields");
    if h != 0 || !create {
        return Ok(h);
    }
    let cls = collections::classes().mutable_dictionary;
    let d = collections::new_dictionary_of(m, cls, &[])?;
    props::set_object(m, obj, "allHTTPHeaderFields", d)?;
    objc::release(m, d)?;
    Ok(d)
}

/// Header names compare without regard to case.
fn find_header(m: &mut dyn Machine, obj: Id, field: Id) -> Result<Option<(Id, Id)>> {
    let h = headers(m, obj, false)?;
    let want = string_value(field).unwrap_or_default().to_ascii_lowercase();
    Ok(collections::entries(h)
        .into_iter()
        .find(|&(k, _)| string_value(k).is_some_and(|k| k.to_ascii_lowercase() == want)))
}

fn value_for_header(m: &mut dyn Machine) -> Result<()> {
    let (obj, field) = (m.x(0), m.x(2));
    let v = find_header(m, obj, field)?.map_or(0, |(_, v)| v);
    ret(m, v)
}

fn set_header(m: &mut dyn Machine, append: bool) -> Result<()> {
    let (obj, value, field) = (m.x(0), m.x(2), m.x(3));
    let existing = find_header(m, obj, field)?;
    let h = headers(m, obj, true)?;
    // Keep a mutable copy: the property may hold an immutable dictionary.
    let h = if objc::is_subclass(objc::isa(h), collections::classes().mutable_dictionary) {
        h
    } else {
        let c = objc::send(m, h, "mutableCopy", &[])?;
        props::set_object(m, obj, "allHTTPHeaderFields", c)?;
        objc::release(m, c)?;
        c
    };
    let key = existing.map_or(field, |(k, _)| k);
    let value = match (append, existing) {
        (true, Some((_, old))) if value != 0 => {
            let joined = format!(
                "{},{}",
                string_value(old).unwrap_or_default(),
                string_value(value).unwrap_or_default()
            );
            string(&joined)
        }
        _ => value,
    };
    objc::send(m, h, "setObject:forKeyedSubscript:", &[value, key])?;
    Ok(())
}

fn request_copy(m: &mut dyn Machine, cls: Class) -> Result<()> {
    let obj = m.x(0);
    let copy = objc::create_instance(cls);
    props::copy_all(obj, copy);
    // Header fields are copied, not shared.
    let h = props::get(obj, "allHTTPHeaderFields");
    if h != 0 {
        let c = objc::send(m, h, "mutableCopy", &[])?;
        props::set_object(m, copy, "allHTTPHeaderFields", c)?;
        objc::release(m, c)?;
    }
    ret(m, copy)
}

// ---- NSURLSession ---------------------------------------------------------------

fn new_session(m: &mut dyn Machine, cls: Class, config: Id, delegate: Id, queue: Id) -> Result<Id> {
    let obj = objc::create_instance(cls);
    let config = if config == 0 {
        objc::send(
            m,
            CLASSES.with(|c| c.get()).2,
            "defaultSessionConfiguration",
            &[],
        )?
    } else {
        config
    };
    let config = objc::send(m, config, "copy", &[])?;
    props::set_object(m, obj, "configuration", config)?;
    objc::release(m, config)?;
    // A session keeps its delegate until it is invalidated.
    props::set_object(m, obj, "delegate", delegate)?;
    let queue = if queue == 0 {
        let q = objc::send(
            m,
            objc::class_named("NSOperationQueue").unwrap_or(0),
            "new",
            &[],
        )?;
        // The session's own queue is serial, as on iOS.
        objc::send(m, q, "setMaxConcurrentOperationCount:", &[1])?;
        objc::autorelease(q)
    } else {
        queue
    };
    props::set_object(m, obj, "delegateQueue", queue)?;
    Ok(objc::autorelease(obj))
}

/// Task kinds, by class.
#[derive(Clone, Copy)]
enum Kind {
    Data,
    Upload,
    Download,
}

fn make_task(m: &mut dyn Machine, session: Id, request: Id, handler: u64) -> Result<Id> {
    make_task_of(m, Kind::Data, session, request, handler)
}

fn make_task_of(
    m: &mut dyn Machine,
    kind: Kind,
    session: Id,
    request: Id,
    handler: u64,
) -> Result<Id> {
    let cls = match kind {
        Kind::Data => CLASSES.with(|c| c.get()).4,
        Kind::Upload => objc::class_named("NSURLSessionUploadTask").unwrap_or(0),
        Kind::Download => objc::class_named("NSURLSessionDownloadTask").unwrap_or(0),
    };
    let task = objc::create_instance(cls);
    let id = NEXT_TASK.with(|n| n.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    props::set_raw(task, "taskIdentifier", id);
    props::set_raw(task, "state", 1); // NSURLSessionTaskStateSuspended
    let request = objc::send(m, request, "copy", &[])?;
    props::set_object(m, task, "originalRequest", request)?;
    props::set_object(m, task, "currentRequest", request)?;
    objc::release(m, request)?;
    props::set_object(m, task, "session", session)?;
    if handler != 0 {
        let h = crate::blocks::copy(m, handler)?;
        props::set_object(m, task, "completionHandler", h)?;
        crate::blocks::release(m, h)?;
    }
    Ok(objc::autorelease(task))
}

fn upload_task(
    m: &mut dyn Machine,
    session: Id,
    request: Id,
    data: Id,
    file: Id,
    handler: u64,
) -> Result<()> {
    let t = make_task_of(m, Kind::Upload, session, request, handler)?;
    if data != 0 {
        props::set_object(m, t, "uploadBody", data)?;
    }
    if file != 0 {
        let path = super::url::file_path(file).unwrap_or_default();
        props::set_object(m, t, "uploadFile", string(&path))?;
    }
    ret(m, t)
}

fn request_for_url(m: &mut dyn Machine, url: Id) -> Result<Id> {
    let cls = request_class();
    objc::send(m, cls, "requestWithURL:", &[url])
}

fn task_resume(m: &mut dyn Machine) -> Result<()> {
    let task = m.x(0);
    if props::get(task, "state") != STATE_SUSPENDED || flight(task).is_some() {
        return Ok(());
    }
    props::set_raw(task, "state", STATE_RUNNING);
    let request = http_request(m, task)?;
    let session = props::get(task, "session");
    let f = begin(m, session, task);
    let sink = f.clone();
    http::start(request, f.cancel.clone(), move |e| sink.push(e));
    Ok(())
}

fn task_cancel(m: &mut dyn Machine) -> Result<()> {
    let task = m.x(0);
    let state = props::get(task, "state");
    if state == STATE_CANCELING || state == STATE_COMPLETED {
        return Ok(());
    }
    props::set_raw(task, "state", STATE_CANCELING);
    match flight(task) {
        Some(f) => f.cancel.cancel(),
        // Never resumed: it ends now, cancelled.
        None => {
            let session = props::get(task, "session");
            let f = begin(m, session, task);
            f.push(http::Event::Done(Err(http::Error {
                kind: http::ErrorKind::Cancelled,
                detail: "cancelled".into(),
            })));
        }
    }
    Ok(())
}

// ---- Tasks in flight --------------------------------------------------------------

const STATE_RUNNING: u64 = 0;
const STATE_SUSPENDED: u64 = 1;
const STATE_CANCELING: u64 = 2;
const STATE_COMPLETED: u64 = 3;

/// A task between `resume` and its end. The network thread pushes events;
/// they are handled in order on the session's delegate queue.
struct Flight {
    task: Id,
    session: Id,
    queue: Id,
    cancel: http::Cancel,
    state: std::sync::Mutex<FlightState>,
}

#[derive(Default)]
struct FlightState {
    events: std::collections::VecDeque<http::Event>,
    /// The delegate answered `NSURLSessionResponseBecomeStream`.
    become_stream: bool,
    /// Once the task has become a stream task, the body goes here as it
    /// arrives, instead of to the delegate queue, which the app's reader
    /// may be blocking.
    stream: Option<Arc<Pipe>>,
    /// A job on the delegate queue is handling events.
    draining: bool,
    /// The body, for completion handlers and downloads.
    body: Vec<u8>,
    received: u64,
}

crate::process_local! {
    static FLIGHTS: std::sync::Mutex<std::collections::HashMap<Id, Arc<Flight>>> =
        std::sync::Mutex::new(std::collections::HashMap::new());
    /// Per session: tasks in flight, and whether it is invalidating.
    static SESSIONS: std::sync::Mutex<std::collections::HashMap<Id, (usize, bool)>> =
        std::sync::Mutex::new(std::collections::HashMap::new());
}

use std::sync::Arc;

fn flight(task: Id) -> Option<Arc<Flight>> {
    FLIGHTS.with(|f| f.lock().unwrap().get(&task).cloned())
}

/// Starts tracking `task`, keeping it and its session alive until it ends.
fn begin(_m: &mut dyn Machine, session: Id, task: Id) -> Arc<Flight> {
    let queue = props::get(session, "delegateQueue");
    let f = Arc::new(Flight {
        task: objc::retain(task),
        session: objc::retain(session),
        queue,
        cancel: http::Cancel::default(),
        state: Default::default(),
    });
    FLIGHTS.with(|t| t.lock().unwrap().insert(task, f.clone()));
    SESSIONS.with(|s| s.lock().unwrap().entry(session).or_default().0 += 1);
    f
}

impl Flight {
    /// Queues an event (on any thread) and makes sure a job handles it.
    fn push(self: &Arc<Self>, e: http::Event) {
        let schedule = {
            let mut st = self.state.lock().unwrap();
            if let Some(pipe) = &st.stream {
                match &e {
                    http::Event::Data(d) => {
                        pipe.write(d);
                        return;
                    }
                    http::Event::Done(r) => pipe.close(r.is_err()),
                    _ => {}
                }
            }
            st.events.push_back(e);
            !std::mem::replace(&mut st.draining, true)
        };
        if schedule {
            let f = self.clone();
            let job: crate::dispatch::HostJob = Box::new(move |m| f.drain(m));
            let r = if self.queue != 0 {
                super::operation::add_host_job(self.queue, job)
            } else {
                crate::dispatch::async_host(crate::dispatch::main_queue(), job)
            };
            if let Err(e) = r {
                crate::host::current()
                    .environment()
                    .log(&format!("cerise: can't deliver URL session events: {e:?}"));
            }
        }
    }

    fn drain(self: &Arc<Self>, m: &mut dyn Machine) -> Result<()> {
        loop {
            let e = {
                let mut st = self.state.lock().unwrap();
                match st.events.pop_front() {
                    Some(e) => e,
                    None => {
                        st.draining = false;
                        return Ok(());
                    }
                }
            };
            self.handle(m, e)?;
        }
    }

    fn handle(self: &Arc<Self>, m: &mut dyn Machine, e: http::Event) -> Result<()> {
        let (task, session) = (self.task, self.session);
        let delegate = props::get(session, "delegate");
        let handler = props::get(task, "completionHandler");
        let download = is_kind(task, "NSURLSessionDownloadTask");
        match e {
            http::Event::Sent(sent, total) => {
                props::set_raw(task, "countOfBytesSent", sent);
                props::set_raw(task, "countOfBytesExpectedToSend", total);
                if handler == 0 {
                    objc::send_if_responds(
                        m,
                        delegate,
                        "URLSession:task:didSendBodyData:totalBytesSent:totalBytesExpectedToSend:",
                        &[session, task, sent, sent, total],
                    )?;
                }
            }
            http::Event::Head(h) => {
                let response = response_object(m, &h)?;
                props::set_object(m, task, "response", response)?;
                props::set_raw(
                    task,
                    "countOfBytesExpectedToReceive",
                    h.expected_length as u64,
                );
                if handler == 0
                    && !download
                    && objc::responds_to(
                        delegate,
                        objc::sel("URLSession:dataTask:didReceiveResponse:completionHandler:"),
                    )
                {
                    let block = disposition_block(task);
                    objc::send(
                        m,
                        delegate,
                        "URLSession:dataTask:didReceiveResponse:completionHandler:",
                        &[session, task, response, block],
                    )?;
                    if std::mem::take(&mut self.state.lock().unwrap().become_stream) {
                        self.become_stream(m, delegate)?;
                    }
                }
            }
            http::Event::Data(d) => {
                let received = {
                    let mut st = self.state.lock().unwrap();
                    st.received += d.len() as u64;
                    if handler != 0 || download {
                        st.body.extend_from_slice(&d);
                    }
                    st.received
                };
                props::set_raw(task, "countOfBytesReceived", received);
                if handler == 0 {
                    if download {
                        let expected = props::get(task, "countOfBytesExpectedToReceive");
                        objc::send_if_responds(
                            m,
                            delegate,
                            "URLSession:downloadTask:didWriteData:totalBytesWritten:totalBytesExpectedToWrite:",
                            &[session, task, d.len() as u64, received, expected],
                        )?;
                    } else {
                        let data = super::data::data(&d);
                        objc::send_if_responds(
                            m,
                            delegate,
                            "URLSession:dataTask:didReceiveData:",
                            &[session, task, data],
                        )?;
                    }
                }
            }
            http::Event::Done(r) => return self.finish(m, r),
        }
        Ok(())
    }

    /// `NSURLSessionResponseBecomeStream`: the rest of the body is read
    /// from an input stream. The delegate hears
    /// `URLSession:dataTask:didBecomeStreamTask:`, and once it calls
    /// `captureStreams`, `URLSession:streamTask:didBecomeInputStream:outputStream:`.
    fn become_stream(self: &Arc<Self>, m: &mut dyn Machine, delegate: Id) -> Result<()> {
        let pipe = Arc::new(Pipe::default());
        {
            // What already arrived goes to the stream first, in order.
            let mut st = self.state.lock().unwrap();
            let mut rest = std::collections::VecDeque::new();
            for e in st.events.drain(..) {
                match e {
                    http::Event::Data(d) => pipe.write(&d),
                    http::Event::Done(r) => {
                        pipe.close(r.is_err());
                        rest.push_back(http::Event::Done(r));
                    }
                    e => rest.push_back(e),
                }
            }
            st.events = rest;
            st.stream = Some(pipe.clone());
        }
        let session = self.session;
        let cls = objc::class_named("NSURLSessionStreamTask").expect("NSURLSessionStreamTask");
        let stream_task = objc::autorelease(objc::create_instance(cls));
        objc::send_if_responds(
            m,
            delegate,
            "URLSession:dataTask:didBecomeStreamTask:",
            &[session, self.task, stream_task],
        )?;
        if props::get(stream_task, "_captureStreams") != 0 {
            let input = objc::autorelease(pipe_input_stream(pipe));
            objc::send_if_responds(
                m,
                delegate,
                "URLSession:streamTask:didBecomeInputStream:outputStream:",
                &[session, stream_task, input, 0],
            )?;
        }
        Ok(())
    }

    fn finish(
        self: &Arc<Self>,
        m: &mut dyn Machine,
        r: std::result::Result<(), http::Error>,
    ) -> Result<()> {
        let (task, session) = (self.task, self.session);
        let delegate = props::get(session, "delegate");
        let handler = objc::retain(props::get(task, "completionHandler"));
        let download = is_kind(task, "NSURLSessionDownloadTask");
        let error = match &r {
            Ok(()) => 0,
            Err(e) => {
                let req = props::get(task, "originalRequest");
                url_error(m, e, props::get(req, "URL"))?
            }
        };
        props::set_object(m, task, "error", error)?;
        props::set_raw(task, "state", STATE_COMPLETED);
        FLIGHTS.with(|t| t.lock().unwrap().remove(&task));
        let body = std::mem::take(&mut self.state.lock().unwrap().body);
        let response = if error == 0 {
            props::get(task, "response")
        } else {
            0
        };

        if download {
            let file = (error == 0).then(|| download_file(&body)).flatten();
            let location = file.as_deref().map_or(0, |p| super::url::url(&file_url(p)));
            if handler != 0 {
                crate::blocks::invoke(m, handler, &[location, response, error])?;
            } else if location != 0 {
                objc::send_if_responds(
                    m,
                    delegate,
                    "URLSession:downloadTask:didFinishDownloadingToURL:",
                    &[session, task, location],
                )?;
            }
            // The file is the app's only while the call lasts.
            if let Some(p) = file {
                let _ = crate::host::files().remove_file(p.as_ref());
            }
        } else if handler != 0 {
            let data = if error == 0 {
                super::data::data(&body)
            } else {
                0
            };
            crate::blocks::invoke(m, handler, &[data, response, error])?;
        }
        if handler == 0 {
            objc::send_if_responds(
                m,
                delegate,
                "URLSession:task:didCompleteWithError:",
                &[session, task, error],
            )?;
        } else {
            crate::blocks::release(m, handler)?;
            props::set_object(m, task, "completionHandler", 0)?;
        }

        let invalidated = SESSIONS.with(|s| {
            let mut s = s.lock().unwrap();
            let e = s.entry(session).or_default();
            e.0 = e.0.saturating_sub(1);
            let done = e.0 == 0 && e.1;
            if e.0 == 0 {
                s.remove(&session);
            }
            done
        });
        if invalidated {
            become_invalid(m, session)?;
        }
        objc::release(m, task)?;
        objc::release(m, session)
    }
}

fn is_kind(obj: Id, class: &str) -> bool {
    objc::class_named(class).is_some_and(|c| objc::is_subclass(objc::isa(obj), c))
}

fn file_url(path: &str) -> String {
    let path = path.replace('\\', "/");
    if path.starts_with('/') {
        format!("file://{path}")
    } else {
        format!("file:///{path}")
    }
}

/// Writes a finished download where the app can move it from, as
/// CFNetwork's `CFNetworkDownload_*.tmp` files.
fn download_file(body: &[u8]) -> Option<String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let name = format!(
        "CFNetworkDownload_{}_{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let path = crate::host::current().environment().temp_dir().join(name);
    crate::host::files().write(&path, body).ok()?;
    Some(path.to_string_lossy().into_owned())
}

/// An NSHTTPURLResponse (or, for other schemes, an NSURLResponse).
pub(crate) fn response_object(m: &mut dyn Machine, h: &http::Head) -> Result<Id> {
    let http = h.status != 0;
    let cls = objc::class_named(if http {
        "NSHTTPURLResponse"
    } else {
        "NSURLResponse"
    })
    .unwrap_or(0);
    super::cookies::store_from_response(&h.url, &h.headers);
    let obj = objc::autorelease(objc::create_instance(cls));
    props::set_object(m, obj, "URL", super::url::url(&h.url))?;
    if let Some(t) = &h.mime_type {
        props::set_object(m, obj, "MIMEType", string(t))?;
    }
    if let Some(t) = &h.text_encoding {
        props::set_object(m, obj, "textEncodingName", string(t))?;
    }
    props::set_raw(obj, "expectedContentLength", h.expected_length as u64);
    props::set_object(m, obj, "suggestedFilename", string(&suggested_filename(h)))?;
    if http {
        props::set_raw(obj, "statusCode", h.status as u64);
        // Repeated fields are joined with commas, as CFNetwork does.
        let mut fields: Vec<(String, String)> = Vec::new();
        for (k, v) in &h.headers {
            match fields.iter_mut().find(|(f, _)| f.eq_ignore_ascii_case(k)) {
                Some((_, old)) => {
                    old.push_str(", ");
                    old.push_str(v);
                }
                None => fields.push((k.clone(), v.clone())),
            }
        }
        let entries: Vec<(Id, Id)> = fields.iter().map(|(k, v)| (string(k), string(v))).collect();
        let d = collections::dictionary(m, &entries)?;
        props::set_object(m, obj, "allHeaderFields", d)?;
    }
    Ok(obj)
}

/// The file name a response suggests: `Content-Disposition`'s, else the
/// URL's last path component, else `Unknown`.
fn suggested_filename(h: &http::Head) -> String {
    let disposition = h
        .headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-disposition"))
        .and_then(|(_, v)| {
            v.split(';').find_map(|p| {
                let (k, v) = p.split_once('=')?;
                (k.trim() == "filename").then(|| v.trim().trim_matches('"').to_owned())
            })
        });
    if let Some(d) = disposition.filter(|d| !d.is_empty()) {
        return d;
    }
    let path = super::url::parse(&h.url).path;
    match path.rsplit('/').next().filter(|n| !n.is_empty()) {
        Some(n) => n.to_owned(),
        None => match h.mime_type.as_deref() {
            Some("text/html") => "Unknown.html".into(),
            _ => "Unknown".into(),
        },
    }
}

/// An `NSURLErrorDomain` error, with the failing URL, as CFNetwork reports.
pub(crate) fn url_error(m: &mut dyn Machine, e: &http::Error, url: Id) -> Result<Id> {
    let mut entries = vec![(
        string("NSLocalizedDescription"),
        string(e.kind.description()),
    )];
    if url != 0 {
        let s = objc::send(m, url, "absoluteString", &[])?;
        entries.push((string("NSErrorFailingURLKey"), url));
        entries.push((string("NSErrorFailingURLStringKey"), s));
    }
    let info = collections::dictionary(m, &entries)?;
    let cls = objc::class_named("NSError").unwrap_or(0);
    let err = objc::send(m, cls, "alloc", &[])?;
    let err = objc::send(
        m,
        err,
        "initWithDomain:code:userInfo:",
        &[string("NSURLErrorDomain"), e.kind.code() as u64, info],
    )?;
    Ok(objc::autorelease(err))
}

/// `+[NSHTTPURLResponse localizedStringForStatusCode:]`: Foundation's
/// phrase for the code, or its class's ("client error" and so on). Codes
/// outside 100 to 499 are "server error", except 600, which has none.
/// From Foundation on macOS 27, whose strings iOS shares.
fn status_code_string(code: i64) -> &'static str {
    const PHRASES: &[(i64, &str)] = &[
        (100, "continue"),
        (101, "switching protocols"),
        (200, "no error"),
        (201, "created"),
        (202, "accepted"),
        (203, "non-authoritative information"),
        (204, "no content"),
        (205, "reset content"),
        (206, "partial content"),
        (300, "multiple choices"),
        (301, "moved permanently"),
        (302, "found"),
        (303, "see other"),
        (304, "not modified"),
        (305, "needs proxy"),
        (307, "temporarily redirected"),
        (400, "bad request"),
        (401, "unauthorized"),
        (402, "payment required"),
        (403, "forbidden"),
        (404, "not found"),
        (405, "method not allowed"),
        (406, "unacceptable"),
        (407, "proxy authentication required"),
        (408, "request timed out"),
        (409, "conflict"),
        (410, "no longer exists"),
        (411, "length required"),
        (412, "precondition failed"),
        (413, "request too large"),
        (414, "requested URL too long"),
        (415, "unsupported media type"),
        (416, "requested range not satisfiable"),
        (417, "expectation failed"),
        (500, "internal server error"),
        (501, "unimplemented"),
        (502, "bad gateway"),
        (503, "service unavailable"),
        (504, "gateway timed out"),
        (505, "unsupported version"),
        (600, ""),
    ];
    if let Some((_, phrase)) = PHRASES.iter().find(|(c, _)| *c == code) {
        return phrase;
    }
    match code {
        100..=199 => "informational",
        200..=299 => "success",
        300..=399 => "redirected",
        400..=499 => "client error",
        _ => "server error",
    }
}

#[cfg(test)]
mod status_tests {
    #[test]
    fn status_codes_read_as_foundation_s() {
        use super::status_code_string as s;
        assert_eq!(s(200), "no error");
        assert_eq!(s(404), "not found");
        assert_eq!(s(207), "success");
        assert_eq!(s(308), "redirected");
        assert_eq!(s(429), "client error");
        assert_eq!(s(511), "server error");
        assert_eq!(s(99), "server error");
        assert_eq!(s(600), "");
        assert_eq!(s(700), "server error");
    }
}

/// Bytes on their way from the network thread to an input stream.
#[derive(Default)]
struct Pipe {
    state: std::sync::Mutex<PipeState>,
    ready: std::sync::Condvar,
}

#[derive(Default)]
struct PipeState {
    bytes: std::collections::VecDeque<u8>,
    closed: bool,
    failed: bool,
}

impl Pipe {
    fn write(&self, d: &[u8]) {
        self.state.lock().unwrap().bytes.extend(d);
        self.ready.notify_all();
    }

    fn close(&self, failed: bool) {
        let mut st = self.state.lock().unwrap();
        st.closed = true;
        st.failed = failed;
        self.ready.notify_all();
    }

    /// Up to `max` bytes, waiting for some unless the body has ended.
    fn read(&self, max: usize) -> Vec<u8> {
        let mut st = self.state.lock().unwrap();
        while st.bytes.is_empty() && !st.closed {
            st = self.ready.wait(st).unwrap();
        }
        let n = max.min(st.bytes.len());
        st.bytes.drain(..n).collect()
    }
}

#[derive(Default)]
struct PipeStream(Option<Arc<Pipe>>);

impl crate::objc::Payload for PipeStream {
    fn references(&self) -> Vec<Id> {
        Vec::new()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// An input stream reading from `pipe`, retained.
fn pipe_input_stream(pipe: Arc<Pipe>) -> Id {
    let cls = objc::class_named("_CerisePipeInputStream").expect("_CerisePipeInputStream");
    let obj = objc::create_instance(cls);
    objc::payload(obj, |p: &mut PipeStream| p.0 = Some(pipe));
    obj
}

fn pipe_of(obj: Id) -> Option<Arc<Pipe>> {
    objc::try_payload(obj, |p: &mut PipeStream| p.0.clone()).flatten()
}

/// `NSURLSessionStreamTask` (only what becoming a stream needs) and the
/// input stream it hands over.
fn setup_streams(nsobject: Class, task: Class) {
    use objc::{add_method as im, define_class};
    let stream_task = objc::class_named("NSURLSessionStreamTask")
        .unwrap_or_else(|| define_class("NSURLSessionStreamTask", Some(task), false));
    im(stream_task, "captureStreams", |m| {
        props::set_raw(m.x(0), "_captureStreams", 1);
        Ok(())
    });

    // Declared here if nothing else has defined them yet (see declared.rs).
    let stream = objc::class_named("NSStream")
        .unwrap_or_else(|| define_class("NSStream", Some(nsobject), false));
    let input = objc::class_named("NSInputStream")
        .unwrap_or_else(|| define_class("NSInputStream", Some(stream), false));
    let pipe_stream = define_class("_CerisePipeInputStream", Some(input), true);
    // NSStreamStatusOpen; NSStreamStatusAtEnd once the body is read.
    im(pipe_stream, "streamStatus", |m| {
        let status = match pipe_of(m.x(0)) {
            Some(p) => {
                let st = p.state.lock().unwrap();
                if st.closed && st.bytes.is_empty() {
                    if st.failed {
                        7
                    } else {
                        5
                    }
                } else {
                    2
                }
            }
            None => 0,
        };
        ret(m, status)
    });
    im(pipe_stream, "open", |_| Ok(()));
    im(pipe_stream, "close", |_| Ok(()));
    im(pipe_stream, "setDelegate:", |_| Ok(()));
    im(pipe_stream, "scheduleInRunLoop:forMode:", |_| Ok(()));
    im(pipe_stream, "removeFromRunLoop:forMode:", |_| Ok(()));
    im(pipe_stream, "hasBytesAvailable", |m| {
        let has = pipe_of(m.x(0)).is_some_and(|p| {
            let st = p.state.lock().unwrap();
            !st.bytes.is_empty() || !st.closed
        });
        ret(m, has as u64)
    });
    // A failed body ends the stream with an error, as a dropped
    // connection does.
    im(pipe_stream, "streamError", |m| {
        let failed = pipe_of(m.x(0)).is_some_and(|p| {
            let st = p.state.lock().unwrap();
            st.failed && st.bytes.is_empty()
        });
        if !failed {
            return ret(m, 0);
        }
        let cls = objc::class_named("NSError").unwrap_or(0);
        let err = objc::send(
            m,
            cls,
            "errorWithDomain:code:userInfo:",
            &[string("NSURLErrorDomain"), (-1005i64) as u64, 0],
        )?;
        ret(m, err)
    });
    // Blocks until bytes arrive, as a stream over a socket does; 0 at the
    // end of the body, -1 if it failed.
    im(pipe_stream, "read:maxLength:", |m| {
        let (obj, buf, max) = (m.x(0), m.x(2), m.x(3) as usize);
        let Some(pipe) = pipe_of(obj) else {
            return ret(m, (-1i64) as u64);
        };
        let bytes = pipe.read(max);
        if bytes.is_empty() && pipe.state.lock().unwrap().failed {
            return ret(m, (-1i64) as u64);
        }
        // SAFETY: the caller's buffer holds `max` bytes, and this is fewer.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf as *mut u8, bytes.len()) };
        ret(m, bytes.len() as u64)
    });
}

/// The block passed as `didReceiveResponse:`'s completion handler.
/// `NSURLSessionResponseCancel` (0) cancels the task, and
/// `NSURLSessionResponseBecomeStream` (3) turns it into a stream task once
/// the delegate returns.
fn disposition_block(task: Id) -> u64 {
    static INVOKE: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    static DESCRIPTOR: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    let invoke = *INVOKE.get_or_init(|| {
        cerise_abi::register("NSURLSessionResponseDisposition handler", |m| {
            let (block, disposition) = (m.x(0), m.x(1));
            // SAFETY: the block's captured task is its fifth word.
            let task: u64 = unsafe { crate::mem::read(block + 32) };
            if disposition == 0 {
                objc::send(m, task, "cancel", &[])?;
            } else if disposition == 3 {
                if let Some(f) = flight(task) {
                    f.state.lock().unwrap().become_stream = true;
                }
            }
            Ok(())
        })
    });
    let descriptor = *DESCRIPTOR.get_or_init(|| {
        let d = crate::mem::leak(16);
        // SAFETY: a fresh allocation: { reserved, size }.
        unsafe {
            crate::mem::write(d, 0u64);
            crate::mem::write(d + 8, 40u64);
        }
        d
    });
    // A global block (never freed or copied), one per response: small.
    let b = crate::mem::leak(40);
    // SAFETY: a fresh allocation with the block layout.
    unsafe {
        crate::mem::write(b, crate::blocks::classes().2);
        crate::mem::write(b + 8, 1u32 << 28);
        crate::mem::write(b + 12, 0u32);
        crate::mem::write(b + 16, invoke);
        crate::mem::write(b + 24, descriptor);
        crate::mem::write(b + 32, task);
    }
    b
}

/// Copies a task's request into a [`http::Request`], with the session's
/// extra headers and the headers CFNetwork adds.
fn http_request(m: &mut dyn Machine, task: Id) -> Result<http::Request> {
    let req = props::get(task, "currentRequest");
    let session = props::get(task, "session");
    let config = props::get(session, "configuration");
    let upload = props::get(task, "uploadBody");
    let body = if upload != 0 {
        Some(super::data::bytes(m, upload)?)
    } else {
        string_value(props::get(task, "uploadFile"))
            .map(|p| crate::host::files().read(p.as_ref()).unwrap_or_default())
    };
    request_from(m, req, config, body)
}

/// Copies an NSURLRequest into a [`http::Request`], with a session
/// configuration's extra headers and timeout (`config` may be nil) and the
/// headers CFNetwork adds. `body` replaces the request's own.
pub(crate) fn request_from(
    m: &mut dyn Machine,
    req: Id,
    config: Id,
    body: Option<Vec<u8>>,
) -> Result<http::Request> {
    let url = props::get(req, "URL");
    let url = string_value(objc::send(m, url, "absoluteString", &[])?).unwrap_or_default();
    let method =
        string_value(objc::send(m, req, "HTTPMethod", &[])?).unwrap_or_else(|| "GET".into());
    let mut headers: Vec<(String, String)> = Vec::new();
    let mut add = |k: String, v: String, replace: bool| match headers
        .iter_mut()
        .find(|(f, _)| f.eq_ignore_ascii_case(&k))
    {
        Some(slot) if replace => slot.1 = v,
        Some(_) => {}
        None => headers.push((k, v)),
    };
    for (k, v) in collections::entries(props::get(req, "allHTTPHeaderFields")) {
        if let (Some(k), Some(v)) = (string_value(k), string_value(v)) {
            add(k, v, true);
        }
    }
    for (k, v) in collections::entries(props::get(config, "HTTPAdditionalHeaders")) {
        if let (Some(k), Some(v)) = (string_value(k), string_value(v)) {
            add(k, v, false);
        }
    }
    let send_cookies = (config == 0 || props::get(config, "HTTPShouldSetCookies") != 0)
        && props::get(req, "HTTPShouldHandleCookies") != 0;
    if send_cookies {
        if let Some(c) = super::cookies::header_for(&url) {
            add("Cookie".into(), c, false);
        }
    }
    add("Accept".into(), "*/*".into(), false);
    add("Accept-Language".into(), "en-US,en;q=0.9".into(), false);
    let ua = user_agent(m)?;
    add("User-Agent".into(), ua, false);
    // A body from Swift is the overlay's own NSData subclass: ask it.
    let body = match body {
        Some(b) => Some(b),
        None => {
            let b = props::get(req, "HTTPBody");
            if b != 0 {
                Some(super::data::bytes(m, b)?)
            } else {
                None
            }
        }
    };
    let request_timeout = props::get_f64(req, "timeoutInterval");
    let timeout = if config == 0 || request_timeout > 0.0 && request_timeout != 60.0 {
        request_timeout
    } else {
        props::get_f64(config, "timeoutIntervalForRequest")
    };
    Ok(http::Request {
        method,
        url,
        headers,
        body,
        timeout,
    })
}

/// `<CFBundleName>/<CFBundleVersion> CFNetwork Darwin`, the shape of the
/// User-Agent CFNetwork sends.
fn user_agent(m: &mut dyn Machine) -> Result<String> {
    let bundle = objc::class_named("NSBundle").unwrap_or(0);
    let main = objc::send(m, bundle, "mainBundle", &[])?;
    let mut info = |key: &str| -> Result<Option<String>> {
        let v = objc::send(m, main, "objectForInfoDictionaryKey:", &[string(key)])?;
        Ok(string_value(v))
    };
    let name = info("CFBundleName")?
        .or(info("CFBundleExecutable")?)
        .unwrap_or_else(|| "app".into());
    let version = info("CFBundleVersion")?.unwrap_or_else(|| "1".into());
    let name: String = name.chars().filter(|c| !c.is_whitespace()).collect();
    Ok(format!(
        "{name}/{version} CFNetwork/3860.100.1 Darwin/25.0.0"
    ))
}

/// Ends a session that was told to invalidate, once no task is left.
fn become_invalid(m: &mut dyn Machine, session: Id) -> Result<()> {
    let delegate = props::get(session, "delegate");
    objc::send_if_responds(
        m,
        delegate,
        "URLSession:didBecomeInvalidWithError:",
        &[session, 0],
    )?;
    props::set_object(m, session, "delegate", 0)
}

fn invalidate(m: &mut dyn Machine, cancel: bool) -> Result<()> {
    let session = m.x(0);
    if SESSIONS.with(|s| s.lock().unwrap().get(&session).is_none_or(|e| e.0 == 0)) {
        // Nothing in flight: invalid now (on the delegate queue).
        let queue = props::get(session, "delegateQueue");
        let s = objc::retain(session);
        return super::operation::add_host_job(
            queue,
            Box::new(move |m| {
                become_invalid(m, s)?;
                objc::release(m, s)
            }),
        );
    }
    SESSIONS.with(|s| s.lock().unwrap().entry(session).or_default().1 = true);
    if cancel {
        let flights: Vec<Arc<Flight>> = FLIGHTS.with(|f| {
            f.lock()
                .unwrap()
                .values()
                .filter(|f| f.session == session)
                .cloned()
                .collect()
        });
        for f in flights {
            props::set_raw(f.task, "state", STATE_CANCELING);
            f.cancel.cancel();
        }
    }
    Ok(())
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let request = define_class("NSURLRequest", Some(nsobject), false);
    let mutable_request = define_class("NSMutableURLRequest", Some(request), false);
    props::objects(request, &["URL", "mainDocumentURL"]);
    props::copies(request, &["HTTPMethod", "HTTPBody", "allHTTPHeaderFields"]);
    props::scalars(
        request,
        &[
            ("cachePolicy", 0),
            ("HTTPShouldHandleCookies", 1),
            ("HTTPShouldUsePipelining", 0),
            ("allowsCellularAccess", 1),
            ("allowsExpensiveNetworkAccess", 1),
            ("allowsConstrainedNetworkAccess", 1),
            ("networkServiceType", 0),
            ("HTTPBodyStream", 0),
        ],
    );
    props::doubles(request, &[("timeoutInterval", 60.0)]);
    for (sel, f) in [
        (
            "requestWithURL:",
            (|m| {
                let (cls, url) = (m.x(0), m.x(2));
                let obj = objc::send(m, cls, "alloc", &[])?;
                let obj = objc::send(m, obj, "initWithURL:", &[url])?;
                ret(m, objc::autorelease(obj))
            }) as HostFn,
        ),
        ("requestWithURL:cachePolicy:timeoutInterval:", |m| {
            let (cls, url, policy, t) = (m.x(0), m.x(2), m.x(3), m.d(0));
            let obj = objc::send(m, cls, "alloc", &[])?;
            let obj = objc::send_f(
                m,
                obj,
                "initWithURL:cachePolicy:timeoutInterval:",
                &[url, policy],
                &[t],
            )?;
            ret(m, objc::autorelease(obj))
        }),
    ] {
        cm(request, sel, f);
    }
    for (sel, f) in [
        (
            "initWithURL:",
            // As in Foundation, through the designated initializer, so a
            // subclass that overrides it (Firefox's PrivilegedRequest)
            // runs its own.
            (|m| {
                let (obj, url) = (m.x(0), m.x(2));
                let v = objc::send_f(
                    m,
                    obj,
                    "initWithURL:cachePolicy:timeoutInterval:",
                    &[url, 0],
                    &[60.0],
                )?;
                ret(m, v)
            }) as HostFn,
        ),
        ("initWithURL:cachePolicy:timeoutInterval:", |m| {
            let (obj, url, policy, t) = (m.x(0), m.x(2), m.x(3), m.d(0));
            let v = request_init(m, obj, url, policy, t)?;
            ret(m, v)
        }),
        ("HTTPMethod", |m| {
            let v = props::get(m.x(0), "HTTPMethod");
            ret(m, if v == 0 { string("GET") } else { v })
        }),
        ("valueForHTTPHeaderField:", value_for_header),
        // A copy keeps the request's class, so copying a mutable request
        // gives a mutable one, as on iOS (Foundation's URLRequest overlay
        // relies on it).
        ("copyWithZone:", |m| {
            let cls = objc::isa(m.x(0));
            request_copy(m, cls)
        }),
        ("mutableCopyWithZone:", |m| {
            request_copy(m, mutable_request_class())
        }),
    ] {
        im(request, sel, f);
    }
    im(mutable_request, "setValue:forHTTPHeaderField:", |m| {
        set_header(m, false)
    });
    im(mutable_request, "addValue:forHTTPHeaderField:", |m| {
        set_header(m, true)
    });

    let response = define_class("NSURLResponse", Some(nsobject), false);
    let http_response = define_class("NSHTTPURLResponse", Some(response), false);
    props::objects(
        response,
        &["URL", "MIMEType", "textEncodingName", "suggestedFilename"],
    );
    props::scalars(response, &[("expectedContentLength", -1i64 as u64)]);
    im(
        response,
        "initWithURL:MIMEType:expectedContentLength:textEncodingName:",
        |m| {
            let (obj, url, mime, length, encoding) = (m.x(0), m.x(2), m.x(3), m.x(4), m.x(5));
            props::set_object(m, obj, "URL", url)?;
            for (key, v) in [("MIMEType", mime), ("textEncodingName", encoding)] {
                if v != 0 {
                    let copy = objc::send(m, v, "copy", &[])?;
                    props::set_object(m, obj, key, copy)?;
                    objc::release(m, copy)?;
                }
            }
            props::set_raw(obj, "expectedContentLength", length);
            ret(m, obj)
        },
    );
    props::objects(http_response, &["allHeaderFields"]);
    props::scalars(http_response, &[("statusCode", 200)]);
    objc::add_class_method(http_response, "localizedStringForStatusCode:", |m| {
        let code = m.x(2) as i64;
        ret(m, string(status_code_string(code)))
    });
    im(
        http_response,
        "initWithURL:statusCode:HTTPVersion:headerFields:",
        |m| {
            let (obj, url, code, fields) = (m.x(0), m.x(2), m.x(3), m.x(5));
            props::set_object(m, obj, "URL", url)?;
            props::set_raw(obj, "statusCode", code);
            props::set_object(m, obj, "allHeaderFields", fields)?;
            ret(m, obj)
        },
    );
    im(http_response, "valueForHTTPHeaderField:", |m| {
        let (obj, field) = (m.x(0), m.x(2));
        let h = props::get(obj, "allHeaderFields");
        let want = string_value(field).unwrap_or_default().to_ascii_lowercase();
        let v = collections::entries(h)
            .into_iter()
            .find(|&(k, _)| string_value(k).is_some_and(|k| k.to_ascii_lowercase() == want))
            .map_or(0, |(_, v)| v);
        ret(m, v)
    });

    let config = define_class("NSURLSessionConfiguration", Some(nsobject), false);
    props::copies(
        config,
        &[
            "identifier",
            "HTTPAdditionalHeaders",
            "protocolClasses",
            "sharedContainerIdentifier",
            "connectionProxyDictionary",
        ],
    );
    props::objects(
        config,
        &["HTTPCookieStorage", "URLCache", "URLCredentialStorage"],
    );
    props::scalars(
        config,
        &[
            ("requestCachePolicy", 0),
            ("HTTPMaximumConnectionsPerHost", 6),
            ("HTTPCookieAcceptPolicy", 2),
            ("HTTPShouldSetCookies", 1),
            ("HTTPShouldUsePipelining", 0),
            ("allowsCellularAccess", 1),
            ("allowsExpensiveNetworkAccess", 1),
            ("allowsConstrainedNetworkAccess", 1),
            ("waitsForConnectivity", 0),
            ("discretionary", 0),
            ("sessionSendsLaunchEvents", 0),
            ("networkServiceType", 0),
            ("TLSMinimumSupportedProtocolVersion", 0x0301),
            ("multipathServiceType", 0),
        ],
    );
    props::doubles(
        config,
        &[
            ("timeoutIntervalForRequest", 60.0),
            ("timeoutIntervalForResource", 604800.0),
        ],
    );
    for sel in [
        "defaultSessionConfiguration",
        "ephemeralSessionConfiguration",
    ] {
        cm(config, sel, |m| {
            let cls = m.x(0);
            ret(m, objc::autorelease(objc::create_instance(cls)))
        });
    }
    cm(
        config,
        "backgroundSessionConfigurationWithIdentifier:",
        |m| {
            let (cls, id) = (m.x(0), m.x(2));
            let obj = objc::create_instance(cls);
            let id = objc::send(m, id, "copy", &[])?;
            props::set_object(m, obj, "identifier", id)?;
            objc::release(m, id)?;
            ret(m, objc::autorelease(obj))
        },
    );
    im(config, "copyWithZone:", |m| {
        let obj = m.x(0);
        let copy = objc::create_instance(objc::isa(obj));
        props::copy_all(obj, copy);
        ret(m, copy)
    });

    let session = define_class("NSURLSession", Some(nsobject), false);
    let task = objc::class_named("NSURLSessionTask")
        .unwrap_or_else(|| define_class("NSURLSessionTask", Some(nsobject), false));
    for name in [
        "NSURLSessionDataTask",
        "NSURLSessionUploadTask",
        "NSURLSessionDownloadTask",
    ] {
        if objc::class_named(name).is_none() {
            let sup = if name == "NSURLSessionUploadTask" {
                objc::class_named("NSURLSessionDataTask").unwrap_or(task)
            } else {
                task
            };
            define_class(name, Some(sup), false);
        }
    }
    let data_task = objc::class_named("NSURLSessionDataTask").unwrap();
    setup_streams(nsobject, task);
    CLASSES.with(|c| c.set((request, mutable_request, config, session, data_task)));

    props::objects(session, &["configuration", "delegate", "delegateQueue"]);
    props::copies(session, &["sessionDescription"]);
    cm(session, "sessionWithConfiguration:", |m| {
        let (cls, config) = (m.x(0), m.x(2));
        let s = new_session(m, cls, config, 0, 0)?;
        ret(m, s)
    });
    cm(
        session,
        "sessionWithConfiguration:delegate:delegateQueue:",
        |m| {
            let (cls, config, delegate, queue) = (m.x(0), m.x(2), m.x(3), m.x(4));
            let s = new_session(m, cls, config, delegate, queue)?;
            ret(m, s)
        },
    );
    cm(session, "sharedSession", |m| {
        let cls = m.x(0);
        let existing = SHARED.with(|s| *s.lock().unwrap());
        if existing != 0 {
            return ret(m, existing);
        }
        let s = objc::make_immortal(objc::retain(new_session(m, cls, 0, 0, 0)?));
        SHARED.with(|c| *c.lock().unwrap() = s);
        ret(m, s)
    });
    for (sel, f) in [
        (
            "dataTaskWithRequest:",
            (|m| {
                let (s, r) = (m.x(0), m.x(2));
                let t = make_task(m, s, r, 0)?;
                ret(m, t)
            }) as HostFn,
        ),
        ("dataTaskWithRequest:completionHandler:", |m| {
            let (s, r, h) = (m.x(0), m.x(2), m.x(3));
            let t = make_task(m, s, r, h)?;
            ret(m, t)
        }),
        ("dataTaskWithURL:", |m| {
            let (s, u) = (m.x(0), m.x(2));
            let r = request_for_url(m, u)?;
            let t = make_task(m, s, r, 0)?;
            ret(m, t)
        }),
        ("dataTaskWithURL:completionHandler:", |m| {
            let (s, u, h) = (m.x(0), m.x(2), m.x(3));
            let r = request_for_url(m, u)?;
            let t = make_task(m, s, r, h)?;
            ret(m, t)
        }),
        ("uploadTaskWithRequest:fromData:", |m| {
            let (s, r, d) = (m.x(0), m.x(2), m.x(3));
            upload_task(m, s, r, d, 0, 0)
        }),
        ("uploadTaskWithRequest:fromData:completionHandler:", |m| {
            let (s, r, d, h) = (m.x(0), m.x(2), m.x(3), m.x(4));
            upload_task(m, s, r, d, 0, h)
        }),
        ("uploadTaskWithRequest:fromFile:", |m| {
            let (s, r, f) = (m.x(0), m.x(2), m.x(3));
            upload_task(m, s, r, 0, f, 0)
        }),
        ("uploadTaskWithRequest:fromFile:completionHandler:", |m| {
            let (s, r, f, h) = (m.x(0), m.x(2), m.x(3), m.x(4));
            upload_task(m, s, r, 0, f, h)
        }),
        ("downloadTaskWithRequest:", |m| {
            let (s, r) = (m.x(0), m.x(2));
            let t = make_task_of(m, Kind::Download, s, r, 0)?;
            ret(m, t)
        }),
        ("downloadTaskWithRequest:completionHandler:", |m| {
            let (s, r, h) = (m.x(0), m.x(2), m.x(3));
            let t = make_task_of(m, Kind::Download, s, r, h)?;
            ret(m, t)
        }),
        ("downloadTaskWithURL:", |m| {
            let (s, u) = (m.x(0), m.x(2));
            let r = request_for_url(m, u)?;
            let t = make_task_of(m, Kind::Download, s, r, 0)?;
            ret(m, t)
        }),
        ("downloadTaskWithURL:completionHandler:", |m| {
            let (s, u, h) = (m.x(0), m.x(2), m.x(3));
            let r = request_for_url(m, u)?;
            let t = make_task_of(m, Kind::Download, s, r, h)?;
            ret(m, t)
        }),
        ("finishTasksAndInvalidate", |m| invalidate(m, false)),
        ("invalidateAndCancel", |m| invalidate(m, true)),
        ("getTasksWithCompletionHandler:", |m| {
            let h = m.x(2);
            let empty = super::array(&[]);
            crate::blocks::invoke(m, h, &[empty, empty, empty])
        }),
        ("getAllTasksWithCompletionHandler:", |m| {
            let h = m.x(2);
            let empty = super::array(&[]);
            crate::blocks::invoke(m, h, &[empty])
        }),
    ] {
        im(session, sel, f);
    }

    props::objects(
        task,
        &[
            "originalRequest",
            "currentRequest",
            "response",
            "error",
            "session",
            "completionHandler",
            "uploadBody",
            "uploadFile",
        ],
    );
    props::copies(task, &["taskDescription", "earliestBeginDate"]);
    props::scalars(
        task,
        &[
            ("taskIdentifier", 0),
            ("state", 1),
            ("countOfBytesReceived", 0),
            ("countOfBytesSent", 0),
            ("countOfBytesExpectedToSend", 0),
            ("countOfBytesExpectedToReceive", -1i64 as u64),
            // NSURLSessionTransferSizeUnknown until the app gives a hint.
            ("countOfBytesClientExpectsToSend", -1i64 as u64),
            ("countOfBytesClientExpectsToReceive", -1i64 as u64),
            ("prefersIncrementalDelivery", 1),
        ],
    );
    props::doubles(task, &[("priority", 0.5)]);
    im(task, "resume", task_resume);
    im(task, "suspend", |_| Ok(()));
    im(task, "cancel", task_cancel);
}

pub(crate) fn data() -> Vec<(&'static str, u64)> {
    let mut v = Vec::new();
    // float NSURLSessionTaskPriorityDefault/Low/High.
    for (name, value) in [
        ("_NSURLSessionTaskPriorityDefault", 0.5f32),
        ("_NSURLSessionTaskPriorityLow", 0.0),
        ("_NSURLSessionTaskPriorityHigh", 1.0),
    ] {
        let p = crate::mem::leak(8);
        // SAFETY: a fresh allocation.
        unsafe { crate::mem::write(p, value) };
        v.push((name, p));
    }
    v.push(("_NSURLSessionTransferSizeUnknown", {
        let p = crate::mem::leak(8);
        // SAFETY: a fresh allocation.
        unsafe { crate::mem::write(p, -1i64) };
        p
    }));
    v
}

// ---- Text encodings of responses ---------------------------------------------------
//
// Apps decode a body with the charset a response names (`textEncodingName`)
// through these CoreFoundation functions.

const CF_INVALID: u64 = 0xffff_ffff;

/// (IANA names, CFStringEncoding, NSStringEncoding)
const ENCODINGS: &[(&[&str], u64, u64)] = &[
    (&["utf-8", "utf8"], 0x0800_0100, 4),
    (&["us-ascii", "ascii"], 0x0600, 1),
    (&["iso-8859-1", "latin1", "iso_8859-1"], 0x0201, 5),
    (&["windows-1252", "cp1252"], 0x0500, 12),
    (&["macintosh", "x-mac-roman"], 0, 30),
    (&["utf-16"], 0x0100, 10),
    (&["utf-16be"], 0x1000_0100, 0x9000_0100),
    (&["utf-16le"], 0x1400_0100, 0x9400_0100),
    (&["utf-32"], 0x0c00_0100, 0x8c00_0100),
    (&["utf-32be"], 0x1800_0100, 0x9800_0100),
    (&["utf-32le"], 0x1c00_0100, 0x9c00_0100),
    (&["iso-8859-2"], 0x0202, 9),
    (&["shift_jis", "shift-jis", "sjis"], 0x0a01, 8),
    (&["euc-jp"], 0x0920, 3),
    (&["iso-2022-jp"], 0x0820, 21),
    (&["windows-1251"], 0x0502, 11),
    (&["windows-1250"], 0x0501, 15),
];

/// The NSStringEncoding for a CFStringEncoding.
pub(crate) fn ns_encoding(cf: u64) -> u64 {
    let cf = cf & 0xffff_ffff;
    ENCODINGS.iter().find(|e| e.1 == cf).map_or(
        if cf == CF_INVALID {
            0
        } else {
            0x8000_0000 | cf
        },
        |e| e.2,
    )
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CFStringConvertIANACharSetNameToEncoding", |m| {
            let name = string_value(m.x(0))
                .unwrap_or_default()
                .to_ascii_lowercase();
            let e = ENCODINGS
                .iter()
                .find(|(names, _, _)| names.contains(&name.as_str()))
                .map_or(CF_INVALID, |e| e.1);
            ret(m, e)
        }),
        ("_CFStringConvertEncodingToIANACharSetName", |m| {
            let cf = m.x(0) & 0xffff_ffff;
            let name = ENCODINGS.iter().find(|e| e.1 == cf).map(|e| e.0[0]);
            ret(m, name.map_or(0, crate::foundation::static_string))
        }),
        ("_CFStringConvertEncodingToNSStringEncoding", |m| {
            let cf = m.x(0) & 0xffff_ffff;
            let ns = ENCODINGS.iter().find(|e| e.1 == cf).map_or(
                if cf == CF_INVALID {
                    0
                } else {
                    0x8000_0000 | cf
                },
                |e| e.2,
            );
            ret(m, ns)
        }),
        ("_CFStringConvertNSStringEncodingToEncoding", |m| {
            let ns = m.x(0);
            let cf = ENCODINGS.iter().find(|e| e.2 == ns).map_or_else(
                || {
                    if ns & 0x8000_0000 != 0 {
                        ns & 0x7fff_ffff
                    } else {
                        CF_INVALID
                    }
                },
                |e| e.1,
            );
            ret(m, cf)
        }),
    ]
}
