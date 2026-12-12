//! File descriptors, memory mappings, resource limits and the other POSIX
//! and Mach calls that engines such as Hermes make directly.
//!
//! App paths are host paths, as for `fopen`. Descriptors are numbered
//! alongside `stdio`'s streams; 0, 1 and 2 are the standard streams.
//! Mappings are ordinary page-aligned allocations: a file mapping is a
//! private copy of the file.

use std::collections::HashMap;
use std::io::{Seek, SeekFrom, Write};
use std::sync::Mutex;

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::process::{set_errno, PAGE_SIZE};
use super::{ret, ret_i};
use crate::host::files::{Kind, OpenOptions, Stat};
use crate::mem;

const ENOENT: u64 = 2;
const EBADF: u64 = 9;
const EINVAL: u64 = 22;
const EIO: u64 = 5;

// Darwin's `open` flags.
const O_WRONLY: u64 = 0x1;
const O_RDWR: u64 = 0x2;
const O_NONBLOCK: u64 = 0x4;
const O_APPEND: u64 = 0x8;
const O_CREAT: u64 = 0x200;
const O_TRUNC: u64 = 0x400;
const O_EXCL: u64 = 0x800;

// Darwin's `mmap` flags.
const MAP_FIXED: u64 = 0x10;
const MAP_ANON: u64 = 0x1000;
const MAP_FAILED: u64 = u64::MAX;

const KERN_SUCCESS: u64 = 0;
const KERN_FAILURE: u64 = 5;

struct Fd {
    file: Box<dyn crate::host::files::File>,
    flags: u64,
    /// The path it was opened with, for `openat` and `fdopendir`.
    path: std::path::PathBuf,
}

crate::process_local! {
    static FDS: Mutex<HashMap<i32, Fd>> = Mutex::new(HashMap::new());
    /// Mapped regions: start and length.
    static MAPS: Mutex<HashMap<u64, usize>> = Mutex::new(HashMap::new());
    /// `MAP_SHARED` mappings of files, by path and offset: the region and
    /// how many mappings use it. Mapping the same part of a file again
    /// gives the same memory, so that what one mapping writes the others
    /// see (as SQLite's write-ahead log index needs).
    static SHARED: Mutex<HashMap<(std::path::PathBuf, u64), (u64, usize, usize)>> =
        Mutex::new(HashMap::new());
    /// Addresses `vm_remap` handed out as aliases of themselves, and how
    /// many aliases are still mapped: unmapping one of those leaves the
    /// memory to the original mapping.
    static ALIASES: Mutex<HashMap<u64, usize>> = Mutex::new(HashMap::new());
    /// Second views the CPU made (`JitHooks::alias`), and their lengths.
    static VIEWS: Mutex<HashMap<u64, usize>> = Mutex::new(HashMap::new());
}

const MAP_SHARED: u64 = 0x1;

/// Whether `fd` is an open file (not a socket or a standard stream).
pub(super) fn is_open(fd: i32) -> bool {
    FDS.with(|t| t.lock().unwrap().contains_key(&fd))
}

fn with_fd<R>(fd: i32, f: impl FnOnce(&mut Fd) -> R) -> Option<R> {
    let r = FDS.with(|t| t.lock().unwrap().get_mut(&fd).map(f));
    if r.is_none() {
        set_errno(EBADF);
    }
    r
}

/// Darwin's `errno` for a host I/O error. The low numbers agree.
pub(super) fn errno_of(e: &std::io::Error) -> u64 {
    match e.raw_os_error() {
        Some(11) => 35, // EAGAIN
        Some(n) if (1..=34).contains(&n) => n as u64,
        _ => match e.kind() {
            std::io::ErrorKind::NotFound => ENOENT,
            std::io::ErrorKind::PermissionDenied => 13,
            std::io::ErrorKind::AlreadyExists => 17,
            _ => EIO,
        },
    }
}

pub(super) fn fail(m: &mut dyn Machine, errno: u64) -> Result<()> {
    set_errno(errno);
    ret_i(m, -1)
}

fn io_result(m: &mut dyn Machine, r: Option<std::io::Result<u64>>) -> Result<()> {
    match r {
        Some(Ok(n)) => ret(m, n),
        Some(Err(e)) => fail(m, errno_of(&e)),
        None => ret_i(m, -1),
    }
}

