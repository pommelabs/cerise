// The os Swift overlay: OSAllocatedUnfairLock (iOS 16), an os_unfair_lock
// in its own heap allocation together with the state it protects.
//
// Written from Apple's OSAllocatedUnfairLock documentation. Every member is
// emitted into the app, so the lock needs nothing from the OS library beyond
// the os_unfair_lock functions.

@available(macOS 13.0, iOS 16.0, tvOS 16.0, watchOS 9.0, *)
@frozen
public struct OSAllocatedUnfairLock<State>: @unchecked Sendable {
  @usableFromInline
  internal let __lock: ManagedBuffer<State, os_unfair_lock>

  /// Whether the current thread must, or must not, own the lock.
  @frozen
  public enum Ownership: Hashable, Sendable {
    case owner
    case notOwner
  }

  @_alwaysEmitIntoClient
  public init(uncheckedState initialState: State) {
    __lock = .create(minimumCapacity: 1) { buffer in
      buffer.withUnsafeMutablePointerToElements { $0.initialize(to: os_unfair_lock()) }
      return initialState
    }
  }

  @_alwaysEmitIntoClient
  public init(initialState: State) where State: Sendable {
    self.init(uncheckedState: initialState)
  }

  @_alwaysEmitIntoClient
  public func withLockUnchecked<R>(_ body: (inout State) throws -> R) rethrows -> R {
    try __lock.withUnsafeMutablePointers { state, lock in
      os_unfair_lock_lock(lock)
      defer { os_unfair_lock_unlock(lock) }
      return try body(&state.pointee)
    }
  }

  @_alwaysEmitIntoClient
  public func withLock<R: Sendable>(
    _ body: @Sendable (inout State) throws -> R
  ) rethrows -> R where State: Sendable {
    try withLockUnchecked(body)
  }

  @_alwaysEmitIntoClient
  public func withLockIfAvailableUnchecked<R>(
    _ body: (inout State) throws -> R
  ) rethrows -> R? {
    try __lock.withUnsafeMutablePointers { state, lock in
      guard os_unfair_lock_trylock(lock) else { return nil }
      defer { os_unfair_lock_unlock(lock) }
      return try body(&state.pointee)
    }
  }

  @_alwaysEmitIntoClient
  public func withLockIfAvailable<R: Sendable>(
    _ body: @Sendable (inout State) throws -> R
  ) rethrows -> R? where State: Sendable {
    try withLockIfAvailableUnchecked(body)
  }

  /// Stops the process if the current thread's ownership of the lock isn't
  /// `condition`.
  @_alwaysEmitIntoClient
  public func precondition(_ condition: Ownership) {
    __lock.withUnsafeMutablePointerToElements { lock in
      switch condition {
      case .owner: os_unfair_lock_assert_owner(lock)
      case .notOwner: os_unfair_lock_assert_not_owner(lock)
      }
    }
  }
}

@available(macOS 13.0, iOS 16.0, tvOS 16.0, watchOS 9.0, *)
extension OSAllocatedUnfairLock where State == () {
  @_alwaysEmitIntoClient
  public init() {
    self.init(uncheckedState: ())
  }

  @_alwaysEmitIntoClient
  public func lock() {
    __lock.withUnsafeMutablePointerToElements { os_unfair_lock_lock($0) }
  }

  @_alwaysEmitIntoClient
  public func unlock() {
    __lock.withUnsafeMutablePointerToElements { os_unfair_lock_unlock($0) }
  }

  @_alwaysEmitIntoClient
  public func lockIfAvailable() -> Bool {
    __lock.withUnsafeMutablePointerToElements { os_unfair_lock_trylock($0) }
  }

  @_alwaysEmitIntoClient
  public func withLockUnchecked<R>(_ body: () throws -> R) rethrows -> R {
    try withLockUnchecked { (_: inout ()) in try body() }
  }

  @_alwaysEmitIntoClient
  public func withLock<R: Sendable>(_ body: @Sendable () throws -> R) rethrows -> R {
    try withLockUnchecked { (_: inout ()) in try body() }
  }

  @_alwaysEmitIntoClient
  public func withLockIfAvailableUnchecked<R>(_ body: () throws -> R) rethrows -> R? {
    try withLockIfAvailableUnchecked { (_: inout ()) in try body() }
  }

  @_alwaysEmitIntoClient
  public func withLockIfAvailable<R: Sendable>(
    _ body: @Sendable () throws -> R
  ) rethrows -> R? {
    try withLockIfAvailableUnchecked { (_: inout ()) in try body() }
  }
}
