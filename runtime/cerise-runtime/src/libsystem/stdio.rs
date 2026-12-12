//! `<stdio.h>`. `stdout` and `stderr` go to the front end's log a line at
//! a time; `fopen` opens host files (an app's paths are host paths).

use crate::process::RefCell;
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom, Write};

use cerise_abi::{HostFn, Machine, Result};

use super::format::{c_bytes, printf, scanf};
use super::process::set_errno;
use super::{ret, ret_i, VaList};
use crate::mem;

const EOF: i64 = -1;
const ENOENT: u64 = 2;
const EBADF: u64 = 9;
/// `FILE` is opaque to app code; this is room for Apple's layout anyway.
const FILE_SIZE: usize = 152;

enum Kind {
    Log,
    Input,
    File(Box<dyn crate::host::files::File>),
}

struct Stream {
    kind: Kind,
    fd: i32,
    /// Output not yet logged: the start of an unfinished line.
    pending: Vec<u8>,
    /// Bytes pushed back with `ungetc`, read before the file.
    unread: Vec<u8>,
    eof: bool,
    error: bool,
}

impl Stream {
    fn new(kind: Kind, fd: i32) -> Stream {
        Stream {
            kind,
            fd,
            pending: Vec::new(),
            unread: Vec::new(),
            eof: false,
            error: false,
        }
    }

    fn write(&mut self, bytes: &[u8]) -> bool {
        match &mut self.kind {
            Kind::Log => {
                self.pending.extend_from_slice(bytes);
                while let Some(i) = self.pending.iter().position(|&b| b == b'\n') {
                    let line: Vec<u8> = self.pending.drain(..=i).collect();
                    crate::env::log(&String::from_utf8_lossy(&line[..i]));
                }
                true
            }
            Kind::Input => false,
            Kind::File(f) => f.write_all(bytes).is_ok(),
        }
    }

    fn flush(&mut self) {
        match &mut self.kind {
            Kind::Log if !self.pending.is_empty() => {
                let line = std::mem::take(&mut self.pending);
                crate::env::log(&String::from_utf8_lossy(&line));
            }
            Kind::File(f) => {
                let _ = f.flush();
            }
            _ => {}
        }
    }

    fn read(&mut self, buf: &mut [u8]) -> usize {
        let mut n = 0;
        while n < buf.len() {
            match self.unread.pop() {
                Some(b) => {
                    buf[n] = b;
                    n += 1;
                }
                None => break,
            }
        }
        if let Kind::File(f) = &mut self.kind {
            while n < buf.len() {
                match f.read(&mut buf[n..]) {
                    Ok(0) => break,
                    Ok(k) => n += k,
                    Err(_) => {
                        self.error = true;
                        break;
                    }
                }
            }
        }
        if n < buf.len() {
            self.eof = true;
        }
        n
    }
}

struct Files {
    streams: HashMap<u64, Stream>,
    /// `stdin`, `stdout`, `stderr`.
    standard: [u64; 3],
    /// The `__stdinp`, `__stdoutp`, `__stderrp` variables.
    variables: [u64; 3],
    next_fd: i32,
}

crate::process_local! {
    static FILES: RefCell<Files> = RefCell::new({
        let standard = [mem::leak(FILE_SIZE), mem::leak(FILE_SIZE), mem::leak(FILE_SIZE)];
        let variables = standard.map(|f| {
            let p = mem::leak(8);
            // SAFETY: fresh 8-byte allocation.
            unsafe { mem::write(p, f) };
            p
        });
        let mut files = Files { streams: HashMap::new(), standard, variables, next_fd: 3 };
        files.open_standard();
        files
    });
}

impl Files {
    fn open_standard(&mut self) {
        let [i, o, e] = self.standard;
        self.streams.insert(i, Stream::new(Kind::Input, 0));
        self.streams.insert(o, Stream::new(Kind::Log, 1));
        self.streams.insert(e, Stream::new(Kind::Log, 2));
    }
}

