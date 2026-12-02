//! UIKit drawing: the `UIGraphics` context stack and image contexts,
//! `UIGraphicsImageRenderer`, `UIBezierPath`, and the drawing methods on
//! `UIColor` and `UIImage`.

use std::f64::consts::PI;

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, point_arg, rect_arg, ret, ret_bool, ret_f, ret_point, ret_rect, size_arg};
use crate::coregraphics::context::{self as cgx, ContextData};
use crate::coregraphics::path::{self as cgpath, Affine, PathData};
use crate::foundation::{self, props};
use crate::graphics::{Point, Rect, Size};
use crate::objc::{self, Class, Id, Payload};

fn device_scale() -> f64 {
    crate::env::device().scale
}

/// Runs `f` on the current context's state, if there is one.
fn on_current(f: impl FnOnce(&mut ContextData)) {
    cgx::with(cgx::current(), f);
}

// ---- Image contexts ----------------------------------------------------------

crate::process_local! {
    /// The image contexts begun with `UIGraphicsBeginImageContext`, as
    /// `(context, size, scale)`, innermost last.
    static IMAGE_CONTEXTS: std::sync::Mutex<Vec<(Id, Size, f64)>> = const { std::sync::Mutex::new(Vec::new()) };
}

fn begin_image_context(m: &mut dyn Machine, size: Size, scale: f64) -> Result<()> {
    let scale = if scale > 0.0 { scale } else { device_scale() };
    let ctx = cgx::new_recording(size, scale);
    cgx::push(ctx);
    IMAGE_CONTEXTS.with(|s| s.lock().unwrap().push((ctx, size, scale)));
    objc::release(m, ctx)
}

/// A vector image of what `ctx` has drawn so far, autoreleased.
fn snapshot(ctx: Id, size: Size, scale: f64) -> Id {
    let ops = cgx::with(ctx, |d| d.ops.clone()).unwrap_or_default();
    objc::autorelease(super::image::new_vector_image(size, scale, ops))
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_UIGraphicsGetCurrentContext", |m| ret(m, cgx::current())),
        ("_UIGraphicsPushContext", |m| {
            cgx::push(m.x(0));
            Ok(())
        }),
        ("_UIGraphicsPopContext", cgx::pop),
        ("_UIGraphicsBeginImageContext", |m| {
            let s = size_arg(m, 0);
            begin_image_context(m, s, 1.0)
        }),
        ("_UIGraphicsBeginImageContextWithOptions", |m| {
            let (s, scale) = (size_arg(m, 0), m.d(2));
            begin_image_context(m, s, scale)
        }),
        ("_UIGraphicsGetImageFromCurrentImageContext", |m| {
            let top = IMAGE_CONTEXTS.with(|s| s.lock().unwrap().last().copied());
            match top {
                Some((ctx, size, scale)) if ctx == cgx::current() => {
                    ret(m, snapshot(ctx, size, scale))
                }
                _ => ret(m, 0),
            }
        }),
        ("_UIGraphicsEndImageContext", |m| {
            let top = IMAGE_CONTEXTS.with(|s| s.lock().unwrap().pop());
            if top.is_some() {
                cgx::pop(m)?;
            }
            Ok(())
        }),
        ("_UIRectFill", |m| {
            let r = rect_arg(m, 0);
            on_current(|d| {
                let c = d.fill();
                d.fill_rect_with(r, c)
            });
            Ok(())
        }),
        ("_UIRectFillUsingBlendMode", |m| {
            let r = rect_arg(m, 0);
            on_current(|d| {
                let c = d.fill();
                d.fill_rect_with(r, c)
            });
            Ok(())
        }),
        ("_UIRectFrame", |m| {
            // A one-point frame inside the rectangle.
            let r = rect_arg(m, 0).standardized();
            on_current(|d| {
                let mut p = PathData::default();
                p.add_rect(
                    &Affine::IDENTITY,
                    Rect::new(r.x + 0.5, r.y + 0.5, r.width - 1.0, r.height - 1.0),
                );
                d.stroke_user(&p, 1.0)
            });
            Ok(())
        }),
        ("_UIRectClip", |m| {
            let r = rect_arg(m, 0);
            on_current(|d| d.clip_rect(r));
            Ok(())
        }),
    ]
}

// ---- UIGraphicsImageRenderer ---------------------------------------------------

