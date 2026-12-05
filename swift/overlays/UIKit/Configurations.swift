// The configuration transformers, which Swift sees as structs wrapping a
// closure, and the configuration properties that hold them.
//
// Written for cerise from Apple's public documentation
// (UIConfigurationColorTransformer, UIConfigurationTextAttributesTransformer,
// UIButton.Configuration, UIBackgroundConfiguration and the list content
// properties).

import Foundation

/// Transforms a color, such as a configuration's base color.
public struct UIConfigurationColorTransformer {
  public let transform: (UIColor) -> UIColor

  public init(_ transform: @escaping (UIColor) -> UIColor) {
    self.transform = transform
  }

  public func callAsFunction(_ input: UIColor) -> UIColor {
    return transform(input)
  }

  /// Turns a color into its grayscale equivalent.
  public static let grayscale = UIConfigurationColorTransformer(__UIConfigurationColorTransformerGrayscale)
  /// Replaces a color with the preferred tint color.
  public static let preferredTint = UIConfigurationColorTransformer(__UIConfigurationColorTransformerPreferredTint)
  /// Replaces a color with the monochrome tint color.
  public static let monochromeTint = UIConfigurationColorTransformer(__UIConfigurationColorTransformerMonochromeTint)
}

/// Transforms a text's attributes.
public struct UIConfigurationTextAttributesTransformer {
  public let transform: (AttributeContainer) -> AttributeContainer

  public init(_ transform: @escaping (AttributeContainer) -> AttributeContainer) {
    self.transform = transform
  }

  public func callAsFunction(_ input: AttributeContainer) -> AttributeContainer {
    return transform(input)
  }
}

// The accessors below are emitted into the client, like Apple's: iOS's
// libswiftUIKit exports none of them (an app that references one fails to
// bind on the iOS 27.2 simulator). Their bodies only use API that Foundation
// and UIKit export: AttributeContainer's dictionary initializer, the
// AttributedString and NSAttributedString conversions, the transformers'
// initializers and callAsFunction, and the Objective-C properties.

extension AttributeContainer {
  /// The container's attributes as an NSAttributedString dictionary.
  @_alwaysEmitIntoClient
  internal var _uiKitDictionary: [NSAttributedString.Key: Any] {
    let string = NSAttributedString(AttributedString(" ", attributes: self))
    return string.attributes(at: 0, effectiveRange: nil)
  }

  @_alwaysEmitIntoClient
  internal mutating func _setUIKitAttribute(_ key: NSAttributedString.Key, _ value: Any?) {
    var attributes = _uiKitDictionary
    attributes[key] = value
    self = AttributeContainer(attributes)
  }

  @_alwaysEmitIntoClient
  public var font: UIFont? {
    get { _uiKitDictionary[.font] as? UIFont }
    set { _setUIKitAttribute(.font, newValue) }
  }

  @_alwaysEmitIntoClient
  public var foregroundColor: UIColor? {
    get { _uiKitDictionary[.foregroundColor] as? UIColor }
    set { _setUIKitAttribute(.foregroundColor, newValue) }
  }

  @_alwaysEmitIntoClient
  public var backgroundColor: UIColor? {
    get { _uiKitDictionary[.backgroundColor] as? UIColor }
    set { _setUIKitAttribute(.backgroundColor, newValue) }
  }

  @_alwaysEmitIntoClient
  public var paragraphStyle: NSParagraphStyle? {
    get { _uiKitDictionary[.paragraphStyle] as? NSParagraphStyle }
    set { _setUIKitAttribute(.paragraphStyle, newValue) }
  }

  @_alwaysEmitIntoClient
  public var underlineStyle: NSUnderlineStyle? {
    get { (_uiKitDictionary[.underlineStyle] as? Int).map { NSUnderlineStyle(rawValue: $0) } }
    set { _setUIKitAttribute(.underlineStyle, newValue?.rawValue) }
  }

  @_alwaysEmitIntoClient
  public var strikethroughStyle: NSUnderlineStyle? {
    get { (_uiKitDictionary[.strikethroughStyle] as? Int).map { NSUnderlineStyle(rawValue: $0) } }
    set { _setUIKitAttribute(.strikethroughStyle, newValue?.rawValue) }
  }

