// SwiftUI additions from iOS 26 and iOS 27: toolbar spacers, button
// sizing, background extension, dismissal confirmation, reserved regions
// and scene accessories.
//
// Shapes follow Apple's public documentation at developer.apple.com
// (ToolbarSpacer, SpacerSizing, ButtonSizing, backgroundExtensionEffect,
// dismissalConfirmationDialog, ReservedRegion, GeometryProxy
// .reservedRegions(kind:options:layoutDirectionBehavior:),
// View.sceneAccessory(content:), ExternalNonInteractiveAccessory).
// cerise has no system bars, hinge or external display, so the effects
// are no-ops and no regions are ever reported.

import Foundation
import CoreGraphics

// MARK: - Toolbar spacers

/// The sizing behavior of a toolbar spacer.
@available(iOS 26.0, *)
public struct SpacerSizing: Hashable, Sendable {
  internal let _id: Int
  /// A spacer that takes up the space it can.
  public static let flexible = SpacerSizing(_id: 0)
  /// A spacer with a fixed, system-defined width.
  public static let fixed = SpacerSizing(_id: 1)
}

/// A spacer that separates groups of toolbar items.
@available(iOS 26.0, *)
public struct ToolbarSpacer: ToolbarContent {
  internal var sizing: SpacerSizing
  internal var placement: ToolbarItemPlacement