/// A path argument, relative to the app's working folder.
fn path_arg(m: &dyn Machine, i: usize) -> String {
    // SAFETY: a C string.
    super::cwd::absolute(&unsafe { mem::cstr(m.x(i)) })
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_open", open),
        ("_close", close),
        ("_close$NOCANCEL", close),
        // `creat(path, mode)` is `open(path, O_CREAT | O_WRONLY | O_TRUNC)`.
        ("_creat", |m| {
            let path = path_arg(m, 0);
            open_path(m, &path, O_CREAT | O_WRONLY | O_TRUNC)
        }),
        ("_read", read),
        ("_pread", pread),
        ("_write", write),
        ("_syscall", syscall),
        ("_pwrite", pwrite),
        ("_readv", readv),
        ("_writev", writev),
        ("_preadv", preadv),
        ("_pwritev", pwritev),
        ("_lseek", lseek),
        ("_fstat", fstat),
        ("_stat", stat),
        ("_lstat", stat),
        ("_access", access),
        ("_fsync", |m| ret(m, 0)),
        ("_flock", |m| ret(m, 0)),
        ("_fchmod", |m| ret(m, 0)),
        ("_fcntl", fcntl),
        ("_ftruncate", ftruncate),
        ("_truncate", truncate),
        ("_dup", dup),
        ("_dup2", dup2),
        // `dup3(fd, to, flags)`: `dup2`, except that the same descriptor
        // twice is an error; `O_CLOEXEC` changes nothing without exec.
        ("_dup3", |m| {
            if m.x(0) as i32 == m.x(1) as i32 {
                return fail(m, EINVAL);
            }
            dup2(m)
        }),
        ("_mkstemp", mkstemp),
        ("_symlink", symlink),
        ("_mmap", mmap),
        ("_munmap", munmap),
        ("_madvise", |m| ret(m, 0)),
        ("_posix_madvise", |m| ret(m, 0)),
        ("_vm_deallocate", |m| {
            let (addr, len) = (m.x(1), m.x(2) as usize);
            unmap(addr, len);
            ret(m, 0)
        }),
        ("_vm_map", vm_map),
        ("_vm_remap", vm_remap),
        // `vm_read_overwrite(task, address, size, data, &outsize)`: the
        // app's own memory, copied. The null page is never mapped.
        ("_vm_read_overwrite", |m| {
            let (addr, size, data, out) = (m.x(1), m.x(2) as usize, m.x(3), m.x(4));
            if addr < PAGE_SIZE || data == 0 {
                return ret(m, 1); // KERN_INVALID_ADDRESS
            }
            // SAFETY: the app asks for its own memory, `size` bytes each.
            unsafe {
                std::ptr::copy(addr as *const u8, data as *mut u8, size);
                if out != 0 {
                    mem::write(out, size as u64);
                }
            }
            ret(m, 0)
        }),
        ("_mach_vm_remap", vm_remap),
        ("_mprotect", mprotect),
        ("_csops", csops),
        ("_csops_audittoken", csops),
        // `ptrace(PT_TRACE_ME)` and `ptrace(PT_DENY_ATTACH)` succeed: the
        // app runs as if launched by a debugger, which may not attach.
        ("_ptrace", |m| match m.x(0) as i32 {
            0 | 31 => ret(m, 0),
            _ => fail(m, 1), // EPERM
        }),
        // An interpreter reads instructions straight from memory, so code
        // a JIT writes runs as soon as it's written; a native CPU flushes
        // the host's instruction cache.
        ("_sys_icache_invalidate", |m| {
            if let Some(h) = cerise_abi::jit_hooks() {
                (h.flush)(m.x(0), m.x(1));
            }
            Ok(())
        }),
        ("_sys_dcache_flush", |_| Ok(())),
        // IOKit: apps can't reach the I/O Registry's services from the
        // sandbox, so lookups find nothing (`kIOReturnNotFound`).
        // DNS Service Discovery: registrations succeed but nothing is
        // advertised, as there is no network to announce on; the reply
        // callback is never called.
        ("_DNSServiceRegister", |m| {
            if m.x(0) != 0 {
                // SAFETY: a `DNSServiceRef *`.
                unsafe { mem::write(m.x(0), mem::leak(8)) };
            }
            ret(m, 0)
        }),
        ("_DNSServiceSetDispatchQueue", |m| ret(m, 0)),
        ("_DNSServiceRefDeallocate", |_| Ok(())),
        ("_IOServiceMatching", |m| ret(m, 0)),
        ("_IOServiceNameMatching", |m| ret(m, 0)),
        ("_IOServiceGetMatchingServices", |m| {
            if m.x(2) != 0 {
                // SAFETY: an `io_iterator_t *`.
                unsafe { mem::write(m.x(2), 0u32) };
            }
            ret(m, 0xe000_02f0)
        }),
        ("_IOServiceGetMatchingService", |m| ret(m, 0)),
        ("_IOIteratorNext", |m| ret(m, 0)),
        ("_IOObjectRelease", |m| ret(m, 0)),
        ("_IORegistryEntryGetChildIterator", |m| ret(m, 0xe000_02f0)),
        ("_IORegistryEntryCreateCFProperties", |m| {
            ret(m, 0xe000_02f0)
        }),
        ("_mlock", |m| ret(m, 0)),
        ("_munlock", |m| ret(m, 0)),
        ("_getrlimit", getrlimit),
        ("_setrlimit", |m| ret(m, 0)),
        ("_getrusage", getrusage),
        ("_sigaction", sigaction),
        // Signals are never delivered: the previous handler was SIG_DFL.
        ("_signal", |m| ret(m, 0)),
        ("_sigaltstack", |m| {
            if m.x(1) != 0 {
                zero(m.x(1), 24);
            }
            ret(m, 0)
        }),
        ("_sigemptyset", |m| {
            zero(m.x(0), 4);
            ret(m, 0)
        }),
        ("_sigaddset", |m| ret(m, 0)),
        ("_raise", |m| ret(m, 0)),
        ("_pthread_sigmask", |m| {
            zero(m.x(2), 4);
            ret(m, 0)
        }),
        ("_sigprocmask", |m| {
            zero(m.x(2), 4);
            ret(m, 0)
        }),
        ("_pthread_kill", |m| ret(m, 0)),
        ("_kill", |m| ret(m, 0)),
        ("_pthread_getname_np", |m| {
            if m.x(2) > 0 {
                zero(m.x(1), 1);
            }
            ret(m, 0)
        }),
        ("_uname", uname),
        ("_exit", exit),
        ("__exit", exit),
        ("___chkstk_darwin", |_| Ok(())),
        ("__availability_version_check", availability_version_check),
        // Mach.
        ("_mach_host_self", |m| ret(m, 0x103)),
        // Ports: names are handed out, but no messages ever arrive, so
        // a server loop returns at once and nothing raises exceptions.
        ("_mach_port_allocate", |m| {
            static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x1003);
            let name = NEXT.fetch_add(4, std::sync::atomic::Ordering::Relaxed);
            if m.x(2) != 0 {
                // SAFETY: the caller passes a `mach_port_name_t *`.
                unsafe { mem::write(m.x(2), name) };
            }
            ret(m, 0)
        }),
        ("_mach_port_insert_right", |m| ret(m, 0)),
        ("_task_set_exception_ports", |m| ret(m, 0)),
        ("_mach_msg_server", |m| ret(m, 0x1000_4002)), // MACH_RCV_INVALID_NAME
        ("_exc_server", |m| ret(m, 0)),
        // `memorystatus_control`: an app can't change its memory limits.
        ("_memorystatus_control", |m| fail(m, 1)), // EPERM
        ("_host_page_size", |m| {
            // SAFETY: the caller passes a `vm_size_t *`.
            unsafe { mem::write(m.x(1), PAGE_SIZE) };
            ret(m, KERN_SUCCESS)
        }),
        ("_host_statistics", |m| ret(m, KERN_FAILURE)),
        ("_task_info", |m| ret(m, KERN_FAILURE)),
        ("_thread_info", |m| ret(m, KERN_FAILURE)),
        ("_mach_timebase_info", |m| {
            // SAFETY: the caller passes a `mach_timebase_info_data_t *`.
            unsafe {
                mem::write(m.x(0), super::process::TIMEBASE_NUMER as u32);
                mem::write(m.x(0) + 4, super::process::TIMEBASE_DENOM as u32);
            }
            ret(m, KERN_SUCCESS)
        }),
        ("_malloc_zone_statistics", |m| {
            zero(m.x(1), 32);
            Ok(())
        }),
        // Logging: unified logging is off, syslog and ASL go nowhere.
        ("_asl_log", |m| ret(m, 0)),
        ("_asl_vlog", |m| ret(m, 0)),
        ("_asl_open", |m| ret(m, 0)),
        ("_asl_close", |_| Ok(())),
        ("_asl_new", |m| ret(m, 0)),
        ("_asl_set", |m| ret(m, 0)),
        ("_asl_send", |m| ret(m, 0)),
        ("_asl_free", |_| Ok(())),
        ("_asl_add_log_file", |m| ret(m, 0)),
        ("_os_log_create", |m| ret(m, os_log_handle())),
        // Debug messages are off, as on a release device; the rest log.
        ("_os_log_type_enabled", |m| {
            let enabled = m.x(1) & 0xff != 2;
            ret(m, enabled as u64)
        }),
        ("__os_log_impl", os_log_impl),
        ("__os_log_error_impl", os_log_impl),
        ("__os_log_fault_impl", os_log_impl),
        ("__os_log_debug_impl", |_| Ok(())),
        ("_os_signpost_enabled", |m| ret(m, 0)),
        ("_os_signpost_id_make_with_pointer", |m| {
            let p = m.x(1);
            ret(m, if p == 0 { 1 } else { p })
        }),
        ("__os_signpost_emit_with_name_impl", |_| Ok(())),
        ("_openlog", |_| Ok(())),
        ("_closelog", |_| Ok(())),
        ("_tzset", |_| Ok(())),
        ("_localtime_r", |m| broken_down(m, true)),
        ("_gmtime_r", |m| broken_down(m, false)),
        ("_localtime", |m| {
            m.set_x(1, static_tm());
            broken_down(m, true)
        }),
        ("_gmtime", |m| {
            m.set_x(1, static_tm());
            broken_down(m, false)
        }),
        ("_mktime", |m| make_time(m, true)),
        ("_timelocal", |m| make_time(m, true)),
        ("_timegm", |m| make_time(m, false)),
        ("_strftime", strftime),
        ("_strftime_l", strftime),
    ]
}

pub(super) fn data() -> Vec<(&'static str, u64)> {
    let task = mem::leak(8);
    // SAFETY: a fresh allocation.
    unsafe { mem::write(task, 0x203u32) };
    let nerr = mem::leak(8);
    // SAFETY: a fresh allocation.
    unsafe { mem::write(nerr, 107i32) };
    // IOKit's default main port is MACH_PORT_NULL on iOS too.
    let io_main_port = mem::leak(8);
    // SAFETY: a fresh allocation.
    unsafe { mem::write(io_main_port, 0u32) };
    vec![
        ("_mach_task_self_", task),
        ("_sys_nerr", nerr),
        ("_kIOMasterPortDefault", io_main_port),
        ("_kIOMainPortDefault", io_main_port),
    ]
}

fn zero(p: u64, n: usize) {
    if p != 0 {
        // SAFETY: the caller passes `n` writable bytes at `p`.
        unsafe { std::ptr::write_bytes(p as *mut u8, 0, n) };
    }
}

fn os_log_handle() -> u64 {
    crate::process_local! {
        static HANDLE: crate::process::Cell<u64> = const { crate::process::Cell::new(0) };
    }
    HANDLE.with(|h| {
        if h.get() == 0 {
            h.set(mem::leak(64));
        }
        h.get()
    })
}

