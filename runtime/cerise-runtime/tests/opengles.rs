//! OpenGL ES 2.0 and 1.1 draws, called the way app code calls them, read
//! back with `glReadPixels` and through a `CAEAGLLayer`.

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

fn cstr(s: &str) -> u64 {
    mem::leak_cstr(s)
}

const GL_TRIANGLES: u64 = 0x0004;
const GL_TRIANGLE_STRIP: u64 = 0x0005;
const GL_TRIANGLE_FAN: u64 = 0x0006;
const GL_FLOAT: u64 = 0x1406;
const GL_UNSIGNED_BYTE: u64 = 0x1401;
const GL_UNSIGNED_SHORT: u64 = 0x1403;
const GL_RGBA: u64 = 0x1908;
const GL_LUMINANCE: u64 = 0x1909;
const GL_ALPHA: u64 = 0x1906;
const GL_TEXTURE_2D: u64 = 0x0DE1;
const GL_TEXTURE_MIN_FILTER: u64 = 0x2801;
const GL_TEXTURE_MAG_FILTER: u64 = 0x2800;
const GL_NEAREST: u64 = 0x2600;
const GL_FRAMEBUFFER: u64 = 0x8D40;
const GL_RENDERBUFFER: u64 = 0x8D41;
const GL_COLOR_ATTACHMENT0: u64 = 0x8CE0;
const GL_DEPTH_ATTACHMENT: u64 = 0x8D00;
const GL_FRAMEBUFFER_COMPLETE: u64 = 0x8CD5;
const GL_RGBA8_OES: u64 = 0x8058;
const GL_DEPTH_COMPONENT16: u64 = 0x81A5;
const GL_COLOR_BUFFER_BIT: u64 = 0x4000;
const GL_DEPTH_BUFFER_BIT: u64 = 0x0100;
const GL_DEPTH_TEST: u64 = 0x0B71;
const GL_BLEND: u64 = 0x0BE2;
const GL_SRC_ALPHA: u64 = 0x0302;
const GL_ONE_MINUS_SRC_ALPHA: u64 = 0x0303;
const GL_VERTEX_SHADER: u64 = 0x8B31;
const GL_FRAGMENT_SHADER: u64 = 0x8B30;
const GL_COMPILE_STATUS: u64 = 0x8B81;
const GL_LINK_STATUS: u64 = 0x8B82;
const GL_ARRAY_BUFFER: u64 = 0x8892;
const GL_ELEMENT_ARRAY_BUFFER: u64 = 0x8893;
const GL_STATIC_DRAW: u64 = 0x88E4;
const GL_VERTEX_ARRAY: u64 = 0x8074;
const GL_COLOR_ARRAY: u64 = 0x8076;
const GL_TEXTURE_COORD_ARRAY: u64 = 0x8078;
const GL_PROJECTION: u64 = 0x1701;
const GL_MODELVIEW: u64 = 0x1700;
const GL_TEXTURE_ENV: u64 = 0x2300;
const GL_TEXTURE_ENV_MODE: u64 = 0x2200;
const GL_MODULATE: u64 = 0x2100;
const GL_ALPHA_TEST: u64 = 0x0BC0;
const GL_GREATER: u64 = 0x0204;
const GL_LIGHTING: u64 = 0x0B50;
const GL_LIGHT0: u64 = 0x4000;
const GL_NORMAL_ARRAY: u64 = 0x8075;
const GL_POSITION: u64 = 0x1203;

fn context(m: &mut HostOnly, api: u64) -> u64 {
    let cls = objc::class_named("EAGLContext").unwrap();
    let ctx = objc::send(m, cls, "alloc", &[]).unwrap();
    let ctx = objc::send(m, ctx, "initWithAPI:", &[api]).unwrap();
    assert_ne!(ctx, 0);
    assert_eq!(objc::send(m, cls, "setCurrentContext:", &[ctx]).unwrap(), 1);
    assert_eq!(objc::send(m, cls, "currentContext", &[]).unwrap(), ctx);
    ctx
}

fn gen(m: &mut HostOnly, name: &str) -> u64 {
    let out = mem::alloc(8);
    gl(m, name, &[1, out], &[]);
    // SAFETY: gl wrote a name there.
    unsafe { cerise_abi::mem::read::<u32>(out) as u64 }
}

