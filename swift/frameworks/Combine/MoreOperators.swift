// More operators: dropFirst, first, share, timeout, throttle, delay, merge,
// zip, combineLatest, flatMap, decode, encode, catch, tryMap, mapError,
// replaceError, setFailureType, handleEvents, subscribe(on:), and the
// Deferred and Sequence publishers.
//
// Written for cerise from Apple's public documentation. See Core.swift.
// Every operator here requests unlimited demand from upstream and passes
// values on as they come, as Sink does.

/// Relays upstream events to closures; the base of the operators here.
internal final class _Relay<Input, Failure: Error>: Subscriber, Subscription {
  private let upstream = _UpstreamHolder()
  private let onSubscribe: (Subscription) -> Void
  private let onValue: (Input) -> Void
  private let onCompletion: (Subscribers.Completion<Failure>) -> Void

  internal init(onSubscribe: @escaping (Subscription) -> Void = { _ in },
                onValue: @escaping (Input) -> Void,
                onCompletion: @escaping (Subscribers.Completion<Failure>) -> Void) {
    self.onSubscribe = onSubscribe
    self.onValue = onValue
    self.onCompletion = onCompletion
  }

  func receive(subscription: Subscription) {
    guard upstream.set(subscription) else { return }
    onSubscribe(self)
    subscription.request(.unlimited)
  }

  func receive(_ input: Input) -> Subscribers.Demand {
    onValue(input)
    return .none
  }

  func receive(completion: Subscribers.Completion<Failure>) {
    upstream.clear()
    onCompletion(completion)
  }

  func request(_ demand: Subscribers.Demand) {}

  func cancel() { upstream.cancel() }
}

/// A subscription made of other subscriptions, cancelled together.
internal final class _CompositeSubscription: Subscription {
  private let lock = _Lock()
  private var parts: [Cancellable] = []
  private var cancelled = false

  func add(_ c: Cancellable) {
    let cancelNow = lock.withLock { () -> Bool in
      if cancelled { return true }
      parts.append(c)
      return false
    }
    if cancelNow { c.cancel() }
  }

  func request(_ demand: Subscribers.Demand) {}

  func cancel() {
    let ps: [Cancellable] = lock.withLock {
      cancelled = true
      defer { parts = [] }
      return parts
    }
    ps.forEach { $0.cancel() }
  }
}

/// Sends values to a downstream subscriber from any thread, one at a time,
/// and finishes it once.
internal final class _Downstream<S: Subscriber> {
  private let lock = _Lock()
  private let subscriber: S
  private var done = false

  init(_ subscriber: S) { self.subscriber = subscriber }

  func send(_ value: S.Input) {
    lock.withLock {
      guard !done else { return }
      _ = subscriber.receive(value)
    }
  }

  func finish(_ completion: Subscribers.Completion<S.Failure>) {
    lock.withLock {
      guard !done else { return }
      done = true
      subscriber.receive(completion: completion)
    }
  }

  var isDone: Bool { lock.withLock { done } }
}

/// Subscribes `subscriber` to a publisher built with `body`, which gets a
/// downstream to send to and a composite subscription to add parts to.
internal func _operate<S: Subscriber>(
  _ subscriber: S,
  _ body: (_Downstream<S>, _CompositeSubscription) -> Void
) {
  let down = _Downstream(subscriber)
  let composite = _CompositeSubscription()
  subscriber.receive(subscription: composite)
  body(down, composite)
}

extension Publisher {
  /// Subscribes to this publisher with closures, adding the subscription to
  /// `composite`.
  internal func _relay(
    _ composite: _CompositeSubscription,
    value: @escaping (Output) -> Void,
    completion: @escaping (Subscribers.Completion<Failure>) -> Void
  ) {
    let relay = _Relay<Output, Failure>(onValue: value, onCompletion: completion)
    composite.add(relay)
    subscribe(relay)
  }
}

// MARK: - Deferred and sequences

/// A publisher that waits for a subscriber before making the publisher it
/// passes the subscriber to.
public struct Deferred<DeferredPublisher: Publisher>: Publisher {
  public typealias Output = DeferredPublisher.Output
  public typealias Failure = DeferredPublisher.Failure