/// `_os_log_impl(dso, log, type, format, buf, size)`: formats the message
/// from the compiler-built argument buffer and logs it like NSLog. The
/// buffer is `{u8 summary, u8 count}` then per argument `{u8 descriptor,
/// u8 size, data}`, the descriptor's high nibble giving the kind (0
/// scalar, 2 C string, 4 object, others pointers or counts).
fn os_log_impl(m: &mut dyn Machine) -> Result<()> {
    let (format, buf, size) = (m.x(3), m.x(4), m.x(5) as usize);
    if format == 0 {
        return Ok(());
    }
    // SAFETY: a C string and the buffer the compiler built.
    let (format, bytes) = unsafe { (mem::cstr(format), mem::bytes(buf, size)) };
    // Drop privacy and type annotations: `%{public}s` is `%s`.
    let mut fmt = String::with_capacity(format.len());
    let mut rest = format.as_str();
    while let Some(i) = rest.find("%{") {
        fmt.push_str(&rest[..=i]);
        match rest[i..].find('}') {
            Some(j) => rest = &rest[i + j + 1..],
            None => {
                rest = &rest[i + 1..];
            }
        }
    }
    fmt.push_str(rest);
    let mut slots: Vec<u64> = Vec::new();
    let count = bytes.get(1).copied().unwrap_or(0) as usize;
    let mut i = 2;
    for _ in 0..count {
        let (Some(&desc), Some(&n)) = (bytes.get(i), bytes.get(i + 1)) else {
            break;
        };
        let n = n as usize;
        let data = bytes.get(i + 2..i + 2 + n).unwrap_or(&[]);
        i += 2 + n;
        let mut word = [0u8; 8];
        word[..data.len().min(8)].copy_from_slice(&data[..data.len().min(8)]);
        let mut v = u64::from_le_bytes(word);
        if desc >> 4 == 0 && n == 4 {
            v = v as u32 as i32 as i64 as u64;
        }
        if desc >> 4 == 1 {
            // A precision or width count, consumed by `*` in the format.
            v = v as u32 as u64;
        }
        slots.push(v);
    }
    let area = mem::alloc(8 * slots.len().max(1));
    for (k, v) in slots.iter().enumerate() {
        // SAFETY: inside the fresh allocation.
        unsafe { mem::write(area + 8 * k as u64, *v) };
    }
    let text = crate::foundation::nsstring::format(m, &fmt, &mut super::VaList(area));
    mem::free(area);
    crate::env::log(&text?);
    Ok(())
}

fn exit(m: &mut dyn Machine) -> Result<()> {
    Err(Trap::Exit(m.x(0) as i32))
}

// ---- Descriptors -------------------------------------------------------------

fn add_fd(file: Box<dyn crate::host::files::File>, flags: u64, path: std::path::PathBuf) -> i32 {
    let fd = super::stdio::allocate_fd();
    FDS.with(|t| t.lock().unwrap().insert(fd, Fd { file, flags, path }));
    fd
}

fn open(m: &mut dyn Machine) -> Result<()> {
    let (path, flags) = (path_arg(m, 0), m.x(1));
    open_path(m, &path, flags)
}

/// The host path of an open file descriptor (a directory, for `openat`).
pub(super) fn fd_path(fd: i32) -> Option<std::path::PathBuf> {
    with_fd(fd, |f| f.path.clone())
}

/// `open` of `path`, returning the new descriptor in `x0`.
pub(super) fn open_path(m: &mut dyn Machine, path: &str, flags: u64) -> Result<()> {
    let access = flags & 3;
    let creates = flags & O_CREAT != 0;
    let o = OpenOptions {
        read: access != O_WRONLY,
        write: access == O_WRONLY || access == O_RDWR,
        append: flags & O_APPEND != 0,
        truncate: flags & O_TRUNC != 0,
        create: creates && flags & O_EXCL == 0,
        create_new: creates && flags & O_EXCL != 0,
    };
    match crate::host::files().open(path.as_ref(), o) {
        Ok(f) => ret(m, add_fd(f, flags, path.into()) as u64),
        Err(e) => fail(m, errno_of(&e)),
    }
}

/// Closes `fd` if it's a socket, pipe end or kqueue: false if not.
fn close_special(fd: i32) -> bool {
    super::unixsock::close(fd)
        || super::socket::close(fd)
        || super::pipe::close(fd)
        || super::kqueue::close(fd)
}

/// A new descriptor on what `fd` is, as `dup` makes: None if `fd` isn't
/// open.
pub(super) fn dup_any(fd: i32) -> Option<i32> {
    dup_to(fd, None).ok()
}

/// `dup` (`to` None) and `dup2`.
fn dup_to(fd: i32, to: Option<i32>) -> std::result::Result<i32, u64> {
    if to == Some(fd) {
        return Ok(fd);
    }
    let open = super::unixsock::is_unix(fd)
        || super::socket::is_socket(fd)
        || super::pipe::is_pipe(fd)
        || super::kqueue::is_kqueue(fd)
        || is_open(fd);
    if !open {
        return Err(EBADF);
    }
    if let Some(to) = to {
        if (0..=2).contains(&to) {
            // The standard streams stay as they are.
            return Ok(to);
        }
        if !close_special(to) {
            FDS.with(|t| t.lock().unwrap().remove(&to));
        }
    }
    if let Some(new) = super::kqueue::dup(fd, to)
        .or_else(|| super::unixsock::dup(fd, to))
        .or_else(|| super::socket::dup(fd, to))
        .or_else(|| super::pipe::dup(fd, to))
    {
        return Ok(new);
    }
    match with_fd(fd, |f| {
        f.file.try_clone().map(|c| (c, f.flags, f.path.clone()))
    }) {
        Some(Ok((file, flags, path))) => Ok(match to {
            Some(to) => {
                FDS.with(|t| t.lock().unwrap().insert(to, Fd { file, flags, path }));
                to
            }
            None => add_fd(file, flags, path),
        }),
        Some(Err(e)) => Err(errno_of(&e)),
        None => Err(EBADF),
    }
}

fn close(m: &mut dyn Machine) -> Result<()> {
    let fd = m.x(0) as i32;
    if (0..=2).contains(&fd) {
        return ret(m, 0);
    }
    if close_special(fd) {
        return ret(m, 0);
    }
    match FDS.with(|t| t.lock().unwrap().remove(&fd)) {
        Some(_) => ret(m, 0),
        None => fail(m, EBADF),
    }
}

/// File descriptors for the runtime's own use (NSFileHandle): open,
/// read, write, seek, truncate and close, with errors as errno values.
pub(crate) mod fdio {
    use super::*;
    use std::io::Read;

    fn errno(e: &std::io::Error) -> u64 {
        errno_of(e)
    }

    pub(crate) fn open(path: &str, flags: u64) -> std::result::Result<i32, u64> {
        let access = flags & 3;
        let creates = flags & O_CREAT != 0;
        let o = OpenOptions {
            read: access != O_WRONLY,
            write: access == O_WRONLY || access == O_RDWR,
            append: flags & O_APPEND != 0,
            truncate: flags & O_TRUNC != 0,
            create: creates && flags & O_EXCL == 0,
            create_new: creates && flags & O_EXCL != 0,
        };
        crate::host::files()
            .open(path.as_ref(), o)
            .map(|f| add_fd(f, flags, path.into()))
            .map_err(|e| errno(&e))
    }

    /// Up to `max` bytes (or to the end), from the current offset.
    pub(crate) fn read(fd: i32, max: Option<usize>) -> std::result::Result<Vec<u8>, u64> {
        if fd == 0 {
            return Ok(Vec::new());
        }
        if super::super::pipe::is_pipe(fd) {
            // Up to `max` bytes, or everything until no writers are left.
            let mut out = Vec::new();
            loop {
                let want = max.map_or(64 * 1024, |n| n - out.len());
                if want == 0 {
                    break;
                }
                let got = available(fd, want)?;
                if got.is_empty() {
                    break;
                }
                out.extend(got);
            }
            return Ok(out);
        }
        let r = with_fd(fd, |f| {
            let mut out = Vec::new();
            match max {
                Some(n) => {
                    out.resize(n, 0);
                    let k = read_full(&mut *f.file, &mut out)?;
                    out.truncate(k as usize);
                }
                None => {
                    f.file.read_to_end(&mut out)?;
                }
            }
            Ok::<_, std::io::Error>(out)
        });
        match r {
            Some(Ok(v)) => Ok(v),
            Some(Err(e)) => Err(errno(&e)),
            None => Err(EBADF),
        }
    }

    /// What one `read` of up to `max` bytes gets: on a pipe, the bytes
    /// it holds (waiting for some, or for the end); on a file, up to `max`.
    pub(crate) fn available(fd: i32, max: usize) -> std::result::Result<Vec<u8>, u64> {
        let mut buf = vec![0; max];
        match super::super::pipe::read(fd, &mut buf) {
            Some(Ok(n)) => {
                buf.truncate(n as usize);
                Ok(buf)
            }
            Some(Err(e)) => Err(errno(&e)),
            None => read(fd, Some(max)),
        }
    }

