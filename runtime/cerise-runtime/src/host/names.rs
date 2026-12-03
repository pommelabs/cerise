//! File names an app may use that the host's file system can't store.
//!
//! An iOS app can name a file anything but `/` and NUL. Windows also
//! refuses `"*:<>?|`, control characters, a trailing dot or space, and
//! the device names (`CON`, `NUL`, `COM1` and so on, with or without an
//! extension). [`encode`] swaps each such character for one in the
//! Unicode private-use block at `U+F000 + c`, as Cygwin and WSL do, so
//! the name round-trips through [`decode`] and stays readable in
//! Explorer.
//!
//! The encoding is the same on every host, so it is tested everywhere;
//! [`to_host`] and [`from_host`] apply it to paths only on Windows.
//!
//! Known gaps: a name that already holds a character in
//! `U+F001..=U+F07F` decodes to its ASCII twin, and two names that
//! differ only in case still collide on a case-insensitive volume.

use std::borrow::Cow;
use std::path::Path;
#[cfg(windows)]
use std::path::{Component, PathBuf};

const BASE: u32 = 0xF000;

const DEVICES: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];

fn escape(c: char) -> char {
    char::from_u32(BASE + c as u32).unwrap_or(c)
}

fn is_forbidden(c: char) -> bool {
    matches!(c, '"' | '*' | ':' | '<' | '>' | '?' | '|') || ('\u{1}'..='\u{1f}').contains(&c)
}

/// Whether `stem`, the part of a name before its first dot, is a
/// Windows device name.
fn is_device(stem: &str) -> bool {
    let stem = stem.trim_end_matches(' ').to_ascii_uppercase();
    if DEVICES.contains(&stem.as_str()) {
        return true;
    }
    let (Some(head), Some(tail)) = (stem.get(..3), stem.get(3..)) else {
        return false;
    };
    (head == "COM" || head == "LPT")
        && matches!(
            tail,
            "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
        )
}

/// `name` as Windows can store it.
pub fn encode(name: &str) -> Cow<'_, str> {
    let stem_len = name.find('.').unwrap_or(name.len());
    let device = stem_len > 0 && is_device(&name[..stem_len]);
    let trailing = name.ends_with(['.', ' ']) && name != "." && name != "..";
    if !device && !trailing && !name.contains(is_forbidden) {
        return Cow::Borrowed(name);
    }
    let mut out: Vec<char> = name
        .chars()
        .map(|c| if is_forbidden(c) { escape(c) } else { c })
        .collect();
    if device {
        let i = name[..stem_len].chars().count() - 1;
        out[i] = escape(out[i]);
    }
    if trailing {
        let last = out.len() - 1;
        out[last] = escape(out[last]);
    }
    Cow::Owned(out.into_iter().collect())
}

/// The name [`encode`] was given.
pub fn decode(name: &str) -> Cow<'_, str> {
    let escaped = |c: char| (BASE + 1..BASE + 0x80).contains(&(c as u32));
    if !name.contains(escaped) {
        return Cow::Borrowed(name);
    }
    name.chars()
        .map(|c| {
            if escaped(c) {
                char::from_u32(c as u32 - BASE).unwrap_or(c)
            } else {
                c
            }
        })
        .collect::<String>()
        .into()
}

/// `path` as the host stores it: each name encoded on Windows, and
/// unchanged elsewhere.
pub fn to_host(path: &Path) -> Cow<'_, Path> {
    #[cfg(windows)]
    {
        let needs = path.components().any(|c| match c {
            Component::Normal(n) => n
                .to_str()
                .is_some_and(|n| matches!(encode(n), Cow::Owned(_))),
            _ => false,
        });
        if !needs {
            return Cow::Borrowed(path);
        }
        let mut out = PathBuf::new();
        for c in path.components() {
            match c {
                Component::Normal(n) => match n.to_str() {
                    Some(s) => out.push(&*encode(s)),
                    None => out.push(n),
                },
                other => out.push(other),
            }
        }
        Cow::Owned(out)
    }
    #[cfg(not(windows))]
    {
        Cow::Borrowed(path)
    }
}