  public let createPublisher: () -> DeferredPublisher

  public init(createPublisher: @escaping () -> DeferredPublisher) {
    self.createPublisher = createPublisher
  }

  public func receive<S: Subscriber>(subscriber: S)
    where DeferredPublisher.Failure == S.Failure, DeferredPublisher.Output == S.Input {
    createPublisher().subscribe(subscriber)
  }
}

extension Publishers {
  /// A publisher that sends the elements of a sequence.
  public struct Sequence<Elements: Swift.Sequence, Failure: Error>: Publisher {
    public typealias Output = Elements.Element

    public let sequence: Elements

    public init(sequence: Elements) { self.sequence = sequence }

    public func receive<S: Subscriber>(subscriber: S)
      where Failure == S.Failure, Elements.Element == S.Input {
      _operate(subscriber) { down, _ in
        for e in sequence {
          if down.isDone { return }
          down.send(e)
        }
        down.finish(.finished)
      }
    }
  }
}

extension Sequence {
  /// A publisher that sends this sequence's elements.
  public var publisher: Publishers.Sequence<Self, Never> {
    Publishers.Sequence(sequence: self)
  }
}

// MARK: - Filtering

extension Publishers {
  /// A publisher that leaves out the first `count` elements.
  public struct Drop<Upstream: Publisher>: Publisher {
    public typealias Output = Upstream.Output
    public typealias Failure = Upstream.Failure

    public let upstream: Upstream
    public let count: Int

    public init(upstream: Upstream, count: Int) {
      self.upstream = upstream
      self.count = count
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Upstream.Failure == S.Failure, Upstream.Output == S.Input {
      let lock = _Lock()
      var left = count
      upstream.subscribe(_TransformSubscriber<Upstream, S>(subscriber) { value in
        let drop = lock.withLock { () -> Bool in
          if left > 0 {
            left -= 1
            return true
          }
          return false
        }
        return drop ? nil : value
      })
    }
  }

  /// A publisher that sends the first element and finishes.
  public struct First<Upstream: Publisher>: Publisher {
    public typealias Output = Upstream.Output
    public typealias Failure = Upstream.Failure

    public let upstream: Upstream

    public init(upstream: Upstream) { self.upstream = upstream }

    public func receive<S: Subscriber>(subscriber: S)
      where Upstream.Failure == S.Failure, Upstream.Output == S.Input {
      _operate(subscriber) { down, composite in
        upstream._relay(composite, value: { v in
          down.send(v)
          down.finish(.finished)
          composite.cancel()
        }, completion: { down.finish($0) })
      }
    }
  }

  /// A publisher that sends the first element that matches a predicate and
  /// finishes.
  public struct FirstWhere<Upstream: Publisher>: Publisher {
    public typealias Output = Upstream.Output
    public typealias Failure = Upstream.Failure

    public let upstream: Upstream
    public let predicate: (Upstream.Output) -> Bool

    public init(upstream: Upstream, predicate: @escaping (Upstream.Output) -> Bool) {
      self.upstream = upstream
      self.predicate = predicate
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Upstream.Failure == S.Failure, Upstream.Output == S.Input {
      let predicate = self.predicate
      _operate(subscriber) { down, composite in
        upstream._relay(composite, value: { v in
          guard predicate(v) else { return }
          down.send(v)
          down.finish(.finished)
          composite.cancel()
        }, completion: { down.finish($0) })
      }
    }
  }
}

extension Publisher {
  /// Leaves out the first `count` elements.
  public func dropFirst(_ count: Int = 1) -> Publishers.Drop<Self> {
    Publishers.Drop(upstream: self, count: count)
  }

  /// Sends the first element and finishes.
  public func first() -> Publishers.First<Self> {
    Publishers.First(upstream: self)
  }

  /// Sends the first element that matches `predicate` and finishes.
  public func first(where predicate: @escaping (Output) -> Bool) -> Publishers.FirstWhere<Self> {
    Publishers.FirstWhere(upstream: self, predicate: predicate)
  }
}

// MARK: - Errors

extension Publishers {
  /// A publisher that turns upstream failures into a different error.
  public struct MapError<Upstream: Publisher, Failure: Error>: Publisher {
    public typealias Output = Upstream.Output

