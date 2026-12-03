//! Files: how the runtime reads and writes the app's bundle, its data
//! container and anything else it opens by path.
//!
//! Paths are host paths. The runtime keeps Darwin's semantics (errno
//! values, `struct stat`, `O_*` flags) on its side, so a host only maps
//! plain file operations onto its own file system.

use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};

use super::names::{decode, from_host, to_host};

/// How to open a file, as `open(2)` and `fopen(3)` ask for it.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct OpenOptions {
    pub read: bool,
    pub write: bool,
    pub append: bool,
    pub truncate: bool,
    /// Create the file if it doesn't exist.
    pub create: bool,
    /// Create the file, failing if it exists (`O_EXCL`).
    pub create_new: bool,
}

impl OpenOptions {
    fn std(&self) -> std::fs::OpenOptions {
        let mut o = std::fs::OpenOptions::new();
        // Rust won't create a file without write access, which
        // `open(path, O_RDONLY | O_CREAT)` asks for.
        let creates = self.create || self.create_new;
        o.read(self.read)
            .write(self.write || (creates && !self.append))
            .append(self.append)
            .truncate(self.truncate)
            .create(self.create)
            .create_new(self.create_new);
        #[cfg(windows)]
        if self.append {
            // Windows' append-only handles can't be truncated or written
            // anywhere but the end, and `ftruncate` on an `O_APPEND` file
            // works on Darwin. Open for writing and append in
            // [`AppendFile`] instead.
            use std::os::windows::fs::OpenOptionsExt;
            const GENERIC_READ: u32 = 0x8000_0000;
            const GENERIC_WRITE: u32 = 0x4000_0000;
            o.append(false).write(true).access_mode(if self.read {
                GENERIC_READ | GENERIC_WRITE
            } else {
                GENERIC_WRITE
            });
        }
        o
    }
}

/// A file opened with `O_APPEND` on Windows: every write goes to the end.
#[cfg(windows)]
struct AppendFile(std::fs::File);

#[cfg(windows)]
impl Read for AppendFile {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }
}

#[cfg(windows)]
impl Write for AppendFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.seek(io::SeekFrom::End(0))?;
        self.0.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

#[cfg(windows)]
impl Seek for AppendFile {
    fn seek(&mut self, pos: io::SeekFrom) -> io::Result<u64> {
        self.0.seek(pos)
    }
}

#[cfg(windows)]
impl File for AppendFile {
    fn stat(&self) -> io::Result<Stat> {
        File::stat(&self.0)
    }
    fn set_len(&self, len: u64) -> io::Result<()> {
        self.0.set_len(len)
    }
    fn try_clone(&self) -> io::Result<Box<dyn File>> {
        Ok(Box::new(AppendFile(self.0.try_clone()?)))
    }
}

/// What kind of entry a path names.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    #[default]
    File,
    Directory,
    Symlink,
}

/// A time as seconds and nanoseconds since the Unix epoch.
pub type Time = (i64, i64);

/// What `stat` reports about a file. Hosts without inodes, owners or
/// permission bits give plausible stand-ins, as [`Stat::from_metadata`]
/// does on Windows.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stat {
    pub kind: Kind,
    pub len: u64,
    /// Permission bits (`0o7777`).
    pub mode: u16,
    pub inode: u64,
    pub links: u16,
    pub uid: u32,
    pub gid: u32,
    pub accessed: Time,
    pub modified: Time,
    pub changed: Time,
}

impl Stat {
    /// A [`Stat`] from the standard library's metadata.
    pub fn from_metadata(md: &std::fs::Metadata) -> Stat {
        let kind = if md.is_dir() {
            Kind::Directory
        } else if md.file_type().is_symlink() {
            Kind::Symlink
        } else {
            Kind::File
        };
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            Stat {
                kind,
                len: md.len(),
                mode: (md.mode() & 0o7777) as u16,
                inode: md.ino(),
                links: md.nlink() as u16,
                uid: md.uid(),
                gid: md.gid(),
                accessed: (md.atime(), md.atime_nsec()),
                modified: (md.mtime(), md.mtime_nsec()),
                changed: (md.ctime(), md.ctime_nsec()),
            }
        }
        #[cfg(not(unix))]
        {
            let t = md
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or((0, 0), |d| (d.as_secs() as i64, d.subsec_nanos() as i64));
            Stat {
                kind,
                len: md.len(),
                mode: if md.is_dir() { 0o755 } else { 0o644 },
                inode: 0,
                links: 1,
                uid: 501,
                gid: 501,
                accessed: t,
                modified: t,
                changed: t,
            }
        }
    }
}

