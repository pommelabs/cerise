// Combine: publishers, subscribers and the types around them.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/combine). Names, labels and generic
// signatures follow the documentation and the symbols that Expo's prebuilt
// frameworks (built with Xcode) import. Bodies are cerise's own. See
// swift/README.md.

import Darwin

/// A type that publishes a unique identifier.
public protocol CustomCombineIdentifierConvertible {
  /// A unique identifier for publisher streams.
  var combineIdentifier: CombineIdentifier { get }
}

extension CustomCombineIdentifierConvertible where Self: AnyObject {
  public var combineIdentifier: CombineIdentifier {
    return CombineIdentifier(self)
  }
}

/// A unique identifier for identifying publisher streams.
public struct CombineIdentifier: Hashable, CustomStringConvertible {
  private let rawValue: UInt64

  /// Creates a unique identifier.
  public init() {
    rawValue = _nextCombineIdentifier()
  }

  /// Creates an identifier from an object's address.
  public init(_ obj: AnyObject) {
    rawValue = UInt64(UInt(bitPattern: ObjectIdentifier(obj).hashValue))
  }

  public var description: String {
    return "0x" + String(rawValue, radix: 16)
  }
}

private let _identifierLock = _Lock()
nonisolated(unsafe) private var _identifierCounter: UInt64 = 0

private func _nextCombineIdentifier() -> UInt64 {
  return _identifierLock.withLock {
    _identifierCounter += 1
    return _identifierCounter
  }
}

/// A mutual-exclusion lock for Combine's own types.
internal final class _Lock: @unchecked Sendable {
  private let mutex: UnsafeMutablePointer<pthread_mutex_t>

  internal init() {
    mutex = UnsafeMutablePointer<pthread_mutex_t>.allocate(capacity: 1)
    mutex.initialize(to: pthread_mutex_t())
    pthread_mutex_init(mutex, nil)
  }

  deinit {
    pthread_mutex_destroy(mutex)
    mutex.deinitialize(count: 1)
    mutex.deallocate()
  }

  internal func lock() { pthread_mutex_lock(mutex) }
  internal func unlock() { pthread_mutex_unlock(mutex) }

  internal func withLock<R>(_ body: () throws -> R) rethrows -> R {
    lock()
    defer { unlock() }
    return try body()
  }
}

/// A protocol indicating that an activity or action supports cancellation.
public protocol Cancellable {
  /// Cancel the activity.
  func cancel()
}

/// A type-erasing cancellable object that executes a provided closure when
/// canceled, and cancels itself when deallocated.
final public class AnyCancellable: Cancellable, Hashable {
  private var cancelBody: (() -> Void)?
  private let lock = _Lock()

  /// Initializes the cancellable object with the given cancel-time closure.
  public init(_ cancel: @escaping () -> Void) {
    cancelBody = cancel
  }

  /// Initializes the cancellable object with the given cancellable.
  public init<C: Cancellable>(_ canceller: C) {
    cancelBody = canceller.cancel
  }

  deinit {
    cancel()
  }

  final public func cancel() {
    let body: (() -> Void)? = lock.withLock {
      let b = cancelBody
      cancelBody = nil
      return b
    }
    body?()
  }

  final public func hash(into hasher: inout Hasher) {
    hasher.combine(ObjectIdentifier(self))
  }

  public static func == (lhs: AnyCancellable, rhs: AnyCancellable) -> Bool {
    return lhs === rhs
  }
}

extension AnyCancellable {
  /// Stores this type-erasing cancellable instance in the specified
  /// collection.
  final public func store<C: RangeReplaceableCollection>(in collection: inout C)
    where C.Element == AnyCancellable {
    collection.append(self)
  }

  /// Stores this type-erasing cancellable instance in the specified set.
  final public func store(in set: inout Set<AnyCancellable>) {
    set.insert(self)
  }
}

extension Cancellable {
  /// Stores this cancellable instance in the specified collection.
  public func store<C: RangeReplaceableCollection>(in collection: inout C)
    where C.Element == AnyCancellable {
    AnyCancellable(self).store(in: &collection)
  }

  /// Stores this cancellable instance in the specified set.
  public func store(in set: inout Set<AnyCancellable>) {
    AnyCancellable(self).store(in: &set)
  }
}

