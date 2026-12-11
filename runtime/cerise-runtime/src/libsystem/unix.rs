//! More of the C library: the calls that ported Unix libraries (GLib,
//! GStreamer, libgcrypt, QEMU) make beyond what Apple's own frameworks use:
//! `stpcpy` and `memmem`, the user database, `nl_langinfo`, and the
//! `posix_spawn` attribute calls that come before a spawn the sandbox
//! refuses.

use cerise_abi::{HostFn, Machine, Result};

use super::format::c_bytes;
use super::posix::fail;
use super::{ret, ret_i};
use crate::mem;

const ENOSYS: u64 = 78;

const EPERM: u64 = 1;
const ENOENT: u64 = 2;
const ENOTSUP: u64 = 45;
const ENOATTR: u64 = 93;

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_sigwait", sigwait),
        ("_umask", umask),
        ("_strtok", strtok),
        ("_msync", |m| ret(m, 0)),
        ("_inet_aton", inet_aton),
        ("_inet_ntoa", inet_ntoa),
        ("_cfmakeraw", cfmakeraw),
        // `cfsetispeed` and `cfsetospeed`: the speeds sit after the flags
        // and control characters of a Darwin `struct termios`.
        ("_cfsetispeed", |m| {
            // SAFETY: a `struct termios *`.
            unsafe { mem::write(m.x(0) + 56, m.x(1)) };
            ret(m, 0)
        }),
        ("_cfsetospeed", |m| {
            // SAFETY: a `struct termios *`.
            unsafe { mem::write(m.x(0) + 64, m.x(1)) };
            ret(m, 0)
        }),
        ("_tcsendbreak", |m| ret(m, 0)),
        // There are no terminals, device nodes or other users here.
        ("_openpty", |m| fail(m, ENOENT)),
        ("_ptsname", |m| ret(m, 0)),
        ("_devname", |m| ret(m, mem::leak_cstr("??"))),
        ("_mknod", |m| fail(m, EPERM)),
        ("_chroot", |m| fail(m, EPERM)),
        ("_daemon", |m| fail(m, ENOSYS)),
        ("_initgroups", |m| ret(m, 0)),
        ("_mach_port_deallocate", |m| ret(m, 0)),
        // Shared memory between processes, which the sandbox keeps apart.
        ("_shm_open", |m| fail(m, ENOSYS)),
        ("_shm_unlink", |m| fail(m, ENOENT)),
        // Files carry no extended attributes here.
        ("_fgetxattr", |m| fail(m, ENOATTR)),
        ("_flistxattr", |m| ret(m, 0)),
        ("_fremovexattr", |m| fail(m, ENOATTR)),
        ("_fsetxattr", |m| fail(m, ENOTSUP)),
        ("_stpcpy", stpcpy),
        // The `_chk` form takes the destination's size last.
        ("___stpcpy_chk", stpcpy),
        ("_memmem", memmem),
        ("_wmemcpy", wmemcpy),
        ("_wmemset", wmemset),
        ("_strsignal", strsignal),
        ("_nl_langinfo", nl_langinfo),
        ("_querylocale", |m| ret(m, mem::leak_cstr("C"))),
        // `__darwin_check_fd_set_overflow(fd, set, unlimited)`: FD_SET's
        // bounds check; 1 means the descriptor fits.
        ("___darwin_check_fd_set_overflow", |m| {
            let (fd, unlimited) = (m.x(0) as i32, m.x(2) != 0);
            ret(m, (fd >= 0 && (fd < 1024 || unlimited)) as u64)
        }),
        ("_issetugid", |m| ret(m, 0)),
        ("_getpwuid", |m| {
            let found = m.x(0) as u32 == MOBILE_UID;
            ret(m, if found { passwd() } else { 0 })
        }),
        ("_getpwnam", |m| {
            // SAFETY: a C string.
            let found = unsafe { mem::cstr(m.x(0)) } == "mobile";
            ret(m, if found { passwd() } else { 0 })
        }),
        ("_getpwuid_r", |m| {
            let found = m.x(0) as u32 == MOBILE_UID;
            passwd_r(m, found)
        }),
        ("_getpwnam_r", |m| {
            // SAFETY: a C string.
            let found = unsafe { mem::cstr(m.x(0)) } == "mobile";
            passwd_r(m, found)
        }),
        // The attribute and file-action objects are opaque pointers that
        // posix_spawn reads. Nothing is spawned (the sandbox refuses), so
        // building them up succeeds and they hold nothing.
        ("_posix_spawnattr_init", ok),
        ("_posix_spawnattr_destroy", ok),
        ("_posix_spawnattr_setflags", ok),
        ("_posix_spawnattr_setsigdefault", ok),
        ("_posix_spawnattr_setsigmask", ok),
        ("_posix_spawnattr_setpgroup", ok),
        ("_posix_spawn_file_actions_init", ok),
        ("_posix_spawn_file_actions_destroy", ok),
        ("_posix_spawn_file_actions_addclose", ok),
        ("_posix_spawn_file_actions_adddup2", ok),
        ("_posix_spawn_file_actions_addopen", ok),
        ("_posix_spawn_file_actions_addinherit_np", ok),
        ("_posix_spawn_file_actions_addchdir_np", ok),
        // Access and modification times aren't kept apart from the host's.
        ("_utime", |m| ret(m, 0)),
        ("_ldexp", |m| {
            // double ldexp(double x, int exp)
            let (x, e) = (m.d(0), m.x(0) as i32);
            m.set_d(0, ldexp(x, e));
            Ok(())
        }),
        // Walking a tree with callbacks isn't supported yet; the call
        // fails the way a missing feature does.
        ("_nftw", |m| fail(m, ENOSYS)),
    ]
}

