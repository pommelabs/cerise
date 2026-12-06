// Symbols: the Swift API for symbol effects. A subset: effect options, the
// symbol effects UIImageView can add, and the Replace and Automatic content
// transitions.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/symbols). Bodies are cerise's own: each
// value holds the Objective-C object it stands for.

@_exported import Symbols
import Foundation

/// An effect that animates a symbol image.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public protocol SymbolEffect: Hashable, Sendable {}

/// An effect that animates a change from one symbol to another.
///
/// A marker protocol, as in Apple's SDK, where `x is any
/// ContentTransitionSymbolEffect` doesn't compile: conforming to it adds
/// no witness table, so an app has none to import.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
@_marker public protocol ContentTransitionSymbolEffect {}

/// Options for a symbol effect, such as how often it repeats.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public struct SymbolEffectOptions: Hashable, @unchecked Sendable {
  public let _options: NSSymbolEffectOptions

  internal init(_ options: NSSymbolEffectOptions) {
    _options = options
  }

  public static var `default`: SymbolEffectOptions { SymbolEffectOptions(.__options()) }
  public static var repeating: SymbolEffectOptions { SymbolEffectOptions(.__optionsWithRepeating()) }
  public static var nonRepeating: SymbolEffectOptions { SymbolEffectOptions(.__optionsWithNonRepeating()) }
  public static func `repeat`(_ count: Int) -> SymbolEffectOptions {
    SymbolEffectOptions(.__options(repeatCount: count))
  }
  public static func speed(_ speed: Double) -> SymbolEffectOptions { SymbolEffectOptions(.__options(speed: speed)) }

  public var repeating: SymbolEffectOptions { SymbolEffectOptions(_options.withRepeating()) }
  public var nonRepeating: SymbolEffectOptions { SymbolEffectOptions(_options.withNonRepeating()) }
  public func `repeat`(_ count: Int) -> SymbolEffectOptions { SymbolEffectOptions(_options.withRepeatCount(count)) }
  public func speed(_ speed: Double) -> SymbolEffectOptions { SymbolEffectOptions(_options.withSpeed(speed)) }

  /// How an effect repeats: continuously, or in periodic bursts.
  @available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
  public struct RepeatBehavior: Hashable, Sendable {
    internal let _count: Int?
    internal let _delay: Double?
    internal let _continuous: Bool

    public static var continuous: RepeatBehavior { RepeatBehavior(_count: nil, _delay: nil, _continuous: true) }
    public static var periodic: RepeatBehavior { periodic() }
    public static func periodic(_ count: Int? = nil, delay: Double? = nil) -> RepeatBehavior {
      RepeatBehavior(_count: count, _delay: delay, _continuous: false)
    }
  }

  @available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
  public static func `repeat`(_ behavior: RepeatBehavior) -> SymbolEffectOptions {
    SymbolEffectOptions.default.repeat(behavior)
  }

  @available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
  public func `repeat`(_ behavior: RepeatBehavior) -> SymbolEffectOptions {
    if let count = behavior._count { return self.repeat(count) }
    return repeating
  }
}

/// Replaces one symbol with another, animating the layers in and out.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public struct ReplaceSymbolEffect: SymbolEffect, ContentTransitionSymbolEffect, @unchecked Sendable {
  public let _contentTransition: NSSymbolContentTransition

  internal init(_ transition: NSSymbolReplaceContentTransition) {
    _contentTransition = transition
  }

  /// The default Replace effect.
  public init() {
    _contentTransition = NSSymbolReplaceContentTransition.__transition()
  }

  private var _replace: NSSymbolReplaceContentTransition {
    _contentTransition as! NSSymbolReplaceContentTransition
  }

  public var downUp: ReplaceSymbolEffect { ReplaceSymbolEffect(.__replaceDownUp()) }
  public var upUp: ReplaceSymbolEffect { ReplaceSymbolEffect(.__replaceUpUp()) }
  public var offUp: ReplaceSymbolEffect { ReplaceSymbolEffect(.__replaceOffUp()) }
  public var byLayer: ReplaceSymbolEffect { ReplaceSymbolEffect(_replace.withByLayer()) }
  public var wholeSymbol: ReplaceSymbolEffect { ReplaceSymbolEffect(_replace.withWholeSymbol()) }
}

