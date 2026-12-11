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

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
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

#[cfg(test)]
mod tests {
    use super::ldexp;

    #[test]
    fn ldexp_scales() {
        assert_eq!(ldexp(1.5, 4), 24.0);
        assert_eq!(ldexp(1.0, -1074), f64::from_bits(1));
        assert_eq!(ldexp(1.0, 1024), f64::INFINITY);
    }
}
