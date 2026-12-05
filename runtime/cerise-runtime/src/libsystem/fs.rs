//! Directories and paths: `openat`, directory streams, `mkdir`,
//! `readlink`, `realpath` and friends.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use cerise_abi::{HostFn, Machine, Result};

use super::posix::{errno_of, fail, fd_path, open_path};
use super::{ret, ret_i};
use crate::host::files::Kind;
use crate::mem;

/// `AT_FDCWD` on Darwin.
const AT_FDCWD: i32 = -2;

/// A path argument, relative to the app's working folder.
fn path_arg(m: &dyn Machine, i: usize) -> String {
    super::cwd::absolute(&raw_path_arg(m, i))
}

/// A path argument as the app wrote it.
fn raw_path_arg(m: &dyn Machine, i: usize) -> String {
    // SAFETY: a C string.
    unsafe { mem::cstr(m.x(i)) }
}

/// `path` relative to directory descriptor `dirfd`.
fn resolve(dirfd: i32, path: &str) -> Option<PathBuf> {
    if path.starts_with('/') || dirfd == AT_FDCWD {
        return Some(PathBuf::from(path));
    }
    fd_path(dirfd).map(|d| d.join(path))
}

fn openat(m: &mut dyn Machine) -> Result<()> {
    let (dirfd, path, flags) = (m.x(0) as i32, path_arg(m, 1), m.x(2));
    match resolve(dirfd, &path) {
        Some(p) => open_path(m, &p.to_string_lossy(), flags),
        None => fail(m, 9),
    }
}

// ---- Directory streams ----------------------------------------------------------

struct Dir {
    path: PathBuf,
    entries: Vec<(String, u8, u64)>,
    next: usize,
    /// A `struct dirent` that `readdir` fills and returns.
    dirent: u64,
}

crate::process_local! {
    static DIRS: Mutex<HashMap<u64, Dir>> = Mutex::new(HashMap::new());
}

/// Darwin's `struct dirent` (64-bit inodes): ino, seekoff, reclen,
/// namlen, type, name[1024].
const DIRENT_SIZE: usize = 8 + 8 + 2 + 2 + 1 + 1024;

fn list(path: &Path) -> std::io::Result<Vec<(String, u8, u64)>> {
    let mut entries = vec![(".".to_owned(), 4, 1), ("..".to_owned(), 4, 1)];
    for e in crate::host::files().read_dir(path)? {
        // DT_DIR 4, DT_REG 8, DT_LNK 10.
        let kind = match e.kind {
            Kind::Directory => 4,
            Kind::Symlink => 10,
            Kind::File => 8,
        };
        entries.push((e.name, kind, e.inode));
    }
    Ok(entries)
}

fn open_dir(m: &mut dyn Machine, path: PathBuf) -> Result<()> {
    match list(&path) {
        Ok(entries) => {
            let handle = mem::alloc(16);
            let dirent = mem::alloc(DIRENT_SIZE);
            DIRS.with(|d| {
                d.lock().unwrap().insert(
                    handle,
                    Dir {
                        path,
                        entries,
                        next: 0,
                        dirent,
                    },
                )
            });
            ret(m, handle)
        }
        Err(e) => {
            fail(m, errno_of(&e))?;
            ret(m, 0)
        }
    }
}

fn readdir(m: &mut dyn Machine) -> Result<()> {
    let handle = m.x(0);
    let entry = DIRS.with(|d| {
        let mut d = d.lock().unwrap();
        let dir = d.get_mut(&handle)?;
        let e = dir.entries.get(dir.next)?.clone();
        dir.next += 1;
        Some((e, dir.dirent))
    });
    let Some(((name, kind, ino), p)) = entry else {
        return ret(m, 0);
    };
    let bytes = name.as_bytes();
    let n = bytes.len().min(1023);
    // SAFETY: `p` is this stream's dirent buffer.
    unsafe {
        mem::write(p, ino);
        mem::write(p + 8, 0u64);
        mem::write(p + 16, DIRENT_SIZE as u16);
        mem::write(p + 18, n as u16);
        mem::write(p + 20, kind);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), (p + 21) as *mut u8, n);
        mem::write(p + 21 + n as u64, 0u8);
    }
    ret(m, p)
}

fn closedir(m: &mut dyn Machine) -> Result<()> {
    let handle = m.x(0);
    if let Some(d) = DIRS.with(|d| d.lock().unwrap().remove(&handle)) {
        mem::free(d.dirent);
        mem::free(handle);
    }
    ret(m, 0)
}

// ---- Paths ---------------------------------------------------------------------------

fn write_cstr(dst: u64, s: &str, cap: usize) -> usize {
    let b = s.as_bytes();
    let n = b.len().min(cap.saturating_sub(1));
    // SAFETY: the caller passes `cap` writable bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(b.as_ptr(), dst as *mut u8, n);
        mem::write(dst + n as u64, 0u8);
    }
    n
}

