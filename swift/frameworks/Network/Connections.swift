// Network: connections, listeners, browsers and their protocols.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/network). Bodies are cerise's own.
// cerise has no network stack behind these yet: a connection, listener or
// browser that starts moves to `.failed` with ENETDOWN (or, for a browser,
// finds nothing), so apps take their offline path. The protocol options,
// parameters, TXT records and framer bookkeeping are complete values. See
// swift/README.md.

import Foundation
import Dispatch
@_exported import Security
@_exported import dnssd

// MARK: - Errors

/// An error from the network stack: a POSIX error, a DNS-SD error or a TLS
/// status.
public enum NWError: Error, Equatable, CustomDebugStringConvertible, @unchecked Sendable {
  case posix(POSIXErrorCode)
  case dns(DNSServiceErrorType)
  case tls(OSStatus)

  public var debugDescription: String {
    switch self {
    case .posix(let code): return "POSIXErrorCode(rawValue: \(code.rawValue))"
    case .dns(let code): return "DNSServiceErrorType(\(code))"
    case .tls(let status): return "OSStatus(\(status))"
    }
  }

  public var errorCode: Int32 {
    switch self {
    case .posix(let code): return code.rawValue
    case .dns(let code): return code
    case .tls(let status): return status
    }
  }
}

// MARK: - Protocols

/// The base of the protocol families: TCP, UDP, IP, TLS and framers.
public class NWProtocol: @unchecked Sendable {
  internal init() {}
}

/// Identifies a protocol, such as TCP or a custom framer.
public class NWProtocolDefinition: Equatable, CustomDebugStringConvertible, @unchecked Sendable {
  public let name: String
  internal init(name: String) { self.name = name }
  public static func == (lhs: NWProtocolDefinition, rhs: NWProtocolDefinition) -> Bool {
    lhs === rhs || lhs.name == rhs.name
  }
  public var debugDescription: String { name }
}

/// A protocol's settings for one connection or listener.
public class NWProtocolOptions: @unchecked Sendable {
  internal let definition: NWProtocolDefinition
  internal init(definition: NWProtocolDefinition) { self.definition = definition }
}

/// What a protocol reports about a connection or a message.
public class NWProtocolMetadata: @unchecked Sendable {
  internal let definition: NWProtocolDefinition
  internal init(definition: NWProtocolDefinition) { self.definition = definition }
}

/// IP.
final public class NWProtocolIP: NWProtocol, @unchecked Sendable {
  public static let definition = NWProtocolDefinition(name: "ip")
  final public class Options: NWProtocolOptions, @unchecked Sendable {
    public enum Version: Sendable { case any, v4, v6 }
    public var version: Version = .any
    public var hopLimit: UInt8 = 0
    public var useMinimumMTU = false
    public var disableFragmentation = false
    public var shouldCalculateReceiveTime = false
    internal init() { super.init(definition: NWProtocolIP.definition) }
  }
  final public class Metadata: NWProtocolMetadata, @unchecked Sendable {
    public init() { super.init(definition: NWProtocolIP.definition) }
  }
}

/// TCP.
final public class NWProtocolTCP: NWProtocol, @unchecked Sendable {
  public static let definition = NWProtocolDefinition(name: "tcp")
  final public class Options: NWProtocolOptions, @unchecked Sendable {
    public var noDelay = false
    public var noPush = false
    public var noOptions = false
    public var enableKeepalive = false
    public var keepaliveCount = 0
    public var keepaliveIdle = 0
    public var keepaliveInterval = 0
    public var maximumSegmentSize = 0
    public var connectionTimeout = 0
    public var persistTimeout = 0
    public var connectionDropTime = 0
    public var retransmitFinDrop = false
    public var disableAckStretching = false
    public var enableFastOpen = false
    public var disableECN = false
    public init() { super.init(definition: NWProtocolTCP.definition) }
  }
  final public class Metadata: NWProtocolMetadata, @unchecked Sendable {
    public var availableReceiveBuffer: UInt32 { 0 }
    public var availableSendBuffer: UInt32 { 0 }
    internal init() { super.init(definition: NWProtocolTCP.definition) }
  }
}

/// UDP.
final public class NWProtocolUDP: NWProtocol, @unchecked Sendable {
  public static let definition = NWProtocolDefinition(name: "udp")
  final public class Options: NWProtocolOptions, @unchecked Sendable {
    public var preferNoChecksum = false
    public init() { super.init(definition: NWProtocolUDP.definition) }
  }
  final public class Metadata: NWProtocolMetadata, @unchecked Sendable {
    public init() { super.init(definition: NWProtocolUDP.definition) }
  }
}

