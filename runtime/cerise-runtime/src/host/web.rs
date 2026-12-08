//! A web engine, for `WKWebView`.
//!
//! cerise implements WebKit's Objective-C API itself, from Apple's
//! documentation, and asks the host for an engine to load and draw pages.
//! pomme's Linux front end provides one backed by WPE WebKit; a browser host
//! could use an `<iframe>`. Hosts without one keep the default, [`NoWeb`],
//! and web views stay empty.
//!
//! A [`WebPage`]'s calls return at once; the engine works on threads of its
//! own and reports back through the [`WebEvents`] sink it was given, from
//! any thread.

use std::sync::Arc;

use crate::graphics::Bitmap;

/// What a new page needs to know.
#[derive(Debug, Clone, PartialEq)]
pub struct PageOptions {
    /// Size in points.
    pub width: u32,
    pub height: u32,
    /// Device pixels per point.
    pub scale: f64,
    pub user_agent: Option<String>,
    /// Whether the page has no default background (`isOpaque` is NO).
    pub transparent: bool,
    /// Whether the page's own scripts run (`allowsContentJavaScript`).
    /// Scripts the app evaluates always run.
    pub javascript_enabled: bool,
    /// A folder for cookies, storage and caches kept between runs; `None`
    /// keeps them in memory (`nonPersistentDataStore`).
    pub data_dir: Option<std::path::PathBuf>,
}

/// How far a navigation has got.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationPhase {
    Started,
    Redirected,
    Committed,
    Finished,
    Failed,
}

/// Why a navigation or script failed, as the app's `NSError` should say:
/// hosts translate their engine's errors into iOS's domains and codes
/// (`NSURLErrorDomain` and its codes for network failures).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebError {
    /// The `NSError` domain; `None` for `WKErrorDomain`.
    pub domain: Option<String>,
    pub code: i64,
    pub message: String,
}

/// What a page reports.
#[derive(Debug, Clone, PartialEq)]
pub enum WebEvent {
    /// The page drew a new frame, in device pixels.
    Frame(Arc<Bitmap>),
    /// The page's URL, title, progress or history changed.
    State {
        url: Option<String>,
        title: Option<String>,
        progress: f64,
        loading: bool,
        can_go_back: bool,
        can_go_forward: bool,
        secure: bool,
    },
    /// A navigation moved on. `id` is what the call that started it
    /// returned, or a new one for navigations the page started itself.
    Navigation {
        id: u64,
        phase: NavigationPhase,
        url: Option<String>,
        error: Option<WebError>,
    },
    /// A script from [`WebPage::evaluate_script`] finished: its result as
    /// JSON (`None` for `undefined`), or why it failed.
    ScriptResult {
        id: u64,
        result: Result<Option<String>, WebError>,
    },
    /// The page posted a message to a handler: the body as JSON.
    ScriptMessage { name: String, body: String },
    /// A message to a handler added with
    /// [`WebPage::add_message_handler_with_reply`]: the page waits for
    /// [`WebPage::reply_to_script_message`] with `id`.
    ScriptMessageWithReply { name: String, body: String, id: u64 },
    /// The engine's content process went away.
    ProcessTerminated,
    /// The page asked for a URL in a scheme handed to the app with
    /// [`WebPage::register_scheme`], for itself or for something in it.
    /// Answer with [`WebPage::finish_scheme_request`] or
    /// [`WebPage::fail_scheme_request`].
    SchemeRequest {
        id: u64,
        url: String,
        method: String,
        headers: Vec<(String, String)>,
    },
}

/// The app's answer to a [`WebEvent::SchemeRequest`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SchemeResponse {
    /// The HTTP status; 200 for a plain `NSURLResponse`.
    pub status: u16,
    pub mime_type: Option<String>,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// Where a page's events go. Called on the engine's threads.
pub type WebEvents = Arc<dyn Fn(WebEvent) + Send + Sync>;

/// One touch's change, for [`WebPage::touch`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebTouchPhase {
    Down,
    Move,
    Up,
    Cancel,
}

/// A page in the web engine. Dropping it closes the page; no event comes
/// for it afterwards.
pub trait WebPage: Send + Sync {
    /// Resizes the page, in points.
    fn set_size(&self, width: u32, height: u32, scale: f64);
    /// Each load returns the id its navigation events carry.
    fn load_url(&self, url: &str) -> u64;
    fn load_html(&self, html: &str, base_url: Option<&str>) -> u64;
    fn load_data(
        &self,
        data: &[u8],
        mime_type: &str,
        encoding: &str,
        base_url: Option<&str>,
    ) -> u64;
    fn reload(&self) -> u64;
    fn go_back(&self) -> u64;
    fn go_forward(&self) -> u64;
    fn stop(&self);
    /// Runs `script` in the main frame, in the named content world or the
    /// page's own. Returns the id of its [`WebEvent::ScriptResult`].
    fn evaluate_script(&self, script: &str, world: Option<&str>) -> u64;
    /// Runs `body` as the body of an async function and reports, as its
    /// [`WebEvent::ScriptResult`], the value the function's promise settles
    /// with, as `WKWebView.callAsyncJavaScript` does. An engine that can't
    /// wait for promises reports what the call itself returns.
    fn call_async_script(&self, body: &str, world: Option<&str>) -> u64 {
        self.evaluate_script(&format!("(async function() {{\n{body}\n}})()"), world)
    }
    fn add_user_script(&self, source: &str, at_document_end: bool, main_frame_only: bool);
    fn remove_all_user_scripts(&self);
    /// Makes `window.webkit.messageHandlers[name]` available to pages.
    fn add_message_handler(&self, name: &str);
    fn remove_message_handler(&self, name: &str);
    /// Like [`WebPage::add_message_handler`], but `postMessage` returns a
    /// promise for the app's reply, and messages come as
    /// [`WebEvent::ScriptMessageWithReply`]. An engine without replies
    /// adds a plain handler.
    fn add_message_handler_with_reply(&self, name: &str) {
        self.add_message_handler(name)
    }
    /// Settles the promise of message `id`: with a JSON value (`None` for
    /// undefined), or rejected with an error message.
    fn reply_to_script_message(&self, id: u64, reply: std::result::Result<Option<String>, String>) {
        let _ = (id, reply);
    }
    /// Input, in points from the page's top left.
    fn touch(&self, phase: WebTouchPhase, id: u32, x: f64, y: f64);
    fn scroll(&self, x: f64, y: f64, dx: f64, dy: f64);
    /// `keyval` is an XKB keysym.
    fn key(&self, keyval: u32, pressed: bool);
    fn insert_text(&self, text: &str);
    /// Hands every URL in `scheme` that the page loads to the app, as a
    /// [`WebEvent::SchemeRequest`], the way a `WKURLSchemeHandler` gets
    /// them: such pages load as from the network and so have history
    /// entries. Returns false for an engine that can't; cerise then loads
    /// the app's answer with [`WebPage::load_data`].
    fn register_scheme(&self, scheme: &str) -> bool {
        let _ = scheme;
        false
    }
    fn finish_scheme_request(&self, id: u64, response: SchemeResponse) {
        let _ = (id, response);
    }
    fn fail_scheme_request(&self, id: u64, error: WebError) {
        let _ = (id, error);
    }
}

/// A web engine.
pub trait Web: Send + Sync {
    /// Opens a page, or says why there is none.
    fn open(&self, options: &PageOptions, events: WebEvents) -> Result<Box<dyn WebPage>, String> {
        let _ = (options, events);
        Err("this host has no web engine".into())
    }
}

/// No web engine: web views stay empty.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoWeb;

impl Web for NoWeb {}
