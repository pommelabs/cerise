// AppIntents: intents, entities, enums, parameters, parameter summaries and
// App Shortcuts.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/appintents, whose JSON also gives each
// declaration's symbol name), and checked against what an Xcode build of an
// app imports from AppIntents: the protocols' associated types and
// requirements, and which members are constrained extensions, come from
// there, so that an app built against cerise binds the same symbols.
// Only part of the framework is here, and the assistant schema macros
// aren't. Bodies are cerise's own. Nothing on cerise runs intents for an app
// yet (there's no Shortcuts or Siri), so the types hold their values and do
// no more. See swift/README.md.

// `import AppIntents` makes Foundation's types visible, as in Apple's SDK.
@_exported import Foundation
import CoreSpotlight

// MARK: - Values

/// A type that intents can take and return.
///
/// Underscored in Apple's SDK too. Its associated types say what a value
/// stands for (`ValueType`), what it wraps (`UnwrappedType`: the value
/// inside an optional) and how the system resolves it from input.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol _IntentValue {
  associatedtype ValueType: _IntentValue
  associatedtype UnwrappedType: _IntentValue
  associatedtype Specification: ResolverSpecification
  static var defaultResolverSpecification: Specification { get }
}

/// Turns input into a parameter's value.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol Resolver: Hashable, Sendable {
  associatedtype Input: _IntentValue
  associatedtype Output: _IntentValue
  typealias Context = IntentParameterContext
  func resolve(from input: Input, context: IntentParameterContext<Output>) async throws -> Output?
}

/// The resolvers a value type uses.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol ResolverSpecification: Hashable, Sendable, Sequence where Element == any Resolver {
  associatedtype Output: _IntentValue
}

/// No resolvers: values arrive as they are.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct EmptyResolverSpecification<Value>: ResolverSpecification where Value: _IntentValue {
  public typealias Output = Value
  public typealias Element = any Resolver
  public typealias Iterator = IndexingIterator<[any Resolver]>

  public init() {}

  public func makeIterator() -> IndexingIterator<[any Resolver]> { [].makeIterator() }
  public static func == (lhs: Self, rhs: Self) -> Bool { true }
  public func hash(into hasher: inout Hasher) {}
}

/// What a resolver knows about the parameter it resolves.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentParameterContext<Value>: Sendable where Value: _IntentValue, Value: Sendable {
  internal init() {}
}

