//! GLKit's math functions that aren't inline in its headers, the
//! `GLKMatrixStack` type and the identity constants. Written from Apple's
//! GLKit documentation.
//!
//! Matrices are column-major, as GLKit stores them. A `GLKMatrix4` or
//! `GLKMatrix3` is too big for registers: it is passed as a pointer to a
//! copy and returned through `x8`. Vectors, quaternions and `GLKMatrix2`
//! are homogeneous float aggregates, passed and returned in `s0`..`s3`.

use cerise_abi::{HostFn, Machine, Result};

use super::es1::{mul, transform, Mat, IDENTITY};
use super::{float, ret};
use crate::foundation;
use crate::objc::{self, Id};

pub(crate) type Mat3 = [f32; 9];

pub(crate) fn read_f32s<const N: usize>(p: u64) -> [f32; N] {
    // SAFETY: the app passed a pointer to `N` floats.
    std::array::from_fn(|i| unsafe { crate::mem::read::<f32>(p + 4 * i as u64) })
}

pub(crate) fn write_f32s(p: u64, v: &[f32]) {
    if p == 0 {
        return;
    }
    for (i, &f) in v.iter().enumerate() {
        // SAFETY: the app's buffer for `v.len()` floats.
        unsafe { crate::mem::write(p + 4 * i as u64, f) };
    }
}

/// Floats `s{first}`.. as an aggregate argument.
pub(crate) fn hfa<const N: usize>(m: &dyn Machine, first: usize) -> [f32; N] {
    std::array::from_fn(|i| float(m, first + i))
}

/// Returns a homogeneous float aggregate in `s0`..
pub(crate) fn ret_hfa(m: &mut dyn Machine, v: &[f32]) -> Result<()> {
    for (i, &f) in v.iter().enumerate() {
        m.set_d(i, f64::from_bits(f.to_bits() as u64));
    }
    Ok(())
}

/// Returns a large struct through `x8`.
pub(crate) fn ret_indirect(m: &mut dyn Machine, v: &[f32]) -> Result<()> {
    write_f32s(m.x(8), v);
    Ok(())
}

pub(crate) fn upper3(a: &Mat) -> Mat3 {
    [a[0], a[1], a[2], a[4], a[5], a[6], a[8], a[9], a[10]]
}

fn transpose4(a: &Mat) -> Mat {
    std::array::from_fn(|i| a[(i % 4) * 4 + i / 4])
}

fn transpose3(a: &Mat3) -> Mat3 {
    std::array::from_fn(|i| a[(i % 3) * 3 + i / 3])
}