/// A `w` x `h` framebuffer with a colour renderbuffer (and depth, if
/// asked), bound.
fn framebuffer(m: &mut HostOnly, w: u64, h: u64, depth: bool, oes: &str) {
    let fb = gen(m, &format!("glGenFramebuffers{oes}"));
    gl(
        m,
        &format!("glBindFramebuffer{oes}"),
        &[GL_FRAMEBUFFER, fb],
        &[],
    );
    let rb = gen(m, &format!("glGenRenderbuffers{oes}"));
    gl(
        m,
        &format!("glBindRenderbuffer{oes}"),
        &[GL_RENDERBUFFER, rb],
        &[],
    );
    gl(
        m,
        &format!("glRenderbufferStorage{oes}"),
        &[GL_RENDERBUFFER, GL_RGBA8_OES, w, h],
        &[],
    );
    gl(
        m,
        &format!("glFramebufferRenderbuffer{oes}"),
        &[GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_RENDERBUFFER, rb],
        &[],
    );
    if depth {
        let db = gen(m, &format!("glGenRenderbuffers{oes}"));
        gl(
            m,
            &format!("glBindRenderbuffer{oes}"),
            &[GL_RENDERBUFFER, db],
            &[],
        );
        gl(
            m,
            &format!("glRenderbufferStorage{oes}"),
            &[GL_RENDERBUFFER, GL_DEPTH_COMPONENT16, w, h],
            &[],
        );
        gl(
            m,
            &format!("glFramebufferRenderbuffer{oes}"),
            &[GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, GL_RENDERBUFFER, db],
            &[],
        );
        gl(
            m,
            &format!("glBindRenderbuffer{oes}"),
            &[GL_RENDERBUFFER, rb],
            &[],
        );
    }
    assert_eq!(
        gl(
            m,
            &format!("glCheckFramebufferStatus{oes}"),
            &[GL_FRAMEBUFFER],
            &[]
        ),
        GL_FRAMEBUFFER_COMPLETE
    );
    gl(m, "glViewport", &[0, 0, w, h], &[]);
}

fn read_pixels(m: &mut HostOnly, w: usize, h: usize) -> Vec<[u8; 4]> {
    let out = mem::alloc(w * h * 4);
    gl(
        m,
        "glReadPixels",
        &[0, 0, w as u64, h as u64, GL_RGBA, GL_UNSIGNED_BYTE, out],
        &[],
    );
    // SAFETY: glReadPixels wrote w * h pixels.
    let px = unsafe { std::slice::from_raw_parts(out as *const [u8; 4], w * h) }.to_vec();
    px
}

fn near(a: [u8; 4], b: [u8; 4]) -> bool {
    a.iter()
        .zip(b)
        .all(|(&x, y)| (x as i32 - y as i32).abs() <= 2)
}

fn shader(m: &mut HostOnly, kind: u64, src: &str) -> u64 {
    let s = gl(m, "glCreateShader", &[kind], &[]);
    let strings = bytes(&[cstr(src)]);
    gl(m, "glShaderSource", &[s, 1, strings, 0], &[]);
    gl(m, "glCompileShader", &[s], &[]);
    let status = mem::alloc(4);
    gl(m, "glGetShaderiv", &[s, GL_COMPILE_STATUS, status], &[]);
    // SAFETY: glGetShaderiv wrote it.
    assert_eq!(unsafe { cerise_abi::mem::read::<i32>(status) }, 1, "{src}");
    s
}

fn program(m: &mut HostOnly, vs: &str, fs: &str, bind: &[(&str, u64)]) -> u64 {
    let p = gl(m, "glCreateProgram", &[], &[]);
    let v = shader(m, GL_VERTEX_SHADER, vs);
    let f = shader(m, GL_FRAGMENT_SHADER, fs);
    gl(m, "glAttachShader", &[p, v], &[]);
    gl(m, "glAttachShader", &[p, f], &[]);
    for &(name, loc) in bind {
        gl(m, "glBindAttribLocation", &[p, loc, cstr(name)], &[]);
    }
    gl(m, "glLinkProgram", &[p], &[]);
    let status = mem::alloc(4);
    gl(m, "glGetProgramiv", &[p, GL_LINK_STATUS, status], &[]);
    // SAFETY: glGetProgramiv wrote it.
    assert_eq!(unsafe { cerise_abi::mem::read::<i32>(status) }, 1);
    gl(m, "glUseProgram", &[p], &[]);
    p
}

fn no_error(m: &mut HostOnly) {
    assert_eq!(gl(m, "glGetError", &[], &[]), 0);
}