    pub(crate) fn write(fd: i32, bytes: &[u8]) -> std::result::Result<(), u64> {
        if super::super::pipe::is_pipe(fd) {
            let mut rest = bytes;
            while !rest.is_empty() {
                match super::super::pipe::write(fd, rest) {
                    Some(Ok(n)) => rest = &rest[n as usize..],
                    Some(Err(e)) => return Err(errno(&e)),
                    None => return Err(EBADF),
                }
            }
            return Ok(());
        }
        match write_bytes(fd, bytes) {
            Some(Ok(_)) => Ok(()),
            Some(Err(e)) => Err(errno(&e)),
            None => Err(EBADF),
        }
    }

    pub(crate) fn seek(fd: i32, to: SeekFrom) -> std::result::Result<u64, u64> {
        match with_fd(fd, |f| f.file.seek(to)) {
            Some(Ok(v)) => Ok(v),
            Some(Err(e)) => Err(errno(&e)),
            None => Err(EBADF),
        }
    }

    pub(crate) fn truncate(fd: i32, len: u64) -> std::result::Result<(), u64> {
        match with_fd(fd, |f| f.file.set_len(len)) {
            Some(Ok(())) => Ok(()),
            Some(Err(e)) => Err(errno(&e)),
            None => Err(EBADF),
        }
    }

    pub(crate) fn close(fd: i32) {
        if fd > 2 && !super::close_special(fd) {
            FDS.with(|t| t.lock().unwrap().remove(&fd));
        }
    }
}

/// `n` writable bytes at `p`.
pub(super) fn buffer<'a>(p: u64, n: usize) -> &'a mut [u8] {
    if n == 0 {
        return &mut [];
    }
    // SAFETY: the caller passes `n` writable bytes.
    unsafe { std::slice::from_raw_parts_mut(p as *mut u8, n) }
}

fn read_full(f: &mut dyn crate::host::files::File, buf: &mut [u8]) -> std::io::Result<u64> {
    let mut n = 0;
    while n < buf.len() {
        match f.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n as u64)
}

fn read(m: &mut dyn Machine) -> Result<()> {
    let (fd, p, n) = (m.x(0) as i32, m.x(1), m.x(2) as usize);
    if fd == 0 {
        return ret(m, 0);
    }
    if let Some(r) = super::unixsock::read(fd, buffer(p, n)) {
        return match r {
            Ok(k) => ret(m, k),
            Err(e) => fail(m, e),
        };
    }
    if let Some(r) =
        super::socket::read(fd, buffer(p, n)).or_else(|| super::pipe::read(fd, buffer(p, n)))
    {
        return match r {
            Ok(k) => ret(m, k),
            Err(e) => fail(m, super::socket::errno_of(&e)),
        };
    }
    let r = with_fd(fd, |f| read_full(&mut *f.file, buffer(p, n)));
    io_result(m, r)
}

fn pread(m: &mut dyn Machine) -> Result<()> {
    let (fd, p, n, off) = (m.x(0) as i32, m.x(1), m.x(2) as usize, m.x(3));
    let r = with_fd(fd, |f| {
        let here = f.file.stream_position()?;
        f.file.seek(SeekFrom::Start(off))?;
        let r = read_full(&mut *f.file, buffer(p, n));
        f.file.seek(SeekFrom::Start(here))?;
        r
    });
    io_result(m, r)
}

fn write_bytes(fd: i32, bytes: &[u8]) -> Option<std::io::Result<u64>> {
    if fd == 1 || fd == 2 {
        super::stdio::write_standard(fd, bytes);
        return Some(Ok(bytes.len() as u64));
    }
    with_fd(fd, |f| f.file.write_all(bytes).map(|_| bytes.len() as u64))
}

fn write(m: &mut dyn Machine) -> Result<()> {
    let (fd, p, n) = (m.x(0) as i32, m.x(1), m.x(2) as usize);
    // SAFETY: the caller passes `n` readable bytes.
    let bytes = unsafe { mem::bytes(p, n) };
    if let Some(r) = super::unixsock::write(fd, &bytes) {
        return match r {
            Ok(k) => ret(m, k),
            Err(e) => fail(m, e),
        };
    }
    if let Some(r) = super::socket::write(fd, &bytes).or_else(|| super::pipe::write(fd, &bytes)) {
        return match r {
            Ok(k) => ret(m, k),
            Err(e) => fail(m, super::socket::errno_of(&e)),
        };
    }
    let r = write_bytes(fd, &bytes);
    io_result(m, r)
}

/// `int syscall(int number, ...)`: the few numbers apps use directly. The
/// arguments after the number are variadic, so they sit on the stack.
fn syscall(m: &mut dyn Machine) -> Result<()> {
    const SYS_WRITE: u64 = 4;
    const SYS_GETTID: u64 = 286;
    const SYS_THREAD_SELFID: u64 = 372;
    const ESRCH: u64 = 3;
    const ENOSYS: u64 = 78;
    let mut args = super::VaList(m.sp());
    match m.x(0) as u32 as u64 {
        SYS_WRITE => {
            let (fd, p, n) = (args.next() as i32, args.next(), args.next() as usize);
            // SAFETY: the caller passes `n` readable bytes.
            let bytes = unsafe { mem::bytes(p, n) };
            let r = write_bytes(fd, &bytes);
            io_result(m, r)
        }
        // A thread has no identity of its own unless it set one.
        SYS_GETTID => fail(m, ESRCH),
        SYS_THREAD_SELFID => ret(m, super::sync::thread_id()),
        _ => fail(m, ENOSYS),
    }
}

/// `bool _availability_version_check(uint32_t count, dyld_build_version_t versions[])`,
/// behind `@available`: whether the OS is at least the version given for
/// its platform. Versions pack as `major << 16 | minor << 8 | patch`.
fn availability_version_check(m: &mut dyn Machine) -> Result<()> {
    const IOS: u32 = 2;
    const OS: u32 = 27 << 16 | 2 << 8;
    let (count, list) = (m.x(0) as u32 as u64, m.x(1));
    let mut ok = true;
    for i in 0..count {
        // SAFETY: the caller passes `count` {platform, version} pairs.
        let (platform, version): (u32, u32) =
            unsafe { (mem::read(list + i * 8), mem::read(list + i * 8 + 4)) };
        if platform == IOS {
            ok = version <= OS;
        }
    }
    ret(m, ok as u64)
}

fn pwrite(m: &mut dyn Machine) -> Result<()> {
    let (fd, p, n, off) = (m.x(0) as i32, m.x(1), m.x(2) as usize, m.x(3));
    // SAFETY: the caller passes `n` readable bytes.
    let bytes = unsafe { mem::bytes(p, n) };
    let r = with_fd(fd, |f| {
        let here = f.file.stream_position()?;
        f.file.seek(SeekFrom::Start(off))?;
        let r = f.file.write_all(&bytes).map(|_| n as u64);
        f.file.seek(SeekFrom::Start(here))?;
        r
    });
    io_result(m, r)
}

/// The `struct iovec` array at `p`.
fn iovecs(p: u64, count: u64) -> Vec<(u64, usize)> {
    (0..count)
        .map(|i| {
            // SAFETY: the caller passes `count` iovecs.
            unsafe {
                (
                    mem::read::<u64>(p + i * 16),
                    mem::read::<u64>(p + i * 16 + 8) as usize,
                )
            }
        })
        .collect()
}

fn readv(m: &mut dyn Machine) -> Result<()> {
    let (fd, v, count) = (m.x(0) as i32, m.x(1), m.x(2));
    if !is_open(fd) && fd != 0 {
        // A socket or pipe: one read, spread over the buffers.
        let vecs = iovecs(v, count);
        let mut buf = vec![0u8; vecs.iter().map(|v| v.1).sum()];
        m.set_x(1, buf.as_mut_ptr() as u64);
        m.set_x(2, buf.len() as u64);
        read(m)?;
        let got = m.x(0) as i64;
        let mut off = 0;
        for (p, n) in vecs {
            let k = n.min(got.max(0) as usize - off);
            buffer(p, k).copy_from_slice(&buf[off..off + k]);
            off += k;
        }
        return Ok(());
    }
    let r = with_fd(fd, |f| {
        let mut total = 0;
        for (p, n) in iovecs(v, count) {
            let got = read_full(&mut *f.file, buffer(p, n))?;
            total += got;
            if (got as usize) < n {
                break;
            }
        }
        Ok(total)
    });
    io_result(m, r)
}

