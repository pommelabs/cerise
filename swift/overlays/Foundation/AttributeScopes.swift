// AttributedString's attributes: keys, scopes, and reading and setting
// attributes by name (`string.foregroundColor = ...`) over the whole string
// or a range of it.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/foundation/attributedstringkey).
// Attributes are kept in the NSAttributedString underneath, under each key's
// name; frameworks add their scopes (SwiftUI's) by extending
// AttributeDynamicLookup.

/// The name and value type of one attribute.
@available(iOS 15.0, *)
public protocol AttributedStringKey {
  associatedtype Value: Hashable
  static var name: String { get }
}

/// An attribute whose value is kept as an Objective-C object, as UIKit
/// reads it.
@available(iOS 15.0, *)
public protocol ObjectiveCConvertibleAttributedStringKey: AttributedStringKey {
  associatedtype ObjectiveCValue: NSObject
  static func objectiveCValue(for value: Value) throws -> ObjectiveCValue
  static func value(for object: ObjectiveCValue) throws -> Value
}

/// Groups of attributes that frameworks define.
@available(iOS 15.0, *)
public enum AttributeScopes {
  /// Foundation's attributes.
  public struct FoundationAttributes {
    public let link: LinkAttribute
    public let languageIdentifier: LanguageIdentifierAttribute

    /// A link's destination.
    public enum LinkAttribute: ObjectiveCConvertibleAttributedStringKey {
      public typealias Value = URL
      public typealias ObjectiveCValue = NSURL
      public static let name = "NSLink"
      public static func objectiveCValue(for value: URL) throws -> NSURL { value as NSURL }
      public static func value(for object: NSURL) throws -> URL { object as URL }
    }

    /// The language of the text, as a BCP 47 identifier.
    public enum LanguageIdentifierAttribute: AttributedStringKey {
      public typealias Value = String
      public static let name = "NSLanguage"
    }
  }
}

/// Where scopes add their attributes, so that `string.link` and the like
/// name them.
@available(iOS 15.0, *)
@dynamicMemberLookup
public enum AttributeDynamicLookup {
  public subscript<T: AttributedStringKey>(_: T.Type) -> T { fatalError() }

  public subscript<T: AttributedStringKey>(
    dynamicMember keyPath: KeyPath<AttributeScopes.FoundationAttributes, T>
  ) -> T { fatalError() }
}

@available(iOS 15.0, *)
internal func _attributeObject<K: AttributedStringKey>(_ key: K.Type, _ value: K.Value) -> Any {
  if let k = key as? any ObjectiveCConvertibleAttributedStringKey.Type {
    func convert<C: ObjectiveCConvertibleAttributedStringKey>(_ c: C.Type) -> Any? {
      guard let v = value as? C.Value else { return nil }
      return try? C.objectiveCValue(for: v)
    }
    if let object = convert(k) { return object }
  }
  return value
}

@available(iOS 15.0, *)
internal func _attributeValue<K: AttributedStringKey>(_ key: K.Type, _ object: Any) -> K.Value? {
  if let v = object as? K.Value { return v }
  if let k = key as? any ObjectiveCConvertibleAttributedStringKey.Type {
    func convert<C: ObjectiveCConvertibleAttributedStringKey>(_ c: C.Type) -> Any? {
      guard let o = object as? C.ObjectiveCValue else { return nil }
      return try? C.value(for: o)
    }
    return convert(k) as? K.Value
  }
  return nil
}

@available(iOS 15.0, *)
extension AttributedString {
  /// A position in an attributed string, as an offset in UTF-16 code units.
  public struct Index: Comparable, Hashable, Sendable {
    internal let _offset: Int
    public static func < (a: Index, b: Index) -> Bool { a._offset < b._offset }
  }

  public var startIndex: Index { Index(_offset: 0) }
  public var endIndex: Index { Index(_offset: _storage.length) }