  nonisolated public init(_ sizing: SpacerSizing = .flexible, placement: ToolbarItemPlacement = .automatic) {
    self.sizing = sizing
    self.placement = placement
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

// MARK: - Button sizing

/// How a button sizes itself.
@available(iOS 26.0, *)
public struct ButtonSizing: Hashable, Sendable {
  internal let _id: Int
  /// The sizing the button's style chooses.
  public static let automatic = ButtonSizing(_id: 0)
  /// The button takes up the space its container offers.
  public static let flexible = ButtonSizing(_id: 1)
  /// The button fits its label.
  public static let fitted = ButtonSizing(_id: 2)
}

@available(iOS 13.0, *)
extension View {
  /// Sets how buttons in this view size themselves.
  @available(iOS 26.0, *)
  nonisolated public func buttonSizing(_ sizing: ButtonSizing) -> some View { self }

  /// Extends this view under the safe area, mirrored and blurred.
  @available(iOS 26.0, *)
  nonisolated public func backgroundExtensionEffect() -> some View { self }

  /// Extends this view under the safe area when `isEnabled` is true.
  @available(iOS 26.0, *)
  nonisolated public func backgroundExtensionEffect(isEnabled: Bool) -> some View { self }
}

// MARK: - Dismissal confirmation

@available(iOS 13.0, *)
extension View {
  /// Asks for confirmation before the system dismisses this view's
  /// window or sheet.
  @available(iOS 26.0, *)
  nonisolated public func dismissalConfirmationDialog<A: View>(
    _ titleKey: LocalizedStringKey, shouldPresent: Bool,
    @ViewBuilder actions: () -> A) -> some View { self }

  @available(iOS 26.0, *)
  nonisolated public func dismissalConfirmationDialog<A: View, M: View>(
    _ titleKey: LocalizedStringKey, shouldPresent: Bool,
    @ViewBuilder actions: () -> A, @ViewBuilder message: () -> M) -> some View { self }

  @available(iOS 26.0, *)
  @_disfavoredOverload
  nonisolated public func dismissalConfirmationDialog<S: StringProtocol, A: View>(
    _ title: S, shouldPresent: Bool,
    @ViewBuilder actions: () -> A) -> some View { self }

  @available(iOS 26.0, *)
  @_disfavoredOverload
  nonisolated public func dismissalConfirmationDialog<S: StringProtocol, A: View, M: View>(
    _ title: S, shouldPresent: Bool,
    @ViewBuilder actions: () -> A, @ViewBuilder message: () -> M) -> some View { self }

  @available(iOS 26.0, *)
  nonisolated public func dismissalConfirmationDialog<A: View>(
    _ title: Text, shouldPresent: Bool,
    @ViewBuilder actions: () -> A) -> some View { self }

  @available(iOS 26.0, *)
  nonisolated public func dismissalConfirmationDialog<A: View, M: View>(
    _ title: Text, shouldPresent: Bool,
    @ViewBuilder actions: () -> A, @ViewBuilder message: () -> M) -> some View { self }
}

// MARK: - Layout direction behavior

/// Whether a value mirrors when the layout direction is right to left.
@available(iOS 17.0, *)
public enum LayoutDirectionBehavior: Hashable, Sendable {
  /// The value never mirrors.
  case fixed
  /// The value mirrors in the given layout direction.
  case mirrors(in: LayoutDirection)
  /// The value mirrors in right-to-left layouts.
  public static var mirrors: LayoutDirectionBehavior { .mirrors(in: .rightToLeft) }
}

// MARK: - Reserved regions

/// A region within a view's coordinate space that another entity, such
/// as the device hardware, reserves.
@available(iOS 27.1, *)
public struct ReservedRegion: Identifiable, Hashable, Sendable, CustomStringConvertible, CustomDebugStringConvertible {
  /// An identifier for a reserved region.
  public struct ID: Hashable, Sendable {
    internal var _value: Int
  }

  /// A kind of reserved region.
  public struct Kind: Hashable, Sendable {
    internal let _id: Int
    /// An area where an element, such as a camera, covers content.
    public static let occlusion = Kind(_id: 0)
    /// An area where content splits into separate regions, such as at
    /// the fold of a hinge.
    public static let division = Kind(_id: 1)
  }

  /// Options for querying reserved regions.
  public struct QueryOptions: OptionSet, Hashable, Sendable {
    public let rawValue: Int
    public init(rawValue: Int) { self.rawValue = rawValue }
    /// Also return regions that don't currently affect the view.
    public static let includeInactive = QueryOptions(rawValue: 1 << 0)
  }

  /// The identifier of the region.
  public var id: ID
  /// The kind of the region.
  public var kind: Kind
  /// The rectangle that describes the region within your view.
  public var frame: CGRect
  /// The extra space around the reserved area.
  public var margins: EdgeInsets
  /// Whether the region currently affects your view.
  public var isActive: Bool

  public static func == (lhs: ReservedRegion, rhs: ReservedRegion) -> Bool {
    lhs.id == rhs.id && lhs.kind == rhs.kind && lhs.frame == rhs.frame && lhs.isActive == rhs.isActive
  }
  public func hash(into hasher: inout Hasher) {
    hasher.combine(id)
    hasher.combine(kind)
    hasher.combine(isActive)
  }

  public var description: String { "ReservedRegion(frame: \(frame), isActive: \(isActive))" }
  public var debugDescription: String { description }
}

@available(iOS 13.0, *)
extension GeometryProxy {
  /// The reserved regions of the given kind that intersect the view.
  /// cerise reports none.
  @available(iOS 27.1, *)
  public func reservedRegions(kind: ReservedRegion.Kind,
                              options: ReservedRegion.QueryOptions = [],
                              layoutDirectionBehavior: LayoutDirectionBehavior = .mirrors) -> [ReservedRegion] {
    []
  }
}

// MARK: - Scene accessories

/// Content that the system presents on the app's behalf when a piece of
/// system functionality, such as an external display, becomes available.
@available(iOS 27.0, *)
public protocol SceneAccessoryContent {
  associatedtype Body: SceneAccessoryContent
  @ContentBuilder var body: Self.Body { get }
}

@available(iOS 27.0, *)
extension Never: SceneAccessoryContent {}

/// Several scene accessories.
@available(iOS 27.0, *)
public struct _TupleSceneAccessoryContent<T>: SceneAccessoryContent {
  internal var value: T
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 27.0, *)
extension Optional: SceneAccessoryContent where Wrapped: SceneAccessoryContent {
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// Builds scene accessory content from a closure.
@available(iOS 27.0, *)
@resultBuilder
public struct ContentBuilder {
  public static func buildExpression<C: SceneAccessoryContent>(_ content: C) -> C { content }
  public static func buildBlock<C: SceneAccessoryContent>(_ content: C) -> C { content }
  public static func buildBlock<each C: SceneAccessoryContent>(_ content: repeat each C) -> _TupleSceneAccessoryContent<(repeat each C)> {
    _TupleSceneAccessoryContent(value: (repeat each content))
  }
  public static func buildIf<C: SceneAccessoryContent>(_ content: C?) -> C? { content }
  public static func buildLimitedAvailability<C: SceneAccessoryContent>(_ content: C) -> C { content }
}

/// A scene accessory that shows non-interactive content on an external
/// display.
@available(iOS 27.0, *)
public struct ExternalNonInteractiveAccessory<Content: View>: SceneAccessoryContent {
  internal var isEnabled: Binding<Bool>?
  internal var content: Content
  internal var availabilityChange: ((Bool) -> Void)?

  nonisolated public init(@ViewBuilder content: () -> Content) {
    self.isEnabled = nil
    self.content = content()
  }

  nonisolated public init(isEnabled: Binding<Bool>, @ViewBuilder content: () -> Content) {
    self.isEnabled = isEnabled
    self.content = content()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 27.0, *)
extension SceneAccessoryContent {
  /// Calls `action` when the system makes the accessory available or
  /// unavailable. cerise never makes one available.
  nonisolated public func onAvailabilityChange(perform action: @escaping (Bool) -> Void) -> Self { self }
}

@available(iOS 13.0, *)
extension View {
  /// Defines scene accessories associated with this view.
  @available(iOS 27.0, *)
  nonisolated public func sceneAccessory<C: SceneAccessoryContent>(@ContentBuilder content: () -> C) -> some View { self }
}