/// TLS, configured with Security's sec_protocol_options.
final public class NWProtocolTLS: NWProtocol, @unchecked Sendable {
  public static let definition = NWProtocolDefinition(name: "tls")
  final public class Options: NWProtocolOptions, @unchecked Sendable {
    public let securityProtocolOptions: sec_protocol_options_t
    public init() {
      securityProtocolOptions = _SecProtocolOptions()
      super.init(definition: NWProtocolTLS.definition)
    }
  }
  final public class Metadata: NWProtocolMetadata, @unchecked Sendable {
    public let securityProtocolMetadata: sec_protocol_metadata_t
    internal init(_ metadata: sec_protocol_metadata_t) {
      securityProtocolMetadata = metadata
      super.init(definition: NWProtocolTLS.definition)
    }
  }
}

// The object behind a TLS options value. Security's sec_protocol_options
// functions take it; how it is made is not public API, so Network makes
// its own.
internal final class _SecProtocolOptions: NSObject, OS_sec_protocol_options {}

// MARK: - Framer

/// A protocol of the app's own, such as a message framing, run inside a
/// connection's protocol stack.
public protocol NWProtocolFramerImplementation: AnyObject {
  static var definition: NWProtocolFramer.Definition { get }
  static var label: String { get }
  init(framer: NWProtocolFramer.Instance)
  func start(framer: NWProtocolFramer.Instance) -> NWProtocolFramer.StartResult
  func handleInput(framer: NWProtocolFramer.Instance) -> Int
  func handleOutput(framer: NWProtocolFramer.Instance, message: NWProtocolFramer.Message,
                    messageLength: Int, isComplete: Bool)
  func wakeup(framer: NWProtocolFramer.Instance)
  func stop(framer: NWProtocolFramer.Instance) -> Bool
  func cleanup(framer: NWProtocolFramer.Instance)
}

final public class NWProtocolFramer: NWProtocol, @unchecked Sendable {
  public enum StartResult: Sendable { case ready, willMarkReady }

  final public class Definition: NWProtocolDefinition, @unchecked Sendable {
    internal let implementation: NWProtocolFramerImplementation.Type
    public init(implementation: NWProtocolFramerImplementation.Type) {
      self.implementation = implementation
      super.init(name: implementation.label)
    }
  }

  final public class Options: NWProtocolOptions, @unchecked Sendable {
    public init(definition: NWProtocolFramer.Definition) { super.init(definition: definition) }
  }

  /// A message passed between the framer and the connection.
  final public class Message: NWProtocolMetadata, @unchecked Sendable {
    private var values: [String: Any] = [:]
    public init(definition: NWProtocolFramer.Definition) { super.init(definition: definition) }
    public subscript(key: String) -> Any? {
      get { values[key] }
      set { values[key] = newValue }
    }
  }

  /// One running framer: what an implementation reads input from and
  /// writes output to.
  public final class Instance: @unchecked Sendable {
    public typealias ParseCompletion = (UnsafeMutableRawBufferPointer?, Bool) -> Int
    internal var input = Data()
    internal var output = Data()
    internal var pendingOutput = Data()
    internal var delivered: [(Data, Message, Bool)] = []
    internal var ready = false
    internal var failure: NWError?

    internal init() {}

    public var debugDescription: String { "framer" }

    public func parseInput(minimumIncompleteLength: Int, maximumLength: Int,
                           parse: ParseCompletion) -> Bool {
      guard input.count >= minimumIncompleteLength else { return false }
      let length = min(input.count, maximumLength)
      var chunk = input.prefix(length)
      let consumed = chunk.withUnsafeMutableBytes { parse($0, true) }
      input.removeFirst(min(max(consumed, 0), input.count))
      return true
    }

    public func deliverInput(data: Data, message: Message, isComplete: Bool) {
      delivered.append((data, message, isComplete))
    }

    public func deliverInputNoCopy(length: Int, message: Message, isComplete: Bool) -> Bool {
      guard input.count >= length else { return false }
      delivered.append((input.prefix(length), message, isComplete))
      input.removeFirst(length)
      return true
    }

