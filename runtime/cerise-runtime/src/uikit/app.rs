//! `UIApplicationMain`, `UIApplication` and the scene life cycle
//! (`UIScene`, `UIWindowScene`, `UISceneSession`, `UISceneConfiguration`,
//! `UISceneConnectionOptions`), and the main run loop.
//!
//! Launch order, from Apple's documentation of the app and scene life
//! cycles:
//!
//! 1. `application:willFinishLaunchingWithOptions:`
//! 2. `application:didFinishLaunchingWithOptions:`, or iPhone OS 2's
//!    `applicationDidFinishLaunching:` for a delegate without it
//! 3. `application:configurationForConnectingSceneSession:options:`, then the
//!    scene and its delegate are created from the matching configuration in
//!    the Info.plist `UIApplicationSceneManifest`
//! 4. `scene:willConnectToSession:options:`
//! 5. `sceneWillEnterForeground:`, then `sceneDidBecomeActive:`
//! 6. the run loop: layout, `viewWillAppear:`, draw, `viewDidAppear:`
//!
//! Opening a URL, as `simctl openurl` does, matches the iOS 27.2 Simulator:
//! a URL that launches the app reaches the scene in its connection options'
//! `URLContexts` (the launch options stay nil); one opened while it runs
//! goes to `scene:openURLContexts:`. The app delegate's
//! `application:openURL:options:` is not called for a scene-based app.
//! Each URL is given as `standardizedURL` gives it (`x://?a` arrives as
//! `x:///?a`), and its options have no source application or annotation.

use crate::process::Cell;

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::{bool_arg, ret, ret_bool, ret_f, store_strong, view};
use crate::env::{self, Control};
use crate::foundation;
use crate::foundation::props;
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

/// A `UISceneConnectionOptions`: what the scene was opened for.
#[derive(Default)]
struct OptionsData {
    /// The set of `UIOpenURLContext`s, or 0 for none.
    url_contexts: Id,
}