/// Declares that a type can transmit a sequence of values over time.
public protocol Publisher<Output, Failure> {
  /// The kind of values published by this publisher.
  associatedtype Output
  /// The kind of errors this publisher might publish.
  associatedtype Failure: Error

  /// Attaches the specified subscriber to this publisher.
  func receive<S: Subscriber>(subscriber: S)
    where Self.Failure == S.Failure, Self.Output == S.Input
}

extension Publisher {
  /// Attaches the specified subscriber to this publisher.
  public func subscribe<S: Subscriber>(_ subscriber: S)
    where Self.Failure == S.Failure, Self.Output == S.Input {
    receive(subscriber: subscriber)
  }
}

/// A protocol that declares a type that can receive input from a publisher.
public protocol Subscriber<Input, Failure>: CustomCombineIdentifierConvertible {
  /// The kind of values this subscriber receives.
  associatedtype Input
  /// The kind of errors this subscriber might receive.
  associatedtype Failure: Error

  /// Tells the subscriber that it has successfully subscribed to the
  /// publisher and may request items.
  func receive(subscription: Subscription)
  /// Tells the subscriber that the publisher has produced an element.
  func receive(_ input: Self.Input) -> Subscribers.Demand
  /// Tells the subscriber that the publisher has completed publishing.
  func receive(completion: Subscribers.Completion<Self.Failure>)
}

extension Subscriber where Self.Input == () {
  /// Tells the subscriber that a publisher of void elements is ready to
  /// receive further requests.
  public func receive() -> Subscribers.Demand {
    return receive(())
  }
}

/// A protocol representing the connection of a subscriber to a publisher.
public protocol Subscription: Cancellable, CustomCombineIdentifierConvertible {
  /// Tells a publisher that it may send more values to the subscriber.
  func request(_ demand: Subscribers.Demand)
}

/// A namespace for types that serve as subscribers.
public enum Subscribers {}

extension Subscribers {
  /// A signal that a publisher doesn't produce additional elements, either
  /// due to normal completion or an error.
  public enum Completion<Failure: Error> {
    /// The publisher finished normally.
    case finished
    /// The publisher stopped publishing due to the indicated error.
    case failure(Failure)
  }
}

extension Subscribers.Completion: Equatable where Failure: Equatable {}
extension Subscribers.Completion: Hashable where Failure: Hashable {}
extension Subscribers.Completion: Sendable where Failure: Sendable {}

