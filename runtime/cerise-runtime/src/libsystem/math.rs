//! libm. Doubles travel in `d0`/`d1`; floats in the low 32 bits of `s0`/`s1`.

use cerise_abi::{HostFn, Machine, Result};

fn f32_arg(m: &dyn Machine, i: usize) -> f32 {
    f32::from_bits(m.d(i).to_bits() as u32)
}

fn ret_f32(m: &mut dyn Machine, v: f32) -> Result<()> {
    m.set_d(0, f64::from_bits(v.to_bits() as u64));
    Ok(())
}

fn ret_f64(m: &mut dyn Machine, v: f64) -> Result<()> {
    m.set_d(0, v);
    Ok(())
}

/// IEEE 754 remainder: `x - n * y` where `n` is `x / y` rounded to even.
pub(crate) fn remainder(x: f64, y: f64) -> f64 {
    if y == 0.0 || x.is_infinite() || x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if y.is_infinite() {
        return x;
    }
    let r = x % y;
    let half = y.abs() / 2.0;
    let mut out = if r.abs() > half {
        r - y.abs().copysign(r)
    } else if r.abs() == half {
        // A tie: pick the multiple of `y` that is even.
        let n = ((x - r) / y).abs();
        if n % 2.0 == 0.0 {
            r
        } else {
            r - y.abs().copysign(r)
        }
    } else {
        r
    };
    if out == 0.0 {
        out = 0.0f64.copysign(x);
    }
    out
}

macro_rules! unary {
    ($($name:literal => $f64:ident, $f32:literal => $f32f:ident;)*) => {
        vec![$(
            ($name, (|m: &mut dyn Machine| { let x = m.d(0); ret_f64(m, x.$f64()) }) as HostFn),
            ($f32, (|m: &mut dyn Machine| { let x = f32_arg(m, 0); ret_f32(m, x.$f32f()) }) as HostFn),
        )*]
    };
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    let mut v = unary! {
        "_sin" => sin, "_sinf" => sin;
        "_cos" => cos, "_cosf" => cos;
        "_tan" => tan, "_tanf" => tan;
        "_asin" => asin, "_asinf" => asin;
        "_acos" => acos, "_acosf" => acos;
        "_atan" => atan, "_atanf" => atan;
        "_sinh" => sinh, "_sinhf" => sinh;
        "_cosh" => cosh, "_coshf" => cosh;
        "_tanh" => tanh, "_tanhf" => tanh;
        "_exp" => exp, "_expf" => exp;
        "_exp2" => exp2, "_exp2f" => exp2;
        "_expm1" => exp_m1, "_expm1f" => exp_m1;
        "_log" => ln, "_logf" => ln;
        "_log2" => log2, "_log2f" => log2;
        "_log10" => log10, "_log10f" => log10;
        "_log1p" => ln_1p, "_log1pf" => ln_1p;
        "_sqrt" => sqrt, "_sqrtf" => sqrt;
        "_cbrt" => cbrt, "_cbrtf" => cbrt;
        "_floor" => floor, "_floorf" => floor;
        "_ceil" => ceil, "_ceilf" => ceil;
        "_round" => round, "_roundf" => round;
        "_trunc" => trunc, "_truncf" => trunc;
        "_rint" => round_ties_even, "_rintf" => round_ties_even;
        "_nearbyint" => round_ties_even, "_nearbyintf" => round_ties_even;
    };
    v.extend([
        // lround and friends: halfway cases away from zero, as `long`.
        (
            "_lround",
            (|m: &mut dyn Machine| {
                let x = m.d(0);
                m.set_x(0, x.round() as i64 as u64);
                Ok(())
            }) as HostFn,
        ),
        ("_llround", |m| {
            let x = m.d(0);
            m.set_x(0, x.round() as i64 as u64);
            Ok(())
        }),
        ("_lroundf", |m| {
            let x = f32_arg(m, 0);
            m.set_x(0, x.round() as i64 as u64);
            Ok(())
        }),
        ("_llroundf", |m| {
            let x = f32_arg(m, 0);
            m.set_x(0, x.round() as i64 as u64);
            Ok(())
        }),
        ("_lrint", |m| {
            let x = m.d(0);
            m.set_x(0, x.round_ties_even() as i64 as u64);
            Ok(())
        }),
        ("_lrintf", |m| {
            let x = f32_arg(m, 0);
            m.set_x(0, x.round_ties_even() as i64 as u64);
            Ok(())
        }),
        (
            "_fmod",
            (|m: &mut dyn Machine| {
                let (x, y) = (m.d(0), m.d(1));
                ret_f64(m, x % y)
            }) as HostFn,
        ),
        ("_fmodf", |m| {
            let (x, y) = (f32_arg(m, 0), f32_arg(m, 1));
            ret_f32(m, x % y)
        }),
        ("_remainder", |m| {
            let (x, y) = (m.d(0), m.d(1));
            ret_f64(m, remainder(x, y))
        }),
        ("_remainderf", |m| {
            let (x, y) = (f32_arg(m, 0), f32_arg(m, 1));
            ret_f32(m, remainder(x as f64, y as f64) as f32)
        }),
        ("_pow", |m| {
            let (x, y) = (m.d(0), m.d(1));
            ret_f64(m, x.powf(y))
        }),
        ("_powf", |m| {
            let (x, y) = (f32_arg(m, 0), f32_arg(m, 1));
            ret_f32(m, x.powf(y))
        }),
        ("_atan2", |m| {
            let (y, x) = (m.d(0), m.d(1));
            ret_f64(m, y.atan2(x))
        }),
        ("_atan2f", |m| {
            let (y, x) = (f32_arg(m, 0), f32_arg(m, 1));
            ret_f32(m, y.atan2(x))
        }),
        ("_hypot", |m| {
            let (x, y) = (m.d(0), m.d(1));
            ret_f64(m, x.hypot(y))
        }),
        ("_hypotf", |m| {
            let (x, y) = (f32_arg(m, 0), f32_arg(m, 1));
            ret_f32(m, x.hypot(y))
        }),
        ("_asinh", |m| {
            let x = m.d(0);
            ret_f64(m, x.asinh())
        }),
        ("_acosh", |m| {
            let x = m.d(0);
            ret_f64(m, x.acosh())
        }),
        ("_atanh", |m| {
            let x = m.d(0);
            ret_f64(m, x.atanh())
        }),
        ("___exp10", |m| {
            let x = m.d(0);
            ret_f64(m, 10f64.powf(x))
        }),
        ("_nextafter", |m| {
            let (x, y) = (m.d(0), m.d(1));
            ret_f64(m, next_after(x, y))
        }),
        ("_nextafterf", |m| {
            let (x, y) = (low_float(m.d(0)), low_float(m.d(1)));
            let r = if x.is_nan() || y.is_nan() {
                f32::NAN
            } else if x == y {
                y
            } else if x == 0.0 {
                f32::from_bits(1).copysign(y)
            } else if (y > x) == (x > 0.0) {
                f32::from_bits(x.to_bits() + 1)
            } else {
                f32::from_bits(x.to_bits() - 1)
            };
            m.set_d(0, f64::from_bits(r.to_bits() as u64));
            Ok(())
        }),
        ("_nan", |m| ret_f64(m, f64::NAN)),
        ("_frexp", |m| {
            // double frexp(double x, int *exp)
            let (x, e) = (m.d(0), m.x(0));
            let (mant, exp) = frexp(x);
            // SAFETY: the caller passes an `int *`.
            unsafe { crate::mem::write(e, exp) };
            ret_f64(m, mant)
        }),
        ("_modf", |m| {
            // double modf(double x, double *ipart)
            let (x, ip) = (m.d(0), m.x(0));
            let int = x.trunc();
            // SAFETY: the caller passes a `double *`.
            unsafe { crate::mem::write(ip, int) };
            ret_f64(
                m,
                if x.is_infinite() {
                    0f64.copysign(x)
                } else {
                    x - int
                },
            )
        }),
        ("___sincos_stret", |m| {
            let x = m.d(0);
            m.set_d(0, x.sin());
            m.set_d(1, x.cos());
            Ok(())
        }),
        ("___sincosf_stret", |m| {
            let x = f32_arg(m, 0);
            m.set_d(0, f64::from_bits(x.sin().to_bits() as u64));
            m.set_d(1, f64::from_bits(x.cos().to_bits() as u64));
            Ok(())
        }),
    ]);
    v
}

