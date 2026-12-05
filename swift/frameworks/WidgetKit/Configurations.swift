// WidgetKit: static and SiriKit-intent widget configurations, their
// timeline providers, and Live Activity configurations with their Dynamic
// Island layouts.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/widgetkit: StaticConfiguration,
// TimelineProvider, IntentConfiguration, IntentTimelineProvider,
// ActivityConfiguration, ActivityViewContext, DynamicIsland,
// DynamicIslandExpandedRegion, ...). Apps on cerise have no widgets or
// Live Activities, so none of this runs there (see Timelines.swift).

@_spi(Cerise) import SwiftUI
import AppIntents
import ActivityKit
import Intents

// MARK: - Static and intent configurations

/// A type that advises WidgetKit when to update a widget that has no
/// configurable settings.
@available(iOS 14.0, *)
public protocol TimelineProvider {
  associatedtype Entry: TimelineEntry
  typealias Context = TimelineProviderContext

  func placeholder(in context: Self.Context) -> Self.Entry
  func getSnapshot(in context: Self.Context, completion: @escaping @Sendable (Self.Entry) -> Void)
  func getTimeline(in context: Self.Context,
                   completion: @escaping @Sendable (Timeline<Self.Entry>) -> Void)
}

/// A type that advises WidgetKit when to update a widget whose settings
/// people edit through a SiriKit custom intent.
@available(iOS 14.0, *)
public protocol IntentTimelineProvider {
  associatedtype Entry: TimelineEntry
  associatedtype Intent: INIntent
  typealias Context = TimelineProviderContext

  func placeholder(in context: Self.Context) -> Self.Entry
  func getSnapshot(for configuration: Self.Intent, in context: Self.Context,
                   completion: @escaping @Sendable (Self.Entry) -> Void)
  func getTimeline(for configuration: Self.Intent, in context: Self.Context,
                   completion: @escaping @Sendable (Timeline<Self.Entry>) -> Void)
  @available(iOS 16.0, *)
  func recommendations() -> [IntentRecommendation<Self.Intent>]
}

@available(iOS 14.0, *)
extension IntentTimelineProvider {
  @available(iOS 16.0, *)
  public func recommendations() -> [IntentRecommendation<Self.Intent>] { [] }
}

/// A configured widget that the system suggests, for an intent widget.
@available(iOS 16.0, *)
public struct IntentRecommendation<Intent: INIntent> {
  internal let intent: Intent
  internal let description: String

  public init(intent: Intent, description: Text) {
    self.intent = intent
    self.description = ""
  }

  public init<S: StringProtocol>(intent: Intent, description: S) {
    self.intent = intent
    self.description = String(description)
  }
}

/// A widget configuration with no settings that people can edit.
@available(iOS 14.0, *)
@MainActor @preconcurrency
public struct StaticConfiguration<Content: View>: WidgetConfiguration {
  internal let kind: String

  public init<Provider: TimelineProvider>(
    kind: String, provider: Provider,
    @ViewBuilder content: @escaping (Provider.Entry) -> Content
  ) {
    self.kind = kind
  }

  public var body: Never { _cerise_noWidgets() }
}

/// A widget configuration whose settings people edit through a SiriKit
/// custom intent.
@available(iOS 14.0, *)
@MainActor @preconcurrency
public struct IntentConfiguration<Intent: INIntent, Content: View>: WidgetConfiguration {
  internal let kind: String

  public init<Provider: IntentTimelineProvider>(
    kind: String, intent: Intent.Type, provider: Provider,
    @ViewBuilder content: @escaping (Provider.Entry) -> Content
  ) where Intent == Provider.Intent {
    self.kind = kind
  }

  public var body: Never { _cerise_noWidgets() }
}

@available(iOS 15.0, *)
extension WidgetConfiguration {
  /// Removes the system's margins around the widget's content.
  public func contentMarginsDisabled() -> some WidgetConfiguration {
    _ModifiedWidgetConfiguration(base: self)
  }

