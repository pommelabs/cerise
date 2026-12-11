// AppIntents: queries that find entities by their properties, for the
// Shortcuts app's Find action. See AppIntents.swift.
//
// Shapes follow Apple's public documentation (developer.apple.com/
// documentation/appintents: EntityPropertyQuery, EntityQueryProperties,
// EntityQueryProperty, EntityQueryComparator and the comparators,
// EntityQuerySortingOptions, EntityQuerySort, EntityQueryComparatorMode).
// Bodies are cerise's own: cerise has no Shortcuts app, so nothing runs
// these queries, but an app can.

import Foundation

/// How a query combines its comparators.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public enum EntityQueryComparatorMode: Sendable {
  /// An entity has to match every comparator.
  case and
  /// An entity has to match one of the comparators.
  case or
}

/// A property and direction to sort a query's results by.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct EntityQuerySort<Entity>: @unchecked Sendable where Entity: AppEntity {
  /// The direction of a sort.
  public enum Ordering: Sendable {
    case ascending
    case descending
  }

  /// The entity's property to sort by.
  public let by: PartialKeyPath<Entity>
  /// The direction to sort in.
  public let order: Ordering

  public init(by: PartialKeyPath<Entity>, order: Ordering) {
    self.by = by
    self.order = order
  }
}

/// A comparison that the Find action offers for an entity property: it
/// maps the value a person enters to the query's comparator type.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol EntityQueryComparator<Value, MappedType>: Sendable {
  associatedtype Value
  associatedtype MappedType
  /// Maps the value a person enters.
  var mappingTransform: (Value) -> MappedType { get }
}