    public let upstream: Upstream
    public let transform: (Upstream.Failure) -> Failure

    public init(upstream: Upstream, transform: @escaping (Upstream.Failure) -> Failure) {
      self.upstream = upstream
      self.transform = transform
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Failure == S.Failure, Upstream.Output == S.Input {
      let transform = self.transform
      _operate(subscriber) { down, composite in
        upstream._relay(composite, value: { down.send($0) }, completion: { c in
          switch c {
          case .finished: down.finish(.finished)
          case .failure(let e): down.finish(.failure(transform(e)))
          }
        })
      }
    }
  }

  /// A publisher that replaces a failure with a value and finishes.
  public struct ReplaceError<Upstream: Publisher>: Publisher {
    public typealias Output = Upstream.Output
    public typealias Failure = Never

    public let output: Upstream.Output
    public let upstream: Upstream

    public init(upstream: Upstream, output: Upstream.Output) {
      self.upstream = upstream
      self.output = output
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Upstream.Output == S.Input, S.Failure == Never {
      let output = self.output
      _operate(subscriber) { down, composite in
        upstream._relay(composite, value: { down.send($0) }, completion: { c in
          if case .failure = c { down.send(output) }
          down.finish(.finished)
        })
      }
    }
  }

  /// A publisher that can't fail, given a failure type.
  public struct SetFailureType<Upstream: Publisher, Failure: Error>: Publisher
    where Upstream.Failure == Never {
    public typealias Output = Upstream.Output

    public let upstream: Upstream

    public init(upstream: Upstream) { self.upstream = upstream }

    public func receive<S: Subscriber>(subscriber: S)
      where Failure == S.Failure, Upstream.Output == S.Input {
      _operate(subscriber) { down, composite in
        upstream._relay(composite, value: { down.send($0) }, completion: { _ in
          down.finish(.finished)
        })
      }
    }
  }

  /// A publisher that replaces a failure with another publisher.
  public struct Catch<Upstream: Publisher, NewPublisher: Publisher>: Publisher
    where Upstream.Output == NewPublisher.Output {
    public typealias Output = Upstream.Output
    public typealias Failure = NewPublisher.Failure

    public let upstream: Upstream
    public let handler: (Upstream.Failure) -> NewPublisher

    public init(upstream: Upstream, handler: @escaping (Upstream.Failure) -> NewPublisher) {
      self.upstream = upstream
      self.handler = handler
    }

    public func receive<S: Subscriber>(subscriber: S)
      where NewPublisher.Failure == S.Failure, NewPublisher.Output == S.Input {
      let handler = self.handler
      _operate(subscriber) { down, composite in
        upstream._relay(composite, value: { down.send($0) }, completion: { c in
          switch c {
          case .finished: down.finish(.finished)
          case .failure(let e):
            handler(e)._relay(composite, value: { down.send($0) }, completion: { down.finish($0) })
          }
        })
      }
    }
  }

  /// A publisher that transforms elements with a closure that can throw.
  public struct TryMap<Upstream: Publisher, Output>: Publisher {
    public typealias Failure = Error

    public let upstream: Upstream
    public let transform: (Upstream.Output) throws -> Output

    public init(upstream: Upstream, transform: @escaping (Upstream.Output) throws -> Output) {
      self.upstream = upstream
      self.transform = transform
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Output == S.Input, S.Failure == Error {
      let transform = self.transform
      _operate(subscriber) { down, composite in
        upstream._relay(composite, value: { v in
          do {
            down.send(try transform(v))
          } catch {
            down.finish(.failure(error))
            composite.cancel()
          }
        }, completion: { c in
          switch c {
          case .finished: down.finish(.finished)
          case .failure(let e): down.finish(.failure(e))
          }
        })
      }
    }
  }
}

extension Publisher {
  /// Turns failures into a different error.
  public func mapError<E: Error>(_ transform: @escaping (Failure) -> E) -> Publishers.MapError<Self, E> {
    Publishers.MapError(upstream: self, transform: transform)
  }

