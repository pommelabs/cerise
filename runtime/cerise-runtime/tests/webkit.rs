//! A `WKWebView` in an app, against a fake web engine: loads, navigation
//! delegate calls, script messages, script results and the frame the view
//! draws.

use std::sync::{Arc, Mutex};

use cerise_abi::{Machine, Result, Trap};
use cerise_runtime::env::{Control, Device, Environment, FrontEnd};
use cerise_runtime::graphics::{Bitmap, DrawOp, Frame};
use cerise_runtime::host::web::{
    NavigationPhase, PageOptions, SchemeResponse, Web, WebError, WebEvent, WebEvents, WebPage,
    WebTouchPhase,
};
use cerise_runtime::host::{self, Host};
use cerise_runtime::{exports, foundation, objc};

#[derive(Default)]
struct HostOnly {
    x: [u64; 31],
    d: [f64; 32],
    tail: Option<u64>,
}

impl Machine for HostOnly {
    fn x(&self, i: usize) -> u64 {
        self.x[i]
    }
    fn set_x(&mut self, i: usize, v: u64) {
        self.x[i] = v;
    }
    fn d(&self, i: usize) -> f64 {
        self.d[i]
    }
    fn set_d(&mut self, i: usize, v: f64) {
        self.d[i] = v;
    }
    fn sp(&self) -> u64 {
        0
    }
    fn call(&mut self, mut addr: u64, x: &[u64], d: &[f64]) -> Result<()> {
        self.x[..x.len()].copy_from_slice(x);
        self.d[..d.len()].copy_from_slice(d);
        loop {
            let (f, _) = cerise_abi::lookup(addr)
                .ok_or(Trap::Crash(format!("not a host function: {addr:#x}")))?;
            let saved = self.tail.take();
            f(self)?;
            match std::mem::replace(&mut self.tail, saved) {
                Some(next) => addr = next,
                None => return Ok(()),
            }
        }
    }
    fn tail_call(&mut self, addr: u64) {
        self.tail = Some(addr);
    }
}

/// What happened, in order.
static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn log(s: impl Into<String>) {
    LOG.lock().unwrap().push(s.into());
}

// ---- The fake engine -------------------------------------------------------

struct FakePage {
    events: WebEvents,
    next: Mutex<u64>,
    size: Mutex<(u32, u32, f64)>,
}

impl FakePage {
    fn id(&self) -> u64 {
        let mut n = self.next.lock().unwrap();
        *n += 1;
        *n
    }

    /// Plays a page load on another thread, as an engine would.
    fn play_load(&self, id: u64, url: &str) {
        let events = self.events.clone();
        let url = url.to_owned();
        let (w, h, scale) = *self.size.lock().unwrap();
        std::thread::spawn(move || {
            let nav = |phase| WebEvent::Navigation {
                id,
                phase,
                url: Some(url.clone()),
                error: None,
            };
            events(nav(NavigationPhase::Started));
            events(nav(NavigationPhase::Committed));
            let (pw, ph) = ((w as f64 * scale) as u32, (h as f64 * scale) as u32);
            events(WebEvent::Frame(Arc::new(Bitmap {
                width: pw,
                height: ph,
                rgba: [255, 0, 0, 255].repeat((pw * ph) as usize),
            })));
            events(WebEvent::State {
                url: Some(url.clone()),
                title: Some("Fake page".into()),
                progress: 1.0,
                loading: false,
                can_go_back: false,
                can_go_forward: false,
                secure: false,
            });
            events(WebEvent::ScriptMessage {
                name: "app".into(),
                body: r#"{"greeting":"hi","n":[1,2]}"#.into(),
            });
            events(WebEvent::ScriptMessageWithReply {
                name: "ask".into(),
                body: "21".into(),
                id: 7,
            });
            events(nav(NavigationPhase::Finished));
            events(WebEvent::Frame(Arc::new(Bitmap {
                width: pw,
                height: ph,
                rgba: [255, 0, 0, 255].repeat((pw * ph) as usize),
            })));
        });
    }
}

