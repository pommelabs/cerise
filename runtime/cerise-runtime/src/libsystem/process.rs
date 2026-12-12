//! The process: `errno`, `argv`, the environment, time, randomness and
//! `abort`. Unwinding is LLVM's libunwind, which runs as app code from the
//! system root (it is part of libSystem on iOS).

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::format::c_bytes;
use super::{ret, ret_i};
use crate::mem;

pub(crate) const PAGE_SIZE: u64 = 16384;

struct Cells {
    argc: u64,
    argv: u64,
    environ: u64,
    progname: u64,
    stack_guard: u64,
    started: std::time::Instant,
}

thread_local! {
    /// errno is per thread.
    static ERRNO: u64 = mem::leak(8);
}

crate::process_local! {
    static CELLS: Cells = Cells {
        argc: mem::leak(8),
        argv: mem::leak(8),
        environ: {
            let p = mem::leak(8);
            // SAFETY: fresh allocations; an empty environment.
            unsafe { mem::write(p, mem::leak(8)) };
            p
        },
        progname: {
            let p = mem::leak(8);
            // SAFETY: fresh allocation.
            unsafe { mem::write(p, mem::leak_cstr("app")) };
            p
        },
        stack_guard: {
            let p = mem::leak(8);
            // SAFETY: fresh allocation.
            unsafe { mem::write(p, 0x2f8a_c3d1_5e07_b964u64) };
            p
        },
        started: crate::sched::now(),
    };
}

fn cells<R>(f: impl FnOnce(&Cells) -> R) -> R {
    CELLS.with(f)
}

/// Nanoseconds since the app started.
pub(crate) fn uptime_nanos() -> u64 {
    cells(|c| (crate::sched::now() - c.started).as_nanos() as u64)
}

/// `mach_absolute_time`'s timebase, as on arm64 devices: 24 MHz ticks,
/// 125/3 nanoseconds each. The concurrency runtime assumes it when it
/// makes dispatch times.
pub(crate) const TIMEBASE_NUMER: u64 = 125;
pub(crate) const TIMEBASE_DENOM: u64 = 3;

/// Nanoseconds as `mach_absolute_time` ticks.
pub(crate) fn nanos_to_ticks(n: u64) -> u64 {
    (n as u128 * TIMEBASE_DENOM as u128 / TIMEBASE_NUMER as u128) as u64
}

/// `mach_absolute_time` ticks as nanoseconds.
pub(crate) fn ticks_to_nanos(t: u64) -> u64 {
    (t as u128 * TIMEBASE_NUMER as u128 / TIMEBASE_DENOM as u128).min(u64::MAX as u128) as u64
}

/// `mach_absolute_time`: ticks since the app started.
pub(crate) fn uptime_ticks() -> u64 {
    nanos_to_ticks(uptime_nanos())
}

/// Sets `errno` for the app.
pub(crate) fn set_errno(v: u64) {
    // SAFETY: the errno cell is a live 8-byte allocation.
    ERRNO.with(|&e| unsafe { mem::write(e, v as i32) });
}

/// Records the app's `argc`, `argv` and `envp`, as `main` receives them,
/// for `_NSGetArgc`, `_NSGetArgv`, `_NSGetEnviron` and `getprogname`.
pub fn set_args(argc: u64, argv: u64, envp: u64) {
    cells(|c| {
        // SAFETY: the cells are live allocations; `argv[0]` is a C string.
        unsafe {
            mem::write(c.argc, argc as i32);
            mem::write(c.argv, argv);
            if envp != 0 {
                mem::write(c.environ, envp);
            }
            if argc > 0 {
                let path = mem::cstr(mem::read(argv));
                let name = path.rsplit('/').next().unwrap_or(&path);
                mem::write(c.progname, mem::leak_cstr(name));
            }
        }
    });
}