fn writev(m: &mut dyn Machine) -> Result<()> {
    let (fd, v, count) = (m.x(0) as i32, m.x(1), m.x(2));
    let mut bytes = Vec::new();
    for (p, n) in iovecs(v, count) {
        // SAFETY: each iovec names readable bytes.
        bytes.extend(unsafe { mem::bytes(p, n) });
    }
    if !is_open(fd) && fd > 2 {
        // A socket or pipe.
        m.set_x(1, bytes.as_ptr() as u64);
        m.set_x(2, bytes.len() as u64);
        return write(m);
    }
    let r = write_bytes(fd, &bytes);
    io_result(m, r)
}

/// `preadv(fd, iov, count, offset)`: `readv` at `offset`, leaving the
/// file position as it was.
fn preadv(m: &mut dyn Machine) -> Result<()> {
    let (fd, v, count, off) = (m.x(0) as i32, m.x(1), m.x(2), m.x(3));
    let r = with_fd(fd, |f| {
        let here = f.file.stream_position()?;
        f.file.seek(SeekFrom::Start(off))?;
        let mut total = 0;
        let mut result = Ok(());
        for (p, n) in iovecs(v, count) {
            match read_full(&mut *f.file, buffer(p, n)) {
                Ok(got) => {
                    total += got;
                    if (got as usize) < n {
                        break;
                    }
                }
                Err(e) => {
                    result = Err(e);
                    break;
                }
            }
        }
        f.file.seek(SeekFrom::Start(here))?;
        result.map(|()| total)
    });
    io_result(m, r)
}

/// `pwritev(fd, iov, count, offset)`: `writev` at `offset`, leaving the
/// file position as it was.
fn pwritev(m: &mut dyn Machine) -> Result<()> {
    let (fd, v, count, off) = (m.x(0) as i32, m.x(1), m.x(2), m.x(3));
    let mut bytes = Vec::new();
    for (p, n) in iovecs(v, count) {
        // SAFETY: each iovec names readable bytes.
        bytes.extend(unsafe { mem::bytes(p, n) });
    }
    let r = with_fd(fd, |f| {
        let here = f.file.stream_position()?;
        f.file.seek(SeekFrom::Start(off))?;
        let r = f.file.write_all(&bytes).map(|_| bytes.len() as u64);
        f.file.seek(SeekFrom::Start(here))?;
        r
    });
    io_result(m, r)
}

fn lseek(m: &mut dyn Machine) -> Result<()> {
    let (fd, off, whence) = (m.x(0) as i32, m.x(1) as i64, m.x(2));
    let pos = match whence {
        0 => SeekFrom::Start(off as u64),
        1 => SeekFrom::Current(off),
        2 => SeekFrom::End(off),
        _ => return fail(m, EINVAL),
    };
    let r = with_fd(fd, |f| f.file.seek(pos));
    io_result(m, r)
}

/// Fills a Darwin arm64 `struct stat` (144 bytes).
pub(super) fn write_stat(p: u64, st: &Stat) {
    zero(p, 144);
    let kind: u16 = match st.kind {
        Kind::Directory => 0o040000,
        Kind::Symlink => 0o120000,
        Kind::File => 0o100000,
    };
    let times = [st.accessed, st.modified, st.changed];
    let size = st.len;
    // SAFETY: the caller passes a `struct stat *`.
    unsafe {
        mem::write(p + 4, kind | st.mode);
        mem::write(p + 6, st.links);
        mem::write(p + 8, st.inode);
        mem::write(p + 16, st.uid);
        mem::write(p + 20, st.gid);
        for (i, (s, ns)) in times.iter().enumerate() {
            mem::write(p + 32 + i as u64 * 16, *s);
            mem::write(p + 40 + i as u64 * 16, *ns);
        }
        // Birth time: the change time is the closest we have.
        mem::write(p + 80, times[2].0);
        mem::write(p + 88, times[2].1);
        mem::write(p + 96, size);
        mem::write(p + 104, size.div_ceil(512));
        mem::write(p + 112, 4096u32);
    }
}

fn fstat(m: &mut dyn Machine) -> Result<()> {
    let (fd, p) = (m.x(0) as i32, m.x(1));
    if (0..=2).contains(&fd) {
        zero(p, 144);
        // A character device.
        // SAFETY: the caller passes a `struct stat *`.
        unsafe { mem::write(p + 4, 0o020620u16) };
        return ret(m, 0);
    }
    match with_fd(fd, |f| f.file.stat()) {
        Some(Ok(md)) => {
            write_stat(p, &md);
            ret(m, 0)
        }
        Some(Err(e)) => fail(m, errno_of(&e)),
        None => ret_i(m, -1),
    }
}

fn stat(m: &mut dyn Machine) -> Result<()> {
    let (path, p) = (path_arg(m, 0), m.x(1));
    match crate::host::files().stat(path.as_ref()) {
        Ok(md) => {
            write_stat(p, &md);
            ret(m, 0)
        }
        Err(e) => fail(m, errno_of(&e)),
    }
}

fn access(m: &mut dyn Machine) -> Result<()> {
    let path = path_arg(m, 0);
    match crate::host::files().stat(path.as_ref()) {
        Ok(_) => ret(m, 0),
        Err(e) => fail(m, errno_of(&e)),
    }
}

fn fcntl(m: &mut dyn Machine) -> Result<()> {
    let (fd, cmd) = (m.x(0) as i32, m.x(1));
    const F_DUPFD: u64 = 0;
    const F_GETFL: u64 = 3;
    const F_SETFL: u64 = 4;
    const F_DUPFD_CLOEXEC: u64 = 67;
    const F_GETLK: u64 = 7;
    const F_SETLK: u64 = 8;
    const F_SETLKW: u64 = 9;
    const F_SETLKWTIMEOUT: u64 = 10;
    const F_GETPATH: u64 = 50;
    const F_OFD_SETLK: u64 = 90;
    const F_OFD_SETLKW: u64 = 91;
    const F_OFD_GETLK: u64 = 92;
    const F_UNLCK: i16 = 2;
    match cmd {
        F_DUPFD | F_DUPFD_CLOEXEC => {
            m.set_x(0, fd as u64);
            dup(m)
        }
        F_GETFL if super::pipe::is_pipe(fd) => {
            let nb = super::pipe::nonblocking(fd).unwrap_or(false);
            ret(m, O_RDWR | if nb { O_NONBLOCK } else { 0 })
        }
        F_SETFL if super::pipe::is_pipe(fd) => {
            // fcntl's third argument is variadic: on the stack.
            let flags: u64 = unsafe { mem::read(m.sp()) };
            super::pipe::set_nonblocking(fd, flags & O_NONBLOCK != 0);
            ret(m, 0)
        }
        F_GETFL if super::unixsock::is_unix(fd) => {
            let nb = super::unixsock::nonblocking(fd).unwrap_or(false);
            ret(m, O_RDWR | if nb { O_NONBLOCK } else { 0 })
        }
        F_SETFL if super::unixsock::is_unix(fd) => {
            // fcntl's third argument is variadic: on the stack.
            let flags: u64 = unsafe { mem::read(m.sp()) };
            super::unixsock::set_nonblocking(fd, flags & O_NONBLOCK != 0);
            ret(m, 0)
        }
        F_GETFL if super::socket::is_socket(fd) => {
            let nb = super::socket::nonblocking(fd).unwrap_or(false);
            ret(m, O_RDWR | if nb { O_NONBLOCK } else { 0 })
        }
        F_SETFL if super::socket::is_socket(fd) => {
            // fcntl's third argument is variadic: on the stack.
            let flags: u64 = unsafe { mem::read(m.sp()) };
            super::socket::set_nonblocking(fd, flags & O_NONBLOCK != 0);
            ret(m, 0)
        }
        // Record locks: the app is the only process, so every lock is
        // granted, and F_GETLK reports none in the way (l_type F_UNLCK).
        F_GETLK => {
            // SAFETY: fcntl's third argument (on the stack) is a
            // `struct flock *`; l_type is at offset 20.
            unsafe {
                let p: u64 = mem::read(m.sp());
                mem::write(p + 20, F_UNLCK);
            }
            ret(m, 0)
        }
        F_SETLK | F_SETLKW | F_SETLKWTIMEOUT | F_OFD_SETLK | F_OFD_SETLKW => ret(m, 0),
        F_OFD_GETLK => {
            // SAFETY: as above.
            unsafe {
                let p: u64 = mem::read(m.sp());
                mem::write(p + 20, F_UNLCK);
            }
            ret(m, 0)
        }
        F_GETPATH => {
            let Some(path) = fd_path(fd) else {
                return fail(m, EBADF);
            };
            let s = path.to_string_lossy();
            let n = s.len().min(1023);
            // SAFETY: fcntl's third argument is a buffer of MAXPATHLEN
            // (1024) bytes.
            unsafe {
                let p: u64 = mem::read(m.sp());
                std::ptr::copy_nonoverlapping(s.as_ptr(), p as *mut u8, n);
                mem::write(p + n as u64, 0u8);
            }
            ret(m, 0)
        }
        F_GETFL => {
            if (0..=2).contains(&fd) {
                return ret(m, if fd == 0 { 0 } else { O_WRONLY });
            }
            match with_fd(fd, |f| f.flags & (3 | O_APPEND)) {
                Some(fl) => ret(m, fl),
                None => ret_i(m, -1),
            }
        }
        _ => ret(m, 0),
    }
}

