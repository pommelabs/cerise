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
    /// The descriptor `dirfd` returns, which `closedir` closes: the one
    /// `fdopendir` was given, or one `opendir` opened (-1 if the host
    /// can't open directories).
    fd: i32,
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

fn open_dir(m: &mut dyn Machine, path: PathBuf, fd: Option<i32>) -> Result<()> {
    match list(&path) {
        Ok(entries) => {
            // O_RDONLY | O_DIRECTORY: libVLC lists a folder with readdir
            // and stats each entry with fstatat(dirfd(dir), name).
            let fd = fd.unwrap_or_else(|| {
                super::posix::fdio::open(&path.to_string_lossy(), 0x10_0000).unwrap_or(-1)
            });
            let handle = mem::alloc(16);
            let dirent = mem::alloc(DIRENT_SIZE);
            DIRS.with(|d| {
                d.lock().unwrap().insert(
                    handle,
                    Dir {
                        path,
                        fd,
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
        if d.fd >= 0 {
            super::posix::fdio::close(d.fd);
        }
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
            open_dir(m, p, None)
        }),
        ("_opendir$INODE64", |m| {
            let p = PathBuf::from(path_arg(m, 0));
            open_dir(m, p, None)
        }),
        ("_fdopendir", |m| {
            let fd = m.x(0) as i32;
            match fd_path(fd) {
                Some(p) => open_dir(m, p, Some(fd)),
                None => {
                    fail(m, 9)?;
                    ret(m, 0)
                }
            }
        }),
        ("_fdopendir$INODE64", |m| {
            let fd = m.x(0) as i32;
            match fd_path(fd) {
                Some(p) => open_dir(m, p, Some(fd)),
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
        ("_dirfd", |m| {
            let handle = m.x(0);
            let fd = DIRS.with(|d| d.lock().unwrap().get(&handle).map_or(-1, |d| d.fd));
            ret_i(m, fd.into())
        }),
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
        ("_fchdir", |m| match fd_path(m.x(0) as i32) {
            Some(p) => {
                let r = super::cwd::change(&p.to_string_lossy());
                result_of(m, r)
            }
            None => fail(m, 9),
        }),
        ("_fstatat", fstatat),
        ("_fstatat$INODE64", fstatat),
        ("_faccessat", |m| {
            let (dirfd, p) = (m.x(0) as i32, path_arg(m, 1));
            match resolve(dirfd, &p) {
                Some(p) => {
                    let r = crate::host::files().stat(&p).map(|_| ());
                    result_of(m, r)
                }
                None => fail(m, 9),
            }
        }),
        ("_renameat", |m| {
            let (from_fd, from, to_fd, to) =
                (m.x(0) as i32, path_arg(m, 1), m.x(2) as i32, path_arg(m, 3));
            match (resolve(from_fd, &from), resolve(to_fd, &to)) {
                (Some(a), Some(b)) => {
                    let r = crate::host::files().rename(&a, &b);
                    result_of(m, r)
                }
                _ => fail(m, 9),
            }
        }),
        ("_readlinkat", |m| {
            let (dirfd, p, buf, cap) = (m.x(0) as i32, path_arg(m, 1), m.x(2), m.x(3) as usize);
            let Some(p) = resolve(dirfd, &p) else {
                return fail(m, 9);
            };
            match crate::host::files().read_link(&p) {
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
        ("_symlinkat", |m| {
            // SAFETY: a C string: the link's target, kept as written.
            let target = unsafe { mem::cstr(m.x(0)) };
            let (dirfd, link) = (m.x(1) as i32, path_arg(m, 2));
            match resolve(dirfd, &link) {
                Some(l) => {
                    let r = crate::host::files().symlink(target.as_ref(), &l);
                    result_of(m, r)
                }
                None => fail(m, 9),
            }
        }),
        // Hard links and FIFOs aren't allowed in the app sandbox.
        ("_link", |m| fail(m, 1)),
        ("_linkat", |m| fail(m, 1)),
        ("_mkfifo", |m| fail(m, 1)),
        // Permissions and owners: the app owns everything in its container,
        // so changes succeed for paths that exist.
        ("_chmod", exists_ok),
        ("_lchmod", exists_ok),
        ("_chown", exists_ok),
        ("_lchown", exists_ok),
        ("_fchown", |m| ret(m, 0)),
        ("_fchmodat", |m| at_exists_ok(m)),
        ("_fchownat", |m| at_exists_ok(m)),
        ("_statfs", |m| {
            let (p, buf) = (path_arg(m, 0), m.x(1));
            match crate::host::files().stat(p.as_ref()) {
                Ok(_) => {
                    write_statfs(buf);
                    ret(m, 0)
                }
                Err(e) => fail(m, errno_of(&e)),
            }
        }),
        ("_statfs$INODE64", |m| {
            let (p, buf) = (path_arg(m, 0), m.x(1));
            match crate::host::files().stat(p.as_ref()) {
                Ok(_) => {
                    write_statfs(buf);
                    ret(m, 0)
                }
                Err(e) => fail(m, errno_of(&e)),
            }
        }),
        ("_fstatfs", fstatfs),
        ("_fstatfs$INODE64", fstatfs),
        ("_statvfs", |m| {
            let (p, buf) = (path_arg(m, 0), m.x(1));
            match crate::host::files().stat(p.as_ref()) {
                Ok(_) => {
                    write_statvfs(buf);
                    ret(m, 0)
                }
                Err(e) => fail(m, errno_of(&e)),
            }
        }),
        ("_fstatvfs", |m| {
            let buf = m.x(1);
            if fd_path(m.x(0) as i32).is_none() && m.x(0) > 2 {
                return fail(m, 9);
            }
            write_statvfs(buf);
            ret(m, 0)
        }),
    ]
}

fn fstatat(m: &mut dyn Machine) -> Result<()> {
    // int fstatat(int fd, const char *path, struct stat *buf, int flag)
    let (dirfd, p, buf, flags) = (m.x(0) as i32, path_arg(m, 1), m.x(2), m.x(3));
    let Some(p) = resolve(dirfd, &p) else {
        return fail(m, 9);
    };
    // AT_SYMLINK_NOFOLLOW is 0x20.
    let st = if flags & 0x20 != 0 {
        crate::host::files().lstat(&p)
    } else {
        crate::host::files().stat(&p)
    };
    match st {
        Ok(st) => {
            super::posix::write_stat(buf, &st);
            ret(m, 0)
        }
        Err(e) => fail(m, errno_of(&e)),
    }
}

fn fstatfs(m: &mut dyn Machine) -> Result<()> {
    let (fd, buf) = (m.x(0) as i32, m.x(1));
    if fd > 2 && fd_path(fd).is_none() {
        return fail(m, 9);
    }
    write_statfs(buf);
    ret(m, 0)
}

fn exists_ok(m: &mut dyn Machine) -> Result<()> {
    let p = path_arg(m, 0);
    let r = crate::host::files().lstat(p.as_ref()).map(|_| ());
    result_of(m, r)
}

fn at_exists_ok(m: &mut dyn Machine) -> Result<()> {
    let (dirfd, p) = (m.x(0) as i32, path_arg(m, 1));
    match resolve(dirfd, &p) {
        Some(p) => {
            let r = crate::host::files().lstat(&p).map(|_| ());
            result_of(m, r)
        }
        None => fail(m, 9),
    }
}

/// The data volume, as an iPhone with 128 GB (half of it free) reports
/// it: 4 KB blocks of APFS.
const BLOCK: u64 = 4096;
const BLOCKS: u64 = (128 << 30) / BLOCK;
const FREE_BLOCKS: u64 = BLOCKS / 2;

/// Fills a Darwin `struct statfs` (the 64-bit-inode layout, 2168 bytes).
fn write_statfs(p: u64) {
    // SAFETY: the caller passes a `struct statfs *`.
    unsafe {
        std::ptr::write_bytes(p as *mut u8, 0, 2168);
        mem::write(p, BLOCK as u32); // f_bsize
        mem::write(p + 4, (1u32 << 20) as i32); // f_iosize
        mem::write(p + 8, BLOCKS); // f_blocks
        mem::write(p + 16, FREE_BLOCKS); // f_bfree
        mem::write(p + 24, FREE_BLOCKS); // f_bavail
        mem::write(p + 32, BLOCKS); // f_files
        mem::write(p + 40, FREE_BLOCKS); // f_ffree
        mem::write(p + 48, 0x0100_0004u32); // f_fsid
        mem::write(p + 56, 501u32); // f_owner
        mem::write(p + 60, 0x1au32); // f_type: APFS
        mem::write(p + 64, 0x0480_9080u32); // f_flags: local, journaled, ...
        for (offset, text) in [
            (72u64, "apfs"),
            (88, "/private/var"),
            (1112, "/dev/disk0s1s2"),
        ] {
            std::ptr::copy_nonoverlapping(text.as_ptr(), (p + offset) as *mut u8, text.len());
        }
    }
}

/// Fills a Darwin `struct statvfs` (64 bytes).
fn write_statvfs(p: u64) {
    // SAFETY: the caller passes a `struct statvfs *`.
    unsafe {
        std::ptr::write_bytes(p as *mut u8, 0, 64);
        mem::write(p, BLOCK); // f_bsize
        mem::write(p + 8, BLOCK); // f_frsize
        mem::write(p + 16, BLOCKS as u32); // f_blocks
        mem::write(p + 20, FREE_BLOCKS as u32); // f_bfree
        mem::write(p + 24, FREE_BLOCKS as u32); // f_bavail
        mem::write(p + 28, BLOCKS as u32); // f_files
        mem::write(p + 32, FREE_BLOCKS as u32); // f_ffree
        mem::write(p + 36, FREE_BLOCKS as u32); // f_favail
        mem::write(p + 40, 0x0100_0004u64); // f_fsid
        mem::write(p + 48, 0u64); // f_flag
        mem::write(p + 56, 255u64); // f_namemax
    }
}