/// One entry of a directory listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirEntry {
    pub name: String,
    pub kind: Kind,
    /// The entry's inode number, or 0 where the host has none.
    pub inode: u64,
}

/// An open file.
pub trait File: Read + Write + Seek + Send + Sync {
    fn stat(&self) -> io::Result<Stat>;
    fn set_len(&self, len: u64) -> io::Result<()>;
    /// Another handle on the same open file, sharing its position, as
    /// `dup` gives.
    fn try_clone(&self) -> io::Result<Box<dyn File>>;
}

impl File for std::fs::File {
    fn stat(&self) -> io::Result<Stat> {
        self.metadata().map(|md| Stat::from_metadata(&md))
    }
    fn set_len(&self, len: u64) -> io::Result<()> {
        std::fs::File::set_len(self, len)
    }
    fn try_clone(&self) -> io::Result<Box<dyn File>> {
        Ok(Box::new(std::fs::File::try_clone(self)?))
    }
}

/// The file system, as the runtime uses it.
pub trait Files: Send + Sync {
    fn open(&self, path: &Path, options: OpenOptions) -> io::Result<Box<dyn File>> {
        #[cfg(windows)]
        if options.append {
            return Ok(Box::new(AppendFile(options.std().open(to_host(path))?)));
        }
        Ok(Box::new(options.std().open(to_host(path))?))
    }
    /// What a path names, following symlinks.
    fn stat(&self, path: &Path) -> io::Result<Stat> {
        std::fs::metadata(to_host(path)).map(|md| Stat::from_metadata(&md))
    }
    /// What a path names, not following a final symlink.
    fn lstat(&self, path: &Path) -> io::Result<Stat> {
        std::fs::symlink_metadata(to_host(path)).map(|md| Stat::from_metadata(&md))
    }
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.open(
            path,
            OpenOptions {
                read: true,
                ..OpenOptions::default()
            },
        )?
        .read_to_end(&mut bytes)?;
        Ok(bytes)
    }
    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.open(
            path,
            OpenOptions {
                write: true,
                create: true,
                truncate: true,
                ..OpenOptions::default()
            },
        )?
        .write_all(bytes)
    }
    /// The entries of a directory, without `.` and `..`, in the host's
    /// order.
    fn read_dir(&self, path: &Path) -> io::Result<Vec<DirEntry>> {
        let mut entries = Vec::new();
        for (i, e) in std::fs::read_dir(to_host(path))?.enumerate() {
            let e = e?;
            let ft = e.file_type()?;
            let kind = if ft.is_dir() {
                Kind::Directory
            } else if ft.is_symlink() {
                Kind::Symlink
            } else {
                Kind::File
            };
            #[cfg(unix)]
            let inode = {
                use std::os::unix::fs::DirEntryExt;
                e.ino()
            };
            #[cfg(not(unix))]
            let inode = i as u64 + 3;
            let _ = i;
            entries.push(DirEntry {
                name: decode(&e.file_name().to_string_lossy()).into_owned(),
                kind,
                inode,
            });
        }
        Ok(entries)
    }
    fn create_dir(&self, path: &Path) -> io::Result<()> {
        std::fs::create_dir(to_host(path))
    }
    fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        std::fs::create_dir_all(to_host(path))
    }
    fn remove_file(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_file(to_host(path))
    }
    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_dir(to_host(path))
    }
    fn remove_dir_all(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_dir_all(to_host(path))
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        std::fs::rename(to_host(from), to_host(to))
    }
    fn read_link(&self, path: &Path) -> io::Result<PathBuf> {
        std::fs::read_link(to_host(path)).map(from_host)
    }
    /// Makes `link` a symlink to `target`. On Windows that takes
    /// Developer Mode or the symlink privilege, and fails with
    /// `PermissionDenied` without them; the default fails with
    /// `Unsupported` on hosts whose `std` has no symlinks.
    fn symlink(&self, target: &Path, link: &Path) -> io::Result<()> {
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(target, link)
        }
        #[cfg(windows)]
        {
            // Windows needs to know whether the target is a directory;
            // a relative target is relative to the link's folder.
            let (target, link) = (to_host(target), to_host(link));
            let resolved = link.parent().unwrap_or(Path::new("")).join(&target);
            if resolved.is_dir() {
                std::os::windows::fs::symlink_dir(&target, &link)
            } else {
                std::os::windows::fs::symlink_file(&target, &link)
            }
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = (target, link);
            Err(io::ErrorKind::Unsupported.into())
        }
    }
    /// The absolute path with symlinks, `.` and `..` resolved.
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        std::fs::canonicalize(to_host(path)).map(from_host)
    }
}

