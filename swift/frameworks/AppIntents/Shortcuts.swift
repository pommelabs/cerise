// AppIntents: parameter summaries and App Shortcuts. See AppIntents.swift.

// MARK: - Parameter summaries

/// How an intent's parameters read as a sentence in Shortcuts.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol ParameterSummary {
  associatedtype Intent: AppIntent
}

/// A summary sentence, such as "Play \(\.$song)".
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct ParameterSummaryString<Intent>: Sendable, ExpressibleByStringInterpolation where Intent: AppIntent {
  public struct StringInterpolation: StringInterpolationProtocol, Sendable {
    internal var _text = ""

    public init(literalCapacity: Int, interpolationCount: Int) {}

    public mutating func appendLiteral(_ literal: String) {
      _text += literal
    }

    public mutating func appendInterpolation<Value, Path>(_ keyPath: Path)
      where Value: _IntentValue, Value: Sendable, Path: KeyPath<Intent, IntentParameter<Value>> {
      _text += "${}"
    }
  }

  internal let _text: String

  public init(_ value: String) {
    _text = value
  }

  public init(stringLiteral value: String) {
    _text = value
  }

  public init(stringInterpolation: StringInterpolation) {
    _text = stringInterpolation._text
  }
}

/// An intent's parameter summary: a sentence, and parameters listed under it.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentParameterSummary<Intent>: ParameterSummary, @unchecked Sendable where Intent: AppIntent {
  internal let _sentence: ParameterSummaryString<Intent>?
  internal let _parameters: [PartialKeyPath<Intent>]

  public init() {
    _sentence = nil
    _parameters = []
  }

  public init(@IntentParameterSummary<Intent>.ParameterKeyPathsBuilder
              _ additionalParameterKeyPaths: () -> [PartialKeyPath<Intent>]) {
    _sentence = nil
    _parameters = additionalParameterKeyPaths()
  }

  public init(_ string: ParameterSummaryString<Intent>, table: String? = nil) {
    _sentence = string
    _parameters = []
  }

  public init(_ string: ParameterSummaryString<Intent>, table: String? = nil,
              @IntentParameterSummary<Intent>.ParameterKeyPathsBuilder
              _ additionalParameterKeyPaths: () -> [PartialKeyPath<Intent>]) {
    _sentence = string
    _parameters = additionalParameterKeyPaths()
  }

  @resultBuilder
  public enum ParameterKeyPathsBuilder {
    public static func buildBlock(_ blocks: PartialKeyPath<Intent>...) -> [PartialKeyPath<Intent>] { blocks }
    public static func buildExpression<ValueType>(_ expression: KeyPath<Intent, IntentParameter<ValueType>>)
      -> PartialKeyPath<Intent> where ValueType: _IntentValue, ValueType: Sendable {
      expression
    }
  }
}

/// Builds a parameter summary.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
@resultBuilder
public enum ParameterSummaryBuilder<Intent> where Intent: AppIntent {
  public static func buildBlock<Summary>(_ block: Summary) -> Summary
    where Intent == Summary.Intent, Summary: ParameterSummary {
    block
  }
  public static func buildExpression<Summary>(_ expression: Summary) -> Summary
    where Intent == Summary.Intent, Summary: ParameterSummary {
    expression
  }
}

// MARK: - App Shortcuts

/// A placeholder in an App Shortcut phrase.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public enum AppShortcutPhraseToken: Sendable {
  /// The app's name.
  case applicationName
}

/// A phrase that runs an App Shortcut, such as "Play in \(.applicationName)".
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct AppShortcutPhrase<Intent>: Sendable, ExpressibleByStringInterpolation where Intent: AppIntent {
  public struct StringInterpolation: StringInterpolationProtocol, Sendable {
    internal var _text = ""

    public init(literalCapacity: Int, interpolationCount: Int) {}

    public mutating func appendLiteral(_ literal: String) {
      _text += literal
    }

    public mutating func appendInterpolation(_ token: AppShortcutPhraseToken) {
      _text += "${applicationName}"
    }

    public mutating func appendInterpolation<Value, Path>(_ keyPath: Path)
      where Value: _IntentValue, Value: Sendable, Path: KeyPath<Intent, IntentParameter<Value>> {
      _text += "${}"
    }
  }

  internal let _text: String

  public init(_ value: String) {
    _text = value
  }

  public init(stringLiteral value: String) {
    _text = value
  }

  public init(stringInterpolation: StringInterpolation) {
    _text = stringInterpolation._text
  }
}