    public func parseOutput(minimumIncompleteLength: Int, maximumLength: Int,
                            parse: ParseCompletion) -> Bool {
      guard pendingOutput.count >= minimumIncompleteLength else { return false }
      var chunk = pendingOutput.prefix(min(pendingOutput.count, maximumLength))
      let consumed = chunk.withUnsafeMutableBytes { parse($0, true) }
      pendingOutput.removeFirst(min(max(consumed, 0), pendingOutput.count))
      return true
    }

    public func writeOutput(data: Data) { output.append(data) }

    public func writeOutput<Output: DataProtocol>(data: Output) { output.append(contentsOf: data) }

    public func writeOutputNoCopy(length: Int) throws {
      guard pendingOutput.count >= length else { throw NWError.posix(.EINVAL) }
      output.append(pendingOutput.prefix(length))
      pendingOutput.removeFirst(length)
    }

    public func passThroughInput() {}
    public func passThroughOutput() {}
    public func markReady() { ready = true }
    public func markFailed(error: NWError?) { failure = error ?? .posix(.ECONNABORTED) }
    public func scheduleWakeup(wakeupTime: DispatchTime) {}
    public func async(execute block: @escaping () -> Void) { DispatchQueue.global().async(execute: block) }
    public func prependApplicationProtocol(options: NWProtocolOptions) throws {}
    public func showWakeupAsync() {}
  }
}

// MARK: - Parameters

/// How a connection or listener is set up: its protocol stack and the
/// paths it may use.
public final class NWParameters: CustomDebugStringConvertible, @unchecked Sendable {
  /// The protocols, from the application's down to IP.
  public final class ProtocolStack: @unchecked Sendable {
    public var applicationProtocols: [NWProtocolOptions]
    public var transportProtocol: NWProtocolOptions?
    public var internetProtocol: NWProtocolOptions?
    internal init(application: [NWProtocolOptions], transport: NWProtocolOptions?) {
      applicationProtocols = application
      transportProtocol = transport
      internetProtocol = NWProtocolIP.Options()
    }
  }

  public enum MultipathServiceType: Sendable { case disabled, handover, interactive, aggregate }
  public enum ServiceClass: Sendable {
    case bestEffort, background, interactiveVideo, interactiveVoice, responsiveData, signaling
  }
  public enum ExpiredDNSBehavior: Sendable { case systemDefault, allow, prohibit }

  public var defaultProtocolStack: ProtocolStack
  public var requiredInterfaceType: NWInterface.InterfaceType = .other
  public var requiredInterface: NWInterface?
  public var prohibitedInterfaceTypes: [NWInterface.InterfaceType]?
  public var prohibitedInterfaces: [NWInterface]?
  public var prohibitExpensivePaths = false
  public var prohibitConstrainedPaths = false
  public var preferNoProxies = false
  public var requiredLocalEndpoint: NWEndpoint?
  public var allowLocalEndpointReuse = false
  public var acceptLocalOnly = false
  public var includePeerToPeer = false
  public var allowFastOpen = false
  public var multipathServiceType: MultipathServiceType = .disabled
  public var serviceClass: ServiceClass = .bestEffort
  public var expiredDNSBehavior: ExpiredDNSBehavior = .systemDefault

  public init() {
    defaultProtocolStack = ProtocolStack(application: [], transport: nil)
  }

  public init(tls: NWProtocolTLS.Options?, tcp: NWProtocolTCP.Options = .init()) {
    defaultProtocolStack = ProtocolStack(application: tls.map { [$0] } ?? [], transport: tcp)
  }

  public init(dtls: NWProtocolTLS.Options?, udp: NWProtocolUDP.Options = .init()) {
    defaultProtocolStack = ProtocolStack(application: dtls.map { [$0] } ?? [], transport: udp)
  }

  public class var tcp: NWParameters { NWParameters(tls: nil) }
  public class var tls: NWParameters { NWParameters(tls: .init()) }
  public class var udp: NWParameters { NWParameters(dtls: nil) }
  public class var dtls: NWParameters { NWParameters(dtls: .init()) }

  public func copy() -> NWParameters {
    let c = NWParameters()
    c.defaultProtocolStack = ProtocolStack(application: defaultProtocolStack.applicationProtocols,
                                           transport: defaultProtocolStack.transportProtocol)
    c.requiredInterfaceType = requiredInterfaceType
    c.prohibitedInterfaceTypes = prohibitedInterfaceTypes
    c.requiredLocalEndpoint = requiredLocalEndpoint
    c.allowLocalEndpointReuse = allowLocalEndpointReuse
    c.acceptLocalOnly = acceptLocalOnly
    c.includePeerToPeer = includePeerToPeer
    c.preferNoProxies = preferNoProxies
    return c
  }

