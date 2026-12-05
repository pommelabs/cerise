// ActivityKit: Live Activities.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/activitykit: Activity,
// ActivityAttributes, ActivityContent, ActivityAuthorizationInfo,
// ActivityUIDismissalPolicy, ...). cerise has no Lock Screen or Dynamic
// Island to show a Live Activity on: activities aren't enabled, and
// `Activity.request` throws `ActivityAuthorizationError.unsupported`, which
// apps already handle for devices without Live Activities.

import Foundation

/// The data a Live Activity shows: static attributes, and a content state
/// that changes.
@available(iOS 16.1, *)
public protocol ActivityAttributes: Decodable, Encodable {
  associatedtype ContentState: Decodable, Encodable, Hashable
}

/// A Live Activity's content state, and when it becomes out of date.
@available(iOS 16.2, *)
public struct ActivityContent<State: Decodable & Encodable & Hashable>: Equatable, Hashable {
  public var state: State
  public var staleDate: Date?
  public var relevanceScore: Double

  public init(state: State, staleDate: Date?, relevanceScore: Double = 0.0) {
    self.state = state
    self.staleDate = staleDate
    self.relevanceScore = relevanceScore
  }
}

@available(iOS 16.2, *)
extension ActivityContent: Sendable where State: Sendable {}

/// Where a Live Activity is in its life.
@available(iOS 16.1, *)
public enum ActivityState: Equatable, Hashable, Sendable, Codable {
  case active
  case ended
  case dismissed
  case stale
  case pending
}

/// When the system removes an ended Live Activity from the Lock Screen.
@available(iOS 16.1, *)
public struct ActivityUIDismissalPolicy: Hashable, Sendable {
  internal enum Kind: Hashable, Sendable { case standard, immediate, after(Date) }
  internal let kind: Kind

  public static let `default` = ActivityUIDismissalPolicy(kind: .standard)
  public static let immediate = ActivityUIDismissalPolicy(kind: .immediate)
  public static func after(_ date: Date) -> ActivityUIDismissalPolicy {
    ActivityUIDismissalPolicy(kind: .after(date))
  }
}

/// How a Live Activity is updated with push notifications.
@available(iOS 16.1, *)
public struct PushType: Equatable, Sendable {
  internal let channel: String?

  public static let token = PushType(channel: nil)
  @available(iOS 18.0, *)
  public static func channel(_ channelId: String) -> PushType { PushType(channel: channelId) }
}

/// An alert that a Live Activity update shows.
@available(iOS 16.1, *)
public struct AlertConfiguration: Sendable {
  public struct AlertSound: Sendable {
    internal let name: String?
    public static let `default` = AlertSound(name: nil)
    public static func named(_ name: String) -> AlertSound { AlertSound(name: name) }
  }

  public init(title: LocalizedStringResource, body: LocalizedStringResource, sound: AlertSound) {}
}

/// Errors from starting a Live Activity.
@available(iOS 16.1, *)
public enum ActivityAuthorizationError: Error, Equatable, Sendable, LocalizedError {
  case attributesTooLarge
  case denied
  case globalMaximumExceeded
  case malformedActivityIdentifier
  case missingProcessIdentifier
  case persistenceFailure
  case reconnectNotPermitted
  case targetMaximumExceeded
  case unentitled
  case unsupported
  case unsupportedTarget
  case visibility

  public var errorDescription: String? { "Live Activities are not supported (\(self))." }
}

/// Whether the app can start Live Activities.
@available(iOS 16.1, *)
public final class ActivityAuthorizationInfo: @unchecked Sendable {
  public init() {}

  /// Whether the user allows the app's Live Activities. cerise can't show
  /// them.
  public var areActivitiesEnabled: Bool { false }

  @available(iOS 16.2, *)
  public var frequentPushesEnabled: Bool { false }

  public var activityEnablementUpdates: AsyncStream<Bool> {
    AsyncStream { $0.yield(false); $0.finish() }
  }

  @available(iOS 16.2, *)
  public var frequentPushEnablementUpdates: AsyncStream<Bool> {
    AsyncStream { $0.yield(false); $0.finish() }
  }
}

