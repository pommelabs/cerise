// The UIKit Swift overlay: the zoom transition's alignment rect provider,
// whose Swift closure returns an optional rect. Written from Apple's UIKit
// documentation. The Objective-C block returns CGRectNull for none;
// UIViewControllerTransition.h marks the property NS_REFINED_FOR_SWIFT.

@_exported import UIKit // Clang module

@available(iOS 18.0, *)
extension UIViewController.Transition.ZoomOptions {
  /// Gives the rect in the zoomed view controller's view that the source
  /// view lines up with, or nil for the whole view.
  @_alwaysEmitIntoClient
  public var alignmentRectProvider: ((AlignmentRectContext) -> CGRect?)? {
    get {
      guard let provider = __alignmentRectProvider else { return nil }
      return { context in
        let rect = provider(context)
        return rect.isNull ? nil : rect
      }
    }
    set {
      guard let newValue = newValue else {
        __alignmentRectProvider = nil
        return
      }
      __alignmentRectProvider = { context in newValue(context) ?? .null }
    }
  }
}
