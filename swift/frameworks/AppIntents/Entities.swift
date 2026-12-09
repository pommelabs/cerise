// AppIntents: app values, entities, enums and queries. See AppIntents.swift.

import CoreSpotlight

/// A value of the app's own that intents can take and return.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol AppValue: PersistentlyIdentifiable, TypeDisplayRepresentable, _IntentValue, Sendable {}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension AppValue {
  public typealias ValueType = Self
  public typealias UnwrappedType = Self
}

// MARK: - Entities

/// An identifier type that the system can store for an entity.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol EntityIdentifierConvertible {
  var entityIdentifierString: String { get }
  static func entityIdentifier(for entityIdentifierString: String) -> Self?
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension String: EntityIdentifierConvertible {
  public var entityIdentifierString: String { self }
  public static func entityIdentifier(for entityIdentifierString: String) -> String? { entityIdentifierString }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension Int: EntityIdentifierConvertible {
  public var entityIdentifierString: String { String(self) }
  public static func entityIdentifier(for entityIdentifierString: String) -> Int? { Int(entityIdentifierString) }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension UUID: EntityIdentifierConvertible {
  public var entityIdentifierString: String { uuidString }
  public static func entityIdentifier(for entityIdentifierString: String) -> UUID? {
    UUID(uuidString: entityIdentifierString)
  }
}

/// A thing in an app that intents can work with, such as a song.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol AppEntity: AppValue, DisplayRepresentable, Identifiable
  where Self == Self.ValueType, Self.ID: EntityIdentifierConvertible, Self.ID: Sendable {
  associatedtype DefaultQuery: EntityQuery where Self.ValueType == Self.DefaultQuery.Entity
  /// The query the system uses to look entities up.
  static var defaultQuery: DefaultQuery { get }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension AppEntity {
  public static var defaultResolverSpecification: EmptyResolverSpecification<Self> { .init() }
  public typealias Property = EntityProperty
}

/// An entity that exists only while an intent runs.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol TransientAppEntity: AppEntity {
  init()
}

/// The query of a transient entity, which finds nothing.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct _TransientAppEntityQuery<Entity>: EntityQuery where Entity: TransientAppEntity {
  public init() {}
  public func entities(for identifiers: [Entity.ID]) async throws -> [Entity] { [] }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension TransientAppEntity {
  public static var defaultQuery: _TransientAppEntityQuery<Self> { _TransientAppEntityQuery() }
}

/// An entity that Spotlight indexes.
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public protocol IndexedEntity: AppEntity {
  /// The attributes Spotlight indexes the entity with.
  var attributeSet: CSSearchableItemAttributeSet { get }
  /// Whether Spotlight leaves the entity out of its results.
  @available(iOS 18.4, macOS 15.4, tvOS 18.4, watchOS 11.4, *)
  var hideInSpotlight: Bool { get }
}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension IndexedEntity {
  public var attributeSet: CSSearchableItemAttributeSet { defaultAttributeSet }
  public var defaultAttributeSet: CSSearchableItemAttributeSet { CSSearchableItemAttributeSet() }
  @available(iOS 18.4, macOS 15.4, tvOS 18.4, watchOS 11.4, *)
  public var hideInSpotlight: Bool { false }
}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension CSSearchableItemAttributeSet {
  /// Ties the item to an app entity, so Spotlight results can run intents.
  public func associateAppEntity<Entity>(_ appEntity: Entity, priority: Int = 0) where Entity: IndexedEntity {}
}

// MARK: - Enums

/// An enum whose cases intents can take as parameter values.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol AppEnum: AppValue, StaticDisplayRepresentable, RawRepresentable
  where Self.RawValue: LosslessStringConvertible {}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension AppEnum {
  public static var defaultResolverSpecification: some ResolverSpecification {
    EmptyResolverSpecification<Self>()
  }
}

// MARK: - Dynamic options and queries

/// A collection of values that a query or an options provider returns.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol ResultsCollection<Result> {
  associatedtype Result: _IntentValue
  static var empty: Self { get }
  var items: [Result.ValueType] { get }
  var promptLabel: LocalizedStringResource? { get }
  var usesIndexedCollation: Bool { get }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension Array: ResultsCollection where Element: _IntentValue {
  public typealias Result = Element
  public static var empty: [Element] { [] }
  public var items: [Element.ValueType] { compactMap { $0 as? Element.ValueType } }
  public var promptLabel: LocalizedStringResource? { nil }
  public var usesIndexedCollation: Bool { false }
}

/// Gives the options a parameter can take, at run time.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol DynamicOptionsProvider: _SupportsAppDependencies {
  associatedtype Result: ResultsCollection
  associatedtype DefaultValue: _IntentValue = Self.Result.Result
    where Self.DefaultValue.ValueType == Self.Result.Result.ValueType
  func results() async throws -> Result
  func defaultResult() async -> DefaultValue?
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension DynamicOptionsProvider {
  public func defaultResult() async -> DefaultValue? { nil }
  public typealias Item<R> = IntentItem<R> where R == Self.Result.Result
  public typealias ItemCollection = IntentItemCollection
  public typealias ItemSection<R> = IntentItemSection<R> where R == Self.Result.Result
}

/// Looks up entities by identifier.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol EntityQuery: DynamicOptionsProvider, PersistentlyIdentifiable, Sendable {
  associatedtype Entity: AppEntity = Self.Result.Result.ValueType where Self.Entity == Self.Result.Result
  associatedtype Result = [Self.Entity]
  init()
  func entities(for identifiers: [Self.Entity.ID]) async throws -> [Self.Entity]
  func suggestedEntities() async throws -> Self.Result
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension EntityQuery {
  public func suggestedEntities() async throws -> Self.Result { Self.Result.empty }
  public func results() async throws -> Self.Result { try await suggestedEntities() }
}

/// Looks up entities by a search string too.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol EntityStringQuery: EntityQuery {
  func entities(matching string: String) async throws -> Self.Result
}

/// A query for every entity of its type.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public protocol EnumerableEntityQuery: EntityQuery {
  func allEntities() async throws -> Self.Result
}

/// Finds values for an input of another type, such as the songs that match
/// a person's audio search (MediaIntents' AudioSearch).
@available(iOS 26.0, macOS 26.0, tvOS 26.0, watchOS 26.0, *)
public protocol IntentValueQuery: PersistentlyIdentifiable, _SupportsAppDependencies, Sendable {
  associatedtype Input: _IntentValue
  associatedtype Result: ResultsCollection = [Self.ResultValue]
  associatedtype ResultValue = Self.Result.Result.ValueType where Self.ResultValue == Self.Result.Result
  init()
  func values(for input: Self.Input) async throws -> Self.Result
}
