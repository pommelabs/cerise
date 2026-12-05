//! NSURLConnection, the URL loading API before NSURLSession, still used by
//! older apps and libraries.
//!
//! The synchronous form blocks its caller, as on iOS. The others load on a
//! network thread ([`super::http`]) and call back in order: on the
//! connection's delegate queue if it has one, else on the run loop it was
//! scheduled in (the run loop of the thread that started it, by default).

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use cerise_abi::{HostFn, Machine, Result};

use super::urlsession::{request_from, response_object, url_error};
use super::{http, props, ret};
use crate::objc::{self, Class, Id};

/// What handles each event, on the target.
type Handler = Arc<dyn Fn(&mut dyn Machine, http::Event) -> Result<()> + Send + Sync>;

/// Where a connection's callbacks run.
#[derive(Clone, Copy)]
enum Target {
    Queue(Id),
    Loop(Id),
}

/// Events waiting to be handled, in order, by one job at a time.
struct Pending {
    target: Target,
    state: Mutex<(VecDeque<http::Event>, bool)>,
    cancel: http::Cancel,
}

impl Pending {
    fn new(target: Target) -> Arc<Pending> {
        Arc::new(Pending {
            target,
            state: Mutex::new((VecDeque::new(), false)),
            cancel: http::Cancel::default(),
        })
    }

    /// Queues `e` and, unless a job is already handling events, schedules
    /// `handle` to run for each one in turn.
    fn push(self: &Arc<Self>, e: http::Event, handle: Handler) {
        let schedule = {
            let mut st = self.state.lock().unwrap();
            st.0.push_back(e);
            !std::mem::replace(&mut st.1, true)
        };
        if !schedule {
            return;
        }
        let p = self.clone();
        let job: crate::dispatch::HostJob = Box::new(move |m| loop {
            let e = {
                let mut st = p.state.lock().unwrap();
                match st.0.pop_front() {
                    Some(e) => e,
                    None => {
                        st.1 = false;
                        return Ok(());
                    }
                }
            };
            handle(m, e)?;
        });
        let r = match self.target {
            Target::Queue(q) => super::operation::add_host_job(q, job),
            Target::Loop(rl) => super::runloop::perform_host(rl, job),
        };
        if let Err(e) = r {
            crate::host::current().environment().log(&format!(
                "cerise: can't deliver NSURLConnection events: {e:?}"
            ));
        }
    }
}

crate::process_local! {
    static RUNNING: Mutex<std::collections::HashMap<Id, Arc<Pending>>> =
        Mutex::new(std::collections::HashMap::new());
}

// ---- +sendSynchronousRequest:returningResponse:error: ----------------------------

fn send_synchronous(m: &mut dyn Machine) -> Result<()> {
    let (request, response_out, error_out) = (m.x(2), m.x(3), m.x(4));
    let req = request_from(m, request, 0, None)?;
    let url = props::get(request, "URL");
    let (head, body, error) = match http::fetch(&req) {
        Ok((h, body)) => (Some(h), Some(body), None),
        Err((h, e)) => (h, None, Some(e)),
    };
    if response_out != 0 {
        let r = match &head {
            Some(h) => response_object(m, h)?,
            None => 0,
        };
        // SAFETY: the caller passes a pointer to an `NSURLResponse *`.
        unsafe { crate::mem::write(response_out, r) };
    }
    if let Some(e) = &error {
        if error_out != 0 {
            let err = url_error(m, e, url)?;
            // SAFETY: the caller passes a pointer to an `NSError *`.
            unsafe { crate::mem::write(error_out, err) };
        }
    }
    ret(m, body.map_or(0, |b| super::data::data(&b)))
}

// ---- +sendAsynchronousRequest:queue:completionHandler: ---------------------------

fn send_asynchronous(m: &mut dyn Machine) -> Result<()> {
    let (request, queue, handler) = (m.x(2), m.x(3), m.x(4));
    let req = request_from(m, request, 0, None)?;
    let url = objc::retain(props::get(request, "URL"));
    let handler = crate::blocks::copy(m, handler)?;
    let pending = Pending::new(Target::Queue(queue));
    let collected = Arc::new(Mutex::new((None::<http::Head>, Vec::<u8>::new())));
    let handle: Handler = Arc::new(move |m, e| {
        match e {
            http::Event::Head(h) => collected.lock().unwrap().0 = Some(h),
            http::Event::Data(d) => collected.lock().unwrap().1.extend_from_slice(&d),
            http::Event::Sent(..) => {}
            http::Event::Done(r) => {
                let (head, body) = std::mem::take(&mut *collected.lock().unwrap());
                let (response, data, error) = match (&r, &head) {
                    (Ok(()), Some(h)) => (response_object(m, h)?, super::data::data(&body), 0),
                    (Err(e), _) => (0, 0, url_error(m, e, url)?),
                    (Ok(()), None) => (0, 0, 0),
                };
                crate::blocks::invoke(m, handler, &[response, data, error])?;
                crate::blocks::release(m, handler)?;
                objc::release(m, url)?;
            }
        }
        Ok(())
    });
    let p = pending.clone();
    http::start(req, pending.cancel.clone(), move |e| {
        p.push(e, handle.clone())
    });
    Ok(())
}

// ---- Connections with delegates ---------------------------------------------------

