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

extension AttributeContainer {
  public var font: UIFont? {
    get { _attributes[.font] as? UIFont }
    set { _attributes[.font] = newValue }
  }

  public var foregroundColor: UIColor? {
    get { _attributes[.foregroundColor] as? UIColor }
    set { _attributes[.foregroundColor] = newValue }
  }

  public var backgroundColor: UIColor? {
    get { _attributes[.backgroundColor] as? UIColor }
    set { _attributes[.backgroundColor] = newValue }
  }

  public var paragraphStyle: NSParagraphStyle? {
    get { _attributes[.paragraphStyle] as? NSParagraphStyle }
    set { _attributes[.paragraphStyle] = newValue }
  }

  public var kern: CGFloat? {
    get { _attributes[.kern] as? CGFloat }
    set { _attributes[.kern] = newValue }
  }
}

extension UIConfigurationColorTransformer {
  init(_block: @escaping __UIConfigurationColorTransformerBlock) {
    self.transform = { _block($0) }
  }

  var _block: __UIConfigurationColorTransformerBlock {
    let transform = self.transform
    return { transform($0) }
  }
}

extension UIConfigurationTextAttributesTransformer {
  init(_block: @escaping __UIConfigurationTextAttributesTransformerBlock) {
    self.transform = { AttributeContainer(_block($0._attributes)) }
  }

  var _block: __UIConfigurationTextAttributesTransformerBlock {
    let transform = self.transform
    return { transform(AttributeContainer($0))._attributes }
  }
}

extension UIButton.Configuration {
  public var imageColorTransformer: UIConfigurationColorTransformer? {
    get { __imageColorTransformer.map { .init(_block: $0) } }
    set { __imageColorTransformer = newValue?._block }
  }

  public var activityIndicatorColorTransformer: UIConfigurationColorTransformer? {
    get { __activityIndicatorColorTransformer.map { .init(_block: $0) } }
    set { __activityIndicatorColorTransformer = newValue?._block }
  }

  public var indicatorColorTransformer: UIConfigurationColorTransformer? {
    get { __indicatorColorTransformer.map { .init(_block: $0) } }
    set { __indicatorColorTransformer = newValue?._block }
  }

  public var titleTextAttributesTransformer: UIConfigurationTextAttributesTransformer? {
    get { __titleTextAttributesTransformer.map { .init(_block: $0) } }
    set { __titleTextAttributesTransformer = newValue?._block }
  }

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