fn new_format(m: &mut dyn Machine, cls: Class) -> Result<Id> {
    let obj = objc::send(m, cls, "new", &[])?;
    props::set_raw(obj, "scale", device_scale().to_bits());
    Ok(obj)
}

/// `-initWithBounds:format:` and friends: stores the bounds and a format.
fn init_renderer(m: &mut dyn Machine, obj: Id, bounds: Rect, format: Id) -> Result<()> {
    let format = if format == 0 {
        let cls = objc::class_named("UIGraphicsImageRendererFormat").unwrap_or(0);
        objc::autorelease(new_format(m, cls)?)
    } else {
        format
    };
    for (k, v) in [
        ("_bx", bounds.x),
        ("_by", bounds.y),
        ("_bw", bounds.width),
        ("_bh", bounds.height),
    ] {
        props::set_raw(obj, k, v.to_bits());
    }
    props::set_object(m, obj, "format", format)?;
    ret(m, obj)
}

fn renderer_bounds(obj: Id) -> Rect {
    Rect::new(
        props::get_f64(obj, "_bx"),
        props::get_f64(obj, "_by"),
        props::get_f64(obj, "_bw"),
        props::get_f64(obj, "_bh"),
    )
}

fn renderer_scale(obj: Id) -> f64 {
    let format = props::get(obj, "format");
    let s = props::get_f64(format, "scale");
    if s > 0.0 {
        s
    } else {
        device_scale()
    }
}

/// `-imageWithActions:`: runs the block with a renderer context and returns
/// what it drew.
fn image_with_actions(m: &mut dyn Machine) -> Result<()> {
    let (obj, block) = (m.x(0), m.x(2));
    let b = renderer_bounds(obj);
    let size = Size {
        width: b.width,
        height: b.height,
    };
    let scale = renderer_scale(obj);
    let ctx = cgx::new_recording(size, scale);
    if b.x != 0.0 || b.y != 0.0 {
        cgx::translate(ctx, -b.x, -b.y);
    }
    let cls = objc::class_named("UIGraphicsImageRendererContext").unwrap_or(0);
    let rc = objc::send(m, cls, "new", &[])?;
    props::set_raw(rc, "_ctx", ctx);
    props::set_raw(rc, "_w", size.width.to_bits());
    props::set_raw(rc, "_h", size.height.to_bits());
    props::set_raw(rc, "_scale", scale.to_bits());
    props::set_object(m, rc, "format", props::get(obj, "format"))?;
    cgx::push(ctx);
    let r = if block != 0 {
        crate::blocks::invoke(m, block, &[rc])
    } else {
        Ok(())
    };
    cgx::pop(m)?;
    let ops = cgx::take_ops(ctx);
    objc::release(m, rc)?;
    objc::release(m, ctx)?;
    r?;
    let img = super::image::new_vector_image(size, scale, ops);
    ret(m, objc::autorelease(img))
}

fn renderer_ctx(obj: Id) -> Id {
    props::get(obj, "_ctx")
}

