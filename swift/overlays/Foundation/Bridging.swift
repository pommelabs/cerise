// The Foundation Swift overlay: bridging between Swift's String, Array,
// Dictionary and Set and Foundation's NSString, NSArray, NSDictionary and
// NSSet.
//
// The declarations follow the Swift project's Foundation overlay
// (stdlib/public/Darwin/Foundation, swift-5.2.5-RELEASE), Copyright (c) 2014 -
// 2017 Apple Inc. and the Swift project authors, licensed under Apache License
// v2.0 with Runtime Library Exception. See swift/README.md.
//
// Apps compile against the .swiftinterface made from this file
// (swift/build.py) and run with the libswiftFoundation.dylib built from it
// (swift/build-runtime.py). String bridging copies: an NSString becomes a
// native String, and a String becomes a Foundation NSString. Bodies still
// calling _cerisePlaceholder() aren't written yet.

@_exported import Foundation // Clang module

@usableFromInline
internal func _cerisePlaceholder(_ function: StaticString = #function) -> Never {
  fatalError("\(function) is not implemented in cerise's libswiftFoundation yet")
}

// MARK: String

extension String {
  public init(_ cocoaString: NSString) {
    self = String._fromCocoa(cocoaString)
  }

  /// Copies an NSString's contents. (Apple's overlay may instead keep
  /// the NSString and read it lazily; the value is the same.)
  internal static func _fromCocoa(_ string: NSString) -> String {
    guard let utf8 = string.utf8String else { return "" }
    return String(cString: utf8)
  }
}

extension String: _ObjectiveCBridgeable {
  @_semantics("convertToObjectiveC")
  public func _bridgeToObjectiveC() -> NSString {
    // A copy in Foundation's own NSString, which every API taking an
    // NSString understands.
    withCString { NSString(utf8String: $0)! }
  }

  public static func _forceBridgeFromObjectiveC(
    _ x: NSString,
    result: inout String?
  ) {
    result = String._fromCocoa(x)
  }

  public static func _conditionallyBridgeFromObjectiveC(
    _ x: NSString,
    result: inout String?
  ) -> Bool {
    result = String._fromCocoa(x)
    return true
  }

  @_effects(readonly)
  public static func _unconditionallyBridgeFromObjectiveC(
    _ source: NSString?
  ) -> String {
    guard let source else { return "" }
    return String._fromCocoa(source)
  }
}

extension Substring: _ObjectiveCBridgeable {
  @_semantics("convertToObjectiveC")
  public func _bridgeToObjectiveC() -> NSString {
    String(self)._bridgeToObjectiveC()
  }

  public static func _forceBridgeFromObjectiveC(
    _ x: NSString,
    result: inout Substring?
  ) {
    result = Substring(String._fromCocoa(x))
  }

  public static func _conditionallyBridgeFromObjectiveC(
    _ x: NSString,
    result: inout Substring?
  ) -> Bool {
    result = Substring(String._fromCocoa(x))
    return true
  }

  @_effects(readonly)
  public static func _unconditionallyBridgeFromObjectiveC(
    _ source: NSString?
  ) -> Substring {
    Substring(String._unconditionallyBridgeFromObjectiveC(source))
  }
}

// MARK: Array

extension Array: _ObjectiveCBridgeable {
  @_semantics("convertToObjectiveC")
  public func _bridgeToObjectiveC() -> NSArray {
    _cerisePlaceholder()
  }

  public static func _forceBridgeFromObjectiveC(
    _ source: NSArray,
    result: inout Array?
  ) {
    _cerisePlaceholder()
  }

  public static func _conditionallyBridgeFromObjectiveC(
    _ source: NSArray,
    result: inout Array?
  ) -> Bool {
    _cerisePlaceholder()
  }

  @_effects(readonly)
  public static func _unconditionallyBridgeFromObjectiveC(
    _ source: NSArray?
  ) -> Array {
    _cerisePlaceholder()
  }
}

// MARK: Dictionary

extension Dictionary: _ObjectiveCBridgeable {
  @_semantics("convertToObjectiveC")
  public func _bridgeToObjectiveC() -> NSDictionary {
    _cerisePlaceholder()
  }

  public static func _forceBridgeFromObjectiveC(
    _ d: NSDictionary,
    result: inout Dictionary?
  ) {
    _cerisePlaceholder()
  }

  public static func _conditionallyBridgeFromObjectiveC(
    _ x: NSDictionary,
    result: inout Dictionary?
  ) -> Bool {
    _cerisePlaceholder()
  }

  @_effects(readonly)
  public static func _unconditionallyBridgeFromObjectiveC(
    _ d: NSDictionary?
  ) -> Dictionary {
    _cerisePlaceholder()
  }
}

// MARK: Set

extension Set: _ObjectiveCBridgeable {
  @_semantics("convertToObjectiveC")
  public func _bridgeToObjectiveC() -> NSSet {
    _cerisePlaceholder()
  }

  public static func _forceBridgeFromObjectiveC(_ s: NSSet, result: inout Set?) {
    _cerisePlaceholder()
  }

  public static func _conditionallyBridgeFromObjectiveC(
    _ x: NSSet, result: inout Set?
  ) -> Bool {
    _cerisePlaceholder()
  }

  @_effects(readonly)
  public static func _unconditionallyBridgeFromObjectiveC(_ s: NSSet?) -> Set {
    _cerisePlaceholder()
  }
}