#[test]
fn es2_draws_coloured_textured_and_depth_tested_triangles() {
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    let _ctx = context(m, 2);
    framebuffer(m, 8, 8, true, "");
    gl(m, "glClearColor", &[], &[0.0, 0.0, 1.0, 1.0]);
    gl(
        m,
        "glClear",
        &[GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT],
        &[],
    );

    gl(m, "glEnable", &[GL_DEPTH_TEST], &[]);
    // A triangle over the bottom-left half, coloured from a uniform and
    // an attribute, from client-side arrays.
    let p = program(
        m,
        "attribute vec2 pos; attribute vec4 color; varying lowp vec4 v;\n\
         void main() { v = color; gl_Position = vec4(pos, 0.0, 1.0); }",
        "precision mediump float; varying lowp vec4 v; uniform vec4 tint;\n\
         void main() { gl_FragColor = v * tint; }",
        &[("pos", 0), ("color", 1)],
    );
    let tint = gl(m, "glGetUniformLocation", &[p, cstr("tint")], &[]);
    gl(m, "glUniform4f", &[tint], &[1.0, 1.0, 1.0, 1.0]);
    let pos = bytes(&[-1.0f32, -1.0, 1.0, -1.0, -1.0, 1.0]);
    let col = bytes(&[255u8, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255]);
    gl(
        m,
        "glVertexAttribPointer",
        &[0, 2, GL_FLOAT, 0, 0, pos],
        &[],
    );
    gl(
        m,
        "glVertexAttribPointer",
        &[1, 4, GL_UNSIGNED_BYTE, 1, 0, col],
        &[],
    );
    gl(m, "glEnableVertexAttribArray", &[0], &[]);
    gl(m, "glEnableVertexAttribArray", &[1], &[]);
    gl(m, "glDrawArrays", &[GL_TRIANGLES, 0, 3], &[]);
    no_error(m);
    let px = read_pixels(m, 8, 8);
    // Row 0 is the bottom.
    assert!(near(px[0], [255, 0, 0, 255]), "{:?}", px[0]);
    assert!(near(px[7 * 8 + 7], [0, 0, 255, 255]), "{:?}", px[63]);

    // A textured quad from buffers and indices, nearer than the triangle
    // only on its right half (depth test).
    let tp = program(
        m,
        "attribute vec3 pos; attribute vec2 uv; varying vec2 t;\n\
         void main() { t = uv; gl_Position = vec4(pos, 1.0); }",
        "precision mediump float; varying vec2 t; uniform sampler2D s;\n\
         void main() { gl_FragColor = texture2D(s, t); }",
        &[],
    );
    let pos_loc = gl(m, "glGetAttribLocation", &[tp, cstr("pos")], &[]);
    let uv_loc = gl(m, "glGetAttribLocation", &[tp, cstr("uv")], &[]);
    let tex = gen(m, "glGenTextures");
    gl(m, "glBindTexture", &[GL_TEXTURE_2D, tex], &[]);
    gl(
        m,
        "glTexParameteri",
        &[GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST],
        &[],
    );
    gl(
        m,
        "glTexParameteri",
        &[GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST],
        &[],
    );
    // 2 x 1 luminance: black on the left, white on the right.
    let lum = bytes(&[0u8, 255, 0, 0]);
    // SAFETY: the stack holds the ninth argument.
    unsafe { cerise_abi::mem::write::<u64>(m.sp, lum) };
    gl(m, "glPixelStorei", &[0x0CF5, 1], &[]);
    gl(
        m,
        "glTexImage2D",
        &[
            GL_TEXTURE_2D,
            0,
            GL_LUMINANCE,
            2,
            1,
            0,
            GL_LUMINANCE,
            GL_UNSIGNED_BYTE,
        ],
        &[],
    );
    let s = gl(m, "glGetUniformLocation", &[tp, cstr("s")], &[]);
    gl(m, "glUniform1i", &[s, 0], &[]);
    // Left half at z = 0.5 (behind the triangle at 0), right at -0.5.
    let verts: [f32; 20] = [
        -1.0, -1.0, 0.5, 0.0, 0.5, //
        1.0, -1.0, -0.5, 1.0, 0.5, //
        -1.0, 1.0, 0.5, 0.0, 0.5, //
        1.0, 1.0, -0.5, 1.0, 0.5,
    ];
    let vbo = gen(m, "glGenBuffers");
    gl(m, "glBindBuffer", &[GL_ARRAY_BUFFER, vbo], &[]);
    gl(
        m,
        "glBufferData",
        &[GL_ARRAY_BUFFER, 80, bytes(&verts), GL_STATIC_DRAW],
        &[],
    );
    let ibo = gen(m, "glGenBuffers");
    gl(m, "glBindBuffer", &[GL_ELEMENT_ARRAY_BUFFER, ibo], &[]);
    gl(
        m,
        "glBufferData",
        &[
            GL_ELEMENT_ARRAY_BUFFER,
            12,
            bytes(&[0u16, 1, 2, 2, 1, 3]),
            GL_STATIC_DRAW,
        ],
        &[],
    );
    gl(m, "glDisableVertexAttribArray", &[1], &[]);
    gl(
        m,
        "glVertexAttribPointer",
        &[pos_loc, 3, GL_FLOAT, 0, 20, 0],
        &[],
    );
    gl(
        m,
        "glVertexAttribPointer",
        &[uv_loc, 2, GL_FLOAT, 0, 20, 12],
        &[],
    );
    gl(m, "glEnableVertexAttribArray", &[pos_loc], &[]);
    gl(m, "glEnableVertexAttribArray", &[uv_loc], &[]);
    gl(
        m,
        "glDrawElements",
        &[GL_TRIANGLES, 6, GL_UNSIGNED_SHORT, 0],
        &[],
    );
    no_error(m);
    let px = read_pixels(m, 8, 8);
    // Bottom-left: the red triangle is in front of the quad.
    assert!(near(px[0], [255, 0, 0, 255]), "{:?}", px[0]);
    // Top-left: the quad's black half.
    assert!(near(px[7 * 8], [0, 0, 0, 255]), "{:?}", px[56]);
    // Right: the quad's white half, in front everywhere there.
    assert!(near(px[7], [255, 255, 255, 255]), "{:?}", px[7]);
    assert!(near(px[63], [255, 255, 255, 255]), "{:?}", px[63]);

    // Blending a half-transparent green over everything.
    gl(m, "glDisable", &[GL_DEPTH_TEST], &[]);
    gl(m, "glEnable", &[GL_BLEND], &[]);
    gl(
        m,
        "glBlendFunc",
        &[GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA],
        &[],
    );
    program(
        m,
        "attribute vec2 pos; void main() { gl_Position = vec4(pos, 0.0, 1.0); }",
        "void main() { gl_FragColor = vec4(0.0, 1.0, 0.0, 0.5); }",
        &[("pos", 0)],
    );
    gl(m, "glBindBuffer", &[GL_ARRAY_BUFFER, 0], &[]);
    gl(m, "glBindBuffer", &[GL_ELEMENT_ARRAY_BUFFER, 0], &[]);
    let quad = bytes(&[-1.0f32, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0]);
    for i in 0..4 {
        gl(m, "glDisableVertexAttribArray", &[i], &[]);
    }
    gl(
        m,
        "glVertexAttribPointer",
        &[0, 2, GL_FLOAT, 0, 0, quad],
        &[],
    );
    gl(m, "glEnableVertexAttribArray", &[0], &[]);
    gl(m, "glDrawArrays", &[GL_TRIANGLE_STRIP, 0, 4], &[]);
    let px = read_pixels(m, 8, 8);
    assert!(near(px[56], [0, 128, 0, 191]), "{:?}", px[56]);
    assert!(near(px[63], [128, 255, 128, 191]), "{:?}", px[63]);
    no_error(m);
}