@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
extension SymbolEffect where Self == ReplaceSymbolEffect {
  /// The Replace effect. Inlined into apps, which call `init()`: Symbols
  /// exports no getter for it.
  @_alwaysEmitIntoClient
  public static var replace: ReplaceSymbolEffect { ReplaceSymbolEffect() }
}

/// Picks the best transition between two symbols.
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public struct AutomaticContentTransition: SymbolEffect, ContentTransitionSymbolEffect, @unchecked Sendable {
  public let _contentTransition: NSSymbolContentTransition

  public init() {
    _contentTransition = NSSymbolAutomaticContentTransition.__transition()
  }
}

/// A type that applies the default animation to a symbol-based image in a
/// context-sensitive manner.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public struct AutomaticSymbolEffect: SymbolEffect, ContentTransitionSymbolEffect, TransitionSymbolEffect, Sendable {
  public init() {}
}

@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
extension SymbolEffect where Self == AutomaticSymbolEffect {
  /// A transition that applies the default animation to a symbol-based
  /// image in a context-sensitive manner.
  @_alwaysEmitIntoClient
  public static var automatic: AutomaticSymbolEffect { AutomaticSymbolEffect() }
}

/// An effect that can play once, such as a bounce.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public protocol DiscreteSymbolEffect {}

/// An effect that can run until it is removed, such as a pulse.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public protocol IndefiniteSymbolEffect {}

/// An effect that shows or hides a symbol.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public protocol TransitionSymbolEffect {}

/// Bounces the symbol up or down.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public struct BounceSymbolEffect: SymbolEffect, DiscreteSymbolEffect, IndefiniteSymbolEffect, @unchecked Sendable {
  public let _effect: NSSymbolEffect

  internal init(_ effect: NSSymbolBounceEffect) { _effect = effect }

  /// The effect for an Objective-C effect object (UIKit's overlay uses it).
  public init(_effect effect: NSSymbolBounceEffect) { _effect = effect }

  private var _bounce: NSSymbolBounceEffect { _effect as! NSSymbolBounceEffect }

  public var up: BounceSymbolEffect { BounceSymbolEffect(.__bounceUp()) }
  public var down: BounceSymbolEffect { BounceSymbolEffect(.__bounceDown()) }
  public var byLayer: BounceSymbolEffect { BounceSymbolEffect(_bounce.withByLayer()) }
  public var wholeSymbol: BounceSymbolEffect { BounceSymbolEffect(_bounce.withWholeSymbol()) }
}

/// Fades the symbol's opacity in and out.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public struct PulseSymbolEffect: SymbolEffect, DiscreteSymbolEffect, IndefiniteSymbolEffect, @unchecked Sendable {
  public let _effect: NSSymbolEffect

  internal init(_ effect: NSSymbolPulseEffect) { _effect = effect }

  /// The effect for an Objective-C effect object (UIKit's overlay uses it).
  public init(_effect effect: NSSymbolPulseEffect) { _effect = effect }

  private var _pulse: NSSymbolPulseEffect { _effect as! NSSymbolPulseEffect }

  public var byLayer: PulseSymbolEffect { PulseSymbolEffect(_pulse.withByLayer()) }
  public var wholeSymbol: PulseSymbolEffect { PulseSymbolEffect(_pulse.withWholeSymbol()) }
}

