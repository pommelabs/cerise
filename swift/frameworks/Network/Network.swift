// Network: path monitoring and endpoints.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/network). Only part of the framework is
// here: NWPathMonitor, NWPath, NWInterface and NWEndpoint. Bodies are
// cerise's own. The monitor doesn't read the host's network state yet: it
// reports one satisfied path with no interfaces and no gateways, once, when
// it starts. See swift/README.md.

import Foundation
import Dispatch

/// A network interface, such as Wi-Fi or Ethernet.
public struct NWInterface: Hashable, CustomDebugStringConvertible, Sendable {
  /// The kinds of network interface.
  public enum InterfaceType: Hashable, Sendable {
    case other
    case wifi
    case cellular
    case wiredEthernet
    case loopback
  }

  /// The interface's type.
  public let type: InterfaceType
  /// The interface's name, such as en0.
  public let name: String
  /// The interface's system index.
  public let index: Int

  public var debugDescription: String { name }
}

/// A local or remote endpoint of a network connection.
public enum NWEndpoint: Hashable, CustomDebugStringConvertible, Sendable {
  /// A host name or address.
  public enum Host: Hashable, CustomDebugStringConvertible, Sendable,
    ExpressibleByStringLiteral {
    case name(String, NWInterface?)
    case ipv4(String)
    case ipv6(String)

    public init(_ string: String) {
      if string.contains(":") {
        self = .ipv6(string)
      } else if string.split(separator: ".").count == 4,
                string.split(separator: ".").allSatisfy({ UInt8($0) != nil }) {
        self = .ipv4(string)
      } else {
        self = .name(string, nil)
      }
    }

    public init(stringLiteral value: String) { self.init(value) }

    public var debugDescription: String {
      switch self {
      case .name(let name, _): return name
      case .ipv4(let address), .ipv6(let address): return address
      }
    }
  }

  /// A port number.
  public struct Port: Hashable, CustomDebugStringConvertible, RawRepresentable, Sendable,
    ExpressibleByIntegerLiteral {
    public let rawValue: UInt16
    public init?(rawValue: UInt16) { self.rawValue = rawValue }
    public init(integerLiteral value: UInt16) { rawValue = value }
    public init?(_ string: String) {
      guard let value = UInt16(string) else { return nil }
      rawValue = value
    }
    public static let any: Port = 0
    public static let http: Port = 80
    public static let https: Port = 443
    public var debugDescription: String { String(rawValue) }
  }

  case hostPort(host: Host, port: Port)
  case service(name: String, type: String, domain: String, interface: NWInterface?)
  case unix(path: String)
  case url(URL)

  public var interface: NWInterface? {
    switch self {
    case .hostPort(host: .name(_, let interface), port: _): return interface
    case .service(_, _, _, let interface): return interface
    default: return nil
    }
  }

  public var debugDescription: String {
    switch self {
    case .hostPort(let host, let port): return "\(host.debugDescription):\(port.debugDescription)"
    case .service(let name, let type, let domain, _): return "\(name).\(type)\(domain)"
    case .unix(let path): return path
    case .url(let url): return url.absoluteString
    }
  }
}

/// The state of the network that a monitor or connection can use.
public struct NWPath: Equatable, CustomDebugStringConvertible, Sendable {
  /// Whether the path can be used.
  public enum Status: Equatable, Sendable {
    case satisfied
    case unsatisfied
    case requiresConnection
  }

  /// Why a path is unsatisfied.
  public enum UnsatisfiedReason: Equatable, Sendable {
    case notAvailable
    case cellularDenied
    case wifiDenied
    case localNetworkDenied
    case vpnInactive
  }

  public let status: Status
  public let unsatisfiedReason: UnsatisfiedReason
  public let availableInterfaces: [NWInterface]
  public let isExpensive: Bool
  public let isConstrained: Bool
  public let supportsIPv4: Bool
  public let supportsIPv6: Bool
  public let supportsDNS: Bool
  /// The gateways that the path's interfaces use.
  public let gateways: [NWEndpoint]
  public let localEndpoint: NWEndpoint?
  public let remoteEndpoint: NWEndpoint?

  internal init(status: Status, availableInterfaces: [NWInterface], gateways: [NWEndpoint]) {
    self.status = status
    self.unsatisfiedReason = .notAvailable
    self.availableInterfaces = availableInterfaces
    self.isExpensive = false
    self.isConstrained = false
    self.supportsIPv4 = status == .satisfied
    self.supportsIPv6 = false
    self.supportsDNS = status == .satisfied
    self.gateways = gateways
    self.localEndpoint = nil
    self.remoteEndpoint = nil
  }

  /// Whether the path uses an interface of this type.
  public func usesInterfaceType(_ type: NWInterface.InterfaceType) -> Bool {
    availableInterfaces.contains { $0.type == type }
  }

  public var debugDescription: String { "\(status)" }
}

/// An object that watches network changes and reports the current path.
public final class NWPathMonitor: @unchecked Sendable {
  private let lock = NSLock()
  private var _queue: DispatchQueue?
  private var _handler: (@Sendable (NWPath) -> Void)?
  private var _cancelled = false

  /// The interface type that the monitor is limited to, if any.
  public let requiredInterfaceType: NWInterface.InterfaceType?
  /// Interface types that the monitor leaves out.
  public let prohibitedInterfaceTypes: [NWInterface.InterfaceType]?

  public init() {
    requiredInterfaceType = nil
    prohibitedInterfaceTypes = nil
  }

  public init(requiredInterfaceType: NWInterface.InterfaceType) {
    self.requiredInterfaceType = requiredInterfaceType
    prohibitedInterfaceTypes = nil
  }

  public init(prohibitedInterfaceTypes: [NWInterface.InterfaceType]) {
    requiredInterfaceType = nil
    self.prohibitedInterfaceTypes = prohibitedInterfaceTypes
  }

  /// The most recent path.
  public var currentPath: NWPath {
    NWPath(status: .satisfied, availableInterfaces: [], gateways: [])
  }

  /// Called on the monitor's queue with each new path.
  // @preconcurrency, as Apple declares it: the symbol keeps the mangling the
  // property had before Sendable.
  @preconcurrency public var pathUpdateHandler: (@Sendable (_ newPath: NWPath) -> Void)? {
    get { lock.withLock { _handler } }
    set { lock.withLock { _handler = newValue } }
  }

  /// The queue the monitor was started on, or nil before it starts.
  public var queue: DispatchQueue? { lock.withLock { _queue } }

  /// Starts monitoring and delivers updates on `queue`.
  public func start(queue: DispatchQueue) {
    lock.withLock { _queue = queue }
    let path = currentPath
    queue.async { [weak self] in
      guard let self, !self.lock.withLock({ self._cancelled }) else { return }
      self.pathUpdateHandler?(path)
    }
  }

  /// Stops monitoring.
  public func cancel() {
    lock.withLock { _cancelled = true }
  }
}