impl WebPage for FakePage {
    fn set_size(&self, width: u32, height: u32, scale: f64) {
        *self.size.lock().unwrap() = (width, height, scale);
    }
    fn load_url(&self, url: &str) -> u64 {
        let id = self.id();
        log(format!("load {url}"));
        // The engine asks the app for URLs in its schemes.
        if url.starts_with("page:") {
            let events = self.events.clone();
            let url = url.to_owned();
            std::thread::spawn(move || {
                events(WebEvent::SchemeRequest {
                    id: 1000 + id,
                    url,
                    method: "GET".into(),
                    headers: vec![("Accept".into(), "text/html".into())],
                })
            });
            return id;
        }
        // A host with nothing on https fails there.
        if url.contains("fail") || (url.starts_with("https:") && url.contains("nohttps")) {
            let events = self.events.clone();
            std::thread::spawn(move || {
                events(WebEvent::Navigation {
                    id,
                    phase: NavigationPhase::Started,
                    url: None,
                    error: None,
                });
                events(WebEvent::Navigation {
                    id,
                    phase: NavigationPhase::Failed,
                    url: None,
                    error: Some(WebError {
                        domain: Some("NSURLErrorDomain".into()),
                        code: -1003,
                        message: "A server with the specified hostname could not be found.".into(),
                    }),
                });
            });
        } else {
            self.play_load(id, url);
        }
        id
    }
    fn load_html(&self, html: &str, base_url: Option<&str>) -> u64 {
        log(format!("html {} {}", html.len(), base_url.unwrap_or("-")));
        let id = self.id();
        self.play_load(id, base_url.unwrap_or("about:blank"));
        id
    }
    fn load_data(&self, data: &[u8], mime: &str, encoding: &str, base_url: Option<&str>) -> u64 {
        log(format!(
            "data {} {mime} {encoding} {}",
            String::from_utf8_lossy(data),
            base_url.unwrap_or("-")
        ));
        let id = self.id();
        self.play_load(id, base_url.unwrap_or("about:blank"));
        id
    }
    fn reload(&self) -> u64 {
        self.id()
    }
    fn go_back(&self) -> u64 {
        self.id()
    }
    fn go_forward(&self) -> u64 {
        self.id()
    }
    fn stop(&self) {}
    fn evaluate_script(&self, script: &str, _: Option<&str>) -> u64 {
        let id = self.id();
        let events = self.events.clone();
        let result = if script == "6 * 7" {
            Ok(Some("42".to_owned()))
        } else {
            Err(WebError {
                domain: None,
                code: 1,
                message: "ReferenceError".into(),
            })
        };
        std::thread::spawn(move || events(WebEvent::ScriptResult { id, result }));
        id
    }
    // The engine waits for the promise: a body that awaits `7 * n` with
    // `n` 6 settles with 42.
    fn call_async_script(&self, body: &str, _: Option<&str>) -> u64 {
        log(format!("async {body}"));
        let id = self.id();
        let events = self.events.clone();
        let result = Ok(Some("42".to_owned()));
        std::thread::spawn(move || events(WebEvent::ScriptResult { id, result }));
        id
    }
    fn add_user_script(&self, source: &str, at_document_end: bool, main_frame_only: bool) {
        log(format!(
            "user script {source} {at_document_end} {main_frame_only}"
        ));
    }
    fn remove_all_user_scripts(&self) {}
    fn add_message_handler(&self, name: &str) {
        log(format!("handler {name}"));
    }
    fn remove_message_handler(&self, _: &str) {}
    fn add_message_handler_with_reply(&self, name: &str) {
        log(format!("reply handler {name}"));
    }
    fn reply_to_script_message(&self, id: u64, reply: std::result::Result<Option<String>, String>) {
        log(format!("reply {id} {reply:?}"));
    }
    fn touch(&self, _: WebTouchPhase, _: u32, _: f64, _: f64) {}
    fn scroll(&self, _: f64, _: f64, _: f64, _: f64) {}
    fn key(&self, _: u32, _: bool) {}
    fn insert_text(&self, _: &str) {}
    fn register_scheme(&self, scheme: &str) -> bool {
        log(format!("scheme {scheme}"));
        scheme == "page"
    }
    fn finish_scheme_request(&self, id: u64, r: SchemeResponse) {
        log(format!(
            "answer {id} {} {} {:?} {}",
            r.status,
            r.mime_type.as_deref().unwrap_or("-"),
            r.headers,
            String::from_utf8_lossy(&r.body)
        ));
        self.play_load(id - 1000, "page://local/home");
    }
    fn fail_scheme_request(&self, id: u64, e: WebError) {
        log(format!(
            "refused {id} {} {} {}",
            e.domain.as_deref().unwrap_or("-"),
            e.code,
            e.message
        ));
    }
}

