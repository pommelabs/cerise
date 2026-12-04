//! Runs "Hello, world" apps written against the runtime's classes, one
//! with scenes and one with the older app life cycle, without an arm64
//! CPU: the app's classes are defined with host functions, and a small
//! machine runs host functions only.

use std::sync::Arc as Rc;
use std::sync::Mutex as RefCell;

use cerise_abi::{Machine, Result, Trap};
use cerise_runtime::env::{Control, Device, Environment, FrontEnd};
use cerise_runtime::graphics::{DrawOp, Frame};
use cerise_runtime::{exports, foundation, objc};

/// A machine that can only call host functions.
#[derive(Default)]
struct HostOnly {
    x: [u64; 31],
    d: [f64; 32],
    tail: Option<u64>,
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
        0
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

struct Capture(Rc<RefCell<Vec<Frame>>>);

impl FrontEnd for Capture {
    fn frame(&mut self, frame: &Frame) -> Control {
        self.0.lock().unwrap().push(frame.clone());
        Control::Exit(0)
    }
}

fn call(m: &mut dyn Machine, symbol: &str, x: &[u64]) -> Result<u64> {
    let addr = exports::lookup(symbol).unwrap().address();
    m.call(addr, x, &[])?;
    Ok(m.x(0))
}

fn did_finish(m: &mut dyn Machine) -> Result<()> {
    m.set_x(0, 1);
    Ok(())
}

fn configuration(m: &mut dyn Machine) -> Result<()> {
    let session = m.x(3);
    let role = objc::send(m, session, "role", &[])?;
    let cls = objc::class_named("UISceneConfiguration").unwrap();
    let name = foundation::string("Default Configuration");
    let config = objc::send(m, cls, "configurationWithName:sessionRole:", &[name, role])?;
    m.set_x(0, config);
    Ok(())
}

fn will_connect(m: &mut dyn Machine) -> Result<()> {
    let (this, scene) = (m.x(0), m.x(2));
    let window_cls = objc::class_named("UIWindow").unwrap();
    let window = objc::send(m, window_cls, "alloc", &[])?;
    let window = objc::send(m, window, "initWithWindowScene:", &[scene])?;
    // Keep the window alive, as the scene delegate's `window` property would.
    let _ = this;
    let vc_cls = objc::class_named("ViewController").unwrap();
    let vc = objc::send(m, vc_cls, "alloc", &[])?;
    let vc = objc::send(m, vc, "init", &[])?;
    objc::send(m, window, "setRootViewController:", &[vc])?;
    objc::send(m, window, "makeKeyAndVisible", &[])?;
    Ok(())
}

fn view_did_load(m: &mut dyn Machine) -> Result<()> {
    let this = m.x(0);
    let vc_cls = objc::class_named("UIViewController").unwrap();
    objc::send_super(m, this, vc_cls, "viewDidLoad", &[], &[])?;
    let view = objc::send(m, this, "view", &[])?;
    let white = objc::send(m, objc::class_named("UIColor").unwrap(), "whiteColor", &[])?;
    objc::send(m, view, "setBackgroundColor:", &[white])?;
    objc::send(m, view, "bounds", &[])?;
    let bounds = [m.d(0), m.d(1), m.d(2), m.d(3)];
    let label = objc::send(m, objc::class_named("UILabel").unwrap(), "alloc", &[])?;
    let label = objc::send_f(m, label, "initWithFrame:", &[], &bounds)?;
    objc::send(m, label, "setText:", &[foundation::string("Hello, world")])?;
    objc::send(m, label, "setTextAlignment:", &[1])?;
    let font = objc::send_f(
        m,
        objc::class_named("UIFont").unwrap(),
        "boldSystemFontOfSize:",
        &[],
        &[28.0],
    )?;
    objc::send(m, label, "setFont:", &[font])?;
    objc::send(m, label, "setAutoresizingMask:", &[18])?;
    objc::send(m, view, "addSubview:", &[label])?;
    objc::release(m, label)
}

const INFO: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
  <key>UIApplicationSceneManifest</key><dict>
    <key>UIApplicationSupportsMultipleScenes</key><false/>
    <key>UISceneConfigurations</key><dict>
      <key>UIWindowSceneSessionRoleApplication</key><array><dict>
        <key>UISceneConfigurationName</key><string>Default Configuration</string>
        <key>UISceneDelegateClassName</key><string>SceneDelegate</string>
      </dict></array>
    </dict>
  </dict>
</dict></plist>"#;

fn start(info: &[u8]) -> Rc<RefCell<Vec<Frame>>> {
    let frames = Rc::new(RefCell::new(Vec::new()));
    cerise_runtime::start(Environment::with_front_end(
        Device {
            name: "Test".into(),
            width: 402.0,
            height: 874.0,
            scale: 3.0,
            safe_area: [62.0, 0.0, 34.0, 0.0],
        },
        plist::from_bytes(info).unwrap(),
        "/nonexistent".into(),
        Box::new(Capture(frames.clone())),
    ));
    frames
}

/// Tells the runtime about an app executable built with iOS SDK
/// `major.minor`: a Mach-O header with one `LC_BUILD_VERSION` command.
fn load_executable(major: u32, minor: u32) {
    let words: [u32; 14] = [
        0xfeed_facf, // MH_MAGIC_64
        0x0100_000c, // CPU_TYPE_ARM64
        0,
        2,  // MH_EXECUTE
        1,  // ncmds
        24, // sizeofcmds
        0,
        0,
        0x32, // LC_BUILD_VERSION
        24,
        2, // PLATFORM_IOS
        15 << 16,
        major << 16 | minor << 8,
        0,
    ];
    let header = cerise_runtime::mem::leak(words.len() * 4);
    for (i, w) in words.iter().enumerate() {
        // SAFETY: `header` has room for every word.
        unsafe { *((header as *mut u32).add(i)) = *w };
    }
    cerise_runtime::libsystem::dyld::add_image(cerise_runtime::libsystem::dyld::Image {
        names: vec!["/nonexistent/Hello".into()],
        header,
        slide: 0,
        sections: Vec::new(),
        exports: Default::default(),
    });
}

fn define_view_controller() {
    let vc = objc::define_class(
        "ViewController",
        objc::class_named("UIViewController"),
        false,
    );
    objc::add_method(vc, "viewDidLoad", view_did_load);
}

fn assert_hello_world(frame: &Frame) {
    let window = &frame.windows[0];
    assert_eq!(window.class, "UIWindow");
    let root = &window.subviews[0];
    assert_eq!(root.class, "UIView");
    assert_eq!(root.frame.width, 402.0);
    let label = &root.subviews[0];
    assert_eq!(label.class, "UILabel");
    assert_eq!(label.text.as_deref(), Some("Hello, world"));
    assert_eq!(label.frame, root.frame);
}

#[test]
fn hello_world_draws_a_centred_label_on_white() {
    let frames = start(INFO);
    let responder = objc::class_named("UIResponder").unwrap();
    let app_delegate = objc::define_class("AppDelegate", Some(responder), false);
    objc::add_method(
        app_delegate,
        "application:didFinishLaunchingWithOptions:",
        did_finish,
    );
    objc::add_method(
        app_delegate,
        "application:configurationForConnectingSceneSession:options:",
        configuration,
    );
    let scene_delegate = objc::define_class("SceneDelegate", Some(responder), false);
    objc::add_method(
        scene_delegate,
        "scene:willConnectToSession:options:",
        will_connect,
    );
    define_view_controller();

    let mut m = HostOnly::default();
    let name = foundation::string("AppDelegate");
    let result = call(&mut m, "_UIApplicationMain", &[0, 0, 0, name]);
    assert_eq!(result, Err(Trap::Exit(0)));

    let frames = frames.lock().unwrap();
    let frame = &frames[0];
    assert_hello_world(frame);

    let DrawOp::Fill { color, .. } = &frame.ops[0] else {
        panic!("expected a fill: {:?}", frame.ops)
    };
    assert_eq!(color.r, 1.0);
    let DrawOp::Text { glyphs, .. } = &frame.ops[1] else {
        panic!("expected text: {:?}", frame.ops)
    };
    assert_eq!(glyphs.len(), "Hello, world".len());
    let mid = (glyphs[0].x + glyphs.last().unwrap().x) / 2.0;
    assert!((mid - 201.0).abs() < 20.0, "text is not centred: {mid}");
    assert!(
        (glyphs[0].y - 437.0).abs() < 20.0,
        "baseline is not centred: {}",
        glyphs[0].y
    );
}

// ---- Without scenes ------------------------------------------------------------

const INFO_WITHOUT_SCENES: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Hello</string>
</dict></plist>"#;

/// `application:didFinishLaunchingWithOptions:` of an app without scenes:
/// a window made from a frame, as `UIWindow(frame: UIScreen.main.bounds)`.
fn did_finish_without_scenes(m: &mut dyn Machine) -> Result<()> {
    let window_cls = objc::class_named("UIWindow").unwrap();
    let window = objc::send(m, window_cls, "alloc", &[])?;
    let window = objc::send_f(m, window, "initWithFrame:", &[], &[0.0, 0.0, 402.0, 874.0])?;
    let vc_cls = objc::class_named("ViewController").unwrap();
    let vc = objc::send(m, vc_cls, "alloc", &[])?;
    let vc = objc::send(m, vc, "init", &[])?;
    objc::send(m, window, "setRootViewController:", &[vc])?;
    objc::send(m, window, "makeKeyAndVisible", &[])?;
    m.set_x(0, 1);
    Ok(())
}

static BECAME_ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn did_become_active(m: &mut dyn Machine) -> Result<()> {
    BECAME_ACTIVE.store(true, std::sync::atomic::Ordering::Relaxed);
    let app = m.x(2);
    // Active by now, and the window's scene is the app's one scene.
    assert_eq!(objc::send(m, app, "applicationState", &[])?, 0);
    let scenes = objc::send(m, app, "connectedScenes", &[])?;
    assert_eq!(objc::send(m, scenes, "count", &[])?, 1);
    let window = objc::send(m, app, "keyWindow", &[])?;
    let scene = objc::send(m, window, "windowScene", &[])?;
    assert_eq!(objc::send(m, scenes, "anyObject", &[])?, scene);
    assert_eq!(objc::send(m, scene, "delegate", &[])?, 0);
    objc::send(m, scene, "session", &[]).map(|_| ())?;
    m.set_x(0, 0);
    Ok(())
}

/// Runs the app without scenes, built with iOS SDK `sdk`.
fn run_without_scenes(sdk: (u32, u32)) -> (Result<u64>, Rc<RefCell<Vec<Frame>>>) {
    let frames = start(INFO_WITHOUT_SCENES);
    load_executable(sdk.0, sdk.1);
    let responder = objc::class_named("UIResponder").unwrap();
    let app_delegate = objc::define_class("AppDelegate", Some(responder), false);
    objc::add_method(
        app_delegate,
        "application:didFinishLaunchingWithOptions:",
        did_finish_without_scenes,
    );
    objc::add_method(
        app_delegate,
        "applicationDidBecomeActive:",
        did_become_active,
    );
    define_view_controller();
    let mut m = HostOnly::default();
    let name = foundation::string("AppDelegate");
    (call(&mut m, "_UIApplicationMain", &[0, 0, 0, name]), frames)
}

#[test]
fn an_app_built_with_the_ios_26_sdk_keeps_the_app_life_cycle() {
    let (result, frames) = run_without_scenes((26, 4));
    assert_eq!(result, Err(Trap::Exit(0)));
    assert!(BECAME_ACTIVE.load(std::sync::atomic::Ordering::Relaxed));
    assert_hello_world(&frames.lock().unwrap()[0]);
}

#[test]
fn an_app_built_with_the_ios_27_sdk_must_adopt_scenes() {
    let (result, frames) = run_without_scenes((27, 0));
    let Err(Trap::Crash(message)) = result else {
        panic!("expected a crash: {result:?}")
    };
    assert!(message.contains("iOS 27 SDK"), "{message}");
    assert!(frames.lock().unwrap().is_empty());
}
