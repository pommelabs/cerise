// Animations, transactions and transitions.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui/animations). cerise's SwiftUI
// runtime doesn't animate yet: changes made in `withAnimation` apply at
// once, and transitions show and hide views without an effect. The types
// keep what apps put in them, so apps that compare or store them behave.

import UIKit

/// How a change to a view moves from its old state to its new one.
@available(iOS 13.0, *)
public struct Animation: Equatable, Sendable, CustomStringConvertible {
  internal enum _Curve: Equatable, Sendable {
    case linear, easeIn, easeOut, easeInOut, spring(response: Double, dampingFraction: Double)
  }

  internal var _curve: _Curve
  internal var _duration: Double
  internal var _delay: Double = 0
  internal var _speed: Double = 1
  internal var _repeatCount: Int? = 1
  internal var _autoreverses: Bool = false

  internal init(_ curve: _Curve, duration: Double) {
    _curve = curve
    _duration = duration
  }

  public var description: String { "Animation(\(_curve), duration: \(_duration))" }

  public static let `default` = Animation(.easeInOut, duration: 0.35)

  public static let linear = Animation(.linear, duration: 0.35)
  public static func linear(duration: Double) -> Animation { Animation(.linear, duration: duration) }
  public static let easeIn = Animation(.easeIn, duration: 0.35)
  public static func easeIn(duration: Double) -> Animation { Animation(.easeIn, duration: duration) }
  public static let easeOut = Animation(.easeOut, duration: 0.35)
  public static func easeOut(duration: Double) -> Animation { Animation(.easeOut, duration: duration) }
  public static let easeInOut = Animation(.easeInOut, duration: 0.35)
  public static func easeInOut(duration: Double) -> Animation { Animation(.easeInOut, duration: duration) }

  public static func spring(response: Double = 0.55, dampingFraction: Double = 0.825,
                            blendDuration: Double = 0) -> Animation {
    Animation(.spring(response: response, dampingFraction: dampingFraction), duration: response)
  }

  public static func interactiveSpring(response: Double = 0.15, dampingFraction: Double = 0.86,
                                       blendDuration: Double = 0.25) -> Animation {
    spring(response: response, dampingFraction: dampingFraction, blendDuration: blendDuration)
  }

  @available(iOS 13.0, *)
  public static var spring: Animation { spring() }
  @available(iOS 13.0, *)
  public static var interactiveSpring: Animation { interactiveSpring() }
  @available(iOS 13.0, *)
  public static var smooth: Animation { spring(response: 0.5, dampingFraction: 1) }
  @available(iOS 13.0, *)
  public static func smooth(duration: TimeInterval = 0.5, extraBounce: Double = 0) -> Animation {
    spring(response: duration, dampingFraction: 1 - extraBounce)
  }
  @available(iOS 13.0, *)
  public static var snappy: Animation { spring(response: 0.5, dampingFraction: 0.85) }
  @available(iOS 13.0, *)
  public static func snappy(duration: TimeInterval = 0.5, extraBounce: Double = 0) -> Animation {
    spring(response: duration, dampingFraction: 0.85 - extraBounce)
  }
  @available(iOS 13.0, *)
  public static var bouncy: Animation { spring(response: 0.5, dampingFraction: 0.7) }
  @available(iOS 13.0, *)
  public static func bouncy(duration: TimeInterval = 0.5, extraBounce: Double = 0) -> Animation {
    spring(response: duration, dampingFraction: 0.7 - extraBounce)
  }

  public func delay(_ delay: Double) -> Animation {
    var a = self
    a._delay += delay
    return a
  }

  public func speed(_ speed: Double) -> Animation {
    var a = self
    a._speed *= speed
    return a
  }

  public func repeatCount(_ repeatCount: Int, autoreverses: Bool = true) -> Animation {
    var a = self
    a._repeatCount = repeatCount
    a._autoreverses = autoreverses
    return a
  }