/// The process's arguments, `argv[0]` first.
pub(crate) fn arguments() -> Vec<String> {
    cells(|c| {
        // SAFETY: argc/argv as `set_args` stored them; argv holds argc C strings.
        unsafe {
            let argc: i32 = mem::read(c.argc);
            let argv: u64 = mem::read(c.argv);
            if argv == 0 {
                return Vec::new();
            }
            (0..argc.max(0) as u64)
                .map(|i| mem::cstr(mem::read(argv + i * 8)))
                .collect()
        }
    })
}

/// The environment as `NAME=value` strings.
pub(crate) fn environment() -> Vec<String> {
    let environ = cells(|c| c.environ);
    let mut out = Vec::new();
    // SAFETY: the environment is a NULL-terminated array of C strings.
    unsafe {
        let mut p: u64 = mem::read(environ);
        while p != 0 {
            let entry: u64 = mem::read(p);
            if entry == 0 {
                break;
            }
            out.push(String::from_utf8_lossy(&c_bytes(entry, None)).into_owned());
            p += 8;
        }
    }
    out
}

/// The app's environment variable `name`, if set.
pub(crate) fn env_var(name: &str) -> Option<String> {
    let prefix = format!("{name}=");
    environment()
        .into_iter()
        .find_map(|e| e.strip_prefix(&prefix).map(str::to_owned))
}

pub(super) fn data() -> Vec<(&'static str, u64)> {
    cells(|c| {
        vec![
            ("___progname", c.progname),
            ("___stack_chk_guard", c.stack_guard),
            ("_environ", c.environ),
        ]
    })
}

/// The app's call stack from `pc`, the link register and the frame
/// pointer, by walking frame records, symbolized; for crash reports.
pub fn backtrace(pc: u64, lr: u64, fp: u64) -> Vec<String> {
    let mut lines = vec![super::dyld::symbolize(pc), super::dyld::symbolize(lr)];
    let mut fp = fp;
    // A crashed thread's frame pointer can be anything: follow it only
    // through memory known to be readable.
    let readable = readable_ranges();
    let can_read = |a: u64| readable.iter().any(|&(lo, hi)| a >= lo && a + 16 <= hi);
    while fp > 0x1000 && fp.is_multiple_of(16) && lines.len() < 64 && can_read(fp) {
        // SAFETY: a frame record { previous fp, return address }, as arm64
        // code built with frame pointers keeps.
        let (next, ret): (u64, u64) = unsafe { (mem::read(fp), mem::read(fp + 8)) };
        if ret == 0 {
            break;
        }
        lines.push(super::dyld::symbolize(ret));
        if next <= fp {
            break;
        }
        fp = next;
    }
    lines
}

/// The host's readable memory ranges, from /proc/self/maps where the host
/// has one. Elsewhere none are known, and backtraces stop at the
/// registers.
fn readable_ranges() -> Vec<(u64, u64)> {
    let Ok(maps) = std::fs::read_to_string("/proc/self/maps") else {
        return Vec::new();
    };
    maps.lines()
        .filter_map(|l| {
            let mut parts = l.split_whitespace();
            let (range, perms) = (parts.next()?, parts.next()?);
            if !perms.starts_with('r') {
                return None;
            }
            let (lo, hi) = range.split_once('-')?;
            Some((
                u64::from_str_radix(lo, 16).ok()?,
                u64::from_str_radix(hi, 16).ok()?,
            ))
        })
        .collect()
}

