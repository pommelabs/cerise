// Graphical effects: blur, grayscale, shadow, saturation, contrast and hue
// rotation.
//
// Written for cerise from Apple's public SwiftUI documentation
// (developer.apple.com/documentation/swiftui/view-graphics-and-rendering).
// cerise lays out and draws the view unchanged for now: the effects are
// accepted so apps that use them build and run.

import UIKit

@available(iOS 13.0, *)
extension View {
  /// Applies a Gaussian blur to this view.
  nonisolated public func blur(radius: CGFloat, opaque: Bool = false) -> some View {
    modifier(_CeriseEffect())
  }

  /// Adds a grayscale effect to this view.
  nonisolated public func grayscale(_ amount: Double) -> some View {
    modifier(_CeriseEffect())
  }

  /// Adds a shadow to this view.
  nonisolated public func shadow(color: Color = Color(.sRGBLinear, white: 0, opacity: 0.33), radius: CGFloat, x: CGFloat = 0, y: CGFloat = 0) -> some View {
    modifier(_CeriseEffect())
  }

  /// Adjusts the color saturation of this view.
  nonisolated public func saturation(_ amount: Double) -> some View {
    modifier(_CeriseEffect())
  }

  /// Sets the contrast and separation between similar colors in this view.
  nonisolated public func contrast(_ amount: Double) -> some View {
    modifier(_CeriseEffect())
  }

  /// Applies a hue rotation effect to this view.
  nonisolated public func hueRotation(_ angle: Angle) -> some View {
    modifier(_CeriseEffect())
  }
}

/// A graphical effect cerise doesn't draw yet: the content is unchanged.
@available(iOS 13.0, *)
struct _CeriseEffect: ViewModifier, _PrimitiveModifier {
  typealias Body = Never
  func body(content: Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    content(ctx)
  }
}
