//! GLKit: its math exports, effects, texture loader and views, called the
//! way app code calls them.

use cerise_abi::{Machine, Result, Trap};
use cerise_runtime::{exports, foundation, mem, objc};

/// A machine that can only call host functions, with a stack for
/// arguments past the eighth.
struct HostOnly {
    x: [u64; 31],
    d: [f64; 32],
    sp: u64,
    tail: Option<u64>,
}

impl Default for HostOnly {
    fn default() -> Self {
        HostOnly {
            x: [0; 31],
            d: [0.0; 32],
            sp: mem::alloc(256),
            tail: None,
        }
    }
}

impl Machine for HostOnly {
    fn x(&self, i: usize) -> u64 {
        self.x[i]
    }
    fn set_x(&mut self, i: usize, v: u64) {
        self.x[i] = v;
    }
    fn d(&self, i: usize) -> f64 {
        self.d[i]
    }
    fn set_d(&mut self, i: usize, v: f64) {
        self.d[i] = v;
    }
    fn sp(&self) -> u64 {
        self.sp
    }
    fn call(&mut self, mut addr: u64, x: &[u64], d: &[f64]) -> Result<()> {
        self.x[..x.len()].copy_from_slice(x);
        self.d[..d.len()].copy_from_slice(d);
        loop {
            let (f, _) = cerise_abi::lookup(addr)
                .ok_or(Trap::Crash(format!("not a host function: {addr:#x}")))?;
            let saved = self.tail.take();
            f(self)?;
            match std::mem::replace(&mut self.tail, saved) {
                Some(next) => addr = next,
                None => return Ok(()),
            }
        }
    }
    fn tail_call(&mut self, addr: u64) {
        self.tail = Some(addr);
    }
}

/// Floats travel in the low half of d registers.
fn f(v: f32) -> f64 {
    f64::from_bits(v.to_bits() as u64)
}

fn gl(m: &mut HostOnly, name: &str, x: &[u64], d: &[f32]) -> u64 {
    let addr = exports::lookup(&format!("_{name}"))
        .unwrap_or_else(|| panic!("{name} isn't exported"))
        .address();
    let d: Vec<f64> = d.iter().map(|&v| f(v)).collect();
    m.call(addr, x, &d).unwrap();
    m.x(0)
}

/// Copies `v` into fresh memory and returns its address.
fn bytes<T: Copy>(v: &[T]) -> u64 {
    let len = std::mem::size_of_val(v);
    let p = mem::alloc(len.max(8));
    // SAFETY: a fresh allocation of `len` bytes.
    unsafe { std::ptr::copy_nonoverlapping(v.as_ptr() as *const u8, p as *mut u8, len) };
    p
}

const GL_TRIANGLE_STRIP: u64 = 0x0005;
const GL_FLOAT: u64 = 0x1406;
const GL_UNSIGNED_BYTE: u64 = 0x1401;
const GL_RGBA: u64 = 0x1908;
const GL_FRAMEBUFFER: u64 = 0x8D40;
const GL_RENDERBUFFER: u64 = 0x8D41;
const GL_COLOR_ATTACHMENT0: u64 = 0x8CE0;
const GL_RGBA8_OES: u64 = 0x8058;
const GL_COLOR_BUFFER_BIT: u64 = 0x4000;

fn context(m: &mut HostOnly) -> u64 {
    let cls = objc::class_named("EAGLContext").unwrap();
    let ctx = objc::send(m, cls, "alloc", &[]).unwrap();
    let ctx = objc::send(m, ctx, "initWithAPI:", &[2]).unwrap();
    assert_ne!(ctx, 0);
    objc::send(m, cls, "setCurrentContext:", &[ctx]).unwrap();
    ctx
}

fn gen(m: &mut HostOnly, name: &str) -> u64 {
    let out = mem::alloc(8);
    gl(m, name, &[1, out], &[]);
    // SAFETY: gl wrote a name there.
    unsafe { cerise_abi::mem::read::<u32>(out) as u64 }
}

fn framebuffer(m: &mut HostOnly, w: u64, h: u64) {
    let fb = gen(m, "glGenFramebuffers");
    gl(m, "glBindFramebuffer", &[GL_FRAMEBUFFER, fb], &[]);
    let rb = gen(m, "glGenRenderbuffers");
    gl(m, "glBindRenderbuffer", &[GL_RENDERBUFFER, rb], &[]);
    gl(
        m,
        "glRenderbufferStorage",
        &[GL_RENDERBUFFER, GL_RGBA8_OES, w, h],
        &[],
    );
    gl(
        m,
        "glFramebufferRenderbuffer",
        &[GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_RENDERBUFFER, rb],
        &[],
    );
    gl(m, "glViewport", &[0, 0, w, h], &[]);
}