/// With `CERISE_BACKTRACE` set, logs the app's call stack, for finding
/// where a crash comes from.
pub(crate) fn log_backtrace(m: &dyn Machine) {
    if !crate::host::switch("CERISE_BACKTRACE") {
        return;
    }
    for (i, l) in backtrace(m.x(30), m.x(30), m.x(29))
        .iter()
        .enumerate()
        .skip(1)
    {
        crate::env::log(&format!("  #{} {l}", i - 1));
    }
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("___error", |m| ret(m, ERRNO.with(|&e| e))),
        ("__NSGetArgc", |m| ret(m, cells(|c| c.argc))),
        ("__NSGetArgv", |m| ret(m, cells(|c| c.argv))),
        ("__NSGetEnviron", |m| ret(m, cells(|c| c.environ))),
        ("_getprogname", |m| {
            // SAFETY: the progname cell holds a C string pointer.
            ret(m, cells(|c| unsafe { mem::read(c.progname) }))
        }),
        ("_getenv", getenv),
        ("_setenv", setenv),
        ("_unsetenv", |m| {
            // SAFETY: a C string.
            let name = unsafe { mem::cstr(m.x(0)) };
            if name.is_empty() || name.contains('=') {
                set_errno(22);
                return ret(m, u64::MAX);
            }
            set_environment(&name, None);
            ret(m, 0)
        }),
        ("_putenv", |m| {
            // SAFETY: a C string, "NAME=value".
            let entry = unsafe { mem::cstr(m.x(0)) };
            match entry.split_once('=') {
                Some((name, value)) if !name.is_empty() => {
                    set_environment(name, Some(value));
                    ret(m, 0)
                }
                _ => {
                    set_errno(22);
                    ret(m, u64::MAX)
                }
            }
        }),
        ("_confstr", confstr),
        // No other processes: the sandbox refuses to fork or exec, and
        // there are no children to wait for.
        ("_fork", |m| refuse(m, 1)),
        ("_vfork", |m| refuse(m, 1)),
        ("_execv", |m| refuse(m, 1)),
        ("_execve", |m| refuse(m, 1)),
        ("_execvp", |m| refuse(m, 1)),
        ("_posix_spawn", |m| ret(m, 1)),
        ("_posix_spawnp", |m| ret(m, 1)),
        ("_waitpid", |m| refuse(m, 10)),
        ("_wait", |m| refuse(m, 10)),
        ("_setsid", |m| refuse(m, 1)),
        ("_setpgid", |m| refuse(m, 1)),
        ("_setuid", |m| refuse(m, 1)),
        ("_setgid", |m| refuse(m, 1)),
        ("_setgroups", |m| refuse(m, 1)),
        ("_abort", |m| {
            log_backtrace(m);
            Err(Trap::Crash(match crate::objc::uncaught_exception() {
                Some(reason) => format!("the app called abort(): {reason}"),
                None => "the app called abort()".into(),
            }))
        }),
        ("___stack_chk_fail", |_| {
            Err(Trap::Crash(
                "stack protector: the stack was overwritten".into(),
            ))
        }),
        ("___assert_rtn", assert_rtn),
        ("___cxa_atexit", |m| ret(m, 0)),
        ("_atexit", |m| ret(m, 0)),
        ("_atexit_b", |m| ret(m, 0)),
        ("_arc4random", |m| ret(m, random() as u32 as u64)),
        ("_arc4random_uniform", arc4random_uniform),
        ("_arc4random_buf", arc4random_buf),
        ("_clock_gettime", clock_gettime),
        ("_host_get_clock_service", host_get_clock_service),
        ("_clock_get_time", clock_get_time),
        ("_clock_gettime_nsec_np", clock_gettime_nsec),
        ("_clock_getres", clock_getres),
        ("_gettimeofday", gettimeofday),
        ("_time", time),
        ("_mach_absolute_time", |m| ret(m, uptime_ticks())),
        ("_mach_continuous_time", |m| ret(m, uptime_ticks())),
        ("_mach_approximate_time", |m| ret(m, uptime_ticks())),
        ("_sysconf", sysconf),
        ("_getpagesize", |m| ret(m, PAGE_SIZE)),
        ("_getpid", |m| ret(m, 1)),
        ("_getppid", |m| ret(m, 1)),
        // The mobile user, as on a device.
        ("_getuid", |m| ret(m, 501)),
        ("_geteuid", |m| ret(m, 501)),
        ("_getgid", |m| ret(m, 501)),
        ("_getegid", |m| ret(m, 501)),
        ("_random", |m| ret(m, random() & 0x7fff_ffff)),
        ("_rand", |m| ret(m, random() & 0x7fff_ffff)),
        ("_rand_r", |m| {
            let p = m.x(0) as *mut u32;
            if p.is_null() {
                return ret(m, 0);
            }
            // SAFETY: the caller's seed, an unsigned int.
            let v = unsafe {
                let (next, v) = rand_r_step(p.read_unaligned());
                p.write_unaligned(next);
                v
            };
            ret(m, v as u64)
        }),
        ("_srandom", |_| Ok(())),
        ("_srand", |_| Ok(())),
        ("_srandomdev", |_| Ok(())),
        ("_isatty", |m| ret(m, 0)),
        ("_getcwd", getcwd),
        ("_strerror", strerror),
        ("_strerror_r", strerror_r),
        ("_backtrace", |m| ret(m, 0)),
    ]
}