struct FakeWeb;

impl Web for FakeWeb {
    fn open(
        &self,
        options: &PageOptions,
        events: WebEvents,
    ) -> std::result::Result<Box<dyn WebPage>, String> {
        log(format!(
            "open {}x{}@{} {}",
            options.width,
            options.height,
            options.scale,
            options.user_agent.as_deref().unwrap_or("")
        ));
        Ok(Box::new(FakePage {
            events,
            next: Mutex::new(0),
            size: Mutex::new((options.width, options.height, options.scale)),
        }))
    }
}

struct FakeHost;

impl Host for FakeHost {
    fn web(&self) -> &dyn Web {
        &FakeWeb
    }
}

// ---- The app ----------------------------------------------------------------

/// Stops once a frame shows the page and the script result is in.
struct Capture(Arc<Mutex<Vec<Frame>>>);

impl FrontEnd for Capture {
    fn frame(&mut self, frame: &Frame) -> Control {
        let mut frames = self.0.lock().unwrap();
        frames.push(frame.clone());
        let drew = frame
            .ops
            .iter()
            .any(|op| matches!(op, DrawOp::Image { .. }));
        let done = LOG.lock().unwrap().iter().any(|l| l.starts_with("script"))
            && LOG.lock().unwrap().iter().any(|l| l.starts_with("didFail"));
        if (drew && done && !cerise_runtime::webkit::busy()) || frames.len() > 600 {
            Control::Exit(0)
        } else {
            Control::Continue
        }
    }
}

fn call(m: &mut dyn Machine, symbol: &str, x: &[u64]) -> Result<u64> {
    let addr = exports::lookup(symbol).unwrap().address();
    m.call(addr, x, &[])?;
    Ok(m.x(0))
}

fn class(name: &str) -> u64 {
    objc::class_named(name).unwrap()
}

fn did_finish_launching(m: &mut dyn Machine) -> Result<()> {
    m.set_x(0, 1);
    Ok(())
}

fn configuration_for_session(m: &mut dyn Machine) -> Result<()> {
    let session = m.x(3);
    let role = objc::send(m, session, "role", &[])?;
    let name = foundation::string("Default Configuration");
    let config = objc::send(
        m,
        class("UISceneConfiguration"),
        "configurationWithName:sessionRole:",
        &[name, role],
    )?;
    m.set_x(0, config);
    Ok(())
}

fn will_connect(m: &mut dyn Machine) -> Result<()> {
    let scene = m.x(2);
    let window = objc::send(m, class("UIWindow"), "alloc", &[])?;
    let window = objc::send(m, window, "initWithWindowScene:", &[scene])?;
    let vc = objc::send(m, class("ViewController"), "new", &[])?;
    objc::send(m, window, "setRootViewController:", &[vc])?;
    objc::send(m, window, "makeKeyAndVisible", &[])?;
    Ok(())
}

/// A global block whose invoke function is `f`.
fn global_block(f: cerise_abi::HostFn) -> u64 {
    let isa = exports::lookup("__NSConcreteGlobalBlock")
        .unwrap()
        .address();
    let descriptor: &'static [u64; 2] = Box::leak(Box::new([0, 32]));
    let block: &'static [u64; 4] = Box::leak(Box::new([
        isa,
        1 << 28,
        cerise_abi::register("test script completion", f),
        descriptor.as_ptr() as u64,
    ]));
    block.as_ptr() as u64
}

fn script_done(m: &mut dyn Machine) -> Result<()> {
    let (value, error) = (m.x(1), m.x(2));
    let n = objc::send(m, value, "integerValue", &[])?;
    log(format!("script {n} error {}", error != 0));
    Ok(())
}

