//! MetalKit's `MTKView`: a view backed by a `CAMetalLayer` that asks its
//! delegate to draw each frame (`drawInMTKView:`), handing it the frame's
//! drawable and a render pass that clears to the view's clear colour.
//!
//! A timer on the main run loop drives the frames, at the display's 60
//! a second, unless the view is paused or draws only when asked
//! (`enableSetNeedsDisplay`). With `autoResizeDrawable` the drawable
//! follows the view's size in pixels, and the delegate hears of each
//! change (`mtkView:drawableSizeWillChange:`).

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use crate::foundation::{props, runloop};
use crate::objc::{self, Class, Id};

const LOAD_ACTION_CLEAR: u64 = 2;
const STORE_ACTION_STORE: u64 = 1;

fn layer(m: &mut dyn Machine, view: Id) -> Result<Id> {
    objc::send(m, view, "layer", &[])
}

fn uiview() -> Class {
    objc::class_named("UIView").unwrap_or(0)
}

/// Starts the view's frames.
fn start(m: &mut dyn Machine, view: Id) -> Result<()> {
    if view == 0 || props::get(view, "_mtkTimer") != 0 {
        return Ok(());
    }
    let timer = runloop::repeating_timer(
        runloop::main_loop(),
        runloop::COMMON_MODES,
        1.0 / 60.0,
        view,
        objc::sel("_cerise_mtkTick:"),
    )?;
    props::set_raw(view, "_mtkTimer", timer);
    // The CAMetalLayer, made now so the device set next has a home.
    layer(m, view).map(|_| ())
}

/// Forwards a getter to the layer.
fn layer_get(m: &mut dyn Machine, sel: &str) -> Result<()> {
    let view = m.x(0);
    let l = layer(m, view)?;
    let v = objc::send(m, l, sel, &[])?;
    ret(m, v)
}

/// Forwards a one-argument setter to the layer.
fn layer_set(m: &mut dyn Machine, sel: &str) -> Result<()> {
    let (view, v) = (m.x(0), m.x(2));
    let l = layer(m, view)?;
    objc::send(m, l, sel, &[v])?;
    Ok(())
}

fn drawable_size(m: &mut dyn Machine, view: Id) -> Result<(f64, f64)> {
    let l = layer(m, view)?;
    objc::send(m, l, "drawableSize", &[])?;
    Ok((m.d(0), m.d(1)))
}

/// The view's size in pixels.
fn pixel_size(m: &mut dyn Machine, view: Id) -> Result<(f64, f64)> {
    objc::send(m, view, "bounds", &[])?;
    let (w, h) = (m.d(2), m.d(3));
    objc::send(m, view, "contentScaleFactor", &[])?;
    let scale = m.d(0);
    let scale = if scale > 0.0 { scale } else { 1.0 };
    Ok(((w * scale).round(), (h * scale).round()))
}

fn delegate_responds(delegate: Id, sel: &str) -> bool {
    delegate != 0 && objc::lookup(objc::isa(delegate), objc::sel(sel)).is_some()
}

/// Lets go of the frame's drawable and render pass.
fn end_frame(m: &mut dyn Machine, view: Id) -> Result<()> {
    for key in ["_mtkDrawable", "_mtkPass"] {
        let v = props::get(view, key);
        props::set_raw(view, key, 0);
        if v != 0 {
            objc::release(m, v)?;
        }
    }
    Ok(())
}

/// Keeps the drawable the view's size, telling the delegate.
fn resize(m: &mut dyn Machine, view: Id) -> Result<()> {
    if props::get(view, "autoResizeDrawable") == 0 {
        return Ok(());
    }
    let (w, h) = pixel_size(m, view)?;
    if w <= 0.0 || h <= 0.0 || drawable_size(m, view)? == (w, h) {
        return Ok(());
    }
    let l = layer(m, view)?;
    objc::send_f(m, l, "setDrawableSize:", &[], &[w, h])?;
    let delegate = props::get(view, "delegate");
    if delegate_responds(delegate, "mtkView:drawableSizeWillChange:") {
        objc::send_f(
            m,
            delegate,
            "mtkView:drawableSizeWillChange:",
            &[view],
            &[w, h],
        )?;
    }
    Ok(())
}

