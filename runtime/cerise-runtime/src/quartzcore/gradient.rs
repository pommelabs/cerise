//! `CAGradientLayer`: axial (linear) gradients, drawn into a bitmap.
//!
//! React Native draws CSS `linear-gradient` backgrounds (and so Tailwind's
//! `bg-linear-*` classes) with a `CAGradientLayer` whose `startPoint` and
//! `endPoint` are in the layer's unit coordinate space. The display list
//! has no gradient operation, so the layer is drawn as an image at device
//! resolution.

use std::sync::Arc;

use cerise_abi::{Machine, Result};

use crate::foundation::{self, props};
use crate::graphics::{Bitmap, Color, DrawOp, Point, Rect};
use crate::objc::{add_method as im, Class, Id};
use crate::uikit::{self, style};

/// The largest side, in pixels, of a gradient's bitmap.
const MAX_SIDE: f64 = 2048.0;

pub(crate) fn setup(cls: Class) {
    im(cls, "startPoint", |m| {
        let p = start_point(m.x(0));
        uikit::ret_point(m, p)
    });
    im(cls, "setStartPoint:", |m| set_point(m, "_gradStart"));
    im(cls, "endPoint", |m| {
        let p = end_point(m.x(0));
        uikit::ret_point(m, p)
    });
    im(cls, "setEndPoint:", |m| set_point(m, "_gradEnd"));
}

fn set_point(m: &mut dyn Machine, key: &str) -> Result<()> {
    let (obj, p) = (m.x(0), uikit::point_arg(m, 0));
    props::set_raw(obj, &format!("{key}X"), p.x.to_bits());
    props::set_raw(obj, &format!("{key}Y"), p.y.to_bits());
    props::set_raw(obj, &format!("{key}Set"), 1);
    Ok(())
}

fn point(obj: Id, key: &str, default: Point) -> Point {
    if props::get(obj, &format!("{key}Set")) == 0 {
        return default;
    }
    Point {
        x: props::get_f64(obj, &format!("{key}X")),
        y: props::get_f64(obj, &format!("{key}Y")),
    }
}

/// Top centre by default, as on iOS.
fn start_point(obj: Id) -> Point {
    point(obj, "_gradStart", Point { x: 0.5, y: 0.0 })
}

/// Bottom centre by default.
fn end_point(obj: Id) -> Point {
    point(obj, "_gradEnd", Point { x: 0.5, y: 1.0 })
}

/// The colour stops: `colors` (CGColors) at `locations` (NSNumbers), or
/// spread evenly when there are no locations.
fn stops(layer: Id) -> Vec<(f64, Color)> {
    let colors: Vec<Color> = match props::get(layer, "colors") {
        0 => return Vec::new(),
        a => foundation::collections::items(a)
            .into_iter()
            .map(|c| style::any_color_value(c).unwrap_or_default())
            .collect(),
    };
    let locations: Vec<f64> = match props::get(layer, "locations") {
        0 => Vec::new(),
        a => foundation::collections::items(a)
            .into_iter()
            .map(|n| foundation::value::number_value(n).map_or(0.0, |n| n.as_f64()))
            .collect(),
    };
    let n = colors.len();
    colors
        .into_iter()
        .enumerate()
        .map(|(i, c)| {
            let at = if locations.len() == n {
                locations[i]
            } else if n > 1 {
                i as f64 / (n - 1) as f64
            } else {
                0.0
            };
            (at, c)
        })
        .collect()
}

/// The colour at `t` along the axis, interpolated with premultiplied alpha
/// (so a stop at `transparent` fades rather than greys), as straight RGBA.
pub(crate) fn color_at(stops: &[(f64, Color)], t: f64) -> [f64; 4] {
    let pm = |c: Color| [c.r * c.a, c.g * c.a, c.b * c.a, c.a];
    let first = stops[0];
    let last = stops[stops.len() - 1];
    let v = if t <= first.0 {
        pm(first.1)
    } else if t >= last.0 {
        pm(last.1)
    } else {
        let i = stops.iter().rposition(|s| s.0 <= t).unwrap_or(0);
        let (a, b) = (stops[i], stops[(i + 1).min(stops.len() - 1)]);
        let span = b.0 - a.0;
        let f = if span > 0.0 { (t - a.0) / span } else { 1.0 };
        let (pa, pb) = (pm(a.1), pm(b.1));
        [0, 1, 2, 3].map(|k| pa[k] + (pb[k] - pa[k]) * f)
    };
    if v[3] <= 0.0 {
        [0.0; 4]
    } else {
        [v[0] / v[3], v[1] / v[3], v[2] / v[3], v[3]]
    }
}

/// The layer drawn as an image filling `rect`, or `None` with no colours.
pub(crate) fn draw(layer: Id, rect: Rect, alpha: f64, clip: Option<Rect>) -> Option<DrawOp> {
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return None;
    }
    // Nothing of it would show: a row scrolled out of its table, say.
    if clip.is_some_and(|c| c.intersection(&rect).is_none()) {
        return None;
    }
    let stops = stops(layer);
    if stops.is_empty() {
        return None;
    }
    let kind = foundation::string_value(props::get(layer, "type"));
    if kind.as_deref().is_some_and(|k| k != "axial") {
        // Radial and conic gradients aren't drawn yet; their first colour
        // stands in.
        static WARNED: std::sync::Once = std::sync::Once::new();
        WARNED.call_once(|| {
            crate::env::log(&format!(
                "cerise: CAGradientLayer type {} is drawn as a solid colour",
                kind.clone().unwrap_or_default()
            ))
        });
    }
    let axial = kind.as_deref().is_none_or(|k| k == "axial");
    let bitmap = bitmap(
        &stops,
        axial,
        start_point(layer),
        end_point(layer),
        rect.width,
        rect.height,
        crate::env::device().scale,
    );
    Some(DrawOp::Image {
        rect,
        bitmap,
        alpha,
        clip,
    })
}

