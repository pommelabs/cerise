// ExtensionFoundation: app extensions that a host app defines, discovers
// and launches in their own process.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/extensionfoundation: AppExtension,
// AppExtensionConfiguration, ConnectionHandler, AppExtensionPoint and its
// Definition and Bind builders, Monitor, AppExtensionIdentity and
// AppExtensionProcess). Bodies are cerise's own. cerise runs one app and
// installs no extensions, so a monitor finds none and launching a process
// throws, the path apps take when no extension is installed or approved.

import Foundation

/// Configures the XPC connection an app extension accepts from its host.
@available(iOS 16.0, *)
public protocol AppExtensionConfiguration {
  /// Decides whether to accept a connection from the host app.
  func accept(connection: NSXPCConnection) -> Bool
}

/// A configuration whose closure handles each incoming XPC connection.
@available(iOS 16.0, *)
public struct ConnectionHandler: AppExtensionConfiguration {
  private let onConnection: (NSXPCConnection) -> Bool

  public init(onConnection: @escaping (NSXPCConnection) -> Bool) {
    self.onConnection = onConnection
  }

  public func accept(connection: NSXPCConnection) -> Bool { onConnection(connection) }
}

/// An app extension's entry point: its configuration, created when the
/// system launches it.
@available(iOS 16.0, *)
public protocol AppExtension {
  associatedtype Configuration: AppExtensionConfiguration
  var configuration: Configuration { get }
  init()
}

@available(iOS 16.0, *)
extension AppExtension {
  /// Runs the extension: makes it, then serves its connections until the
  /// process exits.
  public static func main() throws {
    let instance = Self()
    _ = instance.configuration
    dispatchMain()
  }
}

/// An app extension on the system.
@available(iOS 26.0, *)
public struct AppExtensionIdentity: Hashable, Identifiable, Sendable {
  public let bundleIdentifier: String
  public let extensionPointIdentifier: String
  public let localizedName: String
  public var id: String { bundleIdentifier }
}

/// One of a host app's extension points, or the one an extension binds to.
@available(iOS 26.0, *)
public struct AppExtensionPoint: Hashable, Identifiable, Sendable {
  public let id: String

  internal init(id: String) { self.id = id }

  /// Finds the extension point with this identifier.
  public init(identifier: StaticString) throws {
    id = "\(identifier)"
  }

  /// Marks a type as an extension point attribute.
  public protocol Attribute {}

  /// The extension point's name.
  public struct Name: Attribute, Sendable {
    public let name: String
    public init(_ name: String) { self.name = name }
  }

  /// Whether the extension point shows UI from its extensions.
  public struct UserInterface: Attribute, Sendable {
    public let value: Bool
    public init(_ value: Bool) { self.value = value }
  }

  /// Whether the extension point runs its extensions with extra security.
  public struct EnhancedSecurity: Attribute, Sendable {
    public let value: Bool
    public init(_ value: Bool) { self.value = value }
  }

  /// Which extensions may use the extension point.
  public struct Scope: Attribute, Sendable {
    public enum Restriction: Sendable { case none, application }
    public let restriction: Restriction
    public init(restriction: Restriction) { self.restriction = restriction }
  }

  /// Declares a host app's extension point from its name and attributes.
  @resultBuilder
  public struct Definition {
    public static func buildBlock<each T>(_ name: Name, _ attributes: repeat each T) -> AppExtensionPoint {
      AppExtensionPoint(id: name.name)
    }
  }

  /// An extension point of a host app that an extension supports.
  public struct Identifier: Hashable, Sendable {
    public let host: String?
    public let name: String
    public init(name: String) {
      host = nil
      self.name = name
    }
    public init(host: String, name: String) {
      self.host = host
      self.name = name
    }
  }

  /// Binds an app extension to the extension point it names.
  @resultBuilder
  public struct Bind {
    public static func buildBlock(_ identifier: Identifier) -> AppExtensionPoint {
      AppExtensionPoint(id: identifier.host.map { "\($0).\(identifier.name)" } ?? identifier.name)
    }
  }

  /// Errors from a monitor.
  public enum Error: Swift.Error, Sendable {
    case unknown
    case invalidExtensionPoint
  }

  /// Finds the available extensions for a host app's extension points.
  public final class Monitor: @unchecked Sendable {
    /// The available, disabled and unapproved extensions.
    public struct State: Sendable {
      public var identities: [AppExtensionIdentity]
      public var disabledCount: Int
      public var unapprovedCount: Int
    }

    private let lock = NSLock()
    private var points: [AppExtensionPoint] = []

    public init() {}

    public convenience init(appExtensionPoint: AppExtensionPoint) async throws {
      self.init()
      try await addAppExtensionPoint(appExtensionPoint)
    }

    public func addAppExtensionPoint(_ point: AppExtensionPoint) async throws {
      lock.withLock { points.append(point) }
    }

    public func removeAppExtensionPoint(_ point: AppExtensionPoint) async throws {
      lock.withLock { points.removeAll { $0 == point } }
    }

    /// cerise installs no extensions, so there are none.
    public var identities: [AppExtensionIdentity] { [] }

    public var state: State { State(identities: [], disabledCount: 0, unapprovedCount: 0) }
  }
}

@available(iOS 26.0, *)
extension AppExtension {
  public typealias Bind = AppExtensionPoint.Bind
  public typealias Identifier = AppExtensionPoint.Identifier
}

/// A running app extension the host app launched.
@available(iOS 26.0, *)
public struct AppExtensionProcess: Sendable {
  /// Which extension to launch, and what to do if its process exits.
  public struct Configuration: Sendable {
    public let appExtensionIdentity: AppExtensionIdentity
    public let onInterruption: @Sendable () -> Void

    public init(appExtensionIdentity: AppExtensionIdentity,
                onInterruption: @escaping @Sendable () -> Void = {}) {
      self.appExtensionIdentity = appExtensionIdentity
      self.onInterruption = onInterruption
    }
  }

  private init() {}

  /// Launches the extension. cerise can't start another process for one,
  /// so this throws.
  public init(configuration: Configuration) throws {
    throw NSError(domain: NSPOSIXErrorDomain, code: Int(ENOTSUP))
  }

  public init(configuration: Configuration) async throws {
    throw NSError(domain: NSPOSIXErrorDomain, code: Int(ENOTSUP))
  }

  public func makeXPCConnection() throws -> NSXPCConnection {
    throw NSError(domain: NSPOSIXErrorDomain, code: Int(ENOTSUP))
  }

  public func invalidate() {}
}
