// The ObjectiveC Swift overlay: ObjCBool, Selector and NSObject's Swift
// conformances.
//
// Adapted from the Swift project's ObjectiveC overlay
// (stdlib/public/Darwin/ObjectiveC, swift-5.2.5-RELEASE), Copyright (c) 2014 -
// 2017 Apple Inc. and the Swift project authors, licensed under Apache License
// v2.0 with Runtime Library Exception. See swift/README.md.
//
// Only the declarations matter: apps compile against the .swiftinterface made
// from this file and link against the OS's libswiftObjectiveC.dylib, so every
// public, non-inlinable declaration here must exist in that library under the
// same name.

@_exported import ObjectiveC

// MARK: ObjCBool

/// The Objective-C BOOL type.
///
/// On 64-bit iOS, BOOL is a typedef for C/C++ bool. ObjCBool is laid out the
/// same way, so it can be passed to and from Objective-C unchanged.
@frozen
public struct ObjCBool: ExpressibleByBooleanLiteral {
  @usableFromInline var _value: Bool

  @_transparent
  public init(_ value: Bool) {
    self._value = value
  }

  /// The value of `self`, expressed as a `Bool`.
  @_transparent
  public var boolValue: Bool {
    return _value
  }

  /// Create an instance initialized to `value`.
  @_transparent
  public init(booleanLiteral value: Bool) {
    self.init(value)
  }
}

extension ObjCBool: CustomReflectable {
  /// Returns a mirror that reflects `self`.
  public var customMirror: Mirror {
    return Mirror(reflecting: boolValue)
  }
}

extension ObjCBool: CustomStringConvertible {
  /// A textual representation of `self`.
  public var description: String {
    return self.boolValue.description
  }
}

// Called by the compiler when it bridges Bool to and from ObjCBool. Both are
// in libswiftObjectiveC (an Xcode 27.2 -Onone simulator build of hello-swift
// imports _convertBoolToObjCBool) but also inlinable (its -O device build
// imports nothing from libswiftObjectiveC).
@inlinable
public // COMPILER_INTRINSIC
func _convertBoolToObjCBool(_ x: Bool) -> ObjCBool {
  return ObjCBool(x)
}

@inlinable
public // COMPILER_INTRINSIC
func _convertObjCBoolToBool(_ x: ObjCBool) -> Bool {
  return x.boolValue
}

// MARK: Selector

/// The Objective-C SEL type.
///
/// The Objective-C SEL type is typically an opaque pointer. Swift
/// treats it as a distinct struct type, with operations to
/// convert between C strings and selectors.
///
/// The compiler has special knowledge of this type.
@frozen
public struct Selector: ExpressibleByStringLiteral {
  var ptr: OpaquePointer

  /// Create a selector from a string.
  public init(_ str: String) {
    ptr = str.withCString { sel_registerName($0).ptr }
  }

  // FIXME: Fast-path this in the compiler, so we don't end up with
  // the sel_registerName call at compile time.
  /// Create an instance initialized to `value`.
  public init(stringLiteral value: String) {
    self.init(value)
  }
}

// Selectors are immutable, registered names, so Swift 6 code can keep them
// in static properties.
extension Selector: @unchecked Sendable {}

extension Selector: Equatable, Hashable {
  // Note: The implementations for `==` and `hash(into:)` are synthesized by
  // the compiler. The generated implementations use the value of `ptr` to
  // test for equality and to feed the hasher, which is the same as hashing the
  // selector's name, since selectors are uniqued.
}

extension Selector: CustomStringConvertible {
  /// A textual representation of `self`.
  public var description: String {
    return String(_sel: self)
  }
}

extension String {
  /// Construct the C string representation of an Objective-C selector.
  public init(_sel: Selector) {
    // FIXME: This misses the ASCII optimization.
    self = String(cString: sel_getName(_sel))
  }
}

extension Selector: CustomReflectable {
  /// Returns a mirror that reflects `self`.
  public var customMirror: Mirror {
    return Mirror(reflecting: String(_sel: self))
  }
}

// MARK: NSZone

@frozen
public struct NSZone {
  var pointer: OpaquePointer
}

// Note: NSZone becomes Zone in Swift 3.
typealias Zone = NSZone

// MARK: @autoreleasepool substitute

@_silgen_name("objc_autoreleasePoolPush")
private func _objc_autoreleasePoolPush() -> UnsafeMutableRawPointer

@_silgen_name("objc_autoreleasePoolPop")
private func _objc_autoreleasePoolPop(_ pool: UnsafeMutableRawPointer)

public func autoreleasepool<Result>(
  invoking body: () throws -> Result
) rethrows -> Result {
  let pool = _objc_autoreleasePoolPush()
  defer {
    _objc_autoreleasePoolPop(pool)
  }
  return try body()
}

// MARK: Mark YES and NO unavailable.

@available(*, unavailable, message: "Use 'Bool' value 'true' instead")
public var YES: ObjCBool {
  fatalError("can't retrieve unavailable property")
}

@available(*, unavailable, message: "Use 'Bool' value 'false' instead")
public var NO: ObjCBool {
  fatalError("can't retrieve unavailable property")
}

// MARK: NSObject

// NSObject implements Equatable's == as -[NSObject isEqual:]
// NSObject implements Hashable's hashValue as -[NSObject hash]
// FIXME: what about NSObjectProtocol?

extension NSObject: Equatable, Hashable {
  /// Returns a Boolean value indicating whether two values are
  /// equal. `NSObject` implements this by calling `lhs.isEqual(rhs)`.
  public static func == (lhs: NSObject, rhs: NSObject) -> Bool {
    return lhs.isEqual(rhs)
  }

  /// The hash value.
  @nonobjc
  public var hashValue: Int {
    return hash
  }

  /// Hashes the essential components of this value by feeding them into the
  /// given hasher. `NSObject` implements this by feeding `self.hash`.
  public func hash(into hasher: inout Hasher) {
    hasher.combine(self.hash)
  }

  public func _rawHashValue(seed: Int) -> Int {
    return self.hash._rawHashValue(seed: seed)
  }
}

extension NSObject: CVarArg {
  /// Transform `self` into a series of machine words that can be
  /// appropriately interpreted by C varargs
  public var _cVarArgEncoding: [Int] {
    _autorelease(self)
    return _encodeBitsAsWords(self)
  }
}
