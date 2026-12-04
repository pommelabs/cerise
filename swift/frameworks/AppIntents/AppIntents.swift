// AppIntents: intents, entities, enums, parameters, parameter summaries and
// App Shortcuts.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/appintents). Only part of the framework
// is here, and the assistant schema macros aren't. Bodies are cerise's own.
// Nothing on cerise runs intents for an app yet (there's no Shortcuts or
// Siri), so the types hold their values and do no more. See
// swift/README.md.

import Foundation
import CoreSpotlight

// MARK: - Display representations

/// How the system shows a type to people, such as "Song".
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct TypeDisplayRepresentation: Sendable, ExpressibleByStringLiteral,
  ExpressibleByStringInterpolation {
  public var name: LocalizedStringResource
  public var numericFormat: LocalizedStringResource?

  public init(name: LocalizedStringResource, numericFormat: LocalizedStringResource? = nil) {
    self.name = name
    self.numericFormat = numericFormat
  }

  public init(stringLiteral value: String) {
    self.init(name: LocalizedStringResource(stringLiteral: value))
  }

  public init(stringInterpolation: LocalizedStringResource.StringInterpolation) {
    self.init(name: LocalizedStringResource(stringInterpolation: stringInterpolation))
  }
}

/// How the system shows a value to people: a title, a subtitle and an image.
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
              image: Image? = nil, synonyms: [LocalizedStringResource] = []) {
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

/// A type that has a type display representation.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol TypeDisplayRepresentable {
  static var typeDisplayRepresentation: TypeDisplayRepresentation { get }
}

/// A value that has a display representation.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol DisplayRepresentable: TypeDisplayRepresentable {
  var displayRepresentation: DisplayRepresentation { get }
}

/// What an intent says to the person running it.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentDialog: Sendable, ExpressibleByStringLiteral, ExpressibleByStringInterpolation {
  public var full: LocalizedStringResource
  public var supporting: LocalizedStringResource

  public init(_ resource: LocalizedStringResource) {
    full = resource
    supporting = resource
  }

  public init(full: LocalizedStringResource, supporting: LocalizedStringResource) {
    self.full = full
    self.supporting = supporting
  }

  public init(stringLiteral value: String) {
    self.init(LocalizedStringResource(stringLiteral: value))
  }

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
  public var resultValueName: LocalizedStringResource?

  public init(_ descriptionText: LocalizedStringResource, categoryName: LocalizedStringResource? = nil,
              searchKeywords: [LocalizedStringResource] = [], resultValueName: LocalizedStringResource? = nil) {
    self.descriptionText = descriptionText
    self.categoryName = categoryName
    self.searchKeywords = searchKeywords
    self.resultValueName = resultValueName
  }

  public init(stringLiteral value: String) {
    self.init(LocalizedStringResource(stringLiteral: value))
  }

  public init(stringInterpolation: LocalizedStringResource.StringInterpolation) {
    self.init(LocalizedStringResource(stringInterpolation: stringInterpolation))
  }
}

// MARK: - Results

/// What an intent's perform() returns.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol IntentResult: Sendable {}

/// A result that returns a value.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol ReturnsValue<Value>: IntentResult {
  associatedtype Value
}

/// A result that shows a dialog.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol ProvidesDialog: IntentResult {}

/// A result that opens an intent when it finishes.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol OpensIntent: IntentResult {}

