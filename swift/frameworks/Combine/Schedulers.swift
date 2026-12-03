// Schedulers, and the operators that use them.
//
// Written for cerise from Apple's public documentation. See Core.swift.

/// A protocol that provides to a scheduler with an expression for relative
/// time.
public protocol SchedulerTimeIntervalConvertible {
  static func seconds(_ s: Int) -> Self
  static func seconds(_ s: Double) -> Self
  static func milliseconds(_ ms: Int) -> Self
  static func microseconds(_ us: Int) -> Self
  static func nanoseconds(_ ns: Int) -> Self
}

/// A protocol that defines when and how to execute a closure.
public protocol Scheduler<SchedulerTimeType> {
  /// Describes an instant in time for this scheduler.
  associatedtype SchedulerTimeType: Strideable
    where Self.SchedulerTimeType.Stride: SchedulerTimeIntervalConvertible
  /// A type that defines options accepted by the scheduler.
  associatedtype SchedulerOptions

  /// This scheduler's definition of the current moment in time.
  var now: Self.SchedulerTimeType { get }
  /// The minimum tolerance allowed by the scheduler.
  var minimumTolerance: Self.SchedulerTimeType.Stride { get }

  /// Performs the action at the next possible opportunity.
  func schedule(options: Self.SchedulerOptions?, _ action: @escaping () -> Void)
  /// Performs the action at some time after the specified date.
  func schedule(after date: Self.SchedulerTimeType,
                tolerance: Self.SchedulerTimeType.Stride,
                options: Self.SchedulerOptions?, _ action: @escaping () -> Void)
  /// Performs the action at some time after the specified date, at the
  /// specified frequency, optionally taking into account tolerance if
  /// possible.
  func schedule(after date: Self.SchedulerTimeType,
                interval: Self.SchedulerTimeType.Stride,
                tolerance: Self.SchedulerTimeType.Stride,
                options: Self.SchedulerOptions?,
                _ action: @escaping () -> Void) -> Cancellable
}

extension Scheduler {
  public func schedule(after date: Self.SchedulerTimeType,
                       tolerance: Self.SchedulerTimeType.Stride,
                       _ action: @escaping () -> Void) {
    schedule(after: date, tolerance: tolerance, options: nil, action)
  }

  public func schedule(after date: Self.SchedulerTimeType, _ action: @escaping () -> Void) {
    schedule(after: date, tolerance: minimumTolerance, options: nil, action)
  }

  public func schedule(_ action: @escaping () -> Void) {
    schedule(options: nil, action)
  }

  public func schedule(after date: Self.SchedulerTimeType,
                       interval: Self.SchedulerTimeType.Stride,
                       tolerance: Self.SchedulerTimeType.Stride,
                       _ action: @escaping () -> Void) -> Cancellable {
    return schedule(after: date, interval: interval, tolerance: tolerance, options: nil, action)
  }

  public func schedule(after date: Self.SchedulerTimeType,
                       interval: Self.SchedulerTimeType.Stride,
                       _ action: @escaping () -> Void) -> Cancellable {
    return schedule(after: date, interval: interval, tolerance: minimumTolerance,
                    options: nil, action)
  }
}