impl Payload for OptionsData {
    fn references(&self) -> Vec<Id> {
        vec![self.url_contexts]
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// A `UIOpenURLContext`.
#[derive(Default)]
struct UrlContextData {
    url: Id,
    options: Id,
}

impl Payload for UrlContextData {
    fn references(&self) -> Vec<Id> {
        vec![self.url, self.options]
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
    url_context: Class,
    url_options: Class,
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

crate::process_local! {
    /// Windows in no scene, oldest first, held weakly: iPhone OS 3 apps
    /// make theirs with initWithFrame: in applicationDidFinishLaunching:,
    /// and `UIApplication.windows` lists them until they join a scene.
    static SCENELESS: std::sync::Mutex<Vec<Id>> = std::sync::Mutex::new(Vec::new());
}

/// Tracks a window that has no scene, or that has just left one.
pub(crate) fn sceneless_add(window: Id) {
    SCENELESS.with(|w| {
        let mut w = w.lock().unwrap();
        if !w.contains(&window) {
            w.push(window);
        }
    });
}

/// Stops tracking a window that joined a scene or is going away.
pub(crate) fn sceneless_remove(window: Id) {
    SCENELESS.with(|w| w.lock().unwrap().retain(|&x| x != window));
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
/// The windows on screen, back to front: by `windowLevel`, then in the
/// order they were added.
pub fn visible_windows() -> Vec<Id> {
    let mut windows: Vec<Id> = app_scenes()
        .into_iter()
        .flat_map(scene_windows)
        .filter(|&w| !view::view(w, |v| v.hidden))
        .collect();
    windows.sort_by(|&a, &b| view::window_level(a).total_cmp(&view::window_level(b)));
    windows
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
    let mut windows: Vec<Id> = app_scenes().into_iter().flat_map(scene_windows).collect();
    windows.extend(SCENELESS.with(|w| w.lock().unwrap().clone()));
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
/// Whether the app's Info.plist declares an alternate icon `name` under
/// `CFBundleIcons` > `CFBundleAlternateIcons` (or the iPad variant).
fn declares_alternate_icon(m: &mut dyn Machine, name: Id) -> Result<bool> {
    let bundle = objc::class_named("NSBundle").unwrap_or(0);
    let main = objc::send(m, bundle, "mainBundle", &[])?;
    for key in ["CFBundleIcons", "CFBundleIcons~ipad"] {
        let icons = objc::send(
            m,
            main,
            "objectForInfoDictionaryKey:",
            &[foundation::static_string(key)],
        )?;
        if icons == 0 || !objc::is_kind_of(icons, "NSDictionary") {
            continue;
        }
        let alternates = objc::send(
            m,
            icons,
            "objectForKey:",
            &[foundation::static_string("CFBundleAlternateIcons")],
        )?;
        if alternates != 0
            && objc::is_kind_of(alternates, "NSDictionary")
            && objc::send(m, alternates, "objectForKey:", &[name])? != 0
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `setAlternateIconName:completionHandler:`: nil goes back to the primary
/// icon; a name must be one the Info.plist declares, or the handler gets
/// the error iOS gives (NSCocoaErrorDomain, NSFileNoSuchFileError).
fn app_set_alternate_icon(m: &mut dyn Machine) -> Result<()> {
    let (obj, name, handler) = (m.x(0), m.x(2), m.x(3));
    let error = if name == 0 || declares_alternate_icon(m, name)? {
        let copy = if name == 0 {
            0
        } else {
            objc::send(m, name, "copy", &[])?
        };
        props::set_object(m, obj, "_alternateIconName", copy)?;
        objc::release(m, copy)?;
        0
    } else {
        let cls = objc::class_named("NSError").unwrap_or(0);
        objc::send(
            m,
            cls,
            "errorWithDomain:code:userInfo:",
            &[foundation::static_string("NSCocoaErrorDomain"), 4, 0],
        )?
    };
    if handler != 0 {
        crate::blocks::invoke(m, handler, &[error])?;
    }
    Ok(())
}

fn app_open_url(m: &mut dyn Machine) -> Result<()> {
    let handler = m.x(4);
    if handler != 0 {
        crate::blocks::invoke(m, handler, &[0])?;
    }
    Ok(())
}

/// An autoreleased set of `UIOpenURLContext`s for `urls`, each as its
/// `standardizedURL`, with options that name no source application.
/// Strings that are not URLs are left out.
fn url_contexts(m: &mut dyn Machine, urls: &[String]) -> Result<Id> {
    let mut contexts = Vec::new();
    for s in urls {
        if s.is_empty() {
            continue;
        }
        let url = foundation::url::url(s);
        let url = objc::send(m, url, "standardizedURL", &[])?;
        let context = objc::create_instance(classes().url_context);
        let options = objc::create_instance(classes().url_options);
        objc::payload(context, |c: &mut UrlContextData| {
            c.url = objc::retain(url);
            c.options = options;
        });
        contexts.push(context);
    }
    let set = foundation::set(&contexts);
    for c in contexts {
        objc::release(m, c)?;
    }
    Ok(set)
}

/// Gives URLs opened while the app runs to its scene's delegate, as
/// `scene:openURLContexts:`.
fn open_urls(m: &mut dyn Machine, urls: &[String]) -> Result<()> {
    let Some(&scene) = app_scenes().first() else {
        return Ok(());
    };
    let token = objc::pool_push();
    let contexts = url_contexts(m, urls)?;
    let delegate = objc::payload(scene, |s: &mut SceneData| s.delegate);
    if objc::send(m, contexts, "count", &[])? != 0 {
        objc::send_if_responds(m, delegate, "scene:openURLContexts:", &[scene, contexts])?;
    }
    objc::pool_pop(m, token)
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

/// Creates the session, scene and scene delegate for a new scene and tells
/// the delegate it connected.
fn connect_scene(
    m: &mut dyn Machine,
    app: Id,
    delegate: Id,
    info: &plist::Dictionary,
) -> Result<()> {
    let role = role_string(ROLE_APPLICATION);
    let Some(entries) = manifest_entries(info, ROLE_APPLICATION) else {
        return Err(Trap::Crash(
            "the app does not adopt the scene life cycle (no UIApplicationSceneManifest in Info.plist), \
             which iOS 27 requires"
                .into(),
        ));
    };
    let session = objc::create_instance(classes().session);
    let persistent_id = foundation::new_string("00000000-0000-4000-8000-000000000001");
    let options = objc::create_instance(classes().options);
    // The URLs that launched the app, if it was opened for any.
    let launch_urls = env::take_urls();
    if !launch_urls.is_empty() {
        let contexts = url_contexts(m, &launch_urls)?;
        objc::payload(options, |o: &mut OptionsData| {
            o.url_contexts = objc::retain(contexts)
        });
    }
    objc::payload(session, |s: &mut SessionData| {
        s.role = role;
        s.persistent_id = persistent_id;
    });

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

    let scene = objc::send(m, chosen.scene_class, "alloc", &[])?;
    let scene = objc::send(
        m,
        scene,
        "initWithSession:connectionOptions:",
        &[session, options],
    )?;
    objc::payload(app, |a: &mut AppData| {
        a.scenes.push(scene);
        a.sessions.push(objc::retain(session));
    });
    if chosen.delegate_class != 0 {
        let d = objc::send(m, chosen.delegate_class, "alloc", &[])?;
        let d = objc::send(m, d, "init", &[])?;
        objc::send(m, scene, "setDelegate:", &[d])?;
        objc::release(m, d)?;
    }
    let scene_delegate = objc::payload(scene, |s: &mut SceneData| {
        s.activation = FOREGROUND_INACTIVE;
        s.delegate
    });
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

/// The view controller that decides the status bar's `key` (style or
/// hidden): from the top window's root, the one it presents full screen,
/// then the child it names for `key`, as UIKit asks them.
fn status_bar_controller(m: &mut dyn Machine, root: Id, key: &str) -> Result<Id> {
    let mut vc = root;
    for _ in 0..32 {
        let presented = objc::send(m, vc, "presentedViewController", &[])?;
        if presented != 0 {
            // Full screen (0) and over full screen (5) take it over, as
            // do others that ask to capture it.
            let style = objc::send(m, presented, "modalPresentationStyle", &[])?;
            let captures = objc::send_if_responds(
                m,
                presented,
                "modalPresentationCapturesStatusBarAppearance",
                &[],
            )?
            .unwrap_or(0)
                & 0xff
                != 0;
            if style == 0 || style == 5 || captures {
                vc = presented;
                continue;
            }
        }
        let child = objc::send(m, vc, &format!("childViewControllerForStatusBar{key}"), &[])?;
        if child == 0 || child == vc {
            return Ok(vc);
        }
        vc = child;
    }
    Ok(vc)
}

/// Asks the app's view controllers how the status bar should look.
fn update_status_bar(m: &mut dyn Machine, windows: &[Id]) -> Result<()> {
    use super::statusbar::{appearance_for_style, set_appearance, Appearance};
    let Some(root) = windows
        .iter()
        .rev()
        .map(|&w| view::window_root_controller(w))
        .find(|&c| c != 0)
    else {
        set_appearance(Appearance::Dark);
        return Ok(());
    };
    let hider = status_bar_controller(m, root, "Hidden")?;
    if objc::send(m, hider, "prefersStatusBarHidden", &[])? & 0xff != 0 {
        set_appearance(Appearance::Hidden);
        return Ok(());
    }
    let styler = status_bar_controller(m, root, "Style")?;
    let style = objc::send(m, styler, "preferredStatusBarStyle", &[])?;
    // The default style shows light content under the dark appearance.
    let style = if style == 0 && super::traits::controller_style(styler) == super::traits::DARK {
        1
    } else {
        style
    };
    set_appearance(appearance_for_style(style));
    Ok(())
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
    // The keyboard while a field is being edited, then the system's
    // status bar, over the app.
    ops.extend(super::keyboard::ops(d.width, d.height));
    ops.extend(super::statusbar::ops(d.width, d.safe_area[0]));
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
    for text in env::take_text() {
        super::textinput::type_text(m, &text)?;
    }
    let urls = env::take_urls();
    if !urls.is_empty() {
        open_urls(m, &urls)?;
    }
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
        super::presentation::follow_popover_sources(m, w)?;
    }
    for &w in &windows {
        view::display(m, w)?;
    }
    update_status_bar(m, &windows)?;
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
    objc::send_if_responds(
        m,
        delegate,
        "application:willFinishLaunchingWithOptions:",
        &[app, 0],
    )?;
    // iPhone OS 2's applicationDidFinishLaunching: is sent instead to a
    // delegate without application:didFinishLaunchingWithOptions:.
    if delegate != 0
        && !objc::responds_to(
            delegate,
            objc::sel("application:didFinishLaunchingWithOptions:"),
        )
    {
        objc::send_if_responds(m, delegate, "applicationDidFinishLaunching:", &[app])?;
    } else {
        objc::send_if_responds(
            m,
            delegate,
            "application:didFinishLaunchingWithOptions:",
            &[app, 0],
        )?;
    }
    connect_scene(m, app, delegate, &info)?;
    objc::pool_pop(m, token)?;

    // The first frame is drawn as soon as launch finishes; later ones
    // wait for the next refresh.
    let mut refresh = crate::sched::now();
    loop {
        match run_loop_turn(m, refresh)? {
            Control::Continue => {}
            Control::Exit(code) => return Err(Trap::Exit(code)),
        }
        refresh = (refresh + env::refresh_interval()).max(crate::sched::now());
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
        // The Info.plist scene manifest's UIApplicationSupportsMultipleScenes.
        ("supportsMultipleScenes", |m| {
            let v = env::info()
                .get("UIApplicationSceneManifest")
                .and_then(|v| v.as_dictionary())
                .and_then(|d| d.get("UIApplicationSupportsMultipleScenes"))
                .and_then(|v| v.as_boolean())
                .unwrap_or(false);
            ret_bool(m, v)
        }),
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
        ("supportsAlternateIcons", |m| ret_bool(m, true)),
        ("alternateIconName", |m| {
            let name = props::get(m.x(0), "_alternateIconName");
            ret(m, name)
        }),
        (
            "setAlternateIconName:completionHandler:",
            app_set_alternate_icon,
        ),
        ("userInterfaceLayoutDirection", |m| ret(m, 0)),
        ("preferredContentSizeCategory", |m| {
            ret(m, foundation::static_string("UICTContentSizeCategoryL"))
        }),
        ("isStatusBarHidden", |m| ret_bool(m, false)),
        ("statusBarStyle", |m| ret(m, 0)),
        ("statusBarOrientation", |m| ret(m, 1)),
        ("supportedInterfaceOrientationsForWindow:", |m| {
            // The delegate's answer, else UIInterfaceOrientationMaskAllButUpsideDown.
            let (app, window) = (m.x(0), m.x(2));
            let sel = "application:supportedInterfaceOrientationsForWindow:";
            let delegate = objc::send(m, app, "delegate", &[])?;
            if delegate != 0 && objc::responds_to(delegate, objc::sel(sel)) {
                let v = objc::send(m, delegate, sel, &[app, window])?;
                return ret(m, v);
            }
            ret(m, 26)
        }),
        // Deprecated, as UIStatusBarManager's: the top safe-area inset.
        ("statusBarFrame", |m| {
            let d = env::device();
            super::ret_rect(m, Rect::new(0.0, 0.0, d.width, d.safe_area[0]))
        }),
        ("setStatusBarStyle:animated:", |_| Ok(())),
        ("setStatusBarHidden:withAnimation:", |_| Ok(())),
        // The deprecated property setters: as the methods above, the
        // status bar is the device frame's, so there is nothing to change.
        ("setStatusBarStyle:", |_| Ok(())),
        ("setStatusBarHidden:", |_| Ok(())),
        ("setNetworkActivityIndicatorVisible:", |_| Ok(())),
        ("sendAction:to:from:forEvent:", |m| {
            // To the target, or with none, to the first responder up the
            // chain from the sender that handles the action.
            let (action, target, sender, event) = (m.x(2), m.x(3), m.x(4), m.x(5));
            let mut to = target;
            if to == 0 {
                let mut r = sender;
                while r != 0 && !objc::responds_to(r, action) {
                    r = objc::send(m, r, "nextResponder", &[])?;
                }
                to = r;
            }
            if to == 0 || !objc::responds_to(to, action) {
                return ret_bool(m, false);
            }
            let imp = objc::resolve(to, action)?;
            m.call(imp, &[to, action, sender, event], &[])?;
            ret_bool(m, true)
        }),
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
        // The scene fills the screen, so it shares the screen's space.
        ("coordinateSpace", |m| {
            let scene = m.x(0);
            let screen = objc::send(m, scene, "screen", &[])?;
            let space = objc::send(m, screen, "coordinateSpace", &[])?;
            ret(m, space)
        }),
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
    // cerise's screen stays in portrait, so a request for another
    // orientation is accepted and changes nothing.
    im(
        window_scene,
        "requestGeometryUpdateWithPreferences:errorHandler:",
        |m| ret(m, 0),
    );

    // Geometry preferences carry the orientations an app asks for.
    let base = objc::class_named("UIWindowSceneGeometryPreferences")
        .unwrap_or_else(|| define_class("UIWindowSceneGeometryPreferences", Some(nsobject), true));
    let prefs = objc::class_named("UIWindowSceneGeometryPreferencesIOS")
        .unwrap_or_else(|| define_class("UIWindowSceneGeometryPreferencesIOS", Some(base), true));
    // UIInterfaceOrientationMaskPortrait.
    props::scalars(prefs, &[("interfaceOrientations", 2)]);
    im(prefs, "initWithInterfaceOrientations:", |m| {
        let (obj, mask) = (m.x(0), m.x(2));
        props::set_raw(obj, "interfaceOrientations", mask);
        ret(m, obj)
    });
    im(prefs, "copyWithZone:", |m| {
        let obj = objc::retain(m.x(0));
        ret(m, obj)
    });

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

    // Layout regions name a part of a view's bounds: its safe area, its
    // margins, its readable width, or the space beside a bar. cerise has no
    // corner-adapted safe areas or vertical bars, so the safe area and bar
    // regions are the safe area, and readable content uses the margins.
    let region = objc::class_named("UIViewLayoutRegion")
        .unwrap_or_else(|| define_class("UIViewLayoutRegion", Some(nsobject), true));
    props::scalars(region, &[("_kind", 0)]);
    for sel in [
        "safeAreaLayoutRegionWithCornerAdaptation:",
        "marginsLayoutRegionWithCornerAdaptation:",
        "readableContentLayoutRegion",
        "layoutRegionForBarOnEdge:",
        "layoutRegionForBarOnEdge:extent:",
        "layoutRegionForBarOnDirectionalEdge:",
        "layoutRegionForBarOnDirectionalEdge:extent:",
    ] {
        cm(region, sel, |m| {
            let (cls, sel) = (m.x(0), m.x(1));
            let kind = match objc::sel_name(sel).as_str() {
                "marginsLayoutRegionWithCornerAdaptation:" => 1,
                "readableContentLayoutRegion" => 2,
                _ => 0,
            };
            let obj = objc::create_instance(cls);
            props::set_raw(obj, "_kind", kind);
            ret(m, objc::autorelease(obj))
        });
    }
    im(region, "copyWithZone:", |m| {
        let obj = objc::retain(m.x(0));
        ret(m, obj)
    });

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
    // The URLs that launched the app; a launch from the home screen has
    // none, and no activities or notification.
    im(options, "URLContexts", |m| {
        let contexts = objc::payload(m.x(0), |o: &mut OptionsData| o.url_contexts);
        let contexts = if contexts == 0 {
            crate::foundation::set(&[])
        } else {
            contexts
        };
        m.set_x(0, contexts);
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

    let url_context = define_class("UIOpenURLContext", Some(nsobject), true);
    im(url_context, "URL", |m| {
        let url = objc::payload(m.x(0), |c: &mut UrlContextData| c.url);
        ret(m, url)
    });
    im(url_context, "options", |m| {
        let options = objc::payload(m.x(0), |c: &mut UrlContextData| c.options);
        ret(m, options)
    });

    // What the Simulator gives for `simctl openurl`: no source
    // application, annotation or attribution, and not opened in place.
    let url_options = define_class("UISceneOpenURLOptions", Some(nsobject), false);
    for sel in ["sourceApplication", "annotation", "eventAttribution"] {
        im(url_options, sel, |m| ret(m, 0));
    }
    im(url_options, "openInPlace", |m| ret_bool(m, false));

    CLASSES.with(|c| {
        c.set(Some(Classes {
            application,
            window_scene,
            session,
            configuration,
            options,
            url_context,
            url_options,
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
