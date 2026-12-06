// cerise's SwiftUI runtime: UIKit views and view controllers in SwiftUI
// (UIViewRepresentable and UIViewControllerRepresentable). Written for
// cerise from Apple's documentation of the two protocols: the view or
// controller and its coordinator are made once, when the view first
// appears, and updated on every update after that.

import UIKit
@_spi(Cerise) import SwiftUICore

/// A UIKit view and the coordinator it was made with, kept by the host.
@available(iOS 13.0, *)
final class _PlatformViewStorage<Platform, Coordinator> {
  let platform: Platform
  let coordinator: Coordinator
  init(_ platform: Platform, _ coordinator: Coordinator) {
    self.platform = platform
    self.coordinator = coordinator
  }
}

/// The view or controller `key` keeps, made with `make` the first time.
@available(iOS 13.0, *)
@MainActor
func _platformStorage<Platform, Coordinator>(
  _ ctx: _BuildContext, make: () -> (Platform, Coordinator)
) -> _PlatformViewStorage<Platform, Coordinator> {
  let box = ctx.host.box(ctx.path + "#platformView", _PlatformViewStorage<Platform, Coordinator>?.none)
  if let kept = box.value { return kept }
  let (platform, coordinator) = make()
  let made = _PlatformViewStorage(platform, coordinator)
  // Not `set(_:)`: making the view isn't a change that needs an update.
  box.value = made
  return made
}

@available(iOS 13.0, *)
@MainActor
func _platformNode<R: UIViewRepresentable>(_ representable: R, _ ctx: _BuildContext) -> _Node {
  var r = representable
  ctx.host.attachState(to: &r, path: ctx.path)
  _injectEnvironment(into: &r, ctx.env.values)
  let made = r
  let storage = _platformStorage(ctx) { () -> (R.UIViewType, R.Coordinator) in
    let coordinator = made.makeCoordinator()
    return (made.makeUIView(context: R.Context(coordinator: coordinator)), coordinator)
  }
  r.updateUIView(storage.platform, context: R.Context(coordinator: storage.coordinator))
  return _PlatformViewNode(view: storage.platform)
}

@available(iOS 13.0, *)
@MainActor
func _platformNode<R: UIViewControllerRepresentable>(_ representable: R, _ ctx: _BuildContext) -> _Node {
  var r = representable
  ctx.host.attachState(to: &r, path: ctx.path)
  _injectEnvironment(into: &r, ctx.env.values)
  let made = r
  let storage = _platformStorage(ctx) { () -> (R.UIViewControllerType, R.Coordinator) in
    let coordinator = made.makeCoordinator()
    return (made.makeUIViewController(context: R.Context(coordinator: coordinator)), coordinator)
  }
  r.updateUIViewController(storage.platform, context: R.Context(coordinator: storage.coordinator))
  return _PlatformViewNode(view: storage.platform.view)
}

/// A UIKit view in the layout. It takes its intrinsic size where it has
/// one and what it is offered where it hasn't, as SwiftUI sizes them.
@available(iOS 13.0, *)
final class _PlatformViewNode: _Node {
  let view: UIView

  init(view: UIView) { self.view = view }

  override func size(_ p: _Proposal) -> CGSize {
    let intrinsic = view.intrinsicContentSize
    return CGSize(width: intrinsic.width > 0 ? intrinsic.width : (p.width ?? 10),
                  height: intrinsic.height > 0 ? intrinsic.height : (p.height ?? 10))
  }

  override func render(into host: _RenderTarget) {
    view.frame = frame
    host.view.addSubview(view)
    view.setNeedsLayout()
    view.layoutIfNeeded()
  }
}
