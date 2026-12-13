//! The runtime half of cerise: clean-room implementations of the iOS
//! frameworks an app calls at run time (libSystem, libobjc, CoreFoundation,
//! Foundation, CoreGraphics, UIKit and WebKit), for pomme to run iOS apps with.
//!
//! The runtime is host code. App code reaches it through the symbols in
//! [`exports`], which a loader binds the app's imports to, and through the
//! Objective-C classes it defines, whose structures follow the iOS arm64 ABI
//! so app classes can subclass them. See `cerise_abi` for how calls cross
//! between app code and the runtime.
//!
//! Like an app process, the runtime holds one app: its state is per thread,
//! and an app runs on the thread that set it up.
//!
//! Clean-room: written from Apple's public documentation and the observable
//! behaviour of public APIs, never from Apple's SDKs or runtime binaries.

pub mod assets;
pub mod blocks;
mod constants;
pub mod corefoundation;
pub mod coregraphics;
mod corelocation;
mod coremedia;
pub mod coretext;
mod declared;
pub mod dispatch;
pub mod env;
pub mod exports;
pub mod foundation;
pub mod graphics;
pub mod host;
mod keychain;
pub mod libsystem;
pub mod linkpresentation;
mod locale_names;
pub mod mapkit;
pub mod mem;
pub mod metal;
pub mod objc;
mod opengles;
pub mod process;
pub mod quartzcore;
pub mod sched;
mod securetransport;
mod services;
mod systemconfiguration;
pub mod text;
pub mod uikit;
mod uniformtypes;
pub mod webkit;

pub use cerise_abi::{Machine, Result, Trap};

/// Defines the runtime's classes on this thread. Idempotent.
pub fn setup() {
    crate::process_local! {
        static DONE: crate::process::Cell<bool> = const { crate::process::Cell::new(false) };
    }
    if DONE.with(|d| d.replace(true)) {
        return;
    }
    foundation::setup();
    coregraphics::color::setup(foundation::nsobject());
    coregraphics::path::setup(foundation::nsobject());
    coregraphics::context::setup(foundation::nsobject());
    coregraphics::gradient::setup(foundation::nsobject());
    uikit::setup();
    webkit::setup();
    corelocation::setup();
    mapkit::setup();
    quartzcore::setup(foundation::nsobject());
    metal::setup(foundation::nsobject());
    opengles::setup();
    corefoundation::setup();
    coretext::setup(foundation::nsobject());
    linkpresentation::setup();
    declared::setup();
    uniformtypes::setup();
    services::setup();
    coremedia::setup();
}

/// Prepares the runtime to run an app on this thread: defines the classes
/// and records the device, the app's Info.plist and the front end.
pub fn start(env: env::Environment) {
    setup();
    assets::reset();
    libsystem::reset();
    foundation::url::reset();
    env::install(env);
}