fn view_did_load(m: &mut dyn Machine) -> Result<()> {
    let this = m.x(0);
    objc::send_super(m, this, class("UIViewController"), "viewDidLoad", &[], &[])?;
    let root = objc::send(m, this, "view", &[])?;

    let config = objc::send(m, class("WKWebViewConfiguration"), "new", &[])?;
    let ucc = objc::send(m, config, "userContentController", &[])?;
    let handler = objc::send(m, class("Handler"), "new", &[])?;
    objc::send(
        m,
        ucc,
        "addScriptMessageHandler:name:",
        &[handler, foundation::string("app")],
    )?;
    let world = objc::send(m, class("WKContentWorld"), "pageWorld", &[])?;
    objc::send(
        m,
        ucc,
        "addScriptMessageHandlerWithReply:contentWorld:name:",
        &[handler, world, foundation::string("ask")],
    )?;
    let script = objc::send(m, class("WKUserScript"), "alloc", &[])?;
    let script = objc::send(
        m,
        script,
        "initWithSource:injectionTime:forMainFrameOnly:",
        &[foundation::string("window.x = 1"), 1, 1],
    )?;
    objc::send(m, ucc, "addUserScript:", &[script])?;

    let web = objc::send(m, class("WKWebView"), "alloc", &[])?;
    let web = objc::send_f(
        m,
        web,
        "initWithFrame:configuration:",
        &[config],
        &[0.0, 100.0, 200.0, 300.0],
    )?;
    objc::send(m, web, "setNavigationDelegate:", &[this])?;
    objc::send(m, root, "addSubview:", &[web])?;
    // The view keeps a copy of its configuration: giving the one passed in
    // a new content controller afterwards leaves the view's alone.
    let fresh = objc::send(m, class("WKUserContentController"), "new", &[])?;
    objc::send(m, config, "setUserContentController:", &[fresh])?;
    let own = objc::send(m, web, "configuration", &[])?;
    let own_ucc = objc::send(m, own, "userContentController", &[])?;
    log(format!("own controller {}", own_ucc == ucc));
    let base = foundation::url::url("https://example.com/");
    let nav = objc::send(
        m,
        web,
        "loadHTMLString:baseURL:",
        &[foundation::string("<p>hi</p>"), base],
    )?;
    assert_ne!(nav, 0, "loads return a WKNavigation");

    let block = global_block(script_done);
    objc::send(
        m,
        web,
        "evaluateJavaScript:completionHandler:",
        &[foundation::string("6 * 7"), block],
    )?;
    let arguments = objc::send(m, class("NSMutableDictionary"), "new", &[])?;
    let six = objc::send(m, class("NSNumber"), "numberWithInteger:", &[6])?;
    objc::send(
        m,
        arguments,
        "setObject:forKey:",
        &[six, foundation::string("n")],
    )?;
    objc::send(
        m,
        web,
        "callAsyncJavaScript:arguments:inFrame:inContentWorld:completionHandler:",
        &[
            foundation::string("return await Promise.resolve(7 * n)"),
            arguments,
            0,
            0,
            global_block(script_done),
        ],
    )?;

    // A second view whose load fails.
    let failing = objc::send(m, class("WKWebView"), "alloc", &[])?;
    let failing = objc::send_f(m, failing, "initWithFrame:", &[], &[0.0, 0.0, 10.0, 10.0])?;
    objc::send(m, failing, "setNavigationDelegate:", &[this])?;
    let req = objc::send(
        m,
        class("NSURLRequest"),
        "requestWithURL:",
        &[foundation::url::url("https://fail.invalid/")],
    )?;
    objc::send(m, failing, "loadRequest:", &[req])?;
    objc::send(m, root, "addSubview:", &[failing])?;

    // Two that load http URLs with automaticFallbackToHTTP: upgraded to
    // https, and back to http where https fails.
    let config = objc::send(m, class("WKWebViewConfiguration"), "new", &[])?;
    let prefs = objc::send(m, config, "defaultWebpagePreferences", &[])?;
    objc::send(m, prefs, "setPreferredHTTPSNavigationPolicy:", &[1])?;
    for target in ["http://upgrade.example/", "http://nohttps.example/"] {
        let v = objc::send(m, class("WKWebView"), "alloc", &[])?;
        let v = objc::send_f(
            m,
            v,
            "initWithFrame:configuration:",
            &[config],
            &[0.0, 0.0, 10.0, 10.0],
        )?;
        let req = objc::send(
            m,
            class("NSURLRequest"),
            "requestWithURL:",
            &[foundation::url::url(target)],
        )?;
        assert_ne!(objc::send(m, v, "loadRequest:", &[req])?, 0);
        objc::send(m, root, "addSubview:", &[v])?;
    }

    // A third whose page comes from the app's handler for `app:` URLs.
    let config = objc::send(m, class("WKWebViewConfiguration"), "new", &[])?;
    let schemes = objc::send(m, class("SchemeHandler"), "new", &[])?;
    objc::send(
        m,
        config,
        "setURLSchemeHandler:forURLScheme:",
        &[schemes, foundation::string("app")],
    )?;
    let own = objc::send(m, class("WKWebView"), "alloc", &[])?;
    let own = objc::send_f(
        m,
        own,
        "initWithFrame:configuration:",
        &[config],
        &[0.0, 0.0, 10.0, 10.0],
    )?;
    let req = objc::send(
        m,
        class("NSURLRequest"),
        "requestWithURL:",
        &[foundation::url::url("app://local/home")],
    )?;
    let nav = objc::send(m, own, "loadRequest:", &[req])?;
    assert_ne!(nav, 0, "a handled load returns a WKNavigation");
    objc::send(m, root, "addSubview:", &[own])?;

    // A fourth whose `page:` URLs the engine asks the app for itself.
    let config = objc::send(m, class("WKWebViewConfiguration"), "new", &[])?;
    objc::send(
        m,
        config,
        "setURLSchemeHandler:forURLScheme:",
        &[schemes, foundation::string("page")],
    )?;
    let engine = objc::send(m, class("WKWebView"), "alloc", &[])?;
    let engine = objc::send_f(
        m,
        engine,
        "initWithFrame:configuration:",
        &[config],
        &[0.0, 0.0, 10.0, 10.0],
    )?;
    for url in ["page://local/home", "page://local/missing"] {
        let req = objc::send(
            m,
            class("NSURLRequest"),
            "requestWithURL:",
            &[foundation::url::url(url)],
        )?;
        assert_ne!(objc::send(m, engine, "loadRequest:", &[req])?, 0);
    }
    objc::send(m, root, "addSubview:", &[engine])?;
    Ok(())
}