/// A path the host gave back, with each name decoded on Windows and the
/// `\\?\` prefix `canonicalize` adds to a drive path dropped.
pub fn from_host(path: std::path::PathBuf) -> std::path::PathBuf {
    #[cfg(windows)]
    {
        // Built as a string: `PathBuf::push` would read a decoded `a:b`
        // as a drive-relative path and replace everything before it.
        use std::ffi::OsString;
        use std::path::Prefix;
        let mut out = OsString::new();
        let mut separate = false;
        for c in path.components() {
            if separate {
                out.push("\\");
            }
            separate = true;
            match c {
                Component::Prefix(p) => {
                    match p.kind() {
                        Prefix::VerbatimDisk(d) => out.push(format!("{}:", d as char)),
                        _ => out.push(p.as_os_str()),
                    }
                    separate = false;
                }
                Component::RootDir => {
                    out.push("\\");
                    separate = false;
                }
                Component::Normal(n) => match n.to_str() {
                    Some(s) => out.push(&*decode(s)),
                    None => out.push(n),
                },
                other => out.push(other.as_os_str()),
            }
        }
        PathBuf::from(out)
    }
    #[cfg(not(windows))]
    {
        path
    }
}

/// `dir/name` for a name as an app sees it. On Windows,
/// `Path::join("a:b")` reads `a:` as a drive and drops `dir`.
pub fn join(dir: &Path, name: &str) -> std::path::PathBuf {
    let mut s = dir.as_os_str().to_owned();
    if !s.is_empty() && !dir.as_os_str().to_string_lossy().ends_with(['/', '\\']) {
        s.push(std::path::MAIN_SEPARATOR_STR);
    }
    s.push(name);
    s.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_names_are_unchanged() {
        for n in [
            "a",
            "Info.plist",
            ".hidden",
            ".",
            "..",
            "a b",
            "été.txt",
            "CONFIG",
            "COM10",
        ] {
            assert!(matches!(encode(n), Cow::Borrowed(_)), "{n}");
        }
    }

    #[test]
    fn names_round_trip() {
        for n in [
            "a:b",
            "what?",
            "x<y>z|w*\"",
            "trailing.",
            "trailing ",
            "dots...",
            "CON",
            "nul.txt",
            "Com1.log",
            "lpt9",
            "AUX .tar.gz",
            "tab\there",
        ] {
            let e = encode(n);
            assert_ne!(e, n);
            assert!(!e.contains(is_forbidden), "{e:?}");
            assert!(!e.ends_with(['.', ' ']), "{e:?}");
            let stem = &e[..e.find('.').unwrap_or(e.len())];
            assert!(!is_device(stem), "{e:?}");
            assert_eq!(decode(&e), n);
        }
    }

    #[test]
    fn join_keeps_the_folder() {
        let dir = Path::new("base");
        let sep = std::path::MAIN_SEPARATOR;
        assert_eq!(join(dir, "a:b"), Path::new(&format!("base{sep}a:b")));
        assert_eq!(join(Path::new("base/"), "x"), Path::new("base/x"));
    }

    #[test]
    fn escapes_use_the_private_use_block() {
        assert_eq!(encode("a:b"), "a\u{F03A}b");
        assert_eq!(encode("NUL.txt"), "NU\u{F04C}.txt");
        assert_eq!(encode("end."), "end\u{F02E}");
    }

    #[cfg(windows)]
    #[test]
    fn host_paths_round_trip() {
        let p = Path::new(r"C:\Users\me\Documents\a:b\CON");
        let h = to_host(p);
        assert_eq!(
            h,
            Path::new("C:\\Users\\me\\Documents\\a\u{F03A}b\\CO\u{F04E}")
        );
        assert_eq!(from_host(h.into_owned()), p);
        assert_eq!(from_host(PathBuf::from(r"\\?\C:\x")), Path::new(r"C:\x"));
    }
}