  public var debugDescription: String {
    let names = defaultProtocolStack.applicationProtocols.map { $0.definition.name }
      + [defaultProtocolStack.transportProtocol?.definition.name].compactMap { $0 }
    return names.joined(separator: ", ")
  }
}

// MARK: - TXT records

/// A Bonjour service's TXT record: key-value pairs.
public struct NWTXTRecord: Hashable, CustomDebugStringConvertible, Sendable {
  public enum Entry: Hashable, Sendable {
    case none
    case empty
    case string(String)
    case data(Data)
  }

  private var entries: [String: Entry] = [:]

  public init(_ dictionary: [String: String] = [:]) {
    for (key, value) in dictionary { entries[key] = .string(value) }
  }

  public init?(_ txtRecord: Data) {
    var i = txtRecord.startIndex
    while i < txtRecord.endIndex {
      let length = Int(txtRecord[i])
      i += 1
      guard txtRecord.distance(from: i, to: txtRecord.endIndex) >= length else { return nil }
      let item = txtRecord[i..<i + length]
      i += length
      if let eq = item.firstIndex(of: UInt8(ascii: "=")) {
        let key = String(decoding: item[..<eq], as: UTF8.self)
        let value = Data(item[(eq + 1)...])
        entries[key] = String(data: value, encoding: .utf8).map { .string($0) } ?? .data(value)
      } else if !item.isEmpty {
        entries[String(decoding: item, as: UTF8.self)] = .empty
      }
    }
  }

  public var data: Data {
    var out = Data()
    for key in entries.keys.sorted() {
      var item = Data(key.utf8)
      switch entries[key]! {
      case .string(let s): item.append(UInt8(ascii: "=")); item.append(contentsOf: s.utf8)
      case .data(let d): item.append(UInt8(ascii: "=")); item.append(d)
      case .empty, .none: break
      }
      out.append(UInt8(min(item.count, 255)))
      out.append(item.prefix(255))
    }
    return out
  }

  public var dictionary: [String: String] {
    entries.compactMapValues { if case .string(let s) = $0 { return s } else { return nil } }
  }

  public var count: Int { entries.count }
  public var isEmpty: Bool { entries.isEmpty }

  public subscript(key: String) -> String? {
    get { if case .string(let s)? = entries[key] { return s } else { return nil } }
    set { entries[key] = newValue.map { .string($0) } }
  }

  public func getEntry(for key: String) -> Entry? { entries[key] }

  @discardableResult
  public mutating func setEntry(_ entry: Entry, for key: String) -> Bool {
    entries[key] = entry
    return true
  }

  @discardableResult
  public mutating func removeEntry(key: String) -> Bool { entries.removeValue(forKey: key) != nil }

  public var debugDescription: String { "\(dictionary)" }
}

// MARK: - Connections

/// A two-way connection to an endpoint.
public final class NWConnection: CustomDebugStringConvertible, @unchecked Sendable {
  public enum State: Equatable, Sendable {
    case setup
    case waiting(NWError)
    case preparing
    case ready
    case failed(NWError)
    case cancelled
  }

  /// Which message, stream or datagram some data belongs to.
  public final class ContentContext: @unchecked Sendable {
    public let identifier: String
    public let expirationMilliseconds: UInt64
    public let relativePriority: Double
    public let isFinal: Bool
    public let antecedent: ContentContext?
    public var protocolMetadata: [NWProtocolMetadata]

    public init(identifier: String, expiration: UInt64 = 0, priority: Double = 0.5,
                isFinal: Bool = false, antecedent: ContentContext? = nil,
                metadata: [NWProtocolMetadata]? = []) {
      self.identifier = identifier
      self.expirationMilliseconds = expiration
      self.relativePriority = priority
      self.isFinal = isFinal
      self.antecedent = antecedent
      self.protocolMetadata = metadata ?? []
    }

    public func protocolMetadata(definition: NWProtocolDefinition) -> NWProtocolMetadata? {
      protocolMetadata.first { $0.definition == definition }
    }

    public static let defaultMessage = ContentContext(identifier: "defaultMessage")
    public static let finalMessage = ContentContext(identifier: "finalMessage", isFinal: true)
    public static let defaultStream = ContentContext(identifier: "defaultStream")
  }

