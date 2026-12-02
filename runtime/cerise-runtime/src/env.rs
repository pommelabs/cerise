//! What the host (pomme) tells the runtime about the device and the app, and
//! how the runtime hands frames back to it.

use std::sync::Mutex;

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

/// The part of pomme that shows frames and supplies input.
pub trait FrontEnd: Send {
    /// Called once per run-loop turn with what the screen should show.
    fn frame(&mut self, frame: &Frame) -> Control;
    /// Called once per run-loop turn, before layout, for the touches that
    /// changed since the last turn, in order.
    fn touches(&mut self) -> Vec<Touch> {
        Vec::new()
    }
    /// Receives `NSLog` output and runtime warnings.
    fn log(&mut self, line: &str) {
        eprintln!("{line}");
    }
}

pub struct Environment {
    pub device: Device,
    /// The app's Info.plist.
    pub info: plist::Dictionary,
    pub bundle_path: std::path::PathBuf,
    pub front_end: Box<dyn FrontEnd>,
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

pub fn info() -> plist::Dictionary {
    with(|e| e.info.clone())
}

pub fn log(line: &str) {
    with(|e| e.front_end.log(line));
}

pub(crate) fn take_touches() -> Vec<Touch> {
    with(|e| e.front_end.touches())
}

pub(crate) fn present(frame: &Frame) -> Control {
    with(|e| e.front_end.frame(frame))
}
