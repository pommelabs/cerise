// DeveloperToolsSupport: the types Xcode's generated code uses for asset
// catalog symbols (ColorResource, ImageResource) and for previews
// (PreviewRegistry, Preview).
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/developertoolssupport). Names, labels
// and generic signatures were checked against the symbols an Xcode 27.2
// build of conformance's hello-swiftui imports
// (apps/hello-swiftui/reference/xcode-27.2/sim-imports.txt). Bodies are
// cerise's own. See swift/README.md.

import Foundation

/// A color in an asset catalog, by name and bundle.
@available(iOS 17.0, *)
public struct ColorResource: Hashable, Sendable {
  internal let name: String
  internal let bundle: Bundle

  /// For SwiftUI and UIKit (cerise's own; not part of Apple's API).
  @_spi(Cerise) public var _name: String { name }
  @_spi(Cerise) public var _bundle: Bundle { bundle }

  public init(name: String, bundle: Bundle) {
    self.name = name
    self.bundle = bundle
  }
}

/// An image in an asset catalog, by name and bundle.
@available(iOS 17.0, *)
public struct ImageResource: Hashable, Sendable {
  internal let name: String
  internal let bundle: Bundle

  /// For SwiftUI and UIKit (cerise's own; not part of Apple's API).
  @_spi(Cerise) public var _name: String { name }
  @_spi(Cerise) public var _bundle: Bundle { bundle }

  public init(name: String, bundle: Bundle) {
    self.name = name
    self.bundle = bundle
  }
}

/// A preview, made by the `#Preview` macro. Frameworks such as SwiftUI add
/// initializers for their kinds of content.
@available(iOS 17.0, *)
public struct Preview {
  /// Traits that apply to view previews.
  public enum ViewTraits {}

  internal let name: String?
  internal let content: () -> Any

  /// For frameworks' initializers (cerise's own; not part of Apple's API).
  @_spi(Cerise) public init(_name: String?, _content: @escaping () -> Any) {
    self.name = _name
    self.content = _content
  }
}

/// A trait that customizes a preview, for previews of kind `T`.
@available(iOS 17.0, *)
public struct PreviewTrait<T> {
  internal init() {}
}

/// The traits a view preview can have: its layout and its orientation.
@available(iOS 17.0, *)
extension PreviewTrait where T == Preview.ViewTraits {
  /// The preview fills the device the canvas shows.
  public static var defaultLayout: PreviewTrait<T> { PreviewTrait() }
  /// The preview is as large as the view wants to be.
  public static var sizeThatFitsLayout: PreviewTrait<T> { PreviewTrait() }
  /// The preview is the given size.
  public static func fixedLayout(width: CGFloat, height: CGFloat) -> PreviewTrait<T> { PreviewTrait() }
  /// The device is upright.
  public static var portrait: PreviewTrait<T> { PreviewTrait() }
  /// The device is upside down.
  public static var portraitUpsideDown: PreviewTrait<T> { PreviewTrait() }
  /// The device is on its side, turned left.
  public static var landscapeLeft: PreviewTrait<T> { PreviewTrait() }
  /// The device is on its side, turned right.
  public static var landscapeRight: PreviewTrait<T> { PreviewTrait() }
}

/// A type the `#Preview` macro generates: where a preview is in the source
/// and how to make it. Xcode finds previews through these.
@available(iOS 17.0, *)
public protocol PreviewRegistry {
  static var fileID: String { get }
  static var line: Int { get }
  static var column: Int { get }
  @MainActor static func makePreview() throws -> Preview
  static var preview: Preview { get }
}

@available(iOS 17.0, *)
extension PreviewRegistry {
  public static var preview: Preview {
    fatalError("cerise: PreviewRegistry.preview is not implemented")
  }
}