// Values that stand for themselves and arrive as they are.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension String: _IntentValue {
  public typealias ValueType = Self
  public typealias UnwrappedType = Self
  public static var defaultResolverSpecification: EmptyResolverSpecification<Self> { .init() }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension Int: _IntentValue {
  public typealias ValueType = Self
  public typealias UnwrappedType = Self
  public static var defaultResolverSpecification: EmptyResolverSpecification<Self> { .init() }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension Double: _IntentValue {
  public typealias ValueType = Self
  public typealias UnwrappedType = Self
  public static var defaultResolverSpecification: EmptyResolverSpecification<Self> { .init() }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension Bool: _IntentValue {
  public typealias ValueType = Self
  public typealias UnwrappedType = Self
  public static var defaultResolverSpecification: EmptyResolverSpecification<Self> { .init() }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension Date: _IntentValue {
  public typealias ValueType = Self
  public typealias UnwrappedType = Self
  public static var defaultResolverSpecification: EmptyResolverSpecification<Self> { .init() }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension URL: _IntentValue {
  public typealias ValueType = Self
  public typealias UnwrappedType = Self
  public static var defaultResolverSpecification: EmptyResolverSpecification<Self> { .init() }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension Measurement: _IntentValue {
  public typealias ValueType = Self
  public typealias UnwrappedType = Self
  public static var defaultResolverSpecification: EmptyResolverSpecification<Self> { .init() }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension Never: _IntentValue {
  public typealias ValueType = Self
  public typealias UnwrappedType = Self
  public static var defaultResolverSpecification: EmptyResolverSpecification<Self> { .init() }
}

/// An optional parameter: it stands for the value it wraps.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension Optional: _IntentValue where Wrapped: _IntentValue {
  public typealias ValueType = Wrapped.ValueType
  public typealias UnwrappedType = Wrapped
  public typealias Specification = Wrapped.Specification
  public static var defaultResolverSpecification: Wrapped.Specification {
    Wrapped.defaultResolverSpecification
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension Set: _IntentValue where Element: _IntentValue {
  public typealias ValueType = Element.ValueType
  public typealias UnwrappedType = Self
  public typealias Specification = EmptyResolverSpecification<Self>
  public static var defaultResolverSpecification: EmptyResolverSpecification<Self> { .init() }
}

/// A value type that stands for another intent value.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol _IntentValueRepresentable: _IntentValue {
  static var allIntentValueTypes: [any _IntentValue.Type] { get }
  var asIntentValue: any _IntentValue { get }
}

/// Lets intents, queries and options providers declare app dependencies.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol _SupportsAppDependencies {}

/// A type the system can keep referring to across app versions.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol PersistentlyIdentifiable {
  static var persistentIdentifier: String { get }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension PersistentlyIdentifiable {
  public static var persistentIdentifier: String { String(describing: Self.self) }
}

// MARK: - Display representations

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct DisplayRepresentation: Sendable, ExpressibleByStringLiteral,
  ExpressibleByStringInterpolation {
  /// An image for a display representation.
  public struct Image: Sendable {
    public enum _Source: Sendable {
      case url(URL)
      case systemName(String)
      case named(String)
      case data(Data)
    }

    public let _source: _Source
    public let isTemplate: Bool?

    public init(url: URL, isTemplate: Bool? = nil) {
      _source = .url(url)
      self.isTemplate = isTemplate
    }

    public init(systemName: String, isTemplate: Bool? = nil) {
      _source = .systemName(systemName)
      self.isTemplate = isTemplate
    }

    public init(named name: String, isTemplate: Bool? = nil) {
      _source = .named(name)
      self.isTemplate = isTemplate
    }

    public init(data: Data, isTemplate: Bool? = nil) {
      _source = .data(data)
      self.isTemplate = isTemplate
    }
  }

  public var title: LocalizedStringResource
  public var subtitle: LocalizedStringResource?
  public var image: Image?
  public var synonyms: [LocalizedStringResource]

  public init(title: LocalizedStringResource, subtitle: LocalizedStringResource? = nil,
              image: DisplayRepresentation.Image? = nil) {
    self.title = title
    self.subtitle = subtitle
    self.image = image
    self.synonyms = []
  }

  @available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
  public init(title: LocalizedStringResource, subtitle: LocalizedStringResource? = nil,
              image: DisplayRepresentation.Image? = nil, synonyms: [LocalizedStringResource] = []) {
    self.title = title
    self.subtitle = subtitle
    self.image = image
    self.synonyms = synonyms
  }

  public init(stringLiteral value: String) {
    self.init(title: LocalizedStringResource(stringLiteral: value))
  }

  public init(stringInterpolation: LocalizedStringResource.StringInterpolation) {
    self.init(title: LocalizedStringResource(stringInterpolation: stringInterpolation))
  }
}

/// How the system shows a type to people, such as "Song".
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct TypeDisplayRepresentation: Sendable, ExpressibleByStringLiteral,
  ExpressibleByStringInterpolation {
  public var name: LocalizedStringResource
  public var numericFormat: LocalizedStringResource?
  @available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
  public var synonyms: [LocalizedStringResource] {
    get { _synonyms }
    set { _synonyms = newValue }
  }
  internal var _synonyms: [LocalizedStringResource] = []

  public init(name: LocalizedStringResource, numericFormat: LocalizedStringResource? = nil) {
    self.name = name
    self.numericFormat = numericFormat
  }

  @available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
  public init(name: LocalizedStringResource, numericFormat: LocalizedStringResource? = nil,
              synonyms: [LocalizedStringResource] = []) {
    self.name = name
    self.numericFormat = numericFormat
    _synonyms = synonyms
  }

  @_alwaysEmitIntoClient
  public init(stringLiteral value: String) {
    self.init(name: LocalizedStringResource(stringLiteral: value))
  }

  @_alwaysEmitIntoClient
  public init(stringInterpolation: LocalizedStringResource.StringInterpolation) {
    self.init(name: LocalizedStringResource(stringInterpolation: stringInterpolation))
  }
}

/// A type that has a type display representation.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol TypeDisplayRepresentable {
  static var typeDisplayRepresentation: TypeDisplayRepresentation { get }
}

/// A value that shows itself with a display representation.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol InstanceDisplayRepresentable: CustomLocalizedStringResourceConvertible {
  var displayRepresentation: DisplayRepresentation { get }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension InstanceDisplayRepresentable {
  public var localizedStringResource: LocalizedStringResource { displayRepresentation.title }
}

/// A value that has a display representation, and a type that has one.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol DisplayRepresentable: InstanceDisplayRepresentable, TypeDisplayRepresentable {}

/// A type whose cases each have a display representation.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol CaseDisplayRepresentable: CustomLocalizedStringResourceConvertible, CaseIterable, Hashable {
  static var caseDisplayRepresentations: [Self: DisplayRepresentation] { get }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension CaseDisplayRepresentable {
  public var localizedStringResource: LocalizedStringResource {
    Self.caseDisplayRepresentations[self]?.title ?? LocalizedStringResource(stringLiteral: "")
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension CaseDisplayRepresentable where Self: InstanceDisplayRepresentable {
  public var localizedStringResource: LocalizedStringResource { displayRepresentation.title }
}

/// A type with a fixed set of values, each shown its own way.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol StaticDisplayRepresentable: CaseDisplayRepresentable, TypeDisplayRepresentable {}

/// What an intent says to the person running it.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentDialog: Sendable, ExpressibleByStringLiteral, ExpressibleByStringInterpolation {
  public var full: LocalizedStringResource
  public var supporting: LocalizedStringResource

  public init(_ string: LocalizedStringResource) {
    full = string
    supporting = string
  }

  public init(full: LocalizedStringResource, supporting: LocalizedStringResource) {
    self.full = full
    self.supporting = supporting
  }

  @_alwaysEmitIntoClient
  public init(stringLiteral value: String) {
    self.init(LocalizedStringResource(stringLiteral: value))
  }

  @_alwaysEmitIntoClient
  public init(stringInterpolation: LocalizedStringResource.StringInterpolation) {
    self.init(LocalizedStringResource(stringInterpolation: stringInterpolation))
  }
}

/// A description of what an intent does, for the Shortcuts app.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentDescription: Sendable, ExpressibleByStringLiteral, ExpressibleByStringInterpolation {
  public var descriptionText: LocalizedStringResource
  public var categoryName: LocalizedStringResource?
  public var searchKeywords: [LocalizedStringResource]
  @available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
  public var resultValueName: LocalizedStringResource? {
    get { _resultValueName }
    set { _resultValueName = newValue }
  }
  internal var _resultValueName: LocalizedStringResource?

  public init(_ descriptionText: LocalizedStringResource, categoryName: LocalizedStringResource? = nil,
              searchKeywords: [LocalizedStringResource] = []) {
    self.descriptionText = descriptionText
    self.categoryName = categoryName
    self.searchKeywords = searchKeywords
  }

  @available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
  public init(_ descriptionText: LocalizedStringResource, categoryName: LocalizedStringResource? = nil,
              searchKeywords: [LocalizedStringResource] = [], resultValueName: LocalizedStringResource?) {
    self.init(descriptionText, categoryName: categoryName, searchKeywords: searchKeywords)
    _resultValueName = resultValueName
  }

  public init(stringLiteral value: String) {
    self.init(LocalizedStringResource(stringLiteral: value))
  }

  public init(stringInterpolation: LocalizedStringResource.StringInterpolation) {
    self.init(LocalizedStringResource(stringInterpolation: stringInterpolation))
  }
}
