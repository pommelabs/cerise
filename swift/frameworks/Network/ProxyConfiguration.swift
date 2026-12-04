// Network: protocol options and proxy configurations (iOS 17), and the
// URLSessionConfiguration property that takes them.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/network/proxyconfiguration). Only what
// apps build against is here: cerise's URL loading doesn't route through
// the proxies yet, so a configuration is stored and returned as it is.

import Foundation
import ObjectiveC
import WebKit

/// Options for a protocol in a connection's protocol stack.
public class NWProtocolOptions: @unchecked Sendable {
  internal init() {}
}

/// A network protocol.
public class NWProtocol: @unchecked Sendable {
  internal init() {}
}

/// The TLS protocol.
final public class NWProtocolTLS: NWProtocol {
  /// Options that configure TLS for a connection.
  final public class Options: NWProtocolOptions {
    public override init() {}
  }
}

/// The TCP protocol.
final public class NWProtocolTCP: NWProtocol {
  /// Options that configure TCP for a connection.
  final public class Options: NWProtocolOptions {
    public override init() {}
    public var noDelay = false
    public var connectionTimeout = 0
    public var enableKeepalive = false
  }
}

/// A proxy that a connection or URL session routes its traffic through.
@available(iOS 17.0, *)
public struct ProxyConfiguration: @unchecked Sendable {
  /// A relay server that a connection reaches over HTTP/3 or HTTP/2.
  public struct RelayHop: @unchecked Sendable {
    public var http3RelayEndpoint: NWEndpoint?
    public var http2RelayEndpoint: NWEndpoint?
    public var tlsOptions: NWProtocolTLS.Options
    public var additionalHTTPHeaderFields: [String: String]

    public init(http3RelayEndpoint: NWEndpoint? = nil,
                http2RelayEndpoint: NWEndpoint? = nil,
                tlsOptions: NWProtocolTLS.Options = .init(),
                additionalHTTPHeaderFields: [String: String] = [:]) {
      self.http3RelayEndpoint = http3RelayEndpoint
      self.http2RelayEndpoint = http2RelayEndpoint
      self.tlsOptions = tlsOptions
      self.additionalHTTPHeaderFields = additionalHTTPHeaderFields
    }
  }

  internal enum Kind {
    case relay([RelayHop])
    case obliviousHTTP(RelayHop, path: String, keyConfig: Data)
    case httpCONNECT(NWEndpoint, NWProtocolTLS.Options?)
    case socksv5(NWEndpoint)
  }

  internal let kind: Kind
  internal var credential: (username: String, password: String)?

  /// Whether a connection may go direct when the proxy can't be reached.
  public var allowFailover = false
  /// The domains that use the proxy; empty means every domain.
  public var matchDomains: [String] = []
  /// The domains that don't use the proxy.
  public var excludedDomains: [String] = []

  /// A configuration that chains relays, the first hop first.
  public init(relayHops: [RelayHop]) {
    kind = .relay(relayHops)
  }

  /// A configuration that sends requests through an Oblivious HTTP relay.
  public init(obliviousHTTPRelay: RelayHop, relayResourcePath: String, gatewayKeyConfig: Data,
              matchDomains: [String] = []) {
    kind = .obliviousHTTP(obliviousHTTPRelay, path: relayResourcePath, keyConfig: gatewayKeyConfig)
    self.matchDomains = matchDomains
  }

  /// A configuration that uses an HTTP CONNECT proxy.
  public init(httpCONNECTProxy: NWEndpoint, tlsOptions: NWProtocolTLS.Options? = nil) {
    kind = .httpCONNECT(httpCONNECTProxy, tlsOptions)
  }

  /// A configuration that uses a SOCKS version 5 proxy.
  public init(socksv5Proxy: NWEndpoint) {
    kind = .socksv5(socksv5Proxy)
  }

  /// Sets the user name and password that authenticate with the proxy.
  public mutating func applyCredential(username: String, password: String) {
    credential = (username, password)
  }
}

private final class _ProxyConfigurationsBox {
  let value: Any
  init(_ value: Any) { self.value = value }
}

private nonisolated(unsafe) var _proxyConfigurationsKey: UInt8 = 0

extension URLSessionConfiguration {
  /// The proxies that tasks in sessions made with this configuration use.
  @available(iOS 17.0, *)
  public var proxyConfigurations: [ProxyConfiguration] {
    get {
      let box = objc_getAssociatedObject(self, &_proxyConfigurationsKey) as? _ProxyConfigurationsBox
      return box?.value as? [ProxyConfiguration] ?? []
    }
    set {
      objc_setAssociatedObject(self, &_proxyConfigurationsKey, _ProxyConfigurationsBox(newValue),
                               .OBJC_ASSOCIATION_RETAIN_NONATOMIC)
    }
  }
}

// On iOS, WebKit's overlay adds this; cerise's Network adds it, after the
// WebKit overlay, so that WebKit's overlay doesn't depend on Network.
private nonisolated(unsafe) var _dataStoreProxyConfigurationsKey: UInt8 = 0

extension WKWebsiteDataStore {
  /// The proxies that web views using this data store load through.
  @available(iOS 17.0, *)
  public var proxyConfigurations: [ProxyConfiguration] {
    get {
      let box = objc_getAssociatedObject(self, &_dataStoreProxyConfigurationsKey) as? _ProxyConfigurationsBox
      return box?.value as? [ProxyConfiguration] ?? []
    }
    set {
      objc_setAssociatedObject(self, &_dataStoreProxyConfigurationsKey, _ProxyConfigurationsBox(newValue),
                               .OBJC_ASSOCIATION_RETAIN_NONATOMIC)
    }
  }
}