  /// Replaces a failure with `output`.
  public func replaceError(with output: Output) -> Publishers.ReplaceError<Self> {
    Publishers.ReplaceError(upstream: self, output: output)
  }

  /// Replaces a failure with the publisher `handler` returns.
  public func `catch`<P: Publisher>(_ handler: @escaping (Failure) -> P) -> Publishers.Catch<Self, P>
    where Output == P.Output {
    Publishers.Catch(upstream: self, handler: handler)
  }

  /// Transforms elements with a closure that can throw.
  public func tryMap<T>(_ transform: @escaping (Output) throws -> T) -> Publishers.TryMap<Self, T> {
    Publishers.TryMap(upstream: self, transform: transform)
  }
}

extension Publisher where Failure == Never {
  /// Gives a publisher that can't fail a failure type.
  public func setFailureType<E: Error>(to failureType: E.Type) -> Publishers.SetFailureType<Self, E> {
    Publishers.SetFailureType(upstream: self)
  }
}

// MARK: - Side effects

extension Publishers {
  /// A publisher that calls closures on its events.
  public struct HandleEvents<Upstream: Publisher>: Publisher {
    public typealias Output = Upstream.Output
    public typealias Failure = Upstream.Failure

    public let upstream: Upstream
    public var receiveSubscription: ((Subscription) -> Void)?
    public var receiveOutput: ((Upstream.Output) -> Void)?
    public var receiveCompletion: ((Subscribers.Completion<Upstream.Failure>) -> Void)?
    public var receiveCancel: (() -> Void)?
    public var receiveRequest: ((Subscribers.Demand) -> Void)?

    public init(upstream: Upstream,
                receiveSubscription: ((Subscription) -> Void)? = nil,
                receiveOutput: ((Upstream.Output) -> Void)? = nil,
                receiveCompletion: ((Subscribers.Completion<Upstream.Failure>) -> Void)? = nil,
                receiveCancel: (() -> Void)? = nil,
                receiveRequest: ((Subscribers.Demand) -> Void)?) {
      self.upstream = upstream
      self.receiveSubscription = receiveSubscription
      self.receiveOutput = receiveOutput
      self.receiveCompletion = receiveCompletion
      self.receiveCancel = receiveCancel
      self.receiveRequest = receiveRequest
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Upstream.Failure == S.Failure, Upstream.Output == S.Input {
      let (onOutput, onCompletion) = (receiveOutput, receiveCompletion)
      _operate(subscriber) { down, composite in
        receiveSubscription?(composite)
        receiveRequest?(.unlimited)
        if let receiveCancel { composite.add(AnyCancellable(receiveCancel)) }
        upstream._relay(composite, value: { v in
          onOutput?(v)
          down.send(v)
        }, completion: { c in
          onCompletion?(c)
          down.finish(c)
        })
      }
    }
  }
}

extension Publisher {
  /// Calls closures on this publisher's events.
  public func handleEvents(receiveSubscription: ((Subscription) -> Void)? = nil,
                           receiveOutput: ((Output) -> Void)? = nil,
                           receiveCompletion: ((Subscribers.Completion<Failure>) -> Void)? = nil,
                           receiveCancel: (() -> Void)? = nil,
                           receiveRequest: ((Subscribers.Demand) -> Void)? = nil)
    -> Publishers.HandleEvents<Self> {
    Publishers.HandleEvents(upstream: self, receiveSubscription: receiveSubscription,
                            receiveOutput: receiveOutput, receiveCompletion: receiveCompletion,
                            receiveCancel: receiveCancel, receiveRequest: receiveRequest)
  }
}

// MARK: - Combining

extension Publishers {
  /// A publisher that sends the elements of two publishers as they come.
  public struct Merge<A: Publisher, B: Publisher>: Publisher
    where A.Failure == B.Failure, A.Output == B.Output {
    public typealias Output = A.Output
    public typealias Failure = A.Failure

    public let a: A
    public let b: B

    public init(_ a: A, _ b: B) {
      self.a = a
      self.b = b
    }

    public func receive<S: Subscriber>(subscriber: S)
      where B.Failure == S.Failure, B.Output == S.Input {
      _operate(subscriber) { down, composite in
        let lock = _Lock()
        var finished = 0
        let complete: (Subscribers.Completion<Failure>) -> Void = { c in
          if case .failure = c {
            down.finish(c)
            composite.cancel()
            return
          }
          let all = lock.withLock { () -> Bool in
            finished += 1
            return finished == 2
          }
          if all { down.finish(.finished) }
        }
        a._relay(composite, value: { down.send($0) }, completion: complete)
        b._relay(composite, value: { down.send($0) }, completion: complete)
      }
    }
  }