fn getenv(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: a C string.
    let name = unsafe { mem::cstr(m.x(0)) };
    let environ = cells(|c| c.environ);
    let mut found = 0;
    // SAFETY: the environment is a NULL-terminated array of C strings.
    unsafe {
        let mut p: u64 = mem::read(environ);
        while p != 0 {
            let entry: u64 = mem::read(p);
            if entry == 0 {
                break;
            }
            let bytes = c_bytes(entry, None);
            if bytes.len() > name.len()
                && bytes.starts_with(name.as_bytes())
                && bytes[name.len()] == b'='
            {
                found = entry + name.len() as u64 + 1;
                break;
            }
            p += 8;
        }
    }
    ret(m, found)
}

/// Fails with `errno`, returning -1.
fn refuse(m: &mut dyn Machine, errno: u64) -> Result<()> {
    set_errno(errno);
    ret(m, u64::MAX)
}

/// Sets (or with `None`, removes) a variable, by building a new array
/// for `environ`. The old array and strings are kept, as pointers the app
/// got from `getenv` must stay valid.
fn set_environment(name: &str, value: Option<&str>) {
    let prefix = format!("{name}=");
    let mut entries: Vec<String> = environment()
        .into_iter()
        .filter(|e| !e.starts_with(&prefix))
        .collect();
    if let Some(v) = value {
        entries.push(format!("{name}={v}"));
    }
    let array = mem::leak(8 * (entries.len() + 1));
    // SAFETY: a fresh array of `entries.len() + 1` pointers, and the
    // `environ` variable.
    unsafe {
        for (i, e) in entries.iter().enumerate() {
            let s = mem::leak_cstr(e);
            mem::write(array + 8 * i as u64, s);
        }
        mem::write(array + 8 * entries.len() as u64, 0u64);
        mem::write(cells(|c| c.environ), array);
    }
}

fn setenv(m: &mut dyn Machine) -> Result<()> {
    // int setenv(const char *name, const char *value, int overwrite)
    // SAFETY: C strings.
    let (name, value) = unsafe { (mem::cstr(m.x(0)), mem::cstr(m.x(1))) };
    let overwrite = m.x(2) as i32 != 0;
    if name.is_empty() || name.contains('=') {
        return refuse(m, 22);
    }
    let prefix = format!("{name}=");
    let present = environment().iter().any(|e| e.starts_with(&prefix));
    if overwrite || !present {
        set_environment(&name, Some(&value));
    }
    ret(m, 0)
}

/// `confstr`: the per-user folders in the app's container, and `PATH`.
fn confstr(m: &mut dyn Machine) -> Result<()> {
    // size_t confstr(int name, char *buf, size_t len)
    let (name, buf, len) = (m.x(0) as i32, m.x(1), m.x(2) as usize);
    let home = environment()
        .into_iter()
        .find_map(|e| e.strip_prefix("HOME=").map(str::to_string))
        .unwrap_or_default();
    let value = match name {
        1 => "/usr/bin:/bin:/usr/sbin:/sbin".to_string(),
        65536 => format!("{home}/"),
        65537 => format!("{home}/tmp/"),
        65538 => format!("{home}/Library/Caches/"),
        _ => return refuse(m, 22).and_then(|_| ret(m, 0)),
    };
    if buf != 0 && len > 0 {
        let n = value.len().min(len - 1);
        // SAFETY: the caller passes `len` writable bytes.
        unsafe {
            std::ptr::copy_nonoverlapping(value.as_ptr(), buf as *mut u8, n);
            mem::write(buf + n as u64, 0u8);
        }
    }
    ret(m, value.len() as u64 + 1)
}