/// Runs `f` on the stream `file`, or returns `None` (and sets `EBADF`) if
/// it isn't one.
fn with_stream<R>(file: u64, f: impl FnOnce(&mut Stream) -> R) -> Option<R> {
    let r = FILES.with(|fs| fs.borrow_mut().streams.get_mut(&file).map(f));
    if r.is_none() {
        set_errno(EBADF);
    }
    r
}

/// A new file descriptor number, shared with the descriptors of
/// [`super::posix`].
pub(super) fn allocate_fd() -> i32 {
    FILES.with(|fs| {
        let mut fs = fs.borrow_mut();
        let fd = fs.next_fd;
        fs.next_fd += 1;
        fd
    })
}

/// Writes to `stdout` (1) or `stderr` (2).
pub(super) fn write_standard(fd: i32, bytes: &[u8]) {
    write_to(standard(fd as usize), bytes);
}

pub(super) fn reset() {
    FILES.with(|fs| {
        let mut fs = fs.borrow_mut();
        fs.streams.clear();
        fs.open_standard();
        fs.next_fd = 3;
    });
}

pub(super) fn data() -> Vec<(&'static str, u64)> {
    FILES.with(|fs| {
        let v = fs.borrow().variables;
        vec![
            ("___stdinp", v[0]),
            ("___stdoutp", v[1]),
            ("___stderrp", v[2]),
        ]
    })
}

