//! Smaller libc and Darwin functions: string scanning, `bsearch`, the
//! `tsearch` binary trees,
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

/// The values `sysctlbyname` knows, with the MIBs `sysctlnametomib` gives
/// them (the standard ones where there is one; numbers from 1000 for the
/// rest, which only this `sysctl` reads).
const NAMED: &[(&str, [i32; 2])] = &[
    ("kern.ostype", [1, 1]),
    ("kern.osrelease", [1, 2]),
    ("kern.version", [1, 4]),
    ("kern.hostname", [1, 10]),
    ("kern.boottime", [1, 21]),
    ("kern.osversion", [1, 65]),
    ("hw.machine", [6, 1]),
    ("hw.model", [6, 2]),
    ("hw.ncpu", [6, 3]),
    ("hw.memsize", [6, 24]),
    ("hw.activecpu", [6, 25]),
    ("hw.physicalcpu", [6, 1000]),
    ("hw.logicalcpu", [6, 1001]),
    ("hw.cpufamily", [6, 1002]),
    ("hw.pagesize", [6, 7]),
];

fn int_bytes(v: i32) -> Vec<u8> {
    v.to_le_bytes().to_vec()
}

fn str_bytes(s: &str) -> Vec<u8> {
    let mut v = s.as_bytes().to_vec();
    v.push(0);
    v
}

/// The value for a MIB, or `None` if there is none.
fn sysctl_value(mib: &[i32]) -> Option<Vec<u8>> {
    /// `sizeof(struct kinfo_proc)` on arm64.
    const KINFO_PROC_SIZE: usize = 648;
    Some(match mib {
        // A kinfo_proc, zeroed apart from the P_TRACED flag (in
        // kp_proc.p_flag) when the host runs the app as a debugger would
        // (`CERISE_DEBUGGER`). Flutter's debug builds need it: they only
        // start their JIT when Xcode or `flutter run` attached a debugger.
        [1, 14, ..] => {
            let mut v = vec![0; KINFO_PROC_SIZE];
            if crate::host::switch("CERISE_DEBUGGER") {
                v[32..36].copy_from_slice(&0x800i32.to_le_bytes());
            }
            v
        }
        [1, 1] => str_bytes("Darwin"),
        [1, 2] => str_bytes("25.0.0"),
        [1, 4] => str_bytes("Darwin Kernel Version 25.0.0"),
        [1, 10] => str_bytes("localhost"),
        [1, 21] => {
            let now = crate::host::platform::since_epoch().as_secs() as i64;
            let up = (super::process::uptime_nanos() / 1_000_000_000) as i64;
            let mut v = (now - up).to_le_bytes().to_vec();
            v.extend(0i64.to_le_bytes());
            v
        }
        [1, 65] => str_bytes("23A341"),
        [6, 1] => str_bytes("iPhone17,3"),
        [6, 2] => str_bytes("D47AP"),
        [6, 3] | [6, 25] | [6, 1000] | [6, 1001] => int_bytes(6),
        [6, 7] => (super::process::PAGE_SIZE as i64).to_le_bytes().to_vec(),
        [6, 24] => (8u64 << 30).to_le_bytes().to_vec(),
        [6, 1002] => int_bytes(0),
        _ => return None,
    })
}

/// Copies `value` out as `sysctl` does: the length to `*oldlenp`, and the
/// bytes to `oldp` when there is room.
fn sysctl_out(
    m: &mut dyn Machine,
    value: &[u8],
    oldp: u64,
    oldlenp: u64,
    partial: bool,
) -> Result<()> {
    if oldlenp == 0 {
        return fail(m, 22);
    }
    // SAFETY: a `size_t *`.
    let room: u64 = unsafe { mem::read(oldlenp) };
    if oldp != 0 {
        if (room as usize) < value.len() && !partial {
            return fail(m, 12);
        }
        let n = value.len().min(room as usize);
        // SAFETY: the caller's buffer holds `room` bytes.
        unsafe { std::ptr::copy_nonoverlapping(value.as_ptr(), oldp as *mut u8, n) };
    }
    // SAFETY: as above.
    unsafe { mem::write(oldlenp, value.len() as u64) };
    ret(m, 0)
}