fn assert_rtn(m: &mut dyn Machine) -> Result<()> {
    // void __assert_rtn(const char *func, const char *file, int line, const char *expr)
    // SAFETY: C strings (any of which may be NULL).
    let (func, file, expr) = unsafe { (mem::cstr(m.x(0)), mem::cstr(m.x(1)), mem::cstr(m.x(3))) };
    let line = m.x(2) as i32;
    Err(Trap::Crash(format!(
        "assertion failed: {expr}, function {func}, file {file}, line {line}"
    )))
}

/// A pseudo-random 64-bit value. Not cryptographic.
pub(crate) fn random() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    if let Some(v) = crate::sched::random() {
        return v;
    }
    thread_local! {
        static STATE: std::cell::Cell<u64> = std::cell::Cell::new({
            let mut h = std::collections::hash_map::RandomState::new().build_hasher();
            h.write_u64(0x9e37_79b9_7f4a_7c15);
            h.finish() | 1
        });
    }
    STATE.with(|s| {
        // xorshift64*
        let mut x = s.get();
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        s.set(x);
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    })
}

fn arc4random_uniform(m: &mut dyn Machine) -> Result<()> {
    let bound = m.x(0) as u32;
    let v = if bound < 2 {
        0
    } else {
        (random() % bound as u64) as u32
    };
    ret(m, v as u64)
}

fn arc4random_buf(m: &mut dyn Machine) -> Result<()> {
    let (p, n) = (m.x(0), m.x(1));
    for i in 0..n {
        // SAFETY: the caller passes `n` writable bytes.
        unsafe { mem::write(p + i, random() as u8) };
    }
    Ok(())
}

const CLOCK_REALTIME: u64 = 0;

fn now_nanos(clock: u64) -> u128 {
    if clock == CLOCK_REALTIME {
        crate::host::platform::since_epoch().as_nanos()
    } else {
        cells(|c| (crate::sched::now() - c.started).as_nanos())
    }
}

fn clock_gettime(m: &mut dyn Machine) -> Result<()> {
    let (clock, ts) = (m.x(0), m.x(1));
    let n = now_nanos(clock);
    // SAFETY: the caller passes a `struct timespec`.
    unsafe {
        mem::write(ts, (n / 1_000_000_000) as i64);
        mem::write(ts + 8, (n % 1_000_000_000) as i64);
    }
    ret(m, 0)
}

/// The Mach clock ports `host_get_clock_service` hands out: the system
/// clock (uptime) and the calendar clock (time since 1970).
const SYSTEM_CLOCK_PORT: u32 = 0x3003;
const CALENDAR_CLOCK_PORT: u32 = 0x3007;

fn host_get_clock_service(m: &mut dyn Machine) -> Result<()> {
    let (id, out) = (m.x(1), m.x(2));
    let port = match id {
        0 | 2 => SYSTEM_CLOCK_PORT, // SYSTEM_CLOCK, REALTIME_CLOCK
        1 => CALENDAR_CLOCK_PORT,
        _ => return ret(m, 4), // KERN_INVALID_ARGUMENT
    };
    if out != 0 {
        // SAFETY: the caller passes a `clock_serv_t *`.
        unsafe { mem::write(out, port) };
    }
    ret(m, 0)
}

/// `clock_get_time` fills a `mach_timespec_t` (32-bit seconds and
/// nanoseconds).
fn clock_get_time(m: &mut dyn Machine) -> Result<()> {
    let (port, ts) = (m.x(0) as u32, m.x(1));
    let n = match port {
        CALENDAR_CLOCK_PORT => now_nanos(CLOCK_REALTIME),
        SYSTEM_CLOCK_PORT => now_nanos(CLOCK_REALTIME + 1),
        _ => return ret(m, 4), // KERN_INVALID_ARGUMENT
    };
    if ts != 0 {
        // SAFETY: the caller passes a `mach_timespec_t`.
        unsafe {
            mem::write(ts, (n / 1_000_000_000) as u32);
            mem::write(ts + 4, (n % 1_000_000_000) as i32);
        }
    }
    ret(m, 0)
}