fn standard(i: usize) -> u64 {
    FILES.with(|fs| fs.borrow().standard[i])
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_fopen", fopen),
        ("_fdopen", fdopen),
        ("_fdopen$DARWIN_EXTSN", fdopen),
        ("_fopen$DARWIN_EXTSN", fopen),
        ("_freopen", freopen),
        ("_fclose", fclose),
        ("_fflush", fflush),
        ("_fileno", fileno),
        ("_flockfile", |_| Ok(())),
        ("_funlockfile", |_| Ok(())),
        ("_setbuf", |_| Ok(())),
        ("_setvbuf", |m| ret(m, 0)),
        ("_fwrite", fwrite),
        ("_fputc", fputc),
        ("_putc", fputc),
        ("_putc_unlocked", fputc),
        ("_putchar", |m| {
            let c = m.x(0);
            put(m, standard(1), c)
        }),
        ("_fputs", fputs),
        ("_puts", puts),
        ("_fread", fread),
        ("_fgetc", fgetc),
        ("_fgets", fgets),
        ("_getc", fgetc),
        ("_getc_unlocked", fgetc),
        ("_ungetc", ungetc),
        ("_getline", getline),
        ("_fseek", fseek),
        ("_fseeko", fseek),
        ("_ftell", ftell),
        ("_ftello", ftell),
        ("_rewind", rewind),
        ("_feof", |m| {
            let r = with_stream(m.x(0), |s| s.eof).unwrap_or(false);
            ret(m, r as u64)
        }),
        ("_ferror", |m| {
            let r = with_stream(m.x(0), |s| s.error).unwrap_or(false);
            ret(m, r as u64)
        }),
        ("_clearerr", |m| {
            with_stream(m.x(0), |s| {
                s.eof = false;
                s.error = false;
            });
            Ok(())
        }),
        ("_remove", remove),
        ("_unlink", remove),
        ("_rename", rename),
        // syslog messages go to the app's log, one line each as NSLog's do,
        // so frameworks' logs are seen (Flutter writes Dart's `print` lines
        // with no newline, which standard error would hold back).
        ("_syslog", |m| {
            let (fmt, va) = (m.x(1), VaList(m.sp()));
            syslog(fmt, va);
            Ok(())
        }),
        ("_vsyslog", |m| {
            let (fmt, va) = (m.x(1), VaList(m.x(2)));
            syslog(fmt, va);
            Ok(())
        }),
        // printf
        ("_printf", |m| {
            let fmt = m.x(0);
            let va = VaList(m.sp());
            print_to(m, standard(1), fmt, va)
        }),
        ("_vprintf", |m| {
            let (fmt, va) = (m.x(0), VaList(m.x(1)));
            print_to(m, standard(1), fmt, va)
        }),
        ("_fprintf", |m| {
            let (f, fmt, va) = (m.x(0), m.x(1), VaList(m.sp()));
            print_to(m, f, fmt, va)
        }),
        ("_vfprintf", |m| {
            let (f, fmt, va) = (m.x(0), m.x(1), VaList(m.x(2)));
            print_to(m, f, fmt, va)
        }),
        ("_snprintf", |m| {
            let (buf, n, fmt, va) = (m.x(0), m.x(1), m.x(2), VaList(m.sp()));
            print_buf(m, buf, Some(n), fmt, va)
        }),
        ("_snprintf_l", |m| {
            let (buf, n, fmt, va) = (m.x(0), m.x(1), m.x(3), VaList(m.sp()));
            print_buf(m, buf, Some(n), fmt, va)
        }),
        ("_vsnprintf", |m| {
            let (buf, n, fmt, va) = (m.x(0), m.x(1), m.x(2), VaList(m.x(3)));
            print_buf(m, buf, Some(n), fmt, va)
        }),
        ("_vsnprintf_l", |m| {
            let (buf, n, fmt, va) = (m.x(0), m.x(1), m.x(3), VaList(m.x(4)));
            print_buf(m, buf, Some(n), fmt, va)
        }),
        ("_sprintf", |m| {
            let (buf, fmt, va) = (m.x(0), m.x(1), VaList(m.sp()));
            print_buf(m, buf, None, fmt, va)
        }),
        // `__sprintf_chk(buf, flag, size, fmt, ...)`: the compiler has
        // checked what it could; the size may be `(size_t)-1`.
        ("___sprintf_chk", |m| {
            let (buf, fmt, va) = (m.x(0), m.x(3), VaList(m.sp()));
            print_buf(m, buf, None, fmt, va)
        }),
        ("_vsprintf", |m| {
            let (buf, fmt, va) = (m.x(0), m.x(1), VaList(m.x(2)));
            print_buf(m, buf, None, fmt, va)
        }),
        ("_asprintf", |m| {
            let (out, fmt, va) = (m.x(0), m.x(1), VaList(m.sp()));
            print_alloc(m, out, fmt, va)
        }),
        ("_asprintf_l", |m| {
            let (out, fmt, va) = (m.x(0), m.x(2), VaList(m.sp()));
            print_alloc(m, out, fmt, va)
        }),
        ("_vasprintf", |m| {
            let (out, fmt, va) = (m.x(0), m.x(1), VaList(m.x(2)));
            print_alloc(m, out, fmt, va)
        }),
        // scanf
        ("_sscanf", |m| {
            let (s, fmt, va) = (m.x(0), m.x(1), VaList(m.sp()));
            scan(m, s, fmt, va)
        }),
        ("_sscanf_l", |m| {
            let (s, fmt, va) = (m.x(0), m.x(2), VaList(m.sp()));
            scan(m, s, fmt, va)
        }),
        ("_vsscanf", |m| {
            let (s, fmt, va) = (m.x(0), m.x(1), VaList(m.x(2)));
            scan(m, s, fmt, va)
        }),
    ]
}