fn ok(m: &mut dyn Machine) -> Result<()> {
    ret(m, 0)
}

fn len(p: u64) -> usize {
    // SAFETY: a C string.
    unsafe { c_bytes(p, None) }.len()
}

/// `stpcpy(dst, src)`: copies the string and returns the end of the copy,
/// where its terminator is.
fn stpcpy(m: &mut dyn Machine) -> Result<()> {
    let (d, s) = (m.x(0), m.x(1));
    let n = len(s);
    // SAFETY: `d` has room for the string and its terminator.
    unsafe { std::ptr::copy(s as *const u8, d as *mut u8, n + 1) };
    ret(m, d + n as u64)
}

/// `memmem(big, big_len, little, little_len)`: the first match, or NULL.
/// An empty needle matches at the start.
fn memmem(m: &mut dyn Machine) -> Result<()> {
    let (big, bl, little, ll) = (m.x(0), m.x(1) as usize, m.x(2), m.x(3) as usize);
    if ll == 0 {
        return ret(m, big);
    }
    if ll > bl {
        return ret(m, 0);
    }
    // SAFETY: the caller passes readable buffers of these lengths.
    let (hay, needle) = unsafe {
        (
            std::slice::from_raw_parts(big as *const u8, bl),
            std::slice::from_raw_parts(little as *const u8, ll),
        )
    };
    let at = hay.windows(ll).position(|w| w == needle);
    ret(m, at.map_or(0, |i| big + i as u64))
}

fn wmemcpy(m: &mut dyn Machine) -> Result<()> {
    let (d, s, n) = (m.x(0), m.x(1), m.x(2) as usize);
    // SAFETY: both buffers hold `n` 4-byte wide characters.
    unsafe { std::ptr::copy(s as *const u8, d as *mut u8, n * 4) };
    ret(m, d)
}

fn wmemset(m: &mut dyn Machine) -> Result<()> {
    let (d, c, n) = (m.x(0), m.x(1) as u32, m.x(2));
    for i in 0..n {
        // SAFETY: the buffer holds `n` wide characters.
        unsafe { mem::write(d + 4 * i, c) };
    }
    ret(m, d)
}

/// The signal descriptions, as in BSD's `sys_siglist`.
const SIGNALS: [&str; 32] = [
    "Signal 0",
    "Hangup",
    "Interrupt",
    "Quit",
    "Illegal instruction",
    "Trace/BPT trap",
    "Abort trap",
    "EMT trap",
    "Floating point exception",
    "Killed",
    "Bus error",
    "Segmentation fault",
    "Bad system call",
    "Broken pipe",
    "Alarm clock",
    "Terminated",
    "Urgent I/O condition",
    "Suspended (signal)",
    "Suspended",
    "Continued",
    "Child exited",
    "Stopped (tty input)",
    "Stopped (tty output)",
    "I/O possible",
    "Cputime limit exceeded",
    "Filesize limit exceeded",
    "Virtual timer expired",
    "Profiling timer expired",
    "Window size changes",
    "Information request",
    "User defined signal 1",
    "User defined signal 2",
];

fn strsignal(m: &mut dyn Machine) -> Result<()> {
    let n = m.x(0) as i32;
    let text = match usize::try_from(n).ok().and_then(|i| SIGNALS.get(i)) {
        Some(s) => s.to_string(),
        None => format!("Unknown signal: {n}"),
    };
    ret(m, mem::leak_cstr(&text))
}

