// More shapes, and filling and stroking them: Circle, Ellipse, Capsule,
// RoundedRectangle, UnevenRoundedRectangle, StrokeStyle, fill, stroke,
// strokeBorder and trim, and the radial, elliptical and angular gradients.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui/shapes). Bodies are cerise's
// own.

import UIKit
@_spi(Cerise) import SwiftUICore

/// How the corners of a rounded rectangle are drawn.
@available(iOS 13.0, *)
public enum RoundedCornerStyle: Equatable, Hashable, Sendable {
  case circular
  case continuous
}

/// A shape that can be inset, so that it can be stroked inside its frame.
@available(iOS 13.0, *)
public protocol InsettableShape: Shape {
  associatedtype InsetShape: InsettableShape
  func inset(by amount: CGFloat) -> InsetShape
}

/// A circle centered in the frame of the view containing it.
@available(iOS 13.0, *)
public struct Circle: InsettableShape {
  internal var _inset: CGFloat = 0
  nonisolated public init() {}
  public func path(in rect: CGRect) -> Path {
    let side = min(rect.width, rect.height) - 2 * _inset
    let r = CGRect(x: rect.midX - side / 2, y: rect.midY - side / 2, width: max(0, side), height: max(0, side))
    return Path(ellipseIn: r)
  }
  public func inset(by amount: CGFloat) -> Circle { var c = self; c._inset += amount; return c }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// An ellipse aligned inside the frame of the view containing it.
@available(iOS 13.0, *)
public struct Ellipse: InsettableShape {
  internal var _inset: CGFloat = 0
  nonisolated public init() {}
  public func path(in rect: CGRect) -> Path { Path(ellipseIn: rect.insetBy(dx: _inset, dy: _inset)) }
  public func inset(by amount: CGFloat) -> Ellipse { var e = self; e._inset += amount; return e }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A capsule shape aligned inside the frame of the view containing it.
@available(iOS 13.0, *)
public struct Capsule: InsettableShape {
  public var style: RoundedCornerStyle
  internal var _inset: CGFloat = 0
  nonisolated public init(style: RoundedCornerStyle = .continuous) { self.style = style }
  public func path(in rect: CGRect) -> Path {
    let r = rect.insetBy(dx: _inset, dy: _inset)
    return Path(roundedRect: r, cornerRadius: min(r.width, r.height) / 2)
  }
  public func inset(by amount: CGFloat) -> Capsule { var c = self; c._inset += amount; return c }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A rectangular shape with rounded corners.
@available(iOS 13.0, *)
public struct RoundedRectangle: InsettableShape {
  public var cornerSize: CGSize
  public var style: RoundedCornerStyle
  internal var _inset: CGFloat = 0

  nonisolated public init(cornerSize: CGSize, style: RoundedCornerStyle = .continuous) {
    self.cornerSize = cornerSize
    self.style = style
  }

  nonisolated public init(cornerRadius: CGFloat, style: RoundedCornerStyle = .continuous) {
    self.init(cornerSize: CGSize(width: cornerRadius, height: cornerRadius), style: style)
  }

  public func path(in rect: CGRect) -> Path {
    let r = rect.insetBy(dx: _inset, dy: _inset)
    return Path(roundedRect: r, cornerRadius: max(0, min(cornerSize.width, cornerSize.height) - _inset))
  }
  public func inset(by amount: CGFloat) -> RoundedRectangle { var s = self; s._inset += amount; return s }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// The corner radii of a rectangle.
@available(iOS 16.0, *)
public struct RectangleCornerRadii: Equatable, Sendable {
  public var topLeading: CGFloat
  public var bottomLeading: CGFloat
  public var bottomTrailing: CGFloat
  public var topTrailing: CGFloat
  nonisolated public init(topLeading: CGFloat = 0, bottomLeading: CGFloat = 0, bottomTrailing: CGFloat = 0,
              topTrailing: CGFloat = 0) {
    self.topLeading = topLeading
    self.bottomLeading = bottomLeading
    self.bottomTrailing = bottomTrailing
    self.topTrailing = topTrailing
  }
}

/// A rectangle whose corners can each have their own radius.
@available(iOS 16.0, *)
public struct UnevenRoundedRectangle: InsettableShape {
  public var cornerRadii: RectangleCornerRadii
  public var style: RoundedCornerStyle
  internal var _inset: CGFloat = 0

  nonisolated public init(cornerRadii: RectangleCornerRadii, style: RoundedCornerStyle = .continuous) {
    self.cornerRadii = cornerRadii
    self.style = style
  }