#[test]
fn es1_fixed_function_draws_with_matrices_textures_and_alpha_test() {
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    let _ctx = context(m, 1);
    framebuffer(m, 8, 8, false, "OES");
    gl(m, "glClearColor", &[], &[0.0, 0.0, 0.0, 1.0]);
    gl(m, "glClear", &[GL_COLOR_BUFFER_BIT], &[]);
    gl(m, "glMatrixMode", &[GL_PROJECTION], &[]);
    gl(m, "glLoadIdentity", &[], &[]);
    gl(m, "glOrthof", &[], &[0.0, 8.0, 0.0, 8.0, -1.0, 1.0]);
    gl(m, "glMatrixMode", &[GL_MODELVIEW], &[]);
    gl(m, "glLoadIdentity", &[], &[]);
    // A yellow square over the left half, from a fan.
    let square = bytes(&[0.0f32, 0.0, 4.0, 0.0, 4.0, 8.0, 0.0, 8.0]);
    gl(m, "glEnableClientState", &[GL_VERTEX_ARRAY], &[]);
    gl(m, "glVertexPointer", &[2, GL_FLOAT, 0, square], &[]);
    gl(m, "glColor4f", &[], &[1.0, 1.0, 0.0, 1.0]);
    gl(m, "glDrawArrays", &[GL_TRIANGLE_FAN, 0, 4], &[]);
    no_error(m);
    let px = read_pixels(m, 8, 8);
    assert!(near(px[0], [255, 255, 0, 255]), "{:?}", px[0]);
    assert!(near(px[7], [0, 0, 0, 255]), "{:?}", px[7]);

    // The same square moved right, textured with an alpha texture that
    // is opaque on its top half, modulated, with the alpha test on.
    gl(m, "glTranslatef", &[], &[4.0, 0.0, 0.0]);
    let tex = gen(m, "glGenTextures");
    gl(m, "glBindTexture", &[GL_TEXTURE_2D, tex], &[]);
    gl(
        m,
        "glTexParameteri",
        &[GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST],
        &[],
    );
    gl(
        m,
        "glTexParameteri",
        &[GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST],
        &[],
    );
    // 1 x 2 alpha, rows bottom-up: transparent, then opaque.
    let alpha = bytes(&[0u8, 0, 0, 0, 255, 0, 0, 0]);
    // SAFETY: the stack holds the ninth argument.
    unsafe { cerise_abi::mem::write::<u64>(m.sp, alpha) };
    gl(
        m,
        "glTexImage2D",
        &[
            GL_TEXTURE_2D,
            0,
            GL_ALPHA,
            1,
            2,
            0,
            GL_ALPHA,
            GL_UNSIGNED_BYTE,
        ],
        &[],
    );
    gl(m, "glEnable", &[GL_TEXTURE_2D], &[]);
    gl(
        m,
        "glTexEnvi",
        &[GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_MODULATE],
        &[],
    );
    gl(m, "glEnable", &[GL_ALPHA_TEST], &[]);
    gl(m, "glAlphaFunc", &[GL_GREATER], &[0.5]);
    let uv = bytes(&[0.0f32, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0]);
    gl(m, "glEnableClientState", &[GL_TEXTURE_COORD_ARRAY], &[]);
    gl(m, "glTexCoordPointer", &[2, GL_FLOAT, 0, uv], &[]);
    let colors = bytes(&[
        0u8, 255, 255, 255, 0, 255, 255, 255, 0, 255, 255, 255, 0, 255, 255, 255,
    ]);
    gl(m, "glEnableClientState", &[GL_COLOR_ARRAY], &[]);
    gl(m, "glColorPointer", &[4, GL_UNSIGNED_BYTE, 0, colors], &[]);
    gl(m, "glDrawArrays", &[GL_TRIANGLE_FAN, 0, 4], &[]);
    no_error(m);
    let px = read_pixels(m, 8, 8);
    // The bottom right stays black (alpha tested away), the top right is
    // cyan (colour kept, as an alpha texture has no colour).
    assert!(near(px[7], [0, 0, 0, 255]), "{:?}", px[7]);
    assert!(near(px[63], [0, 255, 255, 255]), "{:?}", px[63]);
    assert!(near(px[56], [255, 255, 0, 255]), "{:?}", px[56]);

    // Lighting: a white light straight on, red material by colour.
    gl(m, "glDisable", &[GL_TEXTURE_2D], &[]);
    gl(m, "glDisable", &[GL_ALPHA_TEST], &[]);
    gl(m, "glDisableClientState", &[GL_TEXTURE_COORD_ARRAY], &[]);
    gl(m, "glDisableClientState", &[GL_COLOR_ARRAY], &[]);
    gl(m, "glDisableClientState", &[GL_NORMAL_ARRAY], &[]);
    gl(m, "glLoadIdentity", &[], &[]);
    gl(m, "glEnable", &[GL_LIGHTING], &[]);
    gl(m, "glEnable", &[GL_LIGHT0], &[]);
    gl(
        m,
        "glLightfv",
        &[GL_LIGHT0, GL_POSITION, bytes(&[0.0f32, 0.0, 1.0, 0.0])],
        &[],
    );
    gl(m, "glEnable", &[0x0B57], &[]); // GL_COLOR_MATERIAL
    gl(m, "glColor4f", &[], &[1.0, 0.0, 0.0, 1.0]);
    gl(m, "glDrawArrays", &[GL_TRIANGLE_FAN, 0, 4], &[]);
    no_error(m);
    let px = read_pixels(m, 8, 8);
    // Diffuse 1 x red, plus the default 0.2 scene ambient x red.
    assert!(near(px[0], [255, 0, 0, 255]), "{:?}", px[0]);
}