fn setup_renderer(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let format_base = define_class("UIGraphicsRendererFormat", Some(nsobject), true);
    let format = define_class("UIGraphicsImageRendererFormat", Some(format_base), true);
    props::doubles(format, &[("scale", 0.0)]);
    props::scalars(
        format,
        &[
            ("opaque", 0),
            ("prefersExtendedRange", 0),
            ("preferredRange", 2),
        ],
    );
    im(format, "setOpaque:", |m| {
        props::set_raw(m.x(0), "opaque", bool_arg(m, 2) as u64);
        Ok(())
    });
    im(format, "isOpaque", |m| {
        let v = props::get(m.x(0), "opaque");
        ret(m, v)
    });
    for sel in [
        "defaultFormat",
        "preferredFormat",
        "formatForTraitCollection:",
    ] {
        cm(format_base, sel, |m| {
            let cls = m.x(0);
            let obj = new_format(m, cls)?;
            ret(m, objc::autorelease(obj))
        });
    }
    im(format, "copyWithZone:", |m| {
        let obj = m.x(0);
        let copy = objc::create_instance(objc::isa(obj));
        props::copy_all(obj, copy);
        ret(m, copy)
    });

    let base = define_class("UIGraphicsRenderer", Some(nsobject), true);
    let renderer = define_class("UIGraphicsImageRenderer", Some(base), true);
    props::objects(base, &["format"]);
    im(renderer, "initWithSize:", |m| {
        let (obj, s) = (m.x(0), size_arg(m, 0));
        init_renderer(m, obj, Rect::new(0.0, 0.0, s.width, s.height), 0)
    });
    im(renderer, "initWithSize:format:", |m| {
        let (obj, s, f) = (m.x(0), size_arg(m, 0), m.x(2));
        init_renderer(m, obj, Rect::new(0.0, 0.0, s.width, s.height), f)
    });
    im(renderer, "initWithBounds:", |m| {
        let (obj, r) = (m.x(0), rect_arg(m, 0));
        init_renderer(m, obj, r, 0)
    });
    im(renderer, "initWithBounds:format:", |m| {
        let (obj, r, f) = (m.x(0), rect_arg(m, 0), m.x(2));
        init_renderer(m, obj, r, f)
    });
    im(renderer, "imageWithActions:", image_with_actions);
    im(renderer, "allowsImageOutput", |m| ret(m, 1));

    let rc_base = define_class("UIGraphicsRendererContext", Some(nsobject), true);
    let rc = define_class("UIGraphicsImageRendererContext", Some(rc_base), true);
    props::objects(rc_base, &["format"]);
    im(rc_base, "CGContext", |m| {
        let c = renderer_ctx(m.x(0));
        ret(m, c)
    });
    im(rc, "currentImage", |m| {
        let obj = m.x(0);
        let size = Size {
            width: props::get_f64(obj, "_w"),
            height: props::get_f64(obj, "_h"),
        };
        ret(
            m,
            snapshot(renderer_ctx(obj), size, props::get_f64(obj, "_scale")),
        )
    });
    for sel in ["fillRect:", "fillRect:blendMode:"] {
        im(rc_base, sel, |m| {
            let r = rect_arg(m, 0);
            cgx::with(renderer_ctx(m.x(0)), |d| {
                let c = d.fill();
                d.fill_rect_with(r, c)
            });
            Ok(())
        });
    }
    for sel in ["strokeRect:", "strokeRect:blendMode:"] {
        im(rc_base, sel, |m| {
            let r = rect_arg(m, 0);
            cgx::with(renderer_ctx(m.x(0)), |d| {
                let mut p = PathData::default();
                p.add_rect(&Affine::IDENTITY, r.standardized());
                d.stroke_user(&p, 1.0)
            });
            Ok(())
        });
    }
    im(rc_base, "clipToRect:", |m| {
        let r = rect_arg(m, 0);
        cgx::with(renderer_ctx(m.x(0)), |d| d.clip_rect(r));
        Ok(())
    });
}

// ---- UIBezierPath ---------------------------------------------------------------

#[derive(Clone)]
pub struct BezierData {
    pub path: PathData,
    pub line_width: f64,
    pub even_odd: bool,
    pub line_cap: u64,
    pub line_join: u64,
    pub miter_limit: f64,
    pub flatness: f64,
    /// The `CGPath` handed out by `-CGPath`, retained; made again after
    /// each change.
    cg: Id,
}

impl Default for BezierData {
    fn default() -> Self {
        BezierData {
            path: PathData::default(),
            line_width: 1.0,
            even_odd: false,
            line_cap: 0,
            line_join: 0,
            miter_limit: 10.0,
            flatness: 0.6,
            cg: 0,
        }
    }
}