/// The result type that `.result()` and its variants make.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentResultContainer<Value, OpensIntent, Content, Dialog>: IntentResult, @unchecked Sendable {
  public let value: Value?
  public let dialog: IntentDialog?

  internal init(value: Value?, dialog: IntentDialog?) {
    self.value = value
    self.dialog = dialog
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IntentResultContainer: ReturnsValue {}
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IntentResultContainer: ProvidesDialog where Dialog == IntentDialog {}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IntentResult {
  /// A result with nothing in it.
  public static func result() -> Self where Self == IntentResultContainer<Never, Never, Never, Never> {
    IntentResultContainer(value: nil, dialog: nil)
  }

  /// A result that shows a dialog.
  public static func result(dialog: IntentDialog) -> Self
    where Self == IntentResultContainer<Never, Never, Never, IntentDialog> {
    IntentResultContainer(value: nil, dialog: dialog)
  }

  /// A result that returns a value.
  public static func result<V>(value: V) -> Self where Self == IntentResultContainer<V, Never, Never, Never> {
    IntentResultContainer(value: value, dialog: nil)
  }

  /// A result that returns a value and shows a dialog.
  public static func result<V>(value: V, dialog: IntentDialog) -> Self
    where Self == IntentResultContainer<V, Never, Never, IntentDialog> {
    IntentResultContainer(value: value, dialog: dialog)
  }
}

// MARK: - Intents

/// An action that the system can run for an app.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol AppIntent: Sendable {
  associatedtype PerformResult: IntentResult
  associatedtype SummaryContent: ParameterSummary

  init()

  /// The intent's name.
  static var title: LocalizedStringResource { get }
  /// What the intent does.
  static var description: IntentDescription? { get }
  /// Whether running the intent brings the app to the foreground.
  static var openAppWhenRun: Bool { get }
  /// Whether the intent shows up to people in Shortcuts.
  static var isDiscoverable: Bool { get }
  /// How the intent's parameters read as a sentence.
  static var parameterSummary: SummaryContent { get }

  /// Runs the intent.
  func perform() async throws -> PerformResult
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension AppIntent {
  public static var description: IntentDescription? { nil }
  public static var openAppWhenRun: Bool { false }
  public static var isDiscoverable: Bool { true }
  public static var parameterSummary: _EmptyParameterSummary<Self> { _EmptyParameterSummary() }
}

/// A system-defined kind of intent.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol SystemIntent: AppIntent {}
/// An intent that starts audio playback.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol AudioStartingIntent: SystemIntent {}
/// An intent that plays, pauses or otherwise controls audio playback.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol AudioPlaybackIntent: SystemIntent {}
/// An intent that starts, updates or ends a Live Activity.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol LiveActivityIntent: SystemIntent {}
/// An intent that opens the app.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol OpenIntent: SystemIntent {}
/// An intent that runs in the app's process rather than an extension.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol ForegroundContinuableIntent: AppIntent {}

// MARK: - Entities and queries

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
public protocol AppEntity: DisplayRepresentable, Identifiable, Sendable
  where ID: EntityIdentifierConvertible {
  associatedtype DefaultQuery: EntityQuery
  /// The query the system uses to look entities up.
  static var defaultQuery: DefaultQuery { get }
}

/// An entity that exists only while an intent runs.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol TransientAppEntity: AppEntity {
  init()
}

/// An entity that Spotlight indexes.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol IndexedEntity: AppEntity {
  /// The attributes Spotlight indexes the entity with.
  var attributeSet: CSSearchableItemAttributeSet { get }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IndexedEntity {
  public var attributeSet: CSSearchableItemAttributeSet { CSSearchableItemAttributeSet() }
}

/// Looks up entities by identifier.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol EntityQuery: Sendable {
  associatedtype Entity: AppEntity
  init()
  func entities(for identifiers: [Entity.ID]) async throws -> [Entity]
  func suggestedEntities() async throws -> [Entity]
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension EntityQuery {
  public func suggestedEntities() async throws -> [Entity] { [] }
}

/// Looks up entities by a search string too.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol EntityStringQuery: EntityQuery {
  func entities(matching string: String) async throws -> [Entity]
}