/// The inverse of `a`, or `None` when it has none.
pub(crate) fn invert4(a: &Mat) -> Option<Mat> {
    // Cofactor expansion (Cramer's rule).
    let m = a;
    let mut inv = [0.0f32; 16];
    inv[0] = m[5] * m[10] * m[15] - m[5] * m[11] * m[14] - m[9] * m[6] * m[15]
        + m[9] * m[7] * m[14]
        + m[13] * m[6] * m[11]
        - m[13] * m[7] * m[10];
    inv[4] = -m[4] * m[10] * m[15] + m[4] * m[11] * m[14] + m[8] * m[6] * m[15]
        - m[8] * m[7] * m[14]
        - m[12] * m[6] * m[11]
        + m[12] * m[7] * m[10];
    inv[8] = m[4] * m[9] * m[15] - m[4] * m[11] * m[13] - m[8] * m[5] * m[15]
        + m[8] * m[7] * m[13]
        + m[12] * m[5] * m[11]
        - m[12] * m[7] * m[9];
    inv[12] = -m[4] * m[9] * m[14] + m[4] * m[10] * m[13] + m[8] * m[5] * m[14]
        - m[8] * m[6] * m[13]
        - m[12] * m[5] * m[10]
        + m[12] * m[6] * m[9];
    inv[1] = -m[1] * m[10] * m[15] + m[1] * m[11] * m[14] + m[9] * m[2] * m[15]
        - m[9] * m[3] * m[14]
        - m[13] * m[2] * m[11]
        + m[13] * m[3] * m[10];
    inv[5] = m[0] * m[10] * m[15] - m[0] * m[11] * m[14] - m[8] * m[2] * m[15]
        + m[8] * m[3] * m[14]
        + m[12] * m[2] * m[11]
        - m[12] * m[3] * m[10];
    inv[9] = -m[0] * m[9] * m[15] + m[0] * m[11] * m[13] + m[8] * m[1] * m[15]
        - m[8] * m[3] * m[13]
        - m[12] * m[1] * m[11]
        + m[12] * m[3] * m[9];
    inv[13] = m[0] * m[9] * m[14] - m[0] * m[10] * m[13] - m[8] * m[1] * m[14]
        + m[8] * m[2] * m[13]
        + m[12] * m[1] * m[10]
        - m[12] * m[2] * m[9];
    inv[2] = m[1] * m[6] * m[15] - m[1] * m[7] * m[14] - m[5] * m[2] * m[15]
        + m[5] * m[3] * m[14]
        + m[13] * m[2] * m[7]
        - m[13] * m[3] * m[6];
    inv[6] = -m[0] * m[6] * m[15] + m[0] * m[7] * m[14] + m[4] * m[2] * m[15]
        - m[4] * m[3] * m[14]
        - m[12] * m[2] * m[7]
        + m[12] * m[3] * m[6];
    inv[10] = m[0] * m[5] * m[15] - m[0] * m[7] * m[13] - m[4] * m[1] * m[15]
        + m[4] * m[3] * m[13]
        + m[12] * m[1] * m[7]
        - m[12] * m[3] * m[5];
    inv[14] = -m[0] * m[5] * m[14] + m[0] * m[6] * m[13] + m[4] * m[1] * m[14]
        - m[4] * m[2] * m[13]
        - m[12] * m[1] * m[6]
        + m[12] * m[2] * m[5];
    inv[3] = -m[1] * m[6] * m[11] + m[1] * m[7] * m[10] + m[5] * m[2] * m[11]
        - m[5] * m[3] * m[10]
        - m[9] * m[2] * m[7]
        + m[9] * m[3] * m[6];
    inv[7] = m[0] * m[6] * m[11] - m[0] * m[7] * m[10] - m[4] * m[2] * m[11]
        + m[4] * m[3] * m[10]
        + m[8] * m[2] * m[7]
        - m[8] * m[3] * m[6];
    inv[11] = -m[0] * m[5] * m[11] + m[0] * m[7] * m[9] + m[4] * m[1] * m[11]
        - m[4] * m[3] * m[9]
        - m[8] * m[1] * m[7]
        + m[8] * m[3] * m[5];
    inv[15] = m[0] * m[5] * m[10] - m[0] * m[6] * m[9] - m[4] * m[1] * m[10]
        + m[4] * m[2] * m[9]
        + m[8] * m[1] * m[6]
        - m[8] * m[2] * m[5];
    let det = m[0] * inv[0] + m[1] * inv[4] + m[2] * inv[8] + m[3] * inv[12];
    if det == 0.0 || !det.is_finite() {
        return None;
    }
    Some(inv.map(|v| v / det))
}

pub(crate) fn invert3(a: &Mat3) -> Option<Mat3> {
    let e = |c: usize, r: usize| a[c * 3 + r];
    let det = e(0, 0) * (e(1, 1) * e(2, 2) - e(2, 1) * e(1, 2))
        - e(1, 0) * (e(0, 1) * e(2, 2) - e(2, 1) * e(0, 2))
        + e(2, 0) * (e(0, 1) * e(1, 2) - e(1, 1) * e(0, 2));
    if det == 0.0 || !det.is_finite() {
        return None;
    }
    let mut out = [0.0; 9];
    for c in 0..3 {
        for r in 0..3 {
            // inverse[r][c] = cofactor[c][r] / det, as (column, row).
            let (r1, r2) = ((c + 1) % 3, (c + 2) % 3);
            let (c1, c2) = ((r + 1) % 3, (r + 2) % 3);
            let cof = e(c1, r1) * e(c2, r2) - e(c2, r1) * e(c1, r2);
            out[c * 3 + r] = cof / det;
        }
    }
    Some(out)
}

