//! `UIImage` and `UIImageView`.

use std::sync::Arc;

use cerise_abi::{HostFn, Machine, Result};

use super::view::{self, set_frame};
use super::{ret, ret_f, ret_size, store_strong};
use crate::assets;
use crate::env;
use crate::foundation;
use crate::graphics::{Bitmap, DrawOp, Rect, Size};
use crate::objc::{self, Class, Id, Payload};

#[derive(Default)]
pub struct ImageData {
    pub bitmap: Option<Arc<Bitmap>>,
    pub scale: f64,
    /// The name the image was loaded by, for automation.
    pub name: Option<String>,
}

impl Payload for ImageData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

crate::process_local! {
    static CLASS: crate::process::Cell<Option<Class>> = const { crate::process::Cell::new(None) };
}

fn image_class() -> Class {
    CLASS.with(|c| c.get()).expect("UIKit not set up")
}

/// The size of a `UIImage` in points.
pub fn image_size(obj: Id) -> Size {
    objc::try_payload(obj, |d: &mut ImageData| match &d.bitmap {
        Some(b) if d.scale > 0.0 => Size {
            width: b.width as f64 / d.scale,
            height: b.height as f64 / d.scale,
        },
        _ => Size::default(),
    })
    .unwrap_or_default()
}

pub fn image_name(obj: Id) -> Option<String> {
    objc::try_payload(obj, |d: &mut ImageData| d.name.clone()).flatten()
}

fn image_bitmap(obj: Id) -> Option<Arc<Bitmap>> {
    objc::try_payload(obj, |d: &mut ImageData| d.bitmap.clone()).flatten()
}

fn image_named(m: &mut dyn Machine) -> Result<()> {
    let name = foundation::string_value(m.x(2)).unwrap_or_default();
    let Some((bitmap, scale)) = assets::image(&name, env::device().scale) else {
        return ret(m, 0);
    };
    let obj = objc::create_instance(image_class());
    objc::payload(obj, |d: &mut ImageData| {
        *d = ImageData {
            bitmap: Some(bitmap),
            scale,
            name: Some(name),
        }
    });
    ret(m, objc::autorelease(obj))
}

fn image_size_imp(m: &mut dyn Machine) -> Result<()> {
    let s = image_size(m.x(0));
    ret_size(m, s)
}

fn image_scale(m: &mut dyn Machine) -> Result<()> {
    let s = objc::try_payload(m.x(0), |d: &mut ImageData| d.scale).unwrap_or(1.0);
    ret_f(m, s)
}

fn retain_self(m: &mut dyn Machine) -> Result<()> {
    let v = objc::retain(m.x(0));
    ret(m, v)
}

// ---- UIImageView -----------------------------------------------------------

fn image_view_image(m: &mut dyn Machine) -> Result<()> {
    let img = view::view(m.x(0), |v| v.image.unwrap_or(0));
    ret(m, img)
}

fn image_view_set_image(m: &mut dyn Machine) -> Result<()> {
    let (obj, img) = (m.x(0), m.x(2));
    let old = view::view(obj, |v| store_strong(v.image.get_or_insert(0), img));
    objc::release(m, old)
}

fn image_view_init_with_image(m: &mut dyn Machine) -> Result<()> {
    let (obj, img) = (m.x(0), m.x(2));
    let size = image_size(img);
    let obj = objc::send_f(
        m,
        obj,
        "initWithFrame:",
        &[],
        &[0.0, 0.0, size.width, size.height],
    )?;
    if obj != 0 {
        objc::send(m, obj, "setImage:", &[img])?;
    }
    ret(m, obj)
}

fn image_view_size_that_fits(m: &mut dyn Machine) -> Result<()> {
    let img = view::view(m.x(0), |v| v.image.unwrap_or(0));
    ret_size(m, image_size(img))
}

fn image_view_size_to_fit(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let f = view::view(obj, |v| v.frame);
    let s = image_size(view::view(obj, |v| v.image.unwrap_or(0)));
    set_frame(m, obj, Rect::new(f.x, f.y, s.width, s.height))
}

