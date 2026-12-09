//! UISlider: a track with the part below the value in the tint colour, a
//! white capsule thumb at the value, and optional images at either end.
//! Dragging it moves the value and sends value-changed events.
//!
//! Sources: Apple's public UISlider documentation
//! (developer.apple.com/documentation/uikit/uislider) for the API. Sizes
//! and colours are measured in the iOS 27.2 Simulator with a probe app: a
//! slider is 34pt tall, its track 6pt with rounded ends and its thumb a
//! 37 x 24pt capsule; the track is the system blue (#0088FF) below the
//! value and #E6E6E6 above; end images sit 11pt from the track.

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, rect_arg, ret, ret_rect, ret_size, view};
use crate::foundation::props;
use crate::graphics::{rounded_rect, Color, DrawOp, Rect, Size};
use crate::objc::{self, Id};

/// A slider's height.
pub(crate) const HEIGHT: f64 = 34.0;
const TRACK_HEIGHT: f64 = 6.0;
const THUMB: Size = Size {
    width: 37.0,
    height: 24.0,
};
/// Between an end image and the track.
const IMAGE_GAP: f64 = 11.0;
/// `UIControlEventValueChanged`.
const VALUE_CHANGED: u64 = 1 << 12;

fn value(obj: Id) -> f64 {
    props::get_f64(obj, "value")
}

fn range(obj: Id) -> (f64, f64) {
    (
        props::get_f64(obj, "minimumValue"),
        props::get_f64(obj, "maximumValue"),
    )
}

/// Stores `v`, kept within the slider's range, as a float.
fn set_value(obj: Id, v: f64) {
    let (lo, hi) = range(obj);
    let v = if hi > lo { v.clamp(lo, hi) } else { lo };
    props::set_raw(obj, "value", ((v as f32) as f64).to_bits());
    view::view(obj, |d| d.needs_display = true);
}

/// The size an end image takes, or nothing.
fn image_size(img: Id) -> Size {
    if img == 0 {
        return Size::default();
    }
    super::image::image_size(img)
}

fn min_image_rect(obj: Id, b: Rect) -> Rect {
    let s = image_size(props::get(obj, "minimumValueImage"));
    if s.width <= 0.0 {
        return Rect::default();
    }
    Rect::new(b.x, b.y + (b.height - s.height) / 2.0, s.width, s.height)
}

fn max_image_rect(obj: Id, b: Rect) -> Rect {
    let s = image_size(props::get(obj, "maximumValueImage"));
    if s.width <= 0.0 {
        return Rect::default();
    }
    Rect::new(
        b.x + b.width - s.width,
        b.y + (b.height - s.height) / 2.0,
        s.width,
        s.height,
    )
}

/// The track: the bounds less the end images and their gaps, 6pt tall,
/// centred.
fn track_rect(obj: Id, b: Rect) -> Rect {
    let min = min_image_rect(obj, b);
    let max = max_image_rect(obj, b);
    let left = if min.width > 0.0 {
        min.width + IMAGE_GAP
    } else {
        0.0
    };
    let right = if max.width > 0.0 {
        max.width + IMAGE_GAP
    } else {
        0.0
    };
    Rect::new(
        b.x + left,
        b.y + (b.height - TRACK_HEIGHT) / 2.0,
        (b.width - left - right).max(0.0),
        TRACK_HEIGHT,
    )
}