  public enum SendCompletion: Sendable {
    case contentProcessed(@Sendable (NWError?) -> Void)
    case idempotent
  }

  private let lock = NSLock()
  private var _state: State = .setup
  private var _queue: DispatchQueue?

  public let endpoint: NWEndpoint
  public let parameters: NWParameters

  public var state: State { lock.withLock { _state } }
  public var queue: DispatchQueue? { lock.withLock { _queue } }
  public var currentPath: NWPath? { nil }
  public var maximumDatagramSize: Int { 0 }

  @preconcurrency public var stateUpdateHandler: (@Sendable (_ state: State) -> Void)?
  @preconcurrency public var pathUpdateHandler: (@Sendable (_ newPath: NWPath) -> Void)?
  @preconcurrency public var viabilityUpdateHandler: (@Sendable (_ isViable: Bool) -> Void)?
  @preconcurrency public var betterPathUpdateHandler: (@Sendable (_ betterPathAvailable: Bool) -> Void)?

  public init(to endpoint: NWEndpoint, using parameters: NWParameters) {
    self.endpoint = endpoint
    self.parameters = parameters
  }

  public convenience init(host: NWEndpoint.Host, port: NWEndpoint.Port, using parameters: NWParameters) {
    self.init(to: .hostPort(host: host, port: port), using: parameters)
  }

  private func move(to state: State) {
    let queue: DispatchQueue? = lock.withLock {
      _state = state
      return _queue
    }
    queue?.async { self.stateUpdateHandler?(state) }
  }

  public func start(queue: DispatchQueue) {
    lock.withLock { _queue = queue }
    move(to: .preparing)
    move(to: .failed(.posix(.ENETDOWN)))
  }

  public func restart() { if let queue { start(queue: queue) } }

  public func cancel() {
    if case .cancelled = state { return }
    move(to: .cancelled)
  }

  public func forceCancel() { cancel() }
  public func cancelCurrentEndpoint() {}

  public func send(content: Data?, contentContext: ContentContext = .defaultMessage,
                   isComplete: Bool = true, completion: SendCompletion) {
    if case .contentProcessed(let done) = completion {
      (queue ?? .global()).async { done(.posix(.ENOTCONN)) }
    }
  }

  public func batch(_ block: () -> Void) { block() }

  public func receive(minimumIncompleteLength: Int, maximumLength: Int,
                      completion: @escaping @Sendable (_ content: Data?, _ contentContext: ContentContext?,
                                                       _ isComplete: Bool, _ error: NWError?) -> Void) {
    (queue ?? .global()).async { completion(nil, nil, true, .posix(.ENOTCONN)) }
  }

  public func receiveMessage(completion: @escaping @Sendable (_ completeContent: Data?,
                                                              _ contentContext: ContentContext?,
                                                              _ isComplete: Bool, _ error: NWError?) -> Void) {
    (queue ?? .global()).async { completion(nil, nil, true, .posix(.ENOTCONN)) }
  }

  public func metadata(definition: NWProtocolDefinition) -> NWProtocolMetadata? { nil }

  public var debugDescription: String { "[\(endpoint.debugDescription) \(parameters.debugDescription)]" }
}

// MARK: - Listeners

/// Accepts incoming connections, and can advertise them over Bonjour.
public final class NWListener: CustomDebugStringConvertible, @unchecked Sendable {
  public enum State: Equatable, Sendable {
    case setup
    case waiting(NWError)
    case ready
    case failed(NWError)
    case cancelled
  }

  /// A Bonjour service to advertise.
  public struct Service: Equatable, CustomDebugStringConvertible, Sendable {
    public let name: String?
    public let type: String
    public let domain: String?
    public let txtRecord: Data?
    public let noAutoRename: Bool

    public init(name: String? = nil, type: String, domain: String? = nil, txtRecord: Data? = nil) {
      self.name = name
      self.type = type
      self.domain = domain
      self.txtRecord = txtRecord
      self.noAutoRename = false
    }

    public init(name: String? = nil, type: String, domain: String? = nil, txtRecord: NWTXTRecord,
                noAutoRename: Bool = false) {
      self.name = name
      self.type = type
      self.domain = domain
      self.txtRecord = txtRecord.data
      self.noAutoRename = noAutoRename
    }

    public var debugDescription: String { "\(name ?? "").\(type)\(domain ?? "")" }
  }

