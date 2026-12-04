// AppIntents: intents and their results. See AppIntents.swift.

// MARK: - Results

/// What an intent's perform() returns.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol IntentResult: Sendable {
  associatedtype Value: _IntentValue = Never
  associatedtype OpensAppIntent: AppIntent = Never
  associatedtype Snippet = Never
  associatedtype Dialog = Never
  var value: Value? { get }
}

/// A result that returns a value.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol ReturnsValue<Value>: IntentResult {
  associatedtype Value
}

/// A result that shows a dialog.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol ProvidesDialog: IntentResult where Dialog == IntentDialog {}

/// A result that opens an intent when it finishes.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol OpensIntent: IntentResult {}

/// An intent that never finishes, such as a widget's configuration.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension Never: IntentResult {
  public var value: Never? { nil }
}

/// The result type that `.result()` and its variants make.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentResultContainer<Value, OpensAppIntent, Snippet, Dialog>: IntentResult, @unchecked Sendable
  where Value: _IntentValue, OpensAppIntent: AppIntent {
  public var value: Value?
  public var dialog: IntentDialog?
  public var opensIntent: OpensAppIntent?

  internal init(value: Value?, opensIntent: OpensAppIntent? = nil, dialog: IntentDialog?) {
    self.value = value
    self.opensIntent = opensIntent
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
  public static func result<Value>(value: Value) -> Self
    where Self == IntentResultContainer<Value, Never, Never, Never>, Value: _IntentValue {
    IntentResultContainer(value: value, dialog: nil)
  }

  /// A result that returns a value and shows a dialog.
  public static func result<Value>(value: Value, dialog: IntentDialog) -> Self
    where Self == IntentResultContainer<Value, Never, Never, IntentDialog>, Value: _IntentValue {
    IntentResultContainer(value: value, dialog: dialog)
  }

  /// A result that opens another intent.
  public static func result<OpensAppIntent>(opensIntent: OpensAppIntent) -> Self
    where Self == IntentResultContainer<Never, OpensAppIntent, Never, Never>, OpensAppIntent: AppIntent {
    IntentResultContainer(value: nil, opensIntent: opensIntent, dialog: nil)
  }

  /// A result that opens another intent and shows a dialog.
  @available(iOS 16.4, macOS 13.3, tvOS 16.4, watchOS 9.4, *)
  public static func result<OpensAppIntent>(opensIntent: OpensAppIntent, dialog: IntentDialog) -> Self
    where Self == IntentResultContainer<Never, OpensAppIntent, Never, IntentDialog>,
    OpensAppIntent: AppIntent {
    IntentResultContainer(value: nil, opensIntent: opensIntent, dialog: dialog)
  }
}

// MARK: - Intents

/// Who may run an intent.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public enum IntentAuthenticationPolicy: Sendable {
  case alwaysAllowed
  case requiresAuthentication
  case requiresLocalDeviceAuthentication
}

/// An action that the system can run for an app.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol AppIntent: PersistentlyIdentifiable, _SupportsAppDependencies, Sendable {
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
  @available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
  static var isDiscoverable: Bool { get }
  /// Who may run the intent.
  static var authenticationPolicy: IntentAuthenticationPolicy { get }
  /// How the intent's parameters read as a sentence.
  static var parameterSummary: SummaryContent { get }

  /// Runs the intent.
  func perform() async throws -> PerformResult
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension AppIntent {
  public static var description: IntentDescription? { nil }
  public static var openAppWhenRun: Bool { false }
  @available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
  public static var isDiscoverable: Bool { true }
  public static var authenticationPolicy: IntentAuthenticationPolicy { .alwaysAllowed }
  public static var persistentIdentifier: String { String(describing: Self.self) }
  public static var parameterSummary: some ParameterSummary { IntentParameterSummary<Self>() }

  public typealias Parameter = IntentParameter
  /// A parameter summary of this intent.
  public typealias Summary = IntentParameterSummary<Self>
}

/// `Never` stands in for "no intent" in results that open none.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension Never: AppIntent {
  public init() { fatalError("AppIntents: Never has no values") }
  public static var title: LocalizedStringResource { LocalizedStringResource(stringLiteral: "") }
  public func perform() async throws -> Never { fatalError("AppIntents: Never has no values") }
}

/// A system-defined kind of intent.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol SystemIntent: AppIntent {}
/// An intent that starts audio playback.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol AudioStartingIntent: SystemIntent {}
/// An intent that plays, pauses or otherwise controls audio playback.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public protocol AudioPlaybackIntent: SystemIntent {}
/// An intent that starts, updates or ends a Live Activity.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public protocol LiveActivityIntent: SystemIntent {}
/// An intent that opens the app to show a value.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public protocol OpenIntent: SystemIntent {
  associatedtype Value: AppValue
  var target: Value { get set }
}
/// An intent that can ask to continue in the app.
@available(iOS 16.4, macOS 13.3, tvOS 16.4, watchOS 9.4, *)
public protocol ForegroundContinuableIntent: AppIntent {}

/// An intent that configures a widget. Its perform() is never called.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public protocol WidgetConfigurationIntent: AppIntent {
  associatedtype NeverResult where NeverResult == Never
}

@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
extension WidgetConfigurationIntent {
  public func perform() async throws -> Never {
    fatalError("AppIntents: a widget configuration intent isn't performed")
  }
}