impl Payload for BezierData {
    fn references(&self) -> Vec<Id> {
        if self.cg != 0 {
            vec![self.cg]
        } else {
            Vec::new()
        }
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn bezier<R>(obj: Id, f: impl FnOnce(&mut BezierData) -> R) -> R {
    objc::payload(obj, f)
}

/// Changes the path, dropping the cached `CGPath`.
fn edit_path(m: &mut dyn Machine, obj: Id, f: impl FnOnce(&mut PathData)) -> Result<()> {
    let old = bezier(obj, |b| {
        f(&mut b.path);
        std::mem::take(&mut b.cg)
    });
    if old != 0 {
        objc::release(m, old)?;
    }
    Ok(())
}

/// `+bezierPath...` constructors: a new autoreleased path built by `f`.
fn make(m: &mut dyn Machine, f: impl FnOnce(&mut PathData, &dyn Machine)) -> Result<()> {
    let cls = m.x(0);
    let obj = objc::send(m, cls, "new", &[])?;
    let mut p = PathData::default();
    f(&mut p, m);
    bezier(obj, |b| b.path = p);
    ret(m, objc::autorelease(obj))
}

/// `UIRectCorner` radii as top-left, top-right, bottom-right, bottom-left.
fn corner_path(p: &mut PathData, r: Rect, corners: u64, radius: Size) {
    let r = r.standardized();
    let rx = radius.width.clamp(0.0, r.width / 2.0);
    let ry = radius.height.clamp(0.0, r.height / 2.0);
    let on = |bit: u64| corners & bit != 0;
    let radii = [on(1), on(2), on(8), on(4)];
    let t = Affine::IDENTITY;
    let pt = |x, y| Point { x, y };
    let (x0, y0, x1, y1) = (r.x, r.y, r.max_x(), r.max_y());
    let corner = |p: &mut PathData, round: bool, cx: f64, cy: f64, a0: f64, at: Point| {
        if round && rx > 0.0 && ry > 0.0 {
            let e = Affine([rx, 0.0, 0.0, ry, cx, cy]);
            p.arc(&e, Point::default(), 1.0, a0, a0 + PI / 2.0, false);
        } else {
            p.line_to(at);
        }
    };
    p.move_to(pt(if radii[0] { x0 + rx } else { x0 }, y0));
    corner(p, radii[1], x1 - rx, y0 + ry, -PI / 2.0, pt(x1, y0));
    corner(p, radii[2], x1 - rx, y1 - ry, 0.0, pt(x1, y1));
    corner(p, radii[3], x0 + rx, y1 - ry, PI / 2.0, pt(x0, y1));
    corner(p, radii[0], x0 + rx, y0 + ry, PI, pt(x0, y0));
    p.close();
    let _ = t;
}

fn path_of(obj: Id) -> PathData {
    objc::try_payload(obj, |b: &mut BezierData| b.path.clone()).unwrap_or_default()
}

fn setup_bezier(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("UIBezierPath", Some(nsobject), true);
    for (sel, f) in [
        (
            "bezierPath",
            (|m: &mut dyn Machine| make(m, |_, _| {})) as HostFn,
        ),
        ("bezierPathWithRect:", |m| {
            make(m, |p, m| {
                p.add_rect(&Affine::IDENTITY, rect_arg(m, 0).standardized())
            })
        }),
        ("bezierPathWithOvalInRect:", |m| {
            make(m, |p, m| {
                p.add_ellipse(&Affine::IDENTITY, rect_arg(m, 0).standardized())
            })
        }),
        ("bezierPathWithRoundedRect:cornerRadius:", |m| {
            make(m, |p, m| {
                let r = m.d(4);
                corner_path(
                    p,
                    rect_arg(m, 0),
                    0xf,
                    Size {
                        width: r,
                        height: r,
                    },
                )
            })
        }),
        (
            "bezierPathWithRoundedRect:byRoundingCorners:cornerRadii:",
            |m| {
                make(m, |p, m| {
                    corner_path(p, rect_arg(m, 0), m.x(2), size_arg(m, 4))
                })
            },
        ),
        (
            "bezierPathWithArcCenter:radius:startAngle:endAngle:clockwise:",
            |m| {
                make(m, |p, m| {
                    // UIKit's `clockwise` is in its own y-down space, the
                    // opposite of Core Graphics' flag.
                    p.arc(
                        &Affine::IDENTITY,
                        point_arg(m, 0),
                        m.d(2),
                        m.d(3),
                        m.d(4),
                        !bool_arg(m, 2),
                    )
                })
            },
        ),
        ("bezierPathWithCGPath:", |m| {
            let d = cgpath::data(m.x(2));
            make(m, move |p, _| *p = d)
        }),
    ] {
        cm(cls, sel, f);
    }
    for (sel, f) in [
        (
            "moveToPoint:",
            (|m: &mut dyn Machine| {
                let (obj, q) = (m.x(0), point_arg(m, 0));
                edit_path(m, obj, |p| p.move_to(q))
            }) as HostFn,
        ),
        ("addLineToPoint:", |m| {
            let (obj, q) = (m.x(0), point_arg(m, 0));
            edit_path(m, obj, |p| p.line_to(q))
        }),
        ("addCurveToPoint:controlPoint1:controlPoint2:", |m| {
            let (obj, e, a, b) = (m.x(0), point_arg(m, 0), point_arg(m, 2), point_arg(m, 4));
            edit_path(m, obj, |p| p.cubic_to(a, b, e))
        }),
        ("addQuadCurveToPoint:controlPoint:", |m| {
            let (obj, e, a) = (m.x(0), point_arg(m, 0), point_arg(m, 2));
            edit_path(m, obj, |p| p.quad_to(a, e))
        }),
        (
            "addArcWithCenter:radius:startAngle:endAngle:clockwise:",
            |m| {
                let (obj, c, r, a0, a1, cw) = (
                    m.x(0),
                    point_arg(m, 0),
                    m.d(2),
                    m.d(3),
                    m.d(4),
                    bool_arg(m, 2),
                );
                edit_path(m, obj, |p| p.arc(&Affine::IDENTITY, c, r, a0, a1, !cw))
            },
        ),
        ("closePath", |m| {
            let obj = m.x(0);
            edit_path(m, obj, |p| p.close())
        }),
        ("removeAllPoints", |m| {
            let obj = m.x(0);
            edit_path(m, obj, |p| *p = PathData::default())
        }),
        ("appendPath:", |m| {
            let (obj, other) = (m.x(0), path_of(m.x(2)));
            edit_path(m, obj, |p| {
                p.els.extend(other.els);
                p.start = other.start.or(p.start);
                p.current = other.current.or(p.current);
            })
        }),
        ("applyTransform:", |m| {
            let (obj, t) = (m.x(0), Affine::at(m.x(2)));
            edit_path(m, obj, |p| *p = cgpath::transformed(p, &t))
        }),
        ("bezierPathByReversingPath", |m| {
            // The same outline; fills and strokes don't depend on direction
            // under the non-zero rule for simple shapes.
            let d = path_of(m.x(0));
            let cls = objc::isa(m.x(0));
            let obj = objc::send(m, cls, "new", &[])?;
            bezier(obj, |b| b.path = d);
            ret(m, objc::autorelease(obj))
        }),
        ("CGPath", |m| {
            let obj = m.x(0);
            let cached = bezier(obj, |b| b.cg);
            if cached != 0 {
                return ret(m, cached);
            }
            let cg = cgpath::new(path_of(obj));
            bezier(obj, |b| b.cg = cg);
            ret(m, cg)
        }),
        ("setCGPath:", |m| {
            let (obj, d) = (m.x(0), cgpath::data(m.x(2)));
            edit_path(m, obj, |p| *p = d)
        }),
        ("bounds", |m| {
            let p = path_of(m.x(0));
            let r = if p.els.is_empty() {
                Rect::default()
            } else {
                p.bounds(true)
            };
            ret_rect(m, r)
        }),
        ("isEmpty", |m| {
            let v = path_of(m.x(0)).els.is_empty();
            ret_bool(m, v)
        }),
        ("currentPoint", |m| {
            let p = path_of(m.x(0)).current.unwrap_or_default();
            ret_point(m, p)
        }),
        ("containsPoint:", |m| {
            let (obj, q) = (m.x(0), point_arg(m, 0));
            let eo = bezier(obj, |b| b.even_odd);
            let v = path_of(obj).contains(q, eo);
            ret_bool(m, v)
        }),
        ("lineWidth", |m| {
            let v = bezier(m.x(0), |b| b.line_width);
            ret_f(m, v)
        }),
        ("setLineWidth:", |m| {
            let v = m.d(0);
            bezier(m.x(0), |b| b.line_width = v);
            Ok(())
        }),
        ("usesEvenOddFillRule", |m| {
            let v = bezier(m.x(0), |b| b.even_odd);
            ret_bool(m, v)
        }),
        ("setUsesEvenOddFillRule:", |m| {
            let v = bool_arg(m, 2);
            bezier(m.x(0), |b| b.even_odd = v);
            Ok(())
        }),
        ("lineCapStyle", |m| {
            let v = bezier(m.x(0), |b| b.line_cap);
            ret(m, v)
        }),
        ("setLineCapStyle:", |m| {
            let v = m.x(2);
            bezier(m.x(0), |b| b.line_cap = v);
            Ok(())
        }),
        ("lineJoinStyle", |m| {
            let v = bezier(m.x(0), |b| b.line_join);
            ret(m, v)
        }),
        ("setLineJoinStyle:", |m| {
            let v = m.x(2);
            bezier(m.x(0), |b| b.line_join = v);
            Ok(())
        }),
        ("miterLimit", |m| {
            let v = bezier(m.x(0), |b| b.miter_limit);
            ret_f(m, v)
        }),
        ("setMiterLimit:", |m| {
            let v = m.d(0);
            bezier(m.x(0), |b| b.miter_limit = v);
            Ok(())
        }),
        ("flatness", |m| {
            let v = bezier(m.x(0), |b| b.flatness);
            ret_f(m, v)
        }),
        ("setFlatness:", |m| {
            let v = m.d(0);
            bezier(m.x(0), |b| b.flatness = v);
            Ok(())
        }),
        ("setLineDash:count:phase:", |_| Ok(())),
        ("getLineDash:count:phase:", |m| {
            let count = m.x(3);
            if count != 0 {
                // SAFETY: an `NSInteger *`.
                unsafe { crate::mem::write(count, 0u64) };
            }
            Ok(())
        }),
        ("fill", |m| {
            let p = path_of(m.x(0));
            on_current(|d| d.fill_user(&p));
            Ok(())
        }),
        ("fillWithBlendMode:alpha:", |m| {
            let p = path_of(m.x(0));
            on_current(|d| d.fill_user(&p));
            Ok(())
        }),
        ("stroke", |m| {
            let obj = m.x(0);
            let (p, w) = (path_of(obj), bezier(obj, |b| b.line_width));
            on_current(|d| d.stroke_user(&p, w));
            Ok(())
        }),
        ("strokeWithBlendMode:alpha:", |m| {
            let obj = m.x(0);
            let (p, w) = (path_of(obj), bezier(obj, |b| b.line_width));
            on_current(|d| d.stroke_user(&p, w));
            Ok(())
        }),
        ("addClip", |m| {
            let p = path_of(m.x(0));
            on_current(|d| d.clip_user(&p));
            Ok(())
        }),
        ("copyWithZone:", |m| {
            let obj = m.x(0);
            let d = bezier(obj, |b| BezierData { cg: 0, ..b.clone() });
            let copy = objc::create_instance(objc::isa(obj));
            bezier(copy, |b| *b = d);
            ret(m, copy)
        }),
    ] {
        im(cls, sel, f);
    }
}

// ---- UIColor and UIImage drawing ------------------------------------------------

fn setup_color_drawing() {
    let Some(color) = objc::class_named("UIColor") else {
        return;
    };
    for (sel, f) in [
        (
            "set",
            (|m: &mut dyn Machine| {
                let c = super::style::any_color_value(m.x(0)).unwrap_or_default();
                on_current(|d| {
                    d.set_fill(c);
                    d.set_stroke(c);
                });
                Ok(())
            }) as HostFn,
        ),
        ("setFill", |m| {
            let c = super::style::any_color_value(m.x(0)).unwrap_or_default();
            on_current(|d| d.set_fill(c));
            Ok(())
        }),
        ("setStroke", |m| {
            let c = super::style::any_color_value(m.x(0)).unwrap_or_default();
            on_current(|d| d.set_stroke(c));
            Ok(())
        }),
    ] {
        objc::add_method(color, sel, f);
    }
}

fn draw_image_in(img: Id, r: Rect) {
    cgx::draw_image(cgx::current(), r, img);
}

fn setup_image_drawing() {
    let Some(image) = objc::class_named("UIImage") else {
        return;
    };
    for (sel, f) in [
        (
            "drawInRect:",
            (|m: &mut dyn Machine| {
                draw_image_in(m.x(0), rect_arg(m, 0));
                Ok(())
            }) as HostFn,
        ),
        ("drawInRect:blendMode:alpha:", |m| {
            draw_image_in(m.x(0), rect_arg(m, 0));
            Ok(())
        }),
        ("drawAtPoint:", |m| {
            let (img, p) = (m.x(0), point_arg(m, 0));
            let s = super::image::image_size(img);
            draw_image_in(img, Rect::new(p.x, p.y, s.width, s.height));
            Ok(())
        }),
        ("drawAtPoint:blendMode:alpha:", |m| {
            let (img, p) = (m.x(0), point_arg(m, 0));
            let s = super::image::image_size(img);
            draw_image_in(img, Rect::new(p.x, p.y, s.width, s.height));
            Ok(())
        }),
    ] {
        objc::add_method(image, sel, f);
    }
}

pub(crate) fn setup() {
    let nsobject = foundation::nsobject();
    setup_renderer(nsobject);
    setup_bezier(nsobject);
    setup_color_drawing();
    setup_image_drawing();
}