#[test]
fn eagl_layer_shows_the_renderbuffer_upright() {
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    let ctx = context(m, 2);
    let layer_cls = objc::class_named("CAEAGLLayer").unwrap();
    let layer = objc::send(m, layer_cls, "alloc", &[]).unwrap();
    let layer = objc::send(m, layer, "init", &[]).unwrap();
    objc::send_f(m, layer, "setBounds:", &[], &[0.0, 0.0, 4.0, 2.0]).unwrap();
    let fb = gen(m, "glGenFramebuffers");
    gl(m, "glBindFramebuffer", &[GL_FRAMEBUFFER, fb], &[]);
    let rb = gen(m, "glGenRenderbuffers");
    gl(m, "glBindRenderbuffer", &[GL_RENDERBUFFER, rb], &[]);
    let ok = objc::send(
        m,
        ctx,
        "renderbufferStorage:fromDrawable:",
        &[GL_RENDERBUFFER, layer],
    )
    .unwrap();
    assert_eq!(ok, 1);
    gl(
        m,
        "glFramebufferRenderbuffer",
        &[GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_RENDERBUFFER, rb],
        &[],
    );
    let size = mem::alloc(8);
    gl(
        m,
        "glGetRenderbufferParameteriv",
        &[GL_RENDERBUFFER, 0x8D42, size],
        &[],
    );
    gl(
        m,
        "glGetRenderbufferParameteriv",
        &[GL_RENDERBUFFER, 0x8D43, size + 4],
        &[],
    );
    // SAFETY: written above.
    let (w, h) = unsafe {
        (
            cerise_abi::mem::read::<i32>(size),
            cerise_abi::mem::read::<i32>(size + 4),
        )
    };
    assert_eq!((w, h), (4, 2));
    // Green over the bottom row only.
    gl(m, "glClearColor", &[], &[0.0, 1.0, 0.0, 1.0]);
    gl(m, "glClear", &[GL_COLOR_BUFFER_BIT], &[]);
    gl(m, "glEnable", &[0x0C11], &[]); // GL_SCISSOR_TEST
    gl(m, "glScissor", &[0, 1, 4, 1], &[]);
    gl(m, "glClearColor", &[], &[1.0, 0.0, 0.0, 1.0]);
    gl(m, "glClear", &[GL_COLOR_BUFFER_BIT], &[]);
    assert_eq!(
        objc::send(m, ctx, "presentRenderbuffer:", &[GL_RENDERBUFFER]).unwrap(),
        1
    );
    let contents = objc::send(m, layer, "contents", &[]).unwrap();
    assert_ne!(contents, 0);
    let base = objc::send(m, contents, "baseAddress", &[]).unwrap();
    // SAFETY: a 4 x 2 RGBA surface.
    let px = unsafe { std::slice::from_raw_parts(base as *const [u8; 4], 8) };
    // The top row on screen is GL's row 1: red.
    assert_eq!(px[0], [255, 0, 0, 255]);
    assert_eq!(px[4], [0, 255, 0, 255]);
    let _ = foundation::nsobject();
}

