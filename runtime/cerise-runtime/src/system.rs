//! The OS's own files that Cerise's frameworks read: system fonts and the
//! SF Symbols font. On an iPhone, UIKit and Core Text hold none of these;
//! they load them from `/System/Library` (fonts from `Fonts`, symbols from
//! `CoreServices/CoreGlyphs.bundle`). Cerise ships none either: the OS
//! the app runs on (Pomme, with its `pomme-system` crate) provides them
//! with [`install`], and Cerise looks them up by device path.
//!
//! These are device paths, not host paths, so this is a seam of its own
//! rather than [`crate::host::Files`]: on a Mac host, `/System/Library`
//! holds Apple's own fonts, which the runtime must never read.

use std::sync::{Arc, RwLock};

/// Where the system fonts are.
pub const FONTS: &str = "/System/Library/Fonts";
/// Where the SF Symbols font and its name map are.
pub const CORE_GLYPHS: &str = "/System/Library/CoreServices/CoreGlyphs.bundle";

/// The OS's files, by absolute device path, such as
/// `/System/Library/Fonts/Inter-Regular.ttf`.
pub trait System: Send + Sync {
    /// The file at `path`, kept for the life of the process.
    fn read(&self, path: &str) -> Option<&'static [u8]>;
    /// The names in the folder at `dir`, sorted.
    fn list(&self, dir: &str) -> Vec<String>;
}

static SYSTEM: RwLock<Option<&'static dyn System>> = RwLock::new(None);

/// Makes `system` the OS whose files the runtime reads from now on. Call
/// it before an app runs. It belongs to the whole process; a later call
/// replaces it for text and symbols not yet loaded.
pub fn install(system: Arc<dyn System>) {
    let system: &'static Arc<dyn System> = Box::leak(Box::new(system));
    *SYSTEM.write().unwrap() = Some(system.as_ref());
}

fn current() -> &'static dyn System {
    if let Some(system) = *SYSTEM.read().unwrap() {
        return system;
    }
    #[cfg(test)]
    return &tests::PommeSystem;
    #[cfg(not(test))]
    panic!(
        "no OS installed for its system fonts and symbols: call \
         cerise_runtime::system::install (Pomme provides one) before running an app"
    )
}

/// The OS file at `path`, if it has one.
pub(crate) fn read(path: &str) -> Option<&'static [u8]> {
    current().read(path)
}

/// The OS file at `path`. Panics if the OS lacks it: the runtime can't
/// draw text or symbols without its system fonts.
pub(crate) fn file(path: &str) -> &'static [u8] {
    read(path).unwrap_or_else(|| panic!("the OS has no {path}"))
}

/// The names in the OS folder at `dir`, sorted.
pub(crate) fn list(dir: &str) -> Vec<String> {
    current().list(dir)
}

#[cfg(test)]
pub(crate) mod tests {
    /// Unit tests run without an installed OS, so they read Pomme's
    /// embedded files directly.
    pub struct PommeSystem;

    impl super::System for PommeSystem {
        fn read(&self, path: &str) -> Option<&'static [u8]> {
            pomme_system::System::default().read(path)
        }
        fn list(&self, dir: &str) -> Vec<String> {
            pomme_system::System::default().list(dir)
        }
    }
}
