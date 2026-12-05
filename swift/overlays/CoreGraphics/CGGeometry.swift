// The CoreGraphics Swift overlay: convenience initializers and constants for
// the geometry structs.
//
// Adapted from the Swift project's CoreGraphics overlay
// (stdlib/public/Darwin/CoreGraphics, swift-5.2.5-RELEASE), Copyright (c) 2014 -
// 2017 Apple Inc. and the Swift project authors, licensed under Apache License
// v2.0 with Runtime Library Exception. See swift/README.md.
//
// Everything here is @_transparent, so it is inlined into the app. An Xcode
// 27.2 build of conformance's hello-swift calls CGRect(x:y:width:height:)
// without importing any Swift CoreGraphics symbol.
// The computed properties (width, midY, ...) are the C functions themselves,
// renamed by CoreGraphics.apinotes.
//
// The Equatable conformances are in Equatable.swift; the
// CustomDebugStringConvertible ones are at the end of this file. Not here
// yet: the Codable conformances, which also live in the OS's
// libswiftCoreGraphics.

@_exported import CoreGraphics // Clang module

@_exported import CoreFoundation // the Swift overlay, which has CGFloat


extension CGPoint {
  @_transparent
  public static var zero: CGPoint { CGPoint(x: 0.0, y: 0.0) }

  @_transparent
  public init(x: Int, y: Int) {
    self.init(x: CGFloat(x), y: CGFloat(y))
  }

  @_transparent
  public init(x: Double, y: Double) {
    self.init(x: CGFloat(x), y: CGFloat(y))
  }

}

extension CGSize {
  @_transparent
  public static var zero: CGSize { CGSize(width: 0.0, height: 0.0) }

  @_transparent
  public init(width: Int, height: Int) {
    self.init(width: CGFloat(width), height: CGFloat(height))
  }

  @_transparent
  public init(width: Double, height: Double) {
    self.init(width: CGFloat(width), height: CGFloat(height))
  }

}

extension CGVector {
  @_transparent
  public static var zero: CGVector { CGVector(dx: 0.0, dy: 0.0) }

  @_transparent
  public init(dx: Int, dy: Int) {
    self.init(dx: CGFloat(dx), dy: CGFloat(dy))
  }

  @_transparent
  public init(dx: Double, dy: Double) {
    self.init(dx: CGFloat(dx), dy: CGFloat(dy))
  }

}

extension CGRect {
  @_transparent
  public static var zero: CGRect { CGRect(x: 0.0, y: 0.0, width: 0.0, height: 0.0) }

  @_transparent
  public init(x: CGFloat, y: CGFloat, width: CGFloat, height: CGFloat) {
    self.init(origin: CGPoint(x: x, y: y), size: CGSize(width: width, height: height))
  }

  @_transparent
  public init(x: Int, y: Int, width: Int, height: Int) {
    self.init(origin: CGPoint(x: x, y: y), size: CGSize(width: width, height: height))
  }

  @_transparent
  public init(x: Double, y: Double, width: Double, height: Double) {
    self.init(origin: CGPoint(x: x, y: y), size: CGSize(width: width, height: height))
  }
}

extension CGPoint: CustomDebugStringConvertible {
  public var debugDescription: String { "(\(x), \(y))" }
}

extension CGSize: CustomDebugStringConvertible {
  public var debugDescription: String { "(\(width), \(height))" }
}

extension CGVector: CustomDebugStringConvertible {
  public var debugDescription: String { "(\(dx), \(dy))" }
}

extension CGRect: CustomDebugStringConvertible {
  public var debugDescription: String {
    "(\(origin.x), \(origin.y), \(size.width), \(size.height))"
  }
}