/// Scales the symbol up or down, until the effect is removed.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public struct ScaleSymbolEffect: SymbolEffect, IndefiniteSymbolEffect, @unchecked Sendable {
  public let _effect: NSSymbolEffect

  internal init(_ effect: NSSymbolScaleEffect) { _effect = effect }

  /// The effect for an Objective-C effect object (UIKit's overlay uses it).
  public init(_effect effect: NSSymbolScaleEffect) { _effect = effect }

  private var _scale: NSSymbolScaleEffect { _effect as! NSSymbolScaleEffect }

  public var up: ScaleSymbolEffect { ScaleSymbolEffect(.__scaleUp()) }
  public var down: ScaleSymbolEffect { ScaleSymbolEffect(.__scaleDown()) }
  public var byLayer: ScaleSymbolEffect { ScaleSymbolEffect(_scale.withByLayer()) }
  public var wholeSymbol: ScaleSymbolEffect { ScaleSymbolEffect(_scale.withWholeSymbol()) }
}

/// Changes the opacity of the symbol's variable-color layers in turn.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public struct VariableColorSymbolEffect: SymbolEffect, DiscreteSymbolEffect, IndefiniteSymbolEffect, @unchecked Sendable {
  public let _effect: NSSymbolEffect

  internal init(_ effect: NSSymbolVariableColorEffect) { _effect = effect }

  /// The effect for an Objective-C effect object (UIKit's overlay uses it).
  public init(_effect effect: NSSymbolVariableColorEffect) { _effect = effect }

  private var _variableColor: NSSymbolVariableColorEffect { _effect as! NSSymbolVariableColorEffect }

  public var iterative: VariableColorSymbolEffect { VariableColorSymbolEffect(_variableColor.withIterative()) }
  public var cumulative: VariableColorSymbolEffect { VariableColorSymbolEffect(_variableColor.withCumulative()) }
  public var reversing: VariableColorSymbolEffect { VariableColorSymbolEffect(_variableColor.withReversing()) }
  public var nonReversing: VariableColorSymbolEffect { VariableColorSymbolEffect(_variableColor.withNonReversing()) }
  public var hideInactiveLayers: VariableColorSymbolEffect {
    VariableColorSymbolEffect(_variableColor.withHideInactiveLayers())
  }
  public var dimInactiveLayers: VariableColorSymbolEffect {
    VariableColorSymbolEffect(_variableColor.withDimInactiveLayers())
  }
}

@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
extension SymbolEffect where Self == BounceSymbolEffect {
  /// The Bounce effect.
  public static var bounce: BounceSymbolEffect { BounceSymbolEffect(.__effect()) }
}

@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
extension SymbolEffect where Self == PulseSymbolEffect {
  /// The Pulse effect.
  public static var pulse: PulseSymbolEffect { PulseSymbolEffect(.__effect()) }
}

@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
extension SymbolEffect where Self == ScaleSymbolEffect {
  /// The Scale effect.
  public static var scale: ScaleSymbolEffect { ScaleSymbolEffect(.__effect()) }
}

@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
extension SymbolEffect where Self == VariableColorSymbolEffect {
  /// The Variable Color effect.
  public static var variableColor: VariableColorSymbolEffect { VariableColorSymbolEffect(.__effect()) }
}

@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public struct AppearSymbolEffect: SymbolEffect, TransitionSymbolEffect, IndefiniteSymbolEffect, @unchecked Sendable {
  public let _effect: NSSymbolEffect

  internal init(_ effect: NSSymbolAppearEffect) { _effect = effect }

  /// The effect for an Objective-C effect object (UIKit's overlay uses it).
  public init(_effect effect: NSSymbolAppearEffect) { _effect = effect }

  private var _ns: NSSymbolAppearEffect { _effect as! NSSymbolAppearEffect }

  public var up: AppearSymbolEffect { AppearSymbolEffect(.__up()) }
  public var down: AppearSymbolEffect { AppearSymbolEffect(.__down()) }
  public var byLayer: AppearSymbolEffect { AppearSymbolEffect(_ns.withByLayer()) }
  public var wholeSymbol: AppearSymbolEffect { AppearSymbolEffect(_ns.withWholeSymbol()) }
}

@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
extension SymbolEffect where Self == AppearSymbolEffect {
  public static var appear: AppearSymbolEffect { AppearSymbolEffect(.__effect()) }
}