  nonisolated public init(topLeadingRadius: CGFloat = 0, bottomLeadingRadius: CGFloat = 0,
              bottomTrailingRadius: CGFloat = 0, topTrailingRadius: CGFloat = 0,
              style: RoundedCornerStyle = .continuous) {
    self.init(cornerRadii: RectangleCornerRadii(
      topLeading: topLeadingRadius, bottomLeading: bottomLeadingRadius,
      bottomTrailing: bottomTrailingRadius, topTrailing: topTrailingRadius), style: style)
  }

  public func path(in rect: CGRect) -> Path {
    let r = rect.insetBy(dx: _inset, dy: _inset)
    let p = CGMutablePath()
    let c = cornerRadii
    p.move(to: CGPoint(x: r.minX + c.topLeading, y: r.minY))
    p.addArc(tangent1End: CGPoint(x: r.maxX, y: r.minY), tangent2End: CGPoint(x: r.maxX, y: r.maxY), radius: c.topTrailing)
    p.addArc(tangent1End: CGPoint(x: r.maxX, y: r.maxY), tangent2End: CGPoint(x: r.minX, y: r.maxY), radius: c.bottomTrailing)
    p.addArc(tangent1End: CGPoint(x: r.minX, y: r.maxY), tangent2End: CGPoint(x: r.minX, y: r.minY), radius: c.bottomLeading)
    p.addArc(tangent1End: CGPoint(x: r.minX, y: r.minY), tangent2End: CGPoint(x: r.maxX, y: r.minY), radius: c.topLeading)
    p.closeSubpath()
    return Path(p)
  }
  public func inset(by amount: CGFloat) -> UnevenRoundedRectangle { var s = self; s._inset += amount; return s }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension Rectangle: InsettableShape {
  public func inset(by amount: CGFloat) -> _Inset { _Inset(amount: amount) }

  /// A rectangle inset by an amount.
  public struct _Inset: InsettableShape {
    internal var amount: CGFloat
    public func path(in rect: CGRect) -> Path { Path(rect.insetBy(dx: amount, dy: amount)) }
    public func inset(by amount: CGFloat) -> _Inset { _Inset(amount: self.amount + amount) }
    public typealias Body = Never
    public var body: Never { _unimplemented() }
  }
}

@available(iOS 13.0, *)
extension Shape where Self == Circle {
  @_alwaysEmitIntoClient public static var circle: Circle { Circle() }
}

@available(iOS 13.0, *)
extension Shape where Self == Capsule {
  @_alwaysEmitIntoClient public static var capsule: Capsule { Capsule() }
  @_alwaysEmitIntoClient public static func capsule(style: RoundedCornerStyle) -> Capsule { Capsule(style: style) }
}

@available(iOS 13.0, *)
extension Shape where Self == Ellipse {
  @_alwaysEmitIntoClient public static var ellipse: Ellipse { Ellipse() }
}

@available(iOS 13.0, *)
extension Shape where Self == RoundedRectangle {
  @_alwaysEmitIntoClient
  public static func rect(cornerRadius: CGFloat, style: RoundedCornerStyle = .continuous) -> RoundedRectangle {
    RoundedRectangle(cornerRadius: cornerRadius, style: style)
  }
  @_alwaysEmitIntoClient
  public static func rect(cornerSize: CGSize, style: RoundedCornerStyle = .continuous) -> RoundedRectangle {
    RoundedRectangle(cornerSize: cornerSize, style: style)
  }
}

@available(iOS 16.0, *)
extension Shape where Self == UnevenRoundedRectangle {
  @_alwaysEmitIntoClient
  public static func rect(topLeadingRadius: CGFloat = 0, bottomLeadingRadius: CGFloat = 0,
                          bottomTrailingRadius: CGFloat = 0, topTrailingRadius: CGFloat = 0,
                          style: RoundedCornerStyle = .continuous) -> UnevenRoundedRectangle {
    UnevenRoundedRectangle(topLeadingRadius: topLeadingRadius, bottomLeadingRadius: bottomLeadingRadius,
                           bottomTrailingRadius: bottomTrailingRadius, topTrailingRadius: topTrailingRadius,
                           style: style)
  }
}

/// The characteristics of a stroke.
@available(iOS 13.0, *)
public struct StrokeStyle: Equatable, Sendable {
  public var lineWidth: CGFloat
  public var lineCap: CGLineCap
  public var lineJoin: CGLineJoin
  public var miterLimit: CGFloat
  public var dash: [CGFloat]
  public var dashPhase: CGFloat

