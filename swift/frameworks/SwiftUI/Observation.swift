// @ObservedObject.
//
// Written for cerise from Apple's public SwiftUI documentation
// (developer.apple.com/documentation/swiftui/observedobject).

import Combine
import UIKit

/// A property wrapper type that subscribes to an observable object and
/// updates the view when the object changes.
@available(iOS 13.0, *)
@propertyWrapper
public struct ObservedObject<ObjectType: ObservableObject>: DynamicProperty {
  /// Makes bindings to the properties of the observed object.
  @dynamicMemberLookup
  public struct Wrapper {
    internal let root: ObjectType

    /// A binding to the value of the given key path of the object.
    public subscript<Subject>(
      dynamicMember keyPath: ReferenceWritableKeyPath<ObjectType, Subject>
    ) -> Binding<Subject> {
      let root = self.root
      return Binding(get: { root[keyPath: keyPath] }, set: { root[keyPath: keyPath] = $0 })
    }
  }

  /// The object the view observes.
  public var wrappedValue: ObjectType

  public init(initialValue: ObjectType) { self.wrappedValue = initialValue }
  public init(wrappedValue: ObjectType) { self.wrappedValue = wrappedValue }

  /// Bindings to the object's properties, as `$property`.
  public var projectedValue: ObservedObject<ObjectType>.Wrapper { Wrapper(root: wrappedValue) }
}

/// An `@ObservedObject`'s subscription, which the host keeps between
/// updates so the view is updated when the object will change.
@available(iOS 13.0, *)
final class _ObservationBox {
  weak var object: AnyObject?
  var cancellable: AnyCancellable?
}

@available(iOS 13.0, *)
extension ObservedObject: _HostedProperty {
  static func _attach(_ pointer: UnsafeMutableRawPointer, kept: AnyObject?, host: _GraphHost) -> AnyObject {
    let object = pointer.assumingMemoryBound(to: ObservedObject<ObjectType>.self).pointee.wrappedValue
    let box = (kept as? _ObservationBox) ?? _ObservationBox()
    if box.object !== object {
      box.object = object
      box.cancellable = object.objectWillChange.sink { [weak host] _ in
        // Like `State`'s setter, apps change observed objects from their
        // main-actor code.
        MainActor.assumeIsolated { host?.invalidate() }
      }
    }
    return box
  }
}