/// `webView:startURLSchemeTask:`: answers with a small page.
fn start_scheme_task(m: &mut dyn Machine) -> Result<()> {
    let task = m.x(3);
    let request = objc::send(m, task, "request", &[])?;
    let url = objc::send(m, request, "URL", &[])?;
    let method = objc::send(m, request, "HTTPMethod", &[])?;
    let accept = objc::send(
        m,
        request,
        "valueForHTTPHeaderField:",
        &[foundation::string("Accept")],
    )?;
    let abs = objc::send(m, url, "absoluteString", &[])?;
    let path = foundation::string_value(abs).unwrap_or_default();
    log(format!(
        "task {} {path} {}",
        foundation::string_value(method).unwrap_or_default(),
        foundation::string_value(accept).unwrap_or_else(|| "-".into())
    ));
    if path.ends_with("/missing") {
        let error = objc::send(
            m,
            class("NSError"),
            "errorWithDomain:code:userInfo:",
            &[foundation::string("NSURLErrorDomain"), -1100i64 as u64, 0],
        )?;
        objc::send(m, task, "didFailWithError:", &[error])?;
        return Ok(());
    }
    let response = objc::send(m, class("NSURLResponse"), "alloc", &[])?;
    let response = objc::send(
        m,
        response,
        "initWithURL:MIMEType:expectedContentLength:textEncodingName:",
        &[
            url,
            foundation::string("text/html"),
            u64::MAX,
            foundation::string("utf-8"),
        ],
    )?;
    objc::send(m, task, "didReceiveResponse:", &[response])?;
    for part in ["<p>", "app</p>"] {
        let data = foundation::data::data(part.as_bytes());
        objc::send(m, task, "didReceiveData:", &[data])?;
    }
    objc::send(m, task, "didFinish", &[])?;
    // Answers after the task finished are ignored.
    objc::send(m, task, "didFinish", &[])?;
    Ok(())
}

fn nav_logger(name: &'static str) -> cerise_abi::HostFn {
    match name {
        "didStart" => |m| {
            let _ = m;
            log("didStart");
            Ok(())
        },
        "didCommit" => |_| {
            log("didCommit");
            Ok(())
        },
        "didFinish" => |m| {
            let web = m.x(2);
            let title = objc::send(m, web, "title", &[])?;
            log(format!(
                "didFinish {}",
                foundation::string_value(title).unwrap_or_default()
            ));
            Ok(())
        },
        _ => |m| {
            let err = m.x(4);
            let code = objc::send(m, err, "code", &[])? as i64;
            log(format!("didFail {code}"));
            Ok(())
        },
    }
}

