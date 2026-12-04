// Symbols: the Swift API for symbol effects. A subset: effect options and
// the Replace and Automatic content transitions.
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

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension SymbolEffect where Self == AutomaticContentTransition {
  /// The automatic content transition.
  @_alwaysEmitIntoClient
  public static var automatic: AutomaticContentTransition { AutomaticContentTransition() }
}