/// A Live Activity.
@available(iOS 16.1, *)
public final class Activity<Attributes: ActivityAttributes>: Identifiable, @unchecked Sendable {
  public let id: String
  public let attributes: Attributes
  public private(set) var activityState: ActivityState = .active
  private var state: Attributes.ContentState
  private var staleDate: Date?
  private var relevanceScore: Double = 0

  private init(attributes: Attributes, state: Attributes.ContentState) {
    self.id = UUID().uuidString
    self.attributes = attributes
    self.state = state
  }

  /// The activity's current content state.
  @available(iOS 16.2, *)
  public var content: ActivityContent<Attributes.ContentState> {
    ActivityContent(state: state, staleDate: staleDate, relevanceScore: relevanceScore)
  }

  @available(iOS 16.2, *)
  private func set(_ content: ActivityContent<Attributes.ContentState>) {
    state = content.state
    staleDate = content.staleDate
    relevanceScore = content.relevanceScore
  }

  /// The app's running Live Activities of this kind. cerise runs none.
  public static var activities: [Activity<Attributes>] { [] }

  public static var activityUpdates: AsyncStream<Activity<Attributes>> {
    AsyncStream { $0.finish() }
  }

  @available(iOS, introduced: 16.1, deprecated: 16.2, message: "Use content instead.")
  public var contentState: Attributes.ContentState { state }

  public var pushToken: Data? { nil }

  public var pushTokenUpdates: AsyncStream<Data> { AsyncStream { $0.finish() } }

  public var activityStateUpdates: AsyncStream<ActivityState> {
    AsyncStream { $0.yield(activityState); $0.finish() }
  }

  @available(iOS 16.2, *)
  public var contentUpdates: AsyncStream<ActivityContent<Attributes.ContentState>> {
    AsyncStream { $0.finish() }
  }

  /// Starts a Live Activity. cerise can't show one, so this throws
  /// `ActivityAuthorizationError.unsupported`.
  @available(iOS 16.2, *)
  public static func request(attributes: Attributes,
                             content: ActivityContent<Attributes.ContentState>,
                             pushType: PushType? = nil) throws -> Activity<Attributes> {
    throw ActivityAuthorizationError.unsupported
  }

  @available(iOS 18.0, *)
  public static func request(attributes: Attributes,
                             content: ActivityContent<Attributes.ContentState>,
                             pushType: PushType? = nil,
                             style: ActivityStyle) throws -> Activity<Attributes> {
    throw ActivityAuthorizationError.unsupported
  }

  @available(iOS, introduced: 16.1, deprecated: 16.2, message: "Use request(attributes:content:pushType:) instead.")
  public static func request(attributes: Attributes,
                             contentState: Attributes.ContentState,
                             pushType: PushType? = nil) throws -> Activity<Attributes> {
    throw ActivityAuthorizationError.unsupported
  }

  @available(iOS 16.2, *)
  public func update(_ content: ActivityContent<Attributes.ContentState>) async {
    set(content)
  }

  @available(iOS 16.2, *)
  public func update(_ content: ActivityContent<Attributes.ContentState>,
                     alertConfiguration: AlertConfiguration?) async {
    set(content)
  }

  @available(iOS, introduced: 16.1, deprecated: 16.2, message: "Use update(_:) instead.")
  public func update(using contentState: Attributes.ContentState) async {
    state = contentState
  }

  @available(iOS, introduced: 16.1, deprecated: 16.2, message: "Use update(_:alertConfiguration:) instead.")
  public func update(using contentState: Attributes.ContentState,
                     alertConfiguration: AlertConfiguration?) async {
    state = contentState
  }

  @available(iOS 16.2, *)
  public func end(_ content: ActivityContent<Attributes.ContentState>?,
                  dismissalPolicy: ActivityUIDismissalPolicy = .default) async {
    if let content { set(content) }
    activityState = .ended
  }

  @available(iOS, introduced: 16.1, deprecated: 16.2, message: "Use end(_:dismissalPolicy:) instead.")
  public func end(using contentState: Attributes.ContentState? = nil,
                  dismissalPolicy: ActivityUIDismissalPolicy = .default) async {
    if let contentState { state = contentState }
    activityState = .ended
  }
}

/// How long a Live Activity stays on screen.
@available(iOS 18.0, *)
public enum ActivityStyle: Hashable, Sendable {
  case standard
  case transient
}
