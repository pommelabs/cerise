// The CoreGraphics Swift overlay: CGContext methods that take Swift arrays
// and points, built on the __-prefixed C functions that
// CoreGraphics.apinotes renames.
//
// Adapted from the Swift project's CoreGraphics overlay
// (stdlib/public/Darwin/CoreGraphics/CoreGraphics.swift, swift-5.2.5-RELEASE),
// Copyright (c) 2014 - 2017 Apple Inc. and the Swift project authors,
// licensed under Apache License v2.0 with Runtime Library Exception. See
// swift/README.md.
//
// Inlined into the app, so the dylib exports nothing new.

@_exported import CoreGraphics // Clang module

extension CGContext {
  @_alwaysEmitIntoClient
  public func setLineDash(phase: CGFloat, lengths: [CGFloat]) {
    self.__setLineDash(phase: phase, lengths: lengths, count: lengths.count)
  }

  @_alwaysEmitIntoClient
  public func move(to point: CGPoint) {
    self.__moveTo(x: point.x, y: point.y)
  }

  @_alwaysEmitIntoClient
  public func addLine(to point: CGPoint) {
    self.__addLineTo(x: point.x, y: point.y)
  }

  @_alwaysEmitIntoClient
  public func addCurve(to end: CGPoint, control1: CGPoint, control2: CGPoint) {
    self.__addCurveTo(cp1x: control1.x, cp1y: control1.y,
      cp2x: control2.x, cp2y: control2.y, endingAtX: end.x, y: end.y)
  }

  @_alwaysEmitIntoClient
  public func addQuadCurve(to end: CGPoint, control: CGPoint) {
    self.__addQuadCurveTo(cpx: control.x, cpy: control.y,
      endingAtX: end.x, y: end.y)
  }

  @_alwaysEmitIntoClient
  public func addRects(_ rects: [CGRect]) {
    self.__addRects(rects, count: rects.count)
  }

  @_alwaysEmitIntoClient
  public func addLines(between points: [CGPoint]) {
    self.__addLines(between: points, count: points.count)
  }

  @_alwaysEmitIntoClient
  public func addArc(center: CGPoint, radius: CGFloat, startAngle: CGFloat,
    endAngle: CGFloat, clockwise: Bool) {
    self.__addArc(centerX: center.x, y: center.y, radius: radius,
      startAngle: startAngle, endAngle: endAngle, clockwise: clockwise ? 1 : 0)
  }

  @_alwaysEmitIntoClient
  public func addArc(tangent1End: CGPoint, tangent2End: CGPoint,
    radius: CGFloat) {
    self.__addArc(x1: tangent1End.x, y1: tangent1End.y,
      x2: tangent2End.x, y2: tangent2End.y, radius: radius)
  }

  /// Fills the current path using the given rule (winding by default).
  @_alwaysEmitIntoClient
  public func fillPath(using rule: CGPathFillRule = .winding) {
    switch rule {
    case .winding: self.__fillPath()
    case .evenOdd: self.__eoFillPath()
    @unknown default: self.__fillPath()
    }
  }

  /// Intersects the clipping region with the current path, using the given
  /// rule (winding by default).
  @_alwaysEmitIntoClient
  public func clip(using rule: CGPathFillRule = .winding) {
    switch rule {
    case .winding: self.__clip()
    case .evenOdd: self.__eoClip()
    @unknown default: self.__clip()
    }
  }

  @_alwaysEmitIntoClient
  public func fill(_ rects: [CGRect]) {
    self.__fill(rects, count: rects.count)
  }

  @_alwaysEmitIntoClient
  public func strokeLineSegments(between points: [CGPoint]) {
    self.__strokeLineSegments(between: points, count: points.count)
  }

  @_alwaysEmitIntoClient
  public func clip(to rects: [CGRect]) {
    self.__clip(to: rects, count: rects.count)
  }

  @_alwaysEmitIntoClient
  public func draw(_ image: CGImage, in rect: CGRect, byTiling: Bool = false) {
    if byTiling {
      self.__draw(in: rect, byTiling: image)
    } else {
      self.__draw(in: rect, image: image)
    }
  }

  @_alwaysEmitIntoClient
  public var textPosition: CGPoint {
    get { return self.__textPosition }
    set { self.__setTextPosition(x: newValue.x, y: newValue.y) }
  }

  @_alwaysEmitIntoClient
  public func showGlyphs(_ glyphs: [CGGlyph], at positions: [CGPoint]) {
    precondition(glyphs.count == positions.count)
    self.__showGlyphs(glyphs, atPositions: positions, count: glyphs.count)
  }
}

extension CGRect {
  @_transparent
  public func divided(atDistance: CGFloat, from fromEdge: CGRectEdge)
    -> (slice: CGRect, remainder: CGRect)
  {
    var slice = CGRect.zero
    var remainder = CGRect.zero
    self.__divided(slice: &slice, remainder: &remainder, atDistance: atDistance,
      from: fromEdge)
    return (slice, remainder)
  }
}