  /// A publisher that pairs the elements of two publishers in order.
  public struct Zip<A: Publisher, B: Publisher>: Publisher where A.Failure == B.Failure {
    public typealias Output = (A.Output, B.Output)
    public typealias Failure = A.Failure

    public let a: A
    public let b: B

    public init(_ a: A, _ b: B) {
      self.a = a
      self.b = b
    }

    public func receive<S: Subscriber>(subscriber: S)
      where B.Failure == S.Failure, S.Input == (A.Output, B.Output) {
      _operate(subscriber) { down, composite in
        let lock = _Lock()
        var aq: [A.Output] = []
        var bq: [B.Output] = []
        let drain = {
          let pairs: [(A.Output, B.Output)] = lock.withLock {
            var out: [(A.Output, B.Output)] = []
            while !aq.isEmpty && !bq.isEmpty { out.append((aq.removeFirst(), bq.removeFirst())) }
            return out
          }
          pairs.forEach { down.send($0) }
        }
        let complete: (Subscribers.Completion<Failure>) -> Void = { c in
          down.finish(c)
          composite.cancel()
        }
        a._relay(composite, value: { v in lock.withLock { aq.append(v) }; drain() }, completion: complete)
        b._relay(composite, value: { v in lock.withLock { bq.append(v) }; drain() }, completion: complete)
      }
    }
  }

  /// A publisher that sends the latest elements of two publishers each time
  /// either sends one, once both have.
  public struct CombineLatest<A: Publisher, B: Publisher>: Publisher where A.Failure == B.Failure {
    public typealias Output = (A.Output, B.Output)
    public typealias Failure = A.Failure

    public let a: A
    public let b: B

    public init(_ a: A, _ b: B) {
      self.a = a
      self.b = b
    }

    public func receive<S: Subscriber>(subscriber: S)
      where B.Failure == S.Failure, S.Input == (A.Output, B.Output) {
      _operate(subscriber) { down, composite in
        let lock = _Lock()
        var la: A.Output?
        var lb: B.Output?
        var finished = 0
        let send = {
          let pair: (A.Output, B.Output)? = lock.withLock {
            guard let la, let lb else { return nil }
            return (la, lb)
          }
          if let pair { down.send(pair) }
        }
        let complete: (Subscribers.Completion<Failure>) -> Void = { c in
          if case .failure = c {
            down.finish(c)
            composite.cancel()
            return
          }
          let all = lock.withLock { () -> Bool in
            finished += 1
            return finished == 2
          }
          if all { down.finish(.finished) }
        }
        a._relay(composite, value: { v in lock.withLock { la = v }; send() }, completion: complete)
        b._relay(composite, value: { v in lock.withLock { lb = v }; send() }, completion: complete)
      }
    }
  }

  /// A publisher that sends the elements of the publishers a closure makes
  /// from each upstream element.
  public struct FlatMap<NewPublisher: Publisher, Upstream: Publisher>: Publisher
    where NewPublisher.Failure == Upstream.Failure {
    public typealias Output = NewPublisher.Output
    public typealias Failure = Upstream.Failure

    public let upstream: Upstream
    public let maxPublishers: Subscribers.Demand
    public let transform: (Upstream.Output) -> NewPublisher

    public init(upstream: Upstream, maxPublishers: Subscribers.Demand,
                transform: @escaping (Upstream.Output) -> NewPublisher) {
      self.upstream = upstream
      self.maxPublishers = maxPublishers
      self.transform = transform
    }

    public func receive<S: Subscriber>(subscriber: S)
      where NewPublisher.Output == S.Input, Upstream.Failure == S.Failure {
      let transform = self.transform
      _operate(subscriber) { down, composite in
        let lock = _Lock()
        var active = 1
        let finishOne: (Subscribers.Completion<Failure>) -> Void = { c in
          if case .failure = c {
            down.finish(c)
            composite.cancel()
            return
          }
          let last = lock.withLock { () -> Bool in
            active -= 1
            return active == 0
          }
          if last { down.finish(.finished) }
        }
        upstream._relay(composite, value: { v in
          lock.withLock { active += 1 }
          transform(v)._relay(composite, value: { down.send($0) }, completion: finishOne)
        }, completion: finishOne)
      }
    }
  }
}

extension Publisher {
  /// Sends the elements of this publisher and `other` as they come.
  public func merge<P: Publisher>(with other: P) -> Publishers.Merge<Self, P>
    where Failure == P.Failure, Output == P.Output {
    Publishers.Merge(self, other)
  }

