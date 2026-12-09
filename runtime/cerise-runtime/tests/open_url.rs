//! Opens URLs in a scene-based app as `simctl openurl` does, and checks
//! they arrive where they do on the iOS 27.2 Simulator: the URL that
//! launches the app in the scene's connection options, and later ones in
//! `scene:openURLContexts:`, each as its `standardizedURL`. The app's
//! classes are host functions, run by a machine that runs only those.

use cerise_abi::{Machine, Result, Trap};
use cerise_runtime::env::{Control, Device, Environment, FrontEnd};
use cerise_runtime::graphics::Frame;
use cerise_runtime::{exports, foundation, objc};

/// What the app saw, in order.
static SEEN: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn note(s: String) {
    SEEN.lock().unwrap().push(s);
}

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

/// Opens one URL before launch and one after the first frame, then stops
/// after the third.
struct Opener {
    frames: u32,
    urls_asked: u32,
}

impl FrontEnd for Opener {
    fn frame(&mut self, _frame: &Frame) -> Control {
        self.frames += 1;
        if self.frames == 3 {
            Control::Exit(0)
        } else {
            Control::Continue
        }
    }

    fn urls(&mut self) -> Vec<String> {
        self.urls_asked += 1;
        match (self.urls_asked, self.frames) {
            (1, 0) => vec!["helloexpo://?__expo_url=http%3A%2F%2F10.0.0.2%3A8081".into()],
            (_, 1) if self.urls_asked < 10 => {
                self.urls_asked = 10;
                vec!["helloexpo://expo-development-client/?url=x".into()]
            }
            _ => Vec::new(),
        }
    }
}

fn call(m: &mut dyn Machine, symbol: &str, x: &[u64]) -> Result<u64> {
    let addr = exports::lookup(symbol).unwrap().address();
    m.call(addr, x, &[])?;
    Ok(m.x(0))
}

/// "N url,sourceApplication,annotation,openInPlace;..." for a set of
/// UIOpenURLContexts.
fn describe(m: &mut dyn Machine, contexts: u64) -> Result<String> {
    let all = objc::send(m, contexts, "allObjects", &[])?;
    let n = objc::send(m, all, "count", &[])?;
    let mut out = format!("{n}");
    for i in 0..n {
        let c = objc::send(m, all, "objectAtIndex:", &[i])?;
        let url = objc::send(m, c, "URL", &[])?;
        let s = objc::send(m, url, "absoluteString", &[])?;
        let options = objc::send(m, c, "options", &[])?;
        let source = objc::send(m, options, "sourceApplication", &[])?;
        let annotation = objc::send(m, options, "annotation", &[])?;
        let in_place = objc::send(m, options, "openInPlace", &[])? & 0xff;
        out += &format!(
            " {},{source},{annotation},{in_place}",
            foundation::string_value(s).unwrap_or_default()
        );
    }
    Ok(out)
}

const INFO: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
  <key>CFBundleURLTypes</key><array><dict>
    <key>CFBundleURLSchemes</key><array><string>helloexpo</string></array>
  </dict></array>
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
fn urls_reach_the_scene_as_on_the_simulator() {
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
        Box::new(Opener {
            frames: 0,
            urls_asked: 0,
        }),
    ));
    let responder = objc::class_named("UIResponder").unwrap();
    let app_delegate = objc::define_class("AppDelegate", Some(responder), false);
    objc::add_method(
        app_delegate,
        "application:didFinishLaunchingWithOptions:",
        |m| {
            note(format!("didFinishLaunching options={}", m.x(3)));
            m.set_x(0, 1);
            Ok(())
        },
    );
    // Not called for a scene-based app.
    objc::add_method(app_delegate, "application:openURL:options:", |m| {
        note("application:openURL:options:".into());
        m.set_x(0, 1);
        Ok(())
    });
    let scene_delegate = objc::define_class("SceneDelegate", Some(responder), false);
    objc::add_method(scene_delegate, "scene:willConnectToSession:options:", |m| {
        let options = m.x(4);
        let contexts = objc::send(m, options, "URLContexts", &[])?;
        let d = describe(m, contexts)?;
        note(format!("willConnect {d}"));
        Ok(())
    });
    objc::add_method(scene_delegate, "scene:openURLContexts:", |m| {
        let (scene, contexts) = (m.x(2), m.x(3));
        let state = objc::send(m, scene, "activationState", &[])?;
        let d = describe(m, contexts)?;
        note(format!("openURLContexts {d} state={state}"));
        Ok(())
    });

    let mut m = HostOnly::default();
    let name = foundation::string("AppDelegate");
    let result = call(&mut m, "_UIApplicationMain", &[0, 0, 0, name]);
    assert_eq!(result, Err(Trap::Exit(0)));
    assert_eq!(
        *SEEN.lock().unwrap(),
        [
            "didFinishLaunching options=0",
            "willConnect 1 helloexpo:///?__expo_url=http%3A%2F%2F10.0.0.2%3A8081,0,0,0",
            "openURLContexts 1 helloexpo://expo-development-client/?url=x,0,0,0 state=0",
        ]
    );
}