const IDENTITY3: Mat3 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

pub(crate) fn rotation(radians: f32, x: f32, y: f32, z: f32) -> Mat {
    let len = (x * x + y * y + z * z).sqrt();
    if len == 0.0 {
        return IDENTITY;
    }
    let (x, y, z) = (x / len, y / len, z / len);
    let (s, c) = radians.sin_cos();
    let k = 1.0 - c;
    [
        c + k * x * x,
        k * x * y + z * s,
        k * x * z - y * s,
        0.0,
        k * x * y - z * s,
        c + k * y * y,
        k * y * z + x * s,
        0.0,
        k * x * z + y * s,
        k * y * z - x * s,
        c + k * z * z,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
    ]
}

fn translation(x: f32, y: f32, z: f32) -> Mat {
    let mut t = IDENTITY;
    t[12] = x;
    t[13] = y;
    t[14] = z;
    t
}

fn scaling(x: f32, y: f32, z: f32) -> Mat {
    let mut t = IDENTITY;
    t[0] = x;
    t[5] = y;
    t[10] = z;
    t
}

// ---- Quaternions ([x, y, z, w]) --------------------------------------------------

fn quat_from3(m: &Mat3) -> [f32; 4] {
    let e = |c: usize, r: usize| m[c * 3 + r];
    let trace = e(0, 0) + e(1, 1) + e(2, 2);
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [
            (e(1, 2) - e(2, 1)) / s,
            (e(2, 0) - e(0, 2)) / s,
            (e(0, 1) - e(1, 0)) / s,
            0.25 * s,
        ]
    } else if e(0, 0) > e(1, 1) && e(0, 0) > e(2, 2) {
        let s = (1.0 + e(0, 0) - e(1, 1) - e(2, 2)).sqrt() * 2.0;
        [
            0.25 * s,
            (e(1, 0) + e(0, 1)) / s,
            (e(2, 0) + e(0, 2)) / s,
            (e(1, 2) - e(2, 1)) / s,
        ]
    } else if e(1, 1) > e(2, 2) {
        let s = (1.0 + e(1, 1) - e(0, 0) - e(2, 2)).sqrt() * 2.0;
        [
            (e(1, 0) + e(0, 1)) / s,
            0.25 * s,
            (e(2, 1) + e(1, 2)) / s,
            (e(2, 0) - e(0, 2)) / s,
        ]
    } else {
        let s = (1.0 + e(2, 2) - e(0, 0) - e(1, 1)).sqrt() * 2.0;
        [
            (e(2, 0) + e(0, 2)) / s,
            (e(2, 1) + e(1, 2)) / s,
            0.25 * s,
            (e(0, 1) - e(1, 0)) / s,
        ]
    }
}

fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] + a[1] * b[3] + a[2] * b[0] - a[0] * b[2],
        a[3] * b[2] + a[2] * b[3] + a[0] * b[1] - a[1] * b[0],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

fn quat_rotate(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let r = quat_mul(
        quat_mul(q, [v[0], v[1], v[2], 0.0]),
        [-q[0], -q[1], -q[2], q[3]],
    );
    [r[0], r[1], r[2]]
}

fn slerp(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let mut b = b;
    let mut cos = a.iter().zip(&b).map(|(x, y)| x * y).sum::<f32>();
    if cos < 0.0 {
        b = b.map(|x| -x);
        cos = -cos;
    }
    let (wa, wb) = if cos > 0.9995 {
        (1.0 - t, t)
    } else {
        let theta = cos.acos();
        let s = theta.sin();
        (((1.0 - t) * theta).sin() / s, (t * theta).sin() / s)
    };
    let q: [f32; 4] = std::array::from_fn(|i| a[i] * wa + b[i] * wb);
    let len = q.iter().map(|x| x * x).sum::<f32>().sqrt();
    if len == 0.0 {
        q
    } else {
        q.map(|x| x / len)
    }
}

// ---- GLKMatrixStack --------------------------------------------------------------

