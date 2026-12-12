//! Metal, on the CPU.
//!
//! There is no GPU: `MTLCreateSystemDefaultDevice` returns a device whose
//! buffers and textures are ordinary memory and whose command buffers run
//! when they are committed. Draw calls go through a software rasterizer
//! ([`raster`]) that runs the app's own compiled shader functions with
//! cerise-air's interpreter ([`air`]).
//!
//! Every Metal object is an instance of a private class whose payload is an
//! [`Obj`]. Descriptors are plain property bags ([`props`]).

pub(crate) mod air;
pub(crate) mod command;
mod descriptors;
pub(crate) mod gpu;
mod metalkit;
pub(crate) mod raster;
pub(crate) mod shaders;
pub(crate) mod surface;
#[doc(hidden)]
pub mod testing;
pub(crate) mod texture;

use std::sync::{Arc, Mutex};

use cerise_abi::{HostFn, Machine, Result};

use crate::foundation::{self, props};
use crate::mem;
use crate::objc::{self, Class, Id};

pub(crate) use texture::Texture;

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

/// Logs Metal calls and draws when `CERISE_TRACE_METAL` is set.
pub(crate) fn tracing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| crate::host::switch("CERISE_TRACE_METAL"))
}

macro_rules! trace {
    ($($t:tt)*) => {
        if $crate::metal::tracing() {
            $crate::host::current()
                .environment()
                .log(&format!("[metal] {}", format!($($t)*)));
        }
    };
}
pub(crate) use trace;

// ---- Objects -----------------------------------------------------------------

/// Memory behind an `MTLBuffer`.
pub(crate) struct BufferMem {
    pub ptr: u64,
    pub len: usize,
    pub owned: bool,
}

impl Drop for BufferMem {
    fn drop(&mut self) {
        if self.owned {
            mem::free(self.ptr);
        }
    }
}