  internal func _nsRange(_ r: Range<Index>) -> NSRange {
    NSRange(location: r.lowerBound._offset, length: r.upperBound._offset - r.lowerBound._offset)
  }

  /// The first range of `string` in this one.
  public func range<T: StringProtocol>(of string: T, options: String.CompareOptions = [],
                                       locale: Locale? = nil) -> Range<Index>? {
    let r = (_storage.string as NSString).range(of: String(string), options: options)
    guard r.location != NSNotFound else { return nil }
    return Index(_offset: r.location)..<Index(_offset: r.location + r.length)
  }

  internal static func _get<K: AttributedStringKey>(_ key: K.Type, in storage: NSAttributedString,
                                                     range: NSRange) -> K.Value? {
    guard range.length > 0 else { return nil }
    var effective = NSRange(location: 0, length: 0)
    guard let object = storage.attribute(NSAttributedString.Key(K.name), at: range.location,
                                         longestEffectiveRange: &effective, in: range),
          effective.location == range.location, effective.length == range.length else { return nil }
    return _attributeValue(key, object)
  }

  internal mutating func _set<K: AttributedStringKey>(_ key: K.Type, _ value: K.Value?, range: NSRange) {
    let m = NSMutableAttributedString(attributedString: _storage)
    let name = NSAttributedString.Key(K.name)
    if let value {
      m.addAttribute(name, value: _attributeObject(key, value), range: range)
    } else {
      m.removeAttribute(name, range: range)
    }
    _storage = m
  }

  /// The value of an attribute, when the whole string has the same value.
  public subscript<K: AttributedStringKey>(_ key: K.Type) -> K.Value? {
    get { Self._get(key, in: _storage, range: NSRange(location: 0, length: _storage.length)) }
    set { _set(key, newValue, range: NSRange(location: 0, length: _storage.length)) }
  }

  public subscript<K: AttributedStringKey>(dynamicMember keyPath: KeyPath<AttributeDynamicLookup, K>) -> K.Value? {
    get { self[K.self] }
    set { self[K.self] = newValue }
  }

  /// Part of the string, whose attributes can be read and set.
  public subscript(bounds: Range<Index>) -> AttributedSubstring {
    get { AttributedSubstring(_base: self, _range: _nsRange(bounds)) }
    set { self = newValue._base }
  }

  /// Sets the attributes in `container` on the whole string.
  public mutating func mergeAttributes(_ attributes: AttributeContainer) {
    let m = NSMutableAttributedString(attributedString: _storage)
    m.addAttributes(attributes._attributes, range: NSRange(location: 0, length: m.length))
    _storage = m
  }
}

/// A part of an attributed string.
@available(iOS 15.0, *)
@dynamicMemberLookup
public struct AttributedSubstring: @unchecked Sendable, Hashable {
  internal var _base: AttributedString
  internal let _range: NSRange

  /// The whole string this is part of.
  public var base: AttributedString { _base }

  public var characters: Substring {
    let s = _base._storage.string as NSString
    return Substring(s.substring(with: _range))
  }

  public static func == (a: Self, b: Self) -> Bool {
    a._base._storage.attributedSubstring(from: a._range).isEqual(to: b._base._storage.attributedSubstring(from: b._range))
  }
  public func hash(into hasher: inout Hasher) { hasher.combine(String(characters)) }

  public subscript<K: AttributedStringKey>(_ key: K.Type) -> K.Value? {
    get { AttributedString._get(key, in: _base._storage, range: _range) }
    set { _base._set(key, newValue, range: _range) }
  }

  public subscript<K: AttributedStringKey>(dynamicMember keyPath: KeyPath<AttributeDynamicLookup, K>) -> K.Value? {
    get { self[K.self] }
    set { self[K.self] = newValue }
  }
}

@available(iOS 15.0, *)
extension AttributedString {
  public init(_ substring: AttributedSubstring) {
    self.init(substring._base._storage.attributedSubstring(from: substring._range))
  }
}