  /// Pairs this publisher's elements with `other`'s in order.
  public func zip<P: Publisher>(_ other: P) -> Publishers.Zip<Self, P> where Failure == P.Failure {
    Publishers.Zip(self, other)
  }

  /// Sends the latest elements of this publisher and `other`.
  public func combineLatest<P: Publisher>(_ other: P) -> Publishers.CombineLatest<Self, P>
    where Failure == P.Failure {
    Publishers.CombineLatest(self, other)
  }

  /// Sends the elements of the publishers `transform` makes.
  public func flatMap<T, P: Publisher>(maxPublishers: Subscribers.Demand = .unlimited,
                                        _ transform: @escaping (Output) -> P)
    -> Publishers.FlatMap<P, Self> where T == P.Output, Failure == P.Failure {
    Publishers.FlatMap(upstream: self, maxPublishers: maxPublishers, transform: transform)
  }
}

// MARK: - Sharing

extension Publishers {
  /// A publisher that shares one subscription to upstream among its
  /// subscribers.
  final public class Share<Upstream: Publisher>: Publisher, Equatable {
    public typealias Output = Upstream.Output
    public typealias Failure = Upstream.Failure

    public final let upstream: Upstream
    private let subject = PassthroughSubject<Output, Failure>()
    private let lock = _Lock()
    private var connection: AnyCancellable?

    public init(upstream: Upstream) { self.upstream = upstream }

    public final func receive<S: Subscriber>(subscriber: S)
      where Upstream.Failure == S.Failure, Upstream.Output == S.Input {
      subject.subscribe(subscriber)
      let connect = lock.withLock { () -> Bool in
        guard connection == nil else { return false }
        connection = AnyCancellable {}
        return true
      }
      if connect {
        let subject = self.subject
        let c = upstream.sink(receiveCompletion: { subject.send(completion: $0) },
                              receiveValue: { subject.send($0) })
        lock.withLock { connection = c }
      }
    }

    public static func == (lhs: Share<Upstream>, rhs: Share<Upstream>) -> Bool { lhs === rhs }
  }
}

extension Publisher {
  /// Shares one subscription to this publisher among its subscribers.
  public func share() -> Publishers.Share<Self> {
    Publishers.Share(upstream: self)
  }
}

// MARK: - Time

extension Publishers {
  /// A publisher that sends each element after a delay.
  public struct Delay<Upstream: Publisher, Context: Scheduler>: Publisher {
    public typealias Output = Upstream.Output
    public typealias Failure = Upstream.Failure

    public let upstream: Upstream
    public let interval: Context.SchedulerTimeType.Stride
    public let tolerance: Context.SchedulerTimeType.Stride
    public let scheduler: Context
    public let options: Context.SchedulerOptions?

    public init(upstream: Upstream, interval: Context.SchedulerTimeType.Stride,
                tolerance: Context.SchedulerTimeType.Stride, scheduler: Context,
                options: Context.SchedulerOptions? = nil) {
      self.upstream = upstream
      self.interval = interval
      self.tolerance = tolerance
      self.scheduler = scheduler
      self.options = options
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Upstream.Failure == S.Failure, Upstream.Output == S.Input {
      let (scheduler, interval, tolerance, options) = (self.scheduler, self.interval, self.tolerance, self.options)
      _operate(subscriber) { down, composite in
        upstream._relay(composite, value: { v in
          scheduler.schedule(after: scheduler.now.advanced(by: interval), tolerance: tolerance,
                             options: options) { down.send(v) }
        }, completion: { c in
          scheduler.schedule(after: scheduler.now.advanced(by: interval), tolerance: tolerance,
                             options: options) { down.finish(c) }
        })
      }
    }
  }