fn sysctlbyname(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: a C string.
    let name = unsafe { mem::cstr(m.x(0)) };
    let (oldp, oldlenp, newp) = (m.x(1), m.x(2), m.x(3));
    if newp != 0 {
        return fail(m, 1);
    }
    let Some(value) = NAMED
        .iter()
        .find(|(n, _)| *n == name)
        .and_then(|(_, mib)| sysctl_value(mib))
    else {
        return fail(m, 2);
    };
    sysctl_out(m, &value, oldp, oldlenp, false)
}

fn sysctlnametomib(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: a C string.
    let name = unsafe { mem::cstr(m.x(0)) };
    let (mibp, sizep) = (m.x(1), m.x(2));
    let Some((_, mib)) = NAMED.iter().find(|(n, _)| *n == name) else {
        return fail(m, 2);
    };
    // SAFETY: a `size_t *` holding the room in `mibp`, in ints.
    let room: u64 = unsafe { mem::read(sizep) };
    if room < 2 {
        return fail(m, 12);
    }
    // SAFETY: room for two ints.
    unsafe {
        mem::write(mibp, mib[0]);
        mem::write(mibp + 4, mib[1]);
        mem::write(sizep, 2u64);
    }
    ret(m, 0)
}

/// `sysctl(name, namelen, oldp, oldlenp, newp, newlen)` for what apps read
/// at launch: their own process (not traced, for debugger checks), the
/// boot time, the machine, CPU count and memory size. Anything else, and
/// any write, fails with ENOENT or EPERM.
fn sysctl(m: &mut dyn Machine) -> Result<()> {
    let (name, namelen, oldp, oldlenp, newp) = (m.x(0), m.x(1), m.x(2), m.x(3), m.x(4));
    if newp != 0 {
        return fail(m, 1);
    }
    // SAFETY: the caller passes `namelen` ints.
    let mib: Vec<i32> = (0..namelen.min(8))
        .map(|i| unsafe { mem::read::<i32>(name + 4 * i) })
        .collect();
    let Some(value) = sysctl_value(&mib) else {
        return fail(m, 2);
    };
    // A kinfo_proc may be read into a shorter buffer.
    let partial = matches!(mib.as_slice(), [1, 14, ..]);
    sysctl_out(m, &value, oldp, oldlenp, partial)
}

