// WidgetKit: timelines, App Intent configurations and WidgetKit's
// extensions to SwiftUI, which a widget extension uses.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/widgetkit: AppIntentTimelineProvider,
// AppIntentConfiguration, Timeline, TimelineEntry, TimelineReloadPolicy,
// TimelineProviderContext, WidgetAccentedRenderingMode, ...), and checked
// against the symbols an Xcode 27.2 build of VLC's MediaLibraryWidget
// extension imports. Apps on cerise have no widgets, so none of this runs
// there: a widget extension built against cerise runs on a real system,
// with Apple's WidgetKit.

@_spi(Cerise) import SwiftUI
import AppIntents

// MARK: - Timelines

/// A type that specifies the date to display a widget, and, optionally,
/// its relevance.
@available(iOS 14.0, *)
public protocol TimelineEntry {
  /// The date for WidgetKit to render a widget.
  var date: Date { get }
  /// The relevance of a widget's content to the user.
  var relevance: TimelineEntryRelevance? { get }
}

@available(iOS 14.0, *)
extension TimelineEntry {
  public var relevance: TimelineEntryRelevance? { nil }
}

/// How relevant a timeline entry is, and for how long.
@available(iOS 14.0, *)
public struct TimelineEntryRelevance: Codable, Hashable, Sendable {
  public var score: Float
  public var duration: TimeInterval

  public init(score: Float, duration: TimeInterval = 0) {
    self.score = score
    self.duration = duration
  }
}

/// When WidgetKit asks for a new timeline.
@available(iOS 14.0, *)
public struct TimelineReloadPolicy: Equatable, Sendable {
  internal enum Kind: Equatable, Sendable {
    case atEnd, never, after(Date)
  }
  internal let _kind: Kind

  /// After the last date in a timeline passes.
  public static let atEnd = TimelineReloadPolicy(_kind: .atEnd)
  /// Only when the app asks for a new timeline.
  public static let never = TimelineReloadPolicy(_kind: .never)
  /// After a date.
  public static func after(_ date: Date) -> TimelineReloadPolicy { TimelineReloadPolicy(_kind: .after(date)) }
}

/// The dates at which a widget's display changes, and when to ask for a
/// new timeline.
@available(iOS 14.0, *)
public struct Timeline<EntryType: TimelineEntry> {
  public let entries: [EntryType]
  public let policy: TimelineReloadPolicy

  public init(entries: [EntryType], policy: TimelineReloadPolicy) {
    self.entries = entries
    self.policy = policy
  }
}

/// What a timeline provider knows about the widget it provides for.
@available(iOS 14.0, *)
public struct TimelineProviderContext: @unchecked Sendable {
  public let family: WidgetFamily
  public let isPreview: Bool
  public let displaySize: CGSize

  internal init(family: WidgetFamily, isPreview: Bool, displaySize: CGSize) {
    self.family = family
    self.isPreview = isPreview
    self.displaySize = displaySize
  }
}

// MARK: - App Intent timelines

/// A configured widget that the system suggests, with its description.
@available(iOS 17.0, *)
public struct AppIntentRecommendation<Intent: WidgetConfigurationIntent> {
  internal let intent: Intent
  internal let description: LocalizedStringResource

  public init(intent: Intent, description: LocalizedStringResource) {
    self.intent = intent
    self.description = description
  }
}

/// A relevance attribute that a widget configuration has.
@available(iOS 18.0, *)
public struct WidgetRelevanceAttribute<Configuration> {
  internal init() {}
}

/// When widgets with a configuration are relevant.
@available(iOS 18.0, *)
public struct WidgetRelevance<Configuration> {
  internal let attributes: [WidgetRelevanceAttribute<Configuration>]

  public init(_ attributes: [WidgetRelevanceAttribute<Configuration>]) {
    self.attributes = attributes
  }
}

/// A type that advises WidgetKit when to update a widget's display, for a
/// widget configured with an App Intent.
@available(iOS 17.0, *)
public protocol AppIntentTimelineProvider {
  associatedtype Entry: TimelineEntry
  associatedtype Intent: WidgetConfigurationIntent
  typealias Context = TimelineProviderContext

  /// An entry for showing the widget while its data loads.
  func placeholder(in context: Self.Context) -> Self.Entry
  /// An entry for the widget's current state.
  func snapshot(for configuration: Self.Intent, in context: Self.Context) async -> Self.Entry
  /// The entries for the widget's current and future states.
  func timeline(for configuration: Self.Intent, in context: Self.Context) async -> Timeline<Self.Entry>
  /// Configurations that the system suggests.
  func recommendations() -> [AppIntentRecommendation<Self.Intent>]
  /// When the widget's configurations are relevant.
  @available(iOS 18.0, *)
  func relevance() async -> WidgetRelevance<Self.Intent>
}

