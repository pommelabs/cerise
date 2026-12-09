//! What the host (pomme) tells the runtime about the device and the app, and
//! how the runtime hands frames back to it.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::graphics::Frame;

/// The device the app runs on. Lengths are in points.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Device {
    pub name: String,
    pub width: f64,
    pub height: f64,
    pub scale: f64,
    /// Safe area insets in portrait: top, left, bottom, right.
    pub safe_area: [f64; 4],
}

/// What the front end wants after seeing a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    /// Keep running.
    Continue,
    /// Stop the app with this status.
    Exit(i32),
}

/// Where a finger is in its touch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchPhase {
    Began,
    Moved,
    Ended,
    Cancelled,
}

/// One finger's change, in screen points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Touch {
    /// Stays the same from a finger's `Began` to its `Ended` or `Cancelled`.
    pub id: u64,
    pub phase: TouchPhase,
    pub x: f64,
    pub y: f64,
}

/// Where the app's frames go: a desktop window, a canvas in a browser page,
/// a video stream, or a test that keeps them.
pub trait Display: Send {
    /// Called once per run-loop turn with what the screen should show.
    fn present(&mut self, frame: &Frame) -> Control;
    /// How long one refresh of the screen lasts. UIKit draws once per
    /// refresh and runs the app's timers and queues in between.
    fn refresh_interval(&self) -> Duration {
        Duration::from_nanos(16_666_667)
    }
}

/// Where the app's input comes from: a person at a window, a test script,
/// or a remote viewer.
pub trait Input: Send {
    /// Called once per run-loop turn, before layout, for the touches that
    /// changed since the last turn, in order.
    fn touches(&mut self) -> Vec<Touch> {
        Vec::new()
    }
    /// Called once per run-loop turn, after the touches, for text typed
    /// since the last turn, as a hardware keyboard would type it: each
    /// string goes to the first responder, and "\n" is the return key.
    fn text(&mut self) -> Vec<String> {
        Vec::new()
    }
    /// URLs opened in the app since the last call, as `simctl openurl` or
    /// a link elsewhere opens them. The URLs waiting when the app launches
    /// are the ones that launched it: its scene gets them in its
    /// connection options' `URLContexts`. Later ones go to the scene
    /// delegate's `scene:openURLContexts:`, once per run-loop turn.
    fn urls(&mut self) -> Vec<String> {
        Vec::new()
    }
}

/// A display, input and log in one, as front ends were written before
/// [`Display`] and [`Input`] existed. Pass one to
/// [`Environment::with_front_end`]; new front ends implement the two traits.
pub trait FrontEnd: Send {
    /// Called once per run-loop turn with what the screen should show.
    fn frame(&mut self, frame: &Frame) -> Control;
    /// Called once per run-loop turn, before layout, for the touches that
    /// changed since the last turn, in order.
    fn touches(&mut self) -> Vec<Touch> {
        Vec::new()
    }
    /// Called once per run-loop turn, after the touches, for text typed
    /// since the last turn (see [`Input::text`]).
    fn text(&mut self) -> Vec<String> {
        Vec::new()
    }
    /// URLs opened in the app since the last call (see [`Input::urls`]).
    fn urls(&mut self) -> Vec<String> {
        Vec::new()
    }
    /// Receives `NSLog` output and runtime warnings. The default passes
    /// them to the host's log.
    fn log(&mut self, line: &str) {
        crate::host::current().environment().log(line);
    }
}

/// Receives the app's `NSLog` and standard output, and runtime warnings.
pub type Log = Box<dyn FnMut(&str) + Send>;

pub struct Environment {
    pub device: Device,
    /// The app's Info.plist.
    pub info: plist::Dictionary,
    pub bundle_path: std::path::PathBuf,
    pub display: Box<dyn Display>,
    pub input: Box<dyn Input>,
    /// Where this app's log lines go. Without one they go to the host's
    /// [`crate::host::Environment::log`].
    pub log: Option<Log>,
}

impl Environment {
    /// An environment whose display, input and log are one [`FrontEnd`].
    pub fn with_front_end(
        device: Device,
        info: plist::Dictionary,
        bundle_path: std::path::PathBuf,
        front_end: Box<dyn FrontEnd>,
    ) -> Environment {
        let shared = Shared(Arc::new(Mutex::new(front_end)));
        let log = shared.clone();
        Environment {
            device,
            info,
            bundle_path,
            display: Box::new(shared.clone()),
            input: Box::new(shared),
            log: Some(Box::new(move |line| log.0.lock().unwrap().log(line))),
        }
    }
}

/// One [`FrontEnd`] serving as both display and input.
#[derive(Clone)]
struct Shared(Arc<Mutex<Box<dyn FrontEnd>>>);

impl Display for Shared {
    fn present(&mut self, frame: &Frame) -> Control {
        self.0.lock().unwrap().frame(frame)
    }
}

impl Input for Shared {
    fn touches(&mut self) -> Vec<Touch> {
        self.0.lock().unwrap().touches()
    }

    fn text(&mut self) -> Vec<String> {
        self.0.lock().unwrap().text()
    }

    fn urls(&mut self) -> Vec<String> {
        self.0.lock().unwrap().urls()
    }
}

crate::process_local! {
    static ENV: Mutex<Option<Environment>> = const { Mutex::new(None) };
}

pub(crate) fn install(env: Environment) {
    ENV.with(|e| *e.lock().unwrap() = Some(env));
}

pub(crate) fn with<R>(f: impl FnOnce(&mut Environment) -> R) -> R {
    ENV.with(|e| {
        f(e.lock()
            .unwrap()
            .as_mut()
            .expect("cerise runtime not started"))
    })
}

pub fn device() -> Device {
    with(|e| e.device.clone())
}

/// The screen's scale, or 1 before the runtime has started.
pub fn scale() -> f64 {
    ENV.with(|e| e.lock().unwrap().as_ref().map_or(1.0, |e| e.device.scale))
        .max(1.0)
}

pub fn info() -> plist::Dictionary {
    with(|e| e.info.clone())
}

/// Writes a line to the app's log: the front end's, or the host's when
/// the front end has none or the runtime isn't running on this thread.
pub fn log(line: &str) {
    let handled = ENV.with(|e| match e.lock().unwrap().as_mut().map(|e| &mut e.log) {
        Some(Some(log)) => {
            log(line);
            true
        }
        _ => false,
    });
    if !handled {
        crate::host::current().environment().log(line);
    }
}

pub(crate) fn take_touches() -> Vec<Touch> {
    with(|e| e.input.touches())
}

pub(crate) fn take_text() -> Vec<String> {
    with(|e| e.input.text())
}

pub(crate) fn take_urls() -> Vec<String> {
    with(|e| e.input.urls())
}

pub(crate) fn present(frame: &Frame) -> Control {
    with(|e| e.display.present(frame))
}

pub(crate) fn refresh_interval() -> Duration {
    with(|e| e.display.refresh_interval())
}