/// One frame: the delegate's `drawInMTKView:`, or the view's `drawRect:`.
fn draw(m: &mut dyn Machine, view: Id) -> Result<()> {
    resize(m, view)?;
    let (w, h) = drawable_size(m, view)?;
    if w <= 0.0 || h <= 0.0 {
        return Ok(());
    }
    let delegate = props::get(view, "delegate");
    if delegate_responds(delegate, "drawInMTKView:") {
        objc::send(m, delegate, "drawInMTKView:", &[view])?;
    } else if objc::lookup(objc::isa(view), objc::sel("drawRect:"))
        != objc::lookup(uiview(), objc::sel("drawRect:"))
    {
        objc::send(m, view, "bounds", &[])?;
        let r = [m.d(0), m.d(1), m.d(2), m.d(3)];
        objc::send_f(m, view, "drawRect:", &[], &r)?;
    }
    end_frame(m, view)
}

fn tick(m: &mut dyn Machine) -> Result<()> {
    let view = m.x(0);
    let on_demand = props::get(view, "enableSetNeedsDisplay") != 0;
    if on_demand {
        if props::get(view, "_mtkNeedsDraw") == 0 {
            return Ok(());
        }
        props::set_raw(view, "_mtkNeedsDraw", 0);
    } else if props::get(view, "paused") != 0 {
        return Ok(());
    }
    draw(m, view)
}

fn current_drawable(m: &mut dyn Machine, view: Id) -> Result<Id> {
    let d = props::get(view, "_mtkDrawable");
    if d != 0 {
        return Ok(d);
    }
    resize(m, view)?;
    let l = layer(m, view)?;
    let d = objc::retain(objc::send(m, l, "nextDrawable", &[])?);
    props::set_raw(view, "_mtkDrawable", d);
    Ok(d)
}

fn current_pass(m: &mut dyn Machine, view: Id) -> Result<Id> {
    let p = props::get(view, "_mtkPass");
    if p != 0 {
        return Ok(p);
    }
    let drawable = current_drawable(m, view)?;
    if drawable == 0 {
        return Ok(0);
    }
    let texture = objc::send(m, drawable, "texture", &[])?;
    let cls = objc::class_named("MTLRenderPassDescriptor").unwrap_or(0);
    let pass = objc::retain(objc::send(m, cls, "renderPassDescriptor", &[])?);
    let attachments = objc::send(m, pass, "colorAttachments", &[])?;
    let color = objc::send(m, attachments, "objectAtIndexedSubscript:", &[0])?;
    objc::send(m, color, "setTexture:", &[texture])?;
    objc::send(m, color, "setLoadAction:", &[LOAD_ACTION_CLEAR])?;
    objc::send(m, color, "setStoreAction:", &[STORE_ACTION_STORE])?;
    let c = clear_color(view);
    objc::send_f(m, color, "setClearColor:", &[], &c)?;
    props::set_raw(view, "_mtkPass", pass);
    Ok(pass)
}

