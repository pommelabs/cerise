// WidgetKit: the app side of widgets, WidgetCenter.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/widgetkit). WidgetCenter and the
// types it returns are here; what widget extensions declare (timelines,
// App Intent configurations) is in Timelines.swift, so that they compile.
// Bodies are cerise's own: an app on cerise has no widgets, so
// configurations come back empty and reloads do nothing. See
// swift/README.md.

import Foundation
import Intents
import AppIntents

/// The sizes a widget can have.
public enum WidgetFamily: Int, CustomStringConvertible, Sendable, Hashable, CaseIterable {
  case systemSmall = 0
  case systemMedium = 1
  case systemLarge = 2
  case systemExtraLarge = 3
  case accessoryCorner = 4
  case accessoryCircular = 5
  case accessoryRectangular = 6
  case accessoryInline = 7

  public var description: String {
    switch self {
    case .systemSmall: return "systemSmall"
    case .systemMedium: return "systemMedium"
    case .systemLarge: return "systemLarge"
    case .systemExtraLarge: return "systemExtraLarge"
    case .accessoryCorner: return "accessoryCorner"
    case .accessoryCircular: return "accessoryCircular"
    case .accessoryRectangular: return "accessoryRectangular"
    case .accessoryInline: return "accessoryInline"
    }
  }
}

/// A widget that the user has configured. A top-level type, as Apple's
/// documentation lists it, so it is `WidgetKit.WidgetInfo` in symbols.
public struct WidgetInfo: Sendable, CustomDebugStringConvertible, Hashable, Identifiable {
  /// The widget's kind, as its configuration names it.
  public let kind: String
  /// The widget's size.
  public let family: WidgetFamily

  public var id: WidgetInfo { self }

  public var debugDescription: String { "\(kind) \(family)" }

  /// The SiriKit intent that configures the widget, for widgets configured
  /// with an intent definition. An app on cerise has no configured
  /// widgets, so there is none.
  @available(iOS, introduced: 14.0, deprecated: 100000)
  public var configuration: INIntent? { nil }

  /// The App Intent that configures the widget, as the given type, or nil
  /// when the widget isn't configured with one of that type.
  @available(iOS 17.0, *)
  public func widgetConfigurationIntent<Intent: WidgetConfigurationIntent>(
    of intentType: Intent.Type = Intent.self
  ) -> Intent? {
    nil
  }
}

/// An object that holds the timelines of an app's widgets and reloads them.
public class WidgetCenter: @unchecked Sendable {
  /// The shared widget center.
  public static let shared = WidgetCenter()

  private init() {}

  /// Gets the widgets that the user has configured.
  @preconcurrency public func getCurrentConfigurations(
    _ completion: @escaping @Sendable (Result<[WidgetInfo], any Error>) -> Void
  ) {
    completion(.success([]))
  }

  /// The widgets that the user has configured.
  @available(iOS 13.0, *)
  public func currentConfigurations() async throws -> [WidgetInfo] {
    []
  }

  /// Reloads the timelines of widgets of one kind.
  public func reloadTimelines(ofKind kind: String) {}

  /// Reloads the timelines of all the app's widgets.
  public func reloadAllTimelines() {}

  /// Asks the system to update the widgets' relevance.
  public func invalidateConfigurationRecommendations() {}
}
