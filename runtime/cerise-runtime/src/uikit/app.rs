//! `UIApplicationMain`, `UIApplication` and the scene life cycle
//! (`UIScene`, `UIWindowScene`, `UISceneSession`, `UISceneConfiguration`,
//! `UISceneConnectionOptions`), and the main run loop.
//!
//! Launch order, from Apple's documentation of the app and scene life
//! cycles:
//!
//! 1. `application:willFinishLaunchingWithOptions:`
//! 2. `application:didFinishLaunchingWithOptions:`
//! 3. `application:configurationForConnectingSceneSession:options:`, then the
//!    scene and its delegate are created from the matching configuration in
//!    the Info.plist `UIApplicationSceneManifest`
//! 4. `scene:willConnectToSession:options:`
//! 5. `sceneWillEnterForeground:`, then `sceneDidBecomeActive:`
//! 6. the run loop: layout, `viewWillAppear:`, draw, `viewDidAppear:`
//!
//! An app without a scene manifest, allowed for apps built before the
//! iOS 27 SDK, gets one window scene without a delegate instead, connected
//! before step 1. Its windows join that scene, and after step 2 the app
//! delegate hears `applicationDidBecomeActive:` in place of steps 3 to 5.

use crate::process::Cell;

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::{bool_arg, ret, ret_bool, ret_f, store_strong, view};
use crate::env::{self, Control};
use crate::foundation;
use crate::graphics::{Frame, Point, Rect, Size};
use crate::objc::{self, Class, Id, Payload};
use crate::uikit::style;

/// `UIWindowSceneSessionRoleApplication`.
pub const ROLE_APPLICATION: &str = "UIWindowSceneSessionRoleApplication";
/// `UIWindowSceneSessionRoleExternalDisplayNonInteractive`.
pub const ROLE_EXTERNAL_DISPLAY: &str = "UIWindowSceneSessionRoleExternalDisplayNonInteractive";

// UISceneActivationState
const FOREGROUND_ACTIVE: i64 = 0;
const FOREGROUND_INACTIVE: i64 = 1;
const UNATTACHED: i64 = -1;

#[derive(Default)]
struct AppData {
    delegate: Id,
    scenes: Vec<Id>,
    sessions: Vec<Id>,
    /// The scene UIKit gives an app that doesn't adopt scenes, which its
    /// windows join without naming it. One of `scenes`.
    implicit_scene: Id,
    idle_timer_disabled: bool,
}

