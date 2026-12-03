// The Foundation Swift overlay: CharacterSet, the value type that
// NSCharacterSet imports as.
//
// The API follows the public Foundation documentation and the Swift
// project's Foundation overlay (stdlib/public/Darwin/Foundation/
// CharacterSet.swift, swift-5.2.5-RELEASE), Copyright (c) 2014 - 2017 Apple
// Inc. and the Swift project authors, licensed under Apache License v2.0 with
// Runtime Library Exception. See swift/README.md.
//
// cerise: that overlay keeps a CFCharacterSet; this one keeps an immutable
// NSCharacterSet, and a mutation works on a mutable copy, which then becomes
// the set. Foundation's apinotes bridge NSCharacterSet to CharacterSet
// (SwiftBridge).

@_exported import Foundation // Clang module

public struct CharacterSet: ReferenceConvertible, Equatable, Hashable, SetAlgebra {
  public typealias ReferenceType = NSCharacterSet
  public typealias Element = Unicode.Scalar
  public typealias ArrayLiteralElement = Unicode.Scalar

  internal var _set: NSCharacterSet

  internal init(_reference: NSCharacterSet) {
    _set = _reference.copy() as! NSCharacterSet
  }

  internal init(_uncopied: NSCharacterSet) {
    _set = _uncopied
  }

  /// Runs `body` on a mutable copy of the set, which then becomes the set.
  internal mutating func _mutate<R>(_ body: (NSMutableCharacterSet) -> R) -> R {
    let m = _set.mutableCopy() as! NSMutableCharacterSet
    let r = body(m)
    _set = m
    return r
  }

  /// An empty character set.
  public init() {
    _set = NSCharacterSet(charactersIn: "")
  }

  /// A character set of the Unicode scalars in a range.
  public init(charactersIn range: Range<Unicode.Scalar>) {
    _set = NSCharacterSet(range: _nsRange(range))
  }

  /// A character set of the Unicode scalars in a closed range.
  public init(charactersIn range: ClosedRange<Unicode.Scalar>) {
    _set = NSCharacterSet(range: _nsRange(range))
  }

  /// A character set of the Unicode scalars in a string.
  public init(charactersIn string: __shared String) {
    _set = NSCharacterSet(charactersIn: string)
  }

  /// A character set from a bitmap, as `bitmapRepresentation` gives.
  public init(bitmapRepresentation data: __shared Data) {
    _set = NSCharacterSet(bitmapRepresentation: data)
  }

  public static var controlCharacters: CharacterSet { NSCharacterSet.controlCharacters }
  public static var whitespaces: CharacterSet { NSCharacterSet.whitespaces }
  public static var whitespacesAndNewlines: CharacterSet { NSCharacterSet.whitespacesAndNewlines }
  public static var decimalDigits: CharacterSet { NSCharacterSet.decimalDigits }
  public static var letters: CharacterSet { NSCharacterSet.letters }
  public static var lowercaseLetters: CharacterSet { NSCharacterSet.lowercaseLetters }
  public static var uppercaseLetters: CharacterSet { NSCharacterSet.uppercaseLetters }
  public static var nonBaseCharacters: CharacterSet { NSCharacterSet.nonBaseCharacters }
  public static var alphanumerics: CharacterSet { NSCharacterSet.alphanumerics }
  public static var decomposables: CharacterSet { NSCharacterSet.decomposables }
  public static var illegalCharacters: CharacterSet { NSCharacterSet.illegalCharacters }
  public static var punctuationCharacters: CharacterSet { NSCharacterSet.punctuationCharacters }
  public static var capitalizedLetters: CharacterSet { NSCharacterSet.capitalizedLetters }
  public static var symbols: CharacterSet { NSCharacterSet.symbols }
  public static var newlines: CharacterSet { NSCharacterSet.newlines }
  public static var urlUserAllowed: CharacterSet { NSCharacterSet.urlUserAllowed }
  public static var urlPasswordAllowed: CharacterSet { NSCharacterSet.urlPasswordAllowed }
  public static var urlHostAllowed: CharacterSet { NSCharacterSet.urlHostAllowed }
  public static var urlPathAllowed: CharacterSet { NSCharacterSet.urlPathAllowed }
  public static var urlQueryAllowed: CharacterSet { NSCharacterSet.urlQueryAllowed }
  public static var urlFragmentAllowed: CharacterSet { NSCharacterSet.urlFragmentAllowed }

  /// The set as a bitmap of 8192 bytes per Unicode plane in use.
  public var bitmapRepresentation: Data { _set.bitmapRepresentation }

  /// The Unicode scalars that aren't in the set.
  public var inverted: CharacterSet { _set.inverted }

  /// Whether the set has a member in a Unicode plane (0 to 16).
  public func hasMember(inPlane plane: UInt8) -> Bool {
    let base = UInt32(plane) << 16
    return (0..<0x10000).contains { _set.longCharacterIsMember(base | UInt32($0)) }
  }

  public mutating func insert(charactersIn range: Range<Unicode.Scalar>) {
    _mutate { $0.addCharacters(in: _nsRange(range)) }
  }

