// cerise's SwiftUI runtime: apps, scenes and the views that host SwiftUI
// content in UIKit. Written for cerise.

import UIKit
@_spi(Reflection) import Swift
@_spi(Cerise) import SwiftUICore

/// Keeps a view tree's state between updates and shows the tree in a view.
@available(iOS 13.0, *)
@MainActor
final class _GraphHost {
  /// Builds the root view's nodes.
  let build: (_BuildContext) -> [_Node]
  weak var view: UIView?
  /// `@State` storage, by the position of its view and its field offset.
  private var kept: [String: AnyObject] = [:]
  private var keptNow: [String: AnyObject] = [:]
  private var appeared: Set<String> = []
  private var appearActions: [() -> Void] = []
  private(set) var needsUpdate = true
  /// The last value each `onGeometryChange` saw, by the view's position.
  var geometryValues: [String: Any] = [:]

  private static var all: [Weak] = []
  private struct Weak { weak var host: _GraphHost? }

  init<V: View>(root: @escaping () -> V) {
    build = { ctx in _buildNodes(root(), ctx) }
    Self.all.append(Weak(host: self))
  }

  /// Gives the `@State` properties of `view`, which is at `path`, the
  /// storage they had in the previous update.
  func attachState<V>(to view: inout V, path: String) {
    withUnsafeMutableBytes(of: &view) { bytes in
      guard let base = bytes.baseAddress else { return }
      _ = _forEachField(of: V.self, options: [.ignoreUnknown]) { _, offset, type, _ in
        if let hosted = type as? any _HostedProperty.Type {
          let key = "\(path)#\(offset)"
          keptNow[key] = hosted._attach(base + offset, kept: kept[key], host: self)
        }
        return true
      }
    }
  }

  /// Storage that cerise's own views keep between updates, such as a tab
  /// view's selected tab, by `key`.
  func box<Value>(_ key: String, _ initial: Value) -> _StateBox<Value> {
    let box = (kept[key] as? _StateBox<Value>) ?? _StateBox(initial)
    box.host = self
    keptNow[key] = box
    return box
  }

  /// Runs `action` once the update being built has been laid out.
  func afterUpdate(_ action: @escaping () -> Void) {
    appearActions.append(action)
  }

  /// Dismisses the sheet this host shows the content of, for its
  /// content's `presentationMode`; nil when the host isn't a sheet's.
  var dismiss: (() -> Void)? = nil

  /// The detents `presentationDetents(_:)` gave the content of a sheet
  /// this host shows, in its last update (`PresentationDetent._id`s).
  var presentationDetents: [Double]? = nil

  func onAppear(path: String, _ action: @escaping () -> Void) {
    if appeared.insert(path).inserted { appearActions.append(action) }
  }

  /// A view's state changed.
  func invalidate() {
    if needsUpdate { return }
    needsUpdate = true
    view?.setNeedsLayout()
  }

  /// Updates hosts whose state changed, now rather than at the next layout
  /// pass: after a button's action, for example.
  static func flushAll() {
    for w in all { if let h = w.host, h.needsUpdate, let v = h.view { h.update(in: v) } }
  }

  /// Evaluates the view tree again and replaces `view`'s subviews with
  /// the result.
  func update(in view: UIView) {
    self.view = view
    needsUpdate = false
    keptNow = [:]
    var env = _Environment()
    if let dismiss {
      env.values.presentationMode = .constant(PresentationMode(_dismiss: dismiss))
    }
    let ctx = _BuildContext(host: self, env: env, path: "root")
    let root = _single(build(ctx))
    kept = keptNow

    let bounds = view.bounds
    let safe = _inset(bounds, view.safeAreaInsets)
    let size = root.size(_Proposal(width: safe.width, height: safe.height))
    _SafeArea.bounds = bounds
    _SafeArea.safe = safe
    root.place(_align(size, in: safe, .center))
    for sub in view.subviews { sub.removeFromSuperview() }
    root.render(into: _RenderTarget(view: view, bounds: bounds, safeBounds: safe))

    let actions = appearActions
    appearActions = []
    for a in actions { a() }
  }
}

