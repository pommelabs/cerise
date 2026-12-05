// Symbol effects on image views: the generic Swift methods that take
// Symbols' effect values, and the context their completion handlers get.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/uikit/uiimageview, under "Adding symbol
// effects", and UISymbolEffectCompletionContext). Bodies are cerise's own:
// each passes the Objective-C effect the value holds to UIImageView's
// Objective-C methods.

@_exported import UIKit // Clang module
import Symbols
import Foundation

/// The Objective-C effect a Symbols effect value stands for.
@available(iOS 17.0, *)
internal func _nsSymbolEffect(_ effect: any SymbolEffect) -> NSSymbolEffect? {
  switch effect {
  case let effect as BounceSymbolEffect: return effect._effect
  case let effect as PulseSymbolEffect: return effect._effect
  case let effect as ScaleSymbolEffect: return effect._effect
  case let effect as VariableColorSymbolEffect: return effect._effect
  case let effect as AppearSymbolEffect: return effect._effect
  case let effect as DisappearSymbolEffect: return effect._effect
  default: break
  }
  if #available(iOS 18.0, *) {
    switch effect {
    case let effect as WiggleSymbolEffect: return effect._effect
    case let effect as RotateSymbolEffect: return effect._effect
    case let effect as BreatheSymbolEffect: return effect._effect
    default: break
    }
  }
  if #available(iOS 26.0, *) {
    switch effect {
    case let effect as DrawOnSymbolEffect: return effect._effect
    case let effect as DrawOffSymbolEffect: return effect._effect
    default: break
    }
  }
  return nil
}

/// What a finished or cancelled symbol effect reports to its completion
/// handler.
@available(iOS 17.0, *)
@MainActor
public struct UISymbolEffectCompletionContext {
  internal let _context: __UISymbolEffectCompletionContext

  internal init(_ context: __UISymbolEffectCompletionContext) {
    _context = context
  }

  /// Whether the effect ran to the end.
  public var isFinished: Bool { _context.isFinished }

  /// The view the effect ran on.
  public weak var sender: AnyObject? { _context.sender as AnyObject? }

  /// The effect that finished.
  public var effect: any SymbolEffect {
    switch _context.effect {
    case let effect as NSSymbolBounceEffect: return BounceSymbolEffect(_effect: effect)
    case let effect as NSSymbolPulseEffect: return PulseSymbolEffect(_effect: effect)
    case let effect as NSSymbolScaleEffect: return ScaleSymbolEffect(_effect: effect)
    case let effect as NSSymbolVariableColorEffect: return VariableColorSymbolEffect(_effect: effect)
    case let effect as NSSymbolAppearEffect: return AppearSymbolEffect(_effect: effect)
    case let effect as NSSymbolDisappearEffect: return DisappearSymbolEffect(_effect: effect)
    default: return BounceSymbolEffect.bounce
    }
  }
}

/// A handler called when a symbol effect finishes or is cancelled.
@available(iOS 17.0, *)
public typealias UISymbolEffectCompletion = @MainActor (UISymbolEffectCompletionContext) -> Void

@available(iOS 17.0, *)
extension UIImageView {
  private func _add(_ effect: any SymbolEffect, _ options: SymbolEffectOptions, _ animated: Bool,
                    _ completion: UISymbolEffectCompletion?) {
    guard let nsEffect = _nsSymbolEffect(effect) else { return }
    if let completion {
      __addSymbolEffect(nsEffect, options: options._options, animated: animated) { context in
        MainActor.assumeIsolated { completion(UISymbolEffectCompletionContext(context)) }
      }
    } else {
      __addSymbolEffect(nsEffect, options: options._options, animated: animated)
    }
  }

