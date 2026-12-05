// SwiftUI: Liquid Glass (iOS 26) and button border shapes (iOS 15).
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui/glass,
// View.glassEffect(_:in:), GlassEffectContainer, ButtonBorderShape and
// View.buttonBorderShape(_:)). cerise has no glass material: a glass effect
// draws its tint, or a faint fill, in the shape behind the view.

import Foundation
import CoreGraphics

/// The glass material of iOS 26.
@available(iOS 26.0, *)
public struct Glass: Equatable, Sendable {
  var tintColor: Color?
  var isInteractive: Bool
  var isIdentity: Bool

  public static var regular: Glass { Glass(tintColor: nil, isInteractive: false, isIdentity: false) }
  public static var clear: Glass { Glass(tintColor: nil, isInteractive: false, isIdentity: false) }
  public static var identity: Glass { Glass(tintColor: nil, isInteractive: false, isIdentity: true) }

  public func tint(_ color: Color?) -> Glass {
    var g = self
    g.tintColor = color
    return g
  }

  public func interactive(_ isEnabled: Bool = true) -> Glass {
    var g = self
    g.isInteractive = isEnabled
    return g
  }
}

/// The shape a glass effect takes when none is given: a capsule.
@available(iOS 26.0, *)
public struct DefaultGlassEffectShape: Shape {
  nonisolated public init() {}
  nonisolated public func path(in rect: CGRect) -> Path { Capsule().path(in: rect) }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 26.0, *)
extension View {
  /// Puts glass behind the view, in a shape.
  nonisolated public func glassEffect(_ glass: Glass = .regular, in shape: some Shape = DefaultGlassEffectShape()) -> some View {
    background(glass.isIdentity ? Color.clear : (glass.tintColor ?? Color.white.opacity(0.2)), in: shape)
  }

}

/// A container whose glass shapes can blend into each other.
@available(iOS 26.0, *)
public struct GlassEffectContainer<Content: View>: View {
  let content: Content
  nonisolated public init(spacing: CGFloat? = nil, @ViewBuilder content: () -> Content) {
    self.content = content()
  }
  public var body: some View { content }
}

/// The shape of a bordered button.
@available(iOS 15.0, *)
public struct ButtonBorderShape: Equatable, Sendable {
  enum Kind: Equatable, Sendable {
    case automatic, capsule, circle, roundedRectangle(CGFloat?)
  }
  let kind: Kind

  public static let automatic = ButtonBorderShape(kind: .automatic)
  public static let capsule = ButtonBorderShape(kind: .capsule)
  @available(iOS 17.0, *)
  public static let circle = ButtonBorderShape(kind: .circle)
  public static let roundedRectangle = ButtonBorderShape(kind: .roundedRectangle(nil))
  public static func roundedRectangle(radius: CGFloat) -> ButtonBorderShape {
    ButtonBorderShape(kind: .roundedRectangle(radius))
  }
}

@available(iOS 15.0, *)
extension View {
  /// The shape of bordered buttons in this view.
  nonisolated public func buttonBorderShape(_ shape: ButtonBorderShape) -> some View {
    self
  }
}