  public func repeatForever(autoreverses: Bool = true) -> Animation {
    var a = self
    a._repeatCount = nil
    a._autoreverses = autoreverses
    return a
  }
}

/// The context of the current state-processing update.
@available(iOS 13.0, *)
public struct Transaction {
  public var animation: Animation?
  public var disablesAnimations: Bool = false
  public var isContinuous: Bool = false

  nonisolated public init() {}

  nonisolated public init(animation: Animation?) {
    self.animation = animation
  }
}

/// The transaction of the update being made, for `withTransaction`.
@available(iOS 13.0, *)
nonisolated(unsafe) internal var _currentTransaction = Transaction()

/// Makes the changes in `body` with an animation.
@available(iOS 13.0, *)
public func withAnimation<Result>(_ animation: Animation? = .default,
                                  _ body: () throws -> Result) rethrows -> Result {
  try withTransaction(Transaction(animation: animation), body)
}

/// Makes the changes in `body` with an animation, and calls `completion`
/// when it has finished.
@available(iOS 17.0, *)
public func withAnimation<Result>(_ animation: Animation? = .default,
                                  completionCriteria: AnimationCompletionCriteria = .logicallyComplete,
                                  _ body: () throws -> Result,
                                  completion: @escaping () -> Void) rethrows -> Result {
  let result = try withAnimation(animation, body)
  // Nothing animates, so the animation is complete at once.
  DispatchQueue.main.async(execute: completion)
  return result
}

/// When an animation counts as finished, for `withAnimation`'s completion.
@available(iOS 17.0, *)
public struct AnimationCompletionCriteria: Hashable, Sendable {
  internal let _id: Int
  public static let logicallyComplete = AnimationCompletionCriteria(_id: 0)
  public static let removed = AnimationCompletionCriteria(_id: 1)
}

/// Makes the changes in `body` in the given transaction.
@available(iOS 13.0, *)
public func withTransaction<Result>(_ transaction: Transaction,
                                    _ body: () throws -> Result) rethrows -> Result {
  let saved = _currentTransaction
  _currentTransaction = transaction
  defer { _currentTransaction = saved }
  return try body()
}

/// Makes the changes in `body` with the transaction's value at `keyPath`
/// set.
@available(iOS 17.0, *)
public func withTransaction<R, V>(_ keyPath: WritableKeyPath<Transaction, V>, _ value: V,
                                  _ body: () throws -> R) rethrows -> R {
  var t = _currentTransaction
  t[keyPath: keyPath] = value
  return try withTransaction(t, body)
}

/// A type-erased transition: how a view appears and disappears.
@available(iOS 13.0, *)
public struct AnyTransition {
  internal enum _Kind {
    case identity, opacity, slide, scale(CGFloat), move(Edge), offset(CGSize)
    case push(Edge)
    indirect case asymmetric(AnyTransition, AnyTransition)
    indirect case combined(AnyTransition, AnyTransition)
    indirect case animated(AnyTransition, Animation?)
  }

  internal var _kind: _Kind

  internal init(_kind: _Kind) { self._kind = _kind }

  public static let identity = AnyTransition(_kind: .identity)
  public static let opacity = AnyTransition(_kind: .opacity)
  public static var slide: AnyTransition { AnyTransition(_kind: .slide) }
  public static var scale: AnyTransition { AnyTransition(_kind: .scale(0)) }
  public static func scale(scale: CGFloat, anchor: UnitPoint = .center) -> AnyTransition {
    AnyTransition(_kind: .scale(scale))
  }
  public static func move(edge: Edge) -> AnyTransition { AnyTransition(_kind: .move(edge)) }
  public static func offset(_ offset: CGSize) -> AnyTransition { AnyTransition(_kind: .offset(offset)) }
  public static func offset(x: CGFloat = 0, y: CGFloat = 0) -> AnyTransition {
    offset(CGSize(width: x, height: y))
  }
  @available(iOS 16.0, *)
  public static func push(from edge: Edge) -> AnyTransition { AnyTransition(_kind: .push(edge)) }