fn random_bytes(m: &mut dyn Machine, p: u64, n: u64) -> Result<()> {
    if crate::sched::deterministic() {
        for i in 0..n {
            // SAFETY: the caller passes `n` writable bytes.
            unsafe { mem::write(p + i, (super::process::random() >> 56) as u8) };
        }
        return ret(m, 0);
    }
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

// ---- tsearch, tfind, tdelete, twalk ------------------------------------------
//
// A tree node, as Darwin's libc lays it out: the key pointer first (the
// value these functions return points at it), then the left and right
// links. The tree is not rebalanced; POSIX doesn't ask for it.

const NODE_SIZE: usize = 24;

fn link(p: u64) -> u64 {
    // SAFETY: `p` is a node pointer slot: a root pointer or a node's link.
    unsafe { mem::read::<u64>(p) }
}

/// The slot (`rootp`, or a link in a node) where `key` is or would go.
fn find_slot(m: &mut dyn Machine, key: u64, rootp: u64, cmp: u64) -> Result<u64> {
    let mut slot = rootp;
    loop {
        let node = link(slot);
        if node == 0 {
            return Ok(slot);
        }
        m.call(cmp, &[key, link(node)], &[])?;
        let c = m.x(0) as i32;
        if c == 0 {
            return Ok(slot);
        }
        slot = node + if c < 0 { 8 } else { 16 };
    }
}

fn tsearch(m: &mut dyn Machine) -> Result<()> {
    let (key, rootp, cmp) = (m.x(0), m.x(1), m.x(2));
    if rootp == 0 {
        return ret(m, 0);
    }
    let slot = find_slot(m, key, rootp, cmp)?;
    let mut node = link(slot);
    if node == 0 {
        node = mem::alloc(NODE_SIZE);
        // SAFETY: a new node and the empty slot that will hold it.
        unsafe {
            mem::write(node, key);
            mem::write(node + 8, 0u64);
            mem::write(node + 16, 0u64);
            mem::write(slot, node);
        }
    }
    ret(m, node)
}

fn tfind(m: &mut dyn Machine) -> Result<()> {
    let (key, rootp, cmp) = (m.x(0), m.x(1), m.x(2));
    if rootp == 0 {
        return ret(m, 0);
    }
    let slot = find_slot(m, key, rootp, cmp)?;
    let node = link(slot);
    ret(m, node)
}

/// Removes `key`'s node and returns its parent (the deleted node itself
/// when it was the root, as Darwin's libc does), or null when absent.
fn tdelete(m: &mut dyn Machine) -> Result<()> {
    let (key, rootp, cmp) = (m.x(0), m.x(1), m.x(2));
    if rootp == 0 || link(rootp) == 0 {
        return ret(m, 0);
    }
    let mut parent = link(rootp);
    let mut slot = rootp;
    loop {
        let node = link(slot);
        if node == 0 {
            return ret(m, 0);
        }
        m.call(cmp, &[key, link(node)], &[])?;
        let c = m.x(0) as i32;
        if c == 0 {
            break;
        }
        parent = node;
        slot = node + if c < 0 { 8 } else { 16 };
    }
    let node = link(slot);
    let (left, right) = (link(node + 8), link(node + 16));
    let replacement = if left == 0 {
        right
    } else if right == 0 {
        left
    } else {
        // The right subtree's leftmost node takes the deleted one's place.
        let mut s = node + 16;
        while link(link(s) + 8) != 0 {
            s = link(s) + 8;
        }
        let r = link(s);
        // SAFETY: links inside the tree.
        unsafe {
            mem::write(s, link(r + 16));
            mem::write(r + 8, left);
            mem::write(r + 16, link(node + 16));
        }
        r
    };
    // SAFETY: the slot that held the deleted node.
    unsafe { mem::write(slot, replacement) };
    mem::free(node);
    ret(m, parent)
}

/// Calls `action(node, which, depth)` around each node: preorder (0) and
/// postorder (1) before and after the left subtree, endorder (2) after
/// the right, and leaf (3) for a node with no children.
fn walk(m: &mut dyn Machine, node: u64, action: u64, depth: u64) -> Result<()> {
    if node == 0 {
        return Ok(());
    }
    let (left, right) = (link(node + 8), link(node + 16));
    if left == 0 && right == 0 {
        return m.call(action, &[node, 3, depth], &[]);
    }
    m.call(action, &[node, 0, depth], &[])?;
    walk(m, left, action, depth + 1)?;
    m.call(action, &[node, 1, depth], &[])?;
    walk(m, right, action, depth + 1)?;
    m.call(action, &[node, 2, depth], &[])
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
        ("_tsearch", tsearch),
        ("_tfind", tfind),
        ("_tdelete", tdelete),
        ("_twalk", |m| {
            let (root, action) = (m.x(0), m.x(1));
            walk(m, root, action, 0)
        }),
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
        ("_sysctlbyname", sysctlbyname),
        ("_sysctl", sysctl),
        ("_sysctlnametomib", sysctlnametomib),
        ("_tcgetattr", |m| fail(m, 25)),
        ("_tcsetattr", |m| fail(m, 25)),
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
        // `SecTask`: the app's own task, which has no entitlements to read.
        ("_SecTaskCreateFromSelf", |m| {
            let task = crate::objc::create_instance(crate::foundation::nsobject());
            ret(m, task)
        }),
        ("_SecTaskCopyValueForEntitlement", |m| {
            if m.x(2) != 0 {
                // SAFETY: a `CFErrorRef *`.
                unsafe { mem::write(m.x(2), 0u64) };
            }
            ret(m, 0)
        }),
        // `proc_pidinfo`: an app may not inspect processes (it returns no
        // bytes, with EPERM).
        ("_proc_pidinfo", |m| {
            super::process::set_errno(1);
            ret(m, 0)
        }),
        // `vm_region_64`: no region information for an app
        // (KERN_INVALID_ADDRESS).
        ("_vm_region_64", |m| ret(m, 1)),
        // libmacho's architecture lookups, for the architectures an iOS
        // app can name.
        ("_NXGetArchInfoFromName", |m| {
            // SAFETY: a C string.
            let name = unsafe { mem::cstr(m.x(0)) };
            let info = ARCHS.iter().position(|a| a.0 == name).map_or(0, arch_info);
            ret(m, info)
        }),
        ("_NXGetArchInfoFromCpuType", |m| {
            let (ty, sub) = (m.x(0) as i32, m.x(1) as i32);
            let info = ARCHS
                .iter()
                .position(|a| a.1 == ty && (sub == -1 || a.2 == sub & 0x00ff_ffff))
                .or_else(|| ARCHS.iter().position(|a| a.1 == ty))
                .map_or(0, arch_info);
            ret(m, info)
        }),
        ("_macho_arch_name_for_cpu_type", |m| {
            let (ty, sub) = (m.x(0) as i32, m.x(1) as i32);
            let name = ARCHS
                .iter()
                .position(|a| a.1 == ty && a.2 == sub & 0x00ff_ffff)
                .map_or(0, arch_name);
            ret(m, name)
        }),
        ("_macho_cpu_type_for_arch_name", |m| {
            // SAFETY: a C string.
            let name = unsafe { mem::cstr(m.x(0)) };
            let Some(a) = ARCHS.iter().find(|a| a.0 == name) else {
                return ret(m, 0);
            };
            // SAFETY: the two out-parameters.
            unsafe {
                mem::write(m.x(1), a.1);
                mem::write(m.x(2), a.2);
            }
            ret(m, 1)
        }),
    ]
}

