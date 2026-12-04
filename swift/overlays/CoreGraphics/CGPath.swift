// The CoreGraphics Swift overlay: CGPath and CGMutablePath methods that take
// points and default transforms, built on the __-prefixed C functions that
// CoreGraphics.apinotes renames.
//
// Adapted from the Swift project's CoreGraphics overlay
// (stdlib/public/Darwin/CoreGraphics/CoreGraphics.swift, swift-5.2.5-RELEASE),
// Copyright (c) 2014 - 2017 Apple Inc. and the Swift project authors,
// licensed under Apache License v2.0 with Runtime Library Exception. See
// swift/README.md. The iOS 16 boolean operations follow Apple's
// documentation for CGPath.
//
// Inlined into the app, so the dylib exports nothing new.

@_exported import CoreGraphics // Clang module

extension CGPath {
  @_alwaysEmitIntoClient
  public func copy(dashingWithPhase phase: CGFloat, lengths: [CGFloat],
   transform: CGAffineTransform = .identity) -> CGPath {
    return CGPath(__byDashing: self, transform: [transform],
     phase: phase, lengths: lengths, count: lengths.count)!
  }

  @_alwaysEmitIntoClient
  public func copy(strokingWithWidth lineWidth: CGFloat, lineCap: CGLineCap,
   lineJoin: CGLineJoin, miterLimit: CGFloat,
   transform: CGAffineTransform = .identity) -> CGPath {
    return CGPath(__byStroking: self, transform: [transform],
     lineWidth: lineWidth, lineCap: lineCap, lineJoin: lineJoin,
     miterLimit: miterLimit)!
  }

  @_alwaysEmitIntoClient
  public func contains(_ point: CGPoint, using rule: CGPathFillRule = .winding,
   transform: CGAffineTransform = .identity) -> Bool {
    return self.__containsPoint(transform: [transform],
     point: point, eoFill: (rule == .evenOdd))
  }

  @available(iOS 16.0, *)
  @_alwaysEmitIntoClient
  public func normalized(using rule: CGPathFillRule = .winding) -> CGPath {
    __normalized(evenOddFillRule: rule == .evenOdd) ?? self
  }

  @available(iOS 16.0, *)
  @_alwaysEmitIntoClient
  public func union(_ other: CGPath, using rule: CGPathFillRule = .winding) -> CGPath {
    __union(other, evenOddFillRule: rule == .evenOdd) ?? CGMutablePath()
  }

  @available(iOS 16.0, *)
  @_alwaysEmitIntoClient
  public func intersection(_ other: CGPath, using rule: CGPathFillRule = .winding) -> CGPath {
    __intersection(other, evenOddFillRule: rule == .evenOdd) ?? CGMutablePath()
  }

  @available(iOS 16.0, *)
  @_alwaysEmitIntoClient
  public func subtracting(_ other: CGPath, using rule: CGPathFillRule = .winding) -> CGPath {
    __subtracting(other, evenOddFillRule: rule == .evenOdd) ?? CGMutablePath()
  }

  @available(iOS 16.0, *)
  @_alwaysEmitIntoClient
  public func symmetricDifference(_ other: CGPath, using rule: CGPathFillRule = .winding) -> CGPath {
    __symmetricDifference(other, evenOddFillRule: rule == .evenOdd) ?? CGMutablePath()
  }

  @available(iOS 16.0, *)
  @_alwaysEmitIntoClient
  public func lineSubtracting(_ other: CGPath, using rule: CGPathFillRule = .winding) -> CGPath {
    __lineSubtracting(other, evenOddFillRule: rule == .evenOdd) ?? CGMutablePath()
  }

  @available(iOS 16.0, *)
  @_alwaysEmitIntoClient
  public func lineIntersection(_ other: CGPath, using rule: CGPathFillRule = .winding) -> CGPath {
    __lineIntersection(other, evenOddFillRule: rule == .evenOdd) ?? CGMutablePath()
  }