#[derive(Default)]
struct Stack(Vec<Mat>);

impl objc::Payload for Stack {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn stack<R>(obj: Id, f: impl FnOnce(&mut Vec<Mat>) -> R) -> R {
    objc::payload(obj, |s: &mut Stack| {
        if s.0.is_empty() {
            s.0.push(IDENTITY);
        }
        f(&mut s.0)
    })
}

fn top(obj: Id) -> Mat {
    stack(obj, |s| *s.last().unwrap())
}

fn set_top(obj: Id, f: impl FnOnce(&Mat) -> Mat) {
    stack(obj, |s| {
        let t = s.last_mut().unwrap();
        *t = f(t);
    })
}

fn post_multiply(obj: Id, by: Mat) {
    set_top(obj, |t| mul(t, &by));
}

/// `GLKMatrixStack`'s CFTypeID.
const STACK_TYPE_ID: u64 = 0x474c_4b00;

fn string_of(groups: &[&[f32]]) -> String {
    let fmt = |g: &[f32]| {
        let parts: Vec<String> = g.iter().map(|v| format!("{v:.6}")).collect();
        format!("{{{}}}", parts.join(", "))
    };
    if groups.len() == 1 {
        fmt(groups[0])
    } else {
        let parts: Vec<String> = groups.iter().map(|g| fmt(g)).collect();
        format!("{{{}}}", parts.join(", "))
    }
}

fn ret_string(m: &mut dyn Machine, s: String) -> Result<()> {
    let obj = foundation::string(&s);
    ret(m, obj)
}

fn project(m: &mut dyn Machine) -> Result<()> {
    let p: [f32; 3] = hfa(m, 0);
    let model: Mat = read_f32s(m.x(0));
    let proj: Mat = read_f32s(m.x(1));
    let vp: [i32; 4] = std::array::from_fn(|i| {
        // SAFETY: the app's four-int viewport.
        unsafe { crate::mem::read::<i32>(m.x(2) + 4 * i as u64) }
    });
    let v = transform(&mul(&proj, &model), [p[0], p[1], p[2], 1.0]);
    let w = if v[3] == 0.0 { 1.0 } else { v[3] };
    let (x, y, z) = (v[0] / w, v[1] / w, v[2] / w);
    ret_hfa(
        m,
        &[
            vp[0] as f32 + vp[2] as f32 * (x + 1.0) / 2.0,
            vp[1] as f32 + vp[3] as f32 * (y + 1.0) / 2.0,
            (z + 1.0) / 2.0,
        ],
    )
}

fn unproject(m: &mut dyn Machine) -> Result<()> {
    let p: [f32; 3] = hfa(m, 0);
    let model: Mat = read_f32s(m.x(0));
    let proj: Mat = read_f32s(m.x(1));
    let vp: [i32; 4] = std::array::from_fn(|i| {
        // SAFETY: the app's four-int viewport.
        unsafe { crate::mem::read::<i32>(m.x(2) + 4 * i as u64) }
    });
    let success = m.x(3);
    let inv = invert4(&mul(&proj, &model));
    let out = inv.and_then(|inv| {
        let ndc = [
            (p[0] - vp[0] as f32) / vp[2] as f32 * 2.0 - 1.0,
            (p[1] - vp[1] as f32) / vp[3] as f32 * 2.0 - 1.0,
            p[2] * 2.0 - 1.0,
            1.0,
        ];
        let v = transform(&inv, ndc);
        (v[3] != 0.0).then(|| [v[0] / v[3], v[1] / v[3], v[2] / v[3]])
    });
    if success != 0 {
        // SAFETY: the app's bool.
        unsafe { crate::mem::write(success, out.is_some() as u8) };
    }
    ret_hfa(m, &out.unwrap_or([0.0; 3]))
}

fn write_ok(p: u64, ok: bool) {
    if p != 0 {
        // SAFETY: the app's bool.
        unsafe { crate::mem::write(p, ok as u8) };
    }
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_GLKMatrix4Invert", |m| {
            let a: Mat = read_f32s(m.x(0));
            let inv = invert4(&a);
            write_ok(m.x(1), inv.is_some());
            ret_indirect(m, &inv.unwrap_or(IDENTITY))
        }),
        ("_GLKMatrix4InvertAndTranspose", |m| {
            let a: Mat = read_f32s(m.x(0));
            let inv = invert4(&a);
            write_ok(m.x(1), inv.is_some());
            ret_indirect(m, &transpose4(&inv.unwrap_or(IDENTITY)))
        }),
        ("_GLKMatrix3Invert", |m| {
            let a: Mat3 = read_f32s(m.x(0));
            let inv = invert3(&a);
            write_ok(m.x(1), inv.is_some());
            ret_indirect(m, &inv.unwrap_or(IDENTITY3))
        }),
        ("_GLKMatrix3InvertAndTranspose", |m| {
            let a: Mat3 = read_f32s(m.x(0));
            let inv = invert3(&a);
            write_ok(m.x(1), inv.is_some());
            ret_indirect(m, &transpose3(&inv.unwrap_or(IDENTITY3)))
        }),
        ("_GLKQuaternionMakeWithMatrix3", |m| {
            let a: Mat3 = read_f32s(m.x(0));
            ret_hfa(m, &quat_from3(&a))
        }),
        ("_GLKQuaternionMakeWithMatrix4", |m| {
            let a: Mat = read_f32s(m.x(0));
            ret_hfa(m, &quat_from3(&upper3(&a)))
        }),
        ("_GLKQuaternionAngle", |m| {
            let q: [f32; 4] = hfa(m, 0);
            ret_hfa(m, &[2.0 * q[3].clamp(-1.0, 1.0).acos()])
        }),
        ("_GLKQuaternionAxis", |m| {
            let q: [f32; 4] = hfa(m, 0);
            let s = (1.0 - q[3] * q[3]).max(0.0).sqrt();
            let k = if s < 1e-6 { 1.0 } else { 1.0 / s };
            ret_hfa(m, &[q[0] * k, q[1] * k, q[2] * k])
        }),
        ("_GLKQuaternionSlerp", |m| {
            let (a, b): ([f32; 4], [f32; 4]) = (hfa(m, 0), hfa(m, 4));
            let t = float(m, 8);
            ret_hfa(m, &slerp(a, b, t))
        }),
        ("_GLKQuaternionRotateVector3Array", |m| {
            let q: [f32; 4] = hfa(m, 0);
            let (p, n) = (m.x(0), m.x(1));
            for i in 0..n {
                let at = p + 12 * i;
                let v: [f32; 3] = read_f32s(at);
                write_f32s(at, &quat_rotate(q, v));
            }
            Ok(())
        }),
        ("_GLKQuaternionRotateVector4Array", |m| {
            let q: [f32; 4] = hfa(m, 0);
            let (p, n) = (m.x(0), m.x(1));
            for i in 0..n {
                let at = p + 16 * i;
                let v: [f32; 4] = read_f32s(at);
                let r = quat_rotate(q, [v[0], v[1], v[2]]);
                write_f32s(at, &[r[0], r[1], r[2], v[3]]);
            }
            Ok(())
        }),
        ("_GLKMathProject", project),
        ("_GLKMathUnproject", unproject),
        ("_NSStringFromGLKMatrix2", |m| {
            let a: [f32; 4] = hfa(m, 0);
            ret_string(m, string_of(&[&a[0..2], &a[2..4]]))
        }),
        ("_NSStringFromGLKMatrix3", |m| {
            let a: Mat3 = read_f32s(m.x(0));
            ret_string(m, string_of(&[&a[0..3], &a[3..6], &a[6..9]]))
        }),
        ("_NSStringFromGLKMatrix4", |m| {
            let a: Mat = read_f32s(m.x(0));
            ret_string(m, string_of(&[&a[0..4], &a[4..8], &a[8..12], &a[12..16]]))
        }),
        ("_NSStringFromGLKVector2", |m| {
            let v: [f32; 2] = hfa(m, 0);
            ret_string(m, string_of(&[&v]))
        }),
        ("_NSStringFromGLKVector3", |m| {
            let v: [f32; 3] = hfa(m, 0);
            ret_string(m, string_of(&[&v]))
        }),
        ("_NSStringFromGLKVector4", |m| {
            let v: [f32; 4] = hfa(m, 0);
            ret_string(m, string_of(&[&v]))
        }),
        ("_NSStringFromGLKQuaternion", |m| {
            let v: [f32; 4] = hfa(m, 0);
            ret_string(m, string_of(&[&v]))
        }),
        // Matrix stacks.
        ("_GLKMatrixStackCreate", |m| {
            let cls = objc::class_named("GLKMatrixStack").unwrap_or(0);
            let obj = objc::create_instance(cls);
            stack(obj, |_| ());
            ret(m, obj)
        }),
        ("_GLKMatrixStackGetTypeID", |m| ret(m, STACK_TYPE_ID)),
        ("_GLKMatrixStackPush", |m| {
            stack(m.x(0), |s| s.push(*s.last().unwrap()));
            Ok(())
        }),
        ("_GLKMatrixStackPop", |m| {
            stack(m.x(0), |s| {
                if s.len() > 1 {
                    s.pop();
                }
            });
            Ok(())
        }),
        ("_GLKMatrixStackSize", |m| {
            let n = stack(m.x(0), |s| s.len());
            ret(m, n as u64)
        }),
        ("_GLKMatrixStackLoadMatrix4", |m| {
            let a: Mat = read_f32s(m.x(1));
            set_top(m.x(0), |_| a);
            Ok(())
        }),
        ("_GLKMatrixStackGetMatrix4", |m| {
            let t = top(m.x(0));
            ret_indirect(m, &t)
        }),
        ("_GLKMatrixStackGetMatrix3", |m| {
            let t = top(m.x(0));
            ret_indirect(m, &upper3(&t))
        }),
        ("_GLKMatrixStackGetMatrix2", |m| {
            let t = top(m.x(0));
            ret_hfa(m, &[t[0], t[1], t[4], t[5]])
        }),
        ("_GLKMatrixStackGetMatrix4Inverse", |m| {
            let t = top(m.x(0));
            ret_indirect(m, &invert4(&t).unwrap_or(IDENTITY))
        }),
        ("_GLKMatrixStackGetMatrix4InverseTranspose", |m| {
            let t = top(m.x(0));
            ret_indirect(m, &transpose4(&invert4(&t).unwrap_or(IDENTITY)))
        }),
        ("_GLKMatrixStackGetMatrix3Inverse", |m| {
            let t = top(m.x(0));
            ret_indirect(m, &invert3(&upper3(&t)).unwrap_or(IDENTITY3))
        }),
        ("_GLKMatrixStackGetMatrix3InverseTranspose", |m| {
            let t = top(m.x(0));
            ret_indirect(m, &transpose3(&invert3(&upper3(&t)).unwrap_or(IDENTITY3)))
        }),
        ("_GLKMatrixStackMultiplyMatrix4", |m| {
            let a: Mat = read_f32s(m.x(1));
            post_multiply(m.x(0), a);
            Ok(())
        }),
        ("_GLKMatrixStackMultiplyMatrixStack", |m| {
            let right = top(m.x(1));
            post_multiply(m.x(0), right);
            Ok(())
        }),
        ("_GLKMatrixStackTranslate", |m| {
            let v: [f32; 3] = hfa(m, 0);
            post_multiply(m.x(0), translation(v[0], v[1], v[2]));
            Ok(())
        }),
        ("_GLKMatrixStackTranslateWithVector3", |m| {
            let v: [f32; 3] = hfa(m, 0);
            post_multiply(m.x(0), translation(v[0], v[1], v[2]));
            Ok(())
        }),
        ("_GLKMatrixStackTranslateWithVector4", |m| {
            let v: [f32; 4] = hfa(m, 0);
            post_multiply(m.x(0), translation(v[0], v[1], v[2]));
            Ok(())
        }),
        ("_GLKMatrixStackScale", |m| {
            let v: [f32; 3] = hfa(m, 0);
            post_multiply(m.x(0), scaling(v[0], v[1], v[2]));
            Ok(())
        }),
        ("_GLKMatrixStackScaleWithVector3", |m| {
            let v: [f32; 3] = hfa(m, 0);
            post_multiply(m.x(0), scaling(v[0], v[1], v[2]));
            Ok(())
        }),
        ("_GLKMatrixStackScaleWithVector4", |m| {
            let v: [f32; 4] = hfa(m, 0);
            post_multiply(m.x(0), scaling(v[0], v[1], v[2]));
            Ok(())
        }),
        ("_GLKMatrixStackRotate", |m| {
            let v: [f32; 4] = hfa(m, 0);
            post_multiply(m.x(0), rotation(v[0], v[1], v[2], v[3]));
            Ok(())
        }),
        ("_GLKMatrixStackRotateWithVector3", |m| {
            let v: [f32; 4] = hfa(m, 0);
            post_multiply(m.x(0), rotation(v[0], v[1], v[2], v[3]));
            Ok(())
        }),
        ("_GLKMatrixStackRotateWithVector4", |m| {
            let v: [f32; 4] = hfa(m, 0);
            post_multiply(m.x(0), rotation(v[0], v[1], v[2], v[3]));
            Ok(())
        }),
        ("_GLKMatrixStackRotateX", |m| {
            let r = float(m, 0);
            post_multiply(m.x(0), rotation(r, 1.0, 0.0, 0.0));
            Ok(())
        }),
        ("_GLKMatrixStackRotateY", |m| {
            let r = float(m, 0);
            post_multiply(m.x(0), rotation(r, 0.0, 1.0, 0.0));
            Ok(())
        }),
        ("_GLKMatrixStackRotateZ", |m| {
            let r = float(m, 0);
            post_multiply(m.x(0), rotation(r, 0.0, 0.0, 1.0));
            Ok(())
        }),
    ]
}