  @_alwaysEmitIntoClient
  public var kern: CGFloat? {
    get { _uiKitDictionary[.kern] as? CGFloat }
    set { _setUIKitAttribute(.kern, newValue) }
  }
}

extension UIConfigurationColorTransformer {
  @_alwaysEmitIntoClient
  internal init(_block: @escaping __UIConfigurationColorTransformerBlock) {
    self.init({ (color: UIColor) -> UIColor in _block(color) })
  }

  @_alwaysEmitIntoClient
  internal var _block: __UIConfigurationColorTransformerBlock {
    let transformer = self
    return { transformer($0) }
  }
}

extension UIConfigurationTextAttributesTransformer {
  @_alwaysEmitIntoClient
  internal init(_block: @escaping __UIConfigurationTextAttributesTransformerBlock) {
    self.init({ (container: AttributeContainer) -> AttributeContainer in
      AttributeContainer(_block(container._uiKitDictionary))
    })
  }

  @_alwaysEmitIntoClient
  internal var _block: __UIConfigurationTextAttributesTransformerBlock {
    let transformer = self
    return { transformer(AttributeContainer($0))._uiKitDictionary }
  }
}

extension UIButton.Configuration {
  @_alwaysEmitIntoClient
  public var imageColorTransformer: UIConfigurationColorTransformer? {
    get { __imageColorTransformer.map { .init(_block: $0) } }
    set { __imageColorTransformer = newValue?._block }
  }

  @_alwaysEmitIntoClient
  public var activityIndicatorColorTransformer: UIConfigurationColorTransformer? {
    get { __activityIndicatorColorTransformer.map { .init(_block: $0) } }
    set { __activityIndicatorColorTransformer = newValue?._block }
  }

  @available(iOS 16.0, *)
  @_alwaysEmitIntoClient
  public var indicatorColorTransformer: UIConfigurationColorTransformer? {
    get { __indicatorColorTransformer.map { .init(_block: $0) } }
    set { __indicatorColorTransformer = newValue?._block }
  }

  @_alwaysEmitIntoClient
  public var titleTextAttributesTransformer: UIConfigurationTextAttributesTransformer? {
    get { __titleTextAttributesTransformer.map { .init(_block: $0) } }
    set { __titleTextAttributesTransformer = newValue?._block }
  }

  @_alwaysEmitIntoClient
  public var subtitleTextAttributesTransformer: UIConfigurationTextAttributesTransformer? {
    get { __subtitleTextAttributesTransformer.map { .init(_block: $0) } }
    set { __subtitleTextAttributesTransformer = newValue?._block }
  }
}

extension UIBackgroundConfiguration {
  public var backgroundColorTransformer: UIConfigurationColorTransformer? {
    get { __backgroundColorTransformer.map { .init(_block: $0) } }
    set { __backgroundColorTransformer = newValue?._block }
  }

  public var strokeColorTransformer: UIConfigurationColorTransformer? {
    get { __strokeColorTransformer.map { .init(_block: $0) } }
    set { __strokeColorTransformer = newValue?._block }
  }
}

extension UIListContentTextProperties {
  public var colorTransformer: UIConfigurationColorTransformer? {
    get { __colorTransformer.map { .init(_block: $0) } }
    set { __colorTransformer = newValue?._block }
  }
}

extension UIListContentImageProperties {
  public var tintColorTransformer: UIConfigurationColorTransformer? {
    get { __tintColorTransformer.map { .init(_block: $0) } }
    set { __tintColorTransformer = newValue?._block }
  }
}

@available(iOS 16.0, *)
extension UISheetPresentationController.Detent {
  /// A detent whose height `resolver` works out; `identifier` names it.
  @MainActor
  public static func custom(identifier: UISheetPresentationController.Detent.Identifier? = nil,
                            resolver: @escaping (any UISheetPresentationControllerDetentResolutionContext) -> CGFloat?)
    -> UISheetPresentationController.Detent {
    __customDetent(withIdentifier: identifier) { context in
      resolver(context) ?? UISheetPresentationController.Detent.inactive
    }
  }
}