  /// Turns off the widget's background removal in contexts that remove it.
  @available(iOS 17.0, *)
  public func containerBackgroundRemovable(_ isRemovable: Bool = true) -> some WidgetConfiguration {
    _ModifiedWidgetConfiguration(base: self)
  }
}

// MARK: - Live Activities

/// What a Live Activity's views are given: its attributes and current state.
@available(iOS 16.1, *)
@dynamicMemberLookup
public struct ActivityViewContext<Attributes: ActivityAttributes> {
  public let state: Attributes.ContentState
  public let attributes: Attributes
  public let activityID: String
  @available(iOS 16.2, *)
  public var isStale: Bool { false }

  internal init(state: Attributes.ContentState, attributes: Attributes, activityID: String) {
    self.state = state
    self.attributes = attributes
    self.activityID = activityID
  }

  public subscript<T>(dynamicMember keyPath: KeyPath<Attributes, T>) -> T {
    attributes[keyPath: keyPath]
  }
}

/// The layout of a Live Activity in the Dynamic Island.
@available(iOS 16.1, *)
public struct DynamicIsland {
  public init<Expanded: View, CompactLeading: View, CompactTrailing: View, Minimal: View>(
    @DynamicIslandExpandedContentBuilder expanded: @escaping () -> DynamicIslandExpandedContent<Expanded>,
    @ViewBuilder compactLeading: @escaping () -> CompactLeading,
    @ViewBuilder compactTrailing: @escaping () -> CompactTrailing,
    @ViewBuilder minimal: @escaping () -> Minimal
  ) {}

  /// Sets the URL to open in the app when the user taps the Live Activity.
  public func widgetURL(_ url: URL?) -> DynamicIsland { self }

  /// Tints the Dynamic Island's outline.
  public func keylineTint(_ color: Color?) -> DynamicIsland { self }

  /// Sets the margins around the content of a Dynamic Island presentation.
  public func contentMargins(_ edges: Edge.Set = .all, _ length: CGFloat?,
                             for mode: DynamicIslandMode) -> DynamicIsland { self }
}

/// The Dynamic Island's presentations.
@available(iOS 16.1, *)
public struct DynamicIslandMode: Hashable, Sendable {
  internal let _id: Int
  public static let compact = DynamicIslandMode(_id: 0)
  public static let minimal = DynamicIslandMode(_id: 1)
  public static let expanded = DynamicIslandMode(_id: 2)
}

/// Where a region of the expanded Dynamic Island goes.
@available(iOS 16.1, *)
public struct DynamicIslandExpandedRegionPosition: Hashable, Sendable {
  internal let _id: Int
  public static let leading = DynamicIslandExpandedRegionPosition(_id: 0)
  public static let trailing = DynamicIslandExpandedRegionPosition(_id: 1)
  public static let center = DynamicIslandExpandedRegionPosition(_id: 2)
  public static let bottom = DynamicIslandExpandedRegionPosition(_id: 3)
}

/// A region of the expanded Dynamic Island.
@available(iOS 16.1, *)
public struct DynamicIslandExpandedRegion<Content: View> {
  internal let position: DynamicIslandExpandedRegionPosition
  internal let priority: Double

  public init(_ position: DynamicIslandExpandedRegionPosition, priority: Double = 0,
              @ViewBuilder content: () -> Content) {
    self.position = position
    self.priority = priority
  }

  public func contentMargins(_ edges: Edge.Set = .all, _ length: CGFloat?)
    -> DynamicIslandExpandedRegion<Content> { self }
}

/// The expanded Dynamic Island's regions.
@available(iOS 16.1, *)
public struct DynamicIslandExpandedContent<Content: View> {
  internal init() {}
}

/// Builds the expanded Dynamic Island from its regions.
@available(iOS 16.1, *)
@resultBuilder
public struct DynamicIslandExpandedContentBuilder {
  public static func buildBlock() -> DynamicIslandExpandedContent<EmptyView> {
    DynamicIslandExpandedContent()
  }