fn ftruncate(m: &mut dyn Machine) -> Result<()> {
    let (fd, len) = (m.x(0) as i32, m.x(1));
    let r = with_fd(fd, |f| f.file.set_len(len).map(|_| 0));
    io_result(m, r)
}

fn truncate(m: &mut dyn Machine) -> Result<()> {
    let (path, len) = (path_arg(m, 0), m.x(1));
    let o = OpenOptions {
        write: true,
        ..OpenOptions::default()
    };
    let r = crate::host::files()
        .open(path.as_ref(), o)
        .and_then(|f| f.set_len(len))
        .map(|_| 0);
    io_result(m, Some(r))
}

fn dup(m: &mut dyn Machine) -> Result<()> {
    let fd = m.x(0) as i32;
    match dup_to(fd, None) {
        Ok(new) => ret(m, new as u64),
        Err(e) => fail(m, e),
    }
}

fn dup2(m: &mut dyn Machine) -> Result<()> {
    let (fd, to) = (m.x(0) as i32, m.x(1) as i32);
    match dup_to(fd, Some(to)) {
        Ok(new) => ret(m, new as u64),
        Err(e) => fail(m, e),
    }
}

fn mkstemp(m: &mut dyn Machine) -> Result<()> {
    let template = m.x(0);
    let path = path_arg(m, 0);
    let stem = path.trim_end_matches('X');
    let xs = path.len() - stem.len();
    const CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    for _ in 0..100 {
        let suffix: String = (0..xs)
            .map(|_| CHARS[super::process::random() as usize % CHARS.len()] as char)
            .collect();
        let candidate = format!("{stem}{suffix}");
        let o = OpenOptions {
            read: true,
            write: true,
            create_new: true,
            ..OpenOptions::default()
        };
        match crate::host::files().open(candidate.as_ref(), o) {
            Ok(f) => {
                // SAFETY: the template is writable and the same length.
                unsafe {
                    std::ptr::copy_nonoverlapping(
                        candidate.as_ptr(),
                        template as *mut u8,
                        candidate.len(),
                    )
                };
                return ret(m, add_fd(f, O_RDWR, candidate.into()) as u64);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return fail(m, errno_of(&e)),
        }
    }
    fail(m, 17)
}

fn symlink(m: &mut dyn Machine) -> Result<()> {
    // The target stays as written: a relative one is relative to the link.
    // SAFETY: a C string.
    let (target, link) = (unsafe { mem::cstr(m.x(0)) }, path_arg(m, 1));
    let r = crate::host::files()
        .symlink(target.as_ref(), link.as_ref())
        .map(|_| 0);
    io_result(m, Some(r))
}

// ---- Mappings ----------------------------------------------------------------

fn mmap(m: &mut dyn Machine) -> Result<()> {
    let (addr, len, flags, fd, off) = (m.x(0), m.x(1) as usize, m.x(3), m.x(4) as i32, m.x(5));
    if len == 0 {
        set_errno(EINVAL);
        return ret(m, MAP_FAILED);
    }
    let page = PAGE_SIZE as usize;
    let len = len.div_ceil(page) * page;
    if flags & MAP_FIXED != 0 {
        // Only remapping inside a region we handed out is supported: fresh
        // anonymous memory there reads as zeros.
        let inside = MAPS.with(|t| {
            t.lock()
                .unwrap()
                .iter()
                .any(|(&s, &l)| addr >= s && addr + len as u64 <= s + l as u64)
        });
        if !inside {
            set_errno(EINVAL);
            return ret(m, MAP_FAILED);
        }
        zero(addr, len);
        if flags & MAP_ANON == 0 {
            if let Some(Err(e)) = fill_from_file(fd, off, addr, len) {
                set_errno(errno_of(&e));
                return ret(m, MAP_FAILED);
            }
        }
        return ret(m, addr);
    }
    let shared_key = (flags & MAP_SHARED != 0 && flags & MAP_ANON == 0)
        .then(|| fd_path(fd).map(|p| (p, off)))
        .flatten();
    if let Some(key) = &shared_key {
        let existing = SHARED.with(|t| {
            let mut t = t.lock().unwrap();
            match t.get_mut(key) {
                Some((addr, l, users)) if *l >= len => {
                    *users += 1;
                    Some(*addr)
                }
                _ => None,
            }
        });
        if let Some(addr) = existing {
            return ret(m, addr);
        }
    }
    let p = mem::alloc_aligned(len, page);
    if flags & MAP_ANON == 0 {
        match fill_from_file(fd, off, p, len) {
            Some(Ok(_)) => {}
            Some(Err(e)) => {
                mem::free(p);
                set_errno(errno_of(&e));
                return ret(m, MAP_FAILED);
            }
            None => {
                mem::free(p);
                return ret(m, MAP_FAILED);
            }
        }
    }
    MAPS.with(|t| t.lock().unwrap().insert(p, len));
    if let Some(key) = shared_key {
        // A larger mapping of the same part replaces a smaller one for
        // later mappers; the smaller one stays until it is unmapped.
        SHARED.with(|t| t.lock().unwrap().insert(key, (p, len, 1)));
    }
    ret(m, p)
}

fn fill_from_file(fd: i32, off: u64, p: u64, len: usize) -> Option<std::io::Result<u64>> {
    with_fd(fd, |f| {
        let here = f.file.stream_position()?;
        f.file.seek(SeekFrom::Start(off))?;
        let r = read_full(&mut *f.file, buffer(p, len));
        f.file.seek(SeekFrom::Start(here))?;
        r
    })
}

/// `vm_map(task, &address, size, mask, flags, object, offset, copy,
/// cur_protection, max_protection, inheritance)` for anonymous memory
/// (no memory object): zeroed pages aligned to `mask + 1`.
/// `vm_remap(target, &address, size, mask, flags, src_task, src_address,
/// copy, &cur_prot, &max_prot, inheritance)`: a second mapping of the
/// same memory, as JITs use to write code through one address and run it
/// through another. Memory protection isn't enforced here, so the alias
/// is the source address itself: writes through either are seen by both.
/// A copy (`copy` true) is a fresh region holding the source's bytes.
fn vm_remap(m: &mut dyn Machine) -> Result<()> {
    let (out, size, src, copy) = (m.x(1), m.x(2) as usize, m.x(6), m.x(7) & 0xff != 0);
    // SAFETY: the stack arguments `cur_prot` and `max_prot` are `vm_prot_t *`.
    let (cur, max): (u64, u64) = unsafe { (mem::read(m.sp()), mem::read(m.sp() + 8)) };
    if out == 0 || size == 0 {
        return ret(m, 4); // KERN_INVALID_ARGUMENT
    }
    let page = PAGE_SIZE as usize;
    let len = size.div_ceil(page) * page;
    let addr = if copy {
        let p = mem::alloc_aligned(len, page);
        MAPS.with(|t| t.lock().unwrap().insert(p, len));
        // SAFETY: both regions hold `size` bytes.
        unsafe { std::ptr::copy_nonoverlapping(src as *const u8, p as *mut u8, size) };
        p
    } else if let Some(view) = cerise_abi::jit_hooks().and_then(|h| (h.alias)(src, len as u64)) {
        // A native CPU makes a real second view, which a JIT can make
        // executable while it writes through the first.
        VIEWS.with(|t| t.lock().unwrap().insert(view, len));
        view
    } else {
        ALIASES.with(|t| *t.lock().unwrap().entry(src).or_insert(0) += 1);
        src
    };
    // SAFETY: the app passes a `vm_address_t *` and two `vm_prot_t *`.
    unsafe {
        mem::write(out, addr);
        for p in [cur, max] {
            if p != 0 {
                mem::write(p, 7i32); // VM_PROT_ALL
            }
        }
    }
    ret(m, 0)
}

fn vm_map(m: &mut dyn Machine) -> Result<()> {
    let (out, size, mask, flags, object) = (m.x(1), m.x(2) as usize, m.x(3), m.x(4), m.x(5));
    // KERN_INVALID_ARGUMENT.
    if object != 0 || size == 0 || out == 0 {
        return ret(m, 4);
    }
    let page = PAGE_SIZE as usize;
    let len = size.div_ceil(page) * page;
    // VM_FLAGS_ANYWHERE is 1; without it the address is fixed.
    if flags & 1 == 0 {
        // SAFETY: the app passes a vm_address_t *.
        let addr: u64 = unsafe { mem::read(out) };
        let inside = MAPS.with(|t| {
            t.lock()
                .unwrap()
                .iter()
                .any(|(&s, &l)| addr >= s && addr + len as u64 <= s + l as u64)
        });
        if !inside {
            // KERN_NO_SPACE.
            return ret(m, 3);
        }
        zero(addr, len);
        return ret(m, 0);
    }
    let align = ((mask + 1) as usize).max(page).next_power_of_two();
    let p = mem::alloc_aligned(len, align);
    MAPS.with(|t| t.lock().unwrap().insert(p, len));
    // SAFETY: as above.
    unsafe { mem::write(out, p) };
    ret(m, 0)
}

/// `csops(pid, ops, buf, size)`: the code signing status of the app,
/// that of an app run from a debugger (valid, debuggable, being debugged),
/// which iOS lets generate code at run time, as apps here can.
fn csops(m: &mut dyn Machine) -> Result<()> {
    const CS_OPS_STATUS: u64 = 0;
    const STATUS: u32 = 0x1 // CS_VALID
        | 0x4 // CS_GET_TASK_ALLOW
        | 0x200 // CS_KILL
        | 0x1000_0000; // CS_DEBUGGED
    let (ops, buf, size) = (m.x(1), m.x(2), m.x(3));
    if ops != CS_OPS_STATUS {
        return fail(m, 22); // EINVAL
    }
    if buf == 0 || size < 4 {
        return fail(m, 22);
    }
    // SAFETY: the app passes `size` bytes at `buf`.
    unsafe { mem::write(buf, STATUS) };
    ret(m, 0)
}

/// `mprotect(addr, len, prot)`. App memory is always readable and
/// writable; making pages executable is up to a native CPU (an
/// interpreter runs code from anywhere). Only whole mapped pages are
/// changed, as the rest of the heap is shared with the runtime.
fn mprotect(m: &mut dyn Machine) -> Result<()> {
    const PROT_EXEC: i32 = 4;
    let (addr, len, prot) = (m.x(0), m.x(1), m.x(2) as i32);
    let Some(h) = cerise_abi::jit_hooks() else {
        return ret(m, 0);
    };
    if prot & PROT_EXEC == 0 || len == 0 {
        return ret(m, 0);
    }
    let end = addr.saturating_add(len);
    let within = |t: &Mutex<HashMap<u64, usize>>| {
        t.lock()
            .unwrap()
            .iter()
            .any(|(&a, &l)| a <= addr && end <= a + l as u64)
    };
    let mapped = VIEWS.with(within) || MAPS.with(within);
    if !addr.is_multiple_of(PAGE_SIZE) || !mapped {
        return fail(m, 22); // EINVAL
    }
    let len = len.div_ceil(PAGE_SIZE) * PAGE_SIZE;
    if !(h.protect)(addr, len, prot) {
        return fail(m, 13); // EACCES
    }
    ret(m, 0)
}

/// Frees a mapped region when `addr..addr+len` covers all of it.
fn unmap(addr: u64, len: usize) {
    if let Some(l) = VIEWS.with(|t| t.lock().unwrap().remove(&addr)) {
        if let Some(h) = cerise_abi::jit_hooks() {
            (h.unalias)(addr, l as u64);
        }
        return;
    }
    let alias = ALIASES.with(|t| {
        let mut t = t.lock().unwrap();
        match t.get_mut(&addr) {
            Some(n) => {
                *n -= 1;
                if *n == 0 {
                    t.remove(&addr);
                }
                true
            }
            None => false,
        }
    });
    if alias {
        return;
    }
    // A shared file mapping is freed when its last user unmaps it.
    let still_used = SHARED.with(|t| {
        let mut t = t.lock().unwrap();
        let key = t
            .iter()
            .find(|(_, &(a, _, _))| a == addr)
            .map(|(k, _)| k.clone());
        match key {
            Some(k) => {
                let entry = t.get_mut(&k).unwrap();
                entry.2 -= 1;
                if entry.2 == 0 {
                    t.remove(&k);
                    false
                } else {
                    true
                }
            }
            None => false,
        }
    });
    if still_used {
        return;
    }
    let whole = MAPS.with(|t| {
        let mut t = t.lock().unwrap();
        match t.get(&addr) {
            Some(&l) if len >= l => t.remove(&addr).is_some(),
            _ => false,
        }
    });
    if whole {
        mem::free(addr);
    }
}

fn munmap(m: &mut dyn Machine) -> Result<()> {
    let (addr, len) = (m.x(0), m.x(1) as usize);
    // Unmapping part of a region keeps its memory until the rest goes:
    // allocations can't be split.
    unmap(addr, len);
    ret(m, 0)
}

// ---- Limits and identity -----------------------------------------------------

fn getrlimit(m: &mut dyn Machine) -> Result<()> {
    let (resource, p) = (m.x(0), m.x(1));
    const INFINITY: u64 = i64::MAX as u64;
    let (cur, max) = match resource {
        3 => (8 << 20, 64 << 20), // RLIMIT_STACK
        8 => (256, INFINITY),     // RLIMIT_NOFILE
        _ => (INFINITY, INFINITY),
    };
    // SAFETY: the caller passes a `struct rlimit *`.
    unsafe {
        mem::write(p, cur);
        mem::write(p + 8, max);
    }
    ret(m, 0)
}

fn getrusage(m: &mut dyn Machine) -> Result<()> {
    let p = m.x(1);
    zero(p, 144);
    // User time so far, as the time since launch.
    let nanos = super::process::uptime_nanos();
    // SAFETY: the caller passes a `struct rusage *`.
    unsafe {
        mem::write(p, (nanos / 1_000_000_000) as i64);
        mem::write(p + 8, ((nanos / 1000) % 1_000_000) as i32);
    }
    ret(m, 0)
}

fn sigaction(m: &mut dyn Machine) -> Result<()> {
    // Signals are never delivered; report the default action as before.
    zero(m.x(2), 16);
    ret(m, 0)
}

fn uname(m: &mut dyn Machine) -> Result<()> {
    let p = m.x(0);
    zero(p, 5 * 256);
    let fields = [
        "Darwin",
        "localhost",
        "24.0.0",
        "Darwin Kernel Version 24.0.0",
        "iPhone",
    ];
    for (i, f) in fields.iter().enumerate() {
        let b = f.as_bytes();
        let n = b.len().min(255);
        // SAFETY: each field is 256 bytes.
        unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), (p + i as u64 * 256) as *mut u8, n) };
    }
    ret(m, 0)
}