  nonisolated public init(lineWidth: CGFloat = 1, lineCap: CGLineCap = .butt, lineJoin: CGLineJoin = .miter,
              miterLimit: CGFloat = 10, dash: [CGFloat] = [CGFloat](), dashPhase: CGFloat = 0) {
    self.lineWidth = lineWidth
    self.lineCap = lineCap
    self.lineJoin = lineJoin
    self.miterLimit = miterLimit
    self.dash = dash
    self.dashPhase = dashPhase
  }
}

// MARK: - Shape views

/// A shape filled or stroked with a style.
@available(iOS 13.0, *)
public struct _ShapeView<Content: Shape, Style: ShapeStyle>: View {
  public var shape: Content
  public var style: Style
  public var fillStyle: FillStyle
  internal var stroke: StrokeStyle?
  internal var inside = false

  nonisolated public init(shape: Content, style: Style, fillStyle: FillStyle = FillStyle()) {
    self.shape = shape
    self.style = style
    self.fillStyle = fillStyle
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A part of a shape's outline, from one fraction of it to another.
@available(iOS 13.0, *)
public struct _TrimmedShape<S: Shape>: Shape {
  public var shape: S
  public var startFraction: CGFloat
  public var endFraction: CGFloat

  nonisolated public init(shape: S, startFraction: CGFloat = 0, endFraction: CGFloat = 1) {
    self.shape = shape
    self.startFraction = startFraction
    self.endFraction = endFraction
  }

  public func path(in rect: CGRect) -> Path {
    // cerise draws the whole outline unless nothing of it is left.
    endFraction <= startFraction ? Path() : shape.path(in: rect)
  }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension Shape {
  /// Fills this shape with a color or gradient.
  public func fill<S: ShapeStyle>(_ content: S, style: FillStyle = FillStyle()) -> some View {
    _ShapeView(shape: self, style: content, fillStyle: style)
  }

  /// Fills this shape with the foreground color.
  public func fill(style: FillStyle = FillStyle()) -> some View {
    _ShapeView(shape: self, style: ForegroundStyle(), fillStyle: style)
  }

  /// Traces the outline of this shape with a color or gradient.
  public func stroke<S: ShapeStyle>(_ content: S, style: StrokeStyle) -> some View {
    var v = _ShapeView(shape: self, style: content)
    v.stroke = style
    return v
  }

  /// Traces the outline of this shape with a color or gradient.
  public func stroke<S: ShapeStyle>(_ content: S, lineWidth: CGFloat = 1) -> some View {
    stroke(content, style: StrokeStyle(lineWidth: lineWidth))
  }

  /// Traces the outline of this shape with the foreground color.
  public func stroke(style: StrokeStyle) -> some View {
    stroke(ForegroundStyle(), style: style)
  }

  /// Traces the outline of this shape with the foreground color.
  public func stroke(lineWidth: CGFloat = 1) -> some View {
    stroke(ForegroundStyle(), style: StrokeStyle(lineWidth: lineWidth))
  }

  /// Trims this shape by a fractional amount based on its representation as
  /// a path.
  public func trim(from startFraction: CGFloat = 0, to endFraction: CGFloat = 1) -> some Shape {
    _TrimmedShape(shape: self, startFraction: startFraction, endFraction: endFraction)
  }
}

@available(iOS 13.0, *)
extension InsettableShape {
  /// Strokes this shape inside its frame.
  public func strokeBorder<S: ShapeStyle>(_ content: S, style: StrokeStyle, antialiased: Bool = true) -> some View {
    var v = _ShapeView(shape: self, style: content)
    v.stroke = style
    v.inside = true
    return v
  }

  /// Strokes this shape inside its frame.
  public func strokeBorder<S: ShapeStyle>(_ content: S, lineWidth: CGFloat = 1, antialiased: Bool = true) -> some View {
    strokeBorder(content, style: StrokeStyle(lineWidth: lineWidth), antialiased: antialiased)
  }

  /// Strokes this shape inside its frame with the foreground color.
  public func strokeBorder(style: StrokeStyle, antialiased: Bool = true) -> some View {
    strokeBorder(ForegroundStyle(), style: style, antialiased: antialiased)
  }

  /// Strokes this shape inside its frame with the foreground color.
  public func strokeBorder(lineWidth: CGFloat = 1, antialiased: Bool = true) -> some View {
    strokeBorder(ForegroundStyle(), style: StrokeStyle(lineWidth: lineWidth), antialiased: antialiased)
  }
}

// MARK: - Gradients

/// A radial gradient.
@available(iOS 13.0, *)
public struct RadialGradient: ShapeStyle, View {
  internal var gradient: Gradient
  internal var center: UnitPoint
  internal var startRadius: CGFloat
  internal var endRadius: CGFloat

  nonisolated public init(gradient: Gradient, center: UnitPoint, startRadius: CGFloat, endRadius: CGFloat) {
    self.gradient = gradient
    self.center = center
    self.startRadius = startRadius
    self.endRadius = endRadius
  }

  nonisolated public init(colors: [Color], center: UnitPoint, startRadius: CGFloat, endRadius: CGFloat) {
    self.init(gradient: Gradient(colors: colors), center: center, startRadius: startRadius, endRadius: endRadius)
  }

  nonisolated public init(stops: [Gradient.Stop], center: UnitPoint, startRadius: CGFloat, endRadius: CGFloat) {
    self.init(gradient: Gradient(stops: stops), center: center, startRadius: startRadius, endRadius: endRadius)
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A radial gradient that fills the shape it is drawn in as an ellipse.
@available(iOS 15.0, *)
public struct EllipticalGradient: ShapeStyle, View {
  internal var gradient: Gradient
  internal var center: UnitPoint

  nonisolated public init(gradient: Gradient, center: UnitPoint = .center, startRadiusFraction: CGFloat = 0,
              endRadiusFraction: CGFloat = 0.5) {
    self.gradient = gradient
    self.center = center
  }

  nonisolated public init(colors: [Color], center: UnitPoint = .center, startRadiusFraction: CGFloat = 0,
              endRadiusFraction: CGFloat = 0.5) {
    self.init(gradient: Gradient(colors: colors), center: center)
  }

  nonisolated public init(stops: [Gradient.Stop], center: UnitPoint = .center, startRadiusFraction: CGFloat = 0,
              endRadiusFraction: CGFloat = 0.5) {
    self.init(gradient: Gradient(stops: stops), center: center)
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// An angular (conic) gradient.
@available(iOS 13.0, *)
public struct AngularGradient: ShapeStyle, View {
  internal var gradient: Gradient
  internal var center: UnitPoint

  nonisolated public init(gradient: Gradient, center: UnitPoint, startAngle: Angle = .zero, endAngle: Angle = .zero) {
    self.gradient = gradient
    self.center = center
  }

  nonisolated public init(colors: [Color], center: UnitPoint, startAngle: Angle = .zero, endAngle: Angle = .zero) {
    self.init(gradient: Gradient(colors: colors), center: center, startAngle: startAngle, endAngle: endAngle)
  }

  nonisolated public init(gradient: Gradient, center: UnitPoint, angle: Angle = .zero) {
    self.init(gradient: gradient, center: center, startAngle: angle, endAngle: angle)
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension Path {
  /// An ellipse inscribed in a rectangle.
  nonisolated public init(ellipseIn rect: CGRect) {
    let p = CGMutablePath()
    p.addEllipse(in: rect)
    _cgPath = p
  }

  /// A path from a Core Graphics path.
  nonisolated public init(_ path: CGPath) {
    _cgPath = path
  }

  /// A path built by `callback`.
  nonisolated public init(_ callback: (inout Path) -> ()) {
    var p = Path()
    callback(&p)
    self = p
  }

  private var _mutable: CGMutablePath {
    mutating get {
      let m = _cgPath.mutableCopy() ?? CGMutablePath()
      _cgPath = m
      return m
    }
  }

  public mutating func move(to end: CGPoint) { _mutable.move(to: end) }
  public mutating func addLine(to end: CGPoint) { _mutable.addLine(to: end) }
  public mutating func addLines(_ lines: [CGPoint]) { _mutable.addLines(between: lines) }
  public mutating func addQuadCurve(to end: CGPoint, control: CGPoint) {
    _mutable.addQuadCurve(to: end, control: control)
  }
  public mutating func addCurve(to end: CGPoint, control1: CGPoint, control2: CGPoint) {
    _mutable.addCurve(to: end, control1: control1, control2: control2)
  }
  public mutating func addRect(_ rect: CGRect, transform: CGAffineTransform = .identity) {
    _mutable.addRect(rect, transform: transform)
  }
  public mutating func addRoundedRect(in rect: CGRect, cornerSize: CGSize, style: RoundedCornerStyle = .continuous,
                                      transform: CGAffineTransform = .identity) {
    _mutable.addRoundedRect(in: rect, cornerWidth: cornerSize.width, cornerHeight: cornerSize.height,
                            transform: transform)
  }
  public mutating func addEllipse(in rect: CGRect, transform: CGAffineTransform = .identity) {
    _mutable.addEllipse(in: rect, transform: transform)
  }
  public mutating func addArc(center: CGPoint, radius: CGFloat, startAngle: Angle, endAngle: Angle,
                              clockwise: Bool, transform: CGAffineTransform = .identity) {
    _mutable.addArc(center: center, radius: radius, startAngle: CGFloat(startAngle.radians),
                    endAngle: CGFloat(endAngle.radians), clockwise: clockwise, transform: transform)
  }
  public mutating func closeSubpath() { _mutable.closeSubpath() }

  /// The rectangle that contains every point of the path.
  public var boundingRect: CGRect { _cgPath.boundingBoxOfPath }
  public var isEmpty: Bool { _cgPath.isEmpty }
}

// MARK: - Building

@available(iOS 13.0, *)
extension Circle: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _shapeNodes(self, ctx) }
}

@available(iOS 13.0, *)
extension Ellipse: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _shapeNodes(self, ctx) }
}

@available(iOS 13.0, *)
extension Capsule: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _shapeNodes(self, ctx) }
}

@available(iOS 13.0, *)
extension RoundedRectangle: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _shapeNodes(self, ctx) }
}

@available(iOS 16.0, *)
extension UnevenRoundedRectangle: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _shapeNodes(self, ctx) }
}

@available(iOS 13.0, *)
extension Rectangle._Inset: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _shapeNodes(self, ctx) }
}

@available(iOS 13.0, *)
extension _TrimmedShape: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _shapeNodes(self, ctx) }
}

