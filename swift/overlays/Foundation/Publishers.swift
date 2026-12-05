// Foundation's Combine API: NotificationCenter's publisher, and the
// TopLevelEncoder and TopLevelDecoder conformances of the JSON coders.
//
// Written for cerise from Apple's public documentation.

import Combine

extension JSONEncoder: TopLevelEncoder {}

extension JSONDecoder: TopLevelDecoder {}

extension NotificationCenter {
  /// A publisher that emits elements when broadcasting notifications.
  public struct Publisher: Combine.Publisher {
    public typealias Output = Notification
    public typealias Failure = Never

    /// The notification center this publisher uses as a source.
    public let center: NotificationCenter
    /// The name of notifications published by this publisher.
    public let name: Notification.Name
    /// The object posting the named notification.
    public let object: AnyObject?

    public init(center: NotificationCenter, name: Notification.Name, object: AnyObject? = nil) {
      self.center = center
      self.name = name
      self.object = object
    }

    public func receive<S: Subscriber>(subscriber: S)
    where S.Input == Notification, S.Failure == Never {
      let subscription = _NotificationSubscription(subscriber)
      subscriber.receive(subscription: subscription)
      subscription.observe(center, name, object)
    }
  }

  /// Returns a publisher that emits events when broadcasting notifications.
  public func publisher(for name: Notification.Name, object: AnyObject? = nil)
    -> NotificationCenter.Publisher {
    Publisher(center: self, name: name, object: object)
  }
}

extension NotificationCenter.Publisher: Equatable {
  public static func == (lhs: NotificationCenter.Publisher, rhs: NotificationCenter.Publisher) -> Bool {
    lhs.center === rhs.center && lhs.name == rhs.name && lhs.object === rhs.object
  }
}

/// Delivers notifications to a subscriber while it has demand, and stops
/// observing when cancelled.
private final class _NotificationSubscription<S: Subscriber>: Subscription
where S.Input == Notification, S.Failure == Never {
  private let lock = NSLock()
  private var subscriber: S?
  private var demand = Subscribers.Demand.none
  private var center: NotificationCenter?
  private var token: NSObjectProtocol?

  init(_ subscriber: S) { self.subscriber = subscriber }

  func observe(_ center: NotificationCenter, _ name: Notification.Name, _ object: AnyObject?) {
    let token = center.addObserver(forName: name, object: object, queue: nil) { [weak self] note in
      self?.deliver(note)
    }
    lock.lock()
    let cancelled = subscriber == nil
    if !cancelled {
      self.center = center
      self.token = token
    }
    lock.unlock()
    if cancelled { center.removeObserver(token) }
  }

  private func deliver(_ note: Notification) {
    lock.lock()
    guard let subscriber, demand > 0 else {
      lock.unlock()
      return
    }
    demand -= 1
    lock.unlock()
    let more = subscriber.receive(note)
    lock.lock()
    demand += more
    lock.unlock()
  }

  func request(_ demand: Subscribers.Demand) {
    lock.lock()
    self.demand += demand
    lock.unlock()
  }

  func cancel() {
    lock.lock()
    let center = self.center, token = self.token
    subscriber = nil
    self.center = nil
    self.token = nil
    lock.unlock()
    if let center, let token { center.removeObserver(token) }
  }
}
