//! NSFileHandle over the runtime's file descriptors: opening by path or
//! URL, reading, writing, seeking, truncating and closing, with the
//! throwing (`error:`) forms reporting POSIX errors.

use std::io::SeekFrom;

use cerise_abi::{HostFn, Machine, Result};

use super::{data, error, props, string_value};
use crate::libsystem::posix::fdio;
use crate::objc::{self, Class, Id};

const O_RDONLY: u64 = 0;
const O_WRONLY: u64 = 1;
const O_RDWR: u64 = 2;

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn fd_of(obj: Id) -> i32 {
    props::get(obj, "fileDescriptor") as i32
}

/// A new autoreleased handle of class `cls` for `fd`.
fn handle(cls: Class, fd: i32, close_on_dealloc: bool) -> Id {
    let obj = objc::create_instance(cls);
    props::set_raw(obj, "fileDescriptor", fd as u32 as u64);
    props::set_raw(obj, "closeOnDealloc", close_on_dealloc as u64);
    objc::autorelease(obj)
}

/// Stores an NSError for `errno` at `out` (an `NSError **`), if given.
fn set_error(m: &mut dyn Machine, out: u64, errno: u64) -> Result<()> {
    if out != 0 {
        let e = error::error(m, error::POSIX_DOMAIN, errno as i64, None)?;
        // SAFETY: an `NSError **`.
        unsafe { crate::mem::write(out, objc::autorelease(e)) };
    }
    Ok(())
}

/// Opens `path` for `+fileHandleFor…AtPath:`: nil if it can't be opened.
fn open_at_path(m: &mut dyn Machine, flags: u64) -> Result<()> {
    let (cls, path) = (m.x(0), string_value(m.x(2)).unwrap_or_default());
    let path = crate::libsystem::cwd::absolute(&path);
    match fdio::open(&path, flags) {
        Ok(fd) => ret(m, handle(cls, fd, true)),
        Err(_) => ret(m, 0),
    }
}

/// Opens a file URL for `+fileHandleFor…URL:error:`.
fn open_url(m: &mut dyn Machine, flags: u64) -> Result<()> {
    let (cls, url, out) = (m.x(0), m.x(2), m.x(3));
    let path = if url != 0 {
        let p = objc::send(m, url, "path", &[])?;
        string_value(p)
    } else {
        None
    };
    let Some(path) = path else {
        set_error(m, out, 2)?;
        return ret(m, 0);
    };
    match fdio::open(&path, flags) {
        Ok(fd) => ret(m, handle(cls, fd, true)),
        Err(e) => {
            set_error(m, out, e)?;
            ret(m, 0)
        }
    }
}

/// Reads `max` bytes (or to the end) as autoreleased NSData; on failure
/// an error at `out` (if any) and nil.
fn read(m: &mut dyn Machine, obj: Id, max: Option<usize>, out: Option<u64>) -> Result<()> {
    match fdio::read(fd_of(obj), max) {
        Ok(bytes) => ret(m, data::data(&bytes)),
        Err(e) => match out {
            Some(out) => {
                set_error(m, out, e)?;
                ret(m, 0)
            }
            // The non-throwing forms raise on iOS; an empty result is the
            // closest without exceptions from here.
            None => ret(m, data::data(&[])),
        },
    }
}

