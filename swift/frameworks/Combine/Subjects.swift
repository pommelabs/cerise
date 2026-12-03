// Subjects, and the type-erased and simple publishers.
//
// Written for cerise from Apple's public documentation. See Core.swift.

/// A publisher that exposes a method for outside callers to publish
/// elements.
public protocol Subject<Output, Failure>: AnyObject, Publisher {
  /// Sends a value to the subscriber.
  func send(_ value: Self.Output)
  /// Sends a completion signal to the subscriber.
  func send(completion: Subscribers.Completion<Self.Failure>)
  /// Sends a subscription to the subscriber.
  func send(subscription: Subscription)
}

extension Subject where Self.Output == () {
  /// Sends a void value to the subscriber.
  public func send() {
    send(())
  }
}

/// One subscriber's connection to a subject: it delivers values while the
/// subscriber has demand.
internal final class _SubjectConduit<Output, Failure: Error>: Subscription {
  private let lock = _Lock()
  private var downstream: AnySubscriber<Output, Failure>?
  private var demand: Subscribers.Demand = .none
  private let onCancel: (_SubjectConduit) -> Void

  internal init(_ downstream: AnySubscriber<Output, Failure>,
                onCancel: @escaping (_SubjectConduit) -> Void) {
    self.downstream = downstream
    self.onCancel = onCancel
  }

  internal func request(_ d: Subscribers.Demand) {
    lock.withLock { demand += d }
  }

  internal func cancel() {
    let had = lock.withLock { () -> Bool in
      let h = downstream != nil
      downstream = nil
      return h
    }
    if had { onCancel(self) }
  }

  /// Delivers a value if there is demand.
  internal func offer(_ value: Output) {
    let target: AnySubscriber<Output, Failure>? = lock.withLock {
      guard let d = downstream, demand > 0 else { return nil }
      demand -= 1
      return d
    }
    guard let target = target else { return }
    let more = target.receive(value)
    if more > 0 { lock.withLock { demand += more } }
  }

  internal func finish(_ completion: Subscribers.Completion<Failure>) {
    let target: AnySubscriber<Output, Failure>? = lock.withLock {
      let d = downstream
      downstream = nil
      return d
    }
    target?.receive(completion: completion)
  }

  internal func forward(subscription: Subscription) {
    let target = lock.withLock { downstream }
    target?.receive(subscription: subscription)
  }
}

/// A shared base for the two subjects: the subscriber list and completion.
internal final class _SubjectCore<Output, Failure: Error> {
  internal let lock = _Lock()
  private var conduits: [ObjectIdentifier: _SubjectConduit<Output, Failure>] = [:]
  private var upstreams: [Subscription] = []
  internal private(set) var completion: Subscribers.Completion<Failure>?

  internal init() {}

  internal func attach(_ subscriber: AnySubscriber<Output, Failure>,
                       current: Output?) {
    if let done = lock.withLock({ completion }) {
      subscriber.receive(subscription: _EmptySubscription())
      subscriber.receive(completion: done)
      return
    }
    let conduit = _SubjectConduit<Output, Failure>(subscriber) { [weak self] c in
      self?.lock.withLock { _ = self?.conduits.removeValue(forKey: ObjectIdentifier(c)) }
    }
    lock.withLock { conduits[ObjectIdentifier(conduit)] = conduit }
    subscriber.receive(subscription: conduit)
    if let current = current { conduit.offer(current) }
  }

  internal func send(_ value: Output) {
    let targets = lock.withLock { completion == nil ? Array(conduits.values) : [] }
    for t in targets { t.offer(value) }
  }

  internal func send(completion c: Subscribers.Completion<Failure>) {
    let targets: [_SubjectConduit<Output, Failure>] = lock.withLock {
      guard completion == nil else { return [] }
      completion = c
      let t = Array(conduits.values)
      conduits = [:]
      return t
    }
    for t in targets { t.finish(c) }
  }