/// What a gradient's pixels depend on, as bits: its stops, kind, axis,
/// size in points and the screen scale.
#[derive(PartialEq, Eq, Hash)]
struct Key(Vec<u64>);

/// Gradients drawn so far. A layer's gradient is drawn again every frame
/// it shows, and its pixels only change with what's in its [`Key`], so
/// each is computed once and shared, as Core Animation keeps a layer's
/// contents between frames.
static DRAWN: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<Key, Arc<Bitmap>>>> =
    std::sync::LazyLock::new(Default::default);

/// How many gradients [`DRAWN`] keeps before starting over.
const KEEP: usize = 512;

/// The gradient's pixels at device resolution, `width`×`height` points.
fn bitmap(
    stops: &[(f64, Color)],
    axial: bool,
    s: Point,
    e: Point,
    width: f64,
    height: f64,
    scale: f64,
) -> Arc<Bitmap> {
    let mut key = vec![
        u64::from(axial),
        s.x.to_bits(),
        s.y.to_bits(),
        e.x.to_bits(),
        e.y.to_bits(),
        width.to_bits(),
        height.to_bits(),
        scale.to_bits(),
    ];
    for (t, c) in stops {
        key.extend([t, &c.r, &c.g, &c.b, &c.a].map(|v| v.to_bits()));
    }
    let key = Key(key);
    if let Some(b) = DRAWN.lock().unwrap().get(&key) {
        return b.clone();
    }
    let w = (width * scale).ceil().clamp(1.0, MAX_SIDE) as u32;
    let h = (height * scale).ceil().clamp(1.0, MAX_SIDE) as u32;
    let (sx, sy) = (width / w as f64, height / h as f64);
    // The axis, in points relative to the layer.
    let (ax, ay) = (s.x * width, s.y * height);
    let (dx, dy) = ((e.x - s.x) * width, (e.y - s.y) * height);
    let len2 = dx * dx + dy * dy;
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for j in 0..h {
        for i in 0..w {
            let (x, y) = ((i as f64 + 0.5) * sx, (j as f64 + 0.5) * sy);
            let t = if axial && len2 > 0.0 {
                ((x - ax) * dx + (y - ay) * dy) / len2
            } else {
                0.0
            };
            let c = color_at(stops, t);
            rgba.extend(c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8));
        }
    }
    let bitmap = Arc::new(Bitmap {
        width: w,
        height: h,
        rgba,
    });
    let mut drawn = DRAWN.lock().unwrap();
    if drawn.len() >= KEEP {
        drawn.clear();
    }
    drawn.insert(key, bitmap.clone());
    bitmap
}

/// A gradient layer used as another layer's `mask`, over the masked
/// layer's bounds whose origin is at `origin` on the screen: what shows
/// is each point's opacity in the gradient (the colours' alpha), and
/// nothing outside the mask layer's frame.
pub(crate) fn mask_op(mask: Id, origin: Point) -> Option<DrawOp> {
    let stops = stops(mask);
    if stops.is_empty() {
        return None;
    }
    let frame = super::layer::frame_in_superlayer(mask);
    let rect = Rect::new(
        origin.x + frame.x,
        origin.y + frame.y,
        frame.width,
        frame.height,
    );
    let (s, e) = (start_point(mask), end_point(mask));
    let at = |p: Point| Point {
        x: rect.x + p.x * rect.width,
        y: rect.y + p.y * rect.height,
    };
    Some(DrawOp::PushGradientMask {
        rect,
        start: at(s),
        end: at(e),
        stops: stops.into_iter().map(|(t, c)| (t, c.a)).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fading_to_transparent_keeps_the_colour() {
        let stops = [
            (0.0, Color::rgba(1.0, 0.0, 0.0, 1.0)),
            (1.0, Color::rgba(0.0, 0.0, 0.0, 0.0)),
        ];
        let [r, g, b, a] = color_at(&stops, 0.5);
        assert_eq!((r, g, b), (1.0, 0.0, 0.0));
        assert!((a - 0.5).abs() < 1e-9);
    }

    #[test]
    fn the_same_gradient_is_drawn_once() {
        let stops = [
            (0.0, Color::rgba(1.0, 0.0, 0.0, 1.0)),
            (1.0, Color::rgba(0.0, 0.0, 1.0, 1.0)),
        ];
        let (s, e) = (Point { x: 0.0, y: 0.0 }, Point { x: 1.0, y: 1.0 });
        let a = bitmap(&stops, true, s, e, 44.0, 44.0, 3.0);
        let b = bitmap(&stops, true, s, e, 44.0, 44.0, 3.0);
        assert!(Arc::ptr_eq(&a, &b));
        assert_eq!((a.width, a.height), (132, 132));
        let c = bitmap(&stops, true, s, e, 44.0, 45.0, 3.0);
        assert!(!Arc::ptr_eq(&a, &c));
        assert_eq!(c.height, 135);
    }

    #[test]
    fn stops_clamp_outside_their_range() {
        let stops = [
            (0.25, Color::rgba(0.0, 0.0, 1.0, 1.0)),
            (0.75, Color::rgba(0.0, 1.0, 0.0, 1.0)),
        ];
        assert_eq!(color_at(&stops, 0.0), [0.0, 0.0, 1.0, 1.0]);
        assert_eq!(color_at(&stops, 1.0), [0.0, 1.0, 0.0, 1.0]);
    }
}