/// Days since 1970-01-01 to (year, month 1-12, day 1-31).
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if mo <= 2 { 1 } else { 0 };
    (y, mo, d)
}

/// `localtime_r` (in the host's time zone, when `local`) and `gmtime_r`.
/// The `struct tm` that `localtime` and `gmtime` return, one per thread
/// as Darwin's are, kept for good.
fn static_tm() -> u64 {
    thread_local! {
        static TM: u64 = mem::leak(64);
    }
    TM.with(|t| *t)
}

fn broken_down(m: &mut dyn Machine, local: bool) -> Result<()> {
    let (tp, out) = (m.x(0), m.x(1));
    // SAFETY: the caller passes a `time_t *`.
    let t: i64 = unsafe { mem::read(tp) };
    let zone = if local {
        crate::host::current().environment().time_zone(t)
    } else {
        crate::host::ZoneOffset::utc()
    };
    let t = t + zone.seconds as i64;
    let days = t.div_euclid(86_400);
    let secs = t.rem_euclid(86_400);
    let (y, mo, d) = civil_from_days(days);
    let jan1 = {
        // Days from 1970-01-01 to January 1 of `y`.
        let y1 = y - 1;
        365 * (y - 1970) + (y1 / 4 - 1969 / 4) - (y1 / 100 - 1969 / 100) + (y1 / 400 - 1969 / 400)
    };
    let fields = [
        secs % 60,
        (secs / 60) % 60,
        secs / 3600,
        d,
        mo - 1,
        y - 1900,
        (days + 4).rem_euclid(7),
        days - jan1,
        zone.daylight_saving as i64,
    ];
    zero(out, 56);
    crate::process_local! {
        /// Each zone abbreviation `tm_zone` has pointed to, kept for good
        /// as the C library keeps its own.
        static ZONES: Mutex<HashMap<String, u64>> = Mutex::new(HashMap::new());
    }
    let name = ZONES.with(|z| {
        *z.lock()
            .unwrap()
            .entry(zone.abbreviation.clone())
            .or_insert_with(|| mem::leak_cstr(&zone.abbreviation))
    });
    // SAFETY: the caller passes a `struct tm *` (56 bytes on Darwin).
    unsafe {
        for (i, v) in fields.iter().enumerate() {
            mem::write(out + i as u64 * 4, *v as i32);
        }
        // tm_gmtoff, then tm_zone.
        mem::write(out + 40, zone.seconds as i64);
        mem::write(out + 48, name);
    }
    ret(m, out)
}