  internal func send(subscription: Subscription) {
    let targets = lock.withLock { () -> [_SubjectConduit<Output, Failure>] in
      upstreams.append(subscription)
      return Array(conduits.values)
    }
    subscription.request(.unlimited)
    for t in targets { t.forward(subscription: subscription) }
  }
}

/// A subscription that does nothing, for publishers that complete at once.
internal struct _EmptySubscription: Subscription {
  internal let combineIdentifier = CombineIdentifier()
  internal func request(_ demand: Subscribers.Demand) {}
  internal func cancel() {}
}

/// A subject that broadcasts elements to downstream subscribers.
final public class PassthroughSubject<Output, Failure: Error>: Subject {
  private let core = _SubjectCore<Output, Failure>()

  public init() {}

  final public func send(subscription: Subscription) {
    core.send(subscription: subscription)
  }

  final public func receive<S: Subscriber>(subscriber: S)
    where Output == S.Input, Failure == S.Failure {
    core.attach(AnySubscriber(subscriber), current: nil)
  }

  final public func send(_ input: Output) {
    core.send(input)
  }

  final public func send(completion: Subscribers.Completion<Failure>) {
    core.send(completion: completion)
  }
}

/// A subject that wraps a single value and publishes a new element whenever
/// the value changes.
final public class CurrentValueSubject<Output, Failure: Error>: Subject {
  private let core = _SubjectCore<Output, Failure>()
  private var current: Output

  /// The value wrapped by this subject, published as a new element whenever
  /// it changes.
  final public var value: Output {
    get { return core.lock.withLock { current } }
    set { send(newValue) }
  }

  /// Creates a current value subject with the given initial value.
  public init(_ value: Output) {
    current = value
  }

  final public func send(subscription: Subscription) {
    core.send(subscription: subscription)
  }

  final public func receive<S: Subscriber>(subscriber: S)
    where Output == S.Input, Failure == S.Failure {
    core.attach(AnySubscriber(subscriber), current: core.lock.withLock { current })
  }

  final public func send(_ input: Output) {
    core.lock.withLock { current = input }
    core.send(input)
  }

  final public func send(completion: Subscribers.Completion<Failure>) {
    core.send(completion: completion)
  }
}

/// A type-erasing subscriber.
@frozen public struct AnySubscriber<Input, Failure: Error>: Subscriber,
  CustomStringConvertible, CustomReflectable, CustomPlaygroundDisplayConvertible {
  @usableFromInline internal let box: _AnySubscriberBox<Input, Failure>
  @usableFromInline internal let descriptionThunk: () -> String
  @usableFromInline internal let customMirrorThunk: () -> Mirror
  @usableFromInline internal let playgroundDescriptionThunk: () -> Any

  public let combineIdentifier: CombineIdentifier

  public var description: String { return descriptionThunk() }
  public var customMirror: Mirror { return customMirrorThunk() }
  public var playgroundDescription: Any { return playgroundDescriptionThunk() }

  /// Creates a type-erasing subscriber to wrap an existing subscriber.
  public init<S: Subscriber>(_ s: S) where Input == S.Input, Failure == S.Failure {
    if let erased = s as? AnySubscriber<Input, Failure> {
      self = erased
      return
    }
    box = _AnySubscriberBox(receiveSubscription: s.receive(subscription:),
                            receiveValue: s.receive(_:),
                            receiveCompletion: s.receive(completion:))
    combineIdentifier = s.combineIdentifier
    descriptionThunk = { String(describing: s) }
    customMirrorThunk = { Mirror(reflecting: s) }
    playgroundDescriptionThunk = { s }
  }

  public init<S: Subject>(_ s: S) where Input == S.Output, Failure == S.Failure {
    self.init(receiveSubscription: { s.send(subscription: $0) },
              receiveValue: { s.send($0); return .unlimited },
              receiveCompletion: { s.send(completion: $0) })
  }

  /// Creates a type-erasing subscriber that executes the provided closures.
  public init(receiveSubscription: ((Subscription) -> Void)? = nil,
              receiveValue: ((Input) -> Subscribers.Demand)? = nil,
              receiveCompletion: ((Subscribers.Completion<Failure>) -> Void)? = nil) {
    box = _AnySubscriberBox(receiveSubscription: receiveSubscription ?? { _ in },
                            receiveValue: receiveValue ?? { _ in .none },
                            receiveCompletion: receiveCompletion ?? { _ in })
    combineIdentifier = CombineIdentifier()
    descriptionThunk = { "Anonymous AnySubscriber" }
    customMirrorThunk = { Mirror(reflecting: "Anonymous AnySubscriber") }
    playgroundDescriptionThunk = { "Anonymous AnySubscriber" }
  }

  @inlinable public func receive(subscription: Subscription) {
    box.receiveSubscription(subscription)
  }

  @inlinable public func receive(_ value: Input) -> Subscribers.Demand {
    return box.receiveValue(value)
  }

  @inlinable public func receive(completion: Subscribers.Completion<Failure>) {
    box.receiveCompletion(completion)
  }
}