fn fopen(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: C strings.
    let (path, mode) = unsafe { (mem::cstr(m.x(0)), mem::cstr(m.x(1))) };
    let path = super::cwd::absolute(&path);
    let plus = mode.contains('+');
    let mut options = crate::host::files::OpenOptions {
        read: true,
        write: plus,
        ..Default::default()
    };
    match mode.chars().next() {
        Some('r') => {}
        Some('w') => {
            (options.read, options.write) = (plus, true);
            (options.create, options.truncate) = (true, true);
        }
        Some('a') => {
            (options.read, options.append, options.create) = (plus, true, true);
            options.write = true;
        }
        _ => {
            set_errno(22);
            return ret(m, 0);
        }
    };
    options.create_new = mode.contains('x');
    match crate::host::files().open(path.as_ref(), options) {
        Ok(file) => {
            let addr = mem::leak(FILE_SIZE);
            FILES.with(|fs| {
                let mut fs = fs.borrow_mut();
                let fd = fs.next_fd;
                fs.next_fd += 1;
                fs.streams.insert(addr, Stream::new(Kind::File(file), fd));
            });
            ret(m, addr)
        }
        Err(e) => {
            set_errno(match e.kind() {
                std::io::ErrorKind::NotFound => ENOENT,
                std::io::ErrorKind::PermissionDenied => 13,
                std::io::ErrorKind::AlreadyExists => 17,
                _ => 5,
            });
            ret(m, 0)
        }
    }
}

/// `freopen(path, mode, stream)`. The standard streams stay connected to
/// the host's, so reopening one (to /dev/null, say) keeps the stream; any
/// other stream can't be reopened in place.
fn freopen(m: &mut dyn Machine) -> Result<()> {
    let f = m.x(2);
    if (0..3).any(|i| standard(i) == f) {
        return ret(m, f);
    }
    set_errno(EBADF);
    ret(m, 0)
}

fn fdopen(m: &mut dyn Machine) -> Result<()> {
    let fd = m.x(0) as i32;
    let f = if (0..3).contains(&fd) {
        standard(fd as usize)
    } else {
        0
    };
    if f == 0 {
        set_errno(EBADF);
    }
    ret(m, f)
}

fn fclose(m: &mut dyn Machine) -> Result<()> {
    let f = m.x(0);
    let closed = FILES.with(|fs| {
        let mut fs = fs.borrow_mut();
        if fs.standard.contains(&f) {
            fs.streams.get_mut(&f).map(Stream::flush).is_some()
        } else {
            fs.streams.remove(&f).map(|mut s| s.flush()).is_some()
        }
    });
    ret_i(m, if closed { 0 } else { EOF })
}

fn fflush(m: &mut dyn Machine) -> Result<()> {
    let f = m.x(0);
    if f == 0 {
        FILES.with(|fs| fs.borrow_mut().streams.values_mut().for_each(Stream::flush));
        return ret(m, 0);
    }
    let r = with_stream(f, Stream::flush);
    ret_i(m, if r.is_some() { 0 } else { EOF })
}

fn fileno(m: &mut dyn Machine) -> Result<()> {
    let fd = with_stream(m.x(0), |s| s.fd).unwrap_or(-1);
    ret_i(m, fd as i64)
}

fn write_to(file: u64, bytes: &[u8]) -> bool {
    with_stream(file, |s| {
        let ok = s.write(bytes);
        s.error |= !ok;
        ok
    })
    .unwrap_or(false)
}

fn fwrite(m: &mut dyn Machine) -> Result<()> {
    let (p, size, n, f) = (m.x(0), m.x(1), m.x(2), m.x(3));
    let total = size.saturating_mul(n) as usize;
    if total == 0 {
        return ret(m, 0);
    }
    // SAFETY: the caller passes `size * n` readable bytes.
    let bytes = unsafe { std::slice::from_raw_parts(p as *const u8, total) };
    let ok = write_to(f, bytes);
    ret(m, if ok { n } else { 0 })
}

fn put(m: &mut dyn Machine, f: u64, c: u64) -> Result<()> {
    let ok = write_to(f, &[c as u8]);
    ret_i(m, if ok { c as u8 as i64 } else { EOF })
}

fn fputc(m: &mut dyn Machine) -> Result<()> {
    let (c, f) = (m.x(0), m.x(1));
    put(m, f, c)
}

fn fputs(m: &mut dyn Machine) -> Result<()> {
    let (s, f) = (m.x(0), m.x(1));
    // SAFETY: a C string.
    let bytes = unsafe { c_bytes(s, None) };
    let ok = write_to(f, &bytes);
    ret_i(m, if ok { 0 } else { EOF })
}

