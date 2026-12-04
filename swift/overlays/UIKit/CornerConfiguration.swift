// The UIKit Swift overlay: UICornerRadius and UICornerConfiguration (iOS
// 26), the value types that the Objective-C classes of the same names import
// as (UIKit.apinotes, SwiftBridge). Written from Apple's UIKit documentation.
// Each value keeps an immutable instance of its class.

@_exported import UIKit // Clang module

/// The radius of a view's corner: a fixed length, or one that follows the
/// corners of the view's container.
@available(iOS 26.0, *)
public struct UICornerRadius: Hashable, CustomStringConvertible,
  ExpressibleByFloatLiteral, ExpressibleByIntegerLiteral
{
  internal var _ref: __UICornerRadius

  internal init(_ref: __UICornerRadius) {
    self._ref = _ref
  }

  /// A radius of a fixed length in points.
  public static func fixed(_ radius: Double) -> UICornerRadius {
    UICornerRadius(_ref: __UICornerRadius.fixedRadius(CGFloat(radius)))
  }

  /// A radius concentric with the container's corner, and at least
  /// `minimum` points when given.
  public static func containerConcentric(minimum: CGFloat? = nil) -> UICornerRadius {
    if let minimum = minimum {
      return UICornerRadius(_ref: __UICornerRadius.containerConcentricRadius(withMinimum: minimum))
    }
    return UICornerRadius(_ref: __UICornerRadius.containerConcentric())
  }

  public init(floatLiteral value: Double) {
    self = .fixed(value)
  }

  public init(integerLiteral value: Int) {
    self = .fixed(Double(value))
  }

  public var description: String { _ref.description }

  public func hash(into hasher: inout Hasher) {
    hasher.combine(_ref.hash)
  }

  public static func == (lhs: UICornerRadius, rhs: UICornerRadius) -> Bool {
    lhs._ref.isEqual(rhs._ref)
  }
}

@available(iOS 26.0, *)
extension UICornerRadius: _ObjectiveCBridgeable {
  public func _bridgeToObjectiveC() -> __UICornerRadius {
    _ref
  }

  public static func _forceBridgeFromObjectiveC(_ source: __UICornerRadius, result: inout UICornerRadius?) {
    result = UICornerRadius(_ref: source)
  }

  public static func _conditionallyBridgeFromObjectiveC(_ source: __UICornerRadius, result: inout UICornerRadius?) -> Bool {
    result = UICornerRadius(_ref: source)
    return true
  }

  public static func _unconditionallyBridgeFromObjectiveC(_ source: __UICornerRadius?) -> UICornerRadius {
    UICornerRadius(_ref: source!)
  }
}

/// The radii of a view's four corners.
@available(iOS 26.0, *)
public struct UICornerConfiguration: Hashable, CustomStringConvertible {
  internal var _ref: __UICornerConfiguration

  internal init(_ref: __UICornerConfiguration) {
    self._ref = _ref
  }

  /// The same radius at every corner.
  public static func corners(radius: UICornerRadius) -> UICornerConfiguration {
    UICornerConfiguration(_ref: __UICornerConfiguration(radius: radius))
  }

  /// A radius for each corner; a nil radius leaves that corner square.
  public static func corners(
    topLeftRadius: UICornerRadius?, topRightRadius: UICornerRadius?,
    bottomLeftRadius: UICornerRadius?, bottomRightRadius: UICornerRadius?
  ) -> UICornerConfiguration {
    UICornerConfiguration(_ref: __UICornerConfiguration(
      topLeftRadius: topLeftRadius, topRightRadius: topRightRadius,
      bottomLeftRadius: bottomLeftRadius, bottomRightRadius: bottomRightRadius))
  }

  /// Fully rounded ends, with radii of at most `maximumRadius` when given.
  public static func capsule(maximumRadius: Double? = nil) -> UICornerConfiguration {
    if let maximumRadius = maximumRadius {
      return UICornerConfiguration(_ref: __UICornerConfiguration.capsuleConfiguration(
        withMaximumRadius: CGFloat(maximumRadius)))
    }
    return UICornerConfiguration(_ref: __UICornerConfiguration.capsule())
  }