/// A specialisation constant: its index and value (as a float, whatever
/// its type).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Constant {
    pub index: u64,
    pub value: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sampler {
    pub min_linear: bool,
    pub mag_linear: bool,
    /// `MTLSamplerAddressMode` for s and t.
    pub address: [u64; 2],
    pub normalized: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct StencilFace {
    pub compare: u64,
    pub fail: u64,
    pub depth_fail: u64,
    pub pass: u64,
    pub read_mask: u32,
    pub write_mask: u32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct DepthStencil {
    pub depth_compare: u64,
    pub depth_write: bool,
    pub front: StencilFace,
    pub back: StencilFace,
}

impl Default for StencilFace {
    fn default() -> Self {
        StencilFace {
            compare: 7,
            fail: 0,
            depth_fail: 0,
            pass: 0,
            read_mask: !0,
            write_mask: !0,
        }
    }
}

impl Default for DepthStencil {
    fn default() -> Self {
        DepthStencil {
            depth_compare: 7,
            depth_write: false,
            front: StencilFace::default(),
            back: StencilFace::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ColorTarget {
    pub blending: bool,
    pub src_rgb: u64,
    pub dst_rgb: u64,
    pub op_rgb: u64,
    pub src_alpha: u64,
    pub dst_alpha: u64,
    pub op_alpha: u64,
    pub write_mask: u64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Attribute {
    pub format: u64,
    pub offset: u64,
    pub buffer: u64,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Layout {
    pub stride: u64,
    /// `MTLVertexStepFunction`: 0 constant, 1 per vertex, 2 per instance.
    pub step: u64,
    pub rate: u64,
}

/// A render pipeline: its shader functions and fixed-function state.
pub(crate) struct Pipeline {
    pub label: String,
    pub vertex: Option<Arc<air::Program>>,
    pub fragment: Option<Arc<air::Program>>,
    pub vertex_name: String,
    pub fragment_name: String,
    pub colors: [ColorTarget; 8],
    pub attributes: [Option<Attribute>; 31],
    pub layouts: [Layout; 31],
}

/// A compute pipeline: its kernel.
pub(crate) struct ComputePipeline {
    pub name: String,
    pub program: Option<air::Program>,
}

fn new_compute_pipeline(function: Id) -> Id {
    let (name, constants) = function_name(function).unwrap_or_default();
    let program = function_library(function).and_then(|l| air::Program::new(&l, &name, &constants));
    if program.is_none() {
        crate::host::current().environment().log(&format!(
            "cerise: can't run Metal kernel {name}: its dispatches are skipped"
        ));
    }
    new_object(Obj::ComputePipeline(Arc::new(ComputePipeline {
        name,
        program,
    })))
}

/// What a Metal object is.
pub(crate) enum Obj {
    Device,
    Queue,
    Buffer(Arc<BufferMem>),
    Texture(Arc<Texture>),
    Library(Vec<String>, Option<Arc<air::AirLibrary>>),
    Function {
        name: String,
        constants: Vec<Constant>,
        library: Option<Arc<air::AirLibrary>>,
    },
    Pipeline(Arc<Pipeline>),
    ComputePipeline(Arc<ComputePipeline>),
    DepthStencil(DepthStencil),
    Sampler(Sampler),
    CommandBuffer(command::CommandBuffer),
    RenderEncoder(Box<command::RenderEncoder>),
    BlitEncoder(command::BlitEncoder),
    ComputeEncoder(Box<command::ComputeEncoder>),
    Drawable {
        layer: Id,
        texture: Id,
        surface: Id,
    },
    TextureCache,
}

struct Payload(Obj);

impl objc::Payload for Payload {
    fn references(&self) -> Vec<Id> {
        match &self.0 {
            Obj::CommandBuffer(c) => c.references(),
            Obj::Drawable {
                texture, surface, ..
            } => vec![*texture, *surface],
            _ => Vec::new(),
        }
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// Classes for each kind of object.
#[derive(Clone, Copy, Default)]
struct Classes {
    device: Class,
    queue: Class,
    buffer: Class,
    texture: Class,
    library: Class,
    function: Class,
    pipeline: Class,
    compute_pipeline: Class,
    depth_stencil: Class,
    sampler: Class,
    command_buffer: Class,
    render_encoder: Class,
    blit_encoder: Class,
    compute_encoder: Class,
    drawable: Class,
    texture_cache: Class,
}

crate::process_local! {
    static CLASSES: crate::process::Cell<Classes> = crate::process::Cell::new(Classes::default());
    static DEVICE: Mutex<Id> = Mutex::new(0);
}

fn classes() -> Classes {
    CLASSES.with(|c| c.get())
}

/// A new object (+1) of the class for `obj`.
pub(crate) fn new_object(obj: Obj) -> Id {
    let c = classes();
    let cls = match obj {
        Obj::Device => c.device,
        Obj::Queue => c.queue,
        Obj::Buffer(_) => c.buffer,
        Obj::Texture(_) => c.texture,
        Obj::Library(..) => c.library,
        Obj::Function { .. } => c.function,
        Obj::Pipeline(_) => c.pipeline,
        Obj::ComputePipeline(_) => c.compute_pipeline,
        Obj::DepthStencil(_) => c.depth_stencil,
        Obj::Sampler(_) => c.sampler,
        Obj::CommandBuffer(_) => c.command_buffer,
        Obj::RenderEncoder(_) => c.render_encoder,
        Obj::BlitEncoder(_) => c.blit_encoder,
        Obj::ComputeEncoder(_) => c.compute_encoder,
        Obj::Drawable { .. } => c.drawable,
        Obj::TextureCache => c.texture_cache,
    };
    let id = objc::create_instance(cls);
    let mut obj = Some(obj);
    objc::payload(id, |p: &mut Payload| p.0 = obj.take().unwrap());
    id
}

impl Default for Payload {
    fn default() -> Self {
        Payload(Obj::Device)
    }
}

/// Runs `f` on a Metal object's state; `None` if `id` isn't one.
pub(crate) fn with_obj<R>(id: Id, f: impl FnOnce(&mut Obj) -> R) -> Option<R> {
    if id == 0 {
        return None;
    }
    objc::try_payload(id, |p: &mut Payload| f(&mut p.0))
}

pub(crate) fn texture_of(id: Id) -> Option<Arc<Texture>> {
    with_obj(id, |o| match o {
        Obj::Texture(t) => Some(t.clone()),
        _ => None,
    })
    .flatten()
}

pub(crate) fn buffer_of(id: Id) -> Option<Arc<BufferMem>> {
    with_obj(id, |o| match o {
        Obj::Buffer(b) => Some(b.clone()),
        _ => None,
    })
    .flatten()
}

/// The device, made once per app.
fn device() -> Id {
    DEVICE.with(|d| {
        let mut d = d.lock().unwrap();
        if *d == 0 {
            *d = objc::make_immortal(new_object(Obj::Device));
        }
        *d
    })
}

/// Stores `nil` through an `NSError **` out-parameter.
fn clear_error(ptr: u64) {
    if ptr != 0 {
        // SAFETY: the app passed a pointer to an `NSError *`.
        unsafe { mem::write(ptr, 0u64) };
    }
}

fn set_error(m: &mut dyn Machine, ptr: u64, text: &str) -> Result<()> {
    if ptr != 0 {
        let e = foundation::error::error(m, "MTLLibraryErrorDomain", 3, Some(text))?;
        // SAFETY: as in `clear_error`.
        unsafe { mem::write(ptr, e) };
    }
    Ok(())
}

// ---- Device --------------------------------------------------------------------

fn new_buffer(len: usize) -> Id {
    let ptr = mem::alloc(len.max(16));
    new_object(Obj::Buffer(Arc::new(BufferMem {
        ptr,
        len,
        owned: true,
    })))
}

/// The function names in a compiled shader library: each function entry
/// carries a `NAME` tag followed by a 16-bit length and the name.
fn library_function_names(bytes: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    let mut i = 0;
    while i + 6 < bytes.len() {
        if &bytes[i..i + 4] == b"NAME" {
            let len = u16::from_le_bytes([bytes[i + 4], bytes[i + 5]]) as usize;
            if let Some(raw) = bytes.get(i + 6..i + 6 + len) {
                let raw = raw.strip_suffix(&[0]).unwrap_or(raw);
                if !raw.is_empty() && raw.iter().all(|b| b.is_ascii_graphic()) {
                    names.push(String::from_utf8_lossy(raw).into_owned());
                    i += 6 + len;
                    continue;
                }
            }
        }
        i += 1;
    }
    names
}

fn new_library(bytes: Vec<u8>) -> Id {
    let names = library_function_names(&bytes);
    trace!("library with {} functions", names.len());
    let air = (!bytes.is_empty()).then(|| Arc::new(air::AirLibrary::new(bytes)));
    new_object(Obj::Library(names, air))
}

fn constants_of(values: Id) -> Vec<Constant> {
    if values == 0 {
        return Vec::new();
    }
    descriptors::constants(values)
}

/// The function called `name` in `library`, or nil when the library
/// knows its functions and that isn't one of them, as apps that keep
/// several libraries look for a function in each in turn.
fn new_function(library: Id, name: &str, constants: Vec<Constant>) -> Id {
    let Some(library) = with_obj(library, |o| match o {
        Obj::Library(names, air) => {
            (names.is_empty() || names.iter().any(|n| n == name)).then(|| air.clone())
        }
        _ => Some(None),
    })
    .flatten() else {
        return 0;
    };
    new_object(Obj::Function {
        name: name.to_owned(),
        constants,
        library,
    })
}

fn function_name(f: Id) -> Option<(String, Vec<Constant>)> {
    with_obj(f, |o| match o {
        Obj::Function {
            name, constants, ..
        } => Some((name.clone(), constants.clone())),
        _ => None,
    })
    .flatten()
}

fn function_library(f: Id) -> Option<Arc<air::AirLibrary>> {
    with_obj(f, |o| match o {
        Obj::Function { library, .. } => library.clone(),
        _ => None,
    })
    .flatten()
}

fn new_pipeline(desc: Id) -> Id {
    let vertex_function = props::get(desc, "vertexFunction");
    let fragment_function = props::get(desc, "fragmentFunction");
    let (vertex_name, vertex_constants) = function_name(vertex_function).unwrap_or_default();
    let (fragment_name, fragment_constants) = function_name(fragment_function).unwrap_or_default();
    let label = foundation::string_value(props::get(desc, "label")).unwrap_or_default();
    let mut colors = [ColorTarget::default(); 8];
    let array = props::get(desc, "colorAttachments");
    for (i, c) in colors.iter_mut().enumerate() {
        let a = descriptors::element(array, i);
        *c = if a == 0 {
            ColorTarget {
                write_mask: 15,
                src_rgb: 1,
                src_alpha: 1,
                ..Default::default()
            }
        } else {
            ColorTarget {
                blending: props::get(a, "blendingEnabled") != 0,
                src_rgb: props::get(a, "sourceRGBBlendFactor"),
                dst_rgb: props::get(a, "destinationRGBBlendFactor"),
                op_rgb: props::get(a, "rgbBlendOperation"),
                src_alpha: props::get(a, "sourceAlphaBlendFactor"),
                dst_alpha: props::get(a, "destinationAlphaBlendFactor"),
                op_alpha: props::get(a, "alphaBlendOperation"),
                write_mask: props::get(a, "writeMask"),
            }
        };
    }
    let mut attributes = [None; 31];
    let mut layouts = [Layout::default(); 31];
    let vd = props::get(desc, "vertexDescriptor");
    if vd != 0 {
        let attrs = props::get(vd, "attributes");
        for (i, slot) in attributes.iter_mut().enumerate() {
            let a = descriptors::element(attrs, i);
            if a != 0 && props::get(a, "format") != 0 {
                *slot = Some(Attribute {
                    format: props::get(a, "format"),
                    offset: props::get(a, "offset"),
                    buffer: props::get(a, "bufferIndex"),
                });
            }
        }
        let ls = props::get(vd, "layouts");
        for (i, slot) in layouts.iter_mut().enumerate() {
            let l = descriptors::element(ls, i);
            if l != 0 {
                *slot = Layout {
                    stride: props::get(l, "stride"),
                    step: props::get(l, "stepFunction"),
                    rate: props::get(l, "stepRate"),
                };
            }
        }
    }
    let program = |f: Id, name: &str, constants: &[Constant]| {
        function_library(f)
            .and_then(|l| air::Program::new(&l, name, constants))
            .map(Arc::new)
    };
    let vertex = program(vertex_function, &vertex_name, &vertex_constants);
    let fragment = program(fragment_function, &fragment_name, &fragment_constants);
    if vertex.is_none() || fragment.is_none() {
        crate::host::current().environment().log(&format!(
            "cerise: can't run Metal shader {} / {}: its draws are skipped",
            if vertex.is_none() { &vertex_name } else { "-" },
            if fragment.is_none() {
                &fragment_name
            } else {
                "-"
            },
        ));
    }
    trace!("pipeline {label}: {vertex_name} + {fragment_name}");
    new_object(Obj::Pipeline(Arc::new(Pipeline {
        label,
        vertex,
        fragment,
        vertex_name,
        fragment_name,
        colors,
        attributes,
        layouts,
    })))
}

fn new_sampler(desc: Id) -> Id {
    new_object(Obj::Sampler(Sampler {
        min_linear: props::get(desc, "minFilter") == 1,
        mag_linear: props::get(desc, "magFilter") == 1,
        address: [
            props::get(desc, "sAddressMode"),
            props::get(desc, "tAddressMode"),
        ],
        normalized: props::get(desc, "normalizedCoordinates") != 0,
    }))
}

fn stencil_face(d: Id) -> StencilFace {
    if d == 0 {
        return StencilFace::default();
    }
    StencilFace {
        compare: props::get(d, "stencilCompareFunction"),
        fail: props::get(d, "stencilFailureOperation"),
        depth_fail: props::get(d, "depthFailureOperation"),
        pass: props::get(d, "depthStencilPassOperation"),
        read_mask: props::get(d, "readMask") as u32,
        write_mask: props::get(d, "writeMask") as u32,
    }
}

fn new_depth_stencil(desc: Id) -> Id {
    new_object(Obj::DepthStencil(DepthStencil {
        depth_compare: props::get(desc, "depthCompareFunction"),
        depth_write: props::get(desc, "depthWriteEnabled") != 0,
        front: stencil_face(props::get(desc, "frontFaceStencil")),
        back: stencil_face(props::get(desc, "backFaceStencil")),
    }))
}

/// Calls a completion handler `^(id object, NSError *error)` with a new
/// object, then releases the object.
fn complete(m: &mut dyn Machine, handler: u64, obj: Id) -> Result<()> {
    if handler != 0 {
        crate::blocks::invoke(m, handler, &[obj, 0])?;
    }
    objc::release(m, obj)
}

fn device_methods() -> Vec<(&'static str, HostFn)> {
    vec![
        ("name", |m| {
            ret(m, foundation::string("Cerise Software GPU"))
        }),
        ("registryID", |m| ret(m, 1)),
        ("supportsFamily:", |m| {
            // Apple GPU families 1 to 6 (1001-1006); not Mac or Apple 7+,
            // whose extras (compute subgroups, BC textures) aren't here.
            let f = m.x(2);
            ret(
                m,
                ((1001..=1006).contains(&f) || (3001..=3003).contains(&f)) as u64,
            )
        }),
        ("supportsFeatureSet:", |m| ret(m, 1)),
        ("supportsTextureSampleCount:", |m| {
            let n = m.x(2);
            ret(m, matches!(n, 1 | 2 | 4) as u64)
        }),
        ("hasUnifiedMemory", |m| ret(m, 1)),
        ("isLowPower", |m| ret(m, 0)),
        ("isHeadless", |m| ret(m, 0)),
        ("isRemovable", |m| ret(m, 0)),
        ("maxBufferLength", |m| ret(m, 1 << 30)),
        ("recommendedMaxWorkingSetSize", |m| ret(m, 1 << 31)),
        ("currentAllocatedSize", |m| ret(m, 0)),
        ("maxThreadgroupMemoryLength", |m| ret(m, 32768)),
        ("areProgrammableSamplePositionsSupported", |m| ret(m, 0)),
        ("areRasterOrderGroupsSupported", |m| ret(m, 0)),
        ("supports32BitFloatFiltering", |m| ret(m, 1)),
        ("supportsBCTextureCompression", |m| ret(m, 0)),
        ("supportsShaderBarycentricCoordinates", |m| ret(m, 0)),
        ("readWriteTextureSupport", |m| ret(m, 0)),
        ("argumentBuffersSupport", |m| ret(m, 0)),
        ("minimumLinearTextureAlignmentForPixelFormat:", |m| {
            ret(m, 16)
        }),
        ("minimumTextureBufferAlignmentForPixelFormat:", |m| {
            ret(m, 16)
        }),
        ("newCommandQueue", |m| ret(m, new_object(Obj::Queue))),
        ("newCommandQueueWithMaxCommandBufferCount:", |m| {
            ret(m, new_object(Obj::Queue))
        }),
        ("newBufferWithLength:options:", |m| {
            let len = m.x(2) as usize;
            ret(m, new_buffer(len))
        }),
        ("newBufferWithBytes:length:options:", |m| {
            let (src, len) = (m.x(2), m.x(3) as usize);
            let b = new_buffer(len);
            let dst = buffer_of(b).unwrap().ptr;
            // SAFETY: both ranges are `len` bytes of app memory.
            unsafe { std::ptr::copy_nonoverlapping(src as *const u8, dst as *mut u8, len) };
            ret(m, b)
        }),
        (
            "newBufferWithBytesNoCopy:length:options:deallocator:",
            |m| {
                let (ptr, len) = (m.x(2), m.x(3) as usize);
                ret(
                    m,
                    new_object(Obj::Buffer(Arc::new(BufferMem {
                        ptr,
                        len,
                        owned: false,
                    }))),
                )
            },
        ),
        ("newTextureWithDescriptor:", |m| {
            let t = texture::from_descriptor(m.x(2), None);
            ret(m, new_object(Obj::Texture(Arc::new(t))))
        }),
        ("newTextureWithDescriptor:iosurface:plane:", |m| {
            let t = texture::from_descriptor(m.x(2), Some(m.x(3)));
            ret(m, new_object(Obj::Texture(Arc::new(t))))
        }),
        ("newSamplerStateWithDescriptor:", |m| {
            let d = m.x(2);
            ret(m, new_sampler(d))
        }),
        ("newDepthStencilStateWithDescriptor:", |m| {
            let d = m.x(2);
            ret(m, new_depth_stencil(d))
        }),
        ("newDefaultLibrary", |m| {
            // The app's own shaders, which Xcode builds into
            // default.metallib in the app bundle.
            let path = crate::env::with(|e| e.bundle_path.join("default.metallib"));
            let bytes = crate::host::files().read(&path).unwrap_or_default();
            ret(m, new_library(bytes))
        }),
        ("newDefaultLibraryWithBundle:error:", |m| {
            // A package's shaders, built into default.metallib among the
            // bundle's resources.
            let (bundle, err) = (m.x(2), m.x(3));
            clear_error(err);
            let dir = if bundle == 0 {
                0
            } else {
                objc::send(m, bundle, "resourcePath", &[])?
            };
            let Some(dir) = foundation::string_value(dir) else {
                set_error(m, err, "The bundle has no default library")?;
                return ret(m, 0);
            };
            let path = std::path::Path::new(&dir).join("default.metallib");
            let bytes = crate::host::files().read(&path).unwrap_or_default();
            ret(m, new_library(bytes))
        }),
        ("newLibraryWithData:error:", |m| {
            let (data, err) = (m.x(2), m.x(3));
            clear_error(err);
            let bytes = crate::dispatch::data_bytes(data);
            ret(m, new_library(bytes))
        }),
        ("newLibraryWithURL:error:", |m| {
            let (url, err) = (m.x(2), m.x(3));
            clear_error(err);
            let path = objc::send(m, url, "path", &[])?;
            let bytes = foundation::string_value(path)
                .and_then(|p| crate::host::files().read(p.as_ref()).ok())
                .unwrap_or_default();
            ret(m, new_library(bytes))
        }),
        ("newLibraryWithFile:error:", |m| {
            let (path, err) = (m.x(2), m.x(3));
            clear_error(err);
            let bytes = foundation::string_value(path)
                .and_then(|p| crate::host::files().read(p.as_ref()).ok())
                .unwrap_or_default();
            ret(m, new_library(bytes))
        }),
        ("newLibraryWithSource:options:error:", |m| {
            let err = m.x(4);
            set_error(m, err, "Compiling Metal source isn't supported")?;
            ret(m, 0)
        }),
        ("newLibraryWithSource:options:completionHandler:", |m| {
            let handler = m.x(4);
            let e = foundation::error::error(
                m,
                "MTLLibraryErrorDomain",
                3,
                Some("Compiling Metal source isn't supported"),
            )?;
            crate::blocks::invoke(m, handler, &[0, e])
        }),
        ("newRenderPipelineStateWithDescriptor:error:", |m| {
            let (d, err) = (m.x(2), m.x(3));
            clear_error(err);
            ret(m, new_pipeline(d))
        }),
        (
            "newRenderPipelineStateWithDescriptor:options:reflection:error:",
            |m| {
                let (d, reflection, err) = (m.x(2), m.x(4), m.x(5));
                clear_error(reflection);
                clear_error(err);
                ret(m, new_pipeline(d))
            },
        ),
        (
            "newRenderPipelineStateWithDescriptor:completionHandler:",
            |m| {
                let (d, handler) = (m.x(2), m.x(3));
                let p = new_pipeline(d);
                complete(m, handler, p)
            },
        ),
        (
            "newComputePipelineStateWithDescriptor:options:reflection:error:",
            |m| {
                let (d, reflection, err) = (m.x(2), m.x(4), m.x(5));
                clear_error(reflection);
                clear_error(err);
                ret(m, new_compute_pipeline(props::get(d, "computeFunction")))
            },
        ),
        ("newComputePipelineStateWithFunction:error:", |m| {
            clear_error(m.x(3));
            let p = new_compute_pipeline(m.x(2));
            ret(m, p)
        }),
        (
            "newComputePipelineStateWithFunction:options:reflection:error:",
            |m| {
                clear_error(m.x(4));
                clear_error(m.x(5));
                let p = new_compute_pipeline(m.x(2));
                ret(m, p)
            },
        ),
        (
            "newComputePipelineStateWithFunction:completionHandler:",
            |m| {
                let handler = m.x(3);
                let p = new_compute_pipeline(m.x(2));
                if handler != 0 {
                    crate::blocks::invoke(m, handler, &[p, 0])?;
                }
                objc::release(m, p)
            },
        ),
        (
            "newComputePipelineStateWithDescriptor:options:completionHandler:",
            |m| {
                let (d, handler) = (m.x(2), m.x(4));
                let p = new_compute_pipeline(props::get(d, "computeFunction"));
                if handler != 0 {
                    crate::blocks::invoke(m, handler, &[p, 0, 0])?;
                }
                objc::release(m, p)
            },
        ),
        ("newFence", |m| {
            let v = objc::send(m, foundation::nsobject(), "new", &[])?;
            ret(m, v)
        }),
        ("newEvent", |m| {
            let v = objc::send(m, foundation::nsobject(), "new", &[])?;
            ret(m, v)
        }),
        ("newSharedEvent", |m| {
            let v = objc::send(m, foundation::nsobject(), "new", &[])?;
            ret(m, v)
        }),
    ]
}

fn library_methods() -> Vec<(&'static str, HostFn)> {
    vec![
        ("functionNames", |m| {
            let names = with_obj(m.x(0), |o| match o {
                Obj::Library(n, _) => n.clone(),
                _ => Vec::new(),
            })
            .unwrap_or_default();
            let items: Vec<Id> = names.iter().map(|n| foundation::string(n)).collect();
            ret(m, foundation::collections::array(&items))
        }),
        ("newFunctionWithName:", |m| {
            let name = foundation::string_value(m.x(2)).unwrap_or_default();
            let f = new_function(m.x(0), &name, Vec::new());
            ret(m, f)
        }),
        ("newFunctionWithName:constantValues:error:", |m| {
            let (name, values, err) = (m.x(2), m.x(3), m.x(4));
            clear_error(err);
            let name = foundation::string_value(name).unwrap_or_default();
            let f = new_function(m.x(0), &name, constants_of(values));
            if f == 0 {
                set_error(m, err, &format!("No function named {name}"))?;
            }
            ret(m, f)
        }),
        (
            "newFunctionWithName:constantValues:completionHandler:",
            |m| {
                let (name, values, handler) = (m.x(2), m.x(3), m.x(4));
                let name = foundation::string_value(name).unwrap_or_default();
                let f = new_function(m.x(0), &name, constants_of(values));
                complete(m, handler, f)
            },
        ),
        ("device", |m| ret(m, device())),
    ]
}

fn function_methods() -> Vec<(&'static str, HostFn)> {
    vec![
        ("name", |m| {
            let name = function_name(m.x(0)).map(|f| f.0).unwrap_or_default();
            ret(m, foundation::string(&name))
        }),
        ("functionType", |m| {
            // MTLFunctionTypeVertex = 1, Fragment = 2, Kernel = 3.
            let name = function_name(m.x(0)).map(|f| f.0).unwrap_or_default();
            let from_library = function_library(m.x(0)).and_then(|l| l.function_type(&name));
            let t = if let Some(t) = from_library {
                t
            } else if name.contains("vertex") {
                1
            } else if name.contains("fragment") {
                2
            } else {
                3
            };
            ret(m, t)
        }),
        ("device", |m| ret(m, device())),
    ]
}

fn texture_methods() -> Vec<(&'static str, HostFn)> {
    fn t(m: &dyn Machine) -> Arc<Texture> {
        texture_of(m.x(0)).expect("texture")
    }
    vec![
        ("width", |m| {
            let v = t(m).width as u64;
            ret(m, v)
        }),
        ("height", |m| {
            let v = t(m).height as u64;
            ret(m, v)
        }),
        ("depth", |m| ret(m, 1)),
        ("arrayLength", |m| ret(m, 1)),
        ("pixelFormat", |m| {
            let v = t(m).format;
            ret(m, v)
        }),
        ("textureType", |m| {
            let v = t(m).texture_type;
            ret(m, v)
        }),
        ("mipmapLevelCount", |m| {
            let v = t(m).mip_levels;
            ret(m, v)
        }),
        ("sampleCount", |m| {
            let v = t(m).sample_count;
            ret(m, v)
        }),
        ("usage", |m| {
            let v = t(m).usage;
            ret(m, v)
        }),
        ("storageMode", |m| ret(m, 0)),
        ("isFramebufferOnly", |m| ret(m, 0)),
        ("allowGPUOptimizedContents", |m| ret(m, 1)),
        ("iosurface", |m| {
            let v = t(m).iosurface;
            ret(m, v)
        }),
        ("iosurfacePlane", |m| ret(m, 0)),
        ("device", |m| ret(m, device())),
        ("buffer", |m| ret(m, 0)),
        ("parentTexture", |m| ret(m, 0)),
        ("replaceRegion:mipmapLevel:withBytes:bytesPerRow:", |m| {
            let (region, level, bytes, bpr) = (m.x(2), m.x(3), m.x(4), m.x(5));
            if level == 0 {
                t(m).replace(texture::region(region), bytes, bpr as usize);
            }
            Ok(())
        }),
        (
            "replaceRegion:mipmapLevel:slice:withBytes:bytesPerRow:bytesPerImage:",
            |m| {
                let (region, level, bytes, bpr) = (m.x(2), m.x(3), m.x(5), m.x(6));
                if level == 0 {
                    t(m).replace(texture::region(region), bytes, bpr as usize);
                }
                Ok(())
            },
        ),
        ("getBytes:bytesPerRow:fromRegion:mipmapLevel:", |m| {
            let (bytes, bpr, region, level) = (m.x(2), m.x(3), m.x(4), m.x(5));
            if level == 0 {
                t(m).read_into(texture::region(region), bytes, bpr as usize);
            }
            Ok(())
        }),
        (
            "getBytes:bytesPerRow:bytesPerImage:fromRegion:mipmapLevel:slice:",
            |m| {
                let (bytes, bpr, region, level) = (m.x(2), m.x(3), m.x(5), m.x(6));
                if level == 0 {
                    t(m).read_into(texture::region(region), bytes, bpr as usize);
                }
                Ok(())
            },
        ),
        ("newTextureViewWithPixelFormat:", |m| {
            let format = m.x(2);
            let view = t(m).view(format);
            ret(m, new_object(Obj::Texture(Arc::new(view))))
        }),
    ]
}

fn buffer_methods() -> Vec<(&'static str, HostFn)> {
    fn b(m: &dyn Machine) -> Arc<BufferMem> {
        buffer_of(m.x(0)).expect("buffer")
    }
    vec![
        ("contents", |m| {
            let v = b(m).ptr;
            ret(m, v)
        }),
        ("length", |m| {
            let v = b(m).len as u64;
            ret(m, v)
        }),
        ("allocatedSize", |m| {
            let v = b(m).len as u64;
            ret(m, v)
        }),
        ("didModifyRange:", |_| Ok(())),
        ("addDebugMarker:range:", |_| Ok(())),
        ("removeAllDebugMarkers", |_| Ok(())),
        ("storageMode", |m| ret(m, 0)),
        ("resourceOptions", |m| ret(m, 0)),
        ("cpuCacheMode", |m| ret(m, 0)),
        ("gpuAddress", |m| {
            let v = b(m).ptr;
            ret(m, v)
        }),
        ("device", |m| ret(m, device())),
    ]
}

fn simple_methods() -> Vec<(&'static str, HostFn)> {
    vec![
        ("device", |m| ret(m, device())),
        ("setPurgeableState:", |m| ret(m, 1)),
        ("makeAliasable", |_| Ok(())),
        ("isAliasable", |m| ret(m, 0)),
        ("heap", |m| ret(m, 0)),
    ]
}

fn compute_pipeline_methods() -> Vec<(&'static str, HostFn)> {
    vec![
        ("maxTotalThreadsPerThreadgroup", |m| ret(m, 1024)),
        ("threadExecutionWidth", |m| ret(m, 32)),
        ("staticThreadgroupMemoryLength", |m| ret(m, 0)),
    ]
}

fn create_system_default_device(m: &mut dyn Machine) -> Result<()> {
    let d = device();
    ret(m, objc::retain(d))
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    let mut f: Vec<(&'static str, HostFn)> = vec![
        (
            "_MTLCreateSystemDefaultDevice",
            create_system_default_device,
        ),
        ("_MTLCopyAllDevices", |m| {
            let a = foundation::collections::array(&[device()]);
            ret(m, objc::retain(a))
        }),
    ];
    f.extend(surface::functions());
    f
}

/// Defines the Metal classes; after Core Animation's.
/// How many texture and surface memory blocks are allocated, for finding
/// leaks.
pub fn live_texture_blocks() -> u64 {
    texture::LIVE.load(std::sync::atomic::Ordering::Relaxed)
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_method as im, define_class};
    let class = |name: &str, methods: Vec<(&'static str, HostFn)>| {
        let cls = define_class(name, Some(nsobject), true);
        props::copies(cls, &["label"]);
        for (sel, f) in methods {
            im(cls, sel, f);
        }
        for (sel, f) in simple_methods() {
            if !objc::has_own_method(cls, objc::sel(sel)) {
                im(cls, sel, f);
            }
        }
        cls
    };
    let c = Classes {
        device: class("_CeriseMTLDevice", device_methods()),
        queue: class("_CeriseMTLCommandQueue", command::queue_methods()),
        buffer: class("_CeriseMTLBuffer", buffer_methods()),
        texture: class("_CeriseMTLTexture", texture_methods()),
        library: class("_CeriseMTLLibrary", library_methods()),
        function: class("_CeriseMTLFunction", function_methods()),
        pipeline: class("_CeriseMTLRenderPipelineState", Vec::new()),
        compute_pipeline: class("_CeriseMTLComputePipelineState", compute_pipeline_methods()),
        depth_stencil: class("_CeriseMTLDepthStencilState", Vec::new()),
        sampler: class("_CeriseMTLSamplerState", Vec::new()),
        command_buffer: class("_CeriseMTLCommandBuffer", command::buffer_methods()),
        render_encoder: class("_CeriseMTLRenderCommandEncoder", command::render_methods()),
        blit_encoder: class("_CeriseMTLBlitCommandEncoder", command::blit_methods()),
        compute_encoder: class(
            "_CeriseMTLComputeCommandEncoder",
            command::compute_methods(),
        ),
        drawable: class("_CeriseMTLDrawable", surface::drawable_methods()),
        texture_cache: class("_CeriseCVMetalTextureCache", Vec::new()),
    };
    CLASSES.with(|cl| cl.set(c));
    descriptors::setup(nsobject);
    surface::setup();
    metalkit::setup();
}