/// Every clock counts in nanoseconds.
fn clock_getres(m: &mut dyn Machine) -> Result<()> {
    let ts = m.x(1);
    if ts != 0 {
        // SAFETY: the caller passes a `struct timespec`.
        unsafe {
            mem::write(ts, 0i64);
            mem::write(ts + 8, 1i64);
        }
    }
    ret(m, 0)
}

fn clock_gettime_nsec(m: &mut dyn Machine) -> Result<()> {
    let n = now_nanos(m.x(0));
    ret(m, n as u64)
}

fn gettimeofday(m: &mut dyn Machine) -> Result<()> {
    let tv = m.x(0);
    if tv != 0 {
        let n = now_nanos(CLOCK_REALTIME);
        // SAFETY: the caller passes a `struct timeval` (8-byte seconds, 4-byte
        // microseconds).
        unsafe {
            mem::write(tv, (n / 1_000_000_000) as i64);
            mem::write(tv + 8, ((n % 1_000_000_000) / 1000) as i32);
        }
    }
    ret(m, 0)
}

fn time(m: &mut dyn Machine) -> Result<()> {
    let t = (now_nanos(CLOCK_REALTIME) / 1_000_000_000) as i64;
    let p = m.x(0);
    if p != 0 {
        // SAFETY: the caller passes a `time_t` to fill in.
        unsafe { mem::write(p, t) };
    }
    ret_i(m, t)
}

fn sysconf(m: &mut dyn Machine) -> Result<()> {
    let v: i64 = match m.x(0) {
        29 => PAGE_SIZE as i64,
        57 | 58 => 1,
        _ => -1,
    };
    ret_i(m, v)
}

fn getcwd(m: &mut dyn Machine) -> Result<()> {
    let (buf, size) = (m.x(0), m.x(1) as usize);
    let cwd = super::cwd::display();
    let need = cwd.len() + 1;
    if (buf != 0 || size != 0) && size < need {
        set_errno(34);
        return ret(m, 0);
    }
    let buf = if buf == 0 { mem::alloc(need) } else { buf };
    // SAFETY: `buf` has room for the path and its terminator.
    unsafe {
        std::ptr::copy_nonoverlapping(cwd.as_ptr(), buf as *mut u8, cwd.len());
        mem::write(buf + cwd.len() as u64, 0u8);
    }
    ret(m, buf)
}

