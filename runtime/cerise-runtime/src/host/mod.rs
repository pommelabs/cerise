//! What the runtime needs from the machine it runs on.
//!
//! The runtime never calls the operating system for these things directly.
//! It asks the [`Host`] that the embedder (pomme's Linux or Windows front
//! end, the web build, or a port to another platform) installs with
//! [`install`]. Every part has a default on Rust's standard library, so a
//! host overrides only what its platform's `std` gets wrong or lacks.
//!
//! The traits grow one area at a time as the runtime's direct calls move
//! behind them: [`Environment`] and [`Files`] first, then network, threads
//! and memory, a web engine, audio and the GPU. An app's display and input belong to the
//! app, not the host, so they are [`crate::env::Display`] and
//! [`crate::env::Input`], given with each app's [`crate::env::Environment`].

pub mod checks;
pub mod files;
pub mod gpu;
pub mod http;
pub mod names;
pub mod net;
pub mod platform;
pub mod precise;
pub mod web;

use std::path::PathBuf;

pub use files::{Files, StdFiles};
pub use gpu::{Gpu, NoGpu};
pub use http::{Http, StdHttp};
pub use net::{Network, StdNetwork};
pub use platform::{Platform, StdPlatform};
use std::sync::{Arc, OnceLock, RwLock};
pub use web::{NoWeb, Web};

/// Everything the runtime needs from the machine it runs on.
pub trait Host: Send + Sync {
    /// Folders, settings and other facts about the host.
    fn environment(&self) -> &dyn Environment {
        &StdEnvironment
    }

    /// The file system.
    fn files(&self) -> &dyn Files {
        &StdFiles
    }

    /// HTTP and HTTPS for URL loading.
    fn http(&self) -> &dyn Http {
        &StdHttp
    }

    /// Sockets and name lookup for libSystem.
    fn network(&self) -> &dyn Network {
        &StdNetwork
    }

    /// The clock and the runtime's helper threads.
    fn platform(&self) -> &dyn Platform {
        &StdPlatform
    }

    /// A web engine for `WKWebView`. The default has none.
    fn web(&self) -> &dyn Web {
        &NoWeb
    }

    /// A GPU to draw Metal render passes on. The default has none, so
    /// they are drawn on the CPU.
    fn gpu(&self) -> &dyn Gpu {
        &NoGpu
    }
}

/// Folders, settings and other facts about the host.
pub trait Environment: Send + Sync {
    /// A folder the runtime may write scratch files into, such as finished
    /// `NSURLSession` downloads.
    fn temp_dir(&self) -> PathBuf {
        std::env::temp_dir()
    }

    /// The folder that holds an app's data container (its `HOME`, with
    /// `Documents`, `Library` and `tmp`), kept between runs as on a device.
    fn data_container(&self, bundle_id: &str) -> PathBuf {
        self.temp_dir()
            .join("pomme")
            .join("containers")
            .join(bundle_id)
    }

    /// A setting by name, such as `CERISE_TRACE_METAL`. The default reads
    /// the process's environment variables; hosts without them (a phone, a
    /// browser) read their own settings store.
    fn setting(&self, name: &str) -> Option<String> {
        std::env::var(name).ok()
    }

    /// Writes a log line from an app that has no log of its own, or from
    /// the runtime. The default writes it to standard error.
    fn log(&self, line: &str) {
        eprintln!("{line}");
    }

    /// Whether a switch setting is on: set to anything but `0` or empty.
    fn switch(&self, name: &str) -> bool {
        self.setting(name)
            .is_some_and(|v| !v.is_empty() && v != "0")
    }

    /// The device's region: a locale identifier such as `en_US` or
    /// `fr_CA`, as `NSLocale.currentLocale` reports it.
    fn locale(&self) -> String {
        "en_US".into()
    }

    /// The device's languages, most preferred first, as language tags
    /// such as `en-US`, as `NSLocale.preferredLanguages` reports them.
    fn preferred_languages(&self) -> Vec<String> {
        vec!["en-US".into()]
    }

    /// The device's time zone at `unix_seconds`, as `localtime_r` sees
    /// it. The default is UTC.
    fn time_zone(&self, unix_seconds: i64) -> ZoneOffset {
        let _ = unix_seconds;
        ZoneOffset::utc()
    }
}

/// A time zone's offset from UTC at some moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneOffset {
    /// Seconds east of UTC.
    pub seconds: i32,
    /// Such as `PST` or `CEST`.
    pub abbreviation: String,
    /// Whether daylight saving time is in effect.
    pub daylight_saving: bool,
}

impl ZoneOffset {
    pub fn utc() -> ZoneOffset {
        ZoneOffset {
            seconds: 0,
            abbreviation: "UTC".into(),
            daylight_saving: false,
        }
    }
}

/// The host made of the standard library's defaults.
#[derive(Debug, Default, Clone, Copy)]
pub struct StdHost;

impl Host for StdHost {}

/// [`Environment`] on the standard library.
#[derive(Debug, Default, Clone, Copy)]
pub struct StdEnvironment;

impl Environment for StdEnvironment {}

fn slot() -> &'static RwLock<&'static dyn Host> {
    static HOST: OnceLock<RwLock<&'static dyn Host>> = OnceLock::new();
    HOST.get_or_init(|| RwLock::new(&StdHost))
}

/// Makes `host` the one the runtime asks from now on. Without a call the
/// runtime uses [`StdHost`]. The host belongs to the whole host process, not
/// to one app, so every app in the process shares it. It lives until the
/// process ends, even if another host replaces it.
pub fn install(host: Arc<dyn Host>) {
    let host: &'static Arc<dyn Host> = Box::leak(Box::new(host));
    *slot().write().unwrap() = host.as_ref();
}

/// The installed host.
pub fn current() -> &'static dyn Host {
    *slot().read().unwrap()
}

/// A setting from the installed host's environment.
pub fn setting(name: &str) -> Option<String> {
    current().environment().setting(name)
}

/// Whether a switch setting is on in the installed host's environment.
pub fn switch(name: &str) -> bool {
    current().environment().switch(name)
}

/// The installed host's file system.
pub fn files() -> &'static dyn Files {
    current().files()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed;

    impl Environment for Fixed {
        fn temp_dir(&self) -> PathBuf {
            PathBuf::from("/scratch")
        }
        fn setting(&self, name: &str) -> Option<String> {
            (name == "ON").then(|| "1".to_owned())
        }
    }

    struct FixedHost;

    impl Host for FixedHost {
        fn environment(&self) -> &dyn Environment {
            &Fixed
        }
    }

    #[test]
    fn defaults_come_from_the_overridden_parts() {
        let env = FixedHost;
        let env = env.environment();
        assert_eq!(
            env.data_container("com.example.app"),
            PathBuf::from("/scratch/pomme/containers/com.example.app")
        );
        assert!(env.switch("ON"));
        assert!(!env.switch("OFF"));
    }

    #[test]
    fn switches_ignore_zero_and_empty() {
        struct Values;
        impl Environment for Values {
            fn setting(&self, name: &str) -> Option<String> {
                Some(name.to_owned())
                    .filter(|n| n != "UNSET")
                    .map(|n| match n.as_str() {
                        "ZERO" => "0".to_owned(),
                        "EMPTY" => String::new(),
                        _ => "yes".to_owned(),
                    })
            }
        }
        assert!(!Values.switch("ZERO"));
        assert!(!Values.switch("EMPTY"));
        assert!(!Values.switch("UNSET"));
        assert!(Values.switch("ON"));
    }
}
