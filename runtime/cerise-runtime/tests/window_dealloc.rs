//! A window the app lets go of leaves its scene, as on iOS, where a scene
//! holds its windows weakly: the run loop then draws only the windows that
//! are still alive.

use cerise_abi::{Machine, Result, Trap};
use cerise_runtime::env::{Control, Device, Environment, FrontEnd};
use cerise_runtime::graphics::Frame;
use cerise_runtime::{exports, foundation, objc};

/// The scene's window count after each step.
static COUNTS: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());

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

/// Stops after the third frame.
struct Frames(u32);

impl FrontEnd for Frames {
    fn frame(&mut self, _frame: &Frame) -> Control {
        self.0 += 1;
        if self.0 == 3 {
            Control::Exit(0)
        } else {
            Control::Continue
        }
    }
}

fn call(m: &mut dyn Machine, symbol: &str, x: &[u64]) -> Result<u64> {
    let addr = exports::lookup(symbol).unwrap().address();
    m.call(addr, x, &[])?;
    Ok(m.x(0))
}

fn window_count(m: &mut dyn Machine, scene: u64) -> Result<u64> {
    let windows = objc::send(m, scene, "windows", &[])?;
    objc::send(m, windows, "count", &[])
}

const INFO: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
  <key>UIApplicationSceneManifest</key><dict>
    <key>UISceneConfigurations</key><dict>
      <key>UIWindowSceneSessionRoleApplication</key><array><dict>
        <key>UISceneConfigurationName</key><string>Default Configuration</string>
        <key>UISceneDelegateClassName</key><string>SceneDelegate</string>
      </dict></array>
    </dict>
  </dict>
</dict></plist>"#;

#[test]
fn a_released_window_leaves_its_scene() {
    cerise_runtime::start(Environment::with_front_end(
        Device {
            name: "Test".into(),
            width: 402.0,
            height: 874.0,
            scale: 3.0,
            safe_area: [62.0, 0.0, 34.0, 0.0],
        },
        plist::from_bytes(INFO).unwrap(),
        "/nonexistent".into(),
        Box::new(Frames(0)),
    ));
    let responder = objc::class_named("UIResponder").unwrap();
    objc::define_class("AppDelegate", Some(responder), false);
    let scene_delegate = objc::define_class("SceneDelegate", Some(responder), false);
    objc::add_method(scene_delegate, "scene:willConnectToSession:options:", |m| {
        let scene = m.x(2);
        let cls = objc::class_named("UIWindow").unwrap();
        let window = objc::send(m, cls, "alloc", &[])?;
        let window = objc::send(m, window, "initWithWindowScene:", &[scene])?;
        objc::send(m, window, "makeKeyAndVisible", &[])?;
        // In its own pool, so the `windows` array doesn't keep it alive.
        let token = objc::pool_push();
        let shown = window_count(m, scene)?;
        objc::pool_pop(m, token)?;
        objc::release(m, window)?;
        let after = window_count(m, scene)?;
        COUNTS.lock().unwrap().extend([shown, after]);
        Ok(())
    });

    let mut m = HostOnly::default();
    let name = foundation::string("AppDelegate");
    let result = call(&mut m, "_UIApplicationMain", &[0, 0, 0, name]);
    // The run loop draws three frames without touching the freed window.
    assert_eq!(result, Err(Trap::Exit(0)));
    assert_eq!(*COUNTS.lock().unwrap(), [1, 0]);
}
