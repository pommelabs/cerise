// AppIntents: parameters, entity properties and dynamic options. See
// AppIntents.swift.
//
// IntentParameter's and EntityProperty's initializers live in extensions
// constrained to the value type (String, Double, app entities, app enums,
// ...), as in Apple's SDK, and some arguments are `_const`: both are part of
// the symbol an app imports.

import CoreSpotlight

/// How a parameter takes its value from the previous action in a shortcut.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public enum InputConnectionBehavior: Sendable {
  case `default`
  case never
  case connectToPreviousIntentResult
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension String {
  /// How the Shortcuts app asks for a string.
  public struct IntentInputOptions: Sendable {
    internal init() {}
  }
}

/// A parameter of an intent. Its projected value is the parameter itself.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
@propertyWrapper
public final class IntentParameter<Value>: @unchecked Sendable where Value: _IntentValue, Value: Sendable {
  internal var _value: Value?
  internal let _title: LocalizedStringResource?
  internal let _description: LocalizedStringResource?
  internal let _requestValueDialog: IntentDialog?

  /// The value the parameter has until one is set.
  public final let defaultValue: Value.UnwrappedType?

  internal init(_title title: LocalizedStringResource?, _description description: LocalizedStringResource?,
                _defaultValue defaultValue: Value.UnwrappedType?, _dialog requestValueDialog: IntentDialog?) {
    _title = title
    _description = description
    self.defaultValue = defaultValue
    _requestValueDialog = requestValueDialog
  }

  /// A parameter without a title, which `@AppIntent(schema:)` makes of an
  /// intent's stored properties: the schema says what each one is. (In the
  /// class itself, not an extension, as Swift only default-initializes a
  /// property wrapper with an `init()` of the type's own.)
  @available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
  public convenience init() {
    self.init(_title: nil, _description: nil, _defaultValue: nil, _dialog: nil)
  }

  public final var wrappedValue: Value {
    get {
      if let value = _value { return value }
      if let value = (defaultValue as Any) as? Value { return value }
      if let none = Optional<Any>.none as? Value { return none }
      fatalError("AppIntents: the parameter \(String(describing: _title)) has no value")
    }
    set { _value = newValue }
  }

  public final var projectedValue: IntentParameter<Value> { self }

  /// How a Double parameter is edited.
  public enum DoubleControlStyle: Sendable {
    case field
    case slider
    case stepper
  }