  /// A publisher that sends at most one element per interval.
  public struct Throttle<Upstream: Publisher, Context: Scheduler>: Publisher {
    public typealias Output = Upstream.Output
    public typealias Failure = Upstream.Failure

    public let upstream: Upstream
    public let interval: Context.SchedulerTimeType.Stride
    public let scheduler: Context
    public let latest: Bool

    public init(upstream: Upstream, interval: Context.SchedulerTimeType.Stride,
                scheduler: Context, latest: Bool) {
      self.upstream = upstream
      self.interval = interval
      self.scheduler = scheduler
      self.latest = latest
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Upstream.Failure == S.Failure, Upstream.Output == S.Input {
      let (scheduler, interval, latest) = (self.scheduler, self.interval, self.latest)
      _operate(subscriber) { down, composite in
        let lock = _Lock()
        var pending: Upstream.Output?
        var waiting = false
        upstream._relay(composite, value: { v in
          let schedule = lock.withLock { () -> Bool in
            if waiting {
              if latest || pending == nil { pending = v }
              return false
            }
            waiting = true
            pending = v
            return true
          }
          guard schedule else { return }
          scheduler.schedule(after: scheduler.now.advanced(by: interval)) {
            let v: Upstream.Output? = lock.withLock {
              waiting = false
              defer { pending = nil }
              return pending
            }
            if let v { down.send(v) }
          }
        }, completion: { c in
          scheduler.schedule { down.finish(c) }
        })
      }
    }
  }

  /// A publisher that fails or finishes if upstream sends nothing for an
  /// interval.
  public struct Timeout<Upstream: Publisher, Context: Scheduler>: Publisher {
    public typealias Output = Upstream.Output
    public typealias Failure = Upstream.Failure

    public let upstream: Upstream
    public let interval: Context.SchedulerTimeType.Stride
    public let scheduler: Context
    public let options: Context.SchedulerOptions?
    public let customError: (() -> Upstream.Failure)?

    public init(upstream: Upstream, interval: Context.SchedulerTimeType.Stride,
                scheduler: Context, options: Context.SchedulerOptions?,
                customError: (() -> Upstream.Failure)?) {
      self.upstream = upstream
      self.interval = interval
      self.scheduler = scheduler
      self.options = options
      self.customError = customError
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Upstream.Failure == S.Failure, Upstream.Output == S.Input {
      let (scheduler, interval, options, customError) = (self.scheduler, self.interval, self.options, self.customError)
      _operate(subscriber) { down, composite in
        let lock = _Lock()
        var generation = 0
        let arm = {
          let mine = lock.withLock { () -> Int in
            generation += 1
            return generation
          }
          scheduler.schedule(after: scheduler.now.advanced(by: interval),
                             tolerance: scheduler.minimumTolerance, options: options) {
            guard lock.withLock({ generation == mine }) else { return }
            down.finish(customError.map { .failure($0()) } ?? .finished)
            composite.cancel()
          }
        }
        arm()
        upstream._relay(composite, value: { v in
          down.send(v)
          arm()
        }, completion: { c in
          lock.withLock { generation += 1 }
          down.finish(c)
        })
      }
    }
  }

  /// A publisher that subscribes to upstream on a scheduler.
  public struct SubscribeOn<Upstream: Publisher, Context: Scheduler>: Publisher {
    public typealias Output = Upstream.Output
    public typealias Failure = Upstream.Failure

    public let upstream: Upstream
    public let scheduler: Context
    public let options: Context.SchedulerOptions?