/// Days from 1970-01-01 to a proleptic Gregorian date (month 1 to 12).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The seconds since 1970 that a `struct tm`'s fields name, read as the
/// fields of the wall clock (out-of-range fields carry over, as `mktime`
/// allows).
fn tm_wall_seconds(tm: u64) -> i64 {
    // SAFETY: the caller passes a `struct tm *`.
    let f = |i: u64| unsafe { mem::read::<i32>(tm + 4 * i) } as i64;
    let (sec, min, hour, mday, mon, year) = (f(0), f(1), f(2), f(3), f(4), f(5));
    let y = 1900 + year + mon.div_euclid(12);
    let mo = mon.rem_euclid(12) + 1;
    let days = days_from_civil(y, mo, 1) + mday - 1;
    days * 86_400 + hour * 3600 + min * 60 + sec
}

/// `mktime` (local) and `timegm`: the time a `struct tm` names, with the
/// structure normalized and its weekday, day of the year and zone filled in.
fn make_time(m: &mut dyn Machine, local: bool) -> Result<()> {
    let tm = m.x(0);
    let wall = tm_wall_seconds(tm);
    let t = if local {
        let env = crate::host::current().environment();
        let guess = wall - env.time_zone(wall).seconds as i64;
        wall - env.time_zone(guess).seconds as i64
    } else {
        wall
    };
    let cell = mem::alloc(8);
    // SAFETY: a fresh 8-byte allocation.
    unsafe { mem::write(cell, t) };
    m.set_x(0, cell);
    m.set_x(1, tm);
    broken_down(m, local)?;
    mem::free(cell);
    ret(m, t as u64)
}

const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// `strftime` in the POSIX locale.
fn strftime(m: &mut dyn Machine) -> Result<()> {
    // size_t strftime(char *s, size_t max, const char *format, const struct tm *tm)
    let (buf, max, fmt, tm) = (m.x(0), m.x(1) as usize, m.x(2), m.x(3));
    // SAFETY: a C string.
    let fmt = unsafe { super::format::c_bytes(fmt, None) };
    let out = format_tm(&fmt, tm);
    if out.len() + 1 > max {
        return ret(m, 0);
    }
    // SAFETY: the caller passes `max` writable bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(out.as_ptr(), buf as *mut u8, out.len());
        mem::write(buf + out.len() as u64, 0u8);
    }
    ret(m, out.len() as u64)
}

fn format_tm(fmt: &[u8], tm: u64) -> Vec<u8> {
    // SAFETY: the caller passes a `struct tm *`.
    let f = |i: u64| unsafe { mem::read::<i32>(tm + 4 * i) } as i64;
    let (sec, min, hour, mday, mon, year, wday, yday) =
        (f(0), f(1), f(2), f(3), f(4), f(5), f(6), f(7));
    // SAFETY: as above: tm_gmtoff and tm_zone.
    let (gmtoff, zone) = unsafe { (mem::read::<i64>(tm + 40), mem::read::<u64>(tm + 48)) };
    let wday = wday.rem_euclid(7) as usize;
    let mon = mon.rem_euclid(12) as usize;
    let y = year + 1900;
    let h12 = if hour % 12 == 0 { 12 } else { hour % 12 };
    let mut out = String::new();
    let mut i = 0;
    while i < fmt.len() {
        let c = fmt[i];
        i += 1;
        if c != b'%' || i >= fmt.len() {
            out.push(c as char);
            continue;
        }
        let mut spec = fmt[i];
        i += 1;
        // Modifiers E and O don't change the POSIX locale's output.
        if matches!(spec, b'E' | b'O') && i < fmt.len() {
            spec = fmt[i];
            i += 1;
        }
        let piece = match spec {
            b'a' => DAYS[wday][..3].to_string(),
            b'A' => DAYS[wday].to_string(),
            b'b' | b'h' => MONTHS[mon][..3].to_string(),
            b'B' => MONTHS[mon].to_string(),
            b'c' => format!(
                "{} {} {mday:2} {hour:02}:{min:02}:{sec:02} {y}",
                &DAYS[wday][..3],
                &MONTHS[mon][..3]
            ),
            b'C' => format!("{:02}", y.div_euclid(100)),
            b'd' => format!("{mday:02}"),
            b'D' => format!("{:02}/{mday:02}/{:02}", mon + 1, y.rem_euclid(100)),
            b'e' => format!("{mday:2}"),
            b'F' => format!("{y}-{:02}-{mday:02}", mon + 1),
            b'H' => format!("{hour:02}"),
            b'I' => format!("{h12:02}"),
            b'j' => format!("{:03}", yday + 1),
            b'k' => format!("{hour:2}"),
            b'l' => format!("{h12:2}"),
            b'm' => format!("{:02}", mon + 1),
            b'M' => format!("{min:02}"),
            b'n' => "\n".into(),
            b'p' => (if hour < 12 { "AM" } else { "PM" }).into(),
            b'r' => format!(
                "{h12:02}:{min:02}:{sec:02} {}",
                if hour < 12 { "AM" } else { "PM" }
            ),
            b'R' => format!("{hour:02}:{min:02}"),
            b's' => {
                let days = days_from_civil(y, mon as i64 + 1, mday);
                (days * 86_400 + hour * 3600 + min * 60 + sec - gmtoff).to_string()
            }
            b'S' => format!("{sec:02}"),
            b't' => "\t".into(),
            b'T' => format!("{hour:02}:{min:02}:{sec:02}"),
            b'u' => (if wday == 0 { 7 } else { wday }).to_string(),
            b'w' => wday.to_string(),
            b'x' => format!("{:02}/{mday:02}/{:02}", mon + 1, y.rem_euclid(100)),
            b'X' => format!("{hour:02}:{min:02}:{sec:02}"),
            b'y' => format!("{:02}", y.rem_euclid(100)),
            b'Y' => y.to_string(),
            b'z' => {
                let a = gmtoff.abs();
                let sign = if gmtoff < 0 { '-' } else { '+' };
                format!("{sign}{:02}{:02}", a / 3600, a % 3600 / 60)
            }
            b'Z' if zone != 0 => {
                // SAFETY: tm_zone is a C string.
                unsafe { mem::cstr(zone) }
            }
            b'Z' => String::new(),
            b'%' => "%".into(),
            b'U' => format!("{:02}", (yday + 7 - wday as i64) / 7),
            b'W' => format!("{:02}", (yday + 7 - (wday as i64 + 6) % 7) / 7),
            other => format!("%{}", other as char),
        };
        out.push_str(&piece);
    }
    out.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_round_trip() {
        for d in [-800_000, -1, 0, 1, 19_723, 60_000] {
            let (y, m, day) = civil_from_days(d);
            assert_eq!(days_from_civil(y, m, day), d);
        }
    }

    #[test]
    fn civil_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(19_723), (2024, 1, 1));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
    }
}
