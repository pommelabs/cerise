// AppIntents: app dependencies, intent modes and foreground continuation.
// See AppIntents.swift.
//
// Shapes follow Apple's public documentation (developer.apple.com/
// documentation/appintents: AppDependency, AppDependencyManager,
// IntentModes, IntentModes.Current, IntentModes.ForegroundMode,
// IntentSystemContext, AppIntent.systemContext, AppIntent.supportedModes,
// AppIntent.continueInForeground(_:alwaysConfirm:)). Bodies are cerise's
// own. cerise runs intents only in the app's own process, in the
// foreground.

import Foundation

/// Values that intents, queries and other app intents types use, which
/// the app registers with `AppDependencyManager`.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public final class AppDependencyManager: @unchecked Sendable {
  /// The manager the app's dependencies are registered with.
  public static let shared = AppDependencyManager()

  private let lock = NSLock()
  private var byKey: [AnyHashable: () -> Any] = [:]

  internal init() {}

  /// Registers a dependency, made when it is first used.
  public final func add<Dependency: Sendable>(key: AnyHashable? = nil,
                                              dependency: @autoclosure @escaping @Sendable () -> Dependency) {
    let key = key ?? AnyHashable(ObjectIdentifier(Dependency.self))
    var made: Dependency?
    lock.lock()
    byKey[key] = { [lock] in
      lock.lock(); defer { lock.unlock() }
      if let made { return made }
      let value = dependency()
      made = value
      return value
    }
    lock.unlock()
  }

  /// Registers a dependency that an async closure makes. cerise resolves
  /// dependencies synchronously, so this one can't be used.
  public final func add<Dependency: Sendable>(key: AnyHashable? = nil,
                                              dependency: @escaping @Sendable () async -> Dependency) {
    let key = key ?? AnyHashable(ObjectIdentifier(Dependency.self))
    lock.lock()
    byKey[key] = { fatalError("AppIntents: cerise can't resolve the async dependency \(Dependency.self)") }
    lock.unlock()
  }

  internal func resolve<Value>(_ type: Value.Type, key: AnyHashable?) -> Value {
    let key = key ?? AnyHashable(ObjectIdentifier(Value.self))
    lock.lock()
    let make = byKey[key]
    lock.unlock()
    guard let make, let value = make() as? Value else {
      fatalError("AppIntents: no dependency of type \(Value.self) was added to AppDependencyManager")
    }
    return value
  }
}

/// A value an intent gets from `AppDependencyManager`.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
@propertyWrapper
public struct AppDependency<Value>: @unchecked Sendable {
  internal let _key: AnyHashable?

  public init() { _key = nil }

  public init(key: AnyHashable) { _key = key }

  public var wrappedValue: Value {
    AppDependencyManager.shared.resolve(Value.self, key: _key)
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension _SupportsAppDependencies {
  public typealias Dependency = AppDependency
}

/// Whether an app intent runs in the foreground or the background.
@available(iOS 26.0, macOS 26.0, tvOS 26.0, watchOS 26.0, visionOS 26.0, *)
public struct IntentModes: OptionSet, Hashable, Sendable {
  public let rawValue: Int
  public init(rawValue: Int) { self.rawValue = rawValue }

  /// The action can run in the background.
  public static var background: IntentModes { IntentModes(rawValue: 1 << 0) }
  /// The action needs to run in the foreground.
  public static var foreground: IntentModes { .foreground(.immediate) }

  /// A foreground mode with the given behavior.
  public static func foreground(_ mode: IntentModes.ForegroundMode) -> IntentModes {
    IntentModes(rawValue: 1 << (1 + mode._id))
  }

  /// When an intent that runs in the foreground brings the app forward.
  public struct ForegroundMode: Hashable, Sendable {
    internal let _id: Int
    /// The app comes forward before the intent runs.
    public static var immediate: ForegroundMode { ForegroundMode(_id: 0) }
    /// The intent decides while it runs, with `continueInForeground`.
    public static var dynamic: ForegroundMode { ForegroundMode(_id: 1) }
    /// The app comes forward when the intent finishes.
    public static var deferred: ForegroundMode { ForegroundMode(_id: 2) }
  }

  /// How an intent is running now.
  public struct Current: Hashable, Sendable, CustomDebugStringConvertible {
    internal let _foreground: Bool
    /// The intent is running in the background.
    public static var background: Current { Current(_foreground: false) }
    /// The intent is running in the foreground.
    public static var foreground: Current { Current(_foreground: true) }
    /// Whether the intent can move to the foreground.
    public var canContinueInForeground: Bool { !_foreground }
    public var debugDescription: String { _foreground ? "foreground" : "background" }
  }
}

/// What the system tells an intent while it runs.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentSystemContext: Sendable {
  internal init() {}

  /// Whether the intent runs in the foreground or the background. In
  /// cerise, intents run in the app, in the foreground.
  @available(iOS 26.0, macOS 26.0, tvOS 26.0, watchOS 26.0, visionOS 26.0, *)
  public var currentMode: IntentModes.Current { .foreground }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension AppIntent {
  /// What the system tells the intent while it runs.
  public var systemContext: IntentSystemContext { IntentSystemContext() }

  /// The modes the intent can run in.
  @available(iOS 26.0, macOS 26.0, tvOS 26.0, watchOS 26.0, visionOS 26.0, *)
  public static var supportedModes: IntentModes { .background }

  /// Brings the app to the foreground before the intent goes on. cerise's
  /// intents already run in the foreground.
  @available(iOS 26.0, macOS 26.0, tvOS 26.0, watchOS 26.0, visionOS 26.0, *)
  public func continueInForeground(_ dialog: IntentDialog? = nil, alwaysConfirm: Bool = true) async throws {}
}
