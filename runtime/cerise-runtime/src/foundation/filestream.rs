//! NSInputStream and NSOutputStream over files and memory: the streams
//! `+outputStreamToFileAtPath:append:`, `+outputStreamWithURL:append:`,
//! `+outputStreamToMemory`, `+inputStreamWithFileAtPath:`,
//! `+inputStreamWithURL:` and `+inputStreamWithData:` make, and their
//! `init` forms. Reads and writes happen at once, as on a file.

use cerise_abi::{HostFn, Machine, Result};

use super::{data, string_value};
use crate::libsystem::posix::fdio;
use crate::objc::{self, Class, Id, Payload};

// NSStreamStatus.
const NOT_OPEN: u64 = 0;
const OPEN: u64 = 2;
const AT_END: u64 = 5;
const CLOSED: u64 = 6;
const ERROR: u64 = 7;

const O_RDONLY: u64 = 0;
const O_WRONLY: u64 = 1;
const O_APPEND: u64 = 0x8;
const O_CREAT: u64 = 0x200;
const O_TRUNC: u64 = 0x400;

/// Where a stream's bytes come from or go.
#[derive(Default)]
enum Target {
    #[default]
    None,
    File {
        path: String,
        append: bool,
    },
    Memory,
}

#[derive(Default)]
struct FileStream {
    target: Target,
    status: u64,
    fd: Option<i32>,
    /// What a memory stream holds: written to an output stream, or still
    /// to be read from an input stream made from data.
    bytes: Vec<u8>,
    /// How far an input stream made from data has read.
    offset: usize,
}

