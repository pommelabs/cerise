//! CoreGraphics geometry functions. `CGRect` arguments and results are
//! homogeneous floating-point aggregates, so they travel in `d` registers.

use cerise_abi::{Machine, Result};

use crate::graphics::Rect;
use crate::uikit::{rect_arg, ret_rect};

fn ret_f(m: &mut dyn Machine, v: f64) -> Result<()> {
    m.set_d(0, v);
    Ok(())
}

macro_rules! rect_getter {
    ($name:ident, |$r:ident| $e:expr) => {
        pub(crate) fn $name(m: &mut dyn Machine) -> Result<()> {
            let $r = rect_arg(m, 0).standardized();
            ret_f(m, $e)
        }
    };
}

rect_getter!(get_min_x, |r| r.x);
rect_getter!(get_min_y, |r| r.y);
rect_getter!(get_max_x, |r| r.max_x());
rect_getter!(get_max_y, |r| r.max_y());
rect_getter!(get_mid_x, |r| r.x + r.width / 2.0);
rect_getter!(get_mid_y, |r| r.y + r.height / 2.0);
rect_getter!(get_width, |r| r.width);
rect_getter!(get_height, |r| r.height);

pub(crate) fn inset(m: &mut dyn Machine) -> Result<()> {
    let r = rect_arg(m, 0).standardized();
    let (dx, dy) = (m.d(4), m.d(5));
    let out = Rect::new(r.x + dx, r.y + dy, r.width - 2.0 * dx, r.height - 2.0 * dy);
    if out.width < 0.0 || out.height < 0.0 {
        return ret_rect(m, NULL);
    }
    ret_rect(m, out)
}

pub(crate) fn equal_to_rect(m: &mut dyn Machine) -> Result<()> {
    let a = rect_arg(m, 0).standardized();
    let b = rect_arg(m, 4).standardized();
    m.set_x(0, (a == b) as u64);
    Ok(())
}

/// `CGRectNull`: the empty rectangle at infinity.
pub const NULL: Rect = Rect::new(f64::INFINITY, f64::INFINITY, 0.0, 0.0);
/// `CGRectInfinite`.
pub const INFINITE: Rect = Rect::new(
    -8.988_465_674_311_579e307,
    -8.988_465_674_311_579e307,
    f64::MAX,
    f64::MAX,
);