fn pixel(m: &mut HostOnly, x: u64, y: u64) -> [u8; 4] {
    let out = mem::alloc(4);
    gl(
        m,
        "glReadPixels",
        &[x, y, 1, 1, GL_RGBA, GL_UNSIGNED_BYTE, out],
        &[],
    );
    // SAFETY: four bytes read back.
    unsafe { cerise_abi::mem::read::<[u8; 4]>(out) }
}

fn floats<const N: usize>(p: u64) -> [f32; N] {
    // SAFETY: `N` floats written by the runtime.
    std::array::from_fn(|i| unsafe { cerise_abi::mem::read::<f32>(p + 4 * i as u64) })
}

/// A full-screen strip with `GLKVertexAttribPosition` and texture
/// coordinates.
fn quad(m: &mut HostOnly) {
    let pos = bytes(&[-1.0f32, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0]);
    let uv = bytes(&[0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
    gl(m, "glEnableVertexAttribArray", &[0], &[]);
    gl(
        m,
        "glVertexAttribPointer",
        &[0, 2, GL_FLOAT, 0, 0, pos],
        &[],
    );
    gl(m, "glEnableVertexAttribArray", &[3], &[]);
    gl(m, "glVertexAttribPointer", &[3, 2, GL_FLOAT, 0, 0, uv], &[]);
    gl(m, "glDrawArrays", &[GL_TRIANGLE_STRIP, 0, 4], &[]);
}

fn set_vector(m: &mut HostOnly, obj: u64, sel: &str, v: &[f32]) {
    let d: Vec<f64> = v.iter().map(|&x| f(x)).collect();
    objc::send_f(m, obj, sel, &[], &d).unwrap();
}

#[test]
fn glkit_math_exports_invert_and_keep_identities() {
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    // A translation by (1, 2, 3).
    let mut t = [0.0f32; 16];
    for i in 0..4 {
        t[i * 5] = 1.0;
    }
    t[12] = 1.0;
    t[13] = 2.0;
    t[14] = 3.0;
    let ok = mem::alloc(8);
    m.x[8] = mem::alloc(64);
    let out = m.x[8];
    gl(m, "GLKMatrix4Invert", &[bytes(&t), ok], &[]);
    let inv: [f32; 16] = floats(out);
    assert_eq!(&inv[12..15], &[-1.0, -2.0, -3.0]);
    // SAFETY: the bool written above.
    assert_eq!(unsafe { cerise_abi::mem::read::<u8>(ok) }, 1);
    let id = exports::lookup("_GLKMatrix4Identity").unwrap().address();
    let id: [f32; 16] = floats(id);
    assert_eq!(id[0] + id[5] + id[10] + id[15], 4.0);
    // A quarter turn about z, as a quaternion, and its angle.
    let q = exports::lookup("_GLKQuaternionMakeWithMatrix4")
        .unwrap()
        .address();
    let mut r = [0.0f32; 16];
    r[1] = 1.0;
    r[4] = -1.0;
    r[10] = 1.0;
    r[15] = 1.0;
    m.call(q, &[bytes(&r)], &[]).unwrap();
    let qv = [m.d[0], m.d[1], m.d[2], m.d[3]].map(|d| f32::from_bits(d.to_bits() as u32));
    assert!(
        (qv[2] - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5,
        "{qv:?}"
    );
    let s = gl(m, "NSStringFromGLKVector3", &[], &[1.0, 2.0, 3.0]);
    assert_eq!(
        foundation::string_value(s).unwrap(),
        "{1.000000, 2.000000, 3.000000}"
    );
}

#[test]
fn glk_base_effect_draws_constant_lit_and_textured() {
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    context(m);
    framebuffer(m, 4, 4);
    let cls = objc::class_named("GLKBaseEffect").unwrap();
    let fx = objc::send(m, cls, "new", &[]).unwrap();

    // Constant colour.
    objc::send(m, fx, "setUseConstantColor:", &[1]).unwrap();
    set_vector(m, fx, "setConstantColor:", &[0.0, 0.0, 1.0, 1.0]);
    objc::send(m, fx, "prepareToDraw", &[]).unwrap();
    quad(m);
    assert_eq!(pixel(m, 1, 1), [0, 0, 255, 255]);

    // Light 0 shining straight at the quad, red: the material's 0.8
    // diffuse plus the scene's 0.2 * 0.2 ambient.
    let light = objc::send(m, fx, "light0", &[]).unwrap();
    objc::send(m, light, "setEnabled:", &[1]).unwrap();
    set_vector(m, light, "setDiffuseColor:", &[1.0, 0.0, 0.0, 1.0]);
    gl(m, "glVertexAttrib3f", &[1], &[0.0, 0.0, 1.0]);
    objc::send(m, fx, "prepareToDraw", &[]).unwrap();
    quad(m);
    let p = pixel(m, 1, 1);
    assert!(
        (p[0] as i32 - 214).abs() <= 2 && p[1] <= 12 && p[2] <= 12,
        "{p:?}"
    );
    objc::send(m, light, "setEnabled:", &[0]).unwrap();

    // A 1x2 image, red over green, loaded with the default top-left
    // origin: t = 0 is the image's top row.
    let png = cerise_runtime::uikit::image::encode_png(&cerise_runtime::graphics::Bitmap {
        width: 1,
        height: 2,
        rgba: vec![255, 0, 0, 255, 0, 255, 0, 255],
    })
    .unwrap();
    let data = foundation::data::data(&png);
    let loader = objc::class_named("GLKTextureLoader").unwrap();
    let info = objc::send(
        m,
        loader,
        "textureWithContentsOfData:options:error:",
        &[data, 0, 0],
    )
    .unwrap();
    assert_ne!(info, 0);
    assert_eq!(objc::send(m, info, "height", &[]).unwrap(), 2);
    let name = objc::send(m, info, "name", &[]).unwrap();
    let tex = objc::send(m, fx, "texture2d0", &[]).unwrap();
    objc::send(m, tex, "setName:", &[name]).unwrap();
    // GLKTextureEnvModeReplace.
    objc::send(m, tex, "setEnvMode:", &[0]).unwrap();
    objc::send(m, fx, "prepareToDraw", &[]).unwrap();
    quad(m);
    assert_eq!(pixel(m, 1, 0), [255, 0, 0, 255]);
    assert_eq!(pixel(m, 1, 3), [0, 255, 0, 255]);

    // A missing file fails with GLKit's error domain.
    let err = mem::alloc(8);
    let path = foundation::string("/nonexistent/image.png");
    let none = objc::send(
        m,
        loader,
        "textureWithContentsOfFile:options:error:",
        &[path, 0, err],
    )
    .unwrap();
    assert_eq!(none, 0);
    // SAFETY: the error written above.
    let e = unsafe { cerise_abi::mem::read::<u64>(err) };
    let domain = objc::send(m, e, "domain", &[]).unwrap();
    assert_eq!(
        foundation::string_value(domain).unwrap(),
        "GLKTextureLoaderErrorDomain"
    );
}

fn draw_in_rect(m: &mut dyn Machine) -> Result<()> {
    let call = |m: &mut dyn Machine, name: &str, x: &[u64], d: &[f32]| -> Result<()> {
        let addr = exports::lookup(&format!("_{name}")).unwrap().address();
        let d: Vec<f64> = d.iter().map(|&v| f(v)).collect();
        m.call(addr, x, &d)
    };
    call(m, "glClearColor", &[], &[1.0, 0.5, 0.0, 1.0])?;
    call(m, "glClear", &[GL_COLOR_BUFFER_BIT], &[])
}

#[test]
fn glk_view_draws_through_its_delegate_into_its_layer() {
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    let ctx = context(m);
    let nsobject = foundation::nsobject();
    let delegate_cls = objc::define_class("GLKTestDrawer", Some(nsobject), false);
    objc::add_method(delegate_cls, "glkView:drawInRect:", draw_in_rect);
    let delegate = objc::send(m, delegate_cls, "new", &[]).unwrap();
    let cls = objc::class_named("GLKView").unwrap();
    let view = objc::send(m, cls, "alloc", &[]).unwrap();
    let view = objc::send_f(
        m,
        view,
        "initWithFrame:context:",
        &[ctx],
        &[0.0, 0.0, 8.0, 4.0],
    )
    .unwrap();
    assert_ne!(view, 0);
    let layer = objc::send(m, view, "layer", &[]).unwrap();
    assert!(objc::is_kind_of(layer, "CAEAGLLayer"));
    objc::send(m, view, "setDelegate:", &[delegate]).unwrap();
    let scale = cerise_runtime::env::scale();
    assert_eq!(
        objc::send(m, view, "drawableWidth", &[]).unwrap(),
        (8.0 * scale) as u64
    );
    objc::send(m, view, "display", &[]).unwrap();
    let contents = objc::send(m, layer, "contents", &[]).unwrap();
    assert_ne!(contents, 0);
    let base = objc::send(m, contents, "baseAddress", &[]).unwrap();
    // SAFETY: the surface's first pixel.
    let px = unsafe { cerise_abi::mem::read::<[u8; 4]>(base) };
    assert_eq!(px[3], 255);
    // Orange, as RGBA.
    assert_eq!(px, [255, 128, 0, 255]);
    let image = objc::send(m, view, "snapshot", &[]).unwrap();
    assert_ne!(image, 0);
}
