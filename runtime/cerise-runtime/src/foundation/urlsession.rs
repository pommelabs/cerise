//! URL loading: NSURLRequest, NSURLResponse, NSURLSessionConfiguration,
//! NSURLSession and its tasks.
//!
//! Requests, responses and configurations are plain property holders.
//! Sessions make tasks; running a task (`resume`) is not implemented yet
//! and stops the app with a gap report naming it.

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::{collections, props, ret, string, string_value};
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
        objc::autorelease(q)
    } else {
        queue
    };
    props::set_object(m, obj, "delegateQueue", queue)?;
    Ok(objc::autorelease(obj))
}

fn make_task(m: &mut dyn Machine, session: Id, request: Id, handler: u64) -> Result<Id> {
    let cls = CLASSES.with(|c| c.get()).4;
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

fn request_for_url(m: &mut dyn Machine, url: Id) -> Result<Id> {
    let cls = request_class();
    objc::send(m, cls, "requestWithURL:", &[url])
}

fn task_resume(m: &mut dyn Machine) -> Result<()> {
    let task = m.x(0);
    let req = props::get(task, "originalRequest");
    let url = props::get(req, "URL");
    let url = objc::send(m, url, "absoluteString", &[])?;
    Err(Trap::MissingFunction(format!(
        "-[NSURLSessionTask resume] (networking; request for {})",
        string_value(url).unwrap_or_default()
    )))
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
                let obj = objc::create_instance(cls);
                request_init(m, obj, url, 0, 60.0)?;
                ret(m, objc::autorelease(obj))
            }) as HostFn,
        ),
        ("requestWithURL:cachePolicy:timeoutInterval:", |m| {
            let (cls, url, policy, t) = (m.x(0), m.x(2), m.x(3), m.d(0));
            let obj = objc::create_instance(cls);
            request_init(m, obj, url, policy, t)?;
            ret(m, objc::autorelease(obj))
        }),
    ] {
        cm(request, sel, f);
    }
    for (sel, f) in [
        (
            "initWithURL:",
            (|m| {
                let (obj, url) = (m.x(0), m.x(2));
                let v = request_init(m, obj, url, 0, 60.0)?;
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
        ("copyWithZone:", |m| request_copy(m, request_class())),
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
    props::objects(http_response, &["allHeaderFields"]);
    props::scalars(http_response, &[("statusCode", 200)]);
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
        ("uploadTaskWithRequest:fromData:completionHandler:", |m| {
            let (s, r, h) = (m.x(0), m.x(2), m.x(4));
            let t = make_task(m, s, r, h)?;
            ret(m, t)
        }),
        ("downloadTaskWithRequest:completionHandler:", |m| {
            let (s, r, h) = (m.x(0), m.x(2), m.x(3));
            let t = make_task(m, s, r, h)?;
            ret(m, t)
        }),
        ("finishTasksAndInvalidate", |m| {
            let s = m.x(0);
            props::set_object(m, s, "delegate", 0)
        }),
        ("invalidateAndCancel", |m| {
            let s = m.x(0);
            props::set_object(m, s, "delegate", 0)
        }),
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
        ],
    );
    props::copies(task, &["taskDescription"]);
    props::scalars(
        task,
        &[
            ("taskIdentifier", 0),
            ("state", 1),
            ("countOfBytesReceived", 0),
            ("countOfBytesSent", 0),
            ("countOfBytesExpectedToSend", 0),
            ("countOfBytesExpectedToReceive", -1i64 as u64),
        ],
    );
    props::doubles(task, &[("priority", 0.5)]);
    im(task, "resume", task_resume);
    im(task, "suspend", |_| Ok(()));
    im(task, "cancel", |m| {
        props::set_raw(m.x(0), "state", 2); // NSURLSessionTaskStateCanceling
        Ok(())
    });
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