// UIViewContentMode
const SCALE_TO_FILL: i64 = 0;
const SCALE_ASPECT_FIT: i64 = 1;
const SCALE_ASPECT_FILL: i64 = 2;
const CENTER: i64 = 4;
const TOP: i64 = 5;
const BOTTOM: i64 = 6;
const LEFT: i64 = 7;
const RIGHT: i64 = 8;
const TOP_LEFT: i64 = 9;
const TOP_RIGHT: i64 = 10;
const BOTTOM_LEFT: i64 = 11;
const BOTTOM_RIGHT: i64 = 12;

/// Where an image of `size` points goes in `bounds` for a content mode.
pub fn place(mode: i64, bounds: Rect, size: Size) -> Rect {
    if size.width <= 0.0 || size.height <= 0.0 {
        return bounds;
    }
    let scaled = |k: f64| Size {
        width: size.width * k,
        height: size.height * k,
    };
    let s = match mode {
        SCALE_TO_FILL => return bounds,
        SCALE_ASPECT_FIT => scaled((bounds.width / size.width).min(bounds.height / size.height)),
        SCALE_ASPECT_FILL => scaled((bounds.width / size.width).max(bounds.height / size.height)),
        _ => size,
    };
    let (dx, dy) = (bounds.width - s.width, bounds.height - s.height);
    let (fx, fy) = match mode {
        TOP => (0.5, 0.0),
        BOTTOM => (0.5, 1.0),
        LEFT => (0.0, 0.5),
        RIGHT => (1.0, 0.5),
        TOP_LEFT => (0.0, 0.0),
        TOP_RIGHT => (1.0, 0.0),
        BOTTOM_LEFT => (0.0, 1.0),
        BOTTOM_RIGHT => (1.0, 1.0),
        // Aspect fit and fill, centre, and redraw.
        _ => (0.5, 0.5),
    };
    let _ = CENTER;
    Rect::new(bounds.x + dx * fx, bounds.y + dy * fy, s.width, s.height)
}

/// The drawing for an image view whose bounds are at `rect` on screen.
pub(crate) fn image_view_ops(
    obj: Id,
    rect: Rect,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    let (img, mode) = view::view(obj, |v| (v.image.unwrap_or(0), v.content_mode));
    let Some(bitmap) = image_bitmap(img) else {
        return;
    };
    ops.push(DrawOp::Image {
        rect: place(mode, rect, image_size(img)),
        bitmap,
        alpha,
        clip,
    });
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let nsobject = foundation::nsobject();
    let image = define_class("UIImage", Some(nsobject), true);
    cm(image, "imageNamed:", image_named);
    for (sel, f) in [
        ("size", image_size_imp as HostFn),
        ("scale", image_scale),
        ("copyWithZone:", retain_self),
    ] {
        im(image, sel, f);
    }
    CLASS.with(|c| c.set(Some(image)));

    let image_view = define_class("UIImageView", Some(view::view_class()), true);
    for (sel, f) in [
        ("initWithImage:", image_view_init_with_image as HostFn),
        ("image", image_view_image),
        ("setImage:", image_view_set_image),
        ("sizeThatFits:", image_view_size_that_fits),
        ("sizeToFit", image_view_size_to_fit),
    ] {
        im(image_view, sel, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const B: Rect = Rect::new(10.0, 20.0, 100.0, 50.0);
    const S: Size = Size {
        width: 20.0,
        height: 10.0,
    };

    #[test]
    fn content_modes_place_the_image() {
        assert_eq!(place(SCALE_TO_FILL, B, S), B);
        assert_eq!(
            place(SCALE_ASPECT_FIT, B, S),
            Rect::new(10.0, 20.0, 100.0, 50.0)
        );
        assert_eq!(
            place(
                SCALE_ASPECT_FIT,
                B,
                Size {
                    width: 10.0,
                    height: 10.0
                }
            ),
            Rect::new(35.0, 20.0, 50.0, 50.0)
        );
        assert_eq!(
            place(
                SCALE_ASPECT_FILL,
                B,
                Size {
                    width: 10.0,
                    height: 10.0
                }
            ),
            Rect::new(10.0, -5.0, 100.0, 100.0)
        );
        assert_eq!(place(CENTER, B, S), Rect::new(50.0, 40.0, 20.0, 10.0));
        assert_eq!(place(BOTTOM_RIGHT, B, S), Rect::new(90.0, 60.0, 20.0, 10.0));
    }
}