/// Darwin's error messages, by `errno` (the BSD texts).
const ERROR_TEXTS: [&str; 107] = [
    "Undefined error: 0",
    "Operation not permitted",
    "No such file or directory",
    "No such process",
    "Interrupted system call",
    "Input/output error",
    "Device not configured",
    "Argument list too long",
    "Exec format error",
    "Bad file descriptor",
    "No child processes",
    "Resource deadlock avoided",
    "Cannot allocate memory",
    "Permission denied",
    "Bad address",
    "Block device required",
    "Resource busy",
    "File exists",
    "Cross-device link",
    "Operation not supported by device",
    "Not a directory",
    "Is a directory",
    "Invalid argument",
    "Too many open files in system",
    "Too many open files",
    "Inappropriate ioctl for device",
    "Text file busy",
    "File too large",
    "No space left on device",
    "Illegal seek",
    "Read-only file system",
    "Too many links",
    "Broken pipe",
    "Numerical argument out of domain",
    "Result too large",
    "Resource temporarily unavailable",
    "Operation now in progress",
    "Operation already in progress",
    "Socket operation on non-socket",
    "Destination address required",
    "Message too long",
    "Protocol wrong type for socket",
    "Protocol not available",
    "Protocol not supported",
    "Socket type not supported",
    "Operation not supported",
    "Protocol family not supported",
    "Address family not supported by protocol family",
    "Address already in use",
    "Can't assign requested address",
    "Network is down",
    "Network is unreachable",
    "Network dropped connection on reset",
    "Software caused connection abort",
    "Connection reset by peer",
    "No buffer space available",
    "Socket is already connected",
    "Socket is not connected",
    "Can't send after socket shutdown",
    "Too many references: can't splice",
    "Operation timed out",
    "Connection refused",
    "Too many levels of symbolic links",
    "File name too long",
    "Host is down",
    "No route to host",
    "Directory not empty",
    "Too many processes",
    "Too many users",
    "Disc quota exceeded",
    "Stale NFS file handle",
    "Too many levels of remote in path",
    "RPC struct is bad",
    "RPC version wrong",
    "RPC prog. not avail",
    "Program version wrong",
    "Bad procedure for program",
    "No locks available",
    "Function not implemented",
    "Inappropriate file type or format",
    "Authentication error",
    "Need authenticator",
    "Device power is off",
    "Device error",
    "Value too large to be stored in data type",
    "Bad executable (or shared library)",
    "Bad CPU type in executable",
    "Shared library version mismatch",
    "Malformed Mach-o file",
    "Operation canceled",
    "Identifier removed",
    "No message of desired type",
    "Illegal byte sequence",
    "Attribute not found",
    "Bad message",
    "EMULTIHOP (Reserved)",
    "No message available on STREAM",
    "ENOLINK (Reserved)",
    "No STREAM resources",
    "Not a STREAM",
    "Protocol error",
    "STREAM ioctl timeout",
    "Operation not supported on socket",
    "Policy not found",
    "State not recoverable",
    "Previous owner died",
    "Interface output queue is full",
];

fn error_text(n: i32) -> String {
    match usize::try_from(n).ok().and_then(|i| ERROR_TEXTS.get(i)) {
        Some(s) => (*s).to_owned(),
        None => format!("Unknown error: {n}"),
    }
}

fn strerror(m: &mut dyn Machine) -> Result<()> {
    let s = error_text(m.x(0) as i32);
    ret(m, mem::leak_cstr(&s))
}

fn strerror_r(m: &mut dyn Machine) -> Result<()> {
    let (n, buf, len) = (m.x(0) as i32, m.x(1), m.x(2) as usize);
    let s = error_text(n);
    if len == 0 {
        return ret(m, 34);
    }
    let c = s.len().min(len - 1);
    // SAFETY: `buf` has room for `len` bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(s.as_ptr(), buf as *mut u8, c);
        mem::write(buf + c as u64, 0u8);
    }
    ret(m, if c < s.len() { 34 } else { 0 })
}

/// One step of `rand_r`: the Park–Miller "minimal standard" generator, as
/// FreeBSD's libc (and so Apple's) computes it with Schrage's method. The
/// next seed and the value, 0 to 2^31 - 2.
fn rand_r_step(seed: u32) -> (u32, u32) {
    let x = (i64::from(seed) % 0x7fff_fffe) + 1;
    let (hi, lo) = (x / 127_773, x % 127_773);
    let mut x = 16_807 * lo - 2_836 * hi;
    if x < 0 {
        x += 0x7fff_ffff;
    }
    let v = (x - 1) as u32;
    (v, v)
}

#[cfg(test)]
mod rand_tests {
    #[test]
    fn rand_r_is_the_minimal_standard_generator() {
        // Seed 0 is x = 1: 16807 - 1 is the first value.
        assert_eq!(super::rand_r_step(0), (16_806, 16_806));
        // The sequence from a seed is the same each time.
        let mut s = 42;
        let a: Vec<u32> = (0..3)
            .map(|_| {
                let (n, v) = super::rand_r_step(s);
                s = n;
                v
            })
            .collect();
        assert_eq!(a[0], 16_807 * 43 - 1);
        assert!(a.iter().all(|&v| v < 0x7fff_ffff));
    }
}