#[test]
fn es2_draws_points_with_point_coords_and_lines() {
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    let _ctx = context(m, 2);
    framebuffer(m, 8, 8, false, "");
    gl(m, "glClearColor", &[], &[0.0, 0.0, 0.0, 1.0]);
    gl(m, "glClear", &[GL_COLOR_BUFFER_BIT], &[]);
    program(
        m,
        "attribute vec2 pos; void main() { gl_PointSize = 4.0; gl_Position = vec4(pos, 0.0, 1.0); }",
        "precision mediump float; void main() { gl_FragColor = vec4(gl_PointCoord, 0.0, 1.0); }",
        &[("pos", 0)],
    );
    let centre = bytes(&[0.0f32, 0.0]);
    gl(
        m,
        "glVertexAttribPointer",
        &[0, 2, GL_FLOAT, 0, 0, centre],
        &[],
    );
    gl(m, "glEnableVertexAttribArray", &[0], &[]);
    gl(m, "glDrawArrays", &[0, 0, 1], &[]); // GL_POINTS
    no_error(m);
    let px = read_pixels(m, 8, 8);
    // The point covers columns and rows 2 to 5; t runs down from its top.
    assert!(near(px[5 * 8 + 2], [32, 32, 0, 255]), "{:?}", px[5 * 8 + 2]);
    assert!(
        near(px[2 * 8 + 5], [223, 223, 0, 255]),
        "{:?}",
        px[2 * 8 + 5]
    );
    assert_eq!(px[8 + 1], [0, 0, 0, 255]);

    program(
        m,
        "attribute vec2 pos; void main() { gl_Position = vec4(pos, 0.0, 1.0); }",
        "void main() { gl_FragColor = vec4(1.0); }",
        &[("pos", 0)],
    );
    gl(m, "glClear", &[GL_COLOR_BUFFER_BIT], &[]);
    // Along the middle of row 1.
    let line = bytes(&[-1.0f32, -0.625, 1.0, -0.625]);
    gl(
        m,
        "glVertexAttribPointer",
        &[0, 2, GL_FLOAT, 0, 0, line],
        &[],
    );
    gl(m, "glDrawArrays", &[1, 0, 2], &[]); // GL_LINES
    let px = read_pixels(m, 8, 8);
    for x in 0..8 {
        assert_eq!(px[8 + x], [255; 4], "{x}");
        assert_eq!(px[x], [0, 0, 0, 255], "{x}");
        assert_eq!(px[16 + x], [0, 0, 0, 255], "{x}");
    }
}

