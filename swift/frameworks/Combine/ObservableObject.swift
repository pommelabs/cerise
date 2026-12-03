// ObservableObject and @Published.
//
// Written for cerise from Apple's public documentation. See Core.swift.

import ObjectiveC

/// A type of object with a publisher that emits before the object has
/// changed.
public protocol ObservableObject: AnyObject {
  /// The type of publisher that emits before the object has changed.
  associatedtype ObjectWillChangePublisher: Publisher = ObservableObjectPublisher
    where Self.ObjectWillChangePublisher.Failure == Never

  /// A publisher that emits before the object has changed.
  var objectWillChange: Self.ObjectWillChangePublisher { get }
}

nonisolated(unsafe) private var _objectWillChangeKey: UInt8 = 0
private let _objectWillChangeLock = _Lock()

extension ObservableObject where Self.ObjectWillChangePublisher == ObservableObjectPublisher {
  /// A publisher that emits before the object has changed. Each object has
  /// one, made on first use; its `@Published` properties send through it.
  public var objectWillChange: ObservableObjectPublisher {
    return _objectWillChangeLock.withLock {
      if let p = objc_getAssociatedObject(self, &_objectWillChangeKey)
        as? ObservableObjectPublisher {
        return p
      }
      let p = ObservableObjectPublisher()
      objc_setAssociatedObject(self, &_objectWillChangeKey, p, .OBJC_ASSOCIATION_RETAIN)
      return p
    }
  }
}

/// A publisher that publishes changes from observable objects.
final public class ObservableObjectPublisher: Publisher {
  public typealias Output = Void
  public typealias Failure = Never

  private let subject = PassthroughSubject<Void, Never>()

  /// Creates an observable object publisher instance.
  public init() {}

  final public func receive<S: Subscriber>(subscriber: S)
    where S.Failure == Never, S.Input == () {
    subject.receive(subscriber: subscriber)
  }

  /// Sends the changed value to the downstream subscriber.
  final public func send() {
    subject.send(())
  }
}

/// Sends `objectWillChange` for an object whose publisher is the default
/// one.
private func _sendWillChange<O: ObservableObject>(_ object: O) {
  (object.objectWillChange as Any as? ObservableObjectPublisher)?.send()
}

/// A type that publishes a property marked with an attribute.
@propertyWrapper public struct Published<Value> {
  private var subject: CurrentValueSubject<Value, Never>?
  private var initial: Value?

  /// Creates the published instance with an initial wrapped value.
  public init(wrappedValue: Value) {
    initial = wrappedValue
  }

  /// Creates the published instance with an initial value.
  public init(initialValue: Value) {
    initial = initialValue
  }

  /// A publisher for properties marked with the `@Published` attribute.
  public struct Publisher: Combine.Publisher {
    public typealias Output = Value
    public typealias Failure = Never

    fileprivate let subject: CurrentValueSubject<Value, Never>

    fileprivate init(_ subject: CurrentValueSubject<Value, Never>) {
      self.subject = subject
    }

    public func receive<S: Subscriber>(subscriber: S)
      where Value == S.Input, S.Failure == Never {
      subject.receive(subscriber: subscriber)
    }
  }

  @available(*, unavailable, message: "@Published is only available on properties of classes")
  public var wrappedValue: Value {
    get { fatalError() }
    set { fatalError() }
  }

  /// The property for which this instance exposes a publisher.
  public var projectedValue: Published<Value>.Publisher {
    mutating get { return Publisher(storage()) }
    set { subject = newValue.subject }
  }

  private mutating func storage() -> CurrentValueSubject<Value, Never> {
    if let s = subject { return s }
    let s = CurrentValueSubject<Value, Never>(initial!)
    subject = s
    initial = nil
    return s
  }

  public static subscript<EnclosingSelf: AnyObject>(
    _enclosingInstance object: EnclosingSelf,
    wrapped wrappedKeyPath: ReferenceWritableKeyPath<EnclosingSelf, Value>,
    storage storageKeyPath: ReferenceWritableKeyPath<EnclosingSelf, Published<Value>>
  ) -> Value {
    get {
      return object[keyPath: storageKeyPath].storage().value
    }
    set {
      if let observable = object as? any ObservableObject {
        _sendWillChange(observable)
      }
      object[keyPath: storageKeyPath].storage().send(newValue)
    }
  }
}

extension Publisher where Self.Failure == Never {
  /// Republishes elements received from a publisher, by assigning them to a
  /// property marked as a publisher.
  public func assign(to published: inout Published<Self.Output>.Publisher) {
    let subject = published.subject
    _ = sink { subject.send($0) }
  }
}