/// A query for every entity of its type.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol EnumerableEntityQuery: EntityQuery {
  func allEntities() async throws -> [Entity]
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension CSSearchableItemAttributeSet {
  /// Ties the item to an app entity, so Spotlight results can run intents.
  public func associateAppEntity<Entity: AppEntity>(_ appEntity: Entity, priority: Int = 0) {}
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension CSSearchableItem {
  /// Ties the item to an app entity, so Spotlight results can run intents.
  public func associateAppEntity<Entity: AppEntity>(_ appEntity: Entity, priority: Int = 0) {}
}

// MARK: - Enums

/// An enum whose cases intents can take as parameter values.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol AppEnum: RawRepresentable, CaseIterable, Hashable, TypeDisplayRepresentable, Sendable
  where RawValue: LosslessStringConvertible {
  /// How each case is shown.
  static var caseDisplayRepresentations: [Self: DisplayRepresentation] { get }
}

// MARK: - Parameters and properties

/// A parameter of an intent. Its projected value is the parameter itself.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
@propertyWrapper
public final class IntentParameter<Value>: @unchecked Sendable {
  private var _value: Value?
  public let title: LocalizedStringResource
  public let description: LocalizedStringResource?
  public let requestValueDialog: IntentDialog?

  public init(title: LocalizedStringResource, description: LocalizedStringResource? = nil,
              default defaultValue: Value? = nil, requestValueDialog: IntentDialog? = nil) {
    _value = defaultValue
    self.title = title
    self.description = description
    self.requestValueDialog = requestValueDialog
  }

  public init<Provider: DynamicOptionsProvider>(title: LocalizedStringResource,
                                                description: LocalizedStringResource? = nil,
                                                default defaultValue: Value? = nil,
                                                requestValueDialog: IntentDialog? = nil,
                                                optionsProvider: Provider) {
    _value = defaultValue
    self.title = title
    self.description = description
    self.requestValueDialog = requestValueDialog
  }

  public init(wrappedValue: Value, title: LocalizedStringResource, description: LocalizedStringResource? = nil) {
    _value = wrappedValue
    self.title = title
    self.description = description
    requestValueDialog = nil
  }

  public var wrappedValue: Value {
    get {
      guard let value = _value else {
        if let none = Optional<Any>.none as? Value { return none }
        fatalError("AppIntents: the parameter \(title) has no value")
      }
      return value
    }
    set { _value = newValue }
  }

  public var projectedValue: IntentParameter<Value> { self }

  /// Asks the person to pick one of several values.
  public func requestDisambiguation<Element>(among options: [Element], dialog: IntentDialog? = nil)
    async throws -> Element {
    guard let first = options.first else { throw _IntentParameterError.noOptions }
    return first
  }

  /// Asks the person for the parameter's value.
  public func requestValue(_ dialog: IntentDialog? = nil) async throws -> Value {
    throw _IntentParameterError.needsValue
  }

  /// Asks the person to confirm a value.
  public func requestConfirmation<Element>(for value: Element, dialog: IntentDialog? = nil)
    async throws -> Bool {
    true
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
enum _IntentParameterError: Error {
  case noOptions
  case needsValue
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public typealias Parameter = IntentParameter

/// A property of an entity that intents and Spotlight can see.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
@propertyWrapper
public final class EntityProperty<Value>: @unchecked Sendable {
  private var _value: Value?
  public let title: LocalizedStringResource?

  public init(title: LocalizedStringResource? = nil) {
    self.title = title
  }

  public init<Indexed>(title: LocalizedStringResource? = nil,
                       indexingKey: KeyPath<CSSearchableItemAttributeSet, Indexed>) {
    self.title = title
  }

  public init(wrappedValue: Value, title: LocalizedStringResource? = nil) {
    _value = wrappedValue
    self.title = title
  }

  public init<Indexed>(wrappedValue: Value, title: LocalizedStringResource? = nil,
                       indexingKey: KeyPath<CSSearchableItemAttributeSet, Indexed>) {
    _value = wrappedValue
    self.title = title
  }

  public var wrappedValue: Value {
    get {
      guard let value = _value else {
        if let none = Optional<Any>.none as? Value { return none }
        fatalError("AppIntents: the property \(String(describing: title)) has no value")
      }
      return value
    }
    set { _value = newValue }
  }

  public var projectedValue: EntityProperty<Value> { self }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public typealias Property = EntityProperty

// MARK: - Dynamic options

/// Gives the options a parameter can take, at run time.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol DynamicOptionsProvider: Sendable {
  associatedtype Result
  associatedtype DefaultValue = Never
  func results() async throws -> Result
  func defaultResult() async -> DefaultValue?
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension DynamicOptionsProvider {
  public func defaultResult() async -> DefaultValue? { nil }
}

/// One option of a dynamic options list.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentItem<Value>: @unchecked Sendable {
  public var value: Value
  public var title: LocalizedStringResource?
  public var subtitle: LocalizedStringResource?
  public var image: DisplayRepresentation.Image?

  public init(_ value: Value, title: LocalizedStringResource? = nil, subtitle: LocalizedStringResource? = nil,
              image: DisplayRepresentation.Image? = nil) {
    self.value = value
    self.title = title
    self.subtitle = subtitle
    self.image = image
  }
}

/// A titled group of options.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentItemSection<Value>: @unchecked Sendable {
  public var title: LocalizedStringResource?
  public var items: [IntentItem<Value>]

  public init(_ title: LocalizedStringResource? = nil, items: [IntentItem<Value>]) {
    self.title = title
    self.items = items
  }

  public init(_ title: LocalizedStringResource? = nil,
              @IntentItemsBuilder<Value> items: () -> [IntentItem<Value>]) {
    self.init(title, items: items())
  }
}

/// The options a dynamic options provider returns, in sections.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentItemCollection<Value>: @unchecked Sendable {
  public var sections: [IntentItemSection<Value>]

  public init(sections: [IntentItemSection<Value>]) {
    self.sections = sections
  }

  public init(items: [IntentItem<Value>]) {
    sections = [IntentItemSection(items: items)]
  }

  public init(@IntentItemSectionsBuilder<Value> sections: () -> [IntentItemSection<Value>]) {
    self.sections = sections()
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public typealias Item = IntentItem
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public typealias ItemSection = IntentItemSection
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public typealias ItemCollection = IntentItemCollection

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
@resultBuilder
public enum IntentItemsBuilder<Value> {
  public static func buildExpression(_ item: IntentItem<Value>) -> [IntentItem<Value>] { [item] }
  public static func buildBlock(_ parts: [IntentItem<Value>]...) -> [IntentItem<Value>] { parts.flatMap { $0 } }
  public static func buildOptional(_ part: [IntentItem<Value>]?) -> [IntentItem<Value>] { part ?? [] }
  public static func buildEither(first: [IntentItem<Value>]) -> [IntentItem<Value>] { first }
  public static func buildEither(second: [IntentItem<Value>]) -> [IntentItem<Value>] { second }
  public static func buildArray(_ parts: [[IntentItem<Value>]]) -> [IntentItem<Value>] { parts.flatMap { $0 } }
  public static func buildLimitedAvailability(_ part: [IntentItem<Value>]) -> [IntentItem<Value>] { part }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
@resultBuilder
public enum IntentItemSectionsBuilder<Value> {
  public static func buildExpression(_ section: IntentItemSection<Value>) -> [IntentItemSection<Value>] { [section] }
  public static func buildBlock(_ parts: [IntentItemSection<Value>]...) -> [IntentItemSection<Value>] {
    parts.flatMap { $0 }
  }
  public static func buildOptional(_ part: [IntentItemSection<Value>]?) -> [IntentItemSection<Value>] { part ?? [] }
  public static func buildEither(first: [IntentItemSection<Value>]) -> [IntentItemSection<Value>] { first }
  public static func buildEither(second: [IntentItemSection<Value>]) -> [IntentItemSection<Value>] { second }
  public static func buildArray(_ parts: [[IntentItemSection<Value>]]) -> [IntentItemSection<Value>] {
    parts.flatMap { $0 }
  }
  public static func buildLimitedAvailability(_ part: [IntentItemSection<Value>]) -> [IntentItemSection<Value>] {
    part
  }
}

// MARK: - Parameter summaries

/// How an intent's parameters read as a sentence in Shortcuts.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol ParameterSummary: Sendable {
  associatedtype Intent: AppIntent
}

/// The summary an intent has when it declares none.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct _EmptyParameterSummary<Intent: AppIntent>: ParameterSummary {
  public init() {}
}

/// A summary sentence, such as "Play \(\.$song)".
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct ParameterSummaryString<Intent: AppIntent>: Sendable, ExpressibleByStringInterpolation {
  public struct StringInterpolation: StringInterpolationProtocol, Sendable {
    internal var _text = ""
    internal var _parameters: [String] = []

    public init(literalCapacity: Int, interpolationCount: Int) {}

    public mutating func appendLiteral(_ literal: String) {
      _text += literal
    }

    public mutating func appendInterpolation<Value>(_ parameter: KeyPath<Intent, IntentParameter<Value>>) {
      _text += "${}"
      _parameters.append(String(describing: parameter))
    }
  }

  public let text: String

  public init(stringLiteral value: String) {
    text = value
  }

  public init(stringInterpolation: StringInterpolation) {
    text = stringInterpolation._text
  }
}

/// A summary sentence, with more parameters listed under it.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct _ParameterSummaryContent<Intent: AppIntent>: ParameterSummary {
  public let sentence: ParameterSummaryString<Intent>
  public let parameters: [PartialKeyPath<Intent>]

  public init(_ sentence: ParameterSummaryString<Intent>) {
    self.sentence = sentence
    parameters = []
  }

  public init(_ sentence: ParameterSummaryString<Intent>,
              @ParameterSummaryBuilder<Intent> table: () -> [PartialKeyPath<Intent>]) {
    self.sentence = sentence
    parameters = table()
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension AppIntent {
  /// A parameter summary of this intent.
  public typealias Summary = _ParameterSummaryContent<Self>
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
@resultBuilder
public enum ParameterSummaryBuilder<Intent: AppIntent> {
  public static func buildExpression<Value>(_ parameter: KeyPath<Intent, IntentParameter<Value>>)
    -> [PartialKeyPath<Intent>] {
    [parameter]
  }
  public static func buildBlock(_ parts: [PartialKeyPath<Intent>]...) -> [PartialKeyPath<Intent>] {
    parts.flatMap { $0 }
  }
  public static func buildOptional(_ part: [PartialKeyPath<Intent>]?) -> [PartialKeyPath<Intent>] { part ?? [] }
  public static func buildEither(first: [PartialKeyPath<Intent>]) -> [PartialKeyPath<Intent>] { first }
  public static func buildEither(second: [PartialKeyPath<Intent>]) -> [PartialKeyPath<Intent>] { second }
}

// MARK: - App Shortcuts

/// A phrase that runs an App Shortcut, such as "Play in \(.applicationName)".
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct AppShortcutPhrase<Intent: AppIntent>: Sendable, ExpressibleByStringInterpolation {
  public struct StringInterpolation: StringInterpolationProtocol, Sendable {
    internal var _text = ""

    public init(literalCapacity: Int, interpolationCount: Int) {}

    public mutating func appendLiteral(_ literal: String) {
      _text += literal
    }

    public mutating func appendInterpolation(_ token: AppShortcutPhraseToken) {
      _text += "${applicationName}"
    }

    public mutating func appendInterpolation<Value>(_ parameter: KeyPath<Intent, IntentParameter<Value>>) {
      _text += "${}"
    }
  }

  public let text: String

  public init(stringLiteral value: String) {
    text = value
  }

  public init(stringInterpolation: StringInterpolation) {
    text = stringInterpolation._text
  }
}

/// A placeholder in an App Shortcut phrase.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public enum AppShortcutPhraseToken: Sendable {
  /// The app's name.
  case applicationName
}

/// An intent that people can run by voice or from Spotlight without setup.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct AppShortcut: Sendable {
  public let shortTitle: LocalizedStringResource
  public let systemImageName: String
  public let phrases: [String]

  public init<Intent: AppIntent>(intent: Intent, phrases: [AppShortcutPhrase<Intent>],
                                 shortTitle: LocalizedStringResource, systemImageName: String) {
    self.shortTitle = shortTitle
    self.systemImageName = systemImageName
    self.phrases = phrases.map(\.text)
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
@resultBuilder
public enum AppShortcutsBuilder {
  public static func buildExpression(_ shortcut: AppShortcut) -> [AppShortcut] { [shortcut] }
  public static func buildBlock(_ parts: [AppShortcut]...) -> [AppShortcut] { parts.flatMap { $0 } }
  public static func buildOptional(_ part: [AppShortcut]?) -> [AppShortcut] { part ?? [] }
  public static func buildEither(first: [AppShortcut]) -> [AppShortcut] { first }
  public static func buildEither(second: [AppShortcut]) -> [AppShortcut] { second }
  public static func buildLimitedAvailability(_ part: [AppShortcut]) -> [AppShortcut] { part }
}

/// The App Shortcuts an app provides.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol AppShortcutsProvider {
  @AppShortcutsBuilder static var appShortcuts: [AppShortcut] { get }
  /// Tells the system that the app's shortcut parameters have changed.
  static func updateAppShortcutParameters()
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension AppShortcutsProvider {
  public static func updateAppShortcutParameters() {}
}