  @available(iOS 16.0, *)
  @_alwaysEmitIntoClient
  public func componentsSeparated(using rule: CGPathFillRule = .winding) -> [CGPath] {
    (__componentsSeparated(evenOddFillRule: rule == .evenOdd) as? [CGPath]) ?? []
  }

  @available(iOS 16.0, *)
  @_alwaysEmitIntoClient
  public func intersects(_ other: CGPath, using rule: CGPathFillRule = .winding) -> Bool {
    __intersects(other, evenOddFillRule: rule == .evenOdd)
  }
}

extension CGMutablePath {
  @_alwaysEmitIntoClient
  public func addRoundedRect(in rect: CGRect, cornerWidth: CGFloat,
   cornerHeight: CGFloat, transform: CGAffineTransform = .identity) {
    self.__addRoundedRect(transform: [transform], rect: rect,
     cornerWidth: cornerWidth, cornerHeight: cornerHeight)
  }

  @_alwaysEmitIntoClient
  public func move(to point: CGPoint,
   transform: CGAffineTransform = .identity) {
    self.__moveTo(transform: [transform], x: point.x, y: point.y)
  }

  @_alwaysEmitIntoClient
  public func addLine(to point: CGPoint,
   transform: CGAffineTransform = .identity) {
    self.__addLineTo(transform: [transform], x: point.x, y: point.y)
  }

  @_alwaysEmitIntoClient
  public func addQuadCurve(to end: CGPoint, control: CGPoint,
   transform: CGAffineTransform = .identity) {
    self.__addQuadCurve(transform: [transform], cpx: control.x, cpy: control.y,
     endingAtX: end.x, y: end.y)
  }

  @_alwaysEmitIntoClient
  public func addCurve(to end: CGPoint, control1: CGPoint, control2: CGPoint,
   transform: CGAffineTransform = .identity) {
    self.__addCurve(transform: [transform], cp1x: control1.x, cp1y: control1.y,
     cp2x: control2.x, cp2y: control2.y, endingAtX: end.x, y: end.y)
  }

  @_alwaysEmitIntoClient
  public func addRect(_ rect: CGRect,
   transform: CGAffineTransform = .identity) {
    self.__addRect(transform: [transform], rect: rect)
  }

  @_alwaysEmitIntoClient
  public func addRects(_ rects: [CGRect],
   transform: CGAffineTransform = .identity) {
    self.__addRects(transform: [transform], rects: rects, count: rects.count)
  }

  @_alwaysEmitIntoClient
  public func addLines(between points: [CGPoint],
   transform: CGAffineTransform = .identity) {
    self.__addLines(transform: [transform],
     between: points, count: points.count)
  }

  @_alwaysEmitIntoClient
  public func addEllipse(in rect: CGRect,
   transform: CGAffineTransform = .identity) {
    self.__addEllipse(transform: [transform], rect: rect)
  }

  @_alwaysEmitIntoClient
  public func addRelativeArc(center: CGPoint, radius: CGFloat,
   startAngle: CGFloat, delta: CGFloat,
   transform: CGAffineTransform = .identity) {
    self.__addRelativeArc(transform: [transform], x: center.x, y: center.y,
     radius: radius, startAngle: startAngle, delta: delta)
  }

  @_alwaysEmitIntoClient
  public func addArc(center: CGPoint, radius: CGFloat,
   startAngle: CGFloat, endAngle: CGFloat, clockwise: Bool,
   transform: CGAffineTransform = .identity) {
    self.__addArc(transform: [transform], x: center.x, y: center.y,
     radius: radius, startAngle: startAngle, endAngle: endAngle,
     clockwise: clockwise)
  }

  @_alwaysEmitIntoClient
  public func addArc(tangent1End: CGPoint, tangent2End: CGPoint,
   radius: CGFloat, transform: CGAffineTransform = .identity) {
    self.__addArc(transform: [transform], x1: tangent1End.x, y1: tangent1End.y,
     x2: tangent2End.x, y2: tangent2End.y, radius: radius)
  }

  @_alwaysEmitIntoClient
  public func addPath(_ path: CGPath,
   transform: CGAffineTransform = .identity) {
    self.__addPath(transform: [transform], path: path)
  }
}
