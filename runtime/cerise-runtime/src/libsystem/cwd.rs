//! The app's working folder, for `chdir`, `getcwd` and relative paths.
//!
//! Each app process keeps its own, instead of changing the host process's
//! working folder: several apps (and the host itself) can share one host
//! process, and some hosts have no working folder at all. Until the app
//! calls `chdir`, relative paths go to the host's files unchanged.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::host::files::Kind;

crate::process_local! {
    static CWD: Mutex<Option<PathBuf>> = Mutex::new(None);
}

/// The folder the app changed to, if it called `chdir`.
pub(crate) fn get() -> Option<PathBuf> {
    CWD.with(|c| c.lock().unwrap().clone())
}

/// What `getcwd` and `NSFileManager.currentDirectoryPath` report: the
/// folder the app changed to, or `/`, as iOS starts apps there.
pub(crate) fn display() -> String {
    get().map_or_else(|| "/".into(), |p| p.display().to_string())
}

/// `path`, made absolute against the app's working folder if it is
/// relative and the app has one.
pub(crate) fn absolute(path: &str) -> String {
    if path.starts_with('/') || path.is_empty() {
        return path.to_owned();
    }
    match get() {
        Some(dir) => dir.join(path).display().to_string(),
        None => path.to_owned(),
    }
}

/// `chdir`: makes `path` the app's working folder if it is a folder.
pub(crate) fn change(path: &str) -> std::io::Result<()> {
    if path.is_empty() {
        return Err(std::io::ErrorKind::NotFound.into());
    }
    let path = PathBuf::from(absolute(path));
    let stat = crate::host::files().stat(&path)?;
    if stat.kind != Kind::Directory {
        return Err(std::io::Error::from_raw_os_error(20));
    }
    CWD.with(|c| *c.lock().unwrap() = Some(normalize(&path)));
    Ok(())
}

/// Drops `.` and resolves `..` without touching the file system.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chdir_keeps_the_host_folder() {
        crate::process::enter_new();
        let host_before = std::env::current_dir().unwrap();
        let dir = std::env::temp_dir().join(format!("cerise-cwd-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        assert_eq!(display(), "/");
        assert_eq!(absolute("a.txt"), "a.txt");

        change(dir.to_str().unwrap()).unwrap();
        change("sub").unwrap();
        change("..").unwrap();
        assert_eq!(get().unwrap(), dir);
        assert_eq!(absolute("a.txt"), dir.join("a.txt").display().to_string());
        assert_eq!(absolute("/x"), "/x");
        assert_eq!(std::env::current_dir().unwrap(), host_before);

        assert!(change("missing").is_err());
        assert_eq!(get().unwrap(), dir);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