@available(iOS 13.0, *)
extension _ShapeView: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    let color = (style as? any _ResolvableStyle)?._resolve(ctx.env) ?? ctx.env.foregroundColor
    let shape = self.shape
    guard let stroke else {
      return [_ShapeNode(path: { shape.path(in: $0).cgPath }, color: color)]
    }
    let inset = inside ? stroke.lineWidth / 2 : 0
    return [_StrokeNode(path: { shape.path(in: $0.insetBy(dx: inset, dy: inset)).cgPath },
                        color: color, style: stroke)]
  }
}

/// A shape's outline, stroked.
@available(iOS 13.0, *)
final class _StrokeNode: _Node {
  let path: (CGRect) -> CGPath
  let color: UIColor
  let style: StrokeStyle

  init(path: @escaping (CGRect) -> CGPath, color: UIColor, style: StrokeStyle) {
    self.path = path
    self.color = color
    self.style = style
  }

  override func size(_ p: _Proposal) -> CGSize {
    CGSize(width: p.width ?? 10, height: p.height ?? 10)
  }

  override func render(into host: _RenderTarget) {
    let view = UIView(frame: frame)
    let layer = CAShapeLayer()
    layer.path = path(CGRect(origin: .zero, size: frame.size))
    layer.fillColor = nil
    layer.strokeColor = color.cgColor
    layer.lineWidth = style.lineWidth
    layer.lineDashPattern = style.dash.isEmpty ? nil : style.dash.map { NSNumber(value: Double($0)) }
    view.layer.addSublayer(layer)
    host.view.addSubview(view)
  }
}

@available(iOS 13.0, *)
extension Gradient {
  /// The gradient's first color, which cerise draws gradients as.
  var _firstColor: Color { stops.first?.color ?? Color(white: 0, opacity: 0) }
}

@available(iOS 13.0, *)
extension RadialGradient: _PrimitiveView, _ResolvableStyle {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { gradient._firstColor._nodes(ctx) }
  func _resolve(_ env: _Environment) -> UIColor { gradient._firstColor._resolve(env) }
}

@available(iOS 15.0, *)
extension EllipticalGradient: _PrimitiveView, _ResolvableStyle {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { gradient._firstColor._nodes(ctx) }
  func _resolve(_ env: _Environment) -> UIColor { gradient._firstColor._resolve(env) }
}

@available(iOS 13.0, *)
extension AngularGradient: _PrimitiveView, _ResolvableStyle {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { gradient._firstColor._nodes(ctx) }
  func _resolve(_ env: _Environment) -> UIColor { gradient._firstColor._resolve(env) }
}