impl Payload for AppData {
    fn references(&self) -> Vec<Id> {
        self.scenes.iter().chain(&self.sessions).copied().collect()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

struct SceneData {
    session: Id,
    delegate: Id,
    /// Unretained; windows remove themselves.
    windows: Vec<Id>,
    activation: i64,
    title: Id,
}

impl Default for SceneData {
    fn default() -> Self {
        SceneData {
            session: 0,
            delegate: 0,
            windows: Vec::new(),
            activation: UNATTACHED,
            title: 0,
        }
    }
}

impl Payload for SceneData {
    fn references(&self) -> Vec<Id> {
        vec![self.session, self.delegate, self.title]
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default)]
struct SessionData {
    role: Id,
    configuration: Id,
    /// Unretained.
    scene: Id,
    persistent_id: Id,
}

impl Payload for SessionData {
    fn references(&self) -> Vec<Id> {
        vec![self.role, self.configuration, self.persistent_id]
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default, Clone)]
struct ConfigData {
    name: Id,
    role: Id,
    scene_class: Class,
    delegate_class: Class,
}

impl Payload for ConfigData {
    fn references(&self) -> Vec<Id> {
        vec![self.name, self.role]
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Clone, Copy)]
struct Classes {
    application: Class,
    window_scene: Class,
    session: Class,
    configuration: Class,
    options: Class,
}

crate::process_local! {
    static CLASSES: crate::process::Cell<Option<Classes>> = const { crate::process::Cell::new(None) };
}

fn classes() -> Classes {
    CLASSES.with(|c| c.get()).expect("UIKit not set up")
}

crate::process_local! {
    static SHARED_APP: Cell<Id> = const { Cell::new(0) };
}

/// The string object for a session role constant.
pub fn role_string(role: &str) -> Id {
    crate::process_local! {
        static ROLES: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    }
    let (app, external) = ROLES.with(|r| {
        if r.get().0 == 0 {
            r.set((
                foundation::static_string(ROLE_APPLICATION),
                foundation::static_string(ROLE_EXTERNAL_DISPLAY),
            ));
        }
        r.get()
    });
    if role == ROLE_EXTERNAL_DISPLAY {
        external
    } else {
        app
    }
}

pub(crate) fn scene_add_window(scene: Id, window: Id) {
    objc::payload(scene, |s: &mut SceneData| {
        if !s.windows.contains(&window) {
            s.windows.push(window);
        }
    });
}

pub(crate) fn scene_remove_window(scene: Id, window: Id) {
    objc::payload(scene, |s: &mut SceneData| {
        s.windows.retain(|&w| w != window)
    });
}

pub(crate) fn scene_windows(scene: Id) -> Vec<Id> {
    objc::try_payload(scene, |s: &mut SceneData| s.windows.clone()).unwrap_or_default()
}

fn app_scenes() -> Vec<Id> {
    let app = SHARED_APP.with(Cell::get);
    if app == 0 {
        return Vec::new();
    }
    objc::payload(app, |a: &mut AppData| a.scenes.clone())
}

/// Visible windows of every connected scene, back to front.
pub fn visible_windows() -> Vec<Id> {
    app_scenes()
        .into_iter()
        .flat_map(scene_windows)
        .filter(|&w| !view::view(w, |v| v.hidden))
        .collect()
}

// ---- UIApplication ---------------------------------------------------------

/// The `UIApplication`, once it exists.
pub(crate) fn shared_application() -> Id {
    SHARED_APP.with(Cell::get)
}

fn app_shared(m: &mut dyn Machine) -> Result<()> {
    ret(m, SHARED_APP.with(Cell::get))
}

fn app_init(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if SHARED_APP.with(Cell::get) != 0 {
        return Err(Trap::Crash(
            "There can only be one UIApplication instance.".into(),
        ));
    }
    objc::payload(obj, |_: &mut AppData| ());
    SHARED_APP.with(|a| a.set(obj));
    ret(m, obj)
}

fn app_delegate(m: &mut dyn Machine) -> Result<()> {
    let d = objc::payload(m.x(0), |a: &mut AppData| a.delegate);
    ret(m, d)
}

fn app_set_delegate(m: &mut dyn Machine) -> Result<()> {
    let d = m.x(2);
    objc::payload(m.x(0), |a: &mut AppData| a.delegate = d);
    Ok(())
}

fn app_windows(m: &mut dyn Machine) -> Result<()> {
    let windows: Vec<Id> = app_scenes().into_iter().flat_map(scene_windows).collect();
    ret(m, foundation::array(&windows))
}

fn app_connected_scenes(m: &mut dyn Machine) -> Result<()> {
    ret(m, foundation::set(&app_scenes()))
}

fn app_open_sessions(m: &mut dyn Machine) -> Result<()> {
    let sessions = objc::payload(m.x(0), |a: &mut AppData| a.sessions.clone());
    ret(m, foundation::set(&sessions))
}

fn app_idle_timer_disabled(m: &mut dyn Machine) -> Result<()> {
    let v = objc::payload(m.x(0), |a: &mut AppData| a.idle_timer_disabled);
    ret_bool(m, v)
}

fn app_set_idle_timer_disabled(m: &mut dyn Machine) -> Result<()> {
    let v = bool_arg(m, 2);
    objc::payload(m.x(0), |a: &mut AppData| a.idle_timer_disabled = v);
    Ok(())
}

/// `UIApplicationState`: active (0) while a scene is in the foreground
/// and active, inactive (1) while launching or with scenes only inactive,
/// background (2) otherwise.
fn app_state(m: &mut dyn Machine) -> Result<()> {
    let states: Vec<i64> = app_scenes()
        .into_iter()
        .map(|s| objc::payload(s, |d: &mut SceneData| d.activation))
        .collect();
    let state = if states.contains(&0) {
        0
    } else if states.is_empty() || states.contains(&1) {
        1
    } else {
        2
    };
    ret(m, state)
}

fn app_key_window(m: &mut dyn Machine) -> Result<()> {
    let key = app_scenes()
        .into_iter()
        .flat_map(scene_windows)
        .find(|&w| view::view(w, |v| v.window.as_ref().is_some_and(|d| d.key)));
    ret(m, key.unwrap_or(0))
}

/// `-openURL:options:completionHandler:`: nothing handles other apps' URLs
/// here, so the completion handler hears NO.
fn app_open_url(m: &mut dyn Machine) -> Result<()> {
    let handler = m.x(4);
    if handler != 0 {
        crate::blocks::invoke(m, handler, &[0])?;
    }
    Ok(())
}

fn app_begin_background_task(m: &mut dyn Machine) -> Result<()> {
    crate::process_local! {
        static NEXT: std::sync::atomic::AtomicU64 = const { std::sync::atomic::AtomicU64::new(1) };
    }
    let id = NEXT.with(|n| n.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    ret(m, id)
}

// ---- Scenes ------------------------------------------------------------------

fn unavailable(m: &mut dyn Machine) -> Result<()> {
    let (obj, sel) = (m.x(0), m.x(1));
    Err(Trap::Crash(format!(
        "-[{} {}] is unavailable",
        objc::class_name(objc::isa(obj)),
        objc::sel_name(sel)
    )))
}

fn scene_init(m: &mut dyn Machine) -> Result<()> {
    let (obj, session) = (m.x(0), m.x(2));
    objc::retain(session);
    objc::payload(obj, |s: &mut SceneData| s.session = session);
    objc::payload(session, |s: &mut SessionData| s.scene = obj);
    ret(m, obj)
}

fn scene_session(m: &mut dyn Machine) -> Result<()> {
    let s = objc::payload(m.x(0), |s: &mut SceneData| s.session);
    ret(m, s)
}

fn scene_delegate(m: &mut dyn Machine) -> Result<()> {
    let d = objc::payload(m.x(0), |s: &mut SceneData| s.delegate);
    ret(m, d)
}

fn scene_set_delegate(m: &mut dyn Machine) -> Result<()> {
    let (obj, d) = (m.x(0), m.x(2));
    let old = objc::payload(obj, |s: &mut SceneData| store_strong(&mut s.delegate, d));
    objc::release(m, old)
}

fn scene_activation_state(m: &mut dyn Machine) -> Result<()> {
    let a = objc::payload(m.x(0), |s: &mut SceneData| s.activation);
    ret(m, a as u64)
}

fn scene_title(m: &mut dyn Machine) -> Result<()> {
    let mut t = objc::payload(m.x(0), |s: &mut SceneData| s.title);
    if t == 0 {
        t = foundation::string("");
    }
    ret(m, t)
}

fn scene_set_title(m: &mut dyn Machine) -> Result<()> {
    let (obj, title) = (m.x(0), m.x(2));
    let copy = if title == 0 {
        0
    } else {
        objc::send(m, title, "copy", &[])?
    };
    let old = objc::payload(obj, |s: &mut SceneData| {
        std::mem::replace(&mut s.title, copy)
    });
    objc::release(m, old)
}

fn window_scene_screen(m: &mut dyn Machine) -> Result<()> {
    ret(m, style::main_screen())
}

fn window_scene_windows(m: &mut dyn Machine) -> Result<()> {
    let w = scene_windows(m.x(0));
    ret(m, foundation::array(&w))
}

fn window_scene_key_window(m: &mut dyn Machine) -> Result<()> {
    let key = scene_windows(m.x(0))
        .into_iter()
        .find(|&w| view::view(w, |v| v.window.as_ref().is_some_and(|d| d.key)));
    ret(m, key.unwrap_or(0))
}

fn session_scene(m: &mut dyn Machine) -> Result<()> {
    let s = objc::payload(m.x(0), |s: &mut SessionData| s.scene);
    ret(m, s)
}

fn session_role(m: &mut dyn Machine) -> Result<()> {
    let r = objc::payload(m.x(0), |s: &mut SessionData| s.role);
    ret(m, r)
}

fn session_configuration(m: &mut dyn Machine) -> Result<()> {
    let c = objc::payload(m.x(0), |s: &mut SessionData| s.configuration);
    ret(m, c)
}

fn session_persistent_id(m: &mut dyn Machine) -> Result<()> {
    let p = objc::payload(m.x(0), |s: &mut SessionData| s.persistent_id);
    ret(m, p)
}

fn config(obj: Id) -> ConfigData {
    objc::payload(obj, |c: &mut ConfigData| c.clone())
}

fn config_with_name(m: &mut dyn Machine) -> Result<()> {
    let (cls, name, role) = (m.x(0), m.x(2), m.x(3));
    let obj = objc::send(m, cls, "alloc", &[])?;
    let obj = objc::send(m, obj, "initWithName:sessionRole:", &[name, role])?;
    ret(m, objc::autorelease(obj))
}

fn config_init(m: &mut dyn Machine) -> Result<()> {
    let (obj, name, role) = (m.x(0), m.x(2), m.x(3));
    let name = if name == 0 {
        0
    } else {
        objc::send(m, name, "copy", &[])?
    };
    objc::retain(role);
    objc::payload(obj, |c: &mut ConfigData| {
        c.name = name;
        c.role = role;
    });
    ret(m, obj)
}

fn config_name(m: &mut dyn Machine) -> Result<()> {
    let n = config(m.x(0)).name;
    ret(m, n)
}

fn config_role(m: &mut dyn Machine) -> Result<()> {
    let r = config(m.x(0)).role;
    ret(m, r)
}

fn config_scene_class(m: &mut dyn Machine) -> Result<()> {
    let c = config(m.x(0)).scene_class;
    ret(m, c)
}

fn config_set_scene_class(m: &mut dyn Machine) -> Result<()> {
    let c = m.x(2);
    objc::payload(m.x(0), |d: &mut ConfigData| d.scene_class = c);
    Ok(())
}

fn config_delegate_class(m: &mut dyn Machine) -> Result<()> {
    let c = config(m.x(0)).delegate_class;
    ret(m, c)
}

fn config_set_delegate_class(m: &mut dyn Machine) -> Result<()> {
    let c = m.x(2);
    objc::payload(m.x(0), |d: &mut ConfigData| d.delegate_class = c);
    Ok(())
}

fn new_config(data: ConfigData) -> Id {
    let obj = objc::create_instance(classes().configuration);
    objc::retain(data.name);
    objc::retain(data.role);
    objc::payload(obj, |c: &mut ConfigData| *c = data);
    obj
}

fn config_copy(m: &mut dyn Machine) -> Result<()> {
    let data = config(m.x(0));
    ret(m, new_config(data))
}

// ---- Launch ------------------------------------------------------------------

/// A scene configuration from the Info.plist scene manifest.
#[derive(Debug, Clone, PartialEq)]
pub struct ManifestEntry {
    pub name: Option<String>,
    pub delegate_class: Option<String>,
    pub scene_class: Option<String>,
    pub storyboard: Option<String>,
}

/// The configurations the Info.plist declares for `role`.
pub fn manifest_entries(info: &plist::Dictionary, role: &str) -> Option<Vec<ManifestEntry>> {
    let manifest = info.get("UIApplicationSceneManifest")?.as_dictionary()?;
    let configs = manifest
        .get("UISceneConfigurations")
        .and_then(|c| c.as_dictionary());
    let entries = configs
        .and_then(|c| c.get(role))
        .and_then(|r| r.as_array())
        .cloned()
        .unwrap_or_default();
    let field =
        |d: &plist::Dictionary, k: &str| d.get(k).and_then(|v| v.as_string()).map(str::to_owned);
    Some(
        entries
            .iter()
            .filter_map(|e| e.as_dictionary())
            .map(|d| ManifestEntry {
                name: field(d, "UISceneConfigurationName"),
                delegate_class: field(d, "UISceneDelegateClassName"),
                scene_class: field(d, "UISceneClassName"),
                storyboard: field(d, "UISceneStoryboardFile"),
            })
            .collect(),
    )
}

fn class_for(name: &str) -> Result<Class> {
    objc::class_named(name).ok_or_else(|| {
        Trap::Crash(format!(
            "class {name} named in the scene manifest does not exist"
        ))
    })
}

/// A new application session and the options it connects with, both
/// retained.
fn new_session() -> (Id, Id) {
    let session = objc::create_instance(classes().session);
    let persistent_id = foundation::new_string("00000000-0000-4000-8000-000000000001");
    objc::payload(session, |s: &mut SessionData| {
        s.role = role_string(ROLE_APPLICATION);
        s.persistent_id = persistent_id;
    });
    (session, objc::create_instance(classes().options))
}

/// Creates a scene of `class` for `session` and adds it to the app's
/// connected scenes, inactive. Returns it unretained: the app keeps it.
fn add_scene(m: &mut dyn Machine, app: Id, class: Class, session: Id, options: Id) -> Result<Id> {
    let scene = objc::send(m, class, "alloc", &[])?;
    let scene = objc::send(
        m,
        scene,
        "initWithSession:connectionOptions:",
        &[session, options],
    )?;
    objc::payload(scene, |s: &mut SceneData| {
        s.activation = FOREGROUND_INACTIVE
    });
    objc::payload(app, |a: &mut AppData| {
        a.scenes.push(scene);
        a.sessions.push(objc::retain(session));
    });
    Ok(scene)
}

/// Creates the session, scene and scene delegate for a new scene and tells
/// the delegate it connected.
fn connect_scene(
    m: &mut dyn Machine,
    app: Id,
    delegate: Id,
    info: &plist::Dictionary,
) -> Result<()> {
    let role = role_string(ROLE_APPLICATION);
    let entries = manifest_entries(info, ROLE_APPLICATION).unwrap_or_default();
    let (session, options) = new_session();

    // Ask the app delegate which configuration to use.
    let mut chosen = ConfigData {
        role,
        ..Default::default()
    };
    let requested = objc::send_if_responds(
        m,
        delegate,
        "application:configurationForConnectingSceneSession:options:",
        &[app, session, options],
    )?
    .unwrap_or(0);
    let requested_name = if requested != 0 {
        let c = config(requested);
        chosen.scene_class = c.scene_class;
        chosen.delegate_class = c.delegate_class;
        foundation::string_value(c.name)
    } else {
        None
    };
    let entry = match &requested_name {
        Some(name) => entries
            .iter()
            .find(|e| e.name.as_deref() == Some(name))
            .cloned(),
        None => entries.first().cloned(),
    };
    if let Some(entry) = &entry {
        if chosen.delegate_class == 0 {
            if let Some(name) = &entry.delegate_class {
                chosen.delegate_class = class_for(name)?;
            }
        }
        if chosen.scene_class == 0 {
            if let Some(name) = &entry.scene_class {
                chosen.scene_class = class_for(name)?;
            }
        }
    }
    if chosen.scene_class == 0 {
        chosen.scene_class = classes().window_scene;
    }
    chosen.name = requested_name
        .as_deref()
        .or(entry.as_ref().and_then(|e| e.name.as_deref()))
        .map(foundation::new_string)
        .unwrap_or(0);
    let configuration = new_config(chosen.clone());
    objc::release(m, chosen.name)?;
    objc::payload(session, |s: &mut SessionData| {
        s.configuration = configuration
    });

    let scene = add_scene(m, app, chosen.scene_class, session, options)?;
    if chosen.delegate_class != 0 {
        let d = objc::send(m, chosen.delegate_class, "alloc", &[])?;
        let d = objc::send(m, d, "init", &[])?;
        objc::send(m, scene, "setDelegate:", &[d])?;
        objc::release(m, d)?;
    }
    let scene_delegate = objc::payload(scene, |s: &mut SceneData| s.delegate);
    // A scene with a storyboard gets a window showing the storyboard's
    // initial view controller, set on its delegate before it connects.
    let storyboard_window = match entry.as_ref().and_then(|e| e.storyboard.clone()) {
        Some(name) if scene_delegate != 0 => storyboard_window(m, scene, scene_delegate, &name)?,
        _ => 0,
    };
    objc::send_if_responds(
        m,
        scene_delegate,
        "scene:willConnectToSession:options:",
        &[scene, session, options],
    )?;
    if storyboard_window != 0 {
        objc::send(m, storyboard_window, "makeKeyAndVisible", &[])?;
        objc::release(m, storyboard_window)?;
    }
    objc::send_if_responds(m, scene_delegate, "sceneWillEnterForeground:", &[scene])?;
    objc::payload(scene, |s: &mut SceneData| s.activation = FOREGROUND_ACTIVE);
    objc::send_if_responds(m, scene_delegate, "sceneDidBecomeActive:", &[scene])?;
    objc::release(m, session)?;
    objc::release(m, options)
}

/// Connects the one window scene UIKit gives an app that doesn't adopt
/// scenes, as iOS does for apps built before iOS 27. It has no delegate:
/// the app's windows join it without naming it, and the app delegate hears
/// the life-cycle events. With a main storyboard (`UIMainStoryboardFile`),
/// the app delegate's `window` shows its initial view controller before
/// launch begins. Returns that window retained, or 0.
fn connect_implicit_scene(
    m: &mut dyn Machine,
    app: Id,
    delegate: Id,
    info: &plist::Dictionary,
) -> Result<Id> {
    let (session, options) = new_session();
    let configuration = new_config(ConfigData {
        role: role_string(ROLE_APPLICATION),
        scene_class: classes().window_scene,
        ..Default::default()
    });
    objc::payload(session, |s: &mut SessionData| {
        s.configuration = configuration
    });
    let scene = add_scene(m, app, classes().window_scene, session, options)?;
    objc::payload(app, |a: &mut AppData| a.implicit_scene = scene);
    objc::release(m, session)?;
    objc::release(m, options)?;
    match info.get("UIMainStoryboardFile").and_then(|v| v.as_string()) {
        Some(name) if delegate != 0 => storyboard_window(m, scene, delegate, name),
        _ => Ok(0),
    }
}

/// The scene windows join without naming one, in an app that doesn't
/// adopt scenes; 0 in one that does.
pub(crate) fn implicit_scene() -> Id {
    let app = SHARED_APP.with(Cell::get);
    if app == 0 {
        return 0;
    }
    objc::payload(app, |a: &mut AppData| a.implicit_scene)
}

/// Makes the window for a scene whose configuration names storyboard
/// `name`, with the storyboard's initial view controller as its root, and
/// gives it to the scene delegate. Returns it retained, or 0 if the
/// delegate has no `window` property or the storyboard no initial
/// controller.
fn storyboard_window(m: &mut dyn Machine, scene: Id, delegate: Id, name: &str) -> Result<Id> {
    if !objc::responds_to(delegate, objc::sel("setWindow:")) {
        return Ok(0);
    }
    let sb = super::nib::storyboard_named(m, name, 0)?;
    if sb == 0 {
        return Err(Trap::Crash(format!(
            "Could not find a storyboard named '{name}' in bundle"
        )));
    }
    let vc = objc::send(m, sb, "instantiateInitialViewController", &[])?;
    if vc == 0 {
        return Ok(0);
    }
    let window_cls = objc::class_named("UIWindow").unwrap_or(0);
    let window = objc::send(m, window_cls, "alloc", &[])?;
    let window = objc::send(m, window, "initWithWindowScene:", &[scene])?;
    objc::send(m, window, "setRootViewController:", &[vc])?;
    objc::send(m, delegate, "setWindow:", &[window])?;
    Ok(window)
}

/// Builds what the screen shows now.
pub fn current_frame() -> Frame {
    let d = env::device();
    let screen = Rect::new(0.0, 0.0, d.width, d.height);
    let mut ops = Vec::new();
    let mut windows = Vec::new();
    for w in visible_windows() {
        view::draw(w, Point::default(), 1.0, Some(screen), &mut ops);
        windows.push(view::snapshot(w, Point::default()));
    }
    Frame {
        size: Size {
            width: d.width,
            height: d.height,
        },
        scale: d.scale,
        ops,
        windows,
    }
}

/// One turn of the main run loop: it runs until `refresh`, then the screen
/// is laid out and drawn. Returns what the front end wants next.
pub fn run_loop_turn(m: &mut dyn Machine, refresh: std::time::Instant) -> Result<Control> {
    // A crash on another thread ends the app, as on iOS.
    if let Some(trap) = crate::process::take_crash() {
        return Err(trap);
    }
    crate::foundation::runloop::service_main_until(m, refresh)?;
    if let Some(trap) = crate::process::take_crash() {
        return Err(trap);
    }
    super::touch::deliver(m, env::take_touches())?;
    let token = objc::pool_push();
    let windows = visible_windows();
    let controllers: Vec<Id> = windows
        .iter()
        .map(|&w| view::window_root_controller(w))
        .filter(|&c| c != 0)
        .collect();
    for &c in &controllers {
        view::will_appear(m, c)?;
    }
    for &w in &windows {
        view::layout(m, w)?;
    }
    for &w in &windows {
        view::display(m, w)?;
    }
    let frame = current_frame();
    objc::pool_pop(m, token)?;
    let control = env::present(&frame);
    let token = objc::pool_push();
    for &c in &controllers {
        view::did_appear(m, c)?;
    }
    objc::pool_pop(m, token)?;
    Ok(control)
}

/// `int UIApplicationMain(int argc, char *argv[], NSString *principalClassName, NSString *delegateClassName)`.
/// Never returns normally; the run ends with [`Trap::Exit`].
pub(crate) fn ui_application_main(m: &mut dyn Machine) -> Result<()> {
    let (principal_name, delegate_name) = (m.x(2), m.x(3));
    let info = env::info();
    let token = objc::pool_push();

    let principal_name = foundation::string_value(principal_name).or_else(|| {
        info.get("NSPrincipalClass")
            .and_then(|v| v.as_string())
            .map(str::to_owned)
    });
    let app_class = match principal_name {
        Some(name) => objc::class_named(&name)
            .ok_or_else(|| Trap::Crash(format!("Unable to instantiate the UIApplication subclass instance. No class named {name} is loaded.")))?,
        None => classes().application,
    };
    let app = objc::send(m, app_class, "alloc", &[])?;
    let app = objc::send(m, app, "init", &[])?;

    // Apps built with the iOS 27 SDK must adopt scenes; older ones keep the
    // app life cycle.
    let adopts_scenes = manifest_entries(&info, ROLE_APPLICATION).is_some();
    if !adopts_scenes && crate::sdk::linked_on_or_after(crate::sdk::IOS_27) {
        return Err(Trap::Crash(
            "the app does not adopt the scene life cycle (no UIApplicationSceneManifest in Info.plist), \
             which apps built with the iOS 27 SDK must"
                .into(),
        ));
    }

    let delegate = match foundation::string_value(delegate_name) {
        Some(name) => {
            let cls = objc::class_named(&name).ok_or_else(|| {
                Trap::Crash(format!("Unable to instantiate the UIApplication delegate instance. No class named {name} is loaded."))
            })?;
            let d = objc::send(m, cls, "alloc", &[])?;
            // UIApplicationMain keeps the delegate alive for the whole run.
            objc::send(m, d, "init", &[])?
        }
        None => 0,
    };
    objc::send(m, app, "setDelegate:", &[delegate])?;
    let main_window = if adopts_scenes {
        0
    } else {
        connect_implicit_scene(m, app, delegate, &info)?
    };
    objc::send_if_responds(
        m,
        delegate,
        "application:willFinishLaunchingWithOptions:",
        &[app, 0],
    )?;
    objc::send_if_responds(
        m,
        delegate,
        "application:didFinishLaunchingWithOptions:",
        &[app, 0],
    )?;
    if adopts_scenes {
        connect_scene(m, app, delegate, &info)?;
    } else {
        if main_window != 0 {
            objc::send(m, main_window, "makeKeyAndVisible", &[])?;
            objc::release(m, main_window)?;
        }
        let scene = implicit_scene();
        objc::payload(scene, |s: &mut SceneData| s.activation = FOREGROUND_ACTIVE);
        objc::send_if_responds(m, delegate, "applicationDidBecomeActive:", &[app])?;
    }
    objc::pool_pop(m, token)?;

    // The first frame is drawn as soon as launch finishes; later ones
    // wait for the next refresh.
    let mut refresh = std::time::Instant::now();
    loop {
        match run_loop_turn(m, refresh)? {
            Control::Continue => {}
            Control::Exit(code) => return Err(Trap::Exit(code)),
        }
        refresh = (refresh + env::refresh_interval()).max(std::time::Instant::now());
    }
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let nsobject = foundation::nsobject();
    let responder = objc::class_named("UIResponder").expect("UIResponder");

    let application = define_class("UIApplication", Some(responder), true);
    cm(application, "sharedApplication", app_shared);
    for (sel, f) in [
        ("init", app_init as HostFn),
        ("delegate", app_delegate),
        ("setDelegate:", app_set_delegate),
        ("windows", app_windows),
        ("connectedScenes", app_connected_scenes),
        ("openSessions", app_open_sessions),
        ("isIdleTimerDisabled", app_idle_timer_disabled),
        ("setIdleTimerDisabled:", app_set_idle_timer_disabled),
        ("applicationState", app_state),
        ("keyWindow", app_key_window),
        ("openURL:options:completionHandler:", app_open_url),
        ("canOpenURL:", |m| ret_bool(m, false)),
        (
            "beginBackgroundTaskWithExpirationHandler:",
            app_begin_background_task,
        ),
        (
            "beginBackgroundTaskWithName:expirationHandler:",
            app_begin_background_task,
        ),
        ("endBackgroundTask:", |_| Ok(())),
        ("backgroundTimeRemaining", |m| ret_f(m, f64::MAX)),
        ("applicationIconBadgeNumber", |m| ret(m, 0)),
        ("setApplicationIconBadgeNumber:", |_| Ok(())),
        ("registerForRemoteNotifications", |_| Ok(())),
        ("unregisterForRemoteNotifications", |_| Ok(())),
        ("isRegisteredForRemoteNotifications", |m| ret_bool(m, false)),
        ("isProtectedDataAvailable", |m| ret_bool(m, true)),
        ("supportsAlternateIcons", |m| ret_bool(m, false)),
        ("alternateIconName", |m| ret(m, 0)),
        ("userInterfaceLayoutDirection", |m| ret(m, 0)),
        ("preferredContentSizeCategory", |m| {
            ret(m, foundation::static_string("UICTContentSizeCategoryL"))
        }),
        ("isStatusBarHidden", |m| ret_bool(m, false)),
        ("statusBarStyle", |m| ret(m, 0)),
        ("statusBarOrientation", |m| ret(m, 1)),
        // Deprecated, as UIStatusBarManager's: the top safe-area inset.
        ("statusBarFrame", |m| {
            let d = env::device();
            super::ret_rect(m, Rect::new(0.0, 0.0, d.width, d.safe_area[0]))
        }),
        ("setStatusBarStyle:animated:", |_| Ok(())),
        ("setStatusBarHidden:withAnimation:", |_| Ok(())),
        ("setNetworkActivityIndicatorVisible:", |_| Ok(())),
        ("sendAction:to:from:forEvent:", |m| ret_bool(m, false)),
        ("beginReceivingRemoteControlEvents", |_| Ok(())),
        ("endReceivingRemoteControlEvents", |_| Ok(())),
    ] {
        im(application, sel, f);
    }

    let scene = define_class("UIScene", Some(responder), true);
    cm(scene, "new", unavailable);
    for (sel, f) in [
        ("init", unavailable as HostFn),
        ("initWithSession:connectionOptions:", scene_init),
        ("session", scene_session),
        ("delegate", scene_delegate),
        ("setDelegate:", scene_set_delegate),
        ("activationState", scene_activation_state),
        ("title", scene_title),
        ("setTitle:", scene_set_title),
    ] {
        im(scene, sel, f);
    }
    let window_scene = define_class("UIWindowScene", Some(scene), true);
    for (sel, f) in [
        ("screen", window_scene_screen as HostFn),
        ("windows", window_scene_windows),
        ("keyWindow", window_scene_key_window),
        // UIInterfaceOrientationPortrait.
        ("interfaceOrientation", |m| ret(m, 1)),
        ("statusBarManager", |m| {
            let cls = objc::class_named("UIStatusBarManager").expect("UIStatusBarManager");
            let obj = objc::create_instance(cls);
            ret(m, objc::autorelease(obj))
        }),
    ] {
        im(window_scene, sel, f);
    }

    // The status bar sits in the top safe-area inset, in the default style.
    let status_bar = define_class("UIStatusBarManager", Some(nsobject), true);
    for (sel, f) in [
        (
            "statusBarFrame",
            (|m: &mut dyn Machine| {
                let d = env::device();
                super::ret_rect(m, Rect::new(0.0, 0.0, d.width, d.safe_area[0]))
            }) as HostFn,
        ),
        ("isStatusBarHidden", |m| ret(m, 0)),
        ("statusBarStyle", |m| ret(m, 0)),
    ] {
        im(status_bar, sel, f);
    }

    // Layout regions name a part of a view's bounds; cerise's views only
    // have the safe area, which every region resolves to.
    let region = objc::class_named("UIViewLayoutRegion")
        .unwrap_or_else(|| define_class("UIViewLayoutRegion", Some(nsobject), true));
    for sel in [
        "safeAreaLayoutRegionWithCornerAdaptation:",
        "marginsLayoutRegionWithCornerAdaptation:",
        "readableContentLayoutRegion",
    ] {
        cm(region, sel, |m| {
            let obj = objc::create_instance(m.x(0));
            ret(m, objc::autorelease(obj))
        });
    }

    let session = define_class("UISceneSession", Some(nsobject), true);
    cm(session, "new", unavailable);
    for (sel, f) in [
        ("init", unavailable as HostFn),
        ("scene", session_scene),
        ("role", session_role),
        ("configuration", session_configuration),
        ("persistentIdentifier", session_persistent_id),
    ] {
        im(session, sel, f);
    }

    let configuration = define_class("UISceneConfiguration", Some(nsobject), true);
    cm(
        configuration,
        "configurationWithName:sessionRole:",
        config_with_name,
    );
    cm(configuration, "new", unavailable);
    for (sel, f) in [
        ("init", unavailable as HostFn),
        ("initWithName:sessionRole:", config_init),
        ("name", config_name),
        ("role", config_role),
        ("sceneClass", config_scene_class),
        ("setSceneClass:", config_set_scene_class),
        ("delegateClass", config_delegate_class),
        ("setDelegateClass:", config_set_delegate_class),
        ("copyWithZone:", config_copy),
    ] {
        im(configuration, sel, f);
    }

    let options = define_class("UISceneConnectionOptions", Some(nsobject), true);
    cm(options, "new", unavailable);
    im(options, "init", unavailable);
    // A launch from the home screen: no URLs, activities or notification.
    im(options, "URLContexts", |m| {
        m.set_x(0, crate::foundation::set(&[]));
        Ok(())
    });
    im(options, "userActivities", |m| {
        m.set_x(0, crate::foundation::set(&[]));
        Ok(())
    });
    for sel in [
        "notificationResponse",
        "shortcutItem",
        "sourceApplication",
        "handoffUserActivityType",
        "cloudKitShareMetadata",
    ] {
        im(options, sel, |m| {
            m.set_x(0, 0);
            Ok(())
        });
    }

    CLASSES.with(|c| {
        c.set(Some(Classes {
            application,
            window_scene,
            session,
            configuration,
            options,
        }))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_scene_manifest() {
        let xml = br#"<?xml version="1.0" encoding="UTF-8"?>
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
        let info: plist::Dictionary = plist::from_bytes(xml).unwrap();
        let entries = manifest_entries(&info, ROLE_APPLICATION).unwrap();
        assert_eq!(
            entries,
            vec![ManifestEntry {
                name: Some("Default Configuration".into()),
                delegate_class: Some("SceneDelegate".into()),
                scene_class: None,
                storyboard: None,
            }]
        );
        assert!(manifest_entries(&plist::Dictionary::new(), ROLE_APPLICATION).is_none());
    }
}