    public init(upstream: Upstream, scheduler: Context, options: Context.SchedulerOptions?) {
      self.upstream = upstream
      self.scheduler = scheduler
      self.options = options
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Upstream.Failure == S.Failure, Upstream.Output == S.Input {
      let (upstream, options) = (self.upstream, self.options)
      scheduler.schedule(options: options) { upstream.subscribe(subscriber) }
    }
  }
}

extension Publisher {
  /// Sends each element after `interval`.
  public func delay<S: Scheduler>(for interval: S.SchedulerTimeType.Stride,
                                  tolerance: S.SchedulerTimeType.Stride? = nil,
                                  scheduler: S, options: S.SchedulerOptions? = nil)
    -> Publishers.Delay<Self, S> {
    Publishers.Delay(upstream: self, interval: interval,
                     tolerance: tolerance ?? scheduler.minimumTolerance,
                     scheduler: scheduler, options: options)
  }

  /// Sends at most one element per `interval`.
  public func throttle<S: Scheduler>(for interval: S.SchedulerTimeType.Stride, scheduler: S,
                                     latest: Bool) -> Publishers.Throttle<Self, S> {
    Publishers.Throttle(upstream: self, interval: interval, scheduler: scheduler, latest: latest)
  }

  /// Finishes, or fails with `customError`, if upstream sends nothing for
  /// `interval`.
  public func timeout<S: Scheduler>(_ interval: S.SchedulerTimeType.Stride, scheduler: S,
                                    options: S.SchedulerOptions? = nil,
                                    customError: (() -> Failure)? = nil) -> Publishers.Timeout<Self, S> {
    Publishers.Timeout(upstream: self, interval: interval, scheduler: scheduler,
                       options: options, customError: customError)
  }

  /// Subscribes to this publisher on `scheduler`.
  public func subscribe<S: Scheduler>(on scheduler: S, options: S.SchedulerOptions? = nil)
    -> Publishers.SubscribeOn<Self, S> {
    Publishers.SubscribeOn(upstream: self, scheduler: scheduler, options: options)
  }
}

// MARK: - Coding

/// A type that decodes values from an input, such as JSONDecoder.
public protocol TopLevelDecoder {
  associatedtype Input
  func decode<T: Decodable>(_ type: T.Type, from: Self.Input) throws -> T
}

/// A type that encodes values to an output, such as JSONEncoder.
public protocol TopLevelEncoder {
  associatedtype Output
  func encode<T: Encodable>(_ value: T) throws -> Self.Output
}

extension Publishers {
  /// A publisher that decodes upstream elements.
  public struct Decode<Upstream: Publisher, Output: Decodable, Coder: TopLevelDecoder>: Publisher
    where Upstream.Output == Coder.Input {
    public typealias Failure = Error

    public let upstream: Upstream
    private let decoder: Coder

    public init(upstream: Upstream, decoder: Coder) {
      self.upstream = upstream
      self.decoder = decoder
    }

    public func receive<S: Subscriber>(subscriber: S) where Output == S.Input, S.Failure == Error {
      let decoder = self.decoder
      upstream.tryMap { try decoder.decode(Output.self, from: $0) }.subscribe(subscriber)
    }
  }

  /// A publisher that encodes upstream elements.
  public struct Encode<Upstream: Publisher, Coder: TopLevelEncoder>: Publisher
    where Upstream.Output: Encodable {
    public typealias Failure = Error
    public typealias Output = Coder.Output

    public let upstream: Upstream
    private let encoder: Coder

    public init(upstream: Upstream, encoder: Coder) {
      self.upstream = upstream
      self.encoder = encoder
    }

    public func receive<S: Subscriber>(subscriber: S) where Coder.Output == S.Input, S.Failure == Error {
      let encoder = self.encoder
      upstream.tryMap { try encoder.encode($0) }.subscribe(subscriber)
    }
  }
}

extension Publisher {
  /// Decodes each element with `decoder`.
  public func decode<Item: Decodable, Coder: TopLevelDecoder>(type: Item.Type, decoder: Coder)
    -> Publishers.Decode<Self, Item, Coder> where Output == Coder.Input {
    Publishers.Decode(upstream: self, decoder: decoder)
  }
}

extension Publisher where Output: Encodable {
  /// Encodes each element with `encoder`.
  public func encode<Coder: TopLevelEncoder>(encoder: Coder) -> Publishers.Encode<Self, Coder> {
    Publishers.Encode(upstream: self, encoder: encoder)
  }
}
