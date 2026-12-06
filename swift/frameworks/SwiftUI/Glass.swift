// SwiftUI: Liquid Glass (iOS 26) and button border shapes (iOS 15).
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui/glass,
// View.glassEffect(_:in:), GlassEffectContainer, ButtonBorderShape and
// View.buttonBorderShape(_:)). A glass effect draws UIKit's glass (a
// UIVisualEffectView with a UIGlassEffect) in the shape behind the view,
// so SwiftUI's and UIKit's glass look the same.

import Foundation
import CoreGraphics

/// The glass material of iOS 26.
@available(iOS 26.0, *)
public struct Glass: Equatable, Sendable {
  var tintColor: Color?
  var isInteractive: Bool
  var isIdentity: Bool

  var isClear = false

  public static var regular: Glass { Glass(tintColor: nil, isInteractive: false, isIdentity: false) }
  public static var clear: Glass { Glass(tintColor: nil, isInteractive: false, isIdentity: false, isClear: true) }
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
    modifier(_GlassEffectModifier(glass: glass, cornerRadius: _glassCornerRadius(shape)))
  }

}

/// A container whose glass shapes can blend into each other.
@available(iOS 26.0, *)
public struct GlassEffectContainer<Content: View>: View {
  let content: Content
  let spacing: CGFloat?
  nonisolated public init(spacing: CGFloat? = nil, @ViewBuilder content: () -> Content) {
    self.content = content()
    self.spacing = spacing
  }
  public var body: some View { content }
}

@available(iOS 26.0, *)
extension GlassEffectContainer: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    [_GlassContainerNode(child: _single(_buildNodes(content, ctx.child("content"))), spacing: spacing ?? 0)]
  }
}

/// A `GlassEffectContainer`: glass shapes in it that are within `spacing`
/// of each other blend into one. cerise joins each such pair with a
/// band of glass behind them, which reads as the neck between the
/// shapes that iOS draws.
@available(iOS 13.0, *)
final class _GlassContainerNode: _Node {
  let child: _Node
  let spacing: CGFloat

  init(child: _Node, spacing: CGFloat) {
    self.child = child
    self.spacing = spacing
  }

  override var children: [_Node] { [child] }
  override func size(_ p: _Proposal) -> CGSize { child.size(p) }
  override func place(_ rect: CGRect) {
    frame = rect
    child.place(rect)
  }

  /// The share of the smaller shape's thickness that the neck between
  /// two blended shapes keeps.
  static let neck: CGFloat = 0.6

  override func render(into host: _RenderTarget) {
    var shapes: [_GlassNode] = []
    func collect(_ node: _Node) {
      if let glass = node as? _GlassNode { shapes.append(glass); return }
      node.children.forEach(collect)
    }
    collect(child)
    for (i, a) in shapes.enumerated() {
      for b in shapes[(i + 1)...] {
        guard let band = bridge(a.frame, b.frame) else { continue }
        host.view.addSubview(_glassView(band, clear: a.clear, tint: a.tint, cornerRadius: min(band.width, band.height) / 2,
                                        edged: false))
      }
    }
    child.render(into: host)
  }

  /// The band joining two shapes side by side or one above the other,
  /// if they are within `spacing` of each other.
  private func bridge(_ a: CGRect, _ b: CGRect) -> CGRect? {
    let (l, r) = a.midX <= b.midX ? (a, b) : (b, a)
    let (t, u) = a.midY <= b.midY ? (a, b) : (b, a)
    let gapX = r.minX - l.maxX, gapY = u.minY - t.maxY
    if gapX >= gapY, gapX <= spacing, l.maxY > r.minY, r.maxY > l.minY {
      let h = min(l.height, r.height) * Self.neck
      let mid = (max(l.minY, r.minY) + min(l.maxY, r.maxY)) / 2
      return CGRect(x: l.midX, y: mid - h / 2, width: r.midX - l.midX, height: h)
    }
    if gapY > gapX, gapY <= spacing, t.maxX > u.minX, u.maxX > t.minX {
      let w = min(t.width, u.width) * Self.neck
      let mid = (max(t.minX, u.minX) + min(t.maxX, u.maxX)) / 2
      return CGRect(x: mid - w / 2, y: t.midY, width: w, height: u.midY - t.midY)
    }
    return nil
  }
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
    modifier(_CeriseEnvironmentModifier { $0.buttonBorderShape = shape.kind })
  }
}