@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public struct DisappearSymbolEffect: SymbolEffect, TransitionSymbolEffect, IndefiniteSymbolEffect, @unchecked Sendable {
  public let _effect: NSSymbolEffect

  internal init(_ effect: NSSymbolDisappearEffect) { _effect = effect }

  /// The effect for an Objective-C effect object (UIKit's overlay uses it).
  public init(_effect effect: NSSymbolDisappearEffect) { _effect = effect }

  private var _ns: NSSymbolDisappearEffect { _effect as! NSSymbolDisappearEffect }

  public var up: DisappearSymbolEffect { DisappearSymbolEffect(.__up()) }
  public var down: DisappearSymbolEffect { DisappearSymbolEffect(.__down()) }
  public var byLayer: DisappearSymbolEffect { DisappearSymbolEffect(_ns.withByLayer()) }
  public var wholeSymbol: DisappearSymbolEffect { DisappearSymbolEffect(_ns.withWholeSymbol()) }
}

@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
extension SymbolEffect where Self == DisappearSymbolEffect {
  public static var disappear: DisappearSymbolEffect { DisappearSymbolEffect(.__effect()) }
}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public struct WiggleSymbolEffect: SymbolEffect, DiscreteSymbolEffect, IndefiniteSymbolEffect, @unchecked Sendable {
  public let _effect: NSSymbolEffect

  internal init(_ effect: NSSymbolWiggleEffect) { _effect = effect }

  /// The effect for an Objective-C effect object (UIKit's overlay uses it).
  public init(_effect effect: NSSymbolWiggleEffect) { _effect = effect }

  private var _ns: NSSymbolWiggleEffect { _effect as! NSSymbolWiggleEffect }

  public var up: WiggleSymbolEffect { WiggleSymbolEffect(.__up()) }
  public var down: WiggleSymbolEffect { WiggleSymbolEffect(.__down()) }
  public var left: WiggleSymbolEffect { WiggleSymbolEffect(.__left()) }
  public var right: WiggleSymbolEffect { WiggleSymbolEffect(.__right()) }
  public var forward: WiggleSymbolEffect { WiggleSymbolEffect(.__forward()) }
  public var backward: WiggleSymbolEffect { WiggleSymbolEffect(.__backward()) }
  public var clockwise: WiggleSymbolEffect { WiggleSymbolEffect(.__clockwise()) }
  public var counterClockwise: WiggleSymbolEffect { WiggleSymbolEffect(.__counterClockwise()) }
  public var byLayer: WiggleSymbolEffect { WiggleSymbolEffect(_ns.withByLayer()) }
  public var wholeSymbol: WiggleSymbolEffect { WiggleSymbolEffect(_ns.withWholeSymbol()) }
  public func custom(angle: Double) -> WiggleSymbolEffect { WiggleSymbolEffect(.__customAngle(angle)) }
}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension SymbolEffect where Self == WiggleSymbolEffect {
  public static var wiggle: WiggleSymbolEffect { WiggleSymbolEffect(.__effect()) }
}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public struct RotateSymbolEffect: SymbolEffect, DiscreteSymbolEffect, IndefiniteSymbolEffect, @unchecked Sendable {
  public let _effect: NSSymbolEffect

  internal init(_ effect: NSSymbolRotateEffect) { _effect = effect }

  /// The effect for an Objective-C effect object (UIKit's overlay uses it).
  public init(_effect effect: NSSymbolRotateEffect) { _effect = effect }

  private var _ns: NSSymbolRotateEffect { _effect as! NSSymbolRotateEffect }

  public var clockwise: RotateSymbolEffect { RotateSymbolEffect(.__clockwise()) }
  public var counterClockwise: RotateSymbolEffect { RotateSymbolEffect(.__counterClockwise()) }
  public var byLayer: RotateSymbolEffect { RotateSymbolEffect(_ns.withByLayer()) }
  public var wholeSymbol: RotateSymbolEffect { RotateSymbolEffect(_ns.withWholeSymbol()) }
}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension SymbolEffect where Self == RotateSymbolEffect {
  public static var rotate: RotateSymbolEffect { RotateSymbolEffect(.__effect()) }
}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public struct BreatheSymbolEffect: SymbolEffect, DiscreteSymbolEffect, IndefiniteSymbolEffect, @unchecked Sendable {
  public let _effect: NSSymbolEffect

  internal init(_ effect: NSSymbolBreatheEffect) { _effect = effect }

  /// The effect for an Objective-C effect object (UIKit's overlay uses it).
  public init(_effect effect: NSSymbolBreatheEffect) { _effect = effect }

  private var _ns: NSSymbolBreatheEffect { _effect as! NSSymbolBreatheEffect }

  public var plain: BreatheSymbolEffect { BreatheSymbolEffect(.__plain()) }
  public var pulse: BreatheSymbolEffect { BreatheSymbolEffect(.__pulse()) }
  public var byLayer: BreatheSymbolEffect { BreatheSymbolEffect(_ns.withByLayer()) }
  public var wholeSymbol: BreatheSymbolEffect { BreatheSymbolEffect(_ns.withWholeSymbol()) }
}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension SymbolEffect where Self == BreatheSymbolEffect {
  public static var breathe: BreatheSymbolEffect { BreatheSymbolEffect(.__effect()) }
}