/// A point sprite's texture runs like `gl_PointCoord`: its first row
/// (t = 0) at the top of the point.
#[test]
fn es1_point_sprites_put_the_first_row_at_the_top() {
    const GL_POINT_SPRITE_OES: u64 = 0x8861;
    const GL_COORD_REPLACE_OES: u64 = 0x8862;
    const GL_REPLACE: u64 = 0x1E01;
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    let _ctx = context(m, 1);
    framebuffer(m, 8, 8, false, "OES");
    gl(m, "glClearColor", &[], &[0.0, 0.0, 0.0, 1.0]);
    gl(m, "glClear", &[GL_COLOR_BUFFER_BIT], &[]);
    let tex = gen(m, "glGenTextures");
    gl(m, "glBindTexture", &[GL_TEXTURE_2D, tex], &[]);
    for p in [GL_TEXTURE_MIN_FILTER, GL_TEXTURE_MAG_FILTER] {
        gl(m, "glTexParameteri", &[GL_TEXTURE_2D, p, GL_NEAREST], &[]);
    }
    // 1 x 2: red in the first row, blue in the second.
    let pixels = bytes(&[255u8, 0, 0, 255, 0, 0, 255, 255]);
    // SAFETY: the stack holds the ninth argument.
    unsafe { cerise_abi::mem::write::<u64>(m.sp, pixels) };
    gl(
        m,
        "glTexImage2D",
        &[
            GL_TEXTURE_2D,
            0,
            GL_RGBA,
            1,
            2,
            0,
            GL_RGBA,
            GL_UNSIGNED_BYTE,
        ],
        &[],
    );
    gl(m, "glEnable", &[GL_TEXTURE_2D], &[]);
    gl(m, "glEnable", &[GL_POINT_SPRITE_OES], &[]);
    gl(
        m,
        "glTexEnvi",
        &[GL_POINT_SPRITE_OES, GL_COORD_REPLACE_OES, 1],
        &[],
    );
    gl(
        m,
        "glTexEnvi",
        &[GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_REPLACE],
        &[],
    );
    gl(m, "glPointSize", &[], &[8.0]);
    let centre = bytes(&[0.0f32, 0.0]);
    gl(m, "glEnableClientState", &[GL_VERTEX_ARRAY], &[]);
    gl(m, "glVertexPointer", &[2, GL_FLOAT, 0, centre], &[]);
    gl(m, "glDrawArrays", &[0, 0, 1], &[]); // GL_POINTS
    no_error(m);
    let px = read_pixels(m, 8, 8);
    // glReadPixels rows are bottom-up: row 7 is the top.
    assert_eq!(px[7 * 8 + 3], [255, 0, 0, 255]);
    assert_eq!(px[3], [0, 0, 255, 255]);
}
