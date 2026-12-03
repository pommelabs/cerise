// Subscribers.Sink and Assign, and the operators conformance apps use.
//
// Written for cerise from Apple's public documentation. See Core.swift.

/// Holds the upstream subscription for a subscriber that can be cancelled.
internal final class _UpstreamHolder {
  private let lock = _Lock()
  private var subscription: Subscription?
  private var cancelled = false

  /// Keeps `s`, or cancels it at once if this holder was cancelled already
  /// or holds one. Returns whether it was kept.
  internal func set(_ s: Subscription) -> Bool {
    let keep = lock.withLock { () -> Bool in
      guard !cancelled, subscription == nil else { return false }
      subscription = s
      return true
    }
    if !keep { s.cancel() }
    return keep
  }

  internal func cancel() {
    let s: Subscription? = lock.withLock {
      cancelled = true
      let s = subscription
      subscription = nil
      return s
    }
    s?.cancel()
  }

  internal func clear() {
    lock.withLock { subscription = nil }
  }

  internal var current: Subscription? {
    return lock.withLock { subscription }
  }
}

extension Subscribers {
  /// A simple subscriber that requests an unlimited number of values upon
  /// subscription.
  final public class Sink<Input, Failure: Error>: Subscriber, Cancellable,
    CustomStringConvertible, CustomReflectable, CustomPlaygroundDisplayConvertible {
    /// The closure to execute on receipt of a value.
    final public let receiveValue: (Input) -> Void
    /// The closure to execute on completion.
    final public let receiveCompletion: (Subscribers.Completion<Failure>) -> Void

    private let upstream = _UpstreamHolder()

    final public var description: String { return "Sink" }
    final public var customMirror: Mirror { return Mirror(self, children: [:]) }
    final public var playgroundDescription: Any { return description }

    /// Initializes a sink with the provided closures.
    public init(receiveCompletion: @escaping (Subscribers.Completion<Failure>) -> Void,
                receiveValue: @escaping (Input) -> Void) {
      self.receiveCompletion = receiveCompletion
      self.receiveValue = receiveValue
    }

    final public func receive(subscription: Subscription) {
      if upstream.set(subscription) { subscription.request(.unlimited) }
    }

    final public func receive(_ value: Input) -> Subscribers.Demand {
      receiveValue(value)
      return .none
    }

    final public func receive(completion: Subscribers.Completion<Failure>) {
      receiveCompletion(completion)
      upstream.clear()
    }

    final public func cancel() {
      upstream.cancel()
    }
  }

  /// A simple subscriber that assigns received elements to a property
  /// indicated by a key path.
  final public class Assign<Root, Input>: Subscriber, Cancellable,
    CustomStringConvertible, CustomReflectable, CustomPlaygroundDisplayConvertible {
    public typealias Failure = Never

    /// The object that contains the property to assign.
    final public private(set) var object: Root?
    /// The key path that indicates the property to assign.
    final public let keyPath: ReferenceWritableKeyPath<Root, Input>

    private let upstream = _UpstreamHolder()

    final public var description: String { return "Assign \(Root.self)." }
    final public var customMirror: Mirror { return Mirror(self, children: [:]) }
    final public var playgroundDescription: Any { return description }

    /// Creates a subscriber to assign the value of a property indicated by a
    /// key path.
    public init(object: Root, keyPath: ReferenceWritableKeyPath<Root, Input>) {
      self.object = object
      self.keyPath = keyPath
    }

    final public func receive(subscription: Subscription) {
      if upstream.set(subscription) { subscription.request(.unlimited) }
    }

    final public func receive(_ value: Input) -> Subscribers.Demand {
      object?[keyPath: keyPath] = value
      return .none
    }

    final public func receive(completion: Subscribers.Completion<Never>) {
      object = nil
      upstream.clear()
    }

    final public func cancel() {
      object = nil
      upstream.cancel()
    }
  }
}

extension Publisher {
  /// Attaches a subscriber with closure-based behavior.
  public func sink(receiveCompletion: @escaping ((Subscribers.Completion<Self.Failure>) -> Void),
                   receiveValue: @escaping ((Self.Output) -> Void)) -> AnyCancellable {
    let sink = Subscribers.Sink<Output, Failure>(receiveCompletion: receiveCompletion,
                                                 receiveValue: receiveValue)
    subscribe(sink)
    return AnyCancellable(sink)
  }
}

extension Publisher where Self.Failure == Never {
  /// Attaches a subscriber with closure-based behavior to a publisher that
  /// never fails.
  public func sink(receiveValue: @escaping ((Self.Output) -> Void)) -> AnyCancellable {
    return sink(receiveCompletion: { _ in }, receiveValue: receiveValue)
  }

  /// Assigns each element from a publisher to a property on an object.
  public func assign<Root>(to keyPath: ReferenceWritableKeyPath<Root, Self.Output>,
                           on object: Root) -> AnyCancellable {
    let assign = Subscribers.Assign(object: object, keyPath: keyPath)
    subscribe(assign)
    return AnyCancellable(assign)
  }
}