/// `nl_langinfo(item)` in the C locale. `CODESET` (0) is US-ASCII, as on
/// iOS before an app sets a locale; the date and number items have their C
/// values, and anything else is the empty string.
fn nl_langinfo(m: &mut dyn Machine) -> Result<()> {
    let text = match m.x(0) {
        0 => "US-ASCII",
        1 => "%a %b %e %H:%M:%S %Y",
        2 => "%m/%d/%y",
        3 => "%H:%M:%S",
        4 => "%I:%M:%S %p",
        5 => "AM",
        6 => "PM",
        7..=13 => [
            "Sunday",
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
        ][(m.x(0) - 7) as usize],
        14..=20 => ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][(m.x(0) - 14) as usize],
        21..=32 => [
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
        ][(m.x(0) - 21) as usize],
        33..=44 => [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ][(m.x(0) - 33) as usize],
        50 => ".",
        52 => "^[yY]",
        53 => "^[nN]",
        _ => "",
    };
    ret(m, mem::leak_cstr(text))
}

/// The one user an iOS app runs as.
const MOBILE_UID: u32 = 501;
/// `sizeof(struct passwd)`: name, passwd, uid, gid, change, class, gecos,
/// dir, shell, expire.
const PASSWD_SIZE: usize = 72;

/// Fills `p` with the mobile user's entry; home is the app's `HOME`.
fn fill_passwd(p: u64) {
    let home = super::process::env_var("HOME").unwrap_or_else(|| "/".into());
    let s = mem::leak_cstr;
    // SAFETY: `p` has room for a `struct passwd`.
    unsafe {
        mem::write(p, s("mobile"));
        mem::write(p + 8, s("*"));
        mem::write(p + 16, MOBILE_UID);
        mem::write(p + 20, MOBILE_UID);
        mem::write(p + 24, 0i64);
        mem::write(p + 32, s(""));
        mem::write(p + 40, s("Mobile User"));
        mem::write(p + 48, s(&home));
        mem::write(p + 56, s("/bin/sh"));
        mem::write(p + 64, 0i64);
    }
}

fn passwd() -> u64 {
    let p = mem::leak(PASSWD_SIZE);
    fill_passwd(p);
    p
}

/// `getpw*_r(key, pwd, buf, buflen, result)`: fills `pwd` and stores it (or
/// NULL when there's no such user) in `*result`. The strings live outside
/// `buf`, which the caller may reuse; they stay valid.
fn passwd_r(m: &mut dyn Machine, found: bool) -> Result<()> {
    let (pwd, result) = (m.x(1), m.x(4));
    if found {
        fill_passwd(pwd);
    }
    // SAFETY: the caller passes a `struct passwd **`.
    unsafe { mem::write(result, if found { pwd } else { 0 }) };
    ret_i(m, 0)
}

/// `x * 2^e`, scaling in steps so the intermediate powers don't overflow.
fn ldexp(mut x: f64, mut e: i32) -> f64 {
    while e > 1000 {
        x *= 2f64.powi(1000);
        e -= 1000;
    }
    while e < -1000 {
        x *= 2f64.powi(-1000);
        e += 1000;
    }
    x * 2f64.powi(e)
}

/// `sigwait(set, sig)`: waits for a signal in `set`. Signals are never
/// delivered here, so the calling thread waits until the app ends, as
/// QEMU's signal thread does on a device with nothing to send it one.
fn sigwait(_m: &mut dyn Machine) -> Result<()> {
    loop {
        if crate::process::ending() {
            return Err(cerise_abi::Trap::Exit(0));
        }
        crate::sched::sleep(std::time::Duration::from_millis(100));
    }
}

crate::process_local! {
    static UMASK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0o022);
}

/// `umask(mask)`: the previous mask. Files are created as the host
/// allows, so the mask is only kept for the asking.
fn umask(m: &mut dyn Machine) -> Result<()> {
    let new = m.x(0) & 0o777;
    let old = UMASK.with(|u| u.swap(new, std::sync::atomic::Ordering::Relaxed));
    ret(m, old)
}

/// `strtok(s, sep)`: the next token of `s`, or of the string the last call
/// stopped in when `s` is NULL, with a per-thread place, as Darwin's is.
fn strtok(m: &mut dyn Machine) -> Result<()> {
    thread_local! {
        static NEXT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    }
    let (s, sep) = (m.x(0), m.x(1));
    let mut p = if s != 0 { s } else { NEXT.with(|n| n.get()) };
    if p == 0 {
        return ret(m, 0);
    }
    // SAFETY: a C string.
    let seps = unsafe { c_bytes(sep, None) };
    // SAFETY: `p` walks the caller's NUL-terminated string.
    unsafe {
        while mem::read::<u8>(p) != 0 && seps.contains(&mem::read::<u8>(p)) {
            p += 1;
        }
        if mem::read::<u8>(p) == 0 {
            NEXT.with(|n| n.set(0));
            return ret(m, 0);
        }
        let start = p;
        while mem::read::<u8>(p) != 0 && !seps.contains(&mem::read::<u8>(p)) {
            p += 1;
        }
        if mem::read::<u8>(p) == 0 {
            NEXT.with(|n| n.set(0));
        } else {
            mem::write(p, 0u8);
            NEXT.with(|n| n.set(p + 1));
        }
        ret(m, start)
    }
}

