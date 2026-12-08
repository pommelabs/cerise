//! WebKit: `WKWebView` and the objects that configure it.
//!
//! The Objective-C API is cerise's own, written from Apple's WebKit
//! documentation. Pages are loaded and drawn by the host's web engine
//! ([`crate::host::web`]): each web view opens a page there, and the engine's
//! events (frames, navigations, script results and messages) are delivered
//! on the main queue, where they become delegate calls, completion handlers
//! and key-value observing notifications, as on iOS. The view draws the
//! engine's latest frame.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use cerise_abi::{HostFn, Machine, Result};

use crate::foundation::{self, collections, kvo, props, string, string_value};
use crate::graphics::{Bitmap, DrawOp, Rect};
use crate::host::web::{
    NavigationPhase, PageOptions, SchemeResponse, WebError, WebEvent, WebEvents, WebPage,
    WebTouchPhase,
};
use crate::objc::{self, Class, Id, Payload};
use crate::uikit::{bool_arg, rect_arg, ret, ret_bool, ret_f, view};

/// `WKErrorUnknown`.
const ERROR_UNKNOWN: i64 = 1;
/// `WKErrorJavaScriptExceptionOccurred`.
const ERROR_JAVASCRIPT_EXCEPTION: i64 = 4;
const ERROR_DOMAIN: &str = "WKErrorDomain";

/// `WKUserScriptInjectionTimeAtDocumentEnd`.
const AT_DOCUMENT_END: u64 = 1;

/// The user agent of a web view without a custom one, before the
/// configuration's application name.
const USER_AGENT: &str =
    "Mozilla/5.0 (iPhone; CPU iPhone OS 18_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko)";
/// `applicationNameForUserAgent`'s default.
const APPLICATION_NAME: &str = "Mobile/15E148";

/// The schemes WebKit loads itself, which apps can't take over.
fn handles_scheme(scheme: &str) -> bool {
    matches!(
        scheme,
        "http" | "https" | "file" | "about" | "data" | "blob" | "javascript" | "ws" | "wss" | "ftp"
    )
}

// ---- State -----------------------------------------------------------------

/// What the engine's threads hand to the main thread.
#[derive(Default)]
struct Shared {
    frame: Option<Arc<Bitmap>>,
    frames: u64,
    events: VecDeque<WebEvent>,
    /// Whether a job to deliver `events` is queued.
    draining: bool,
}

/// What the page last reported.
#[derive(Default, Clone, PartialEq)]
struct PageState {
    url: Option<String>,
    title: Option<String>,
    progress: f64,
    loading: bool,
    can_go_back: bool,
    can_go_forward: bool,
    secure: bool,
}

/// A navigation in flight: its `WKNavigation` (retained) and whether it
/// has committed.
struct Navigation {
    object: Id,
    committed: bool,
    /// The `http:` URL to load instead if this navigation, upgraded to
    /// `https:`, fails before it commits.
    fallback: Option<String>,
}

struct WebView {
    page: Option<Box<dyn WebPage>>,
    shared: Arc<Mutex<Shared>>,
    /// The size last given to the page: points and scale.
    size: (u32, u32, f64),
    state: PageState,
    navigations: HashMap<u64, Navigation>,
    /// Completion handlers of scripts in flight (copied blocks; 0 for none).
    scripts: HashMap<u64, u64>,
    /// `shared.frames` and the time when the last navigation finished.
    frames_at_finish: Option<(u64, std::time::Instant)>,
    /// The app's schemes the engine hands back to us as requests.
    schemes: Vec<String>,
    /// `WKURLSchemeTask`s the app hasn't answered yet, by the engine's
    /// request id (retained).
    scheme_tasks: HashMap<u64, Id>,
}

crate::process_local! {
    static VIEWS: Mutex<HashMap<Id, Arc<Mutex<WebView>>>> = Mutex::new(HashMap::new());
    static CLASSES: crate::process::Cell<Option<Classes>> = const { crate::process::Cell::new(None) };
    static REPORTED_NO_ENGINE: crate::process::Cell<bool> = const { crate::process::Cell::new(false) };
}

#[derive(Clone, Copy)]
struct Classes {
    configuration: Class,
    preferences: Class,
    content: Class,
    navigation: Class,
    scheme_task: Class,
    frame_info: Class,
    message: Class,
}

fn classes() -> Classes {
    CLASSES.with(|c| c.get()).expect("webkit::setup")
}

fn web_view(obj: Id) -> Option<Arc<Mutex<WebView>>> {
    VIEWS.with(|v| v.lock().unwrap().get(&obj).cloned())
}

// ---- WKUserContentController -----------------------------------------------

#[derive(Default)]
struct ContentData {
    /// `WKUserScript`s, retained.
    scripts: Vec<Id>,
    /// Message handlers by name, retained (as WebKit does).
    handlers: Vec<(String, Id)>,
    /// The names of handlers added with a reply.
    reply_handlers: std::collections::HashSet<String>,
    /// Web views using this controller. Unretained.
    views: Vec<Id>,
}

