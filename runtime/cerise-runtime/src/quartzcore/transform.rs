//! The `CATransform3D` functions. A transform is sixteen `CGFloat`s, row
//! major (`m11, m12, ... m44`), applied to row vectors, so the translation
//! is in `m41, m42, m43`. Transforms are passed by reference and returned
//! through `x8`; `CGAffineTransform` (six `CGFloat`s) is too.

use cerise_abi::{HostFn, Machine, Result};

type M = [f64; 16];

fn identity() -> M {
    std::array::from_fn(|i| if i % 5 == 0 { 1.0 } else { 0.0 })
}

fn read(p: u64) -> M {
    // SAFETY: the caller passes a CATransform3D by reference.
    std::array::from_fn(|i| unsafe { crate::mem::read(p + 8 * i as u64) })
}

fn ret(m: &mut dyn Machine, t: &M) -> Result<()> {
    let out = m.x(8);
    for (i, v) in t.iter().enumerate() {
        // SAFETY: the caller passes room for the result in x8.
        unsafe { crate::mem::write(out + 8 * i as u64, *v) };
    }
    Ok(())
}

/// `a` then `b`.
fn concat(a: &M, b: &M) -> M {
    std::array::from_fn(|i| {
        let (r, c) = (i / 4, i % 4);
        (0..4).map(|k| a[r * 4 + k] * b[k * 4 + c]).sum()
    })
}

fn translation(x: f64, y: f64, z: f64) -> M {
    let mut t = identity();
    t[12] = x;
    t[13] = y;
    t[14] = z;
    t
}

fn scale(x: f64, y: f64, z: f64) -> M {
    let mut t = identity();
    t[0] = x;
    t[5] = y;
    t[10] = z;
    t
}

/// A rotation by `angle` radians about the vector `(x, y, z)`; the
/// identity when the vector is zero.
fn rotation(angle: f64, x: f64, y: f64, z: f64) -> M {
    let len = (x * x + y * y + z * z).sqrt();
    if len == 0.0 {
        return identity();
    }
    let (x, y, z) = (x / len, y / len, z / len);
    let (s, c) = angle.sin_cos();
    let t = 1.0 - c;
    [
        t * x * x + c,
        t * x * y + s * z,
        t * x * z - s * y,
        0.0,
        t * x * y - s * z,
        t * y * y + c,
        t * y * z + s * x,
        0.0,
        t * x * z + s * y,
        t * y * z - s * x,
        t * z * z + c,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
    ]
}

/// The inverse, or `t` itself when it has none (as Core Animation does).
fn invert(t: &M) -> M {
    let mut a = *t;
    let mut inv = identity();
    for col in 0..4 {
        let pivot = (col..4)
            .max_by(|&i, &j| a[i * 4 + col].abs().total_cmp(&a[j * 4 + col].abs()))
            .unwrap_or(col);
        if a[pivot * 4 + col].abs() < 1e-12 {
            return *t;
        }
        for k in 0..4 {
            a.swap(col * 4 + k, pivot * 4 + k);
            inv.swap(col * 4 + k, pivot * 4 + k);
        }
        let d = a[col * 4 + col];
        for k in 0..4 {
            a[col * 4 + k] /= d;
            inv[col * 4 + k] /= d;
        }
        for r in 0..4 {
            if r != col {
                let f = a[r * 4 + col];
                for k in 0..4 {
                    a[r * 4 + k] -= f * a[col * 4 + k];
                    inv[r * 4 + k] -= f * inv[col * 4 + k];
                }
            }
        }
    }
    inv
}

fn is_affine(t: &M) -> bool {
    t[2] == 0.0
        && t[3] == 0.0
        && t[6] == 0.0
        && t[7] == 0.0
        && t[8] == 0.0
        && t[9] == 0.0
        && t[10] == 1.0
        && t[11] == 0.0
        && t[14] == 0.0
        && t[15] == 1.0
}

fn ret_bool(m: &mut dyn Machine, b: bool) -> Result<()> {
    m.set_x(0, b as u64);
    Ok(())
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CATransform3DMakeTranslation", |m| {
            let t = translation(m.d(0), m.d(1), m.d(2));
            ret(m, &t)
        }),
        ("_CATransform3DMakeScale", |m| {
            let t = scale(m.d(0), m.d(1), m.d(2));
            ret(m, &t)
        }),
        ("_CATransform3DMakeRotation", |m| {
            let t = rotation(m.d(0), m.d(1), m.d(2), m.d(3));
            ret(m, &t)
        }),
        ("_CATransform3DTranslate", |m| {
            let t = concat(&translation(m.d(0), m.d(1), m.d(2)), &read(m.x(0)));
            ret(m, &t)
        }),
        ("_CATransform3DScale", |m| {
            let t = concat(&scale(m.d(0), m.d(1), m.d(2)), &read(m.x(0)));
            ret(m, &t)
        }),
        ("_CATransform3DRotate", |m| {
            let t = concat(&rotation(m.d(0), m.d(1), m.d(2), m.d(3)), &read(m.x(0)));
            ret(m, &t)
        }),
        ("_CATransform3DConcat", |m| {
            let t = concat(&read(m.x(0)), &read(m.x(1)));
            ret(m, &t)
        }),
        ("_CATransform3DInvert", |m| {
            let t = invert(&read(m.x(0)));
            ret(m, &t)
        }),
        ("_CATransform3DIsIdentity", |m| {
            let b = read(m.x(0)) == identity();
            ret_bool(m, b)
        }),
        ("_CATransform3DEqualToTransform", |m| {
            let b = read(m.x(0)) == read(m.x(1));
            ret_bool(m, b)
        }),
        ("_CATransform3DIsAffine", |m| {
            let b = is_affine(&read(m.x(0)));
            ret_bool(m, b)
        }),
        ("_CATransform3DMakeAffineTransform", |m| {
            // SAFETY: the caller passes a CGAffineTransform by reference.
            let a: [f64; 6] =
                std::array::from_fn(|i| unsafe { crate::mem::read(m.x(0) + 8 * i as u64) });
            let mut t = identity();
            t[0] = a[0];
            t[1] = a[1];
            t[4] = a[2];
            t[5] = a[3];
            t[12] = a[4];
            t[13] = a[5];
            ret(m, &t)
        }),
        ("_CATransform3DGetAffineTransform", |m| {
            let t = read(m.x(0));
            let out = m.x(8);
            for (i, v) in [t[0], t[1], t[4], t[5], t[12], t[13]].iter().enumerate() {
                // SAFETY: the caller passes room for a CGAffineTransform in x8.
                unsafe { crate::mem::write(out + 8 * i as u64, *v) };
            }
            Ok(())
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_about_z_turns_x_towards_y() {
        let r = rotation(std::f64::consts::FRAC_PI_2, 0.0, 0.0, 1.0);
        assert!((r[1] - 1.0).abs() < 1e-12 && (r[4] + 1.0).abs() < 1e-12);
    }

    #[test]
    fn invert_undoes_a_transform() {
        let t = concat(&scale(2.0, 3.0, 1.0), &translation(5.0, -4.0, 0.0));
        let i = concat(&t, &invert(&t));
        for (a, b) in i.iter().zip(identity().iter()) {
            assert!((a - b).abs() < 1e-12);
        }
    }

    #[test]
    fn translate_applies_after_the_original() {
        // CATransform3DTranslate(t, ...) = translation * t.
        let t = concat(&translation(1.0, 2.0, 0.0), &scale(2.0, 2.0, 1.0));
        assert_eq!((t[12], t[13]), (2.0, 4.0));
    }
}