/// An IPv4 address in dotted form: four parts, or one 32-bit number.
fn parse_ipv4(s: &str) -> Option<u32> {
    let parts: Vec<&str> = s.split('.').collect();
    let num = |p: &str| -> Option<u32> {
        if let Some(h) = p.strip_prefix("0x").or_else(|| p.strip_prefix("0X")) {
            u32::from_str_radix(h, 16).ok()
        } else if p.len() > 1 && p.starts_with('0') {
            u32::from_str_radix(&p[1..], 8).ok()
        } else {
            p.parse().ok()
        }
    };
    match parts.as_slice() {
        [a] => num(a),
        [a, b, c, d] => {
            let v = [num(a)?, num(b)?, num(c)?, num(d)?];
            if v.iter().any(|&x| x > 255) {
                return None;
            }
            Some(v[0] << 24 | v[1] << 16 | v[2] << 8 | v[3])
        }
        _ => None,
    }
}

/// `inet_aton(cp, addr)`: 1 and the address in network order, or 0.
fn inet_aton(m: &mut dyn Machine) -> Result<()> {
    let (cp, out) = (m.x(0), m.x(1));
    // SAFETY: a C string.
    let s = unsafe { mem::cstr(cp) };
    match parse_ipv4(&s) {
        Some(v) => {
            if out != 0 {
                // SAFETY: a `struct in_addr *`.
                unsafe { mem::write(out, v.to_be()) };
            }
            ret(m, 1)
        }
        None => ret(m, 0),
    }
}

/// `inet_ntoa(addr)`: the dotted form, in a buffer each thread reuses.
fn inet_ntoa(m: &mut dyn Machine) -> Result<()> {
    thread_local! {
        static BUF: u64 = mem::leak(16);
    }
    let b = (m.x(0) as u32).to_ne_bytes();
    let text = format!("{}.{}.{}.{}\0", b[0], b[1], b[2], b[3]);
    let buf = BUF.with(|b| *b);
    // SAFETY: a 16-byte buffer holds the longest address and its NUL.
    unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), buf as *mut u8, text.len()) };
    ret(m, buf)
}

/// `cfmakeraw(t)`: no input or output processing, 8-bit characters, and
/// reads that return each byte as it comes.
fn cfmakeraw(m: &mut dyn Machine) -> Result<()> {
    let t = m.x(0);
    // SAFETY: a Darwin `struct termios *`: four `unsigned long` flags, then
    // `c_cc`.
    unsafe {
        let (i, o, c, l) = (
            mem::read::<u64>(t),
            mem::read::<u64>(t + 8),
            mem::read::<u64>(t + 16),
            mem::read::<u64>(t + 24),
        );
        let i = (i & !0x27fe) | 0x1;
        let o = o & !0x1;
        let c = (c & !0x1300) | 0x300 | 0x800;
        let l = l & !(0x8
            | 0x2
            | 0x4
            | 0x10
            | 0x100
            | 0x80
            | 0x400
            | 0x8000_0000
            | 0x40_0000
            | 0x2000_0000);
        mem::write(t, i);
        mem::write(t + 8, o);
        mem::write(t + 16, c);
        mem::write(t + 24, l);
        // VMIN and VTIME.
        mem::write(t + 32 + 16, 1u8);
        mem::write(t + 32 + 17, 0u8);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{ldexp, parse_ipv4};

    #[test]
    fn parses_ipv4() {
        assert_eq!(parse_ipv4("127.0.0.1"), Some(0x7f00_0001));
        assert_eq!(parse_ipv4("10.0.0.256"), None);
        assert_eq!(parse_ipv4("0x7f000001"), Some(0x7f00_0001));
        assert_eq!(parse_ipv4("1.2.3"), None);
    }

    #[test]
    fn ldexp_scales() {
        assert_eq!(ldexp(1.5, 4), 24.0);
        assert_eq!(ldexp(1.0, -1074), f64::from_bits(1));
        assert_eq!(ldexp(1.0, 1024), f64::INFINITY);
    }
}
