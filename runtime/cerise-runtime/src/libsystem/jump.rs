//! `setjmp` and `longjmp`. They save and restore the stack pointer and the
//! callee-saved registers, which host functions can't reach, so they are
//! arm64 code that runs as the app's own.
//!
//! A `jmp_buf` holds x19 to x30, then sp, then d8 to d15: 168 of its 192
//! bytes. The signal mask isn't saved; signals aren't delivered here.

use crate::mem;

/// `setjmp(env)`: saves the registers, returns 0.
const SETJMP: [u32; 14] = [
    0xa9005013, // stp x19, x20, [x0]
    0xa9015815, // stp x21, x22, [x0, #16]
    0xa9026017, // stp x23, x24, [x0, #32]
    0xa9036819, // stp x25, x26, [x0, #48]
    0xa904701b, // stp x27, x28, [x0, #64]
    0xa905781d, // stp x29, x30, [x0, #80]
    0x910003f0, // mov x16, sp
    0xf9003010, // str x16, [x0, #96]
    0x6d06a408, // stp d8, d9, [x0, #104]
    0x6d07ac0a, // stp d10, d11, [x0, #120]
    0x6d08b40c, // stp d12, d13, [x0, #136]
    0x6d09bc0e, // stp d14, d15, [x0, #152]
    0xd2800000, // mov x0, #0
    0xd65f03c0, // ret
];

/// `longjmp(env, val)`: restores them and returns `val` (1 for 0) from
/// the `setjmp` that saved them.
const LONGJMP: [u32; 15] = [
    0xa9405013, // ldp x19, x20, [x0]
    0xa9415815, // ldp x21, x22, [x0, #16]
    0xa9426017, // ldp x23, x24, [x0, #32]
    0xa9436819, // ldp x25, x26, [x0, #48]
    0xa944701b, // ldp x27, x28, [x0, #64]
    0xa945781d, // ldp x29, x30, [x0, #80]
    0xf9403010, // ldr x16, [x0, #96]
    0x9100021f, // mov sp, x16
    0x6d46a408, // ldp d8, d9, [x0, #104]
    0x6d47ac0a, // ldp d10, d11, [x0, #120]
    0x6d48b40c, // ldp d12, d13, [x0, #136]
    0x6d49bc0e, // ldp d14, d15, [x0, #152]
    0x7100003f, // cmp w1, #0
    0x1a9f1420, // csinc w0, w1, wzr, ne
    0xd65f03c0, // ret
];

fn code(words: &[u32]) -> u64 {
    let p = mem::leak(words.len() * 4);
    for (i, w) in words.iter().enumerate() {
        // SAFETY: a fresh allocation of the right size.
        unsafe { mem::write(p + 4 * i as u64, *w) };
    }
    p
}

pub(super) fn data() -> Vec<(&'static str, u64)> {
    let (set, long) = (code(&SETJMP), code(&LONGJMP));
    vec![
        ("_setjmp", set),
        ("__setjmp", set),
        ("_sigsetjmp", set),
        ("_longjmp", long),
        ("__longjmp", long),
        ("_siglongjmp", long),
    ]
}