/// The architectures libmacho's lookups know: name, CPU type, CPU subtype.
const ARCHS: &[(&str, i32, i32)] = &[
    ("arm64", 0x0100_000c, 0),
    ("arm64e", 0x0100_000c, 2),
    ("armv7", 12, 9),
    ("armv7s", 12, 11),
    ("armv6", 12, 6),
    ("x86_64", 0x0100_0007, 3),
    ("i386", 7, 3),
];

/// The architecture's name as a C string that lives for the program.
fn arch_name(i: usize) -> u64 {
    static NAMES: std::sync::OnceLock<Vec<u64>> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| ARCHS.iter().map(|a| mem::leak_cstr(a.0)).collect())[i]
}

/// The architecture's `NXArchInfo` (name, cputype, cpusubtype, byteorder,
/// description), which lives for the program.
fn arch_info(i: usize) -> u64 {
    static INFOS: std::sync::OnceLock<Vec<u64>> = std::sync::OnceLock::new();
    INFOS.get_or_init(|| {
        (0..ARCHS.len())
            .map(|i| {
                let (_, ty, sub) = ARCHS[i];
                let p = mem::leak(32);
                // SAFETY: a new 32-byte block.
                unsafe {
                    mem::write(p, arch_name(i));
                    mem::write(p + 8, ty);
                    mem::write(p + 12, sub);
                    mem::write(p + 16, 1i32); // NX_LittleEndian
                    mem::write(p + 24, arch_name(i));
                }
                p
            })
            .collect()
    })[i]
}