  public static func buildBlock<each Content: View>(
    _ content: repeat DynamicIslandExpandedRegion<each Content>
  ) -> DynamicIslandExpandedContent<Never> {
    DynamicIslandExpandedContent()
  }

  public static func buildExpression<Content: View>(
    _ region: DynamicIslandExpandedRegion<Content>
  ) -> DynamicIslandExpandedRegion<Content> {
    region
  }
}

/// A Live Activity's widget configuration: its Lock Screen view and its
/// Dynamic Island layout.
@available(iOS 16.1, *)
@MainActor @preconcurrency
public struct ActivityConfiguration<Attributes: ActivityAttributes>: WidgetConfiguration {
  public init<Content: View>(
    for attributesType: Attributes.Type,
    @ViewBuilder content: @escaping (ActivityViewContext<Attributes>) -> Content,
    dynamicIsland: @escaping (ActivityViewContext<Attributes>) -> DynamicIsland
  ) {}

  public var body: Never { _cerise_noWidgets() }
}

@available(iOS 16.1, *)
extension View {
  /// Sets the Live Activity's Lock Screen background.
  nonisolated public func activityBackgroundTint(_ color: Color?) -> some View { self }

  /// Sets the color of the Lock Screen's button that ends the Live Activity.
  nonisolated public func activitySystemActionForegroundColor(_ color: Color?) -> some View { self }
}

// MARK: - Controls that run an App Intent

// On iOS these come with SwiftUI when an app imports AppIntents. cerise's
// SwiftUI is built before AppIntents, so they are declared here, where
// widgets and Live Activities, which use them, import both.

@available(iOS 17.0, *)
extension Button {
  /// A button that runs an App Intent when tapped.
  public init<I: AppIntent>(intent: I, @ViewBuilder label: () -> Label) {
    self.init(action: { Task { _ = try? await intent.perform() } }, label: label)
  }
}

@available(iOS 17.0, *)
extension Button where Label == Text {
  /// A button with a text label that runs an App Intent when tapped.
  public init<I: AppIntent>(_ titleKey: LocalizedStringKey, intent: I) {
    self.init(intent: intent) { Text(titleKey) }
  }
}

@available(iOS 17.0, *)
extension Toggle {
  /// A toggle that runs an App Intent when switched.
  public init<I: AppIntent>(isOn: Bool, intent: I, @ViewBuilder label: () -> Label) {
    self.init(isOn: Binding(get: { isOn }, set: { _ in Task { _ = try? await intent.perform() } }),
              label: label)
  }
}

// MARK: - Rendering modes and previews

/// How the system draws a widget: in full color, tinted with an accent,
/// or in one vibrant color (on the Lock Screen).
@available(iOS 16.0, *)
public struct WidgetRenderingMode: Equatable, Hashable, CustomStringConvertible, Sendable {
  internal let _id: Int
  public static let fullColor = WidgetRenderingMode(_id: 0)
  public static let accented = WidgetRenderingMode(_id: 1)
  public static let vibrant = WidgetRenderingMode(_id: 2)

  public var description: String {
    switch _id {
    case 1: return "accented"
    case 2: return "vibrant"
    default: return "fullColor"
    }
  }
}

@available(iOS 16.0, *)
extension EnvironmentValues {
  /// How the widget being shown is drawn. Apps on cerise have no widgets.
  public var widgetRenderingMode: WidgetRenderingMode { .fullColor }
}

@available(iOS 16.0, *)
extension View {
  /// Puts the view in the accent group when a widget is drawn accented.
  nonisolated public func widgetAccentable(_ accentable: Bool = true) -> some View { self }
}

/// The widget size a preview shows a view at.
@available(iOS 14.0, *)
public struct WidgetPreviewContext: PreviewContext {
  internal let family: WidgetFamily

  public init(family: WidgetFamily) {
    self.family = family
  }
}