  public enum ServiceRegistrationChange: Sendable {
    case add(NWEndpoint)
    case remove(NWEndpoint)
  }

  private let lock = NSLock()
  private var _state: State = .setup
  private var _queue: DispatchQueue?

  public let parameters: NWParameters
  public var service: Service?
  public private(set) var port: NWEndpoint.Port?
  public var newConnectionLimit: Int = .max
  public var state: State { lock.withLock { _state } }
  public var queue: DispatchQueue? { lock.withLock { _queue } }

  @preconcurrency public var stateUpdateHandler: (@Sendable (_ newState: State) -> Void)?
  @preconcurrency public var newConnectionHandler: (@Sendable (_ connection: NWConnection) -> Void)?
  @preconcurrency public var serviceRegistrationUpdateHandler: (@Sendable (_ change: ServiceRegistrationChange) -> Void)?
  @preconcurrency public var newConnectionLimitStateChanged: (@Sendable (_ limitReached: Bool) -> Void)?

  public init(using parameters: NWParameters, on port: NWEndpoint.Port = .any) throws {
    self.parameters = parameters
    self.port = port == .any ? nil : port
  }

  public convenience init(service: Service, using parameters: NWParameters) throws {
    try self.init(using: parameters)
    self.service = service
  }

  private func move(to state: State) {
    let queue: DispatchQueue? = lock.withLock {
      _state = state
      return _queue
    }
    queue?.async { self.stateUpdateHandler?(state) }
  }

  public func start(queue: DispatchQueue) {
    lock.withLock { _queue = queue }
    move(to: .failed(.posix(.ENETDOWN)))
  }

  public func cancel() {
    if case .cancelled = state { return }
    move(to: .cancelled)
  }

  public var debugDescription: String { "listener \(port?.debugDescription ?? "any")" }
}

// MARK: - Browsers

/// Finds Bonjour services.
public final class NWBrowser: CustomDebugStringConvertible, @unchecked Sendable {
  public enum Descriptor: Hashable, Sendable {
    case bonjour(type: String, domain: String?)
    case bonjourWithTXTRecord(type: String, domain: String?)
  }

  public enum State: Equatable, Sendable {
    case setup
    case ready
    case failed(NWError)
    case cancelled
    case waiting(NWError)
  }

  /// A service the browser found.
  public struct Result: Hashable, CustomDebugStringConvertible, Sendable {
    public enum Metadata: Hashable, Sendable {
      case bonjour(NWTXTRecord)
      case none
    }

    public enum Change: Hashable, Sendable {
      public struct Flags: OptionSet, Hashable, Sendable {
        public let rawValue: UInt32
        public init(rawValue: UInt32) { self.rawValue = rawValue }
        public static let identical = Flags(rawValue: 1 << 0)
        public static let interfaceAdded = Flags(rawValue: 1 << 1)
        public static let interfaceRemoved = Flags(rawValue: 1 << 2)
        public static let metadataChanged = Flags(rawValue: 1 << 3)
      }
      case identical
      case added(Result)
      case removed(Result)
      case changed(old: Result, new: Result, flags: Flags)
    }

    public let endpoint: NWEndpoint
    public let metadata: Metadata
    public let interfaces: [NWInterface]

    public var debugDescription: String { endpoint.debugDescription }
  }

  private let lock = NSLock()
  private var _state: State = .setup
  private var _queue: DispatchQueue?

  public let descriptor: Descriptor
  public let parameters: NWParameters
  public var browseResults: Set<Result> { [] }
  public var state: State { lock.withLock { _state } }
  public var queue: DispatchQueue? { lock.withLock { _queue } }

  @preconcurrency public var stateUpdateHandler: (@Sendable (_ newState: State) -> Void)?
  @preconcurrency public var browseResultsChangedHandler: (@Sendable (_ newResults: Set<Result>, _ changes: Set<Result.Change>) -> Void)?

  public init(for descriptor: Descriptor, using parameters: NWParameters) {
    self.descriptor = descriptor
    self.parameters = parameters
  }

  private func move(to state: State) {
    let queue: DispatchQueue? = lock.withLock {
      _state = state
      return _queue
    }
    queue?.async { self.stateUpdateHandler?(state) }
  }

  public func start(queue: DispatchQueue) {
    lock.withLock { _queue = queue }
    move(to: .ready)
  }

  public func cancel() {
    if case .cancelled = state { return }
    move(to: .cancelled)
  }

  public var debugDescription: String { "browser \(descriptor)" }
}
