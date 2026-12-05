// Previews of view controllers and views (iOS 17): UIKit's `#Preview`, for
// a closure that returns a UIViewController or a UIView, and the Preview
// initializers its expansion calls. Written for cerise from Apple's public
// documentation (developer.apple.com/documentation/swiftui/preview(_:traits:body:)
// and "Previewing your app's interface in Xcode"). banane's macro plugin
// expands the macro; cerise doesn't show previews, so the initializers keep
// nothing.
//
// Declarations only, like Resources.swift: the runtime's libswiftUIKit has
// no DeveloperToolsSupport.

#if CERISE_SDK_INTERFACE
@_spi(Cerise) import DeveloperToolsSupport

@available(iOS 13.0, *)
@freestanding(declaration)
public macro Preview(
  _ name: String? = nil,
  body: @escaping @MainActor () -> UIViewController
) = #externalMacro(module: "BananePreviewMacros", type: "UIKitPreviewMacro")

@available(iOS 13.0, *)
@freestanding(declaration)
public macro Preview(
  _ name: String? = nil,
  body: @escaping @MainActor () -> UIView
) = #externalMacro(module: "BananePreviewMacros", type: "UIKitPreviewMacro")

@available(iOS 17.0, *)
extension Preview {
  public init(
    _ name: String? = nil, traits: PreviewTrait<Preview.ViewTraits>...,
    body: @escaping @MainActor () -> UIViewController
  ) {
    self.init(_name: name, _content: { fatalError("cerise: previews are not shown") })
  }

  public init(
    _ name: String? = nil, traits: PreviewTrait<Preview.ViewTraits>...,
    body: @escaping @MainActor () -> UIView
  ) {
    self.init(_name: name, _content: { fatalError("cerise: previews are not shown") })
  }
}
#endif