/// The next double after `x` towards `y`.
pub(crate) fn next_after(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if x == y {
        return y;
    }
    if x == 0.0 {
        return f64::from_bits(1).copysign(y);
    }
    let bits = x.to_bits();
    let away = (y > x) == (x > 0.0);
    f64::from_bits(if away { bits + 1 } else { bits - 1 })
}

/// Splits `x` into a mantissa in [0.5, 1) and a power of two.
pub(crate) fn frexp(x: f64) -> (f64, i32) {
    if x == 0.0 || x.is_nan() || x.is_infinite() {
        return (x, 0);
    }
    let (x, bias) = if x.abs() < f64::MIN_POSITIVE {
        (x * 2f64.powi(64), -64)
    } else {
        (x, 0)
    };
    let bits = x.to_bits();
    let exp = ((bits >> 52) & 0x7ff) as i32 - 1022;
    let mant = f64::from_bits((bits & !(0x7ff << 52)) | (1022 << 52));
    (mant, exp + bias)
}

/// The `float` in the low half of a floating-point register.
fn low_float(reg: f64) -> f32 {
    f32::from_bits(reg.to_bits() as u32)
}

#[cfg(test)]
mod tests {
    use super::remainder;

    #[test]
    fn remainder_rounds_to_even() {
        assert_eq!(remainder(5.0, 2.0), 1.0);
        assert_eq!(remainder(7.0, 2.0), -1.0);
        assert_eq!(remainder(5.5, 2.0), -0.5);
        assert_eq!(remainder(-5.0, 2.0), -1.0);
        assert!(remainder(1.0, 0.0).is_nan());
        assert_eq!(super::frexp(8.0), (0.5, 4));
        assert_eq!(super::frexp(-3.0), (-0.75, 2));
        assert_eq!(super::next_after(1.0, 2.0), 1.0 + f64::EPSILON);
        assert_eq!(super::next_after(0.0, -1.0), -f64::from_bits(1));
        assert_eq!(remainder(3.0, f64::INFINITY), 3.0);
    }
}