/// The view a hosting controller shows: it lays out its SwiftUI content
/// whenever UIKit lays it out.
@available(iOS 13.0, *)
@objc(_CeriseSwiftUIHostingView)
final class _HostingView: UIView {
  let host: _GraphHost

  init(host: _GraphHost) {
    self.host = host
    super.init(frame: .zero)
    // SwiftUI content sits on the system background, white in light mode.
    backgroundColor = UIColor(white: 1, alpha: 1)
    host.view = self
  }

  required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }

  /// The bounds and safe area of the last update.
  private var laidOut: (CGRect, UIEdgeInsets)?

  override func layoutSubviews() {
    super.layoutSubviews()
    // The views stay as they are until the state, size or safe area
    // changes: replacing them under a finger would lose its touch.
    let now = (bounds, safeAreaInsets)
    if !host.needsUpdate, let last = laidOut, last.0 == now.0, last.1 == now.1 { return }
    laidOut = now
    host.update(in: self)
  }
}

/// The root view controller of a WindowGroup's window.
@available(iOS 13.0, *)
@objc(_CeriseSwiftUIHostingController)
final class _HostingViewController: UIViewController {
  let host: _GraphHost
  /// Told when the user swipes the sheet this controller shows away (a
  /// presentation controller keeps its delegate weakly).
  var sheetDelegate: _SheetDelegate?

  init(host: _GraphHost) {
    self.host = host
    super.init(nibName: nil, bundle: nil)
  }

  required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }

  override func loadView() {
    view = _HostingView(host: host)
  }
}

// MARK: - Apps

/// A scene that can make the content of a window.
@available(iOS 14.0, *)
protocol _WindowScene {
  @MainActor func _makeHost() -> _GraphHost
}

@available(iOS 14.0, *)
extension WindowGroup: _WindowScene {
  func _makeHost() -> _GraphHost {
    let content = self.content
    return _GraphHost { content }
  }
}

/// The running app: its `App` value and the hosts of its windows.
@available(iOS 14.0, *)
@MainActor
enum _AppRuntime {
  static var makeHost: (() -> _GraphHost)?

  /// The first window scene in `scene`, the app's body.
  static func windowScene<S: Scene>(in scene: S) -> (any _WindowScene)? {
    if let w = scene as? any _WindowScene { return w }
    if S.Body.self == Never.self { return nil }
    return windowScene(in: scene.body)
  }
}

@available(iOS 14.0, *)
@objc(_CeriseSwiftUIAppDelegate)
final class _AppDelegate: UIResponder, UIApplicationDelegate {
  func application(
    _ application: UIApplication,
    configurationForConnecting connectingSceneSession: UISceneSession,
    options: UIScene.ConnectionOptions
  ) -> UISceneConfiguration {
    let config = UISceneConfiguration(name: nil, sessionRole: connectingSceneSession.role)
    config.delegateClass = _SceneDelegate.self
    return config
  }
}

@available(iOS 14.0, *)
@objc(_CeriseSwiftUISceneDelegate)
final class _SceneDelegate: UIResponder, UIWindowSceneDelegate {
  var window: UIWindow?

  func scene(
    _ scene: UIScene, willConnectTo session: UISceneSession,
    options connectionOptions: UIScene.ConnectionOptions
  ) {
    guard let scene = scene as? UIWindowScene, let makeHost = _AppRuntime.makeHost else { return }
    let window = UIWindow(windowScene: scene)
    window.rootViewController = _HostingViewController(host: makeHost())
    self.window = window
    window.makeKeyAndVisible()
  }
}

@available(iOS 14.0, *)
@MainActor
func _runApp<A: App>(_ type: A.Type) -> Never {
  let app = A()
  guard let scene = _AppRuntime.windowScene(in: app.body) else {
    _unimplemented("an app without a WindowGroup")
  }
  _AppRuntime.makeHost = { scene._makeHost() }
  let code = UIApplicationMain(
    CommandLine.argc, CommandLine.unsafeArgv, nil, NSStringFromClass(_AppDelegate.self))
  exit(code)
}