/// Where the thumb is for `v`: along the track, kept within it, its x
/// rounded to a point, as UIKit's are.
fn thumb_rect(obj: Id, track: Rect, v: f64) -> Rect {
    let (lo, hi) = range(obj);
    let f = if hi > lo {
        ((v - lo) / (hi - lo)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let x = (track.x + f * (track.width - THUMB.width).max(0.0)).round();
    let y = track.y + track.height / 2.0 - THUMB.height / 2.0;
    Rect::new(x, y, THUMB.width, THUMB.height)
}

fn bounds(obj: Id) -> Rect {
    view::view(obj, |d| {
        Rect::new(
            d.bounds_origin.x,
            d.bounds_origin.y,
            d.frame.width,
            d.frame.height,
        )
    })
}

/// Moves the value to where a touch at `x` (in the slider's coordinates)
/// puts the thumb's centre, and tells the targets.
pub(crate) fn track_touch(m: &mut dyn Machine, obj: Id, x: f64) -> Result<()> {
    let track = track_rect(obj, bounds(obj));
    let room = (track.width - THUMB.width).max(1.0);
    let f = ((x - track.x - THUMB.width / 2.0) / room).clamp(0.0, 1.0);
    let (lo, hi) = range(obj);
    let before = value(obj);
    set_value(obj, lo + f * (hi - lo));
    if value(obj) != before {
        objc::send(m, obj, "sendActionsForControlEvents:", &[VALUE_CHANGED])?;
    }
    Ok(())
}

/// Draws the track, the end images and the thumb.
pub(crate) fn slider_ops(
    obj: Id,
    rect: Rect,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    let local = Rect::new(0.0, 0.0, rect.width, rect.height);
    let at = |r: Rect| Rect::new(rect.x + r.x, rect.y + r.y, r.width, r.height);
    for (key, r) in [
        ("minimumValueImage", min_image_rect(obj, local)),
        ("maximumValueImage", max_image_rect(obj, local)),
    ] {
        let img = props::get(obj, key);
        if img != 0 && r.width > 0.0 {
            ops.extend(super::image::image_ops(img, at(r)).into_iter().map(|op| {
                op.placed(
                    &crate::graphics::Placement::translate(0.0, 0.0),
                    alpha,
                    clip,
                )
            }));
        }
    }
    let track = at(track_rect(obj, local));
    let thumb = at(thumb_rect(obj, track_rect(obj, local), value(obj)));
    let r = track.height / 2.0;
    let max_color = super::style::color_value(props::get(obj, "maximumTrackTintColor"))
        .unwrap_or(Color::rgba(0.902, 0.902, 0.902, 1.0));
    let min_color = super::style::color_value(props::get(obj, "minimumTrackTintColor"))
        .unwrap_or_else(|| {
            if props::get(obj, "tintColor") != 0 {
                super::image::view_tint(obj)
            } else {
                Color::rgba(0.0, 136.0 / 255.0, 1.0, 1.0)
            }
        });
    ops.push(DrawOp::Path {
        path: rounded_rect(track, [r; 4]),
        color: max_color.with_alpha_scaled(alpha),
        stroke: None,
        clip,
    });
    let filled = Rect::new(
        track.x,
        track.y,
        (thumb.x + thumb.width / 2.0 - track.x).clamp(0.0, track.width),
        track.height,
    );
    if filled.width > 0.0 {
        ops.push(DrawOp::Path {
            path: rounded_rect(filled, [r.min(filled.width / 2.0); 4]),
            color: min_color.with_alpha_scaled(alpha),
            stroke: None,
            clip,
        });
    }
    let image = props::get(obj, "_thumbImage");
    if image != 0 {
        let s = image_size(image);
        let r = Rect::new(
            thumb.x + (thumb.width - s.width) / 2.0,
            thumb.y + (thumb.height - s.height) / 2.0,
            s.width,
            s.height,
        );
        ops.extend(super::image::image_ops(image, r).into_iter().map(|op| {
            op.placed(
                &crate::graphics::Placement::translate(0.0, 0.0),
                alpha,
                clip,
            )
        }));
        return;
    }
    let thumb_color = super::style::color_value(props::get(obj, "thumbTintColor"))
        .unwrap_or(Color::rgba(1.0, 1.0, 1.0, 1.0));
    let tr = thumb.height / 2.0;
    ops.push(DrawOp::Shadow {
        path: rounded_rect(
            Rect::new(thumb.x, thumb.y + 2.0, thumb.width, thumb.height),
            [tr; 4],
        ),
        color: Color::rgba(0.0, 0.0, 0.0, 0.12 * alpha),
        blur: 6.0,
        clip,
    });
    ops.push(DrawOp::Path {
        path: rounded_rect(thumb, [tr; 4]),
        color: thumb_color.with_alpha_scaled(alpha),
        stroke: None,
        clip,
    });
}

pub(crate) fn setup() {
    use objc::{add_method as im, define_class};
    let control = objc::class_named("UIControl").expect("UIControl first");
    let cls = define_class("UISlider", Some(control), true);
    props::floats(
        cls,
        &[("value", 0.0), ("minimumValue", 0.0), ("maximumValue", 1.0)],
    );
    props::scalars(cls, &[("isContinuous", 1)]);
    props::objects(
        cls,
        &[
            "minimumValueImage",
            "maximumValueImage",
            "minimumTrackTintColor",
            "maximumTrackTintColor",
            "thumbTintColor",
            "_thumbImage",
            "_minimumTrackImage",
            "_maximumTrackImage",
        ],
    );
    /// Per-state images are kept for the normal state, which is what
    /// draws until a slider is touched.
    fn state_image(m: &mut dyn Machine, key: &str) -> Result<()> {
        let (obj, img, state) = (m.x(0), m.x(2), m.x(3));
        if state == 0 {
            props::set_object(m, obj, key, img)?;
            view::view(obj, |d| d.needs_display = true);
        }
        Ok(())
    }
    for (sel, f) in [
        (
            "initWithFrame:",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                let frame = [m.d(0), m.d(1), m.d(2), m.d(3)];
                let control = objc::class_named("UIControl").unwrap_or(0);
                let obj = objc::send_super(m, obj, control, "initWithFrame:", &[], &frame)?;
                ret(m, obj)
            }) as HostFn,
        ),
        // `UISlider()` is 100 x 34 in the Simulator.
        ("init", |m| {
            let obj = m.x(0);
            let obj = objc::send_f(m, obj, "initWithFrame:", &[], &[0.0, 0.0, 100.0, HEIGHT])?;
            ret(m, obj)
        }),
        ("setValue:", |m| {
            let (obj, v) = (m.x(0), props::float_bits(m.d(0)));
            set_value(obj, v);
            Ok(())
        }),
        ("setValue:animated:", |m| {
            let (obj, v) = (m.x(0), props::float_bits(m.d(0)));
            set_value(obj, v);
            Ok(())
        }),
        ("setMinimumValue:", |m| {
            let (obj, v) = (m.x(0), props::float_bits(m.d(0)));
            props::set_raw(obj, "minimumValue", ((v as f32) as f64).to_bits());
            if props::get_f64(obj, "maximumValue") < v {
                props::set_raw(obj, "maximumValue", ((v as f32) as f64).to_bits());
            }
            set_value(obj, value(obj));
            Ok(())
        }),
        ("setMaximumValue:", |m| {
            let (obj, v) = (m.x(0), props::float_bits(m.d(0)));
            props::set_raw(obj, "maximumValue", ((v as f32) as f64).to_bits());
            if props::get_f64(obj, "minimumValue") > v {
                props::set_raw(obj, "minimumValue", ((v as f32) as f64).to_bits());
            }
            set_value(obj, value(obj));
            Ok(())
        }),
        ("setContinuous:", |m| {
            let v = bool_arg(m, 2) as u64;
            props::set_raw(m.x(0), "isContinuous", v);
            Ok(())
        }),
        ("intrinsicContentSize", |m| {
            ret_size(
                m,
                Size {
                    width: -1.0,
                    height: HEIGHT,
                },
            )
        }),
        ("sizeThatFits:", |m| {
            let w = m.d(0);
            ret_size(
                m,
                Size {
                    width: w,
                    height: HEIGHT,
                },
            )
        }),
        ("setThumbImage:forState:", |m| state_image(m, "_thumbImage")),
        ("setMinimumTrackImage:forState:", |m| {
            state_image(m, "_minimumTrackImage")
        }),
        ("setMaximumTrackImage:forState:", |m| {
            state_image(m, "_maximumTrackImage")
        }),
        ("thumbImageForState:", |m| {
            let v = props::get(m.x(0), "_thumbImage");
            ret(m, v)
        }),
        ("currentThumbImage", |m| {
            let v = props::get(m.x(0), "_thumbImage");
            ret(m, v)
        }),
        ("minimumTrackImageForState:", |m| {
            let v = props::get(m.x(0), "_minimumTrackImage");
            ret(m, v)
        }),
        ("currentMinimumTrackImage", |m| {
            let v = props::get(m.x(0), "_minimumTrackImage");
            ret(m, v)
        }),
        ("maximumTrackImageForState:", |m| {
            let v = props::get(m.x(0), "_maximumTrackImage");
            ret(m, v)
        }),
        ("currentMaximumTrackImage", |m| {
            let v = props::get(m.x(0), "_maximumTrackImage");
            ret(m, v)
        }),
        ("setMinimumValueImage:", |m| {
            let (obj, img) = (m.x(0), m.x(2));
            props::set_object(m, obj, "minimumValueImage", img)?;
            view::view(obj, |d| d.needs_display = true);
            Ok(())
        }),
        ("setMaximumValueImage:", |m| {
            let (obj, img) = (m.x(0), m.x(2));
            props::set_object(m, obj, "maximumValueImage", img)?;
            view::view(obj, |d| d.needs_display = true);
            Ok(())
        }),
        ("trackRectForBounds:", |m| {
            let (obj, b) = (m.x(0), rect_arg(m, 0));
            ret_rect(m, track_rect(obj, b))
        }),
        ("thumbRectForBounds:trackRect:value:", |m| {
            let obj = m.x(0);
            let track = rect_arg(m, 4);
            let v = props::float_bits(m.d(8));
            ret_rect(m, thumb_rect(obj, track, v))
        }),
        ("minimumValueImageRectForBounds:", |m| {
            let (obj, b) = (m.x(0), rect_arg(m, 0));
            ret_rect(m, min_image_rect(obj, b))
        }),
        ("maximumValueImageRectForBounds:", |m| {
            let (obj, b) = (m.x(0), rect_arg(m, 0));
            ret_rect(m, max_image_rect(obj, b))
        }),
    ] {
        im(cls, sel, f);
    }
}