  /// The lowest and highest values a number parameter takes.
  public typealias InclusiveRange<Bound> = (lowerBound: Bound, upperBound: Bound)
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IntentParameter {
  /// Asks the person for the parameter's value.
  public final func requestValue(_ dialog: IntentDialog? = nil) async throws -> Value.ValueType {
    throw _IntentParameterError.needsValue
  }

  /// Asks the person to confirm a value.
  public final func requestConfirmation(for itemToConfirm: Value.ValueType, dialog: IntentDialog? = nil)
    async throws -> Bool {
    true
  }

  /// Asks the person to pick one of several values.
  public final func requestDisambiguation(among itemsToDisambiguate: [Value.ValueType],
                                          dialog: IntentDialog? = nil) async throws -> Value.ValueType {
    guard let first = itemsToDisambiguate.first else { throw _IntentParameterError.noOptions }
    return first
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
enum _IntentParameterError: Error {
  case noOptions
  case needsValue
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IntentParameter where Value.ValueType == String {
  public convenience init(title: LocalizedStringResource, description: LocalizedStringResource? = nil,
                          default defaultValue: _const Value.UnwrappedType? = nil,
                          inputOptions: String.IntentInputOptions? = nil,
                          requestValueDialog: IntentDialog? = nil,
                          inputConnectionBehavior: _const InputConnectionBehavior = .default) {
    self.init(_title: title, _description: description, _defaultValue: defaultValue,
              _dialog: requestValueDialog)
  }

  public convenience init<OptionsProvider>(title: LocalizedStringResource,
                                           description: LocalizedStringResource? = nil,
                                           inputOptions: String.IntentInputOptions? = nil,
                                           requestValueDialog: IntentDialog? = nil,
                                           inputConnectionBehavior: _const InputConnectionBehavior = .default,
                                           optionsProvider: OptionsProvider)
    where OptionsProvider: DynamicOptionsProvider, OptionsProvider.DefaultValue.ValueType == String {
    self.init(_title: title, _description: description, _defaultValue: nil,
              _dialog: requestValueDialog)
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IntentParameter where Value.ValueType == Double {
  public convenience init(title: LocalizedStringResource, description: LocalizedStringResource? = nil,
                          default defaultValue: _const Value.UnwrappedType? = nil,
                          controlStyle: _const IntentParameter<Value>.DoubleControlStyle = .stepper,
                          inclusiveRange: _const IntentParameter<Value>.InclusiveRange<Value.ValueType>? = nil,
                          requestValueDialog: IntentDialog? = nil,
                          inputConnectionBehavior: _const InputConnectionBehavior = .default) {
    self.init(_title: title, _description: description, _defaultValue: defaultValue,
              _dialog: requestValueDialog)
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IntentParameter where Value.ValueType == Measurement<UnitDuration> {
  /// The units a duration parameter can take.
  public enum Duration: Sendable {
    case hours
    case microseconds
    case milliseconds
    case minutes
    case nanoseconds
    case picoseconds
    case seconds
  }

  public convenience init(title: LocalizedStringResource, description: LocalizedStringResource? = nil,
                          defaultValue: _const Double? = nil,
                          defaultUnit: _const IntentParameter<Value>.Duration? = nil,
                          defaultUnitAdjustForLocale: _const Bool = false,
                          supportsNegativeNumbers: _const Bool = true,
                          requestValueDialog: IntentDialog? = nil,
                          inputConnectionBehavior: _const InputConnectionBehavior = .default) {
    self.init(_title: title, _description: description, _defaultValue: nil,
              _dialog: requestValueDialog)
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IntentParameter where Value.ValueType: AppEntity {
  public convenience init(title: LocalizedStringResource, description: LocalizedStringResource? = nil,
                          default defaultValue: Value.UnwrappedType? = nil,
                          requestValueDialog: IntentDialog? = nil,
                          requestDisambiguationDialog: IntentDialog? = nil,
                          inputConnectionBehavior: _const InputConnectionBehavior = .default) {
    self.init(_title: title, _description: description, _defaultValue: defaultValue,
              _dialog: requestValueDialog)
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IntentParameter where Value.ValueType: AppEnum {
  public convenience init(title: LocalizedStringResource, description: LocalizedStringResource? = nil,
                          default defaultValue: _const Value.UnwrappedType? = nil,
                          requestValueDialog: IntentDialog? = nil,
                          requestDisambiguationDialog: IntentDialog? = nil,
                          inputConnectionBehavior: _const InputConnectionBehavior = .default,
                          supportedValues: [Value.ValueType] = Array(Value.ValueType.allCases)) {
    self.init(_title: title, _description: description, _defaultValue: defaultValue,
              _dialog: requestValueDialog)
  }
}

/// A property of an entity that intents and Spotlight can see.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
@propertyWrapper
public final class EntityProperty<Value>: @unchecked Sendable where Value: _IntentValue, Value: Sendable {
  internal var _value: Value?
  internal let _title: LocalizedStringResource?

  internal init(_title: LocalizedStringResource?) {
    self._title = _title
  }

  public final var wrappedValue: Value {
    get {
      if let value = _value { return value }
      if let none = Optional<Any>.none as? Value { return none }
      fatalError("AppIntents: the property \(String(describing: _title)) has no value")
    }
    set { _value = newValue }
  }

  public final var projectedValue: EntityProperty<Value> { self }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension EntityProperty where Value.ValueType == String {
  public convenience init(title: LocalizedStringResource) {
    self.init(_title: title)
  }

  @available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
  public convenience init() {
    self.init(_title: nil)
  }

  @available(iOS 18.4, macOS 15.4, tvOS 18.4, watchOS 11.4, *)
  public convenience init(indexingKey: PartialKeyPath<CSSearchableItemAttributeSet>) {
    self.init(_title: nil)
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension EntityProperty where Value.ValueType == Bool {
  public convenience init(title: LocalizedStringResource) {
    self.init(_title: title)
  }

  @available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
  public convenience init() {
    self.init(_title: nil)
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension EntityProperty where Value.ValueType: AppEntity {
  public convenience init(title: LocalizedStringResource) {
    self.init(_title: title)
  }

  @available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
  public convenience init() {
    self.init(_title: nil)
  }
}

// MARK: - Dynamic options

/// One option of a dynamic options list.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentItem<Value>: @unchecked Sendable where Value: _IntentValue {
  public var value: Value
  public var description: DisplayRepresentation

  @available(iOS 16.4, macOS 13.3, tvOS 16.4, watchOS 9.4, *)
  public init(_ value: Value) {
    self.value = value
    description = DisplayRepresentation(title: LocalizedStringResource(stringLiteral: String(describing: value)))
  }

  public init(_ value: Value, title: LocalizedStringResource, subtitle: LocalizedStringResource? = nil,
              image: DisplayRepresentation.Image? = nil) {
    self.value = value
    description = DisplayRepresentation(title: title, subtitle: subtitle, image: image)
  }

  @resultBuilder
  public enum Builder {
    public static func buildBlock(_ items: IntentItem<Value>...) -> [IntentItem<Value>] { items }
    @available(iOS 16.4, macOS 13.3, tvOS 16.4, watchOS 9.4, *)
    public static func buildBlock(_ items: [IntentItem<Value>]) -> [IntentItem<Value>] { items }
    public static func buildExpression(_ expression: Value) -> IntentItem<Value> {
      IntentItem(value: expression)
    }
    public static func buildExpression<ExpressionValue>(_ expression: IntentItem<ExpressionValue>)
      -> IntentItem<ExpressionValue> where ExpressionValue: _IntentValue {
      expression
    }
    @available(iOS 16.4, macOS 13.3, tvOS 16.4, watchOS 9.4, *)
    public static func buildArray(_ components: [[IntentItem<Value>]]) -> [IntentItem<Value>] {
      components.flatMap { $0 }
    }
  }

  internal init(value: Value) {
    self.value = value
    description = DisplayRepresentation(title: LocalizedStringResource(stringLiteral: String(describing: value)))
  }
}

/// A titled group of options.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentItemSection<Result>: @unchecked Sendable where Result: _IntentValue {
  public var description: DisplayRepresentation?
  public var items: [IntentItem<Result>]

  public init(items: [IntentItem<Result>]) {
    self.items = items
  }

  public init(title: LocalizedStringResource, items: [IntentItem<Result>]) {
    description = DisplayRepresentation(title: title)
    self.items = items
  }

  public init(_ title: LocalizedStringResource? = nil,
              @IntentItem<Result>.Builder itemsBuilder: () -> [IntentItem<Result>]) {
    description = title.map { DisplayRepresentation(title: $0) }
    items = itemsBuilder()
  }

  public init(_ title: LocalizedStringResource, subtitle: LocalizedStringResource? = nil,
              image: DisplayRepresentation.Image? = nil,
              @IntentItem<Result>.Builder itemsBuilder: () -> [IntentItem<Result>]) {
    description = DisplayRepresentation(title: title, subtitle: subtitle, image: image)
    items = itemsBuilder()
  }

  @resultBuilder
  public enum Builder {
    public static func buildBlock(_ sections: IntentItemSection<Result>...) -> [IntentItemSection<Result>] {
      sections
    }
    public static func buildBlock(_ items: IntentItem<Result>...) -> [IntentItemSection<Result>] {
      [IntentItemSection(items: items)]
    }
  }
}

/// The options a dynamic options provider returns, in sections.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentItemCollection<Result>: ResultsCollection, @unchecked Sendable where Result: _IntentValue {
  public var sections: [IntentItemSection<Result>]
  public var promptLabel: LocalizedStringResource?
  public var usesIndexedCollation: Bool

  public init(promptLabel: LocalizedStringResource? = nil, usesIndexedCollation: Bool = false,
              sections: [IntentItemSection<Result>]) {
    self.promptLabel = promptLabel
    self.usesIndexedCollation = usesIndexedCollation
    self.sections = sections
  }

  public init(promptLabel: LocalizedStringResource? = nil, usesIndexedCollation: Bool = false,
              @IntentItemSection<Result>.Builder sectionsBuilder: () -> [IntentItemSection<Result>]) {
    self.init(promptLabel: promptLabel, usesIndexedCollation: usesIndexedCollation,
              sections: sectionsBuilder())
  }

  public var items: [Result.ValueType] {
    sections.flatMap { $0.items.compactMap { $0.value as? Result.ValueType } }
  }

  public static var empty: IntentItemCollection<Result> { IntentItemCollection(sections: []) }
}