/// A scheduler for performing synchronous actions.
public struct ImmediateScheduler: Scheduler {
  /// The time type used by the immediate scheduler.
  public struct SchedulerTimeType: Strideable {
    /// The increment by which the immediate scheduler counts time.
    public struct Stride: ExpressibleByFloatLiteral, Comparable, SignedNumeric,
      Codable, SchedulerTimeIntervalConvertible {
      public typealias FloatLiteralType = Double
      public typealias IntegerLiteralType = Int
      public typealias Magnitude = Int

      /// The value of this time interval in seconds.
      public var magnitude: Int

      public init(_ value: Int) { magnitude = value }
      public init(integerLiteral value: Int) { magnitude = value }
      public init(floatLiteral value: Double) { magnitude = Int(value) }
      public init?<T: BinaryInteger>(exactly source: T) {
        guard let v = Int(exactly: source) else { return nil }
        magnitude = v
      }

      public static func < (lhs: Stride, rhs: Stride) -> Bool { lhs.magnitude < rhs.magnitude }
      public static func * (lhs: Stride, rhs: Stride) -> Stride {
        Stride(lhs.magnitude * rhs.magnitude)
      }
      public static func + (lhs: Stride, rhs: Stride) -> Stride {
        Stride(lhs.magnitude + rhs.magnitude)
      }
      public static func - (lhs: Stride, rhs: Stride) -> Stride {
        Stride(lhs.magnitude - rhs.magnitude)
      }
      public static func -= (lhs: inout Stride, rhs: Stride) { lhs = lhs - rhs }
      public static func *= (lhs: inout Stride, rhs: Stride) { lhs = lhs * rhs }
      public static func += (lhs: inout Stride, rhs: Stride) { lhs = lhs + rhs }

      public static func seconds(_ s: Int) -> Stride { Stride(0) }
      public static func seconds(_ s: Double) -> Stride { Stride(0) }
      public static func milliseconds(_ ms: Int) -> Stride { Stride(0) }
      public static func microseconds(_ us: Int) -> Stride { Stride(0) }
      public static func nanoseconds(_ ns: Int) -> Stride { Stride(0) }
    }

    internal init() {}

    public func distance(to other: SchedulerTimeType) -> Stride { Stride(0) }
    public func advanced(by n: Stride) -> SchedulerTimeType { self }
  }

  public typealias SchedulerOptions = Never

  /// The shared instance of the immediate scheduler.
  public static let shared = ImmediateScheduler()

  public var now: SchedulerTimeType { SchedulerTimeType() }
  public var minimumTolerance: SchedulerTimeType.Stride { SchedulerTimeType.Stride(0) }

  public func schedule(options: SchedulerOptions?, _ action: @escaping () -> Void) {
    action()
  }

  public func schedule(after date: SchedulerTimeType, tolerance: SchedulerTimeType.Stride,
                       options: SchedulerOptions?, _ action: @escaping () -> Void) {
    action()
  }

  @discardableResult
  public func schedule(after date: SchedulerTimeType, interval: SchedulerTimeType.Stride,
                       tolerance: SchedulerTimeType.Stride, options: SchedulerOptions?,
                       _ action: @escaping () -> Void) -> Cancellable {
    action()
    return AnyCancellable {}
  }
}

/// Delivers upstream values to the downstream subscriber on a scheduler.
internal final class _ReceiveOnSubscriber<Upstream: Publisher, Downstream: Subscriber,
  Context: Scheduler>: Subscriber, Subscription
  where Downstream.Input == Upstream.Output, Downstream.Failure == Upstream.Failure {
  typealias Input = Upstream.Output
  typealias Failure = Upstream.Failure

  private let downstream: Downstream
  private let scheduler: Context
  private let options: Context.SchedulerOptions?
  private let upstream = _UpstreamHolder()

  internal init(_ downstream: Downstream, _ scheduler: Context,
                _ options: Context.SchedulerOptions?) {
    self.downstream = downstream
    self.scheduler = scheduler
    self.options = options
  }

  func receive(subscription: Subscription) {
    if upstream.set(subscription) { downstream.receive(subscription: self) }
  }

  func receive(_ input: Input) -> Subscribers.Demand {
    scheduler.schedule(options: options) { [self] in
      let more = downstream.receive(input)
      if more > 0 { request(more) }
    }
    return .none
  }

  func receive(completion: Subscribers.Completion<Failure>) {
    scheduler.schedule(options: options) { [self] in
      upstream.clear()
      downstream.receive(completion: completion)
    }
  }

  func request(_ demand: Subscribers.Demand) {
    upstream.current?.request(demand)
  }

  func cancel() {
    upstream.cancel()
  }
}

