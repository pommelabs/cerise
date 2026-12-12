//! Metal's descriptor classes: property bags that configure the objects a
//! device makes. Defaults are Metal's documented ones.

use cerise_abi::{HostFn, Machine, Result};

use super::Constant;
use crate::foundation::props;
use crate::objc::{self, Class, Id};

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

// ---- Indexed arrays (colorAttachments, attributes, layouts) -----------------

crate::process_local! {
    static ARRAY: crate::process::Cell<Class> = const { crate::process::Cell::new(0) };
}

fn slot(i: u64) -> String {
    format!("_e{i}")
}

/// The element at `i` of a descriptor array, if one was made or set.
pub(crate) fn element(array: Id, i: usize) -> Id {
    if array == 0 {
        return 0;
    }
    props::get(array, &slot(i as u64))
}

fn new_array(element_class: Class) -> Id {
    let a = objc::create_instance(ARRAY.with(|c| c.get()));
    props::set_raw(a, "_elementClass", element_class);
    a
}

fn array_get(m: &mut dyn Machine) -> Result<()> {
    let (a, i) = (m.x(0), m.x(2));
    let existing = props::get(a, &slot(i));
    if existing != 0 {
        return ret(m, existing);
    }
    let cls = props::get(a, "_elementClass");
    let e = objc::send(m, cls, "new", &[])?;
    props::set_object(m, a, &slot(i), e)?;
    objc::release(m, e)?;
    ret(m, e)
}

fn array_set(m: &mut dyn Machine) -> Result<()> {
    let (a, v, i) = (m.x(0), m.x(2), m.x(3));
    let copy = if v == 0 {
        0
    } else {
        objc::send(m, v, "copy", &[])?
    };
    props::set_object(m, a, &slot(i), copy)?;
    objc::release(m, copy)
}

/// A getter for an array property made on first use.
fn lazy_array(cls: Class, name: &'static str, element: Class) {
    props::objects(cls, &[name]);
    let key = format!("_{name}Element");
    props::scalars(cls, &[(Box::leak(key.into_boxed_str()), element)]);
    objc::add_method(cls, name, |m| {
        let (obj, sel) = (m.x(0), m.x(1));
        let name = objc::sel_name(sel);
        let existing = props::get(obj, &name);
        if existing != 0 {
            return ret(m, existing);
        }
        let element = props::get(obj, &format!("_{name}Element"));
        let a = new_array(element);
        props::set_object(m, obj, &name, a)?;
        objc::release(m, a)?;
        ret(m, a)
    });
}

/// A getter for an object property made on first use from `+new`.
fn lazy_object(cls: Class, name: &'static str, element: Class) {
    lazy_array(cls, name, element);
    objc::add_method(cls, name, |m| {
        let (obj, sel) = (m.x(0), m.x(1));
        let name = objc::sel_name(sel);
        let existing = props::get(obj, &name);
        if existing != 0 {
            return ret(m, existing);
        }
        let element = props::get(obj, &format!("_{name}Element"));
        let e = objc::send(m, element, "new", &[])?;
        props::set_object(m, obj, &name, e)?;
        objc::release(m, e)?;
        ret(m, e)
    });
}

/// `isX` for a BOOL property stored as `x`.
fn is_getter(cls: Class, getter: &'static str) {
    objc::add_method(cls, getter, |m| {
        let (obj, sel) = (m.x(0), m.x(1));
        let name = objc::sel_name(sel);
        let rest = &name[2..];
        let key = format!("{}{}", rest[..1].to_ascii_lowercase(), &rest[1..]);
        ret(m, props::get(obj, &key))
    });
}

fn copy_with_zone(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let copy = objc::send(m, objc::isa(obj), "new", &[])?;
    props::copy_all(obj, copy);
    ret(m, copy)
}

fn bag(nsobject: Class, name: &str, scalars: &[(&str, u64)], objects: &[&str]) -> Class {
    let cls = objc::define_class(name, Some(nsobject), true);
    props::copies(cls, &["label"]);
    props::scalars(cls, scalars);
    props::objects(cls, objects);
    objc::add_method(cls, "copyWithZone:", copy_with_zone);
    objc::add_method(cls, "copy", copy_with_zone);
    cls
}

// ---- Function constants --------------------------------------------------------

#[derive(Default)]
struct ConstantValues(Vec<Constant>);