// MARK: - Drawing glass

/// The corner radius a glass shape has in a frame of `size`: half the
/// short side for capsules, circles and the default shape, a rounded
/// rectangle's own radius, and none for a rectangle. Other shapes are
/// drawn as capsules.
@available(iOS 13.0, *)
func _glassCornerRadius<S: Shape>(_ shape: S) -> @Sendable (CGSize) -> CGFloat {
  if let r = shape as? RoundedRectangle {
    let radius = r.cornerSize.width
    return { size in min(radius, min(size.width, size.height) / 2) }
  }
  if shape is Rectangle { return { _ in 0 } }
  return { size in min(size.width, size.height) / 2 }
}

/// `glassEffect(_:in:)`: the content over glass in its frame.
@available(iOS 26.0, *)
struct _GlassEffectModifier: ViewModifier, _PrimitiveModifier {
  let glass: Glass
  let cornerRadius: @Sendable (CGSize) -> CGFloat
  typealias Body = Never
  func body(content: Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    let child = _single(content(ctx))
    if glass.isIdentity { return [child] }
    let tint = glass.tintColor.map { $0._resolve(ctx.env) }
    return [_GlassNode(child: child, clear: glass.isClear, tint: tint, cornerRadius: cornerRadius)]
  }
}

/// A view drawn over glass that fills its frame.
@available(iOS 13.0, *)
final class _GlassNode: _Node {
  let child: _Node
  let clear: Bool
  let tint: UIColor?
  let cornerRadius: (CGSize) -> CGFloat

  init(child: _Node, clear: Bool, tint: UIColor?, cornerRadius: @escaping (CGSize) -> CGFloat) {
    self.child = child
    self.clear = clear
    self.tint = tint
    self.cornerRadius = cornerRadius
  }

  override var children: [_Node] { [child] }
  override func size(_ p: _Proposal) -> CGSize { child.size(p) }
  override func place(_ rect: CGRect) {
    frame = rect
    child.place(rect)
  }

  override func render(into host: _RenderTarget) {
    host.view.addSubview(_glassView(frame, clear: clear, tint: tint, cornerRadius: cornerRadius(frame.size)))
    child.render(into: host)
  }
}

/// UIKit's Liquid Glass in `frame`: a visual effect view with a glass
/// effect, with a hairline edge and a soft shadow, as iOS 26 draws it.
@available(iOS 13.0, *)
@MainActor
func _glassView(_ frame: CGRect, clear: Bool = false, tint: UIColor? = nil, cornerRadius: CGFloat,
                edged: Bool = true) -> UIView {
  let view: UIView
  if #available(iOS 26.0, *) {
    let effect = UIGlassEffect(style: clear ? .clear : .regular)
    effect.tintColor = tint
    view = UIVisualEffectView(effect: effect)
  } else {
    view = UIView()
    view.backgroundColor = tint ?? UIColor(white: 1, alpha: 0.7)
  }
  view.frame = frame
  view.layer.cornerRadius = cornerRadius
  if edged {
    view.layer.borderWidth = 1 / 3
    view.layer.borderColor = UIColor(white: 0, alpha: 0.12).cgColor
    view.layer.shadowColor = UIColor(white: 0, alpha: 1).cgColor
    view.layer.shadowOpacity = 0.08
    view.layer.shadowRadius = 8
    view.layer.shadowOffset = .zero
  }
  view.isUserInteractionEnabled = false
  return view
}
