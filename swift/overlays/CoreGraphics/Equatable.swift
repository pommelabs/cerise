// The CoreGraphics Swift overlay: the geometry structs' Equatable
// conformances, which live in the OS's libswiftCoreGraphics (Expo's prebuilt
// frameworks reference `CGSize: Equatable` there).
//
// From the Swift project's CoreGraphics overlay
// (stdlib/public/Darwin/CoreGraphics/CGFloat.swift.gyb and
// CoreGraphics.swift, swift-5.2.5-RELEASE), Copyright (c) 2014 - 2017 Apple
// Inc. and the Swift project authors, licensed under Apache License v2.0 with
// Runtime Library Exception. See swift/README.md.

@_exported import CoreGraphics // Clang module

extension CGPoint: Equatable {
  @_transparent
  public static func == (lhs: CGPoint, rhs: CGPoint) -> Bool {
    lhs.x == rhs.x && lhs.y == rhs.y
  }
}

extension CGSize: Equatable {
  @_transparent
  public static func == (lhs: CGSize, rhs: CGSize) -> Bool {
    lhs.width == rhs.width && lhs.height == rhs.height
  }
}

extension CGVector: Equatable {
  @_transparent
  public static func == (lhs: CGVector, rhs: CGVector) -> Bool {
    lhs.dx == rhs.dx && lhs.dy == rhs.dy
  }
}

extension CGRect: Equatable {
  @_transparent
  public static func == (lhs: CGRect, rhs: CGRect) -> Bool {
    lhs.origin == rhs.origin && lhs.size == rhs.size
  }
}

// Written for cerise from Apple's public documentation of CGAffineTransform's
// Equatable conformance.
extension CGAffineTransform: Equatable {
  public static func == (lhs: CGAffineTransform, rhs: CGAffineTransform) -> Bool {
    lhs.a == rhs.a && lhs.b == rhs.b && lhs.c == rhs.c && lhs.d == rhs.d
      && lhs.tx == rhs.tx && lhs.ty == rhs.ty
  }
}

// Hashable, as in the iOS SDK (SwiftUI and Foundation code hashes
// geometry).
extension CGPoint: Hashable {
  public func hash(into hasher: inout Hasher) {
    hasher.combine(x)
    hasher.combine(y)
  }
}

extension CGSize: Hashable {
  public func hash(into hasher: inout Hasher) {
    hasher.combine(width)
    hasher.combine(height)
  }
}

extension CGVector: Hashable {
  public func hash(into hasher: inout Hasher) {
    hasher.combine(dx)
    hasher.combine(dy)
  }
}

extension CGRect: Hashable {
  public func hash(into hasher: inout Hasher) {
    hasher.combine(origin)
    hasher.combine(size)
  }
}

extension CGAffineTransform: Hashable {
  public func hash(into hasher: inout Hasher) {
    hasher.combine(a)
    hasher.combine(b)
    hasher.combine(c)
    hasher.combine(d)
    hasher.combine(tx)
    hasher.combine(ty)
  }
}