impl objc::Payload for ConstantValues {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// The values set on an `MTLFunctionConstantValues`.
pub(crate) fn constants(values: Id) -> Vec<Constant> {
    objc::try_payload(values, |c: &mut ConstantValues| c.0.clone()).unwrap_or_default()
}

/// Reads a constant of `MTLDataType` `ty` as a float.
fn constant_value(ptr: u64, ty: u64) -> f32 {
    // SAFETY: the app passes a pointer to a value of that type.
    unsafe {
        match ty {
            // MTLDataTypeFloat
            3 => crate::mem::read::<f32>(ptr),
            // MTLDataTypeHalf
            16 => super::texture::half_to_f32(crate::mem::read::<u16>(ptr)),
            // MTLDataTypeInt, UInt
            29 | 33 => crate::mem::read::<i32>(ptr) as f32,
            // MTLDataTypeShort, UShort
            37 | 41 => crate::mem::read::<i16>(ptr) as f32,
            // MTLDataTypeBool, Char, UChar
            53 | 45 | 49 => crate::mem::read::<u8>(ptr) as f32,
            _ => crate::mem::read::<f32>(ptr),
        }
    }
}

fn size_of_data_type(ty: u64) -> u64 {
    match ty {
        16 | 37 | 41 => 2,
        53 | 45 | 49 => 1,
        _ => 4,
    }
}

fn set_constant(obj: Id, index: u64, value: f32) {
    objc::payload(obj, |c: &mut ConstantValues| {
        c.0.retain(|k| k.index != index);
        c.0.push(Constant { index, value });
    });
}

fn constant_methods() -> Vec<(&'static str, HostFn)> {
    vec![
        ("setConstantValue:type:atIndex:", |m| {
            let (obj, ptr, ty, index) = (m.x(0), m.x(2), m.x(3), m.x(4));
            set_constant(obj, index, constant_value(ptr, ty));
            Ok(())
        }),
        ("setConstantValues:type:withRange:", |m| {
            let (obj, ptr, ty, start, len) = (m.x(0), m.x(2), m.x(3), m.x(4), m.x(5));
            let size = size_of_data_type(ty);
            for i in 0..len {
                set_constant(obj, start + i, constant_value(ptr + i * size, ty));
            }
            Ok(())
        }),
        ("setConstantValue:type:withName:", |_| Ok(())),
        ("reset", |m| {
            objc::payload(m.x(0), |c: &mut ConstantValues| c.0.clear());
            Ok(())
        }),
    ]
}

// ---- Clear colours ---------------------------------------------------------------

fn clear_color(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let set = props::get(obj, "_clearSet") != 0;
    let c = if set {
        [
            props::get_f64(obj, "_clearR"),
            props::get_f64(obj, "_clearG"),
            props::get_f64(obj, "_clearB"),
            props::get_f64(obj, "_clearA"),
        ]
    } else {
        [0.0, 0.0, 0.0, 1.0]
    };
    for (i, v) in c.into_iter().enumerate() {
        m.set_d(i, v);
    }
    Ok(())
}

fn set_clear_color(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    for (i, k) in ["_clearR", "_clearG", "_clearB", "_clearA"]
        .iter()
        .enumerate()
    {
        props::set_raw(obj, k, m.d(i).to_bits());
    }
    props::set_raw(obj, "_clearSet", 1);
    Ok(())
}

/// The clear colour of a render pass colour attachment.
pub(crate) fn clear_color_of(obj: Id) -> [f32; 4] {
    if props::get(obj, "_clearSet") == 0 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    [
        props::get_f64(obj, "_clearR") as f32,
        props::get_f64(obj, "_clearG") as f32,
        props::get_f64(obj, "_clearB") as f32,
        props::get_f64(obj, "_clearA") as f32,
    ]
}

// ---- Setup ---------------------------------------------------------------------------

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im};
    let array = objc::define_class("_CeriseMTLDescriptorArray", Some(nsobject), true);
    im(array, "objectAtIndexedSubscript:", array_get);
    im(array, "setObject:atIndexedSubscript:", array_set);
    ARRAY.with(|c| c.set(array));

    // Textures.
    let texture = bag(
        nsobject,
        "MTLTextureDescriptor",
        &[
            ("textureType", 2),
            ("pixelFormat", 70),
            ("width", 1),
            ("height", 1),
            ("depth", 1),
            ("mipmapLevelCount", 1),
            ("sampleCount", 1),
            ("arrayLength", 1),
            ("resourceOptions", 0),
            ("cpuCacheMode", 0),
            ("storageMode", 0),
            ("hazardTrackingMode", 0),
            ("usage", 1),
            ("allowGPUOptimizedContents", 1),
            ("compressionType", 0),
            ("swizzle", 0x05040302),
        ],
        &[],
    );
    cm(
        texture,
        "texture2DDescriptorWithPixelFormat:width:height:mipmapped:",
        |m| {
            let (cls, format, w, h, mipmapped) = (m.x(0), m.x(2), m.x(3), m.x(4), m.x(5) & 0xff);
            let d = objc::send(m, cls, "new", &[])?;
            props::set_raw(d, "pixelFormat", format);
            props::set_raw(d, "width", w);
            props::set_raw(d, "height", h);
            if mipmapped != 0 {
                let levels = 64 - w.max(h).max(1).leading_zeros() as u64;
                props::set_raw(d, "mipmapLevelCount", levels);
            }
            ret(m, objc::autorelease(d))
        },
    );

    // Samplers.
    let sampler = bag(
        nsobject,
        "MTLSamplerDescriptor",
        &[
            ("minFilter", 0),
            ("magFilter", 0),
            ("mipFilter", 0),
            ("maxAnisotropy", 1),
            ("sAddressMode", 0),
            ("tAddressMode", 0),
            ("rAddressMode", 0),
            ("borderColor", 0),
            ("normalizedCoordinates", 1),
            ("lodAverage", 0),
            ("compareFunction", 0),
            ("supportArgumentBuffers", 0),
        ],
        &[],
    );
    props::floats(
        sampler,
        &[("lodMinClamp", 0.0), ("lodMaxClamp", f32::MAX as f64)],
    );

    // Depth and stencil.
    let stencil = bag(
        nsobject,
        "MTLStencilDescriptor",
        &[
            ("stencilCompareFunction", 7),
            ("stencilFailureOperation", 0),
            ("depthFailureOperation", 0),
            ("depthStencilPassOperation", 0),
            ("readMask", 0xffff_ffff),
            ("writeMask", 0xffff_ffff),
        ],
        &[],
    );
    let depth_stencil = bag(
        nsobject,
        "MTLDepthStencilDescriptor",
        &[("depthCompareFunction", 7), ("depthWriteEnabled", 0)],
        &[],
    );
    is_getter(depth_stencil, "isDepthWriteEnabled");
    lazy_object(depth_stencil, "frontFaceStencil", stencil);
    lazy_object(depth_stencil, "backFaceStencil", stencil);

    // Vertex layouts.
    let attribute = bag(
        nsobject,
        "MTLVertexAttributeDescriptor",
        &[("format", 0), ("offset", 0), ("bufferIndex", 0)],
        &[],
    );
    let layout = bag(
        nsobject,
        "MTLVertexBufferLayoutDescriptor",
        &[("stride", 0), ("stepFunction", 1), ("stepRate", 1)],
        &[],
    );
    let vertex = bag(nsobject, "MTLVertexDescriptor", &[], &[]);
    lazy_array(vertex, "attributes", attribute);
    lazy_array(vertex, "layouts", layout);
    cm(vertex, "vertexDescriptor", |m| {
        let cls = m.x(0);
        let d = objc::send(m, cls, "new", &[])?;
        ret(m, objc::autorelease(d))
    });
    im(vertex, "reset", |m| {
        let obj = m.x(0);
        props::set_object(m, obj, "attributes", 0)?;
        props::set_object(m, obj, "layouts", 0)
    });

    // Render pipelines.
    let color = bag(
        nsobject,
        "MTLRenderPipelineColorAttachmentDescriptor",
        &[
            ("pixelFormat", 0),
            ("blendingEnabled", 0),
            ("sourceRGBBlendFactor", 1),
            ("destinationRGBBlendFactor", 0),
            ("rgbBlendOperation", 0),
            ("sourceAlphaBlendFactor", 1),
            ("destinationAlphaBlendFactor", 0),
            ("alphaBlendOperation", 0),
            ("writeMask", 15),
        ],
        &[],
    );
    is_getter(color, "isBlendingEnabled");
    let pipeline = bag(
        nsobject,
        "MTLRenderPipelineDescriptor",
        &[
            ("depthAttachmentPixelFormat", 0),
            ("stencilAttachmentPixelFormat", 0),
            ("sampleCount", 1),
            ("rasterSampleCount", 1),
            ("alphaToCoverageEnabled", 0),
            ("alphaToOneEnabled", 0),
            ("rasterizationEnabled", 1),
            ("inputPrimitiveTopology", 0),
            ("supportIndirectCommandBuffers", 0),
            ("maxVertexAmplificationCount", 1),
        ],
        &["vertexFunction", "fragmentFunction", "vertexDescriptor"],
    );
    is_getter(pipeline, "isRasterizationEnabled");
    is_getter(pipeline, "isAlphaToCoverageEnabled");
    lazy_array(pipeline, "colorAttachments", color);
    // Whether a shader may change a bound buffer: a hint the GPU uses to
    // skip copies, which drawing here doesn't need.
    let buffer = bag(
        nsobject,
        "MTLPipelineBufferDescriptor",
        &[("mutability", 0)],
        &[],
    );
    lazy_array(pipeline, "vertexBuffers", buffer);
    lazy_array(pipeline, "fragmentBuffers", buffer);
    im(pipeline, "reset", |_| Ok(()));

    let compute = bag(
        nsobject,
        "MTLComputePipelineDescriptor",
        &[
            ("threadGroupSizeIsMultipleOfThreadExecutionWidth", 0),
            ("maxTotalThreadsPerThreadgroup", 0),
        ],
        &["computeFunction"],
    );
    lazy_array(compute, "buffers", buffer);

    let constants = objc::define_class("MTLFunctionConstantValues", Some(nsobject), true);
    for (sel, f) in constant_methods() {
        im(constants, sel, f);
    }

    // Render passes.
    let attachment = |name: &str, extra: &[(&str, u64)]| {
        let mut scalars = vec![
            ("level", 0),
            ("slice", 0),
            ("depthPlane", 0),
            ("resolveLevel", 0),
            ("resolveSlice", 0),
            ("resolveDepthPlane", 0),
            ("loadAction", 0),
            ("storeAction", 0),
            ("storeActionOptions", 0),
        ];
        scalars.extend_from_slice(extra);
        bag(nsobject, name, &scalars, &["texture", "resolveTexture"])
    };
    let color_pass = attachment("MTLRenderPassColorAttachmentDescriptor", &[]);
    im(color_pass, "clearColor", clear_color);
    im(color_pass, "setClearColor:", set_clear_color);
    let depth_pass = attachment(
        "MTLRenderPassDepthAttachmentDescriptor",
        &[("depthResolveFilter", 0)],
    );
    props::doubles(depth_pass, &[("clearDepth", 1.0)]);
    let stencil_pass = attachment(
        "MTLRenderPassStencilAttachmentDescriptor",
        &[("clearStencil", 0), ("stencilResolveFilter", 0)],
    );
    let pass = bag(
        nsobject,
        "MTLRenderPassDescriptor",
        &[
            ("renderTargetWidth", 0),
            ("renderTargetHeight", 0),
            ("renderTargetArrayLength", 0),
            ("defaultRasterSampleCount", 0),
            ("imageblockSampleLength", 0),
            ("threadgroupMemoryLength", 0),
            ("tileWidth", 0),
            ("tileHeight", 0),
        ],
        &["visibilityResultBuffer", "rasterizationRateMap"],
    );
    lazy_array(pass, "colorAttachments", color_pass);
    lazy_object(pass, "depthAttachment", depth_pass);
    lazy_object(pass, "stencilAttachment", stencil_pass);
    cm(pass, "renderPassDescriptor", |m| {
        let cls = m.x(0);
        let d = objc::send(m, cls, "new", &[])?;
        ret(m, objc::autorelease(d))
    });

    let command_buffer = bag(
        nsobject,
        "MTLCommandBufferDescriptor",
        &[("retainedReferences", 1), ("errorOptions", 0)],
        &["logState"],
    );
    let _ = command_buffer;

    // Capture (GPU debugging): never capturing.
    let capture = objc::define_class("MTLCaptureManager", Some(nsobject), true);
    cm(capture, "sharedCaptureManager", |m| {
        crate::process_local! {
            static SHARED: crate::process::Cell<u64> = const { crate::process::Cell::new(0) };
        }
        let mut s = SHARED.with(|s| s.get());
        if s == 0 {
            let cls = m.x(0);
            s = objc::make_immortal(objc::create_instance(cls));
            SHARED.with(|c| c.set(s));
        }
        ret(m, s)
    });
    for (sel, f) in [
        ("isCapturing", (|m| ret(m, 0)) as HostFn),
        ("startCaptureWithDescriptor:error:", |m| ret(m, 0)),
        ("stopCapture", |_| Ok(())),
        ("supportsDestination:", |m| ret(m, 0)),
        ("newCaptureScopeWithDevice:", |m| ret(m, 0)),
        ("newCaptureScopeWithCommandQueue:", |m| ret(m, 0)),
        // There are no capture scopes (the two above give nil), so the
        // default one is always nil.
        ("defaultCaptureScope", |m| ret(m, 0)),
        ("setDefaultCaptureScope:", |_| Ok(())),
    ] {
        im(capture, sel, f);
    }
}