  public static func asymmetric(insertion: AnyTransition, removal: AnyTransition) -> AnyTransition {
    AnyTransition(_kind: .asymmetric(insertion, removal))
  }

  public func combined(with other: AnyTransition) -> AnyTransition {
    AnyTransition(_kind: .combined(self, other))
  }

  public func animation(_ animation: Animation?) -> AnyTransition {
    AnyTransition(_kind: .animated(self, animation))
  }

  @available(iOS 17.0, *)
  nonisolated public init<T: Transition>(_ transition: T) {
    self.init(_kind: .identity)
  }
}

/// The phases of a transition: before a view is inserted, while it is
/// shown, and after it is removed.
@available(iOS 17.0, *)
public enum TransitionPhase: Hashable, Sendable {
  case willAppear
  case identity
  case didDisappear

  public var isIdentity: Bool { self == .identity }

  /// -1 before insertion, 0 when shown and 1 after removal.
  public var value: Double {
    switch self {
    case .willAppear: return -1
    case .identity: return 0
    case .didDisappear: return 1
    }
  }
}

/// Properties of a transition.
@available(iOS 17.0, *)
public struct TransitionProperties: Sendable {
  public var hasMotion: Bool
  nonisolated public init(hasMotion: Bool = true) { self.hasMotion = hasMotion }
}

/// A description of how a view changes as it is inserted and removed.
@available(iOS 17.0, *)
@MainActor @preconcurrency
public protocol Transition {
  associatedtype Body: View
  typealias Content = PlaceholderContentView<Self>
  @ViewBuilder @MainActor @preconcurrency
  func body(content: Content, phase: TransitionPhase) -> Body
  static var properties: TransitionProperties { get }
}

@available(iOS 17.0, *)
extension Transition {
  public static var properties: TransitionProperties { TransitionProperties() }

  public func animation(_ animation: Animation?) -> some Transition { self }

  public func combined<T: Transition>(with other: T) -> some Transition { self }
}

/// The content a transition or other view-producing description applies to.
@available(iOS 17.0, *)
@MainActor @preconcurrency
public struct PlaceholderContentView<Value>: View {
  public typealias Body = Never
  public var body: Never { _unimplemented("PlaceholderContentView.body") }
}

/// A transition that leaves the view as it is.
@available(iOS 17.0, *)
public struct IdentityTransition: Transition {
  nonisolated public init() {}
  public func body(content: Content, phase: TransitionPhase) -> Content { content }
}

/// A transition that fades the view in and out.
@available(iOS 17.0, *)
public struct OpacityTransition: Transition {
  nonisolated public init() {}
  public func body(content: Content, phase: TransitionPhase) -> some View {
    content.opacity(phase.isIdentity ? 1 : 0)
  }
}

@available(iOS 17.0, *)
extension Transition where Self == IdentityTransition {
  public static var identity: IdentityTransition { IdentityTransition() }
}

@available(iOS 17.0, *)
extension Transition where Self == OpacityTransition {
  public static var opacity: OpacityTransition { OpacityTransition() }
}

@available(iOS 13.0, *)
extension View {
  /// Animates changes to `value` with `animation`.
  public func animation<V: Equatable>(_ animation: Animation?, value: V) -> some View {
    self
  }

  /// Animates every change to this view.
  @available(iOS, introduced: 13.0, deprecated: 15.0, message: "Use withAnimation or animation(_:value:) instead.")
  public func animation(_ animation: Animation?) -> some View {
    self
  }

  /// How this view appears and disappears.
  public func transition(_ t: AnyTransition) -> some View {
    self
  }

  /// How this view appears and disappears.
  @available(iOS 17.0, *)
  public func transition<T: Transition>(_ transition: T) -> some View {
    self
  }

  /// Changes the transaction of updates in this view.
  public func transaction(_ transform: @escaping (inout Transaction) -> Void) -> some View {
    self
  }
}
