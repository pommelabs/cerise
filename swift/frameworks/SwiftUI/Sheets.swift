// cerise's SwiftUI runtime: sheets. Written for cerise.
//
// `sheet(isPresented:)` and `sheet(item:)` present their content in a
// hosting controller of its own, with UIKit's sheet presentation, so it
// looks and behaves as UIKit's sheets do in cerise; `presentationDetents`
// inside the content picks the sheet's detents.

import UIKit
@_spi(Cerise) import SwiftUICore

/// `sheet(isPresented:onDismiss:content:)` and `sheet(item:)`.
@available(iOS 13.0, *)
struct _SheetModifier<Content: View>: ViewModifier, _PrimitiveModifier {
  let isPresented: () -> Bool
  /// Sets the binding back when the sheet goes away by itself.
  let dismissed: () -> Void
  let content: () -> Content?
  typealias Body = Never
  func body(content: Self.Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content build: (_BuildContext) -> [_Node]) -> [_Node] {
    let nodes = build(ctx)
    let box = ctx.host.box(ctx.path + "#sheet", _HostingViewController?.none)
    let presented = isPresented()
    if presented, box.value == nil, let root = content() {
      let host = _GraphHost { root }
      let controller = _HostingViewController(host: host)
      box.value = controller
      // The content's `presentationMode.dismiss()` and a swipe down both
      // set the binding back; the next update then dismisses the sheet.
      let dismissed = self.dismissed
      host.dismiss = {
        dismissed()
        _GraphHost.flushAll()
      }
      let delegate = _SheetDelegate(dismissed: dismissed)
      controller.sheetDelegate = delegate
      let parent = ctx.host
      parent.afterUpdate {
        guard let presenter = _topController(of: parent.view) else { return }
        // Build the content once now, so its detents are known before
        // the sheet appears.
        host.update(in: controller.view)
        if #available(iOS 15.0, *), let detents = host.presentationDetents,
           let sheet = controller.sheetPresentationController {
          sheet.detents = _uiDetents(detents)
        }
        presenter.present(controller, animated: true)
        controller.presentationController?.delegate = controller.sheetDelegate
      }
    } else if !presented, let controller = box.value {
      box.value = nil
      ctx.host.afterUpdate {
        controller.presentingViewController?.dismiss(animated: true)
      }
    }
    return nodes
  }
}

/// Sets a sheet's binding back when the user swipes the sheet away.
@available(iOS 13.0, *)
@objc(_CeriseSwiftUISheetDelegate)
final class _SheetDelegate: NSObject, UIAdaptivePresentationControllerDelegate {
  let dismissed: () -> Void
  init(dismissed: @escaping () -> Void) { self.dismissed = dismissed }

  func presentationControllerDidDismiss(_ presentationController: UIPresentationController) {
    MainActor.assumeIsolated {
      dismissed()
      _GraphHost.flushAll()
    }
  }
}

/// `presentationDetents(_:)`: tells the host of a sheet's content which
/// detents the sheet has.
@available(iOS 16.0, *)
struct _PresentationDetentsModifier: ViewModifier, _PrimitiveModifier {
  let detents: Set<PresentationDetent>
  typealias Body = Never
  func body(content: Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    ctx.host.presentationDetents = detents.map(\._id)
    return content(ctx)
  }
}

/// UIKit's detents for SwiftUI's (by `PresentationDetent._id`: -1 is
/// medium, -2 large), smallest first, as UIKit lists them. Fractions and
/// heights aren't supported yet and leave the sheet large.
@available(iOS 15.0, *)
@MainActor
func _uiDetents(_ ids: [Double]) -> [UISheetPresentationController.Detent] {
  var list: [UISheetPresentationController.Detent] = []
  if ids.contains(-1) { list.append(.medium()) }
  if ids.contains(-2) || list.isEmpty { list.append(.large()) }
  return list
}

/// The view controller showing `view`'s window's content: its root
/// controller, or the last one presented over it.
@available(iOS 13.0, *)
@MainActor
func _topController(of view: UIView?) -> UIViewController? {
  var top = view?.window?.rootViewController
  while let next = top?.presentedViewController { top = next }
  return top
}
