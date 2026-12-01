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
    ]);
    v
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
        assert_eq!(remainder(3.0, f64::INFINITY), 3.0);
    }
}