/// [`Files`] on the standard library.
#[derive(Debug, Default, Clone, Copy)]
pub struct StdFiles;

impl Files for StdFiles {}

/// Whether `path` names anything in the installed host's file system,
/// following symlinks.
pub fn exists(path: &Path) -> bool {
    super::files().stat(path).is_ok()
}

/// Whether `path` names a directory, following symlinks.
pub fn is_dir(path: &Path) -> bool {
    super::files()
        .stat(path)
        .is_ok_and(|s| s.kind == Kind::Directory)
}

/// Whether `path` names a file, following symlinks.
pub fn is_file(path: &Path) -> bool {
    super::files()
        .stat(path)
        .is_ok_and(|s| s.kind == Kind::File)
}

/// The property list at `path`, read through the installed host.
pub fn read_plist(path: &Path) -> Option<plist::Value> {
    let bytes = super::files().read(path).ok()?;
    plist::Value::from_reader(io::Cursor::new(bytes)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn std_files_round_trip() {
        let dir = std::env::temp_dir().join(format!("cerise-files-{}", std::process::id()));
        let files = StdFiles;
        files.create_dir_all(&dir.join("a/b")).unwrap();
        files.write(&dir.join("a/b/f.txt"), b"hello").unwrap();
        assert_eq!(files.read(&dir.join("a/b/f.txt")).unwrap(), b"hello");
        let st = files.stat(&dir.join("a/b/f.txt")).unwrap();
        assert_eq!((st.kind, st.len), (Kind::File, 5));
        assert_eq!(files.stat(&dir.join("a")).unwrap().kind, Kind::Directory);
        let names: Vec<_> = files
            .read_dir(&dir.join("a/b"))
            .unwrap()
            .into_iter()
            .map(|e| e.name)
            .collect();
        assert_eq!(names, ["f.txt"]);
        let mut f = files
            .open(
                &dir.join("a/b/f.txt"),
                OpenOptions {
                    read: true,
                    write: true,
                    ..OpenOptions::default()
                },
            )
            .unwrap();
        f.set_len(2).unwrap();
        let mut s = String::new();
        f.read_to_string(&mut s).unwrap();
        assert_eq!(s, "he");
        files.remove_dir_all(&dir).unwrap();
        assert!(files.stat(&dir).is_err());
    }

    #[test]
    fn names_windows_refuses_round_trip() {
        let root = std::env::temp_dir().join(format!("cerise-names-{}", std::process::id()));
        // Joined as strings, as an app's paths arrive: on Windows,
        // `Path::join("a:b")` reads `a:` as a drive.
        struct Dir(PathBuf);
        impl Dir {
            fn join(&self, name: &str) -> PathBuf {
                PathBuf::from(format!("{}/{name}", self.0.display()))
            }
        }
        let dir = Dir(root.clone());
        let files = StdFiles;
        files.create_dir_all(&dir.join("what?")).unwrap();
        let mut want = vec!["a:b", "NUL.txt", "con", "end.", "what?"];
        for name in &want[..4] {
            files.write(&dir.join(name), name.as_bytes()).unwrap();
            assert_eq!(files.read(&dir.join(name)).unwrap(), name.as_bytes());
        }
        files
            .rename(&dir.join("con"), &dir.join("what?/aux"))
            .unwrap();
        want.retain(|n| *n != "con");
        let mut names: Vec<_> = files
            .read_dir(&root)
            .unwrap()
            .into_iter()
            .map(|e| e.name)
            .collect();
        names.sort();
        want.sort();
        assert_eq!(names, want);
        assert_eq!(
            files.stat(&dir.join("what?")).unwrap().kind,
            Kind::Directory
        );
        assert_eq!(files.read(&dir.join("what?/aux")).unwrap(), b"con");
        let canonical = files.canonicalize(&dir.join("what?/aux")).unwrap();
        assert_eq!(canonical.file_name().unwrap(), "aux");
        assert_eq!(canonical.parent().unwrap().file_name().unwrap(), "what?");
        files.remove_dir_all(&root).unwrap();
    }
}