/// Publishes an element only after a quiet period on the scheduler.
internal final class _DebounceSubscriber<Upstream: Publisher, Downstream: Subscriber,
  Context: Scheduler>: Subscriber, Subscription
  where Downstream.Input == Upstream.Output, Downstream.Failure == Upstream.Failure {
  typealias Input = Upstream.Output
  typealias Failure = Upstream.Failure

  private let downstream: Downstream
  private let dueTime: Context.SchedulerTimeType.Stride
  private let scheduler: Context
  private let options: Context.SchedulerOptions?
  private let upstream = _UpstreamHolder()
  private let lock = _Lock()
  private var generation = 0
  private var demand: Subscribers.Demand = .none

  internal init(_ downstream: Downstream, _ dueTime: Context.SchedulerTimeType.Stride,
                _ scheduler: Context, _ options: Context.SchedulerOptions?) {
    self.downstream = downstream
    self.dueTime = dueTime
    self.scheduler = scheduler
    self.options = options
  }

  func receive(subscription: Subscription) {
    if upstream.set(subscription) {
      downstream.receive(subscription: self)
      subscription.request(.unlimited)
    }
  }

  func receive(_ input: Input) -> Subscribers.Demand {
    let mine = lock.withLock { () -> Int in
      generation += 1
      return generation
    }
    scheduler.schedule(after: scheduler.now.advanced(by: dueTime),
                       tolerance: scheduler.minimumTolerance, options: options) { [self] in
      let send = lock.withLock { () -> Bool in
        guard generation == mine, demand > 0 else { return false }
        demand -= 1
        return true
      }
      guard send else { return }
      let more = downstream.receive(input)
      if more > 0 { lock.withLock { demand += more } }
    }
    return .none
  }

  func receive(completion: Subscribers.Completion<Failure>) {
    scheduler.schedule(options: options) { [self] in
      upstream.clear()
      downstream.receive(completion: completion)
    }
  }

  func request(_ d: Subscribers.Demand) {
    lock.withLock { demand += d }
  }

  func cancel() {
    upstream.cancel()
  }
}

extension Publishers {
  /// A publisher that delivers elements to its downstream subscriber on a
  /// specific scheduler.
  public struct ReceiveOn<Upstream: Publisher, Context: Scheduler>: Publisher {
    public typealias Output = Upstream.Output
    public typealias Failure = Upstream.Failure

    public let upstream: Upstream
    /// The scheduler the publisher uses to deliver elements.
    public let scheduler: Context
    /// Scheduler options that customize the delivery of elements.
    public let options: Context.SchedulerOptions?

    public init(upstream: Upstream, scheduler: Context, options: Context.SchedulerOptions?) {
      self.upstream = upstream
      self.scheduler = scheduler
      self.options = options
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Upstream.Failure == S.Failure, Upstream.Output == S.Input {
      upstream.subscribe(_ReceiveOnSubscriber<Upstream, S, Context>(subscriber, scheduler, options))
    }
  }

  /// A publisher that publishes elements only after a specified time
  /// interval elapses between events.
  public struct Debounce<Upstream: Publisher, Context: Scheduler>: Publisher {
    public typealias Output = Upstream.Output
    public typealias Failure = Upstream.Failure

    public let upstream: Upstream
    /// The amount of time the publisher should wait before publishing an
    /// element.
    public let dueTime: Context.SchedulerTimeType.Stride
    /// The scheduler on which this publisher delivers elements.
    public let scheduler: Context
    /// Scheduler options that customize this publisher's delivery of
    /// elements.
    public let options: Context.SchedulerOptions?

    public init(upstream: Upstream, dueTime: Context.SchedulerTimeType.Stride,
                scheduler: Context, options: Context.SchedulerOptions?) {
      self.upstream = upstream
      self.dueTime = dueTime
      self.scheduler = scheduler
      self.options = options
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Upstream.Failure == S.Failure, Upstream.Output == S.Input {
      upstream.subscribe(_DebounceSubscriber<Upstream, S, Context>(
        subscriber, dueTime, scheduler, options))
    }
  }
}

extension Publisher {
  /// Specifies the scheduler on which to receive elements from the
  /// publisher.
  public func receive<S: Scheduler>(on scheduler: S, options: S.SchedulerOptions? = nil)
    -> Publishers.ReceiveOn<Self, S> {
    return Publishers.ReceiveOn(upstream: self, scheduler: scheduler, options: options)
  }

  /// Publishes elements only after a specified time interval elapses
  /// between events.
  public func debounce<S: Scheduler>(for dueTime: S.SchedulerTimeType.Stride, scheduler: S,
                                     options: S.SchedulerOptions? = nil)
    -> Publishers.Debounce<Self, S> {
    return Publishers.Debounce(upstream: self, dueTime: dueTime, scheduler: scheduler,
                               options: options)
  }
}