@available(iOS 17.0, *)
extension AppIntentTimelineProvider {
  public func recommendations() -> [AppIntentRecommendation<Self.Intent>] { [] }

  @available(iOS 18.0, *)
  public func relevance() async -> WidgetRelevance<Self.Intent> { WidgetRelevance([]) }
}

/// A widget configuration whose settings people edit through an App Intent.
@available(iOS 17.0, *)
@MainActor @preconcurrency
public struct AppIntentConfiguration<Intent: WidgetConfigurationIntent, Content: View>: WidgetConfiguration {
  internal let kind: String
  internal let content: Any

  public init<Provider: AppIntentTimelineProvider>(
    kind: String, intent: Intent.Type = Intent.self, provider: Provider,
    @ViewBuilder content: @escaping (Provider.Entry) -> Content
  ) where Intent == Provider.Intent {
    self.kind = kind
    self.content = content
  }

  public var body: Never { _cerise_noWidgets() }
}

/// What a widget configuration's modifiers return.
@available(iOS 14.0, *)
@MainActor @preconcurrency
internal struct _ModifiedWidgetConfiguration<Base: WidgetConfiguration>: WidgetConfiguration {
  let base: Base
  var body: Never { _cerise_noWidgets() }
}

internal func _cerise_noWidgets(_ what: String = #function) -> Never {
  fatalError("cerise: WidgetKit \(what): apps on cerise have no widgets")
}

@available(iOS 14.0, *)
extension WidgetConfiguration {
  /// Sets the name shown for a widget when a user adds or edits it.
  public func configurationDisplayName(_ displayName: LocalizedStringKey) -> some WidgetConfiguration {
    _ModifiedWidgetConfiguration(base: self)
  }

  public func configurationDisplayName(_ displayName: Text) -> some WidgetConfiguration {
    _ModifiedWidgetConfiguration(base: self)
  }

  @_disfavoredOverload
  public func configurationDisplayName<S: StringProtocol>(_ displayName: S) -> some WidgetConfiguration {
    _ModifiedWidgetConfiguration(base: self)
  }

  /// Sets the description shown for a widget when a user adds or edits it.
  public func description(_ description: LocalizedStringKey) -> some WidgetConfiguration {
    _ModifiedWidgetConfiguration(base: self)
  }

  public func description(_ description: Text) -> some WidgetConfiguration {
    _ModifiedWidgetConfiguration(base: self)
  }

  @_disfavoredOverload
  public func description<S: StringProtocol>(_ description: S) -> some WidgetConfiguration {
    _ModifiedWidgetConfiguration(base: self)
  }

  /// Sets the sizes that a widget supports.
  public func supportedFamilies(_ families: [WidgetFamily]) -> some WidgetConfiguration {
    _ModifiedWidgetConfiguration(base: self)
  }
}

@available(iOS 14.0, *)
extension WidgetBundle {
  /// Starts the widget extension.
  @MainActor
  public static func main() {
    _cerise_noWidgets()
  }
}

// MARK: - WidgetKit's SwiftUI additions

@available(iOS 14.0, *)
extension EnvironmentValues {
  /// The size of the widget being shown. Apps on cerise have no widgets.
  public var widgetFamily: WidgetFamily { .systemSmall }
}

@available(iOS 17.0, *)
extension ContainerBackgroundPlacement {
  /// A widget's background.
  public static var widget: ContainerBackgroundPlacement { ContainerBackgroundPlacement(_id: 1) }
}

@available(iOS 14.0, *)
extension View {
  /// Sets the URL to open in the containing app when the user taps the
  /// widget.
  nonisolated public func widgetURL(_ url: URL?) -> some View { self }
}

/// How an image in a widget is drawn in the accented rendering mode.
@available(iOS 18.0, *)
public struct WidgetAccentedRenderingMode: Hashable, Sendable {
  internal let _id: Int

  public static let accented = WidgetAccentedRenderingMode(_id: 0)
  public static let desaturated = WidgetAccentedRenderingMode(_id: 1)
  public static let accentedDesaturated = WidgetAccentedRenderingMode(_id: 2)
  public static let fullColor = WidgetAccentedRenderingMode(_id: 3)
}

@available(iOS 18.0, *)
extension Image {
  /// Sets how the image is drawn when the widget is in the accented
  /// rendering mode. Outside a widget it has no effect.
  public func widgetAccentedRenderingMode(_ renderingMode: WidgetAccentedRenderingMode?) -> some View {
    self
  }
}