// Each comparator is a struct of its own, as in Apple's SDK.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct EqualToComparator<Value, MappedType>: EntityQueryComparator, @unchecked Sendable {
  public let mappingTransform: (Value) -> MappedType
  public init(mappingTransform: @escaping (Value) -> MappedType) { self.mappingTransform = mappingTransform }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct NotEqualToComparator<Value, MappedType>: EntityQueryComparator, @unchecked Sendable {
  public let mappingTransform: (Value) -> MappedType
  public init(mappingTransform: @escaping (Value) -> MappedType) { self.mappingTransform = mappingTransform }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct ContainsComparator<Value, MappedType>: EntityQueryComparator, @unchecked Sendable {
  public let mappingTransform: (Value) -> MappedType
  public init(mappingTransform: @escaping (Value) -> MappedType) { self.mappingTransform = mappingTransform }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct HasPrefixComparator<Value, MappedType>: EntityQueryComparator, @unchecked Sendable {
  public let mappingTransform: (Value) -> MappedType
  public init(mappingTransform: @escaping (Value) -> MappedType) { self.mappingTransform = mappingTransform }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct HasSuffixComparator<Value, MappedType>: EntityQueryComparator, @unchecked Sendable {
  public let mappingTransform: (Value) -> MappedType
  public init(mappingTransform: @escaping (Value) -> MappedType) { self.mappingTransform = mappingTransform }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct LessThanComparator<Value, MappedType>: EntityQueryComparator, @unchecked Sendable {
  public let mappingTransform: (Value) -> MappedType
  public init(mappingTransform: @escaping (Value) -> MappedType) { self.mappingTransform = mappingTransform }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct LessThanOrEqualToComparator<Value, MappedType>: EntityQueryComparator, @unchecked Sendable {
  public let mappingTransform: (Value) -> MappedType
  public init(mappingTransform: @escaping (Value) -> MappedType) { self.mappingTransform = mappingTransform }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct GreaterThanComparator<Value, MappedType>: EntityQueryComparator, @unchecked Sendable {
  public let mappingTransform: (Value) -> MappedType
  public init(mappingTransform: @escaping (Value) -> MappedType) { self.mappingTransform = mappingTransform }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct GreaterThanOrEqualToComparator<Value, MappedType>: EntityQueryComparator, @unchecked Sendable {
  public let mappingTransform: (Value) -> MappedType
  public init(mappingTransform: @escaping (Value) -> MappedType) { self.mappingTransform = mappingTransform }
}

/// Builds a property's list of comparators.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
@resultBuilder
public enum EntityQueryComparatorsBuilder<Value, MappedType> {
  public typealias Component = [any EntityQueryComparator<Value, MappedType>]
  public static func buildExpression<C: EntityQueryComparator>(_ comparator: C) -> Component
    where C.Value == Value, C.MappedType == MappedType {
    [comparator]
  }
  public static func buildBlock(_ components: Component...) -> Component { components.flatMap { $0 } }
  public static func buildOptional(_ component: Component?) -> Component { component ?? [] }
  public static func buildEither(first component: Component) -> Component { component }
  public static func buildEither(second component: Component) -> Component { component }
  public static func buildLimitedAvailability(_ component: Component) -> Component { component }
}

/// An entity property that a query can match, with its comparators.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct EntityQueryProperty<Entity, ComparatorMappingType>: @unchecked Sendable {
  /// The entity's property.
  public let keyPath: PartialKeyPath<Entity>
  internal let _comparatorCount: Int

  public init<Value>(_ keyPath: KeyPath<Entity, EntityProperty<Value>>,
                     @EntityQueryComparatorsBuilder<Value, ComparatorMappingType>
                     comparators: () -> [any EntityQueryComparator<Value, ComparatorMappingType>]) {
    self.keyPath = keyPath
    self._comparatorCount = comparators().count
  }
}

/// Builds a query's properties.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
@resultBuilder
public enum EntityQueryPropertiesBuilder<Entity, ComparatorMappingType> {
  public typealias Component = [EntityQueryProperty<Entity, ComparatorMappingType>]
  public static func buildExpression(_ property: EntityQueryProperty<Entity, ComparatorMappingType>) -> Component {
    [property]
  }
  public static func buildBlock(_ components: Component...) -> Component { components.flatMap { $0 } }
  public static func buildOptional(_ component: Component?) -> Component { component ?? [] }
  public static func buildEither(first component: Component) -> Component { component }
  public static func buildEither(second component: Component) -> Component { component }
  public static func buildLimitedAvailability(_ component: Component) -> Component { component }
}

/// The properties a query can match.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct EntityQueryProperties<Entity, ComparatorMappingType>: @unchecked Sendable {
  public let properties: [EntityQueryProperty<Entity, ComparatorMappingType>]

  public init(@EntityQueryPropertiesBuilder<Entity, ComparatorMappingType>
              properties: () -> [EntityQueryProperty<Entity, ComparatorMappingType>]) {
    self.properties = properties()
  }
}

/// A property a query can sort its results by.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct EntityQuerySortableByProperty<Entity>: @unchecked Sendable {
  public let keyPath: PartialKeyPath<Entity>

  public init<Value>(_ keyPath: KeyPath<Entity, EntityProperty<Value>>) {
    self.keyPath = keyPath
  }
}

/// Builds a query's sorting options.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
@resultBuilder
public enum EntityQuerySortingOptionsBuilder<Entity> {
  public typealias Component = [EntityQuerySortableByProperty<Entity>]
  public static func buildExpression(_ option: EntityQuerySortableByProperty<Entity>) -> Component { [option] }
  public static func buildBlock(_ components: Component...) -> Component { components.flatMap { $0 } }
  public static func buildBlock() -> Component { [] }
  public static func buildOptional(_ component: Component?) -> Component { component ?? [] }
  public static func buildEither(first component: Component) -> Component { component }
  public static func buildEither(second component: Component) -> Component { component }
}

/// The properties a query can sort its results by.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct EntityQuerySortingOptions<Entity>: @unchecked Sendable {
  public let options: [EntityQuerySortableByProperty<Entity>]

  public init(@EntityQuerySortingOptionsBuilder<Entity> options: () -> [EntityQuerySortableByProperty<Entity>]) {
    self.options = options()
  }
}

/// A query that finds entities by matching their properties.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol EntityPropertyQuery: EntityQuery {
  /// What the query's comparators map a person's values to.
  associatedtype ComparatorMappingType

  typealias QueryProperties = EntityQueryProperties<Self.Entity, Self.ComparatorMappingType>
  typealias Property = EntityQueryProperty<Self.Entity, Self.ComparatorMappingType>
  typealias SortingOptions = EntityQuerySortingOptions<Self.Entity>
  typealias SortableBy = EntityQuerySortableByProperty<Self.Entity>
  typealias Sort = EntityQuerySort<Self.Entity>
  typealias ComparatorMode = EntityQueryComparatorMode

  /// The properties the query can match.
  static var properties: Self.QueryProperties { get }
  /// The properties the query can sort by.
  static var sortingOptions: Self.SortingOptions { get }
  /// How the Find action for this query reads in Shortcuts.
  static var findIntentDescription: IntentDescription? { get }

  /// The entities that match `comparators`, combined as `mode` says.
  func entities(matching comparators: [Self.ComparatorMappingType], mode: Self.ComparatorMode,
                sortedBy: [EntityQuerySort<Self.Entity>], limit: Int?) async throws -> Self.Result
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension EntityPropertyQuery {
  public static var sortingOptions: Self.SortingOptions { EntityQuerySortingOptions {} }
  public static var findIntentDescription: IntentDescription? { nil }
}