/// An intent that people can run by voice or from Spotlight without setup.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct AppShortcut: Sendable {
  internal let _shortTitle: LocalizedStringResource
  internal let _systemImageName: String
  internal let _phrases: [String]

  @available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
  public init<Intent>(intent: Intent, phrases: [AppShortcutPhrase<Intent>],
                      shortTitle: LocalizedStringResource, systemImageName: _const String)
    where Intent: AppIntent {
    _shortTitle = shortTitle
    _systemImageName = systemImageName
    _phrases = phrases.map(\._text)
  }
}

/// Marks what `AppShortcutsBuilder` builds from an `if #available` block.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol _AppShortcutsContentMarker {}
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol _LimitedAvailabilityAppShortcutsContentMarker {}
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol _AppShortcutsContentEmitterMarker {}

/// App Shortcuts that only exist on newer systems.
@available(iOS 17.4, macOS 14.4, tvOS 17.4, watchOS 10.4, *)
public struct LimitedAvailabilityAppShortcuts: _AppShortcutsContentMarker,
  _LimitedAvailabilityAppShortcutsContentMarker, _AppShortcutsContentEmitterMarker, Sendable {
  internal let _shortcuts: [AppShortcut]
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
@resultBuilder
public enum AppShortcutsBuilder {
  @_disfavoredOverload
  public static func buildBlock(_ components: AppShortcut...) -> [AppShortcut] { components }
  @_disfavoredOverload
  public static func buildExpression(_ component: AppShortcut) -> AppShortcut { component }

  @available(iOS 17.4, macOS 14.4, tvOS 17.4, watchOS 10.4, *)
  public static func buildBlock() -> [AppShortcut] { [] }
  @available(iOS 17.4, macOS 14.4, tvOS 17.4, watchOS 10.4, *)
  public static func buildBlock(_ components: [AppShortcut]...) -> [AppShortcut] { components.flatMap { $0 } }
  @available(iOS 17.4, macOS 14.4, tvOS 17.4, watchOS 10.4, *)
  public static func buildExpression(_ component: AppShortcut) -> [AppShortcut] { [component] }
  @available(iOS 17.4, macOS 14.4, tvOS 17.4, watchOS 10.4, *)
  public static func buildLimitedAvailability(_ components: [AppShortcut])
    -> any _AppShortcutsContentMarker & _LimitedAvailabilityAppShortcutsContentMarker {
    LimitedAvailabilityAppShortcuts(_shortcuts: components)
  }
  @available(iOS 17.4, macOS 14.4, tvOS 17.4, watchOS 10.4, *)
  public static func buildOptional(
    _ component: (any _AppShortcutsContentMarker & _LimitedAvailabilityAppShortcutsContentMarker)?
  ) -> [AppShortcut] {
    (component as? LimitedAvailabilityAppShortcuts)?._shortcuts ?? []
  }
  @available(iOS 17.4, macOS 14.4, tvOS 17.4, watchOS 10.4, *)
  public static func buildOptional(
    _ component: (any _AppShortcutsContentEmitterMarker & _AppShortcutsContentMarker
      & _LimitedAvailabilityAppShortcutsContentMarker)?
  ) -> [AppShortcut] {
    (component as? LimitedAvailabilityAppShortcuts)?._shortcuts ?? []
  }
}

/// The color of an app's tiles in the Shortcuts app.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public enum ShortcutTileColor: Sendable {
  case blue, grape, grayBlue, grayBrown, grayGreen, lightBlue, lime, navy, orange, pink, purple, red,
    tangerine, teal, yellow
}

/// The App Shortcuts an app provides.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol AppShortcutsProvider: Sendable {
  @AppShortcutsBuilder static var appShortcuts: [AppShortcut] { get }
  static var shortcutTileColor: ShortcutTileColor { get }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension AppShortcutsProvider {
  public static var shortcutTileColor: ShortcutTileColor { .blue }
  /// Tells the system that the app's shortcut parameters have changed.
  public static func updateAppShortcutParameters() {}
}