impl Payload for ContentData {
    fn references(&self) -> Vec<Id> {
        self.scripts
            .iter()
            .copied()
            .chain(self.handlers.iter().map(|h| h.1))
            .collect()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn content<R>(obj: Id, f: impl FnOnce(&mut ContentData) -> R) -> R {
    objc::payload(obj, f)
}

/// Runs `f` on the page of each web view using controller `obj`.
fn each_page(obj: Id, f: impl Fn(&dyn WebPage)) {
    for v in content(obj, |c| c.views.clone()) {
        if let Some(w) = web_view(v) {
            if let Some(p) = &w.lock().unwrap().page {
                f(p.as_ref());
            }
        }
    }
}

fn script_parts(script: Id) -> (String, bool, bool) {
    (
        string_value(props::get(script, "source")).unwrap_or_default(),
        props::get(script, "injectionTime") == AT_DOCUMENT_END,
        props::get(script, "forMainFrameOnly") != 0,
    )
}

fn content_user_scripts(m: &mut dyn Machine) -> Result<()> {
    let scripts = content(m.x(0), |c| c.scripts.clone());
    ret(m, objc::autorelease(collections::array(&scripts)))
}

fn content_add_user_script(m: &mut dyn Machine) -> Result<()> {
    let (obj, script) = (m.x(0), m.x(2));
    if script == 0 {
        return Ok(());
    }
    content(obj, |c| c.scripts.push(objc::retain(script)));
    let (source, at_end, main_only) = script_parts(script);
    each_page(obj, |p| p.add_user_script(&source, at_end, main_only));
    Ok(())
}

fn content_remove_all_user_scripts(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    for s in content(obj, |c| std::mem::take(&mut c.scripts)) {
        objc::release(m, s)?;
    }
    each_page(obj, |p| p.remove_all_user_scripts());
    Ok(())
}

fn content_add_handler(m: &mut dyn Machine) -> Result<()> {
    let (obj, handler, name) = (m.x(0), m.x(2), m.x(3));
    add_handler(m, obj, handler, name, false)
}

/// Adds message `handler` under `name` to controller `obj`; with `reply`,
/// the page's `postMessage` waits for the handler's reply.
fn add_handler(m: &mut dyn Machine, obj: Id, handler: Id, name: Id, reply: bool) -> Result<()> {
    let Some(name) = string_value(name) else {
        return Ok(());
    };
    if handler == 0 {
        return Ok(());
    }
    if content(obj, |c| c.handlers.iter().any(|h| h.0 == name)) {
        return foundation::exception::raise(
            m,
            foundation::exception::INVALID_ARGUMENT,
            &format!(
                "Attempt to add script message handler with name '{name}' when one already exists."
            ),
        );
    }
    content(obj, |c| {
        c.handlers.push((name.clone(), objc::retain(handler)));
        if reply {
            c.reply_handlers.insert(name.clone());
        }
    });
    if reply {
        each_page(obj, |p| p.add_message_handler_with_reply(&name));
    } else {
        each_page(obj, |p| p.add_message_handler(&name));
    }
    Ok(())
}

fn remove_handlers(m: &mut dyn Machine, obj: Id, name: Option<&str>) -> Result<()> {
    let removed: Vec<(String, Id)> = content(obj, |c| {
        let (gone, kept) = std::mem::take(&mut c.handlers)
            .into_iter()
            .partition(|h| name.is_none_or(|n| h.0 == n));
        c.handlers = kept;
        gone
    });
    for (name, handler) in removed {
        content(obj, |c| c.reply_handlers.remove(&name));
        each_page(obj, |p| p.remove_message_handler(&name));
        objc::release(m, handler)?;
    }
    Ok(())
}

fn content_remove_handler(m: &mut dyn Machine) -> Result<()> {
    let (obj, name) = (m.x(0), m.x(2));
    match string_value(name) {
        Some(name) => remove_handlers(m, obj, Some(&name)),
        None => Ok(()),
    }
}

fn content_remove_all_handlers(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    remove_handlers(m, obj, None)
}

// ---- WKWebViewConfiguration, WKPreferences, WKUserScript -----------------------

fn configuration_init(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let c = classes();
    let prefs = objc::send(m, c.preferences, "new", &[])?;
    props::set_object(m, obj, "preferences", prefs)?;
    objc::release(m, prefs)?;
    let ucc = objc::send(m, c.content, "new", &[])?;
    props::set_object(m, obj, "userContentController", ucc)?;
    objc::release(m, ucc)?;
    props::set_object(
        m,
        obj,
        "applicationNameForUserAgent",
        string(APPLICATION_NAME),
    )?;
    if let Some(cls) = objc::class_named("WKWebpagePreferences") {
        let page = objc::send(m, cls, "new", &[])?;
        props::set_object(m, obj, "defaultWebpagePreferences", page)?;
        objc::release(m, page)?;
    }
    if let Some(cls) = objc::class_named("WKWebsiteDataStore") {
        let store = objc::send(m, cls, "defaultDataStore", &[])?;
        props::set_object(m, obj, "websiteDataStore", store)?;
    }
    ret(m, obj)
}

fn copy_with_zone(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let copy = objc::create_instance(objc::isa(obj));
    props::copy_all(obj, copy);
    ret(m, copy)
}

fn user_script_init(m: &mut dyn Machine) -> Result<()> {
    let (obj, source, time, main_only) = (m.x(0), m.x(2), m.x(3), bool_arg(m, 4));
    let source = objc::send(m, source, "copy", &[])?;
    props::set_object(m, obj, "source", source)?;
    objc::release(m, source)?;
    props::set_raw(obj, "injectionTime", time);
    props::set_raw(obj, "forMainFrameOnly", main_only as u64);
    ret(m, obj)
}

// ---- WKWebView: creation -----------------------------------------------------

fn default_configuration(m: &mut dyn Machine) -> Result<Id> {
    let config = objc::send(m, classes().configuration, "new", &[])?;
    Ok(objc::autorelease(config))
}

fn user_agent(obj: Id, config: Id) -> String {
    if let Some(custom) = string_value(props::get(obj, "customUserAgent")).filter(|s| !s.is_empty())
    {
        return custom;
    }
    match string_value(props::get(config, "applicationNameForUserAgent")) {
        Some(name) if !name.is_empty() => format!("{USER_AGENT} {name}"),
        _ => USER_AGENT.to_owned(),
    }
}

fn data_dir() -> Option<std::path::PathBuf> {
    let info = crate::env::info();
    let id = info.get("CFBundleIdentifier")?.as_string()?.to_owned();
    let container = crate::host::current().environment().data_container(&id);
    Some(container.join("Library").join("WebKit"))
}

/// Opens `obj`'s page in the host's engine. Runs once per web view.
fn open(m: &mut dyn Machine, obj: Id, config: Id) -> Result<()> {
    if web_view(obj).is_some() {
        return Ok(());
    }
    // The web view keeps a copy of its configuration, as WebKit does, so
    // an app that goes on to change the one it passed (Firefox gives a
    // shared configuration a new content controller for each tab it opens)
    // doesn't change the views it made with it.
    let config = if config != 0 {
        let copy = objc::send(m, config, "copy", &[])?;
        props::set_object(m, obj, "configuration", copy)?;
        objc::release(m, copy)?;
        copy
    } else {
        let config = default_configuration(m)?;
        props::set_object(m, obj, "configuration", config)?;
        config
    };
    if props::get(obj, "scrollView") == 0 {
        let scroll = objc::class_named("UIScrollView").expect("UIScrollView");
        let scroll = objc::send(m, scroll, "new", &[])?;
        props::set_object(m, obj, "scrollView", scroll)?;
        objc::release(m, scroll)?;
    }

    let frame = view::view(obj, |v| v.frame);
    let scale = crate::env::device().scale;
    let prefs = props::get(config, "preferences");
    let options = PageOptions {
        width: frame.width.max(1.0) as u32,
        height: frame.height.max(1.0) as u32,
        scale,
        user_agent: Some(user_agent(obj, config)),
        transparent: false,
        javascript_enabled: prefs == 0 || props::get(prefs, "javaScriptEnabled") != 0,
        data_dir: data_dir(),
    };

    let shared = Arc::new(Mutex::new(Shared::default()));
    let events = events_sink(obj, shared.clone());
    let page = match crate::host::current().web().open(&options, events) {
        Ok(p) => Some(p),
        Err(why) => {
            if !REPORTED_NO_ENGINE.with(|r| r.replace(true)) {
                crate::env::log(&format!("cerise: WKWebView has no web engine: {why}"));
            }
            None
        }
    };

    let ucc = props::get(config, "userContentController");
    if let Some(p) = &page {
        if ucc != 0 {
            let (scripts, handlers, replies) = content(ucc, |c| {
                (
                    c.scripts.clone(),
                    c.handlers.clone(),
                    c.reply_handlers.clone(),
                )
            });
            for s in scripts {
                let (source, at_end, main_only) = script_parts(s);
                p.add_user_script(&source, at_end, main_only);
            }
            for (name, _) in handlers {
                if replies.contains(&name) {
                    p.add_message_handler_with_reply(&name);
                } else {
                    p.add_message_handler(&name);
                }
            }
        }
    }
    if ucc != 0 {
        content(ucc, |c| c.views.push(obj));
    }
    // The app's URL schemes: where the engine can, it asks for their URLs
    // as it would over the network, so their pages join the history.
    let mut schemes = Vec::new();
    if let Some(p) = &page {
        let dict = props::get(config, "urlSchemeHandlers");
        if dict != 0 {
            for (key, _) in collections::entries(dict) {
                if let Some(scheme) = string_value(key) {
                    if p.register_scheme(&scheme) {
                        schemes.push(scheme);
                    }
                }
            }
        }
    }
    let w = WebView {
        page,
        shared,
        size: (options.width, options.height, scale),
        state: PageState::default(),
        navigations: HashMap::new(),
        scripts: HashMap::new(),
        frames_at_finish: None,
        schemes,
        scheme_tasks: HashMap::new(),
    };
    VIEWS.with(|v| v.lock().unwrap().insert(obj, Arc::new(Mutex::new(w))));
    Ok(())
}

/// Where the engine's events for `obj` go: into `shared`, from the engine's
/// threads, with a job on the main queue to deliver them.
fn events_sink(obj: Id, shared: Arc<Mutex<Shared>>) -> WebEvents {
    let process = crate::process::current();
    let main = crate::dispatch::main_queue();
    Arc::new(move |e| {
        let schedule = {
            let mut s = shared.lock().unwrap();
            match e {
                WebEvent::Frame(bitmap) => {
                    s.frame = Some(bitmap);
                    s.frames += 1;
                    false
                }
                e => {
                    s.events.push_back(e);
                    !std::mem::replace(&mut s.draining, true)
                }
            }
        };
        if schedule {
            // The engine's threads are not the app's; reach its main
            // queue through the app's process.
            crate::process::enter(process.clone());
            let job: crate::dispatch::HostJob = Box::new(move |m| deliver(m, obj));
            if let Err(e) = crate::dispatch::async_host(main, job) {
                crate::host::current()
                    .environment()
                    .log(&format!("cerise: can't deliver web view events: {e:?}"));
            }
        }
    })
}

fn init_with_frame_configuration(m: &mut dyn Machine) -> Result<()> {
    // The CGRect travels in d0-d3, so the configuration is the first
    // integer argument after the selector.
    let (obj, config) = (m.x(0), m.x(2));
    let r = rect_arg(m, 0);
    let obj = objc::send_super(
        m,
        obj,
        view::view_class(),
        "initWithFrame:",
        &[],
        &[r.x, r.y, r.width, r.height],
    )?;
    if obj != 0 {
        open(m, obj, config)?;
    }
    ret(m, obj)
}

fn init_with_frame(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let r = rect_arg(m, 0);
    let config = default_configuration(m)?;
    let obj = objc::send_f(
        m,
        obj,
        "initWithFrame:configuration:",
        &[config],
        &[r.x, r.y, r.width, r.height],
    )?;
    ret(m, obj)
}

fn init_with_coder(m: &mut dyn Machine) -> Result<()> {
    let (obj, coder) = (m.x(0), m.x(2));
    let obj = objc::send_super(m, obj, view::view_class(), "initWithCoder:", &[coder], &[])?;
    if obj != 0 {
        open(m, obj, 0)?;
    }
    ret(m, obj)
}

fn dealloc(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if let Some(w) = VIEWS.with(|v| v.lock().unwrap().remove(&obj)) {
        let (navigations, scripts, tasks) = {
            let mut w = w.lock().unwrap();
            w.page = None;
            (
                std::mem::take(&mut w.navigations),
                std::mem::take(&mut w.scripts),
                std::mem::take(&mut w.scheme_tasks),
            )
        };
        for n in navigations.into_values() {
            objc::release(m, n.object)?;
        }
        for task in tasks.into_values() {
            props::set_raw(task, "_webView", 0);
            objc::release(m, task)?;
        }
        for block in scripts.into_values().filter(|&b| b != 0) {
            crate::blocks::release(m, block)?;
        }
        let config = props::get(obj, "configuration");
        let ucc = if config != 0 {
            props::get(config, "userContentController")
        } else {
            0
        };
        if ucc != 0 {
            content(ucc, |c| c.views.retain(|&v| v != obj));
        }
    }
    objc::send_super(m, obj, view::view_class(), "dealloc", &[], &[])?;
    Ok(())
}

// ---- WKWebView: loading ----------------------------------------------------------

/// Makes the `WKNavigation` for navigation `id`, keeps it until the
/// navigation ends, and returns it autoreleased.
fn track(w: &mut WebView, id: u64) -> Id {
    let nav = objc::create_instance(classes().navigation);
    w.navigations.insert(
        id,
        Navigation {
            object: nav,
            committed: false,
            fallback: None,
        },
    );
    objc::retain(nav);
    objc::autorelease(nav)
}

/// Starts a navigation with `f` and returns its `WKNavigation`, or nil
/// without an engine.
fn navigate(m: &mut dyn Machine, obj: Id, f: impl FnOnce(&dyn WebPage) -> u64) -> Result<()> {
    open(m, obj, 0)?;
    let Some(w) = web_view(obj) else {
        return ret(m, 0);
    };
    let mut w = w.lock().unwrap();
    let Some(page) = &w.page else {
        return ret(m, 0);
    };
    let id = f(page.as_ref());
    let nav = track(&mut w, id);
    drop(w);
    ret(m, nav)
}

fn request_url(m: &mut dyn Machine, request: Id) -> Result<Option<String>> {
    let url = objc::send(m, request, "URL", &[])?;
    Ok((url != 0).then(|| foundation::url::url_string(url)))
}

fn url_arg(obj: Id) -> Option<String> {
    (obj != 0).then(|| foundation::url::url_string(obj))
}

fn load_request(m: &mut dyn Machine) -> Result<()> {
    let (obj, request) = (m.x(0), m.x(2));
    let url = request_url(m, request)?.unwrap_or_else(|| "about:blank".into());
    let handler = scheme_handler(m, obj, &url)?;
    if handler != 0 {
        if engine_scheme(obj, &url) {
            return navigate(m, obj, |p| p.load_url(&url));
        }
        return start_scheme_task(m, obj, handler, request);
    }
    // The configuration's HTTPS policy (iOS 18.2): anything but
    // keepAsRequested loads an `http:` URL over `https:` first; with
    // automaticFallbackToHTTP it falls back if that fails.
    let policy = https_policy(m, obj)?;
    if policy != 0 && url.len() > 7 && url[..7].eq_ignore_ascii_case("http://") {
        let upgraded = format!("https://{}", &url[7..]);
        navigate(m, obj, |p| p.load_url(&upgraded))?;
        if policy == HTTPS_FALLBACK {
            if let Some(w) = web_view(obj) {
                let nav = m.x(0);
                let mut w = w.lock().unwrap();
                if let Some(n) = w.navigations.values_mut().find(|n| n.object == nav) {
                    n.fallback = Some(url);
                }
            }
        }
        return Ok(());
    }
    navigate(m, obj, |p| p.load_url(&url))
}

/// `WKWebpagePreferences.UpgradeToHTTPSPolicy.automaticFallbackToHTTP`.
const HTTPS_FALLBACK: u64 = 1;

/// The web view's `defaultWebpagePreferences.preferredHTTPSNavigationPolicy`.
fn https_policy(m: &mut dyn Machine, obj: Id) -> Result<u64> {
    let config = objc::send(m, obj, "configuration", &[])?;
    if config == 0 {
        return Ok(0);
    }
    let prefs = objc::send(m, config, "defaultWebpagePreferences", &[])?;
    if prefs == 0 {
        return Ok(0);
    }
    objc::send(m, prefs, "preferredHTTPSNavigationPolicy", &[])
}

// ---- WKWebView: custom URL schemes --------------------------------------------------

/// The app's handler for `url`'s scheme, from the web view's
/// configuration, or nil.
fn scheme_handler(m: &mut dyn Machine, obj: Id, url: &str) -> Result<Id> {
    let Some((scheme, _)) = url.split_once(':') else {
        return Ok(0);
    };
    let scheme = scheme.to_lowercase();
    if handles_scheme(&scheme) {
        return Ok(0);
    }
    let config = objc::send(m, obj, "configuration", &[])?;
    if config == 0 {
        return Ok(0);
    }
    objc::send(
        m,
        config,
        "urlSchemeHandlerForURLScheme:",
        &[string(&scheme)],
    )
}

/// Whether the engine asks for `url`'s scheme itself.
fn engine_scheme(obj: Id, url: &str) -> bool {
    let Some((scheme, _)) = url.split_once(':') else {
        return false;
    };
    web_view(obj).is_some_and(|w| {
        w.lock()
            .unwrap()
            .schemes
            .iter()
            .any(|s| s.eq_ignore_ascii_case(scheme))
    })
}

/// The engine asks for `url`, in one of the app's schemes: the app's
/// handler gets a `WKURLSchemeTask` for it, and its answer goes back to
/// the engine (see [`scheme_task_finish`]).
fn scheme_request(
    m: &mut dyn Machine,
    obj: Id,
    id: u64,
    url: &str,
    method: &str,
    headers: &[(String, String)],
) -> Result<()> {
    let handler = scheme_handler(m, obj, url)?;
    let page_fail = |e: WebError| {
        if let Some(w) = web_view(obj) {
            if let Some(p) = &w.lock().unwrap().page {
                p.fail_scheme_request(id, e);
            }
        }
    };
    if handler == 0 || !objc::responds_to(handler, objc::sel("webView:startURLSchemeTask:")) {
        // NSURLErrorUnsupportedURL, as for a scheme nobody handles.
        page_fail(WebError {
            domain: Some("NSURLErrorDomain".into()),
            code: -1002,
            message: "unsupported URL".into(),
        });
        return Ok(());
    }
    let cls = objc::class_named("NSMutableURLRequest").expect("NSMutableURLRequest");
    let request = objc::send(m, cls, "requestWithURL:", &[foundation::url::url(url)])?;
    objc::send(m, request, "setHTTPMethod:", &[string(method)])?;
    for (name, value) in headers {
        objc::send(
            m,
            request,
            "setValue:forHTTPHeaderField:",
            &[string(value), string(name)],
        )?;
    }
    let task = objc::create_instance(classes().scheme_task);
    let copy = objc::send(m, request, "copy", &[])?;
    props::set_object(m, task, "request", copy)?;
    objc::release(m, copy)?;
    props::set_raw(task, "_webView", obj);
    props::set_raw(task, "_requestId", id);
    if let Some(w) = web_view(obj) {
        // Kept until the app answers.
        w.lock().unwrap().scheme_tasks.insert(id, task);
    }
    objc::send(m, handler, "webView:startURLSchemeTask:", &[obj, task])?;
    Ok(())
}

/// The response a scheme task got, as the engine wants it.
fn scheme_response(m: &mut dyn Machine, task: Id, body: Vec<u8>) -> Result<SchemeResponse> {
    let mut r = SchemeResponse {
        status: 200,
        body,
        ..Default::default()
    };
    let response = props::get(task, "_response");
    if response == 0 {
        return Ok(r);
    }
    let mime = objc::send(m, response, "MIMEType", &[])?;
    let encoding = objc::send(m, response, "textEncodingName", &[])?;
    r.mime_type = string_value(mime).map(|t| match string_value(encoding) {
        Some(e) if !e.is_empty() => format!("{t}; charset={e}"),
        _ => t,
    });
    if objc::responds_to(response, objc::sel("statusCode")) {
        let code = objc::send(m, response, "statusCode", &[])?;
        if (100..1000).contains(&code) {
            r.status = code as u16;
        }
        let fields = objc::send(m, response, "allHeaderFields", &[])?;
        if fields != 0 {
            for (k, v) in collections::entries(fields) {
                if let (Some(k), Some(v)) = (string_value(k), string_value(v)) {
                    r.headers.push((k, v));
                }
            }
        }
    }
    Ok(r)
}

/// Takes the task for engine request `id` out of web view `obj`'s, and
/// lets it go once the current call is done.
fn forget_scheme_task(obj: Id, id: u64) {
    if let Some(w) = web_view(obj) {
        if let Some(task) = w.lock().unwrap().scheme_tasks.remove(&id) {
            objc::autorelease(task);
        }
    }
}

/// Loads `request` through the app's `WKURLSchemeHandler`: the handler
/// gets a `WKURLSchemeTask`, and what it answers with is loaded as the
/// page, at the request's URL, once it finishes. Returns the navigation.
fn start_scheme_task(m: &mut dyn Machine, obj: Id, handler: Id, request: Id) -> Result<()> {
    let task = objc::create_instance(classes().scheme_task);
    let copy = objc::send(m, request, "copy", &[])?;
    props::set_object(m, task, "request", copy)?;
    objc::release(m, copy)?;
    // Unretained, as the task doesn't keep its web view alive.
    props::set_raw(task, "_webView", obj);
    let nav = objc::create_instance(classes().navigation);
    props::set_object(m, task, "_navigation", nav)?;
    let sel = "webView:startURLSchemeTask:";
    if objc::responds_to(handler, objc::sel(sel)) {
        objc::send(m, handler, sel, &[obj, task])?;
    }
    objc::release(m, task)?;
    ret(m, objc::autorelease(nav))
}

/// `-[WKURLSchemeTask didFinish]`: loads the answer as the page.
fn scheme_task_finish(m: &mut dyn Machine) -> Result<()> {
    let task = m.x(0);
    if props::get(task, "_done") != 0 {
        return Ok(());
    }
    props::set_raw(task, "_done", 1);
    let obj = props::get(task, "_webView");
    let request = props::get(task, "request");
    let url = request_url(m, request)?.unwrap_or_else(|| "about:blank".into());
    let response = props::get(task, "_response");
    let (mut mime, mut encoding) = ("text/html".to_string(), "UTF-8".to_string());
    if response != 0 {
        let t = objc::send(m, response, "MIMEType", &[])?;
        if let Some(t) = string_value(t) {
            mime = t;
        }
        let e = objc::send(m, response, "textEncodingName", &[])?;
        if let Some(e) = string_value(e) {
            encoding = e;
        }
    }
    let data = props::get(task, "_data");
    let bytes = if data == 0 {
        Vec::new()
    } else {
        foundation::data::bytes(m, data)?
    };
    if obj == 0 {
        return Ok(());
    }
    let id = props::get(task, "_requestId");
    if id != 0 {
        // The engine asked: answer it.
        let response = scheme_response(m, task, bytes)?;
        if let Some(w) = web_view(obj) {
            if let Some(p) = &w.lock().unwrap().page {
                p.finish_scheme_request(id, response);
            }
        }
        forget_scheme_task(obj, id);
        return Ok(());
    }
    open(m, obj, 0)?;
    let Some(w) = web_view(obj) else {
        return Ok(());
    };
    let mut w = w.lock().unwrap();
    let Some(page) = &w.page else {
        return Ok(());
    };
    let id = page.load_data(&bytes, &mime, &encoding, Some(&url));
    // The navigation the app got from `loadRequest:` is this one.
    let nav = props::get(task, "_navigation");
    objc::retain(nav);
    w.navigations.insert(
        id,
        Navigation {
            object: nav,
            committed: false,
            fallback: None,
        },
    );
    Ok(())
}

/// `-[WKURLSchemeTask didFailWithError:]`: the navigation fails as a
/// provisional one does, with the handler's error.
fn scheme_task_fail(m: &mut dyn Machine) -> Result<()> {
    let (task, error) = (m.x(0), m.x(2));
    if props::get(task, "_done") != 0 {
        return Ok(());
    }
    props::set_raw(task, "_done", 1);
    let obj = props::get(task, "_webView");
    let id = props::get(task, "_requestId");
    if id != 0 {
        // The engine fails the load, and the delegate hears of it then.
        let domain = objc::send(m, error, "domain", &[])?;
        let code = objc::send(m, error, "code", &[])? as i64;
        let message = objc::send(m, error, "localizedDescription", &[])?;
        let e = WebError {
            domain: string_value(domain),
            code,
            message: string_value(message).unwrap_or_default(),
        };
        if let Some(w) = web_view(obj) {
            if let Some(p) = &w.lock().unwrap().page {
                p.fail_scheme_request(id, e);
            }
        }
        forget_scheme_task(obj, id);
        return Ok(());
    }
    let d = if obj == 0 { 0 } else { delegate(obj) };
    let sel = "webView:didFailProvisionalNavigation:withError:";
    if d != 0 && objc::responds_to(d, objc::sel(sel)) {
        let nav = props::get(task, "_navigation");
        objc::send(m, d, sel, &[obj, nav, error])?;
    }
    Ok(())
}

/// `-[WKURLSchemeTask didReceiveData:]`: appends to the answer.
fn scheme_task_data(m: &mut dyn Machine) -> Result<()> {
    let (task, data) = (m.x(0), m.x(2));
    if data == 0 {
        return Ok(());
    }
    let mut all = props::get(task, "_data");
    if all == 0 {
        let cls = objc::class_named("NSMutableData").unwrap_or(0);
        all = objc::send(m, cls, "data", &[])?;
        props::set_object(m, task, "_data", all)?;
    }
    objc::send(m, all, "appendData:", &[data])?;
    Ok(())
}

fn load_file_url(m: &mut dyn Machine) -> Result<()> {
    let url = url_arg(m.x(2)).unwrap_or_else(|| "about:blank".into());
    let obj = m.x(0);
    navigate(m, obj, |p| p.load_url(&url))
}

fn load_html(m: &mut dyn Machine) -> Result<()> {
    let html = string_value(m.x(2)).unwrap_or_default();
    let base = url_arg(m.x(3));
    let obj = m.x(0);
    navigate(m, obj, |p| p.load_html(&html, base.as_deref()))
}

fn load_data(m: &mut dyn Machine) -> Result<()> {
    let data = {
        let o = m.x(2);
        foundation::data::bytes(m, o)?
    };
    let mime = string_value(m.x(3)).unwrap_or_else(|| "text/html".into());
    let encoding = string_value(m.x(4)).unwrap_or_else(|| "UTF-8".into());
    let base = url_arg(m.x(5));
    let obj = m.x(0);
    navigate(m, obj, |p| {
        p.load_data(&data, &mime, &encoding, base.as_deref())
    })
}

fn go_back(m: &mut dyn Machine) -> Result<()> {
    if !state(m.x(0)).can_go_back {
        return ret(m, 0);
    }
    let obj = m.x(0);
    navigate(m, obj, |p| p.go_back())
}

fn go_forward(m: &mut dyn Machine) -> Result<()> {
    if !state(m.x(0)).can_go_forward {
        return ret(m, 0);
    }
    let obj = m.x(0);
    navigate(m, obj, |p| p.go_forward())
}

fn reload(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    navigate(m, obj, |p| p.reload())
}

fn stop_loading(m: &mut dyn Machine) -> Result<()> {
    if let Some(w) = web_view(m.x(0)) {
        if let Some(p) = &w.lock().unwrap().page {
            p.stop();
        }
    }
    Ok(())
}

// ---- WKWebView: state ---------------------------------------------------------------

fn state(obj: Id) -> PageState {
    web_view(obj)
        .map(|w| w.lock().unwrap().state.clone())
        .unwrap_or_default()
}

fn opt_string(m: &mut dyn Machine, s: Option<String>) -> Result<()> {
    ret(m, s.map(|s| string(&s)).unwrap_or(0))
}

fn title(m: &mut dyn Machine) -> Result<()> {
    let s = state(m.x(0));
    // A page without a title reports an empty one once it has loaded.
    let t = s.title.or_else(|| s.url.as_ref().map(|_| String::new()));
    opt_string(m, t)
}

fn url(m: &mut dyn Machine) -> Result<()> {
    let u = state(m.x(0)).url;
    ret(m, u.map(|u| foundation::url::url(&u)).unwrap_or(0))
}

fn get_configuration(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    open(m, obj, 0)?;
    ret(m, props::get(obj, "configuration"))
}

fn scroll_view(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    open(m, obj, 0)?;
    ret(m, props::get(obj, "scrollView"))
}

// ---- WKWebView: scripts ---------------------------------------------------------------

fn evaluate(m: &mut dyn Machine) -> Result<()> {
    let (obj, script, handler) = (m.x(0), m.x(2), m.x(3));
    let script = string_value(script).unwrap_or_default();
    run_script(m, obj, handler, |page| page.evaluate_script(&script, None))
}

/// Starts a script on the page of web view `obj` with `start`, which
/// returns the script's id, and answers completion `handler` with its result.
fn run_script(
    m: &mut dyn Machine,
    obj: Id,
    handler: Id,
    start: impl FnOnce(&dyn WebPage) -> u64,
) -> Result<()> {
    open(m, obj, 0)?;
    let started = web_view(obj).and_then(|w| {
        let mut w = w.lock().unwrap();
        let id = start(w.page.as_deref()?);
        w.scripts.insert(id, 0);
        Some(id)
    });
    match started {
        Some(id) => {
            if handler != 0 {
                let block = crate::blocks::copy(m, handler)?;
                if let Some(w) = web_view(obj) {
                    w.lock().unwrap().scripts.insert(id, block);
                }
            }
            Ok(())
        }
        None if handler != 0 => {
            let error = foundation::error::error(
                m,
                ERROR_DOMAIN,
                ERROR_UNKNOWN,
                Some("This web view has no web engine"),
            )?;
            crate::blocks::invoke(m, handler, &[0, error])
        }
        None => Ok(()),
    }
}

// ---- WKWebView: touches -----------------------------------------------------------------

fn forward_touches(m: &mut dyn Machine, phase: WebTouchPhase) -> Result<()> {
    let (obj, touches) = (m.x(0), m.x(2));
    let Some(w) = web_view(obj) else {
        return Ok(());
    };
    for t in collections::items(touches) {
        let p = crate::uikit::touch::location_in(t, obj);
        let id = (t >> 4) as u32;
        if let Some(page) = &w.lock().unwrap().page {
            page.touch(phase, id, p.x, p.y);
        }
    }
    Ok(())
}

// ---- Delivering the engine's events ---------------------------------------------------

/// Delivers the queued events of web view `obj` on the main thread.
fn deliver(m: &mut dyn Machine, obj: Id) -> Result<()> {
    loop {
        let Some(w) = web_view(obj) else {
            return Ok(());
        };
        let e = {
            let w = w.lock().unwrap();
            let mut s = w.shared.lock().unwrap();
            match s.events.pop_front() {
                Some(e) => e,
                None => {
                    s.draining = false;
                    return Ok(());
                }
            }
        };
        let token = objc::pool_push();
        let r = deliver_one(m, obj, &w, e);
        objc::pool_pop(m, token)?;
        r?;
    }
}

fn delegate(obj: Id) -> Id {
    props::get(obj, "navigationDelegate")
}

fn nserror(m: &mut dyn Machine, e: &WebError) -> Result<Id> {
    let domain = e.domain.as_deref().unwrap_or(ERROR_DOMAIN);
    foundation::error::error(m, domain, e.code, Some(&e.message))
}

/// The KVO keys whose values differ between `a` and `b`.
fn changed_keys(a: &PageState, b: &PageState) -> Vec<&'static str> {
    let mut keys = Vec::new();
    if a.title != b.title {
        keys.push("title");
    }
    if a.url != b.url {
        keys.push("URL");
    }
    if a.loading != b.loading {
        keys.push("loading");
    }
    if a.progress != b.progress {
        keys.push("estimatedProgress");
    }
    if a.can_go_back != b.can_go_back {
        keys.push("canGoBack");
    }
    if a.can_go_forward != b.can_go_forward {
        keys.push("canGoForward");
    }
    if a.secure != b.secure {
        keys.push("hasOnlySecureContent");
    }
    keys
}

fn deliver_one(m: &mut dyn Machine, obj: Id, w: &Arc<Mutex<WebView>>, e: WebEvent) -> Result<()> {
    match e {
        WebEvent::Frame(_) => Ok(()),
        WebEvent::State {
            url,
            title,
            progress,
            loading,
            can_go_back,
            can_go_forward,
            secure,
        } => {
            // A page that never loaded has no URL, not an empty one.
            let url = url.filter(|u| !u.is_empty());
            let new = PageState {
                url,
                title,
                progress,
                loading,
                can_go_back,
                can_go_forward,
                secure,
            };
            let old = w.lock().unwrap().state.clone();
            let keys = changed_keys(&old, &new);
            for k in &keys {
                kvo::will_change(m, obj, k)?;
            }
            w.lock().unwrap().state = new;
            for k in keys.iter().rev() {
                kvo::did_change(m, obj, k)?;
            }
            Ok(())
        }
        WebEvent::Navigation {
            id,
            phase,
            url: _,
            error,
        } => {
            let nav = {
                let mut w = w.lock().unwrap();
                if !w.navigations.contains_key(&id) {
                    // A navigation the page started itself.
                    track(&mut w, id);
                }
                let n = w.navigations.get_mut(&id).expect("tracked");
                // An upgraded load that failed before committing loads
                // its `http:` URL instead, as the same navigation.
                if phase == NavigationPhase::Failed && !n.committed {
                    if let Some(url) = n.fallback.take() {
                        let object = n.object;
                        w.navigations.remove(&id);
                        if let Some(page) = &w.page {
                            let next = page.load_url(&url);
                            w.navigations.insert(
                                next,
                                Navigation {
                                    object,
                                    committed: false,
                                    fallback: None,
                                },
                            );
                        }
                        return Ok(());
                    }
                }
                let committed = n.committed;
                if phase == NavigationPhase::Committed {
                    n.committed = true;
                }
                let object = n.object;
                if matches!(phase, NavigationPhase::Finished | NavigationPhase::Failed) {
                    w.navigations.remove(&id);
                    if phase == NavigationPhase::Finished {
                        let frames = w.shared.lock().unwrap().frames;
                        w.frames_at_finish = Some((frames, std::time::Instant::now()));
                    }
                    // Released below, after the delegate has seen it.
                    (object, committed, true)
                } else {
                    (object, committed, false)
                }
            };
            let (nav, committed, ended) = nav;
            let d = delegate(obj);
            let r = match phase {
                NavigationPhase::Started => objc::send_if_responds(
                    m,
                    d,
                    "webView:didStartProvisionalNavigation:",
                    &[obj, nav],
                ),
                NavigationPhase::Redirected => objc::send_if_responds(
                    m,
                    d,
                    "webView:didReceiveServerRedirectForProvisionalNavigation:",
                    &[obj, nav],
                ),
                NavigationPhase::Committed => {
                    objc::send_if_responds(m, d, "webView:didCommitNavigation:", &[obj, nav])
                }
                NavigationPhase::Finished => {
                    objc::send_if_responds(m, d, "webView:didFinishNavigation:", &[obj, nav])
                }
                NavigationPhase::Failed => {
                    let e = error.unwrap_or(WebError {
                        domain: None,
                        code: ERROR_UNKNOWN,
                        message: "The navigation failed".into(),
                    });
                    let err = nserror(m, &e)?;
                    let sel = if committed {
                        "webView:didFailNavigation:withError:"
                    } else {
                        "webView:didFailProvisionalNavigation:withError:"
                    };
                    objc::send_if_responds(m, d, sel, &[obj, nav, err])
                }
            };
            if ended {
                objc::release(m, nav)?;
            }
            r.map(|_| ())
        }
        WebEvent::ScriptResult { id, result } => {
            let block = w.lock().unwrap().scripts.remove(&id).unwrap_or(0);
            if block == 0 {
                return Ok(());
            }
            let (value, error) = match result {
                Ok(Some(json)) => (
                    foundation::json::object_from_text(m, &json)?.unwrap_or(0),
                    0,
                ),
                Ok(None) => (0, 0),
                Err(e) => {
                    let e = WebError {
                        domain: Some(ERROR_DOMAIN.into()),
                        code: ERROR_JAVASCRIPT_EXCEPTION,
                        message: e.message,
                    };
                    (0, nserror(m, &e)?)
                }
            };
            let r = crate::blocks::invoke(m, block, &[value, error]);
            crate::blocks::release(m, block)?;
            r
        }
        WebEvent::ScriptMessageWithReply { name, body, id } => {
            let Some((ucc, handler, message)) = script_message(m, obj, &name, &body)? else {
                if let Some(w) = web_view(obj) {
                    if let Some(p) = &w.lock().unwrap().page {
                        p.reply_to_script_message(id, Err(format!("No handler named {name}")));
                    }
                }
                return Ok(());
            };
            let reply = crate::blocks::host_block(reply_invoke(), &[obj, id]);
            objc::send(
                m,
                handler,
                "userContentController:didReceiveScriptMessage:replyHandler:",
                &[ucc, message, reply],
            )?;
            crate::blocks::release(m, reply)
        }
        WebEvent::ScriptMessage { name, body } => {
            let Some((ucc, handler, message)) = script_message(m, obj, &name, &body)? else {
                return Ok(());
            };
            objc::send(
                m,
                handler,
                "userContentController:didReceiveScriptMessage:",
                &[ucc, message],
            )?;
            Ok(())
        }
        WebEvent::SchemeRequest {
            id,
            url,
            method,
            headers,
        } => scheme_request(m, obj, id, &url, &method, &headers),
        WebEvent::ProcessTerminated => objc::send_if_responds(
            m,
            delegate(obj),
            "webViewWebContentProcessDidTerminate:",
            &[obj],
        )
        .map(|_| ()),
    }
}

/// Web view `obj`'s content controller, its handler named `name`, and a
/// `WKScriptMessage` for `body` (JSON) from the main frame; `None` when
/// the controller has no such handler.
fn script_message(
    m: &mut dyn Machine,
    obj: Id,
    name: &str,
    body: &str,
) -> Result<Option<(Id, Id, Id)>> {
    let config = props::get(obj, "configuration");
    let ucc = if config != 0 {
        props::get(config, "userContentController")
    } else {
        0
    };
    if ucc == 0 {
        return Ok(None);
    }
    let Some(handler) = content(ucc, |c| {
        c.handlers.iter().find(|h| h.0 == name).map(|h| h.1)
    }) else {
        return Ok(None);
    };
    let c = classes();
    let body = foundation::json::object_from_text(m, body)?.unwrap_or(0);
    let frame = objc::autorelease(objc::create_instance(c.frame_info));
    props::set_raw(frame, "mainFrame", 1);
    props::set_raw(frame, "webView", obj);
    let message = objc::autorelease(objc::create_instance(c.message));
    props::set_object(m, message, "body", body)?;
    props::set_object(m, message, "name", string(name))?;
    props::set_object(m, message, "frameInfo", frame)?;
    props::set_raw(message, "webView", obj);
    Ok(Some((ucc, handler, message)))
}

/// The invoke function of the reply blocks handed to a
/// `WKScriptMessageHandlerWithReply`: `(id reply, NSString *errorMessage)`.
/// The block captures the web view (unretained: a view that has gone has
/// no page to answer) and the message's id. The first call answers the
/// page; later ones are ignored, as in WebKit.
fn reply_invoke() -> u64 {
    crate::process_local! {
        static INVOKE: crate::process::Cell<u64> = const { crate::process::Cell::new(0) };
    }
    let f = INVOKE.with(|i| i.get());
    if f != 0 {
        return f;
    }
    let f = cerise_abi::register("WKScriptMessage reply handler", |m| {
        let (block, value, error) = (m.x(0), m.x(1), m.x(2));
        let (view, id) = (
            crate::blocks::captured(block, 0),
            crate::blocks::captured(block, 1),
        );
        if id == 0 {
            return Ok(());
        }
        // SAFETY: the id capture of a host block; clearing it marks the reply sent.
        unsafe { crate::mem::write(block + 40, 0u64) };
        let reply = match string_value(error) {
            Some(e) => Err(e),
            None if value == 0 => Ok(None),
            None => match arguments_json(value) {
                Some(json) => Ok(Some(json)),
                None => Err("The reply has no JavaScript form".to_string()),
            },
        };
        if let Some(w) = web_view(view) {
            if let Some(p) = &w.lock().unwrap().page {
                p.reply_to_script_message(id, reply);
            }
        }
        Ok(())
    });
    INVOKE.with(|i| i.set(f));
    f
}

// ---- Drawing ----------------------------------------------------------------------------

/// Appends the page's latest frame for web view `obj`, which is at `rect`
/// on screen, and keeps the page's size in step with the view's.
pub(crate) fn web_view_ops(
    obj: Id,
    rect: Rect,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    let Some(w) = web_view(obj) else {
        return;
    };
    let mut w = w.lock().unwrap();
    let scale = crate::env::device().scale;
    let size = (
        rect.width.max(1.0).round() as u32,
        rect.height.max(1.0).round() as u32,
        scale,
    );
    if size != w.size {
        w.size = size;
        if let Some(p) = &w.page {
            p.set_size(size.0, size.1, size.2);
        }
    }
    let Some(bitmap) = w.shared.lock().unwrap().frame.clone() else {
        return;
    };
    ops.push(DrawOp::Image {
        rect: Rect::new(
            rect.x,
            rect.y,
            bitmap.width as f64 / scale,
            bitmap.height as f64 / scale,
        ),
        bitmap,
        alpha,
        clip: Some(match clip {
            Some(c) => c.intersection(&rect).unwrap_or_default(),
            None => rect,
        }),
    });
}

/// Whether any web view is still loading, running a script, or has not
/// drawn since its last navigation finished (a page that drew everything
/// before it finished may not draw again, so that wait ends after a
/// second). Headless runs wait for this to clear before their last frame.
pub fn busy() -> bool {
    let views: Vec<_> = VIEWS.with(|v| v.lock().unwrap().values().cloned().collect());
    views.iter().any(|w| {
        let w = w.lock().unwrap();
        if w.page.is_none() {
            return false;
        }
        let s = w.shared.lock().unwrap();
        w.state.loading
            || !w.navigations.is_empty()
            || !w.scripts.is_empty()
            || !s.events.is_empty()
            || w.frames_at_finish.is_some_and(|(f, at)| {
                s.frames == 0 || (s.frames <= f && at.elapsed() < std::time::Duration::from_secs(1))
            })
    })
}

// ---- Setup ------------------------------------------------------------------------------

fn getter_alias(cls: Class, alias: &str, property: &'static str) {
    let f: HostFn = match property {
        "forMainFrameOnly" => |m| {
            let v = props::get(m.x(0), "forMainFrameOnly") != 0;
            ret_bool(m, v)
        },
        "mainFrame" => |m| {
            let v = props::get(m.x(0), "mainFrame") != 0;
            ret_bool(m, v)
        },
        "inspectable" => |m| {
            let v = props::get(m.x(0), "inspectable") != 0;
            ret_bool(m, v)
        },
        "javaScriptEnabled" => |m| {
            let v = props::get(m.x(0), "javaScriptEnabled") != 0;
            ret_bool(m, v)
        },
        "findInteractionEnabled" => |m| {
            let v = props::get(m.x(0), "findInteractionEnabled") != 0;
            ret_bool(m, v)
        },
        "fraudulentWebsiteWarningEnabled" => |m| {
            let v = props::get(m.x(0), "fraudulentWebsiteWarningEnabled") != 0;
            ret_bool(m, v)
        },
        _ => unreachable!("{property}"),
    };
    objc::add_method(cls, alias, f);
}

pub(crate) fn setup() {
    use objc::{add_method as im, define_class};
    let nsobject = foundation::nsobject();

    let preferences = define_class("WKPreferences", Some(nsobject), true);
    props::doubles(preferences, &[("minimumFontSize", 0.0)]);
    props::scalars(
        preferences,
        &[
            ("javaScriptCanOpenWindowsAutomatically", 0),
            ("javaScriptEnabled", 1),
            ("fraudulentWebsiteWarningEnabled", 1),
            ("tabFocusesLinks", 0),
            ("elementFullscreenEnabled", 0),
            ("textInteractionEnabled", 1),
        ],
    );
    getter_alias(preferences, "isJavaScriptEnabled", "javaScriptEnabled");
    getter_alias(
        preferences,
        "isFraudulentWebsiteWarningEnabled",
        "fraudulentWebsiteWarningEnabled",
    );
    im(preferences, "copyWithZone:", copy_with_zone);

    let script = define_class("WKUserScript", Some(nsobject), true);
    props::copies(script, &["source"]);
    props::scalars(script, &[("injectionTime", 0), ("forMainFrameOnly", 1)]);
    getter_alias(script, "isForMainFrameOnly", "forMainFrameOnly");
    im(
        script,
        "initWithSource:injectionTime:forMainFrameOnly:",
        user_script_init,
    );
    im(script, "copyWithZone:", |m| {
        let obj = objc::retain(m.x(0));
        ret(m, obj)
    });

    let content_class = define_class("WKUserContentController", Some(nsobject), true);
    for (sel, f) in [
        ("userScripts", content_user_scripts as HostFn),
        ("addUserScript:", content_add_user_script),
        ("removeAllUserScripts", content_remove_all_user_scripts),
        ("addScriptMessageHandler:name:", content_add_handler),
        ("removeScriptMessageHandlerForName:", content_remove_handler),
        (
            "removeAllScriptMessageHandlers",
            content_remove_all_handlers,
        ),
    ] {
        im(content_class, sel, f);
    }

    setup_data_store(nsobject);

    // Per-page preferences: desktop or mobile content, JavaScript, Lockdown
    // Mode and the HTTPS upgrade policy (WKContentModeRecommended and
    // WKWebpagePreferencesUpgradeToHTTPSPolicyKeepAsRequested by default).
    let page = define_class("WKWebpagePreferences", Some(nsobject), true);
    props::scalars(
        page,
        &[
            ("preferredContentMode", 0),
            ("allowsContentJavaScript", 1),
            ("isLockdownModeEnabled", 0),
            ("preferredHTTPSNavigationPolicy", 0),
        ],
    );
    im(page, "copyWithZone:", copy_with_zone);

    let configuration = define_class("WKWebViewConfiguration", Some(nsobject), true);
    props::objects(
        configuration,
        &[
            "preferences",
            "userContentController",
            "websiteDataStore",
            "processPool",
            "defaultWebpagePreferences",
        ],
    );
    props::copies(configuration, &["applicationNameForUserAgent"]);
    props::scalars(
        configuration,
        &[
            ("allowsInlineMediaPlayback", 0),
            ("allowsPictureInPictureMediaPlayback", 1),
            ("allowsAirPlayForMediaPlayback", 1),
            ("mediaTypesRequiringUserActionForPlayback", u64::MAX),
            ("suppressesIncrementalRendering", 0),
            ("ignoresViewportScaleLimits", 0),
            ("dataDetectorTypes", 0),
            ("limitsNavigationsToAppBoundDomains", 0),
            ("upgradeKnownHostsToHTTPS", 1),
        ],
    );
    im(configuration, "init", configuration_init);
    im(configuration, "copyWithZone:", copy_with_zone);
    // Custom URL scheme handlers, kept by scheme (lowercased, as WebKit
    // compares schemes). Setting one for a scheme WebKit handles itself
    // raises on iOS; here it is refused quietly.
    props::objects(configuration, &["urlSchemeHandlers"]);
    im(configuration, "setURLSchemeHandler:forURLScheme:", |m| {
        let (obj, handler, scheme) = (m.x(0), m.x(2), m.x(3));
        let scheme = string_value(scheme).unwrap_or_default().to_lowercase();
        if handles_scheme(&scheme) {
            return Ok(());
        }
        let mut dict = props::get(obj, "urlSchemeHandlers");
        if dict == 0 {
            let cls = objc::class_named("NSMutableDictionary").unwrap_or(0);
            dict = objc::send(m, cls, "dictionary", &[])?;
            props::set_object(m, obj, "urlSchemeHandlers", dict)?;
        }
        if handler == 0 {
            objc::send(m, dict, "removeObjectForKey:", &[string(&scheme)])?;
        } else {
            objc::send(m, dict, "setObject:forKey:", &[handler, string(&scheme)])?;
        }
        Ok(())
    });
    im(configuration, "urlSchemeHandlerForURLScheme:", |m| {
        let (obj, scheme) = (m.x(0), m.x(2));
        let scheme = string_value(scheme).unwrap_or_default().to_lowercase();
        let dict = props::get(obj, "urlSchemeHandlers");
        if dict == 0 {
            return ret(m, 0);
        }
        let h = objc::send(m, dict, "objectForKey:", &[string(&scheme)])?;
        ret(m, h)
    });

    let navigation = define_class("WKNavigation", Some(nsobject), true);

    // The `WKURLSchemeTask` a scheme handler answers.
    let scheme_task = define_class("_CeriseURLSchemeTask", Some(nsobject), true);
    props::objects(
        scheme_task,
        &["request", "_response", "_data", "_navigation"],
    );
    im(scheme_task, "didReceiveResponse:", |m| {
        let (task, r) = (m.x(0), m.x(2));
        props::set_object(m, task, "_response", r)
    });
    im(scheme_task, "didReceiveData:", scheme_task_data);
    im(scheme_task, "didFinish", scheme_task_finish);
    im(scheme_task, "didFailWithError:", scheme_task_fail);

    let frame_info = define_class("WKFrameInfo", Some(nsobject), true);
    props::objects(frame_info, &["request", "securityOrigin"]);
    props::scalars(frame_info, &[("mainFrame", 1), ("webView", 0)]);
    getter_alias(frame_info, "isMainFrame", "mainFrame");
    im(frame_info, "copyWithZone:", copy_with_zone);

    let message = define_class("WKScriptMessage", Some(nsobject), true);
    props::objects(message, &["body", "frameInfo", "world"]);
    props::copies(message, &["name"]);
    props::scalars(message, &[("webView", 0)]);

    let web_view_class = define_class("WKWebView", Some(view::view_class()), true);
    props::objects(
        web_view_class,
        &["configuration", "scrollView", "_underPageBackgroundColor"],
    );
    props::copies(
        web_view_class,
        &["customUserAgent", "interactionState", "mediaType"],
    );
    props::doubles(web_view_class, &[("pageZoom", 1.0)]);
    props::scalars(
        web_view_class,
        &[
            ("navigationDelegate", 0),
            ("UIDelegate", 0),
            ("allowsBackForwardNavigationGestures", 0),
            ("allowsLinkPreview", 1),
            ("inspectable", 0),
            ("findInteractionEnabled", 0),
        ],
    );
    getter_alias(web_view_class, "isInspectable", "inspectable");
    getter_alias(
        web_view_class,
        "isFindInteractionEnabled",
        "findInteractionEnabled",
    );
    // The colour behind the page when it is scrolled past its edges.
    // Resetting it to nil brings back the default, the page's own
    // background, which pages here leave as the system background.
    im(web_view_class, "underPageBackgroundColor", |m| {
        let v = match props::get(m.x(0), "_underPageBackgroundColor") {
            0 => {
                let cls = objc::class_named("UIColor").map_or(0, |c| c as Id);
                objc::send(m, cls, "systemBackgroundColor", &[])?
            }
            c => c,
        };
        m.set_x(0, v);
        Ok(())
    });
    im(web_view_class, "setUnderPageBackgroundColor:", |m| {
        let (obj, color) = (m.x(0), m.x(2));
        let copy = if color == 0 {
            0
        } else {
            objc::send(m, color, "copy", &[])?
        };
        props::set_object(m, obj, "_underPageBackgroundColor", copy)?;
        if copy != 0 {
            objc::release(m, copy)?;
        }
        Ok(())
    });
    // No page here declares a theme colour, and find-in-page has no
    // interaction object.
    im(web_view_class, "themeColor", |m| {
        m.set_x(0, 0);
        Ok(())
    });
    im(web_view_class, "findInteraction", |m| {
        m.set_x(0, 0);
        Ok(())
    });
    objc::add_class_method(web_view_class, "handlesURLScheme:", |m| {
        let scheme = string_value(m.x(2)).unwrap_or_default().to_lowercase();
        ret_bool(m, handles_scheme(&scheme))
    });
    for (sel, f) in [
        (
            "initWithFrame:configuration:",
            init_with_frame_configuration as HostFn,
        ),
        ("initWithFrame:", init_with_frame),
        ("initWithCoder:", init_with_coder),
        ("dealloc", dealloc),
        ("configuration", get_configuration),
        ("scrollView", scroll_view),
        ("loadRequest:", load_request),
        ("loadFileURL:allowingReadAccessToURL:", load_file_url),
        ("loadHTMLString:baseURL:", load_html),
        (
            "loadData:MIMEType:characterEncodingName:baseURL:",
            load_data,
        ),
        ("goBack", go_back),
        ("goForward", go_forward),
        ("reload", reload),
        ("reloadFromOrigin", reload),
        ("stopLoading", stop_loading),
        ("evaluateJavaScript:completionHandler:", evaluate),
        ("title", title),
        ("URL", url),
        ("isLoading", |m| {
            let v = state(m.x(0)).loading;
            ret_bool(m, v)
        }),
        ("loading", |m| {
            let v = state(m.x(0)).loading;
            ret_bool(m, v)
        }),
        ("estimatedProgress", |m| {
            let v = state(m.x(0)).progress;
            ret_f(m, v)
        }),
        ("canGoBack", |m| {
            let v = state(m.x(0)).can_go_back;
            ret_bool(m, v)
        }),
        ("canGoForward", |m| {
            let v = state(m.x(0)).can_go_forward;
            ret_bool(m, v)
        }),
        ("hasOnlySecureContent", |m| {
            let v = state(m.x(0)).secure;
            ret_bool(m, v)
        }),
        ("touchesBegan:withEvent:", |m| {
            forward_touches(m, WebTouchPhase::Down)
        }),
        ("touchesMoved:withEvent:", |m| {
            forward_touches(m, WebTouchPhase::Move)
        }),
        ("touchesEnded:withEvent:", |m| {
            forward_touches(m, WebTouchPhase::Up)
        }),
        ("touchesCancelled:withEvent:", |m| {
            forward_touches(m, WebTouchPhase::Cancel)
        }),
    ] {
        im(web_view_class, sel, f);
    }
    // Apps observe these with key-value observing, which boxes each value
    // by its getter's type.
    for (name, types) in [
        ("isLoading", "B16@0:8"),
        ("loading", "B16@0:8"),
        ("estimatedProgress", "d16@0:8"),
        ("canGoBack", "B16@0:8"),
        ("canGoForward", "B16@0:8"),
        ("hasOnlySecureContent", "B16@0:8"),
        ("title", "@16@0:8"),
        ("URL", "@16@0:8"),
    ] {
        objc::set_types(web_view_class, name, types);
    }

    CLASSES.with(|c| {
        c.set(Some(Classes {
            configuration,
            preferences,
            content: content_class,
            navigation,
            scheme_task,
            frame_info,
            message,
        }))
    });
    setup_content_worlds(nsobject);
    setup_rule_lists(nsobject);
    setup_snapshots(nsobject, web_view_class);
}

/// `WKSnapshotConfiguration` and `takeSnapshotWithConfiguration:
/// completionHandler:`: an image of what the page last drew, cut to the
/// configuration's rect (in the web view's points; empty for the whole
/// view) and scaled to its `snapshotWidth` if it has one.
fn setup_snapshots(nsobject: Class, web_view_class: Class) {
    use objc::{add_method as im, define_class};
    let config = define_class("WKSnapshotConfiguration", Some(nsobject), true);
    props::copies(config, &["snapshotWidth"]);
    props::scalars(config, &[("afterScreenUpdates", 1)]);
    props::doubles(
        config,
        &[
            ("_rectX", 0.0),
            ("_rectY", 0.0),
            ("_rectW", 0.0),
            ("_rectH", 0.0),
        ],
    );
    fn rect_of(config: Id) -> Rect {
        let f = |k| props::get_f64(config, k);
        Rect::new(f("_rectX"), f("_rectY"), f("_rectW"), f("_rectH"))
    }
    im(config, "rect", |m| {
        let r = rect_of(m.x(0));
        crate::uikit::ret_rect(m, r)
    });
    im(config, "setRect:", |m| {
        let (obj, r) = (m.x(0), rect_arg(m, 0));
        for (k, v) in [
            ("_rectX", r.x),
            ("_rectY", r.y),
            ("_rectW", r.width),
            ("_rectH", r.height),
        ] {
            props::set_raw(obj, k, v.to_bits());
        }
        Ok(())
    });
    im(config, "copyWithZone:", |m| {
        let obj = m.x(0);
        let cls = objc::isa(obj);
        let copy = objc::send(m, cls, "new", &[])?;
        props::copy_all(obj, copy);
        ret(m, copy)
    });

    im(
        web_view_class,
        "takeSnapshotWithConfiguration:completionHandler:",
        |m| {
            let (obj, config, handler) = (m.x(0), m.x(2), m.x(3));
            let bounds = view::view(obj, |d| d.frame);
            let scale = crate::env::device().scale;
            let frame =
                web_view(obj).and_then(|w| w.lock().unwrap().shared.lock().unwrap().frame.clone());
            let Some(frame) = frame else {
                let e = foundation::error::error(
                    m,
                    ERROR_DOMAIN,
                    1,
                    Some("The web view has not drawn yet"),
                )?;
                return reply_later(m, handler, [0, e]);
            };
            let mut rect = if config == 0 {
                Rect::default()
            } else {
                rect_of(config)
            };
            if rect.width <= 0.0 || rect.height <= 0.0 {
                rect = Rect::new(0.0, 0.0, bounds.width, bounds.height);
            }
            let bitmap = crop(&frame, rect, scale);
            let width = if config == 0 {
                None
            } else {
                foundation::value::number_value(props::get(config, "snapshotWidth"))
                    .map(|n| n.as_f64())
                    .filter(|w| *w > 0.0)
            };
            let image_scale = match width {
                Some(w) => bitmap.width as f64 / w,
                None => scale,
            };
            let img = crate::uikit::image::new_bitmap_image(Arc::new(bitmap), image_scale, None);
            let img = objc::autorelease(img);
            reply_later(m, handler, [img, 0])
        },
    );
}

/// A JavaScript argument's value as JSON: arrays and dictionaries as
/// themselves, and a lone string, number or null as the one-element
/// array's element.
fn arguments_json(value: Id) -> Option<String> {
    let wrapped = foundation::json::text_from_object(collections::array(&[value]))?;
    Some(wrapped[1..wrapped.len() - 1].to_owned())
}

/// The part of `frame` (drawn at `scale`) under `rect`, in points.
fn crop(frame: &Bitmap, rect: Rect, scale: f64) -> Bitmap {
    let (fw, fh) = (frame.width as i64, frame.height as i64);
    let x0 = ((rect.x * scale).round() as i64).clamp(0, fw);
    let y0 = ((rect.y * scale).round() as i64).clamp(0, fh);
    let x1 = (((rect.x + rect.width) * scale).round() as i64).clamp(x0, fw);
    let y1 = (((rect.y + rect.height) * scale).round() as i64).clamp(y0, fh);
    let (w, h) = ((x1 - x0) as u32, (y1 - y0) as u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in y0..y1 {
        let start = ((y * fw + x0) * 4) as usize;
        rgba.extend_from_slice(&frame.rgba[start..start + (w * 4) as usize]);
    }
    Bitmap {
        width: w,
        height: h,
        rgba,
    }
}

// ---- WKContentRuleListStore, WKContentRuleList ------------------------------

const ERROR_COMPILE_FAILED: i64 = 6;
const ERROR_LOOK_UP_FAILED: i64 = 7;
const ERROR_REMOVE_FAILED: i64 = 8;
const RULE_LIST_PREFIX: &str = "ContentRuleList-";

/// A rule list's file name: its identifier with every byte outside
/// letters, digits, `.`, `_` and `-` written as `%XX`.
fn rule_list_file(identifier: &str) -> String {
    let mut out = String::from(RULE_LIST_PREFIX);
    for b in identifier.bytes() {
        if b.is_ascii_alphanumeric() || b"._-".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn rule_list_identifier(file: &str) -> Option<String> {
    let rest = file.strip_prefix(RULE_LIST_PREFIX)?;
    let mut bytes = Vec::new();
    let mut it = rest.bytes();
    while let Some(b) = it.next() {
        if b == b'%' {
            let hex = [it.next()?, it.next()?];
            bytes.push(u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?);
        } else {
            bytes.push(b);
        }
    }
    String::from_utf8(bytes).ok()
}

/// Whether `source` is a list of rules, each with a trigger and an
/// action, as WebKit's content blocker format describes.
fn valid_rules(m: &mut dyn Machine, source: &str) -> Result<bool> {
    let Some(list) = foundation::json::object_from_text(m, source)? else {
        return Ok(false);
    };
    if !objc::is_kind_of(list, "NSArray") {
        return Ok(false);
    }
    for rule in collections::items(list) {
        if !objc::is_kind_of(rule, "NSDictionary") {
            return Ok(false);
        }
        for key in ["trigger", "action"] {
            let v = objc::send(m, rule, "objectForKey:", &[string(key)])?;
            if v == 0 || !objc::is_kind_of(v, "NSDictionary") {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn store_dir(store: Id) -> std::path::PathBuf {
    std::path::PathBuf::from(string_value(props::get(store, "_path")).unwrap_or_default())
}

fn new_rule_list(m: &mut dyn Machine, identifier: &str, source: &str) -> Result<Id> {
    let cls = objc::class_named("WKContentRuleList").unwrap_or(0);
    let list = objc::send(m, cls, "new", &[])?;
    props::set_object(m, list, "identifier", string(identifier))?;
    props::set_object(m, list, "_source", string(source))?;
    Ok(objc::autorelease(list))
}

/// Calls a completion handler on the main queue after the current work,
/// as WebKit does, keeping the block and its arguments alive until then.
fn reply_later<const N: usize>(m: &mut dyn Machine, handler: Id, args: [Id; N]) -> Result<()> {
    if handler == 0 {
        return Ok(());
    }
    let block = crate::blocks::copy(m, handler)?;
    for &a in &args {
        objc::retain(a);
    }
    let job: crate::dispatch::HostJob = Box::new(move |m| {
        let r = crate::blocks::invoke(m, block, &args);
        for a in args {
            objc::release(m, a)?;
        }
        objc::release(m, block)?;
        r
    });
    crate::dispatch::async_host(crate::dispatch::main_queue(), job)
}

fn store_error(m: &mut dyn Machine, code: i64, what: &str) -> Result<Id> {
    foundation::error::error(m, ERROR_DOMAIN, code, Some(what))
}

/// Content rule lists, kept as their JSON source in a folder: the app's
/// `Library/WebKit/ContentRuleLists` for the default store. Lists can be
/// added to a user content controller; the web engine does not apply
/// them yet.
fn setup_rule_lists(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let list = define_class("WKContentRuleList", Some(nsobject), true);
    props::copies(list, &["identifier"]);
    props::objects(list, &["_source"]);
    let store = define_class("WKContentRuleListStore", Some(nsobject), true);
    props::objects(store, &["_path"]);
    fn store_at(m: &mut dyn Machine, path: &str) -> Result<Id> {
        let cls = m.x(0);
        let s = objc::send(m, cls, "new", &[])?;
        props::set_object(m, s, "_path", string(path))?;
        Ok(objc::autorelease(s))
    }
    cm(store, "defaultStore", |m| {
        crate::process_local! {
            static DEFAULT: crate::process::Cell<Id> = crate::process::Cell::new(0);
        }
        let mut s = DEFAULT.with(|d| d.get());
        if s == 0 {
            let home = crate::libsystem::process::env_var("HOME").unwrap_or_else(|| "/".into());
            let path = format!(
                "{}/Library/WebKit/ContentRuleLists",
                home.trim_end_matches('/')
            );
            s = objc::retain(store_at(m, &path)?);
            DEFAULT.with(|d| d.set(s));
        }
        ret(m, s)
    });
    cm(store, "storeWithURL:", |m| {
        let path = foundation::url::file_path(m.x(2)).unwrap_or_default();
        let s = store_at(m, &path)?;
        ret(m, s)
    });
    for (sel, f) in [
        (
            "compileContentRuleListForIdentifier:encodedContentRuleList:completionHandler:",
            (|m: &mut dyn Machine| {
                let (obj, id, source, handler) = (m.x(0), m.x(2), m.x(3), m.x(4));
                let (id, source) = (string_value(id), string_value(source));
                let (Some(id), Some(source)) = (id, source) else {
                    let e = store_error(m, ERROR_COMPILE_FAILED, "Missing identifier or rules")?;
                    return reply_later(m, handler, [0, e]);
                };
                if !valid_rules(m, &source)? {
                    let e = store_error(m, ERROR_COMPILE_FAILED, "Rule list compilation failed")?;
                    return reply_later(m, handler, [0, e]);
                }
                let dir = store_dir(obj);
                let path = dir.join(rule_list_file(&id));
                let written =
                    std::fs::create_dir_all(crate::host::names::to_host(&dir)).and_then(|()| {
                        std::fs::write(crate::host::names::to_host(&path), source.as_bytes())
                    });
                if written.is_err() {
                    let e = store_error(m, ERROR_COMPILE_FAILED, "Could not store the rule list")?;
                    return reply_later(m, handler, [0, e]);
                }
                let list = new_rule_list(m, &id, &source)?;
                reply_later(m, handler, [list, 0])
            }) as HostFn,
        ),
        (
            "lookUpContentRuleListForIdentifier:completionHandler:",
            |m| {
                let (obj, id, handler) = (m.x(0), m.x(2), m.x(3));
                let id = string_value(id).unwrap_or_default();
                let path = store_dir(obj).join(rule_list_file(&id));
                match std::fs::read_to_string(crate::host::names::to_host(&path)) {
                    Ok(source) => {
                        let list = new_rule_list(m, &id, &source)?;
                        reply_later(m, handler, [list, 0])
                    }
                    Err(_) => {
                        let e = store_error(m, ERROR_LOOK_UP_FAILED, "Rule list lookup failed")?;
                        reply_later(m, handler, [0, e])
                    }
                }
            },
        ),
        (
            "removeContentRuleListForIdentifier:completionHandler:",
            |m| {
                let (obj, id, handler) = (m.x(0), m.x(2), m.x(3));
                let id = string_value(id).unwrap_or_default();
                let path = store_dir(obj).join(rule_list_file(&id));
                let error = match std::fs::remove_file(crate::host::names::to_host(&path)) {
                    Ok(()) => 0,
                    Err(_) => store_error(m, ERROR_REMOVE_FAILED, "Rule list removal failed")?,
                };
                reply_later(m, handler, [error])
            },
        ),
        ("getAvailableContentRuleListIdentifiers:", |m| {
            let (obj, handler) = (m.x(0), m.x(2));
            let dir = store_dir(obj);
            let mut ids: Vec<String> = std::fs::read_dir(crate::host::names::to_host(&dir))
                .map(|rd| {
                    rd.filter_map(|e| e.ok())
                        .filter_map(|e| rule_list_identifier(&e.file_name().to_string_lossy()))
                        .collect()
                })
                .unwrap_or_default();
            ids.sort();
            let strings: Vec<Id> = ids.iter().map(|s| string(s)).collect();
            let arr = collections::array(&strings);
            reply_later(m, handler, [arr])
        }),
    ] {
        im(store, sel, f);
    }

    let content = classes().content;
    props::objects(content, &["_ruleLists"]);
    fn set_lists(m: &mut dyn Machine, obj: Id, lists: &[Id]) -> Result<()> {
        let arr = collections::array(lists);
        props::set_object(m, obj, "_ruleLists", arr)
    }
    im(content, "addContentRuleList:", |m| {
        let (obj, list) = (m.x(0), m.x(2));
        let mut lists = collections::items(props::get(obj, "_ruleLists"));
        if list != 0 && !lists.contains(&list) {
            lists.push(list);
        }
        set_lists(m, obj, &lists)
    });
    im(content, "removeContentRuleList:", |m| {
        let (obj, list) = (m.x(0), m.x(2));
        let mut lists = collections::items(props::get(obj, "_ruleLists"));
        lists.retain(|&l| l != list);
        set_lists(m, obj, &lists)
    });
    im(content, "removeAllContentRuleLists", |m| {
        let obj = m.x(0);
        set_lists(m, obj, &[])
    });
}

// ---- WKWebsiteDataStore, WKHTTPCookieStore ------------------------------------

/// The data types `allWebsiteDataTypes` names.
const DATA_TYPES: &[&str] = &[
    "WKWebsiteDataTypeCookies",
    "WKWebsiteDataTypeDiskCache",
    "WKWebsiteDataTypeFetchCache",
    "WKWebsiteDataTypeIndexedDBDatabases",
    "WKWebsiteDataTypeLocalStorage",
    "WKWebsiteDataTypeMemoryCache",
    "WKWebsiteDataTypeSessionStorage",
    "WKWebsiteDataTypeWebSQLDatabases",
];

crate::process_local! {
    static DEFAULT_STORE: std::sync::Mutex<Id> = std::sync::Mutex::new(0);
}

fn new_store(m: &mut dyn Machine, cls: Class, persistent: bool, identifier: Id) -> Result<Id> {
    let store = objc::create_instance(cls);
    props::set_raw(store, "isPersistent", persistent as u64);
    if identifier != 0 {
        let id = objc::send(m, identifier, "copy", &[])?;
        props::set_raw(store, "identifier", id);
    }
    let cookie_cls = objc::class_named("WKHTTPCookieStore").unwrap_or(0);
    let cookies = objc::create_instance(cookie_cls);
    props::set_raw(store, "httpCookieStore", cookies);
    Ok(store)
}

fn shared_cookie_storage(m: &mut dyn Machine) -> Result<Id> {
    let cls = objc::class_named("NSHTTPCookieStorage").unwrap_or(0);
    objc::send(m, cls, "sharedHTTPCookieStorage", &[])
}

/// Calls `handler` with no arguments, if there is one.
fn complete(m: &mut dyn Machine, handler: Id) -> Result<()> {
    if handler != 0 {
        crate::blocks::invoke(m, handler, &[])?;
    }
    Ok(())
}

/// Website data stores. Pages keep their data in the engine pomme runs
/// them in; the store's cookie store shares the app's cookie storage, and
/// it lists no other data records.
/// `WKContentWorld`: one object per world, so that worlds compare by
/// identity as in WebKit. The page world and the default client world have
/// no name; named worlds are made once per name. The web engine runs every
/// world's scripts in the page's own world, so the world arguments of
/// `WKUserScript`, `WKUserContentController` and `WKWebView` are kept but
/// do not yet separate scripts.
fn setup_content_worlds(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let world = define_class("WKContentWorld", Some(nsobject), true);
    props::copies(world, &["name"]);
    fn named(m: &mut dyn Machine, key: &str, name: Option<&str>) -> Result<()> {
        crate::process_local! {
            static WORLDS: std::sync::Mutex<HashMap<String, Id>> =
                std::sync::Mutex::new(HashMap::new());
        }
        let cls = m.x(0);
        if let Some(w) = WORLDS.with(|t| t.lock().unwrap().get(key).copied()) {
            return ret(m, w);
        }
        let w = objc::create_instance(cls);
        if let Some(n) = name {
            props::set_object(m, w, "name", string(n))?;
        }
        WORLDS.with(|t| t.lock().unwrap().insert(key.to_string(), w));
        ret(m, w)
    }
    cm(world, "pageWorld", |m| named(m, "\0page", None));
    cm(world, "defaultClientWorld", |m| named(m, "\0client", None));
    cm(world, "worldWithName:", |m| {
        let name = string_value(m.x(2)).unwrap_or_default();
        named(m, &format!("name:{name}"), Some(&name))
    });

    let script = objc::class_named("WKUserScript").unwrap_or(0);
    im(
        script,
        "initWithSource:injectionTime:forMainFrameOnly:inContentWorld:",
        |m| {
            let world = m.x(5);
            let obj = m.x(0);
            props::set_object(m, obj, "_contentWorld", world)?;
            user_script_init(m)
        },
    );
    let content = classes().content;
    im(content, "addScriptMessageHandler:contentWorld:name:", |m| {
        let name = m.x(4);
        m.set_x(3, name);
        content_add_handler(m)
    });
    im(
        content,
        "addScriptMessageHandlerWithReply:contentWorld:name:",
        |m| {
            let (obj, handler, name) = (m.x(0), m.x(2), m.x(4));
            add_handler(m, obj, handler, name, true)
        },
    );
    im(
        content,
        "removeScriptMessageHandlerForName:contentWorld:",
        content_remove_handler,
    );
    im(
        content,
        "removeAllScriptMessageHandlersFromContentWorld:",
        content_remove_all_handlers,
    );
    if let Some(view) = objc::class_named("WKWebView") {
        im(
            view,
            "evaluateJavaScript:inFrame:inContentWorld:completionHandler:",
            |m| {
                let handler = m.x(5);
                m.set_x(3, handler);
                evaluate(m)
            },
        );
        // The body runs as an async function whose parameters are the
        // arguments' keys, as WebKit runs it, and the handler gets the
        // value its promise settles with.
        im(
            view,
            "callAsyncJavaScript:arguments:inFrame:inContentWorld:completionHandler:",
            |m| {
                let (obj, body, arguments, handler) = (m.x(0), m.x(2), m.x(3), m.x(6));
                let body = string_value(body).unwrap_or_default();
                let mut names = Vec::new();
                let mut values = Vec::new();
                if arguments != 0 {
                    for key in collections::items(objc::send(m, arguments, "allKeys", &[])?) {
                        let value = objc::send(m, arguments, "objectForKey:", &[key])?;
                        let (Some(name), Some(json)) = (string_value(key), arguments_json(value))
                        else {
                            let e = foundation::error::error(
                                m,
                                ERROR_DOMAIN,
                                ERROR_UNKNOWN,
                                Some("An argument has no JavaScript form"),
                            )?;
                            return reply_later(m, handler, [0, e]);
                        };
                        names.push(name);
                        values.push(json);
                    }
                }
                let body = format!(
                    "return await (async function({}) {{\n{body}\n}})({});",
                    names.join(", "),
                    values.join(", ")
                );
                run_script(m, obj, handler, |page| page.call_async_script(&body, None))
            },
        );
    }
}

fn setup_data_store(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cookies = define_class("WKHTTPCookieStore", Some(nsobject), true);
    props::scalars(cookies, &[("cookiePolicy", 0)]);
    for (sel, f) in [
        (
            "getAllCookies:",
            (|m: &mut dyn Machine| {
                let handler = m.x(2);
                let storage = shared_cookie_storage(m)?;
                let all = objc::send(m, storage, "cookies", &[])?;
                let all = if all == 0 {
                    foundation::array(&[])
                } else {
                    all
                };
                crate::blocks::invoke(m, handler, &[all])
            }) as HostFn,
        ),
        ("setCookie:completionHandler:", |m| {
            let (cookie, handler) = (m.x(2), m.x(3));
            let storage = shared_cookie_storage(m)?;
            objc::send(m, storage, "setCookie:", &[cookie])?;
            complete(m, handler)
        }),
        ("deleteCookie:completionHandler:", |m| {
            let (cookie, handler) = (m.x(2), m.x(3));
            let storage = shared_cookie_storage(m)?;
            objc::send(m, storage, "deleteCookie:", &[cookie])?;
            complete(m, handler)
        }),
        ("setCookiePolicy:completionHandler:", |m| {
            let (obj, policy, handler) = (m.x(0), m.x(2), m.x(3));
            props::set_raw(obj, "cookiePolicy", policy);
            complete(m, handler)
        }),
        ("getCookiePolicy:", |m| {
            let (obj, handler) = (m.x(0), m.x(2));
            let p = props::get(obj, "cookiePolicy");
            crate::blocks::invoke(m, handler, &[p])
        }),
        // Observers would hear of cookie changes made by pages, which the
        // app's cookie storage doesn't see.
        ("addObserver:", |_| Ok(())),
        ("removeObserver:", |_| Ok(())),
    ] {
        im(cookies, sel, f);
    }

    let store = define_class("WKWebsiteDataStore", Some(nsobject), true);
    props::scalars(store, &[("isPersistent", 1)]);
    props::objects(
        store,
        &["httpCookieStore", "identifier", "proxyConfigurations"],
    );
    for (sel, f) in [
        (
            "defaultDataStore",
            (|m: &mut dyn Machine| {
                let cls = m.x(0);
                let existing = DEFAULT_STORE.with(|s| *s.lock().unwrap());
                if existing != 0 {
                    return ret(m, existing);
                }
                let s = objc::make_immortal(new_store(m, cls, true, 0)?);
                DEFAULT_STORE.with(|d| *d.lock().unwrap() = s);
                ret(m, s)
            }) as HostFn,
        ),
        ("nonPersistentDataStore", |m| {
            let cls = m.x(0);
            let s = new_store(m, cls, false, 0)?;
            ret(m, objc::autorelease(s))
        }),
        ("dataStoreForIdentifier:", |m| {
            let (cls, id) = (m.x(0), m.x(2));
            let s = new_store(m, cls, true, id)?;
            ret(m, objc::autorelease(s))
        }),
        ("allWebsiteDataTypes", |m| {
            let types: Vec<Id> = DATA_TYPES.iter().map(|t| string(t)).collect();
            ret(m, foundation::set(&types))
        }),
        ("fetchAllDataStoreIdentifiers:", |m| {
            let handler = m.x(2);
            crate::blocks::invoke(m, handler, &[foundation::array(&[])])
        }),
        ("removeDataStoreForIdentifier:completionHandler:", |m| {
            // The handler takes an NSError; there is none.
            let handler = m.x(3);
            crate::blocks::invoke(m, handler, &[0])
        }),
    ] {
        cm(store, sel, f);
    }
    for (sel, f) in [
        (
            "fetchDataRecordsOfTypes:completionHandler:",
            (|m: &mut dyn Machine| {
                let handler = m.x(3);
                crate::blocks::invoke(m, handler, &[foundation::array(&[])])
            }) as HostFn,
        ),
        ("removeDataOfTypes:forDataRecords:completionHandler:", |m| {
            let handler = m.x(4);
            complete(m, handler)
        }),
        ("removeDataOfTypes:modifiedSince:completionHandler:", |m| {
            // The date is a pointer argument (an NSDate), so the handler
            // is the fourth.
            let handler = m.x(4);
            let types = m.x(2);
            let wanted: Vec<String> = foundation::collections::items(types)
                .into_iter()
                .filter_map(string_value)
                .collect();
            if wanted.iter().any(|t| t == "WKWebsiteDataTypeCookies") {
                let storage = shared_cookie_storage(m)?;
                let date = m.x(3);
                objc::send(m, storage, "removeCookiesSinceDate:", &[date])?;
            }
            complete(m, handler)
        }),
    ] {
        im(store, sel, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshots_crop_in_points() {
        // A 4x2-pixel frame at scale 2: pixel (x, y) holds x + 10 y.
        let frame = Bitmap {
            width: 4,
            height: 2,
            rgba: (0..8u8)
                .flat_map(|i| [i % 4 + 10 * (i / 4), 0, 0, 255])
                .collect(),
        };
        let b = crop(&frame, Rect::new(1.0, 0.0, 1.0, 1.0), 2.0);
        assert_eq!((b.width, b.height), (2, 2));
        let reds: Vec<u8> = b.rgba.chunks(4).map(|p| p[0]).collect();
        assert_eq!(reds, [2, 3, 12, 13]);
        // A rect past the frame is cut to it.
        let b = crop(&frame, Rect::new(1.0, 0.0, 9.0, 9.0), 2.0);
        assert_eq!((b.width, b.height), (2, 2));
    }

    #[test]
    fn rule_list_names_round_trip() {
        for id in ["blocker", "ads/strict list", "café"] {
            let file = rule_list_file(id);
            assert!(!file.contains('/') && !file.contains(' '));
            assert_eq!(rule_list_identifier(&file).as_deref(), Some(id));
        }
        assert_eq!(rule_list_identifier("other"), None);
    }
}