impl Payload for FileStream {
    fn references(&self) -> Vec<Id> {
        Vec::new()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

/// Runs `f` on `obj`'s stream state. A stream of another class (an app's
/// own subclass, say) has none, and looks like one never opened.
fn with<R>(obj: Id, f: impl FnOnce(&mut FileStream) -> R) -> R {
    let mut f = Some(f);
    if let Some(r) = objc::try_payload(obj, |s: &mut FileStream| (f.take().unwrap())(s)) {
        return r;
    }
    match f.take() {
        Some(f) => f(&mut FileStream::default()),
        None => unreachable!("try_payload returned None after calling f"),
    }
}

fn set_target(obj: Id, target: Target, bytes: Vec<u8>) -> Id {
    objc::payload(obj, |s: &mut FileStream| {
        s.target = target;
        s.bytes = bytes;
    });
    obj
}

crate::process_local! {
    /// The concrete input and output stream classes, which carry a
    /// `FileStream`: NSInputStream and NSOutputStream themselves have no
    /// room for one, as the socket streams have their own.
    static CLASSES: crate::process::Cell<(Class, Class)> = const { crate::process::Cell::new((0, 0)) };
}

/// A new autoreleased stream: an output stream if `output`.
fn make(output: bool, target: Target, bytes: Vec<u8>) -> Id {
    objc::autorelease(make_owned(output, target, bytes))
}

/// A new stream with a retain count of one.
fn make_owned(output: bool, target: Target, bytes: Vec<u8>) -> Id {
    let (input_cls, output_cls) = CLASSES.with(|c| c.get());
    let cls = if output { output_cls } else { input_cls };
    set_target(objc::create_instance(cls), target, bytes)
}

/// An `init…` form: as in a class cluster, the stream `alloc` made is
/// released for a concrete one.
fn init(m: &mut dyn Machine, output: bool, target: Target, bytes: Vec<u8>) -> Result<()> {
    let obj = m.x(0);
    objc::release(m, obj)?;
    ret(m, make_owned(output, target, bytes))
}

fn url_path(url: Id) -> Option<String> {
    if url == 0 {
        return None;
    }
    super::url::file_path(url).filter(|_| super::url::url_string(url).starts_with("file:"))
}

fn file_target(path: Option<String>, append: bool) -> Target {
    match path {
        Some(path) => Target::File {
            path: crate::libsystem::cwd::absolute(&path),
            append,
        },
        None => Target::None,
    }
}

fn open(obj: Id, output: bool) {
    with(obj, |s| {
        if s.status != NOT_OPEN {
            return;
        }
        s.status = match &s.target {
            Target::File { path, append } => {
                let flags = if output {
                    O_WRONLY | O_CREAT | if *append { O_APPEND } else { O_TRUNC }
                } else {
                    O_RDONLY
                };
                match fdio::open(path, flags) {
                    Ok(fd) => {
                        s.fd = Some(fd);
                        OPEN
                    }
                    Err(_) => ERROR,
                }
            }
            Target::Memory => OPEN,
            Target::None => ERROR,
        };
    });
}

fn close(obj: Id) {
    with(obj, |s| {
        if let Some(fd) = s.fd.take() {
            fdio::close(fd);
        }
        if s.status != NOT_OPEN {
            s.status = CLOSED;
        }
    });
}

/// `write:maxLength:`: the bytes written, or -1 if the stream isn't open.
fn write(m: &mut dyn Machine) -> Result<()> {
    let (obj, p, n) = (m.x(0), m.x(2), m.x(3) as usize);
    let bytes = if n == 0 || p == 0 {
        Vec::new()
    } else {
        // SAFETY: the caller passes `n` readable bytes.
        unsafe { crate::mem::bytes(p, n) }
    };
    let written = with(obj, |s| {
        if s.status != OPEN {
            return -1i64;
        }
        match (&s.target, s.fd) {
            (Target::Memory, _) => {
                s.bytes.extend_from_slice(&bytes);
                bytes.len() as i64
            }
            (_, Some(fd)) => match fdio::write(fd, &bytes) {
                Ok(()) => bytes.len() as i64,
                Err(_) => {
                    s.status = ERROR;
                    -1
                }
            },
            _ => -1,
        }
    });
    ret(m, written as u64)
}

/// `read:maxLength:`: the bytes read, 0 at the end, or -1 if not open.
fn read(m: &mut dyn Machine) -> Result<()> {
    let (obj, p, n) = (m.x(0), m.x(2), m.x(3) as usize);
    let got: Option<Vec<u8>> = with(obj, |s| {
        if s.status != OPEN && s.status != AT_END {
            return None;
        }
        let got = match (&s.target, s.fd) {
            (Target::Memory, _) => {
                let end = (s.offset + n).min(s.bytes.len());
                let v = s.bytes[s.offset..end].to_vec();
                s.offset = end;
                v
            }
            (_, Some(fd)) => fdio::read(fd, Some(n)).unwrap_or_default(),
            _ => return None,
        };
        if got.is_empty() {
            s.status = AT_END;
        }
        Some(got)
    });
    let Some(got) = got else {
        return ret(m, u64::MAX);
    };
    if p != 0 {
        // SAFETY: the caller passes room for `n` bytes, and `got` has at
        // most `n`.
        unsafe { std::ptr::copy_nonoverlapping(got.as_ptr(), p as *mut u8, got.len()) };
    }
    ret(m, got.len() as u64)
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im};
    let (Some(input_base), Some(output_base)) = (
        objc::class_named("NSInputStream"),
        objc::class_named("NSOutputStream"),
    ) else {
        return;
    };
    let input = objc::define_class("_CeriseFileInputStream", Some(input_base), true);
    let output = objc::define_class("_CeriseFileOutputStream", Some(output_base), true);
    CLASSES.with(|c| c.set((input, output)));

    for (sel, f) in [
        (
            "outputStreamToFileAtPath:append:",
            (|m: &mut dyn Machine| {
                let (path, append) = (string_value(m.x(2)), m.x(3) & 0xff != 0);
                ret(m, make(true, file_target(path, append), Vec::new()))
            }) as HostFn,
        ),
        ("outputStreamWithURL:append:", |m| {
            let (path, append) = (url_path(m.x(2)), m.x(3) & 0xff != 0);
            ret(m, make(true, file_target(path, append), Vec::new()))
        }),
        ("outputStreamToMemory", |m| {
            ret(m, make(true, Target::Memory, Vec::new()))
        }),
    ] {
        cm(output_base, sel, f);
    }
    for (sel, f) in [
        (
            "initToFileAtPath:append:",
            (|m: &mut dyn Machine| {
                let (path, append) = (string_value(m.x(2)), m.x(3) & 0xff != 0);
                init(m, true, file_target(path, append), Vec::new())
            }) as HostFn,
        ),
        ("initWithURL:append:", |m| {
            let (path, append) = (url_path(m.x(2)), m.x(3) & 0xff != 0);
            init(m, true, file_target(path, append), Vec::new())
        }),
        ("initToMemory", |m| {
            init(m, true, Target::Memory, Vec::new())
        }),
        ("open", |m| {
            open(m.x(0), true);
            Ok(())
        }),
        ("write:maxLength:", write),
        ("hasSpaceAvailable", |m| {
            let open = with(m.x(0), |s| s.status == OPEN);
            ret(m, open as u64)
        }),
        // The bytes written to a memory stream.
        ("propertyForKey:", |m| {
            let (obj, key) = (m.x(0), string_value(m.x(2)));
            if key.as_deref() != Some("NSStreamDataWrittenToMemoryStreamKey") {
                return ret(m, 0);
            }
            let bytes = with(obj, |s| {
                matches!(s.target, Target::Memory).then(|| s.bytes.clone())
            });
            ret(m, bytes.map_or(0, |b| data::data(&b)))
        }),
    ] {
        im(output_base, sel, f);
        im(output, sel, f);
    }

    for (sel, f) in [
        (
            "inputStreamWithFileAtPath:",
            (|m: &mut dyn Machine| {
                let path = string_value(m.x(2));
                ret(m, make(false, file_target(path, false), Vec::new()))
            }) as HostFn,
        ),
        ("inputStreamWithURL:", |m| {
            let path = url_path(m.x(2));
            ret(m, make(false, file_target(path, false), Vec::new()))
        }),
        ("inputStreamWithData:", |m| {
            let d = m.x(2);
            let bytes = data::bytes(m, d)?;
            ret(m, make(false, Target::Memory, bytes))
        }),
    ] {
        cm(input_base, sel, f);
    }
    for (sel, f) in [
        (
            "initWithFileAtPath:",
            (|m: &mut dyn Machine| {
                let path = string_value(m.x(2));
                init(m, false, file_target(path, false), Vec::new())
            }) as HostFn,
        ),
        ("initWithURL:", |m| {
            let path = url_path(m.x(2));
            init(m, false, file_target(path, false), Vec::new())
        }),
        ("initWithData:", |m| {
            let d = m.x(2);
            let bytes = data::bytes(m, d)?;
            init(m, false, Target::Memory, bytes)
        }),
        ("open", |m| {
            open(m.x(0), false);
            Ok(())
        }),
        ("read:maxLength:", read),
        ("hasBytesAvailable", |m| {
            let v = with(m.x(0), |s| match s.target {
                Target::Memory => s.status == OPEN && s.offset < s.bytes.len(),
                _ => s.status == OPEN,
            });
            ret(m, v as u64)
        }),
        ("getBuffer:length:", |m| ret(m, 0)),
    ] {
        im(input_base, sel, f);
        im(input, sel, f);
    }

    for cls in [input_base, output_base, input, output] {
        for (sel, f) in [
            (
                "close",
                (|m: &mut dyn Machine| {
                    close(m.x(0));
                    Ok(())
                }) as HostFn,
            ),
            ("streamStatus", |m| {
                let v = with(m.x(0), |s| s.status);
                ret(m, v)
            }),
            ("streamError", |m| ret(m, 0)),
            ("scheduleInRunLoop:forMode:", |_| Ok(())),
            ("removeFromRunLoop:forMode:", |_| Ok(())),
            ("setProperty:forKey:", |m| ret(m, 0)),
        ] {
            im(cls, sel, f);
        }
    }
    // The delegate is kept but never called: these streams have no events.
    for cls in [input_base, output_base] {
        super::props::objects(cls, &["delegate"]);
    }
}