fn realpath(m: &mut dyn Machine) -> Result<()> {
    let (path, out) = (path_arg(m, 0), m.x(1));
    match crate::host::files().canonicalize(path.as_ref()) {
        Ok(p) => {
            let s = p.to_string_lossy();
            let out = if out == 0 { mem::alloc(1024) } else { out };
            write_cstr(out, &s, 1024);
            ret(m, out)
        }
        Err(e) => {
            fail(m, errno_of(&e))?;
            ret(m, 0)
        }
    }
}

fn result_of(m: &mut dyn Machine, r: std::io::Result<()>) -> Result<()> {
    match r {
        Ok(()) => ret(m, 0),
        Err(e) => fail(m, errno_of(&e)),
    }
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_openat", openat),
        ("_opendir", |m| {
            let p = PathBuf::from(path_arg(m, 0));
            open_dir(m, p)
        }),
        ("_opendir$INODE64", |m| {
            let p = PathBuf::from(path_arg(m, 0));
            open_dir(m, p)
        }),
        ("_fdopendir", |m| {
            let fd = m.x(0) as i32;
            match fd_path(fd) {
                Some(p) => open_dir(m, p),
                None => {
                    fail(m, 9)?;
                    ret(m, 0)
                }
            }
        }),
        ("_fdopendir$INODE64", |m| {
            let fd = m.x(0) as i32;
            match fd_path(fd) {
                Some(p) => open_dir(m, p),
                None => {
                    fail(m, 9)?;
                    ret(m, 0)
                }
            }
        }),
        ("_readdir", readdir),
        ("_readdir$INODE64", readdir),
        ("_closedir", closedir),
        ("_rewinddir", |m| {
            let handle = m.x(0);
            DIRS.with(|d| {
                if let Some(dir) = d.lock().unwrap().get_mut(&handle) {
                    if let Ok(e) = list(&dir.path) {
                        dir.entries = e;
                    }
                    dir.next = 0;
                }
            });
            Ok(())
        }),
        ("_dirfd", |m| ret_i(m, -1)),
        ("_mkdir", |m| {
            let p = path_arg(m, 0);
            let r = crate::host::files().create_dir(p.as_ref());
            result_of(m, r)
        }),
        ("_mkdirat", |m| {
            let (dirfd, p) = (m.x(0) as i32, path_arg(m, 1));
            match resolve(dirfd, &p) {
                Some(p) => {
                    let r = crate::host::files().create_dir(&p);
                    result_of(m, r)
                }
                None => fail(m, 9),
            }
        }),
        ("_rmdir", |m| {
            let p = path_arg(m, 0);
            let r = crate::host::files().remove_dir(p.as_ref());
            result_of(m, r)
        }),
        ("_unlinkat", |m| {
            let (dirfd, p, flags) = (m.x(0) as i32, path_arg(m, 1), m.x(2));
            match resolve(dirfd, &p) {
                // AT_REMOVEDIR is 0x80.
                Some(p) if flags & 0x80 != 0 => {
                    let r = crate::host::files().remove_dir(&p);
                    result_of(m, r)
                }
                Some(p) => {
                    let r = crate::host::files().remove_file(&p);
                    result_of(m, r)
                }
                None => fail(m, 9),
            }
        }),
        ("_readlink", |m| {
            let (p, buf, cap) = (path_arg(m, 0), m.x(1), m.x(2) as usize);
            match crate::host::files().read_link(p.as_ref()) {
                Ok(t) => {
                    let s = t.to_string_lossy();
                    let n = s.len().min(cap);
                    // SAFETY: the app passes `cap` writable bytes.
                    unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), buf as *mut u8, n) };
                    ret(m, n as u64)
                }
                Err(e) => fail(m, errno_of(&e)),
            }
        }),
        ("_realpath", realpath),
        ("_realpath$DARWIN_EXTSN", realpath),
        ("_chdir", |m| {
            let p = raw_path_arg(m, 0);
            let r = super::cwd::change(&p);
            result_of(m, r)
        }),
        ("_mkdtemp", |m| {
            let template = m.x(0);
            let t = raw_path_arg(m, 0);
            let stem = t.trim_end_matches('X');
            let n = t.len() - stem.len();
            for attempt in 0..100u64 {
                let suffix: String = format!(
                    "{:016x}",
                    std::process::id() as u64 * 7919 + attempt * 104729
                )
                .chars()
                .rev()
                .take(n)
                .collect();
                let candidate = format!("{stem}{suffix}");
                let at = super::cwd::absolute(&candidate);
                if crate::host::files().create_dir(at.as_ref()).is_ok() {
                    write_cstr(template, &candidate, t.len() + 1);
                    return ret(m, template);
                }
            }
            fail(m, 17)?;
            ret(m, 0)
        }),
        ("_utimes", |m| ret(m, 0)),
        ("_futimes", |m| ret(m, 0)),
    ]
}