/// The closures an `AnySubscriber` forwards to.
@usableFromInline internal final class _AnySubscriberBox<Input, Failure: Error> {
  @usableFromInline internal let receiveSubscription: (Subscription) -> Void
  @usableFromInline internal let receiveValue: (Input) -> Subscribers.Demand
  @usableFromInline internal let receiveCompletion: (Subscribers.Completion<Failure>) -> Void

  internal init(receiveSubscription: @escaping (Subscription) -> Void,
                receiveValue: @escaping (Input) -> Subscribers.Demand,
                receiveCompletion: @escaping (Subscribers.Completion<Failure>) -> Void) {
    self.receiveSubscription = receiveSubscription
    self.receiveValue = receiveValue
    self.receiveCompletion = receiveCompletion
  }
}

/// A publisher that performs type erasure by wrapping another publisher.
@frozen public struct AnyPublisher<Output, Failure: Error>: CustomStringConvertible,
  CustomPlaygroundDisplayConvertible {
  @usableFromInline internal let box: _AnyPublisherBox<Output, Failure>

  public var description: String { return "AnyPublisher" }
  public var playgroundDescription: Any { return description }

  /// Creates a type-erasing publisher to wrap the provided publisher.
  @inlinable public init<P: Publisher>(_ publisher: P)
    where Output == P.Output, Failure == P.Failure {
    if let erased = publisher as? AnyPublisher<Output, Failure> {
      self = erased
    } else {
      box = _AnyPublisherBox { publisher.subscribe($0) }
    }
  }
}

extension AnyPublisher: Publisher {
  @inlinable public func receive<S: Subscriber>(subscriber: S)
    where Output == S.Input, Failure == S.Failure {
    box.subscribe(AnySubscriber(subscriber))
  }
}

/// The publisher an `AnyPublisher` forwards to.
@usableFromInline internal final class _AnyPublisherBox<Output, Failure: Error> {
  @usableFromInline internal let subscribe: (AnySubscriber<Output, Failure>) -> Void

  @usableFromInline internal init(_ subscribe: @escaping (AnySubscriber<Output, Failure>) -> Void) {
    self.subscribe = subscribe
  }
}

extension Publisher {
  /// Wraps this publisher with a type eraser.
  @inlinable public func eraseToAnyPublisher() -> AnyPublisher<Self.Output, Self.Failure> {
    return AnyPublisher(self)
  }
}

/// A publisher that emits an output to each subscriber just once, and then
/// finishes.
public struct Just<Output>: Publisher {
  public typealias Failure = Never

  /// The one element that the publisher emits.
  public let output: Output

  /// Initializes a publisher that emits the specified output just once.
  public init(_ output: Output) {
    self.output = output
  }

  public func receive<S: Subscriber>(subscriber: S)
    where Output == S.Input, S.Failure == Just<Output>.Failure {
    subscriber.receive(subscription: _OneShot(subscriber, output))
  }
}

/// Delivers one value, then finishes, when the subscriber asks.
internal final class _OneShot<S: Subscriber>: Subscription {
  private let lock = _Lock()
  private var downstream: S?
  private let value: S.Input