/// Answers "ask" with twice the number it is sent, by calling the reply
/// block twice: only the first answer counts.
fn did_receive_message_with_reply(m: &mut dyn Machine) -> Result<()> {
    let (message, reply) = (m.x(3), m.x(4));
    let body = objc::send(m, message, "body", &[])?;
    let n = objc::send(m, body, "integerValue", &[])?;
    let answer = objc::send(m, class("NSNumber"), "numberWithInteger:", &[n * 2])?;
    // SAFETY: a block's invoke function is its third word.
    let invoke: u64 = unsafe { *((reply + 16) as *const u64) };
    m.call(invoke, &[reply, answer, 0], &[])?;
    m.call(invoke, &[reply, answer, 0], &[])
}

fn did_receive_message(m: &mut dyn Machine) -> Result<()> {
    let message = m.x(3);
    let name = objc::send(m, message, "name", &[])?;
    let body = objc::send(m, message, "body", &[])?;
    let greeting = objc::send(m, body, "objectForKey:", &[foundation::string("greeting")])?;
    log(format!(
        "message {} {}",
        foundation::string_value(name).unwrap_or_default(),
        foundation::string_value(greeting).unwrap_or_default()
    ));
    Ok(())
}

const INFO: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
  <key>CFBundleIdentifier</key><string>com.example.web</string>
  <key>UIApplicationSceneManifest</key><dict>
    <key>UIApplicationSupportsMultipleScenes</key><false/>
    <key>UISceneConfigurations</key><dict>
      <key>UIWindowSceneSessionRoleApplication</key><array><dict>
        <key>UISceneConfigurationName</key><string>Default Configuration</string>
        <key>UISceneDelegateClassName</key><string>SceneDelegate</string>
      </dict></array>
    </dict>
  </dict>
</dict></plist>"#;