@available(iOS 26.0, macOS 26.0, tvOS 26.0, watchOS 26.0, *)
public struct DrawOnSymbolEffect: SymbolEffect, TransitionSymbolEffect, IndefiniteSymbolEffect, @unchecked Sendable {
  public let _effect: NSSymbolEffect

  internal init(_ effect: NSSymbolDrawOnEffect) { _effect = effect }

  /// The effect for an Objective-C effect object (UIKit's overlay uses it).
  public init(_effect effect: NSSymbolDrawOnEffect) { _effect = effect }

  private var _ns: NSSymbolDrawOnEffect { _effect as! NSSymbolDrawOnEffect }

  public var byLayer: DrawOnSymbolEffect { DrawOnSymbolEffect(_ns.withByLayer()) }
  public var wholeSymbol: DrawOnSymbolEffect { DrawOnSymbolEffect(_ns.withWholeSymbol()) }
  public var individually: DrawOnSymbolEffect { DrawOnSymbolEffect(_ns.withIndividually()) }
}

@available(iOS 26.0, macOS 26.0, tvOS 26.0, watchOS 26.0, *)
extension SymbolEffect where Self == DrawOnSymbolEffect {
  public static var drawOn: DrawOnSymbolEffect { DrawOnSymbolEffect(.__effect()) }
}

@available(iOS 26.0, macOS 26.0, tvOS 26.0, watchOS 26.0, *)
public struct DrawOffSymbolEffect: SymbolEffect, TransitionSymbolEffect, IndefiniteSymbolEffect, @unchecked Sendable {
  public let _effect: NSSymbolEffect

  internal init(_ effect: NSSymbolDrawOffEffect) { _effect = effect }

  /// The effect for an Objective-C effect object (UIKit's overlay uses it).
  public init(_effect effect: NSSymbolDrawOffEffect) { _effect = effect }

  private var _ns: NSSymbolDrawOffEffect { _effect as! NSSymbolDrawOffEffect }

  public var byLayer: DrawOffSymbolEffect { DrawOffSymbolEffect(_ns.withByLayer()) }
  public var wholeSymbol: DrawOffSymbolEffect { DrawOffSymbolEffect(_ns.withWholeSymbol()) }
  public var individually: DrawOffSymbolEffect { DrawOffSymbolEffect(_ns.withIndividually()) }
  public var reversed: DrawOffSymbolEffect { DrawOffSymbolEffect(_ns.withReversed()) }
  public var nonReversed: DrawOffSymbolEffect { DrawOffSymbolEffect(_ns.withNonReversed()) }
}

@available(iOS 26.0, macOS 26.0, tvOS 26.0, watchOS 26.0, *)
extension SymbolEffect where Self == DrawOffSymbolEffect {
  public static var drawOff: DrawOffSymbolEffect { DrawOffSymbolEffect(.__effect()) }
}