fn floats_data(v: &[f32]) -> u64 {
    let p = crate::mem::leak(4 * v.len());
    write_f32s(p, v);
    p
}

/// The identity constants.
pub(crate) fn data() -> Vec<(&'static str, u64)> {
    vec![
        ("_GLKMatrix4Identity", floats_data(&IDENTITY)),
        ("_GLKMatrix3Identity", floats_data(&IDENTITY3)),
        ("_GLKMatrix2Identity", floats_data(&[1.0, 0.0, 0.0, 1.0])),
        ("_GLKQuaternionIdentity", floats_data(&[0.0, 0.0, 0.0, 1.0])),
    ]
}

/// Defines the class behind `GLKMatrixStackRef`.
pub(crate) fn setup() {
    objc::define_class("GLKMatrixStack", Some(foundation::nsobject()), true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverses_undo_their_matrix() {
        let a = mul(&rotation(0.7, 1.0, 2.0, 3.0), &translation(1.0, -2.0, 3.0));
        let i = mul(&a, &invert4(&a).unwrap());
        for (k, v) in i.iter().enumerate() {
            assert!((v - IDENTITY[k]).abs() < 1e-5, "{i:?}");
        }
        let b = upper3(&a);
        let j = invert3(&b).unwrap();
        let back = invert3(&j).unwrap();
        for k in 0..9 {
            assert!((back[k] - b[k]).abs() < 1e-5);
        }
        assert!(invert4(&[0.0; 16]).is_none());
    }

    #[test]
    fn quaternions_match_their_rotation() {
        let r = rotation(1.2, 0.0, 1.0, 0.0);
        let q = quat_from3(&upper3(&r));
        let v = quat_rotate(q, [1.0, 0.0, 0.0]);
        let w = transform(&r, [1.0, 0.0, 0.0, 0.0]);
        for k in 0..3 {
            assert!((v[k] - w[k]).abs() < 1e-5, "{v:?} {w:?}");
        }
        let h = slerp([0.0, 0.0, 0.0, 1.0], q, 0.5);
        assert!((2.0 * h[3].acos() - 0.6).abs() < 1e-4);
    }
}