#[test]
fn a_web_view_loads_draws_and_talks_to_the_app() {
    host::install(Arc::new(FakeHost));
    let frames = Arc::new(Mutex::new(Vec::new()));
    cerise_runtime::system::install(std::sync::Arc::new(PommeSystem));
    cerise_runtime::start(Environment::with_front_end(
        Device {
            name: "Test".into(),
            width: 402.0,
            height: 874.0,
            scale: 3.0,
            safe_area: [62.0, 0.0, 34.0, 0.0],
        },
        plist::from_bytes(INFO).unwrap(),
        "/nonexistent".into(),
        Box::new(Capture(frames.clone())),
    ));
    let responder = class("UIResponder");
    let app_delegate = objc::define_class("AppDelegate", Some(responder), false);
    objc::add_method(
        app_delegate,
        "application:didFinishLaunchingWithOptions:",
        did_finish_launching,
    );
    objc::add_method(
        app_delegate,
        "application:configurationForConnectingSceneSession:options:",
        configuration_for_session,
    );
    let scene_delegate = objc::define_class("SceneDelegate", Some(responder), false);
    objc::add_method(
        scene_delegate,
        "scene:willConnectToSession:options:",
        will_connect,
    );
    let vc = objc::define_class(
        "ViewController",
        objc::class_named("UIViewController"),
        false,
    );
    objc::add_method(vc, "viewDidLoad", view_did_load);
    for (sel, name) in [
        ("webView:didStartProvisionalNavigation:", "didStart"),
        ("webView:didCommitNavigation:", "didCommit"),
        ("webView:didFinishNavigation:", "didFinish"),
        ("webView:didFailProvisionalNavigation:withError:", "didFail"),
    ] {
        objc::add_method(vc, sel, nav_logger(name));
    }
    let handler = objc::define_class("Handler", objc::class_named("NSObject"), false);
    objc::add_method(
        handler,
        "userContentController:didReceiveScriptMessage:",
        did_receive_message,
    );
    objc::add_method(
        handler,
        "userContentController:didReceiveScriptMessage:replyHandler:",
        did_receive_message_with_reply,
    );

    let schemes = objc::define_class("SchemeHandler", objc::class_named("NSObject"), false);
    objc::add_method(schemes, "webView:startURLSchemeTask:", start_scheme_task);

    let mut m = HostOnly::default();
    let name = foundation::string("AppDelegate");
    let result = call(&mut m, "_UIApplicationMain", &[0, 0, 0, name]);
    assert_eq!(result, Err(Trap::Exit(0)));

    let log = LOG.lock().unwrap().clone();
    let has = |s: &str| log.iter().any(|l| l == s);
    assert!(
        log.iter()
            .any(|l| l.starts_with("open 200x300@3 Mozilla/5.0 (iPhone;")
                && l.ends_with("Mobile/15E148")),
        "{log:?}"
    );
    assert!(has("handler app"), "{log:?}");
    assert!(has("user script window.x = 1 true true"), "{log:?}");
    assert!(has("html 9 https://example.com/"), "{log:?}");
    assert!(has("didStart"), "{log:?}");
    assert!(has("didCommit"), "{log:?}");
    assert!(has("didFinish Fake page"), "{log:?}");
    assert!(has("message app hi"), "{log:?}");
    assert!(has("script 42 error false"), "{log:?}");
    assert!(has("own controller true"), "{log:?}");
    assert!(has("reply handler ask"), "{log:?}");
    // Answered once though the handler replied twice. (The other fake
    // pages send "ask" too, and their views have no such handler.)
    assert_eq!(
        log.iter()
            .filter(|l| *l == "reply 7 Ok(Some(\"42\"))")
            .count(),
        1,
        "{log:?}"
    );
    assert!(
        has("async return await (async function(n) {\nreturn await Promise.resolve(7 * n)\n})(6);"),
        "{log:?}"
    );
    assert_eq!(
        log.iter().filter(|l| *l == "script 42 error false").count(),
        2,
        "{log:?}"
    );
    assert!(has("didFail -1003"), "{log:?}");
    assert!(
        has("data <p>app</p> text/html utf-8 app://local/home"),
        "{log:?}"
    );
    assert!(!log.iter().any(|l| l == "load app://local/home"), "{log:?}");
    // An engine that takes the app's scheme loads its URLs itself, asks
    // the app for them with the request's method and headers, and gets
    // the answer back; a failed task fails the engine's request.
    assert!(has("scheme app"), "{log:?}");
    assert!(has("scheme page"), "{log:?}");
    assert!(has("load page://local/home"), "{log:?}");
    assert!(has("task GET page://local/home text/html"), "{log:?}");
    assert!(
        log.iter().any(|l| l.starts_with("answer ")
            && l.ends_with(" 200 text/html; charset=utf-8 [] <p>app</p>")),
        "{log:?}"
    );
    assert!(has("task GET page://local/missing text/html"), "{log:?}");
    assert!(
        log.iter()
            .any(|l| l.starts_with("refused ") && l.contains(" NSURLErrorDomain -1100 ")),
        "{log:?}"
    );
    assert!(has("load https://upgrade.example/"), "{log:?}");
    assert!(!has("load http://upgrade.example/"), "{log:?}");
    let https = log
        .iter()
        .position(|l| l == "load https://nohttps.example/");
    let http = log.iter().position(|l| l == "load http://nohttps.example/");
    assert!(
        https.is_some() && http > https,
        "falls back to http: {log:?}"
    );
    assert_eq!(
        log.iter().filter(|l| l.starts_with("data ")).count(),
        1,
        "{log:?}"
    );
    let commit = log.iter().position(|l| l == "didCommit").unwrap();
    let finish = log.iter().position(|l| l.starts_with("didFinish")).unwrap();
    assert!(commit < finish, "{log:?}");

    let frames = frames.lock().unwrap();
    let last = frames.last().unwrap();
    let image = last
        .ops
        .iter()
        .find_map(|op| match op {
            DrawOp::Image { rect, bitmap, .. } => Some((*rect, bitmap.clone())),
            _ => None,
        })
        .expect("the web view draws its page");
    assert_eq!(
        (image.0.x, image.0.y, image.0.width, image.0.height),
        (0.0, 100.0, 200.0, 300.0)
    );
    assert_eq!((image.1.width, image.1.height), (600, 900));
    let root = &last.windows[0].subviews[0];
    assert_eq!(root.subviews[0].class, "WKWebView");
}

/// The OS's fonts and symbols, from Pomme.
struct PommeSystem;

impl cerise_runtime::system::System for PommeSystem {
    fn read(&self, path: &str) -> Option<&'static [u8]> {
        pomme_system::System::default().read(path)
    }
    fn list(&self, dir: &str) -> Vec<String> {
        pomme_system::System::default().list(dir)
    }
}