fn puts(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: a C string.
    let mut bytes = unsafe { c_bytes(m.x(0), None) };
    bytes.push(b'\n');
    let ok = write_to(standard(1), &bytes);
    ret_i(m, if ok { 0 } else { EOF })
}

fn fread(m: &mut dyn Machine) -> Result<()> {
    let (p, size, n, f) = (m.x(0), m.x(1), m.x(2), m.x(3));
    let total = size.saturating_mul(n) as usize;
    if total == 0 {
        return ret(m, 0);
    }
    // SAFETY: the caller passes `size * n` writable bytes.
    let buf = unsafe { std::slice::from_raw_parts_mut(p as *mut u8, total) };
    let got = with_stream(f, |s| s.read(buf)).unwrap_or(0);
    ret(m, (got as u64) / size)
}

fn fgetc(m: &mut dyn Machine) -> Result<()> {
    let mut b = [0u8];
    let got = with_stream(m.x(0), |s| s.read(&mut b)).unwrap_or(0);
    ret_i(m, if got == 1 { b[0] as i64 } else { EOF })
}

fn fgets(m: &mut dyn Machine) -> Result<()> {
    // char *fgets(char *str, int size, FILE *stream)
    let (buf, size, f) = (m.x(0), m.x(1) as i32, m.x(2));
    if size <= 0 {
        return ret(m, 0);
    }
    let mut line = Vec::new();
    with_stream(f, |s| {
        let mut b = [0u8];
        while line.len() + 1 < size as usize && s.read(&mut b) == 1 {
            line.push(b[0]);
            if b[0] == b'\n' {
                break;
            }
        }
    });
    if line.is_empty() {
        return ret(m, 0);
    }
    // SAFETY: the caller passes `size` writable bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(line.as_ptr(), buf as *mut u8, line.len());
        mem::write(buf + line.len() as u64, 0u8);
    }
    ret(m, buf)
}

fn ungetc(m: &mut dyn Machine) -> Result<()> {
    let (c, f) = (m.x(0) as i32, m.x(1));
    if c == -1 {
        return ret_i(m, EOF);
    }
    let ok = with_stream(f, |s| {
        s.unread.push(c as u8);
        s.eof = false;
    });
    ret_i(m, if ok.is_some() { c as u8 as i64 } else { EOF })
}

fn getline(m: &mut dyn Machine) -> Result<()> {
    // ssize_t getline(char **linep, size_t *capp, FILE *stream)
    let (linep, capp, f) = (m.x(0), m.x(1), m.x(2));
    let mut line = Vec::new();
    with_stream(f, |s| {
        let mut b = [0u8];
        while s.read(&mut b) == 1 {
            line.push(b[0]);
            if b[0] == b'\n' {
                break;
            }
        }
    });
    if line.is_empty() {
        return ret_i(m, -1);
    }
    // SAFETY: the caller passes the buffer pointer and capacity to update;
    // the buffer came from malloc.
    unsafe {
        let mut buf: u64 = mem::read(linep);
        let cap: u64 = mem::read(capp);
        if buf == 0 || cap < line.len() as u64 + 1 {
            mem::free(buf);
            buf = mem::alloc(line.len() + 1);
            mem::write(linep, buf);
            mem::write(capp, line.len() as u64 + 1);
        }
        std::ptr::copy_nonoverlapping(line.as_ptr(), buf as *mut u8, line.len());
        mem::write(buf + line.len() as u64, 0u8);
    }
    ret(m, line.len() as u64)
}

fn seek(f: u64, to: SeekFrom) -> Option<u64> {
    with_stream(f, |s| {
        s.unread.clear();
        s.eof = false;
        match &mut s.kind {
            Kind::File(file) => file.seek(to).ok(),
            _ => None,
        }
    })
    .flatten()
}