fn clear_color(view: Id) -> [f64; 4] {
    if props::get(view, "_mtkClearSet") == 0 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    ["_mtkClearR", "_mtkClearG", "_mtkClearB", "_mtkClearA"].map(|k| props::get_f64(view, k))
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im};
    let Some(ui_view) = objc::class_named("UIView") else {
        return;
    };
    let cls = objc::define_class("MTKView", Some(ui_view), true);
    props::scalars(
        cls,
        &[
            ("depthStencilPixelFormat", 0),
            ("depthStencilAttachmentTextureUsage", 4),
            ("depthStencilStorageMode", 2),
            ("sampleCount", 1),
            ("preferredFramesPerSecond", 60),
            ("enableSetNeedsDisplay", 0),
            ("autoResizeDrawable", 1),
            ("paused", 0),
            ("presentsWithTransaction", 0),
            ("colorspace", 0),
        ],
    );
    props::doubles(cls, &[("clearDepth", 1.0)]);
    props::scalars(cls, &[("clearStencil", 0)]);
    cm(cls, "layerClass", |m| {
        let v = objc::class_named("CAMetalLayer").unwrap_or(0);
        ret(m, v)
    });
    let methods: Vec<(&'static str, HostFn)> = vec![
        ("initWithFrame:", |m| {
            let (obj, f) = (m.x(0), [m.d(0), m.d(1), m.d(2), m.d(3)]);
            let obj = objc::send_super(m, obj, uiview(), "initWithFrame:", &[], &f)?;
            start(m, obj)?;
            ret(m, obj)
        }),
        ("initWithFrame:device:", |m| {
            let (obj, device, f) = (m.x(0), m.x(2), [m.d(0), m.d(1), m.d(2), m.d(3)]);
            let obj = objc::send_super(m, obj, uiview(), "initWithFrame:", &[], &f)?;
            if obj != 0 {
                let l = layer(m, obj)?;
                objc::send(m, l, "setDevice:", &[device])?;
            }
            start(m, obj)?;
            ret(m, obj)
        }),
        ("initWithCoder:", |m| {
            let (obj, coder) = (m.x(0), m.x(2));
            let obj = objc::send_super(m, obj, uiview(), "initWithCoder:", &[coder], &[])?;
            start(m, obj)?;
            ret(m, obj)
        }),
        ("device", |m| layer_get(m, "device")),
        ("setDevice:", |m| layer_set(m, "setDevice:")),
        ("preferredDevice", |m| layer_get(m, "device")),
        ("colorPixelFormat", |m| layer_get(m, "pixelFormat")),
        ("setColorPixelFormat:", |m| layer_set(m, "setPixelFormat:")),
        ("framebufferOnly", |m| layer_get(m, "framebufferOnly")),
        ("setFramebufferOnly:", |m| {
            layer_set(m, "setFramebufferOnly:")
        }),
        ("drawableSize", |m| {
            let (w, h) = {
                let v = m.x(0);
                drawable_size(m, v)?
            };
            m.set_d(0, w);
            m.set_d(1, h);
            Ok(())
        }),
        ("setDrawableSize:", |m| {
            let (view, w, h) = (m.x(0), m.d(0), m.d(1));
            let l = layer(m, view)?;
            objc::send_f(m, l, "setDrawableSize:", &[], &[w, h])?;
            Ok(())
        }),
        ("clearColor", |m| {
            let c = clear_color(m.x(0));
            for (i, v) in c.into_iter().enumerate() {
                m.set_d(i, v);
            }
            Ok(())
        }),
        ("setClearColor:", |m| {
            let view = m.x(0);
            for (i, k) in ["_mtkClearR", "_mtkClearG", "_mtkClearB", "_mtkClearA"]
                .iter()
                .enumerate()
            {
                props::set_raw(view, k, m.d(i).to_bits());
            }
            props::set_raw(view, "_mtkClearSet", 1);
            Ok(())
        }),
        // The delegate isn't retained.
        ("delegate", |m| {
            let v = props::get(m.x(0), "delegate");
            ret(m, v)
        }),
        ("setDelegate:", |m| {
            props::set_raw(m.x(0), "delegate", m.x(2));
            Ok(())
        }),
        ("isPaused", |m| {
            let v = props::get(m.x(0), "paused");
            ret(m, v)
        }),
        ("currentDrawable", |m| {
            let view = m.x(0);
            let d = current_drawable(m, view)?;
            ret(m, d)
        }),
        ("currentRenderPassDescriptor", |m| {
            let view = m.x(0);
            let p = current_pass(m, view)?;
            ret(m, p)
        }),
        ("currentMTLRenderPassDescriptor", |m| {
            let view = m.x(0);
            let p = current_pass(m, view)?;
            ret(m, p)
        }),
        // No depth or multisample textures are made: apps that ask for
        // them get nil.
        ("depthStencilTexture", |m| ret(m, 0)),
        ("multisampleColorTexture", |m| ret(m, 0)),
        ("draw", |m| {
            let view = m.x(0);
            draw(m, view)
        }),
        ("releaseDrawables", |m| {
            let view = m.x(0);
            end_frame(m, view)
        }),
        ("setNeedsDisplay", |m| {
            let view = m.x(0);
            props::set_raw(view, "_mtkNeedsDraw", 1);
            objc::send_super(m, view, uiview(), "setNeedsDisplay", &[], &[])?;
            Ok(())
        }),
        ("_cerise_mtkTick:", tick),
    ];
    for (sel, f) in methods {
        im(cls, sel, f);
    }
}