extension Subscribers {
  /// A requested number of items, sent to a publisher from a subscriber
  /// through the subscription.
  @frozen public struct Demand: Equatable, Comparable, Hashable,
    CustomStringConvertible, Sendable {
    @usableFromInline internal let rawValue: UInt

    @inline(__always) @inlinable internal init(rawValue: UInt) {
      self.rawValue = min(UInt(Int.max) + 1, rawValue)
    }

    /// A request for as many values as the publisher can produce.
    public static let unlimited = Demand(rawValue: .max)

    /// A request for no elements from the publisher.
    public static let none: Demand = .max(0)

    /// Creates a demand for the given maximum number of elements.
    @inline(__always) @inlinable public static func max(_ value: Int) -> Demand {
      precondition(value >= 0, "demand cannot be negative")
      return Demand(rawValue: UInt(value))
    }

    public var description: String {
      return self == .unlimited ? "unlimited" : "max(\(rawValue))"
    }

    /// Returns the result of adding two demands.
    @inlinable public static func + (lhs: Demand, rhs: Demand) -> Demand {
      if lhs == .unlimited || rhs == .unlimited { return .unlimited }
      let (sum, overflow) = Int(lhs.rawValue).addingReportingOverflow(Int(rhs.rawValue))
      return overflow ? .unlimited : .max(sum)
    }

    @inlinable public static func += (lhs: inout Demand, rhs: Demand) {
      lhs = lhs + rhs
    }

    @inlinable public static func + (lhs: Demand, rhs: Int) -> Demand {
      if lhs == .unlimited { return .unlimited }
      let (sum, overflow) = Int(lhs.rawValue).addingReportingOverflow(rhs)
      return overflow ? .unlimited : .max(sum)
    }

    @inlinable public static func += (lhs: inout Demand, rhs: Int) {
      lhs = lhs + rhs
    }

    public static func * (lhs: Demand, rhs: Int) -> Demand {
      if lhs == .unlimited { return .unlimited }
      let (product, overflow) = Int(lhs.rawValue).multipliedReportingOverflow(by: rhs)
      return overflow ? .unlimited : .max(product)
    }

    @inlinable public static func *= (lhs: inout Demand, rhs: Int) {
      lhs = lhs * rhs
    }

    /// Returns the result of subtracting one demand from another; unlimited
    /// stays unlimited, and the result is never below zero.
    @inlinable public static func - (lhs: Demand, rhs: Demand) -> Demand {
      if lhs == .unlimited { return .unlimited }
      if rhs == .unlimited { return .none }
      return lhs.rawValue > rhs.rawValue ? Demand(rawValue: lhs.rawValue - rhs.rawValue) : .none
    }

    @inlinable public static func -= (lhs: inout Demand, rhs: Demand) {
      lhs = lhs - rhs
    }

    @inlinable public static func - (lhs: Demand, rhs: Int) -> Demand {
      if lhs == .unlimited { return .unlimited }
      let r = Int(lhs.rawValue) - rhs
      return r > 0 ? .max(r) : .none
    }

    @inlinable public static func -= (lhs: inout Demand, rhs: Int) {
      lhs = lhs - rhs
    }

    @inlinable public static func > (lhs: Demand, rhs: Int) -> Bool {
      return lhs == .unlimited || Int(lhs.rawValue) > rhs
    }

    @inlinable public static func >= (lhs: Demand, rhs: Int) -> Bool {
      return lhs == .unlimited || Int(lhs.rawValue) >= rhs
    }

    @inlinable public static func > (lhs: Int, rhs: Demand) -> Bool {
      return rhs != .unlimited && lhs > Int(rhs.rawValue)
    }

    @inlinable public static func >= (lhs: Int, rhs: Demand) -> Bool {
      return rhs != .unlimited && lhs >= Int(rhs.rawValue)
    }

    @inlinable public static func < (lhs: Demand, rhs: Int) -> Bool {
      return lhs != .unlimited && Int(lhs.rawValue) < rhs
    }

    @inlinable public static func < (lhs: Int, rhs: Demand) -> Bool {
      return rhs == .unlimited || lhs < Int(rhs.rawValue)
    }

    @inlinable public static func <= (lhs: Demand, rhs: Int) -> Bool {
      return lhs != .unlimited && Int(lhs.rawValue) <= rhs
    }

    @inlinable public static func <= (lhs: Int, rhs: Demand) -> Bool {
      return rhs == .unlimited || lhs <= Int(rhs.rawValue)
    }

    @inlinable public static func < (lhs: Demand, rhs: Demand) -> Bool {
      return lhs.rawValue < rhs.rawValue
    }

    @inlinable public static func <= (lhs: Demand, rhs: Demand) -> Bool {
      return lhs.rawValue <= rhs.rawValue
    }

    @inlinable public static func >= (lhs: Demand, rhs: Demand) -> Bool {
      return lhs.rawValue >= rhs.rawValue
    }

    @inlinable public static func > (lhs: Demand, rhs: Demand) -> Bool {
      return lhs.rawValue > rhs.rawValue
    }

    @inlinable public static func == (lhs: Demand, rhs: Int) -> Bool {
      return lhs != .unlimited && Int(lhs.rawValue) == rhs
    }

    @inlinable public static func != (lhs: Demand, rhs: Int) -> Bool {
      return !(lhs == rhs)
    }

    @inlinable public static func == (lhs: Int, rhs: Demand) -> Bool {
      return rhs == lhs
    }

    @inlinable public static func != (lhs: Int, rhs: Demand) -> Bool {
      return rhs != lhs
    }

    @inlinable public static func == (lhs: Demand, rhs: Demand) -> Bool {
      return lhs.rawValue == rhs.rawValue
    }

    /// The number of requested values, or nil if unlimited.
    @inlinable public var max: Int? {
      return self == .unlimited ? nil : Int(rawValue)
    }
  }
}

/// A namespace for types that serve as publishers.
public enum Publishers {}