fn seek(m: &mut dyn Machine, obj: Id, to: SeekFrom, out: Option<u64>) -> Result<Option<u64>> {
    match fdio::seek(fd_of(obj), to) {
        Ok(v) => Ok(Some(v)),
        Err(e) => {
            if let Some(out) = out {
                set_error(m, out, e)?;
            }
            Ok(None)
        }
    }
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSFileHandle", Some(nsobject), true);
    props::scalars(
        cls,
        &[("fileDescriptor", u32::MAX as u64), ("closeOnDealloc", 0)],
    );
    props::objects(cls, &["readabilityHandler", "writeabilityHandler"]);

    for (sel, f) in [
        (
            "fileHandleForReadingAtPath:",
            (|m: &mut dyn Machine| open_at_path(m, O_RDONLY)) as HostFn,
        ),
        ("fileHandleForWritingAtPath:", |m| open_at_path(m, O_WRONLY)),
        ("fileHandleForUpdatingAtPath:", |m| open_at_path(m, O_RDWR)),
        ("fileHandleForReadingFromURL:error:", |m| {
            open_url(m, O_RDONLY)
        }),
        ("fileHandleForWritingToURL:error:", |m| {
            open_url(m, O_WRONLY)
        }),
        ("fileHandleForUpdatingURL:error:", |m| open_url(m, O_RDWR)),
        ("fileHandleWithStandardInput", |m| {
            let cls = m.x(0);
            ret(m, handle(cls, 0, false))
        }),
        ("fileHandleWithStandardOutput", |m| {
            let cls = m.x(0);
            ret(m, handle(cls, 1, false))
        }),
        ("fileHandleWithStandardError", |m| {
            let cls = m.x(0);
            ret(m, handle(cls, 2, false))
        }),
        ("fileHandleWithNullDevice", |m| {
            let cls = m.x(0);
            match fdio::open("/dev/null", O_RDWR) {
                Ok(fd) => ret(m, handle(cls, fd, true)),
                Err(_) => ret(m, handle(cls, -1, false)),
            }
        }),
    ] {
        cm(cls, sel, f);
    }

    for (sel, f) in [
        (
            "initWithFileDescriptor:",
            (|m: &mut dyn Machine| {
                let (obj, fd) = (m.x(0), m.x(2));
                props::set_raw(obj, "fileDescriptor", fd as u32 as u64);
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithFileDescriptor:closeOnDealloc:", |m| {
            let (obj, fd, close) = (m.x(0), m.x(2), m.x(3) & 0xff);
            props::set_raw(obj, "fileDescriptor", fd as u32 as u64);
            props::set_raw(obj, "closeOnDealloc", close);
            ret(m, obj)
        }),
        ("readDataToEndOfFile", |m| {
            let obj = m.x(0);
            read(m, obj, None, None)
        }),
        ("availableData", |m| {
            let obj = m.x(0);
            read(m, obj, None, None)
        }),
        ("readDataToEndOfFileAndReturnError:", |m| {
            let (obj, out) = (m.x(0), m.x(2));
            read(m, obj, None, Some(out))
        }),
        ("readDataOfLength:", |m| {
            let (obj, n) = (m.x(0), m.x(2) as usize);
            read(m, obj, Some(n), None)
        }),
        ("readDataUpToLength:error:", |m| {
            let (obj, n, out) = (m.x(0), m.x(2) as usize, m.x(3));
            read(m, obj, Some(n), Some(out))
        }),
        ("writeData:", |m| {
            let (obj, d) = (m.x(0), m.x(2));
            let bytes = data::bytes(m, d)?;
            let _ = fdio::write(fd_of(obj), &bytes);
            Ok(())
        }),
        ("writeData:error:", |m| {
            let (obj, d, out) = (m.x(0), m.x(2), m.x(3));
            let bytes = data::bytes(m, d)?;
            match fdio::write(fd_of(obj), &bytes) {
                Ok(()) => ret(m, 1),
                Err(e) => {
                    set_error(m, out, e)?;
                    ret(m, 0)
                }
            }
        }),
        ("offsetInFile", |m| {
            let obj = m.x(0);
            let v = seek(m, obj, SeekFrom::Current(0), None)?.unwrap_or(0);
            ret(m, v)
        }),
        ("getOffset:error:", |m| {
            let (obj, p, out) = (m.x(0), m.x(2), m.x(3));
            match seek(m, obj, SeekFrom::Current(0), Some(out))? {
                Some(v) => {
                    // SAFETY: an `unsigned long long *`.
                    unsafe { crate::mem::write(p, v) };
                    ret(m, 1)
                }
                None => ret(m, 0),
            }
        }),
        ("seekToEndOfFile", |m| {
            let obj = m.x(0);
            let v = seek(m, obj, SeekFrom::End(0), None)?.unwrap_or(0);
            ret(m, v)
        }),
        ("seekToEndReturningOffset:error:", |m| {
            let (obj, p, out) = (m.x(0), m.x(2), m.x(3));
            match seek(m, obj, SeekFrom::End(0), Some(out))? {
                Some(v) => {
                    if p != 0 {
                        // SAFETY: an `unsigned long long *`.
                        unsafe { crate::mem::write(p, v) };
                    }
                    ret(m, 1)
                }
                None => ret(m, 0),
            }
        }),
        ("seekToFileOffset:", |m| {
            let (obj, off) = (m.x(0), m.x(2));
            seek(m, obj, SeekFrom::Start(off), None)?;
            Ok(())
        }),
        ("seekToOffset:error:", |m| {
            let (obj, off, out) = (m.x(0), m.x(2), m.x(3));
            let ok = seek(m, obj, SeekFrom::Start(off), Some(out))?.is_some();
            ret(m, ok as u64)
        }),
        ("truncateFileAtOffset:", |m| {
            let (obj, off) = (m.x(0), m.x(2));
            let fd = fd_of(obj);
            let _ = fdio::truncate(fd, off);
            let _ = fdio::seek(fd, SeekFrom::Start(off));
            Ok(())
        }),
        ("truncateAtOffset:error:", |m| {
            let (obj, off, out) = (m.x(0), m.x(2), m.x(3));
            let fd = fd_of(obj);
            match fdio::truncate(fd, off).and_then(|_| fdio::seek(fd, SeekFrom::Start(off))) {
                Ok(_) => ret(m, 1),
                Err(e) => {
                    set_error(m, out, e)?;
                    ret(m, 0)
                }
            }
        }),
        ("synchronizeFile", |_| Ok(())),
        ("synchronizeAndReturnError:", |m| ret(m, 1)),
        ("closeFile", |m| {
            let obj = m.x(0);
            fdio::close(fd_of(obj));
            props::set_raw(obj, "fileDescriptor", u32::MAX as u64);
            Ok(())
        }),
        ("closeAndReturnError:", |m| {
            let obj = m.x(0);
            fdio::close(fd_of(obj));
            props::set_raw(obj, "fileDescriptor", u32::MAX as u64);
            ret(m, 1)
        }),
    ] {
        im(cls, sel, f);
    }
}
