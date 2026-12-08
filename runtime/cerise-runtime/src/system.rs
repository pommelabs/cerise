//! The OS's own files that Cerise's frameworks read: system fonts and the
//! SF Symbols font. On an iPhone, UIKit and Core Text hold none of these;
//! they load them from `/System/Library` (fonts from `Fonts`, symbols from
//! `CoreServices/CoreGlyphs.bundle`). Cerise ships none either: the OS
//! the app runs on (Pomme, with its `pomme-system` crate) provides them
//! with [`install`], and Cerise looks them up by device path. A host with
//! a folder laid out like the device's root can install [`Folders`].
//!
//! These are device paths, not host paths, so this is a seam of its own
//! rather than [`crate::host::Files`]: on a Mac host, `/System/Library`
//! holds Apple's own fonts, which the runtime must never read.

use std::sync::{Arc, Mutex, RwLock};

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
    return &tests::Fixture;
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

/// OS files from folders on the host laid out like the device's root file
/// system (`System/Library/Fonts`, ...): a file comes from the first folder
/// that has it, and a listing merges them all. Files are read once and
/// kept for the life of the process.
#[derive(Debug, Clone)]
pub struct Folders(pub Vec<std::path::PathBuf>);

impl System for Folders {
    fn read(&self, path: &str) -> Option<&'static [u8]> {
        use std::collections::HashMap;
        use std::path::PathBuf;
        static READ: Mutex<Option<HashMap<PathBuf, &'static [u8]>>> = Mutex::new(None);
        let rel = path.trim_start_matches('/');
        for root in &self.0 {
            let host = root.join(rel);
            let mut read = READ.lock().unwrap();
            let read = read.get_or_insert_with(HashMap::new);
            if let Some(&data) = read.get(&host) {
                return Some(data);
            }
            if let Ok(bytes) = crate::host::files().read(&host) {
                let data: &'static [u8] = Box::leak(bytes.into_boxed_slice());
                read.insert(host, data);
                return Some(data);
            }
        }
        None
    }

    fn list(&self, dir: &str) -> Vec<String> {
        let rel = dir.trim_start_matches('/');
        let mut names: Vec<String> = self
            .0
            .iter()
            .filter_map(|root| crate::host::files().read_dir(&root.join(rel)).ok())
            .flatten()
            .map(|e| e.name)
            .collect();
        names.sort();
        names.dedup();
        names
    }
}

#[cfg(test)]
pub(crate) mod tests {
    /// Unit tests are their own host: they install a small OS of their
    /// own, Basic Latin subsets of the system fonts and the symbol font,
    /// in tests/system-root. Pomme's conformance tests check rendering
    /// with its full fonts.
    pub fn fixture() -> super::Folders {
        super::Folders(vec![
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/system-root")
        ])
    }

    pub struct Fixture;

    impl super::System for Fixture {
        fn read(&self, path: &str) -> Option<&'static [u8]> {
            fixture().read(path)
        }
        fn list(&self, dir: &str) -> Vec<String> {
            fixture().list(dir)
        }
    }
}