fn init(m: &mut dyn Machine, obj: Id, request: Id, delegate: Id, start_now: bool) -> Result<Id> {
    let request = objc::send(m, request, "copy", &[])?;
    props::set_object(m, obj, "originalRequest", request)?;
    props::set_object(m, obj, "currentRequest", request)?;
    objc::release(m, request)?;
    // A connection keeps its delegate until it finishes.
    props::set_object(m, obj, "delegate", delegate)?;
    if start_now {
        start(m, obj)?;
    }
    Ok(obj)
}

fn start(m: &mut dyn Machine, conn: Id) -> Result<()> {
    if props::get(conn, "started") != 0 {
        return Ok(());
    }
    props::set_raw(conn, "started", 1);
    let queue = props::get(conn, "delegateQueue");
    let target = if queue != 0 {
        Target::Queue(queue)
    } else {
        let rl = props::get(conn, "runLoop");
        Target::Loop(if rl != 0 {
            rl
        } else {
            super::runloop::current_loop()
        })
    };
    let request = props::get(conn, "currentRequest");
    let req = request_from(m, request, 0, None)?;
    let pending = Pending::new(target);
    RUNNING.with(|r| r.lock().unwrap().insert(conn, pending.clone()));
    let conn = objc::retain(conn);
    let handle: Handler = Arc::new(move |m, e| deliver(m, conn, e));
    let p = pending.clone();
    http::start(req, pending.cancel.clone(), move |e| {
        p.push(e, handle.clone())
    });
    Ok(())
}

fn deliver(m: &mut dyn Machine, conn: Id, e: http::Event) -> Result<()> {
    let delegate = props::get(conn, "delegate");
    match e {
        http::Event::Sent(sent, total) => {
            objc::send_if_responds(
                m,
                delegate,
                "connection:didSendBodyData:totalBytesWritten:totalBytesExpectedToWrite:",
                &[conn, sent, sent, total],
            )?;
        }
        http::Event::Head(h) => {
            let r = response_object(m, &h)?;
            objc::send_if_responds(m, delegate, "connection:didReceiveResponse:", &[conn, r])?;
        }
        http::Event::Data(d) => {
            let data = super::data::data(&d);
            objc::send_if_responds(m, delegate, "connection:didReceiveData:", &[conn, data])?;
        }
        http::Event::Done(r) => {
            RUNNING.with(|t| t.lock().unwrap().remove(&conn));
            match r {
                Ok(()) => {
                    objc::send_if_responds(m, delegate, "connectionDidFinishLoading:", &[conn])?;
                }
                // A cancelled connection says nothing more.
                Err(e) if e.kind == http::ErrorKind::Cancelled => {}
                Err(e) => {
                    let url = props::get(props::get(conn, "originalRequest"), "URL");
                    let err = url_error(m, &e, url)?;
                    objc::send_if_responds(
                        m,
                        delegate,
                        "connection:didFailWithError:",
                        &[conn, err],
                    )?;
                }
            }
            props::set_object(m, conn, "delegate", 0)?;
            objc::release(m, conn)?;
        }
    }
    Ok(())
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let conn = define_class("NSURLConnection", Some(nsobject), false);
    props::objects(
        conn,
        &[
            "originalRequest",
            "currentRequest",
            "delegate",
            "delegateQueue",
            "runLoop",
        ],
    );
    props::scalars(conn, &[("started", 0)]);
    for (sel, f) in [
        (
            "sendSynchronousRequest:returningResponse:error:",
            send_synchronous as HostFn,
        ),
        (
            "sendAsynchronousRequest:queue:completionHandler:",
            send_asynchronous,
        ),
        ("canHandleRequest:", |m| {
            let url = props::get(m.x(2), "URL");
            let scheme = objc::send(m, url, "scheme", &[])?;
            let scheme = super::string_value(scheme)
                .unwrap_or_default()
                .to_ascii_lowercase();
            ret(
                m,
                matches!(scheme.as_str(), "http" | "https" | "file" | "data") as u64,
            )
        }),
        ("connectionWithRequest:delegate:", |m| {
            let (cls, req, delegate) = (m.x(0), m.x(2), m.x(3));
            let obj = objc::create_instance(cls);
            init(m, obj, req, delegate, true)?;
            ret(m, objc::autorelease(obj))
        }),
    ] {
        cm(conn, sel, f);
    }
    for (sel, f) in [
        (
            "initWithRequest:delegate:",
            (|m| {
                let (obj, req, delegate) = (m.x(0), m.x(2), m.x(3));
                let v = init(m, obj, req, delegate, true)?;
                ret(m, v)
            }) as HostFn,
        ),
        ("initWithRequest:delegate:startImmediately:", |m| {
            let (obj, req, delegate, now) = (m.x(0), m.x(2), m.x(3), m.x(4) & 0xff != 0);
            let v = init(m, obj, req, delegate, now)?;
            ret(m, v)
        }),
        ("start", |m| {
            let obj = m.x(0);
            start(m, obj)
        }),
        ("cancel", |m| {
            let obj = m.x(0);
            if let Some(p) = RUNNING.with(|r| r.lock().unwrap().get(&obj).cloned()) {
                p.cancel.cancel();
            }
            Ok(())
        }),
        ("scheduleInRunLoop:forMode:", |m| {
            let (obj, rl) = (m.x(0), m.x(2));
            props::set_object(m, obj, "runLoop", rl)
        }),
        ("unscheduleFromRunLoop:forMode:", |_| Ok(())),
        ("setDelegateQueue:", |m| {
            let (obj, q) = (m.x(0), m.x(2));
            props::set_object(m, obj, "delegateQueue", q)
        }),
    ] {
        im(conn, sel, f);
    }
}
