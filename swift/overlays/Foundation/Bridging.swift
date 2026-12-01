// The Foundation Swift overlay: bridging between Swift's String, Array,
// Dictionary and Set and Foundation's NSString, NSArray, NSDictionary and
// NSSet.
//
// The declarations follow the Swift project's Foundation overlay
// (stdlib/public/Darwin/Foundation, swift-5.2.5-RELEASE), Copyright (c) 2014 -
// 2017 Apple Inc. and the Swift project authors, licensed under Apache License
// v2.0 with Runtime Library Exception. See swift/README.md.
//
// Apps compile against the .swiftinterface made from this file and link
// against the OS's libswiftFoundation.dylib, which has the real
// implementations. Only the declarations reach the interface, so the bodies
// here are placeholders.

@_exported import Foundation // Clang module

@usableFromInline
internal func _cerisePlaceholder(_ function: StaticString = #function) -> Never {
  fatalError("\(function) is implemented by the OS's libswiftFoundation")
}

// MARK: String

extension String {
  public init(_ cocoaString: NSString) {
    _cerisePlaceholder()
  }
}

extension String: _ObjectiveCBridgeable {
  @_semantics("convertToObjectiveC")
  public func _bridgeToObjectiveC() -> NSString {
    _cerisePlaceholder()
  }

  public static func _forceBridgeFromObjectiveC(
    _ x: NSString,
    result: inout String?
  ) {
    _cerisePlaceholder()
  }

  public static func _conditionallyBridgeFromObjectiveC(
    _ x: NSString,
    result: inout String?
  ) -> Bool {
    _cerisePlaceholder()
  }

  @_effects(readonly)
  public static func _unconditionallyBridgeFromObjectiveC(
    _ source: NSString?
  ) -> String {
    _cerisePlaceholder()
  }
}

extension Substring: _ObjectiveCBridgeable {
  @_semantics("convertToObjectiveC")
  public func _bridgeToObjectiveC() -> NSString {
    _cerisePlaceholder()
  }

  public static func _forceBridgeFromObjectiveC(
    _ x: NSString,
    result: inout Substring?
  ) {
    _cerisePlaceholder()
  }

  public static func _conditionallyBridgeFromObjectiveC(
    _ x: NSString,
    result: inout Substring?
  ) -> Bool {
    _cerisePlaceholder()
  }

  @_effects(readonly)
  public static func _unconditionallyBridgeFromObjectiveC(
    _ source: NSString?
  ) -> Substring {
    _cerisePlaceholder()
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
