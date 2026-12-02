// UIColor and UIImage from asset catalog resources (iOS 17), which Xcode's
// generated asset symbols use (`UIColor.brand`). An Xcode 27.2 build of
// conformance's hello-swiftui imports both initializers from UIKit.
//
// Declarations only, for now: cerise's runtime has no DeveloperToolsSupport
// yet, so swift/build-runtime.py, which doesn't set CERISE_SDK_INTERFACE,
// leaves this file out of libswiftUIKit.

#if CERISE_SDK_INTERFACE
import DeveloperToolsSupport

@available(iOS 17.0, *)
extension UIColor {
  public convenience init(resource: ColorResource) {
    fatalError("cerise: UIColor(resource:) is not implemented")
  }
}

@available(iOS 17.0, *)
extension UIImage {
  public convenience init(resource: ImageResource) {
    fatalError("cerise: UIImage(resource:) is not implemented")
  }
}
#endif
