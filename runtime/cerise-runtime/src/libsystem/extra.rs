//! Smaller libc and Darwin functions: string scanning, `bsearch`,
//! condition variable attributes, host names, random bytes, and calls that
//! report "not supported here" the way iOS does for a sandboxed app.

use cerise_abi::{HostFn, Machine, Result};

use super::posix::fail;
use super::{ret, ret_i};
use crate::mem;

fn byte(p: u64) -> u8 {
    // SAFETY: the caller walks a C string.
    unsafe { mem::read::<u8>(p) }
}

/// The set of bytes in a C string.
fn set_of(p: u64) -> [bool; 256] {
    let mut set = [false; 256];
    let mut i = 0;
    loop {
        let b = byte(p + i);
        if b == 0 {
            return set;
        }
        set[b as usize] = true;
        i += 1;
    }
}

/// The length of the prefix of `s` whose bytes are (or aren't) in `chars`.
fn span(s: u64, chars: u64, inside: bool) -> u64 {
    let set = set_of(chars);
    let mut i = 0;
    loop {
        let b = byte(s + i);
        if b == 0 || set[b as usize] != inside {
            return i;
        }
        i += 1;
    }
}

fn strtok_r(m: &mut dyn Machine) -> Result<()> {
    let (s, delims, save) = (m.x(0), m.x(1), m.x(2));
    // SAFETY: `save` points at the caller's `char *`.
    let mut p = if s != 0 {
        s
    } else {
        unsafe { mem::read::<u64>(save) }
    };
    if p == 0 {
        return ret(m, 0);
    }
    p += span(p, delims, true);
    if byte(p) == 0 {
        // SAFETY: as above.
        unsafe { mem::write(save, 0u64) };
        return ret(m, 0);
    }
    let end = p + span(p, delims, false);
    // SAFETY: `end` is inside the string being split.
    unsafe {
        if byte(end) == 0 {
            mem::write(save, end);
        } else {
            mem::write(end, 0u8);
            mem::write(save, end + 1);
        }
    }
    ret(m, p)
}

fn bsearch(m: &mut dyn Machine) -> Result<()> {
    let (key, base, n, size, cmp) = (m.x(0), m.x(1), m.x(2), m.x(3), m.x(4));
    let (mut lo, mut hi) = (0u64, n);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let p = base + mid * size;
        m.call(cmp, &[key, p], &[])?;
        let c = m.x(0) as i32;
        if c == 0 {
            return ret(m, p);
        } else if c < 0 {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    ret(m, 0)
}

fn write_cstr(dst: u64, s: &str, cap: usize) {
    let n = s.len().min(cap.saturating_sub(1));
    // SAFETY: the caller passes `cap` writable bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(s.as_ptr(), dst as *mut u8, n);
        mem::write(dst + n as u64, 0u8);
    }
}

fn random_bytes(m: &mut dyn Machine, p: u64, n: u64) -> Result<()> {
    let nanos = crate::host::platform::since_epoch().as_nanos() as u64;
    let mut seed = if nanos == 0 {
        0x9e37_79b9_7f4a_7c15
    } else {
        nanos
    } ^ p;
    for i in 0..n {
        // xorshift64*
        seed ^= seed >> 12;
        seed ^= seed << 25;
        seed ^= seed >> 27;
        let v = seed.wrapping_mul(0x2545_f491_4f6c_dd1d);
        // SAFETY: the caller passes `n` writable bytes.
        unsafe { mem::write(p + i, (v >> 56) as u8) };
    }
    ret(m, 0)
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_strspn", |m| {
            let v = span(m.x(0), m.x(1), true);
            ret(m, v)
        }),
        ("_strcspn", |m| {
            let v = span(m.x(0), m.x(1), false);
            ret(m, v)
        }),
        ("_strtok_r", strtok_r),
        ("_bsearch", bsearch),
        ("_modff", |m| {
            let (x, out) = (f32::from_bits(m.d(0).to_bits() as u32), m.x(0));
            let int = x.trunc();
            if out != 0 {
                // SAFETY: the app passes a float to fill.
                unsafe { mem::write(out, int) };
            }
            let frac = if x.is_infinite() {
                0.0f32.copysign(x)
            } else {
                x - int
            };
            m.set_d(0, f64::from_bits(frac.to_bits() as u64));
            Ok(())
        }),
        ("_pthread_condattr_init", |m| ret(m, 0)),
        ("_pthread_condattr_destroy", |m| ret(m, 0)),
        ("_pthread_condattr_setclock", |m| ret(m, 0)),
        ("_pthread_atfork", |m| ret(m, 0)),
        ("__NSGetExecutablePath", |m| {
            let (buf, size_ptr) = (m.x(0), m.x(1));
            let path = crate::env::with(|e| e.bundle_path.clone());
            let name = crate::env::info()
                .get("CFBundleExecutable")
                .and_then(|v| v.as_string())
                .unwrap_or("app")
                .to_owned();
            let exe = path.join(name).display().to_string();
            // SAFETY: the app passes a buffer and its size.
            let cap = unsafe { mem::read::<u32>(size_ptr) } as usize;
            if exe.len() + 1 > cap {
                // SAFETY: as above.
                unsafe { mem::write(size_ptr, (exe.len() + 1) as u32) };
                return ret_i(m, -1);
            }
            write_cstr(buf, &exe, cap);
            ret(m, 0)
        }),
        ("_gethostname", |m| {
            let (buf, cap) = (m.x(0), m.x(1) as usize);
            write_cstr(buf, "localhost", cap);
            ret(m, 0)
        }),
        ("_perror", |m| {
            let s = m.x(0);
            if s != 0 {
                // SAFETY: a C string.
                let s = unsafe { mem::cstr(s) };
                crate::env::log(&format!("app: {s}"));
            }
            Ok(())
        }),
        ("_mach_error_string", |m| {
            static S: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
            let p = *S.get_or_init(|| mem::leak_cstr("(mach error)"));
            ret(m, p)
        }),
        // Thread enumeration and kernel queries aren't available.
        ("_task_threads", |m| ret(m, 5)),
        ("_sysctlbyname", |m| fail(m, 2)),
        ("_tcgetattr", |m| fail(m, 25)),
        ("_tcsetattr", |m| fail(m, 25)),
        ("_ioctl", |m| fail(m, 25)),
        ("_if_nametoindex", |m| ret(m, 0)),
        ("_copyfile", |m| fail(m, 45)),
        ("_CCRandomGenerateBytes", |m| {
            let (p, n) = (m.x(0), m.x(1));
            random_bytes(m, p, n)
        }),
        ("_SecRandomCopyBytes", |m| {
            let (n, p) = (m.x(1), m.x(2));
            random_bytes(m, p, n)
        }),
    ]
}
