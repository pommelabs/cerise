// TipKit parameters and the #Rule macro.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/tipkit: Tips.Parameter,
// Tips.ParameterOption, Rule(_:_:)). Parameter values live in memory for
// the life of the process. banane expands #Rule (module TipKitMacros) to
// Tips.Rule with the same arguments and closure.

import Foundation

@available(iOS 17.0, *)
extension Tips {
  /// An option for a tip parameter.
  public struct ParameterOption: Sendable {
    internal let _id: Int
    /// The value isn't saved between launches.
    public static let transient = ParameterOption(_id: 0)
  }

  /// A value that tip rules can depend on.
  @propertyWrapper
  public struct Parameter<Value: Codable & Sendable>: Sendable {
    internal final class _Box: @unchecked Sendable {
      let lock = NSLock()
      var value: Value
      init(_ value: Value) { self.value = value }
    }
    internal let _box: _Box
    /// The parameter's identifier.
    public let id: String

    public init(wrappedValue: Value, _ options: Tips.ParameterOption...) {
      self._box = _Box(wrappedValue)
      self.id = UUID().uuidString
    }

    public init(wrappedValue: Value, _ id: String, _ options: Tips.ParameterOption...) {
      self._box = _Box(wrappedValue)
      self.id = id
    }

    public var wrappedValue: Value {
      get { _box.lock.lock(); defer { _box.lock.unlock() }; return _box.value }
      nonmutating set { _box.lock.lock(); _box.value = newValue; _box.lock.unlock() }
    }

    public var projectedValue: Tips.Parameter<Value> { self }
  }
}

@available(iOS 17.0, *)
extension Tip {
  public typealias Parameter<Value: Codable & Sendable> = Tips.Parameter<Value>
}

@available(iOS 17.0, *)
internal struct _UncheckedSendable<T>: @unchecked Sendable {
  let value: T
}

@available(iOS 17.0, *)
extension Tips.Rule {
  /// A rule on one parameter's value.
  public init<A>(_ a: Tips.Parameter<A>, _ body: @escaping (A) -> Bool) {
    let body = _UncheckedSendable(value: body)
    self.init { body.value(a.wrappedValue) }
  }

  /// A rule on two parameters' values.
  public init<A, B>(_ a: Tips.Parameter<A>, _ b: Tips.Parameter<B>, _ body: @escaping (A, B) -> Bool) {
    let body = _UncheckedSendable(value: body)
    self.init { body.value(a.wrappedValue, b.wrappedValue) }
  }
}

/// A rule on a tip parameter's value.
@available(iOS 17.0, *)
@freestanding(expression)
public macro Rule<A>(_ a: Tips.Parameter<A>, _ body: (A) -> Bool) -> Tips.Rule =
  #externalMacro(module: "TipKitMacros", type: "RuleMacro")

/// A rule on two tip parameters' values.
@available(iOS 17.0, *)
@freestanding(expression)
public macro Rule<A, B>(_ a: Tips.Parameter<A>, _ b: Tips.Parameter<B>, _ body: (A, B) -> Bool) -> Tips.Rule =
  #externalMacro(module: "TipKitMacros", type: "RuleMacro")