  private func _remove(_ effect: any SymbolEffect, _ options: SymbolEffectOptions, _ animated: Bool,
                       _ completion: UISymbolEffectCompletion?) {
    guard let nsEffect = _nsSymbolEffect(effect) else { return }
    if let completion {
      __removeSymbolEffect(ofType: nsEffect, options: options._options, animated: animated) { context in
        MainActor.assumeIsolated { completion(UISymbolEffectCompletionContext(context)) }
      }
    } else {
      __removeSymbolEffect(ofType: nsEffect, options: options._options, animated: animated)
    }
  }

  /// Adds an effect that runs until it is removed.
  public func addSymbolEffect(_ effect: some IndefiniteSymbolEffect & SymbolEffect,
                              options: SymbolEffectOptions = .default, animated: Bool = true,
                              completion: UISymbolEffectCompletion? = nil) {
    _add(effect, options, animated, completion)
  }

  /// Adds an effect that plays once.
  public func addSymbolEffect(_ effect: some DiscreteSymbolEffect & SymbolEffect,
                              options: SymbolEffectOptions = .default, animated: Bool = true,
                              completion: UISymbolEffectCompletion? = nil) {
    _add(effect, options, animated, completion)
  }

  /// Adds an effect that can either play once or run until it is removed.
  public func addSymbolEffect(_ effect: some DiscreteSymbolEffect & IndefiniteSymbolEffect & SymbolEffect,
                              options: SymbolEffectOptions = .default, animated: Bool = true,
                              completion: UISymbolEffectCompletion? = nil) {
    _add(effect, options, animated, completion)
  }

  /// Removes the effects of the given kind.
  public func removeSymbolEffect(ofType effect: some IndefiniteSymbolEffect & SymbolEffect,
                                 options: SymbolEffectOptions = .default, animated: Bool = true,
                                 completion: UISymbolEffectCompletion? = nil) {
    _remove(effect, options, animated, completion)
  }

  /// Removes the effects of the given kind.
  public func removeSymbolEffect(ofType effect: some DiscreteSymbolEffect & SymbolEffect,
                                 options: SymbolEffectOptions = .default, animated: Bool = true,
                                 completion: UISymbolEffectCompletion? = nil) {
    _remove(effect, options, animated, completion)
  }

  /// Removes the effects of the given kind.
  public func removeSymbolEffect(ofType effect: some DiscreteSymbolEffect & IndefiniteSymbolEffect & SymbolEffect,
                                 options: SymbolEffectOptions = .default, animated: Bool = true,
                                 completion: UISymbolEffectCompletion? = nil) {
    _remove(effect, options, animated, completion)
  }

  /// Removes every effect from the image view.
  public func removeAllSymbolEffects(options: SymbolEffectOptions = .default, animated: Bool = true) {
    __removeAllSymbolEffects(options: options._options, animated: animated)
  }

  /// Changes the image to another symbol, animating the change with a content
  /// transition.
  public func setSymbolImage(_ image: UIImage,
                             contentTransition: some ContentTransitionSymbolEffect & SymbolEffect,
                             options: SymbolEffectOptions = .default,
                             completion: UISymbolEffectCompletion? = nil) {
    // ContentTransitionSymbolEffect is a marker protocol, so the transition
    // comes from the concrete effect.
    let transition: NSSymbolContentTransition
    switch contentTransition as any SymbolEffect {
    case let effect as ReplaceSymbolEffect: transition = effect._contentTransition
    default:
      if #available(iOS 18.0, *), let effect = contentTransition as? AutomaticContentTransition {
        transition = effect._contentTransition
      } else if #available(iOS 18.0, *), contentTransition is AutomaticSymbolEffect {
        transition = NSSymbolAutomaticContentTransition.__transition()
      } else {
        transition = NSSymbolReplaceContentTransition.__transition()
      }
    }
    if let completion {
      __setSymbolImage(image, withContentTransition: transition, options: options._options) { context in
        MainActor.assumeIsolated { completion(UISymbolEffectCompletionContext(context)) }
      }
    } else {
      __setSymbolImage(image, withContentTransition: transition, options: options._options)
    }
  }
}