  public mutating func insert(charactersIn range: ClosedRange<Unicode.Scalar>) {
    _mutate { $0.addCharacters(in: _nsRange(range)) }
  }

  public mutating func remove(charactersIn range: Range<Unicode.Scalar>) {
    _mutate { $0.removeCharacters(in: _nsRange(range)) }
  }

  public mutating func remove(charactersIn range: ClosedRange<Unicode.Scalar>) {
    _mutate { $0.removeCharacters(in: _nsRange(range)) }
  }

  public mutating func insert(charactersIn string: String) {
    _mutate { $0.addCharacters(in: string) }
  }

  public mutating func remove(charactersIn string: String) {
    _mutate { $0.removeCharacters(in: string) }
  }

  public mutating func invert() {
    _mutate { $0.invert() }
  }

  // MARK: SetAlgebra

  @discardableResult
  public mutating func insert(_ character: Unicode.Scalar) -> (inserted: Bool, memberAfterInsert: Unicode.Scalar) {
    let had = contains(character)
    if !had { insert(charactersIn: character...character) }
    return (!had, character)
  }

  @discardableResult
  public mutating func update(with character: Unicode.Scalar) -> Unicode.Scalar? {
    let had = contains(character)
    if !had { insert(charactersIn: character...character) }
    return had ? character : nil
  }

  @discardableResult
  public mutating func remove(_ character: Unicode.Scalar) -> Unicode.Scalar? {
    guard contains(character) else { return nil }
    remove(charactersIn: character...character)
    return character
  }

  public func contains(_ member: Unicode.Scalar) -> Bool {
    _set.longCharacterIsMember(member.value)
  }

  public func union(_ other: CharacterSet) -> CharacterSet {
    var r = self
    r.formUnion(other)
    return r
  }

  public mutating func formUnion(_ other: CharacterSet) {
    _mutate { $0.formUnion(with: other) }
  }

  public func intersection(_ other: CharacterSet) -> CharacterSet {
    var r = self
    r.formIntersection(other)
    return r
  }

  public mutating func formIntersection(_ other: CharacterSet) {
    _mutate { $0.formIntersection(with: other) }
  }

  public func subtracting(_ other: CharacterSet) -> CharacterSet {
    intersection(other.inverted)
  }

  public mutating func subtract(_ other: CharacterSet) {
    formIntersection(other.inverted)
  }

  public func symmetricDifference(_ other: CharacterSet) -> CharacterSet {
    union(other).subtracting(intersection(other))
  }

  public mutating func formSymmetricDifference(_ other: CharacterSet) {
    self = symmetricDifference(other)
  }

  public func isSuperset(of other: CharacterSet) -> Bool {
    _set.isSuperset(of: other)
  }

  public func hash(into hasher: inout Hasher) {
    hasher.combine(_set.hash)
  }

  public static func == (lhs: CharacterSet, rhs: CharacterSet) -> Bool {
    lhs._set.isEqual(rhs._set)
  }

  public var description: String { _set.description }
  public var debugDescription: String { _set.debugDescription }
}

private func _nsRange(_ r: Range<Unicode.Scalar>) -> NSRange {
  NSRange(location: Int(r.lowerBound.value),
          length: Int(r.upperBound.value - r.lowerBound.value))
}

private func _nsRange(_ r: ClosedRange<Unicode.Scalar>) -> NSRange {
  NSRange(location: Int(r.lowerBound.value),
          length: Int(r.upperBound.value - r.lowerBound.value + 1))
}

extension CharacterSet: _ObjectiveCBridgeable {
  @_semantics("convertToObjectiveC")
  public func _bridgeToObjectiveC() -> NSCharacterSet {
    _set
  }

  public static func _forceBridgeFromObjectiveC(_ input: NSCharacterSet, result: inout CharacterSet?) {
    result = CharacterSet(_reference: input)
  }

  public static func _conditionallyBridgeFromObjectiveC(_ input: NSCharacterSet, result: inout CharacterSet?) -> Bool {
    result = CharacterSet(_reference: input)
    return true
  }

  @_effects(readonly)
  public static func _unconditionallyBridgeFromObjectiveC(_ source: NSCharacterSet?) -> CharacterSet {
    CharacterSet(_reference: source!)
  }
}

extension NSCharacterSet: _HasCustomAnyHashableRepresentation {
  public func _toCustomAnyHashable() -> AnyHashable? {
    AnyHashable(self as CharacterSet)
  }
}

extension CharacterSet: Codable {
  private enum CodingKeys: Int, CodingKey {
    case bitmap
  }

  public init(from decoder: Decoder) throws {
    let container = try decoder.container(keyedBy: CodingKeys.self)
    self.init(bitmapRepresentation: try container.decode(Data.self, forKey: .bitmap))
  }

  public func encode(to encoder: Encoder) throws {
    var container = encoder.container(keyedBy: CodingKeys.self)
    try container.encode(bitmapRepresentation, forKey: .bitmap)
  }
}