  internal init(_ downstream: S, _ value: S.Input) {
    self.downstream = downstream
    self.value = value
  }

  internal func request(_ demand: Subscribers.Demand) {
    guard demand > 0 else { return }
    let target: S? = lock.withLock {
      let d = downstream
      downstream = nil
      return d
    }
    guard let target = target else { return }
    _ = target.receive(value)
    target.receive(completion: .finished)
  }

  internal func cancel() {
    lock.withLock { downstream = nil }
  }
}

/// A publisher that never publishes any values, and optionally finishes
/// immediately.
public struct Empty<Output, Failure: Error>: Publisher, Equatable {
  /// A Boolean value that indicates whether the publisher immediately sends
  /// a completion.
  public let completeImmediately: Bool

  /// Creates an empty publisher.
  public init(completeImmediately: Bool = true) {
    self.completeImmediately = completeImmediately
  }

  /// Creates an empty publisher with the given completion behavior and
  /// output and failure types.
  public init(completeImmediately: Bool = true, outputType: Output.Type,
              failureType: Failure.Type) {
    self.completeImmediately = completeImmediately
  }

  public func receive<S: Subscriber>(subscriber: S)
    where Output == S.Input, Failure == S.Failure {
    subscriber.receive(subscription: _EmptySubscription())
    if completeImmediately { subscriber.receive(completion: .finished) }
  }

  public static func == (lhs: Empty<Output, Failure>, rhs: Empty<Output, Failure>) -> Bool {
    return lhs.completeImmediately == rhs.completeImmediately
  }
}

/// A publisher that immediately terminates with the specified error.
public struct Fail<Output, Failure: Error>: Publisher {
  /// The failure to send when terminating the publisher.
  public let error: Failure

  /// Creates a publisher that immediately terminates with the specified
  /// failure.
  public init(error: Failure) {
    self.error = error
  }

  /// Creates a publisher with the given output type, that immediately
  /// terminates with the specified failure.
  public init(outputType: Output.Type, failure: Failure) {
    self.error = failure
  }

  public func receive<S: Subscriber>(subscriber: S)
    where Output == S.Input, Failure == S.Failure {
    subscriber.receive(subscription: _EmptySubscription())
    subscriber.receive(completion: .failure(error))
  }
}

/// A publisher that eventually produces a single value and then finishes or
/// fails.
final public class Future<Output, Failure: Error>: Publisher {
  /// A type that represents a closure to invoke in the future, when an
  /// element or error is available.
  public typealias Promise = (Result<Output, Failure>) -> Void

  private let lock = _Lock()
  private var result: Result<Output, Failure>?
  private var waiting: [AnySubscriber<Output, Failure>] = []

  /// Creates a publisher that invokes a promise closure when the publisher
  /// emits an element.
  public init(_ attemptToFulfill: @escaping (@escaping Future<Output, Failure>.Promise) -> Void) {
    attemptToFulfill { [weak self] r in self?.fulfill(r) }
  }

  private func fulfill(_ r: Result<Output, Failure>) {
    let subscribers: [AnySubscriber<Output, Failure>] = lock.withLock {
      guard result == nil else { return [] }
      result = r
      let w = waiting
      waiting = []
      return w
    }
    for s in subscribers { deliver(r, to: s) }
  }

  private func deliver(_ r: Result<Output, Failure>, to s: AnySubscriber<Output, Failure>) {
    switch r {
    case .success(let v):
      _ = s.receive(v)
      s.receive(completion: .finished)
    case .failure(let e):
      s.receive(completion: .failure(e))
    }
  }

  final public func receive<S: Subscriber>(subscriber: S)
    where Output == S.Input, Failure == S.Failure {
    let s = AnySubscriber(subscriber)
    subscriber.receive(subscription: _EmptySubscription())
    let done: Result<Output, Failure>? = lock.withLock {
      if let r = result { return r }
      waiting.append(s)
      return nil
    }
    if let r = done { deliver(r, to: s) }
  }
}
