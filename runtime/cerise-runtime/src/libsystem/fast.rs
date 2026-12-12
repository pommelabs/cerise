//! Fast paths that run as the app's own code: taking a free lock,
//! dropping a lock nobody waits for, and finding a thread-local variable
//! the thread has used before. Apps do these constantly, and on iOS they
//! never leave the app's process. Here a call to the runtime costs far
//! more than the work, so the common case is a few arm64 instructions and
//! only the rest (waiting, waking, recursion, errors, a thread's first
//! use) reaches the runtime, through the host function at the end of
//! each piece.
//!
//! Lock words hold the owning thread's id ([`super::sync`]), which app
//! code reads from its thread data slot [`LOCK_ID_KEY`]. A thread whose
//! slot is still 0 always takes the slow path.

use cerise_abi::HostFn;

/// The thread data slot holding the thread's lock id. Apple reserves the
/// slots below 256; app keys start after this one.
pub(crate) const LOCK_ID_KEY: u64 = 256;

/// `pthread_mutex_lock(mutex)`: takes the lock word at `mutex + 8` if it is
/// free, returning 0.
const MUTEX_LOCK: [u32; 11] = [
    0xd53b_d069, // mrs x9, TPIDRRO_EL0
    0xf944_0129, // ldr x9, [x9, #0x800]      (the lock id)
    0x3400_00e9, // cbz w9, slow
    0x9100_200a, // add x10, x0, #0x8
    0x5280_000b, // mov w11, #0x0
    0x88eb_7d49, // casa w11, w9, [x10]       (0 -> id)
    0x3500_006b, // cbnz w11, slow
    0x5280_0000, // mov w0, #0x0
    0xd65f_03c0, // ret
    0x5800_0050, // slow: ldr x16, host
    0xd61f_0200, // br x16
];

/// `pthread_mutex_unlock(mutex)`: drops a lock held once by this thread
/// that nobody waits for, returning 0.
const MUTEX_UNLOCK: [u32; 14] = [
    0xb940_0c0b, // ldr w11, [x0, #0xc]       (levels held beyond one)
    0x3500_016b, // cbnz w11, slow
    0xd53b_d069, // mrs x9, TPIDRRO_EL0
    0xf944_0129, // ldr x9, [x9, #0x800]
    0x3400_0109, // cbz w9, slow
    0x9100_200a, // add x10, x0, #0x8
    0x2a09_03eb, // mov w11, w9
    0x88ab_fd5f, // casl w11, wzr, [x10]      (id -> 0)
    0x6b09_017f, // cmp w11, w9
    0x5400_0061, // b.ne slow
    0x5280_0000, // mov w0, #0x0
    0xd65f_03c0, // ret
    0x5800_0050, // slow: ldr x16, host
    0xd61f_0200, // br x16
];

/// `os_unfair_lock_lock(lock)`: the lock is the word itself.
const UNFAIR_LOCK: [u32; 9] = [
    0xd53b_d069, // mrs x9, TPIDRRO_EL0
    0xf944_0129, // ldr x9, [x9, #0x800]
    0x3400_00a9, // cbz w9, slow
    0x5280_000b, // mov w11, #0x0
    0x88eb_7c09, // casa w11, w9, [x0]
    0x3500_004b, // cbnz w11, slow
    0xd65f_03c0, // ret
    0x5800_0050, // slow: ldr x16, host
    0xd61f_0200, // br x16
];

/// `os_unfair_lock_unlock(lock)`.
const UNFAIR_UNLOCK: [u32; 10] = [
    0xd53b_d069, // mrs x9, TPIDRRO_EL0
    0xf944_0129, // ldr x9, [x9, #0x800]
    0x3400_00c9, // cbz w9, slow
    0x2a09_03eb, // mov w11, w9
    0x88ab_fc1f, // casl w11, wzr, [x0]
    0x6b09_017f, // cmp w11, w9
    0x5400_0041, // b.ne slow
    0xd65f_03c0, // ret
    0x5800_0050, // slow: ldr x16, host
    0xd61f_0200, // br x16
];

/// The thunk of thread-local variable descriptors (`{ thunk, key, offset
/// }`): the thread's block for the image is in its thread data slot `key`,
/// once the runtime has given the image a key and the thread a block. Only
/// `x0`, `x16` and `x17` change, as callers expect.
const TLV_GET_ADDR: [u32; 10] = [
    0xf940_0410, // ldr x16, [x0, #0x8]       (key)
    0xb400_00f0, // cbz x16, slow
    0xd53b_d071, // mrs x17, TPIDRRO_EL0
    0xf870_7a31, // ldr x17, [x17, x16, lsl #3]
    0xb400_0091, // cbz x17, slow
    0xf940_0810, // ldr x16, [x0, #0x10]      (offset)
    0x8b10_0220, // add x0, x17, x16
    0xd65f_03c0, // ret
    0x5800_0050, // slow: ldr x16, host
    0xd61f_0200, // br x16
];

/// `words` followed by the address of `slow` (registered as `name`), which
/// each piece's last instructions branch to.
fn with_slow_path(words: &[u32], name: &'static str, slow: HostFn) -> u64 {
    let host = cerise_abi::register(name, slow);
    let mut code = words.to_vec();
    code.push(host as u32);
    code.push((host >> 32) as u32);
    cerise_abi::code(&code)
}

pub(super) fn data() -> Vec<(&'static str, u64)> {
    use super::{dyld, thread};
    let unfair_lock = with_slow_path(&UNFAIR_LOCK, "_os_unfair_lock_lock", thread::unfair_lock);
    vec![
        (
            "_pthread_mutex_lock",
            with_slow_path(&MUTEX_LOCK, "_pthread_mutex_lock", thread::mutex_lock),
        ),
        (
            "_pthread_mutex_unlock",
            with_slow_path(&MUTEX_UNLOCK, "_pthread_mutex_unlock", thread::mutex_unlock),
        ),
        ("_os_unfair_lock_lock", unfair_lock),
        ("_os_unfair_lock_lock_with_options", unfair_lock),
        (
            "_os_unfair_lock_unlock",
            with_slow_path(
                &UNFAIR_UNLOCK,
                "_os_unfair_lock_unlock",
                thread::unfair_unlock,
            ),
        ),
        (
            "__tlv_bootstrap",
            with_slow_path(&TLV_GET_ADDR, "__tlv_bootstrap", dyld::tlv_bootstrap),
        ),
    ]
}
