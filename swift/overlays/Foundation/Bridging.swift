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

// Collections bridge element by element: each element goes to Objective-C
// with `_bridgeAnythingToObjectiveC` and comes back with a dynamic cast,
// which bridges NSString to String and so on. (Apple's overlay may instead
// wrap the NSArray and bridge lazily; the values are the same.)

extension Array: _ObjectiveCBridgeable {
  @_semantics("convertToObjectiveC")
  public func _bridgeToObjectiveC() -> NSArray {
    let objects = map { _bridgeAnythingToObjectiveC($0) }
    return objects.withUnsafeBufferPointer {
      NSArray(objects: $0.baseAddress, count: $0.count)
    }
  }

  public static func _forceBridgeFromObjectiveC(
    _ source: NSArray,
    result: inout Array?
  ) {
    result = _unconditionallyBridgeFromObjectiveC(source)
  }

  public static func _conditionallyBridgeFromObjectiveC(
    _ source: NSArray,
    result: inout Array?
  ) -> Bool {
    var out: [Element] = []
    out.reserveCapacity(source.count)
    for i in 0..<source.count {
      guard let e = source.object(at: i) as? Element else {
        result = nil
        return false
      }
      out.append(e)
    }
    result = out
    return true
  }

  @_effects(readonly)
  public static func _unconditionallyBridgeFromObjectiveC(
    _ source: NSArray?
  ) -> Array {
    guard let source else { return [] }
    var out: [Element] = []
    out.reserveCapacity(source.count)
    for i in 0..<source.count {
      out.append(source.object(at: i) as! Element)
    }
    return out
  }
}

// MARK: Dictionary

extension Dictionary: _ObjectiveCBridgeable {
  @_semantics("convertToObjectiveC")
  public func _bridgeToObjectiveC() -> NSDictionary {
    var keys: [AnyObject] = []
    var values: [AnyObject] = []
    keys.reserveCapacity(count)
    values.reserveCapacity(count)
    for (k, v) in self {
      keys.append(_bridgeAnythingToObjectiveC(k))
      values.append(_bridgeAnythingToObjectiveC(v))
    }
    return keys.withUnsafeBufferPointer { k in
      values.withUnsafeBufferPointer { v in
        // An Objective-C protocol existential is one object pointer, so
        // the keys can be read as `NSCopying`s.
        NSDictionary(
          objects: v.baseAddress,
          forKeys: UnsafeRawPointer(k.baseAddress)?.assumingMemoryBound(
            to: NSCopying.self),
          count: k.count)
      }
    }
  }

  public static func _forceBridgeFromObjectiveC(
    _ d: NSDictionary,
    result: inout Dictionary?
  ) {
    result = _unconditionallyBridgeFromObjectiveC(d)
  }

  public static func _conditionallyBridgeFromObjectiveC(
    _ x: NSDictionary,
    result: inout Dictionary?
  ) -> Bool {
    var out = Dictionary(minimumCapacity: x.count)
    let keys = x.keyEnumerator()
    while let k = keys.nextObject() {
      guard let key = k as? Key, let value = x.object(forKey: k) as? Value else {
        result = nil
        return false
      }
      out[key] = value
    }
    result = out
    return true
  }

  @_effects(readonly)
  public static func _unconditionallyBridgeFromObjectiveC(
    _ d: NSDictionary?
  ) -> Dictionary {
    guard let d else { return [:] }
    var out = Dictionary(minimumCapacity: d.count)
    let keys = d.keyEnumerator()
    while let k = keys.nextObject() {
      out[k as! Key] = (d.object(forKey: k)! as! Value)
    }
    return out
  }
}

// MARK: Set

extension Set: _ObjectiveCBridgeable {
  @_semantics("convertToObjectiveC")
  public func _bridgeToObjectiveC() -> NSSet {
    let objects = map { _bridgeAnythingToObjectiveC($0) }
    return objects.withUnsafeBufferPointer {
      NSSet(objects: $0.baseAddress, count: $0.count)
    }
  }

  public static func _forceBridgeFromObjectiveC(_ s: NSSet, result: inout Set?) {
    result = _unconditionallyBridgeFromObjectiveC(s)
  }

  public static func _conditionallyBridgeFromObjectiveC(
    _ x: NSSet, result: inout Set?
  ) -> Bool {
    var out = Set(minimumCapacity: x.count)
    let items = x.objectEnumerator()
    while let o = items.nextObject() {
      guard let e = o as? Element else {
        result = nil
        return false
      }
      out.insert(e)
    }
    result = out
    return true
  }

  @_effects(readonly)
  public static func _unconditionallyBridgeFromObjectiveC(_ s: NSSet?) -> Set {
    guard let s else { return [] }
    var out = Set(minimumCapacity: s.count)
    let items = s.objectEnumerator()
    while let o = items.nextObject() {
      out.insert(o as! Element)
    }
    return out
  }
}

//===----------------------------------------------------------------------===//
// NSLog
//===----------------------------------------------------------------------===//

public func NSLog(_ format: String, _ args: CVarArg...) {
  withVaList(args) { NSLogv(format, $0) }
}

//===----------------------------------------------------------------------===//
// AnyHashable
//===----------------------------------------------------------------------===//

extension AnyHashable : _ObjectiveCBridgeable {
  public func _bridgeToObjectiveC() -> NSObject {
    // This is unprincipled, but pretty much any object we'll encounter in
    // Swift is NSObject-conforming enough to have -hash and -isEqual:.
    return unsafeBitCast(base as AnyObject, to: NSObject.self)
  }

  public static func _forceBridgeFromObjectiveC(
    _ x: NSObject,
    result: inout AnyHashable?
  ) {
    result = AnyHashable(x)
  }

  public static func _conditionallyBridgeFromObjectiveC(
    _ x: NSObject,
    result: inout AnyHashable?
  ) -> Bool {
    self._forceBridgeFromObjectiveC(x, result: &result)
    return result != nil
  }

  @_effects(readonly)
  public static func _unconditionallyBridgeFromObjectiveC(
    _ source: NSObject?
  ) -> AnyHashable {
    // `nil` has historically been used as a stand-in for an empty
    // string; map it to an empty string.
    if _slowPath(source == nil) { return AnyHashable(String()) }
    return AnyHashable(source!)
  }
}

//===----------------------------------------------------------------------===//
// CVarArg for bridged types
//===----------------------------------------------------------------------===//

extension CVarArg where Self: _ObjectiveCBridgeable {
  /// Default implementation for bridgeable types.
  public var _cVarArgEncoding: [Int] {
    let object = self._bridgeToObjectiveC()
    _autorelease(object)
    return _encodeBitsAsWords(object)
  }
}

// From the swift-5.2.5 Darwin overlay's String.swift (Apache 2.0): strings
// pass to C variadic functions as their bridged NSString.
extension String: CVarArg {}