fn fseek(m: &mut dyn Machine) -> Result<()> {
    let (f, off, whence) = (m.x(0), m.x(1) as i64, m.x(2));
    let to = match whence {
        0 => SeekFrom::Start(off as u64),
        1 => SeekFrom::Current(off),
        2 => SeekFrom::End(off),
        _ => return ret_i(m, -1),
    };
    let r = seek(f, to);
    ret_i(m, if r.is_some() { 0 } else { -1 })
}

fn ftell(m: &mut dyn Machine) -> Result<()> {
    let f = m.x(0);
    let back = with_stream(f, |s| s.unread.len() as i64).unwrap_or(0);
    let r = seek(f, SeekFrom::Current(0)).map_or(-1, |p| p as i64 - back);
    // `seek` dropped the pushed-back bytes; ftell must not, but they are
    // rare enough to lose.
    ret_i(m, r)
}

fn rewind(m: &mut dyn Machine) -> Result<()> {
    seek(m.x(0), SeekFrom::Start(0));
    with_stream(m.x(0), |s| s.error = false);
    Ok(())
}

fn remove(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: a C string.
    let path = unsafe { mem::cstr(m.x(0)) };
    let ok = {
        let (files, path) = (crate::host::files(), path.as_ref());
        files.remove_file(path).is_ok() || files.remove_dir(path).is_ok()
    };
    if !ok {
        set_errno(ENOENT);
    }
    ret_i(m, if ok { 0 } else { -1 })
}

fn rename(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: C strings.
    let (from, to) = unsafe { (mem::cstr(m.x(0)), mem::cstr(m.x(1))) };
    let ok = crate::host::files()
        .rename(from.as_ref(), to.as_ref())
        .is_ok();
    if !ok {
        set_errno(ENOENT);
    }
    ret_i(m, if ok { 0 } else { -1 })
}

fn format(fmt: u64, mut va: VaList) -> Vec<u8> {
    // SAFETY: a C string.
    let fmt = unsafe { c_bytes(fmt, None) };
    printf(&fmt, &mut || va.next())
}

/// Logs one syslog message as a line of the app's log.
fn syslog(fmt: u64, va: VaList) {
    let out = format(fmt, va);
    let line = String::from_utf8_lossy(&out);
    crate::env::log(line.trim_end_matches('\n'));
}

fn print_to(m: &mut dyn Machine, f: u64, fmt: u64, va: VaList) -> Result<()> {
    let out = format(fmt, va);
    let ok = write_to(f, &out);
    ret_i(m, if ok { out.len() as i64 } else { -1 })
}

fn print_buf(m: &mut dyn Machine, buf: u64, size: Option<u64>, fmt: u64, va: VaList) -> Result<()> {
    let out = format(fmt, va);
    let room = size.map_or(out.len() + 1, |n| n as usize);
    if room > 0 && buf != 0 {
        let n = out.len().min(room - 1);
        // SAFETY: the caller passes `size` writable bytes (or, for sprintf,
        // enough for the output).
        unsafe {
            std::ptr::copy_nonoverlapping(out.as_ptr(), buf as *mut u8, n);
            mem::write(buf + n as u64, 0u8);
        }
    }
    ret(m, out.len() as u64)
}

fn print_alloc(m: &mut dyn Machine, ret_ptr: u64, fmt: u64, va: VaList) -> Result<()> {
    let out = format(fmt, va);
    let buf = mem::alloc(out.len() + 1);
    // SAFETY: `buf` has room for the output and its (zeroed) terminator;
    // the caller passes a pointer to store it at.
    unsafe {
        std::ptr::copy_nonoverlapping(out.as_ptr(), buf as *mut u8, out.len());
        mem::write(ret_ptr, buf);
    }
    ret(m, out.len() as u64)
}

fn scan(m: &mut dyn Machine, s: u64, fmt: u64, mut va: VaList) -> Result<()> {
    // SAFETY: C strings.
    let (input, fmt) = unsafe { (c_bytes(s, None), c_bytes(fmt, None)) };
    let n = scanf(&input, &fmt, &mut || va.next());
    ret_i(m, n as i64)
}