  /// The same radius at every corner, resolved to one value for all four.
  public static func uniformCorners(radius: UICornerRadius) -> UICornerConfiguration {
    UICornerConfiguration(_ref: __UICornerConfiguration(uniformRadius: radius))
  }

  public static func uniformEdges(leftRadius: UICornerRadius, rightRadius: UICornerRadius) -> UICornerConfiguration {
    UICornerConfiguration(_ref: __UICornerConfiguration(
      uniformLeftRadius: leftRadius, uniformRightRadius: rightRadius))
  }

  public static func uniformEdges(topRadius: UICornerRadius, bottomRadius: UICornerRadius) -> UICornerConfiguration {
    UICornerConfiguration(_ref: __UICornerConfiguration(
      uniformTopRadius: topRadius, uniformBottomRadius: bottomRadius))
  }

  public static func uniformBottomRadius(
    _ bottomRadius: UICornerRadius, topLeftRadius: UICornerRadius?, topRightRadius: UICornerRadius?
  ) -> UICornerConfiguration {
    UICornerConfiguration(_ref: __UICornerConfiguration(
      uniformBottomRadius: bottomRadius, topLeftRadius: topLeftRadius, topRightRadius: topRightRadius))
  }

  public static func uniformLeftRadius(
    _ leftRadius: UICornerRadius, topRightRadius: UICornerRadius?, bottomRightRadius: UICornerRadius?
  ) -> UICornerConfiguration {
    UICornerConfiguration(_ref: __UICornerConfiguration(
      uniformLeftRadius: leftRadius, topRightRadius: topRightRadius, bottomRightRadius: bottomRightRadius))
  }

  public static func uniformRightRadius(
    _ rightRadius: UICornerRadius, topLeftRadius: UICornerRadius?, bottomLeftRadius: UICornerRadius?
  ) -> UICornerConfiguration {
    UICornerConfiguration(_ref: __UICornerConfiguration(
      uniformRightRadius: rightRadius, topLeftRadius: topLeftRadius, bottomLeftRadius: bottomLeftRadius))
  }

  public static func uniformTopRadius(
    _ topRadius: UICornerRadius, bottomLeftRadius: UICornerRadius?, bottomRightRadius: UICornerRadius?
  ) -> UICornerConfiguration {
    UICornerConfiguration(_ref: __UICornerConfiguration(
      uniformTopRadius: topRadius, bottomLeftRadius: bottomLeftRadius, bottomRightRadius: bottomRightRadius))
  }

  public var description: String { _ref.description }

  public func hash(into hasher: inout Hasher) {
    hasher.combine(_ref.hash)
  }

  public static func == (lhs: UICornerConfiguration, rhs: UICornerConfiguration) -> Bool {
    lhs._ref.isEqual(rhs._ref)
  }
}

@available(iOS 26.0, *)
extension UICornerConfiguration: _ObjectiveCBridgeable {
  public func _bridgeToObjectiveC() -> __UICornerConfiguration {
    _ref
  }

  public static func _forceBridgeFromObjectiveC(_ source: __UICornerConfiguration, result: inout UICornerConfiguration?) {
    result = UICornerConfiguration(_ref: source)
  }

  public static func _conditionallyBridgeFromObjectiveC(_ source: __UICornerConfiguration, result: inout UICornerConfiguration?) -> Bool {
    result = UICornerConfiguration(_ref: source)
    return true
  }

  public static func _unconditionallyBridgeFromObjectiveC(_ source: __UICornerConfiguration?) -> UICornerConfiguration {
    UICornerConfiguration(_ref: source!)
  }
}

@available(iOS 26.0, *)
extension UIView {
  /// The radii of the view's corners. On iOS this Swift property, like
  /// UISymbolContentTransition's initializer, is exported by UIKit.framework
  /// rather than libswiftUIKit (build.py's SWIFT_IN_FRAMEWORK).
  public var cornerConfiguration: UICornerConfiguration {
    get { __cornerConfiguration }
    set { __cornerConfiguration = newValue }
  }
}