/// A subscription that passes values from upstream through `transform`,
/// which returns nil to drop one.
internal final class _TransformSubscriber<Upstream: Publisher, Downstream: Subscriber>:
  Subscriber, Subscription where Downstream.Failure == Upstream.Failure {
  typealias Input = Upstream.Output
  typealias Failure = Upstream.Failure

  private let downstream: Downstream
  private let transform: (Upstream.Output) -> Downstream.Input?
  private let upstream = _UpstreamHolder()

  internal init(_ downstream: Downstream,
                _ transform: @escaping (Upstream.Output) -> Downstream.Input?) {
    self.downstream = downstream
    self.transform = transform
  }

  func receive(subscription: Subscription) {
    if upstream.set(subscription) { downstream.receive(subscription: self) }
  }

  func receive(_ input: Upstream.Output) -> Subscribers.Demand {
    guard let out = transform(input) else { return .max(1) }
    return downstream.receive(out)
  }

  func receive(completion: Subscribers.Completion<Upstream.Failure>) {
    upstream.clear()
    downstream.receive(completion: completion)
  }

  func request(_ demand: Subscribers.Demand) {
    upstream.current?.request(demand)
  }

  func cancel() {
    upstream.cancel()
  }
}

extension Publishers {
  /// A publisher that transforms all elements from the upstream publisher
  /// with a provided closure.
  public struct Map<Upstream: Publisher, Output>: Publisher {
    public typealias Failure = Upstream.Failure

    /// The publisher from which this publisher receives elements.
    public let upstream: Upstream
    /// The closure that transforms elements from the upstream publisher.
    public let transform: (Upstream.Output) -> Output

    public init(upstream: Upstream, transform: @escaping (Upstream.Output) -> Output) {
      self.upstream = upstream
      self.transform = transform
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Output == S.Input, S.Failure == Upstream.Failure {
      upstream.subscribe(_TransformSubscriber<Upstream, S>(subscriber, transform))
    }
  }

  /// A publisher that republishes all elements that match a provided
  /// closure.
  public struct Filter<Upstream: Publisher>: Publisher {
    public typealias Output = Upstream.Output
    public typealias Failure = Upstream.Failure

    public let upstream: Upstream
    /// A closure that indicates whether to republish an element.
    public let isIncluded: (Upstream.Output) -> Bool

    public init(upstream: Upstream, isIncluded: @escaping (Upstream.Output) -> Bool) {
      self.upstream = upstream
      self.isIncluded = isIncluded
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Upstream.Failure == S.Failure, Upstream.Output == S.Input {
      let isIncluded = self.isIncluded
      upstream.subscribe(_TransformSubscriber<Upstream, S>(subscriber) {
        isIncluded($0) ? $0 : nil
      })
    }
  }

  /// A publisher that republishes all non-nil results of calling a closure
  /// with each received element.
  public struct CompactMap<Upstream: Publisher, Output>: Publisher {
    public typealias Failure = Upstream.Failure

    public let upstream: Upstream
    public let transform: (Upstream.Output) -> Output?

    public init(upstream: Upstream, transform: @escaping (Upstream.Output) -> Output?) {
      self.upstream = upstream
      self.transform = transform
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Output == S.Input, Upstream.Failure == S.Failure {
      upstream.subscribe(_TransformSubscriber<Upstream, S>(subscriber, transform))
    }
  }

  /// A publisher that publishes only elements that don't match the previous
  /// element.
  public struct RemoveDuplicates<Upstream: Publisher>: Publisher {
    public typealias Output = Upstream.Output
    public typealias Failure = Upstream.Failure

    public let upstream: Upstream
    /// A closure to evaluate whether two elements are equivalent.
    public let predicate: (Upstream.Output, Upstream.Output) -> Bool

    public init(upstream: Upstream,
                predicate: @escaping (Upstream.Output, Upstream.Output) -> Bool) {
      self.upstream = upstream
      self.predicate = predicate
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Upstream.Failure == S.Failure, Upstream.Output == S.Input {
      let predicate = self.predicate
      let lock = _Lock()
      var last: Upstream.Output?
      upstream.subscribe(_TransformSubscriber<Upstream, S>(subscriber) { value in
        let duplicate = lock.withLock { () -> Bool in
          defer { last = value }
          return last.map { predicate($0, value) } ?? false
        }
        return duplicate ? nil : value
      })
    }
  }
}

extension Publisher {
  /// Transforms all elements from the upstream publisher with a provided
  /// closure.
  public func map<T>(_ transform: @escaping (Self.Output) -> T) -> Publishers.Map<Self, T> {
    return Publishers.Map(upstream: self, transform: transform)
  }

  /// Republishes all elements that match a provided closure.
  public func filter(_ isIncluded: @escaping (Self.Output) -> Bool) -> Publishers.Filter<Self> {
    return Publishers.Filter(upstream: self, isIncluded: isIncluded)
  }

  /// Calls a closure with each received element and publishes any returned
  /// optional that has a value.
  public func compactMap<T>(_ transform: @escaping (Self.Output) -> T?)
    -> Publishers.CompactMap<Self, T> {
    return Publishers.CompactMap(upstream: self, transform: transform)
  }

  /// Publishes only elements that don't match the previous element, as
  /// evaluated by a provided closure.
  public func removeDuplicates(by predicate: @escaping (Self.Output, Self.Output) -> Bool)
    -> Publishers.RemoveDuplicates<Self> {
    return Publishers.RemoveDuplicates(upstream: self, predicate: predicate)
  }
}

extension Publisher where Self.Output: Equatable {
  /// Publishes only elements that don't match the previous element.
  public func removeDuplicates() -> Publishers.RemoveDuplicates<Self> {
    return Publishers.RemoveDuplicates(upstream: self, predicate: ==)
  }
}
