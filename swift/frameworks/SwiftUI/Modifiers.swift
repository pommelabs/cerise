// View modifiers and property wrappers apps use beyond the basics:
// accessibility, text, effects, navigation, presentation, toolbars,
// gestures, focus, preferences, and @EnvironmentObject, @FocusState,
// @AccessibilityFocusState, @ScaledMetric and @GestureState.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui). Bodies are cerise's own.
// Modifiers that change what cerise doesn't draw yet (accessibility,
// navigation bars, presentations, toolbars, most effects) return the view
// unchanged.

import UIKit
import Combine
@_spi(Cerise) import SwiftUICore

// MARK: - Accessibility

/// A set of accessibility traits that describe how an element behaves.
@available(iOS 14.0, *)
public struct AccessibilityTraits: SetAlgebra, Sendable {
  internal var rawValue: UInt64
  internal init(rawValue: UInt64) { self.rawValue = rawValue }
  nonisolated public init() { rawValue = 0 }

  public static let isButton = AccessibilityTraits(rawValue: 1 << 0)
  public static let isHeader = AccessibilityTraits(rawValue: 1 << 1)
  public static let isSelected = AccessibilityTraits(rawValue: 1 << 2)
  public static let isLink = AccessibilityTraits(rawValue: 1 << 3)
  public static let isSearchField = AccessibilityTraits(rawValue: 1 << 4)
  public static let isImage = AccessibilityTraits(rawValue: 1 << 5)
  public static let playsSound = AccessibilityTraits(rawValue: 1 << 6)
  public static let isKeyboardKey = AccessibilityTraits(rawValue: 1 << 7)
  public static let isStaticText = AccessibilityTraits(rawValue: 1 << 8)
  public static let isSummaryElement = AccessibilityTraits(rawValue: 1 << 9)
  public static let updatesFrequently = AccessibilityTraits(rawValue: 1 << 10)
  public static let startsMediaSession = AccessibilityTraits(rawValue: 1 << 11)
  public static let allowsDirectInteraction = AccessibilityTraits(rawValue: 1 << 12)
  public static let causesPageTurn = AccessibilityTraits(rawValue: 1 << 13)
  public static let isModal = AccessibilityTraits(rawValue: 1 << 14)
  @available(iOS 17.0, *) public static let isToggle = AccessibilityTraits(rawValue: 1 << 15)
  @available(iOS 17.0, *) public static let isTabBar = AccessibilityTraits(rawValue: 1 << 16)

  public func union(_ other: AccessibilityTraits) -> AccessibilityTraits { .init(rawValue: rawValue | other.rawValue) }
  public func intersection(_ other: AccessibilityTraits) -> AccessibilityTraits { .init(rawValue: rawValue & other.rawValue) }
  public func symmetricDifference(_ other: AccessibilityTraits) -> AccessibilityTraits { .init(rawValue: rawValue ^ other.rawValue) }
  public mutating func formUnion(_ other: AccessibilityTraits) { rawValue |= other.rawValue }
  public mutating func formIntersection(_ other: AccessibilityTraits) { rawValue &= other.rawValue }
  public mutating func formSymmetricDifference(_ other: AccessibilityTraits) { rawValue ^= other.rawValue }
  public func contains(_ member: AccessibilityTraits) -> Bool { rawValue & member.rawValue == member.rawValue }
  @discardableResult
  public mutating func insert(_ newMember: AccessibilityTraits) -> (inserted: Bool, memberAfterInsert: AccessibilityTraits) {
    let had = contains(newMember)
    rawValue |= newMember.rawValue
    return (!had, newMember)
  }
  @discardableResult
  public mutating func remove(_ member: AccessibilityTraits) -> AccessibilityTraits? {
    let had = contains(member)
    rawValue &= ~member.rawValue
    return had ? member : nil
  }
  @discardableResult
  public mutating func update(with newMember: AccessibilityTraits) -> AccessibilityTraits? {
    let had = contains(newMember)
    rawValue |= newMember.rawValue
    return had ? newMember : nil
  }
}

/// How an accessibility element is made from a view's children.
@available(iOS 13.0, *)
public struct AccessibilityChildBehavior: Hashable, Sendable {
  internal let _id: Int
  public static let ignore = AccessibilityChildBehavior(_id: 0)
  public static let contain = AccessibilityChildBehavior(_id: 1)
  public static let combine = AccessibilityChildBehavior(_id: 2)
}

/// The kinds of accessibility actions.
@available(iOS 13.0, *)
public struct AccessibilityActionKind: Equatable, Sendable {
  internal let _id: Int
  public static let `default` = AccessibilityActionKind(_id: 0)
  public static let escape = AccessibilityActionKind(_id: 1)
  public static let magicTap = AccessibilityActionKind(_id: 2)
  public static let delete = AccessibilityActionKind(_id: 3)
  public static let showMenu = AccessibilityActionKind(_id: 4)
  internal init(_id: Int) { self._id = _id }
  nonisolated public init(named name: Text) { _id = 5 }
}

/// The directions of an accessibility scroll action.
@available(iOS 13.0, *)
public typealias _AccessibilityScrollEdge = Edge

/// The ways of adjusting an accessibility element's value.
@available(iOS 13.0, *)
public enum AccessibilityAdjustmentDirection: Hashable, Sendable {
  case increment
  case decrement
}

/// The prominence of an accessibility announcement or label.
@available(iOS 13.0, *)
public struct _AccessibilityAttachmentModifier: ViewModifier {
  public typealias Body = Never
  public func body(content: Content) -> Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension View {
  nonisolated public func accessibilityLabel(_ label: Text) -> some View { self }
  nonisolated public func accessibilityLabel(_ labelKey: LocalizedStringKey) -> some View { self }
  @_disfavoredOverload
  nonisolated public func accessibilityLabel<S: StringProtocol>(_ label: S) -> some View { self }
  nonisolated public func accessibilityValue(_ valueDescription: Text) -> some View { self }
  nonisolated public func accessibilityValue(_ valueKey: LocalizedStringKey) -> some View { self }
  @_disfavoredOverload
  nonisolated public func accessibilityValue<S: StringProtocol>(_ value: S) -> some View { self }
  nonisolated public func accessibilityHint(_ hint: Text) -> some View { self }
  nonisolated public func accessibilityHint(_ hintKey: LocalizedStringKey) -> some View { self }
  @_disfavoredOverload
  nonisolated public func accessibilityHint<S: StringProtocol>(_ hint: S) -> some View { self }
  nonisolated public func accessibilityIdentifier(_ identifier: String) -> some View { self }
  nonisolated public func accessibilityHidden(_ hidden: Bool) -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func accessibilityAddTraits(_ traits: AccessibilityTraits) -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func accessibilityRemoveTraits(_ traits: AccessibilityTraits) -> some View { self }
  nonisolated public func accessibilityElement(children: AccessibilityChildBehavior = .ignore) -> some View { self }
  nonisolated public func accessibilitySortPriority(_ sortPriority: Double) -> some View { self }
  nonisolated public func accessibilityAction(_ actionKind: AccessibilityActionKind = .default,
                                              _ handler: @escaping () -> Void) -> some View { self }
  nonisolated public func accessibilityAction(named name: Text, _ handler: @escaping () -> Void) -> some View { self }
  nonisolated public func accessibilityAction(named nameKey: LocalizedStringKey,
                                              _ handler: @escaping () -> Void) -> some View { self }
  nonisolated public func accessibilityScrollAction(_ handler: @escaping (Edge) -> Void) -> some View { self }
  nonisolated public func accessibilityAdjustableAction(
    _ handler: @escaping (AccessibilityAdjustmentDirection) -> Void) -> some View { self }
  nonisolated public func accessibilityShowsLargeContentViewer() -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func accessibilityRepresentation<V: View>(@ViewBuilder representation: () -> V) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func accessibilityFocused(_ binding: AccessibilityFocusState<Bool>.Binding) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func accessibilityFocused<Value: Hashable>(
    _ binding: AccessibilityFocusState<Value>.Binding, equals value: Value) -> some View { self }

  @available(iOS, deprecated: 100000.0)
  nonisolated public func accessibility(label: Text) -> some View { self }
  @available(iOS, deprecated: 100000.0)
  nonisolated public func accessibility(value: Text) -> some View { self }
  @available(iOS, deprecated: 100000.0)
  nonisolated public func accessibility(hint: Text) -> some View { self }
  @available(iOS, deprecated: 100000.0)
  nonisolated public func accessibility(hidden: Bool) -> some View { self }
  @available(iOS, deprecated: 100000.0)
  nonisolated public func accessibility(identifier: String) -> some View { self }
  @available(iOS 14.0, *)
  @available(iOS, deprecated: 100000.0)
  nonisolated public func accessibility(addTraits traits: AccessibilityTraits) -> some View { self }
  @available(iOS 14.0, *)
  @available(iOS, deprecated: 100000.0)
  nonisolated public func accessibility(removeTraits traits: AccessibilityTraits) -> some View { self }
  @available(iOS, deprecated: 100000.0)
  nonisolated public func accessibility(sortPriority: Double) -> some View { self }
}

/// A property wrapper type that can read and write a value that SwiftUI
/// updates as the focus of any active accessibility technology changes.
@available(iOS 15.0, *)
@propertyWrapper
public struct AccessibilityFocusState<Value: Hashable>: DynamicProperty {
  /// A binding to the focus state.
  @propertyWrapper
  public struct Binding {
    internal var box: _FocusBox<Value>
    public var wrappedValue: Value {
      get { box.value }
      nonmutating set { box.value = newValue }
    }
    public var projectedValue: AccessibilityFocusState<Value>.Binding { self }
  }

  internal var box: _FocusBox<Value>

  public var wrappedValue: Value {
    get { box.value }
    nonmutating set { box.value = newValue }
  }

  public var projectedValue: AccessibilityFocusState<Value>.Binding { Binding(box: box) }

  nonisolated public init() where Value == Bool { box = _FocusBox(false) }
  nonisolated public init<T: Hashable>() where Value == T? { box = _FocusBox(nil) }
  public mutating func update() {}
}

/// The storage of a focus state.
@available(iOS 15.0, *)
public final class _FocusBox<Value> {
  internal var value: Value
  internal init(_ value: Value) { self.value = value }
}

/// A property wrapper type that can read and write a value that SwiftUI
/// updates as the placement of focus within the scene changes.
@available(iOS 15.0, *)
@propertyWrapper
public struct FocusState<Value: Hashable>: DynamicProperty {
  /// A binding to the focus state.
  @propertyWrapper
  public struct Binding {
    internal var box: _FocusBox<Value>
    public var wrappedValue: Value {
      get { box.value }
      nonmutating set { box.value = newValue }
    }
    public var projectedValue: FocusState<Value>.Binding { self }
  }

  internal var box: _FocusBox<Value>

  public var wrappedValue: Value {
    get { box.value }
    nonmutating set { box.value = newValue }
  }

  public var projectedValue: FocusState<Value>.Binding { Binding(box: box) }

  nonisolated public init() where Value == Bool { box = _FocusBox(false) }
  nonisolated public init<T: Hashable>() where Value == T? { box = _FocusBox(nil) }
  public mutating func update() {}
}

@available(iOS 15.0, *)
extension View {
  nonisolated public func focused(_ condition: FocusState<Bool>.Binding) -> some View { self }
  nonisolated public func focused<Value: Hashable>(_ binding: FocusState<Value>.Binding,
                                                   equals value: Value) -> some View { self }
}

// MARK: - Text

/// The kinds of text case.
@available(iOS 14.0, *)
extension Text {
  public enum Case: Hashable, Sendable {
    case uppercase
    case lowercase
  }

  /// The type of truncation to apply to a line of text when it's too long
  /// to fit in the available space.
  public enum TruncationMode: Hashable, Sendable {
    case head
    case tail
    case middle
  }

  /// A line style for underlines and strikethroughs.
  @available(iOS 15.0, *)
  public struct LineStyle: Hashable, Sendable {
    public enum Pattern: Hashable, Sendable {
      case solid, dot, dash, dashDot, dashDotDot
    }
    nonisolated public init(pattern: Pattern = .solid, color: Color? = nil) {}
    public static let single = LineStyle()
  }
}

@available(iOS 13.0, *)
extension Text {
  /// Sets the color of the text.
  public func foregroundColor(_ color: Color?) -> Text {
    var t = self
    t.style.foreground = color
    return t
  }

  /// Sets the font weight of the text.
  public func fontWeight(_ weight: Font.Weight?) -> Text {
    var t = self
    if let weight { t.style.font = (t.style.font ?? .body).weight(weight) }
    return t
  }

  /// Applies an underline to the text.
  public func underline(_ isActive: Bool = true, color: Color? = nil) -> Text { self }

  /// Applies an underline with a pattern to the text.
  @available(iOS 16.0, *)
  public func underline(_ isActive: Bool = true, pattern: Text.LineStyle.Pattern, color: Color? = nil) -> Text { self }

  /// Applies a strikethrough to the text.
  public func strikethrough(_ isActive: Bool = true, color: Color? = nil) -> Text { self }

  /// Sets the spacing, or kerning, between characters.
  public func kerning(_ kerning: CGFloat) -> Text { self }

  /// Sets the tracking for the text.
  public func tracking(_ tracking: CGFloat) -> Text { self }

  /// Sets the vertical offset for the text relative to its baseline.
  public func baselineOffset(_ baselineOffset: CGFloat) -> Text { self }

  /// Concatenates the text of two text views.
  public static func + (lhs: Text, rhs: Text) -> Text { Text(verbatim: lhs._string + rhs._string) }
}

@available(iOS 13.0, *)
extension View {
  /// Sets the color of the foreground elements displayed by this view.
  nonisolated public func foregroundColor(_ color: Color?) -> some View {
    let resolvable = color.map { $0 as any _ResolvableStyle }
    return modifier(_CeriseEnvironmentModifier { $0.foreground = resolvable })
  }

  /// Sets the maximum number of lines that text can occupy in this view.
  nonisolated public func lineLimit(_ number: Int?) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func lineLimit(_ limit: Int, reservesSpace: Bool) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func lineLimit<R: RangeExpression>(_ limit: R) -> some View where R.Bound == Int { self }
  nonisolated public func minimumScaleFactor(_ factor: CGFloat) -> some View { self }
  nonisolated public func lineSpacing(_ lineSpacing: CGFloat) -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func truncationMode(_ mode: Text.TruncationMode) -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func textCase(_ textCase: Text.Case?) -> some View { self }
  nonisolated public func allowsTightening(_ flag: Bool) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func fontWeight(_ weight: Font.Weight?) -> some View {
    modifier(_CeriseEnvironmentModifier { env in
      if let weight { env.font = (env.font ?? .body).weight(weight) }
    })
  }
  @available(iOS 16.0, *)
  nonisolated public func underline(_ isActive: Bool = true, pattern: Text.LineStyle.Pattern = .solid,
                                    color: Color? = nil) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func strikethrough(_ isActive: Bool = true, pattern: Text.LineStyle.Pattern = .solid,
                                        color: Color? = nil) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func kerning(_ kerning: CGFloat) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func tracking(_ tracking: CGFloat) -> some View { self }
  nonisolated public func keyboardType(_ type: UIKeyboardType) -> some View { self }
  nonisolated public func textContentType(_ textContentType: UITextContentType?) -> some View { self }
  nonisolated public func autocapitalization(_ style: UITextAutocapitalizationType) -> some View { self }
  nonisolated public func disableAutocorrection(_ disable: Bool?) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func autocorrectionDisabled(_ disable: Bool = true) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func textInputAutocapitalization(_ autocapitalization: TextInputAutocapitalization?) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func submitLabel(_ submitLabel: SubmitLabel) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func onSubmit(of triggers: SubmitTriggers = .text, _ action: @escaping () -> Void) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func textSelection<S: TextSelectability>(_ selectability: S) -> some View { self }
}

/// How text input is capitalized.
@available(iOS 15.0, *)
public struct TextInputAutocapitalization: Sendable {
  internal let _id: Int
  public static let never = TextInputAutocapitalization(_id: 0)
  public static let words = TextInputAutocapitalization(_id: 1)
  public static let sentences = TextInputAutocapitalization(_id: 2)
  public static let characters = TextInputAutocapitalization(_id: 3)
}

/// The label of the return key.
@available(iOS 15.0, *)
public struct SubmitLabel: Sendable {
  internal let _id: Int
  public static let done = SubmitLabel(_id: 0)
  public static let go = SubmitLabel(_id: 1)
  public static let send = SubmitLabel(_id: 2)
  public static let join = SubmitLabel(_id: 3)
  public static let route = SubmitLabel(_id: 4)
  public static let search = SubmitLabel(_id: 5)
  public static let `return` = SubmitLabel(_id: 6)
  public static let next = SubmitLabel(_id: 7)
  public static let `continue` = SubmitLabel(_id: 8)
}

/// What triggers a submit action.
@available(iOS 15.0, *)
public struct SubmitTriggers: OptionSet, Sendable {
  public let rawValue: Int
  nonisolated public init(rawValue: Int) { self.rawValue = rawValue }
  public static let text = SubmitTriggers(rawValue: 1 << 0)
  public static let search = SubmitTriggers(rawValue: 1 << 1)
}

/// Whether text can be selected.
@available(iOS 15.0, *)
public protocol TextSelectability {}
@available(iOS 15.0, *) public struct EnabledTextSelectability: TextSelectability {}
@available(iOS 15.0, *) public struct DisabledTextSelectability: TextSelectability {}
@available(iOS 15.0, *)
extension TextSelectability where Self == EnabledTextSelectability {
  public static var enabled: EnabledTextSelectability { EnabledTextSelectability() }
}
@available(iOS 15.0, *)
extension TextSelectability where Self == DisabledTextSelectability {
  public static var disabled: DisabledTextSelectability { DisabledTextSelectability() }
}

// MARK: - Layout and effects

/// Modes for compositing a view with overlapping content.
@available(iOS 13.0, *)
public enum BlendMode: Hashable, Sendable {
  case normal, multiply, screen, overlay, darken, lighten, colorDodge, colorBurn, softLight, hardLight
  case difference, exclusion, hue, saturation, color, luminosity, sourceAtop, destinationOver
  case destinationOut, plusDarker, plusLighter
}

/// A kind of transition between a view's contents.
@available(iOS 16.0, *)
public struct ContentTransition: Equatable, Sendable {
  internal let _id: Int
  public static let identity = ContentTransition(_id: 0)
  public static let opacity = ContentTransition(_id: 1)
  public static let interpolate = ContentTransition(_id: 2)
  public static func numericText(countsDown: Bool = false) -> ContentTransition { ContentTransition(_id: 3) }
  @available(iOS 17.0, *)
  public static func numericText(value: Double) -> ContentTransition { ContentTransition(_id: 3) }
}

/// How a scroll view bounces.
@available(iOS 16.4, *)
public struct ScrollBounceBehavior: Sendable {
  internal let _id: Int
  public static let automatic = ScrollBounceBehavior(_id: 0)
  public static let always = ScrollBounceBehavior(_id: 1)
  public static let basedOnSize = ScrollBounceBehavior(_id: 2)
}

/// The style of a scroll view's edge effect.
@available(iOS 26.0, *)
public struct ScrollEdgeEffectStyle: Hashable, Sendable {
  internal let _id: Int
  public static let automatic = ScrollEdgeEffectStyle(_id: 0)
  public static let hard = ScrollEdgeEffectStyle(_id: 1)
  public static let soft = ScrollEdgeEffectStyle(_id: 2)
}

/// The visibility of scroll indicators.
@available(iOS 16.0, *)
public struct ScrollIndicatorVisibility: Equatable, Sendable {
  internal let _id: Int
  /// Scroll indicator visibility depends on the policies of the component
  /// accepting the visibility configuration.
  public static var automatic: ScrollIndicatorVisibility { ScrollIndicatorVisibility(_id: 0) }
  /// Show the scroll indicators.
  public static var visible: ScrollIndicatorVisibility { ScrollIndicatorVisibility(_id: 1) }
  /// Hide the scroll indicators, but show them while scrolling on platforms
  /// that require it.
  public static var hidden: ScrollIndicatorVisibility { ScrollIndicatorVisibility(_id: 2) }
  /// Scroll indicators are never visible, even when interacted with.
  public static var never: ScrollIndicatorVisibility { ScrollIndicatorVisibility(_id: 3) }
}

@available(iOS 13.0, *)
extension View {
  nonisolated public func scaledToFit() -> some View { aspectRatio(nil, contentMode: .fit) }
  nonisolated public func scaledToFill() -> some View { aspectRatio(nil, contentMode: .fill) }
  nonisolated public func aspectRatio(_ aspectRatio: CGSize, contentMode: ContentMode) -> some View {
    self.aspectRatio(aspectRatio.height == 0 ? nil : aspectRatio.width / aspectRatio.height, contentMode: contentMode)
  }

  @available(iOS, deprecated: 100000.0, renamed: "ignoresSafeArea(_:edges:)")
  nonisolated public func edgesIgnoringSafeArea(_ edges: Edge.Set) -> some View {
    ignoresSafeArea(.all, edges: edges)
  }

  nonisolated public func contentShape<S: Shape>(_ shape: S, eoFill: Bool = false) -> some View { self }
  nonisolated public func rotationEffect(_ angle: Angle, anchor: UnitPoint = .center) -> some View { self }
  nonisolated public func scaleEffect(_ scale: CGFloat, anchor: UnitPoint = .center) -> some View { self }
  nonisolated public func scaleEffect(_ scale: CGSize, anchor: UnitPoint = .center) -> some View { self }
  nonisolated public func scaleEffect(x: CGFloat = 1, y: CGFloat = 1, anchor: UnitPoint = .center) -> some View { self }
  nonisolated public func rotation3DEffect(_ angle: Angle, axis: (x: CGFloat, y: CGFloat, z: CGFloat),
                                           anchor: UnitPoint = .center, anchorZ: CGFloat = 0,
                                           perspective: CGFloat = 1) -> some View { self }
  nonisolated public func offset(_ offset: CGSize) -> some View { self }
  nonisolated public func offset(x: CGFloat = 0, y: CGFloat = 0) -> some View { self }
  nonisolated public func position(_ position: CGPoint) -> some View { self }
  nonisolated public func position(x: CGFloat = 0, y: CGFloat = 0) -> some View { self }
  nonisolated public func layoutPriority(_ value: Double) -> some View { self }
  nonisolated public func zIndex(_ value: Double) -> some View { self }
  nonisolated public func clipped(antialiased: Bool = false) -> some View { clipShape(Rectangle()) }
  nonisolated public func cornerRadius(_ radius: CGFloat, antialiased: Bool = true) -> some View {
    clipShape(RoundedRectangle(cornerRadius: radius, style: .circular))
  }
  nonisolated public func drawingGroup(opaque: Bool = false, colorMode: ColorRenderingMode = .nonLinear) -> some View { self }
  nonisolated public func compositingGroup() -> some View { self }
  nonisolated public func blendMode(_ blendMode: BlendMode) -> some View { self }
  nonisolated public func border<S: ShapeStyle>(_ content: S, width: CGFloat = 1) -> some View {
    overlay(Rectangle().strokeBorder(content, lineWidth: width))
  }
  nonisolated public func allowsHitTesting(_ enabled: Bool) -> some View { self }
  nonisolated public func flipsForRightToLeftLayoutDirection(_ enabled: Bool) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func contentTransition(_ transition: ContentTransition) -> some View { self }
  nonisolated public func tag<V: Hashable>(_ tag: V) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func tag<V: Hashable>(_ tag: V, includeOptional: Bool) -> some View { self }
  nonisolated public func labelsHidden() -> some View { self }
  nonisolated public func id<ID: Hashable>(_ id: ID) -> some View { self }
  nonisolated public func accentColor(_ accentColor: Color?) -> some View {
    modifier(_CeriseEnvironmentModifier { $0.tintStyle = accentColor })
  }
  @available(iOS 15.0, *)
  nonisolated public func tint(_ tint: Color?) -> some View {
    modifier(_CeriseEnvironmentModifier { $0.tintStyle = tint })
  }
  @available(iOS 16.0, *)
  nonisolated public func tint<S: ShapeStyle>(_ tint: S?) -> some View {
    let resolvable = tint.flatMap { $0 as? any _ResolvableStyle }
    return modifier(_CeriseEnvironmentModifier { $0.tintStyle = resolvable })
  }
  nonisolated public func colorMultiply(_ color: Color) -> some View { self }
  nonisolated public func brightness(_ amount: Double) -> some View { self }
  nonisolated public func colorInvert() -> some View { self }
  nonisolated public func luminanceToAlpha() -> some View { self }
  @_disfavoredOverload
  nonisolated public func overlay<Overlay: View>(_ overlay: Overlay, alignment: Alignment = .center) -> some View {
    modifier(_OverlayModifier(overlay: overlay, alignment: alignment))
  }
  @available(iOS 15.0, *)
  nonisolated public func overlay<S: ShapeStyle>(_ style: S, ignoresSafeAreaEdges edges: Edge.Set = .all) -> some View {
    overlay(Rectangle().fill(style))
  }
  @available(iOS 15.0, *)
  nonisolated public func overlay<S: ShapeStyle, T: Shape>(_ style: S, in shape: T,
                                                           fillStyle: FillStyle = FillStyle()) -> some View {
    overlay(shape.fill(style, style: fillStyle))
  }
  @_disfavoredOverload
  nonisolated public func background<Background: View>(_ background: Background,
                                                       alignment: Alignment = .center) -> some View {
    modifier(_CeriseContainerBackground(background: background, alignment: alignment))
  }
  @available(iOS 15.0, *)
  nonisolated public func background<V: View>(alignment: Alignment = .center,
                                              @ViewBuilder content: () -> V) -> some View {
    modifier(_CeriseContainerBackground(background: content(), alignment: alignment))
  }
  @available(iOS 15.0, *)
  nonisolated public func background(ignoresSafeAreaEdges edges: Edge.Set = .all) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func background<S: ShapeStyle, T: Shape>(_ style: S, in shape: T,
                                                              fillStyle: FillStyle = FillStyle()) -> some View {
    background(shape.fill(style, style: fillStyle))
  }
  @available(iOS 15.0, *)
  nonisolated public func background<T: InsettableShape>(in shape: T, fillStyle: FillStyle = FillStyle()) -> some View {
    background(shape.fill(style: fillStyle))
  }

  @available(iOS 15.0, *)
  nonisolated public func safeAreaInset<V: View>(edge: VerticalEdge, alignment: HorizontalAlignment = .center,
                                                 spacing: CGFloat? = nil,
                                                 @ViewBuilder content: () -> V) -> some View {
    let inset = content()
    return VStack(spacing: spacing ?? 0) {
      if edge == .top { inset }
      self
      if edge == .bottom { inset }
    }
  }

  @available(iOS 16.0, *)
  nonisolated public func scrollContentBackground(_ visibility: Visibility) -> some View { self }
  @available(iOS 16.4, *)
  nonisolated public func scrollBounceBehavior(_ behavior: ScrollBounceBehavior,
                                               axes: Axis.Set = [.vertical]) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func scrollIndicators(_ visibility: ScrollIndicatorVisibility,
                                           axes: Axis.Set = [.vertical, .horizontal]) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func scrollDisabled(_ disabled: Bool) -> some View { self }
  @available(iOS 26.0, *)
  nonisolated public func scrollEdgeEffectStyle(_ style: ScrollEdgeEffectStyle?, for edges: Edge.Set) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func contentMargins(_ edges: Edge.Set = .all, _ length: CGFloat?) -> some View { self }

  @available(iOS 15.0, *)
  nonisolated public func listRowSeparator(_ visibility: Visibility,
                                           edges: VerticalEdge.Set = .all) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func listSectionSeparator(_ visibility: Visibility,
                                               edges: VerticalEdge.Set = .all) -> some View { self }
  nonisolated public func listRowInsets(_ insets: EdgeInsets?) -> some View { self }
  nonisolated public func listRowBackground<V: View>(_ view: V?) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func listRowSeparatorTint(_ color: Color?, edges: VerticalEdge.Set = .all) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func listSectionSpacing(_ spacing: CGFloat) -> some View { self }

  @available(iOS 15.0, *)
  nonisolated public func symbolRenderingMode(_ mode: SymbolRenderingMode?) -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func redacted(reason: RedactionReasons) -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func unredacted() -> some View { self }
}

/// A symbol rendering mode.
@available(iOS 15.0, *)
public struct SymbolRenderingMode: Sendable {
  internal let _id: Int
  public static let monochrome = SymbolRenderingMode(_id: 0)
  public static let multicolor = SymbolRenderingMode(_id: 1)
  public static let hierarchical = SymbolRenderingMode(_id: 2)
  public static let palette = SymbolRenderingMode(_id: 3)
}

/// The reasons to apply a redaction to data displayed on screen.
@available(iOS 14.0, *)
public struct RedactionReasons: OptionSet, Sendable {
  public let rawValue: Int
  nonisolated public init(rawValue: Int) { self.rawValue = rawValue }
  public static let placeholder = RedactionReasons(rawValue: 1 << 0)
  @available(iOS 15.0, *) public static let privacy = RedactionReasons(rawValue: 1 << 1)
  @available(iOS 16.0, *) public static let invalidated = RedactionReasons(rawValue: 1 << 2)
}

@available(iOS 15.0, *)
extension Image {
  public func symbolRenderingMode(_ mode: SymbolRenderingMode?) -> Image { self }
}

// MARK: - Navigation and toolbars

/// A configuration for a navigation bar's title.
@available(iOS 13.0, *)
public enum NavigationBarItem {
  /// A style for displaying the title of a navigation bar.
  public enum TitleDisplayMode: Hashable, Sendable {
    case automatic
    case inline
    case large
  }
}

/// The placement of a toolbar item.
@available(iOS 14.0, *)
public struct ToolbarItemPlacement: Sendable {
  internal let _id: Int
  public static let automatic = ToolbarItemPlacement(_id: 0)
  public static let principal = ToolbarItemPlacement(_id: 1)
  public static let navigation = ToolbarItemPlacement(_id: 2)
  public static let primaryAction = ToolbarItemPlacement(_id: 3)
  public static let status = ToolbarItemPlacement(_id: 4)
  public static let confirmationAction = ToolbarItemPlacement(_id: 5)
  public static let cancellationAction = ToolbarItemPlacement(_id: 6)
  public static let destructiveAction = ToolbarItemPlacement(_id: 7)
  public static let keyboard = ToolbarItemPlacement(_id: 8)
  public static let navigationBarLeading = ToolbarItemPlacement(_id: 9)
  public static let navigationBarTrailing = ToolbarItemPlacement(_id: 10)
  public static let bottomBar = ToolbarItemPlacement(_id: 11)
  @available(iOS 14.0, *) public static let topBarLeading = ToolbarItemPlacement(_id: 9)
  @available(iOS 14.0, *) public static let topBarTrailing = ToolbarItemPlacement(_id: 10)
}

/// A kind of bar that a toolbar modifier applies to.
@available(iOS 16.0, *)
public struct ToolbarPlacement: Sendable {
  internal let _id: Int
  public static let automatic = ToolbarPlacement(_id: 0)
  public static let navigationBar = ToolbarPlacement(_id: 1)
  public static let bottomBar = ToolbarPlacement(_id: 2)
  public static let tabBar = ToolbarPlacement(_id: 3)
}

/// Conforming types represent items that can be placed in various
/// locations in a toolbar.
@available(iOS 14.0, *)
public protocol ToolbarContent {
  associatedtype Body: ToolbarContent
  @ToolbarContentBuilder var body: Self.Body { get }
}

/// A toolbar content that is a single item.
@available(iOS 14.0, *)
public struct ToolbarItem<ID, Content: View>: ToolbarContent {
  internal var content: Content
  internal var placement: ToolbarItemPlacement = .automatic
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 14.0, *)
extension ToolbarItem where ID == () {
  nonisolated public init(placement: ToolbarItemPlacement = .automatic, @ViewBuilder content: () -> Content) {
    self.content = content()
    self.placement = placement
  }
}

/// A group of toolbar items.
@available(iOS 14.0, *)
public struct ToolbarItemGroup<Content: View>: ToolbarContent {
  internal var content: Content
  internal var placement: ToolbarItemPlacement
  nonisolated public init(placement: ToolbarItemPlacement = .automatic, @ViewBuilder content: () -> Content) {
    self.content = content()
    self.placement = placement
  }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// Toolbar content made of several items.
@available(iOS 14.0, *)
public struct _TupleToolbarContent<T>: ToolbarContent {
  internal var value: T
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// Toolbar content chosen by a condition.
@available(iOS 14.0, *)
public struct _ConditionalToolbarContent<TrueContent: ToolbarContent, FalseContent: ToolbarContent>: ToolbarContent {
  internal enum Storage { case first(TrueContent), second(FalseContent) }
  internal var storage: Storage
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 14.0, *)
extension Optional: ToolbarContent where Wrapped: ToolbarContent {
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 14.0, *)
extension Never: ToolbarContent {}

/// Constructs a toolbar item set from multi-expression closures.
@available(iOS 14.0, *)
@resultBuilder
public struct ToolbarContentBuilder {
  public static func buildExpression<Content: ToolbarContent>(_ content: Content) -> Content { content }
  public static func buildBlock<C: ToolbarContent>(_ content: C) -> C { content }
  public static func buildBlock<each C: ToolbarContent>(_ content: repeat each C) -> _TupleToolbarContent<(repeat each C)> {
    _TupleToolbarContent(value: (repeat each content))
  }
  public static func buildIf<C: ToolbarContent>(_ content: C?) -> C? { content }
  public static func buildEither<T: ToolbarContent, F: ToolbarContent>(first: T) -> _ConditionalToolbarContent<T, F> {
    _ConditionalToolbarContent(storage: .first(first))
  }
  public static func buildEither<T: ToolbarContent, F: ToolbarContent>(second: F) -> _ConditionalToolbarContent<T, F> {
    _ConditionalToolbarContent(storage: .second(second))
  }
  public static func buildLimitedAvailability<C: ToolbarContent>(_ content: C) -> C { content }
}

@available(iOS 13.0, *)
extension View {
  @available(iOS 14.0, *)
  nonisolated public func navigationTitle(_ title: Text) -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func navigationTitle(_ titleKey: LocalizedStringKey) -> some View { self }
  @available(iOS 14.0, *)
  @_disfavoredOverload
  nonisolated public func navigationTitle<S: StringProtocol>(_ title: S) -> some View { self }
  nonisolated public func navigationBarTitle(_ title: Text) -> some View { self }
  nonisolated public func navigationBarTitle(_ titleKey: LocalizedStringKey) -> some View { self }
  @_disfavoredOverload
  nonisolated public func navigationBarTitle<S: StringProtocol>(_ title: S) -> some View { self }
  nonisolated public func navigationBarTitle(_ title: Text,
                                             displayMode: NavigationBarItem.TitleDisplayMode) -> some View { self }
  nonisolated public func navigationBarTitle(_ titleKey: LocalizedStringKey,
                                             displayMode: NavigationBarItem.TitleDisplayMode) -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func navigationBarTitleDisplayMode(_ displayMode: NavigationBarItem.TitleDisplayMode) -> some View { self }
  nonisolated public func navigationBarHidden(_ hidden: Bool) -> some View { self }
  nonisolated public func navigationBarBackButtonHidden(_ hidesBackButton: Bool = true) -> some View { self }
  nonisolated public func navigationBarItems<L: View, T: View>(leading: L, trailing: T) -> some View { self }
  nonisolated public func navigationBarItems<L: View>(leading: L) -> some View { self }
  nonisolated public func navigationBarItems<T: View>(trailing: T) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func navigationDestination<D: Hashable, C: View>(
    for data: D.Type, @ViewBuilder destination: @escaping (D) -> C) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func navigationDestination<V: View>(
    isPresented: Binding<Bool>, @ViewBuilder destination: () -> V) -> some View { self }

  @available(iOS 14.0, *)
  nonisolated public func toolbar<Content: View>(@ViewBuilder content: () -> Content) -> some View {
    modifier(_CeriseToolbar(content: ToolbarItemGroup(placement: .automatic) { content() }))
  }
  @available(iOS 14.0, *)
  nonisolated public func toolbar<Content: ToolbarContent>(@ToolbarContentBuilder content: () -> Content) -> some View {
    modifier(_CeriseToolbar(content: content()))
  }
  @available(iOS 16.0, *)
  nonisolated public func toolbar(_ visibility: Visibility, for bars: ToolbarPlacement...) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func toolbarBackground(_ visibility: Visibility, for bars: ToolbarPlacement...) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func toolbarBackground<S: ShapeStyle>(_ style: S, for bars: ToolbarPlacement...) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func toolbarColorScheme(_ colorScheme: ColorScheme?, for bars: ToolbarPlacement...) -> some View { self }
  nonisolated public func statusBarHidden(_ hidden: Bool = true) -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func statusBar(hidden: Bool) -> some View { self }
}

// MARK: - Presentations

/// A type that represents a height where a sheet naturally rests.
@available(iOS 16.0, *)
public struct PresentationDetent: Hashable, Sendable {
  internal let _id: Double
  public static let medium = PresentationDetent(_id: -1)
  public static let large = PresentationDetent(_id: -2)
  public static func fraction(_ fraction: CGFloat) -> PresentationDetent { PresentationDetent(_id: Double(fraction)) }
  public static func height(_ height: CGFloat) -> PresentationDetent { PresentationDetent(_id: 1000 + Double(height)) }
}

/// A representation of an alert presentation (deprecated in iOS 15).
@available(iOS 13.0, *)
public struct Alert {
  /// A button representing an operation of an alert presentation.
  public struct Button {
    internal var label: Text
    internal var action: (() -> Void)?
    public static func `default`(_ label: Text, action: (() -> Void)? = {}) -> Alert.Button {
      Button(label: label, action: action)
    }
    public static func cancel(_ label: Text, action: (() -> Void)? = {}) -> Alert.Button {
      Button(label: label, action: action)
    }
    public static func cancel(_ action: (() -> Void)? = {}) -> Alert.Button {
      Button(label: Text(verbatim: "Cancel"), action: action)
    }
    public static func destructive(_ label: Text, action: (() -> Void)? = {}) -> Alert.Button {
      Button(label: label, action: action)
    }
  }

  internal var title: Text
  internal var message: Text?

  nonisolated public init(title: Text, message: Text? = nil, dismissButton: Alert.Button? = nil) {
    self.title = title
    self.message = message
  }

  nonisolated public init(title: Text, message: Text? = nil, primaryButton: Alert.Button, secondaryButton: Alert.Button) {
    self.title = title
    self.message = message
  }
}

@available(iOS 13.0, *)
extension View {
  nonisolated public func sheet<Content: View>(isPresented: Binding<Bool>, onDismiss: (() -> Void)? = nil,
                                               @ViewBuilder content: @escaping () -> Content) -> some View {
    modifier(_SheetModifier(isPresented: { isPresented.wrappedValue }, dismissed: {
      isPresented.wrappedValue = false
      onDismiss?()
    }, content: content))
  }
  nonisolated public func sheet<Item: Identifiable, Content: View>(
    item: Binding<Item?>, onDismiss: (() -> Void)? = nil,
    @ViewBuilder content: @escaping (Item) -> Content) -> some View {
    modifier(_SheetModifier(isPresented: { item.wrappedValue != nil }, dismissed: {
      item.wrappedValue = nil
      onDismiss?()
    }, content: { item.wrappedValue.map(content) }))
  }
  @available(iOS 14.0, *)
  nonisolated public func fullScreenCover<Content: View>(isPresented: Binding<Bool>, onDismiss: (() -> Void)? = nil,
                                                         @ViewBuilder content: @escaping () -> Content) -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func fullScreenCover<Item: Identifiable, Content: View>(
    item: Binding<Item?>, onDismiss: (() -> Void)? = nil,
    @ViewBuilder content: @escaping (Item) -> Content) -> some View { self }
  // iOS 18's overload, with an optional arrow edge, is preferred where
  // it's available.
  @_disfavoredOverload
  nonisolated public func popover<Content: View>(isPresented: Binding<Bool>, attachmentAnchor: PopoverAttachmentAnchor = .rect(.bounds),
                                                 arrowEdge: Edge = .top,
                                                 @ViewBuilder content: @escaping () -> Content) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func presentationDetents(_ detents: Set<PresentationDetent>) -> some View {
    modifier(_PresentationDetentsModifier(detents: detents))
  }
  @available(iOS 16.0, *)
  nonisolated public func presentationDragIndicator(_ visibility: Visibility) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func interactiveDismissDisabled(_ isDisabled: Bool = true) -> some View { self }
  nonisolated public func alert(isPresented: Binding<Bool>, content: () -> Alert) -> some View { self }
  nonisolated public func alert<Item: Identifiable>(item: Binding<Item?>, content: (Item) -> Alert) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func alert<A: View>(_ titleKey: LocalizedStringKey, isPresented: Binding<Bool>,
                                         @ViewBuilder actions: () -> A) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func alert<A: View, M: View>(_ titleKey: LocalizedStringKey, isPresented: Binding<Bool>,
                                                  @ViewBuilder actions: () -> A,
                                                  @ViewBuilder message: () -> M) -> some View { self }
  @available(iOS 15.0, *)
  @_disfavoredOverload
  nonisolated public func alert<S: StringProtocol, A: View>(_ title: S, isPresented: Binding<Bool>,
                                                            @ViewBuilder actions: () -> A) -> some View { self }
  @available(iOS 15.0, *)
  @_disfavoredOverload
  nonisolated public func alert<S: StringProtocol, A: View, M: View>(_ title: S, isPresented: Binding<Bool>,
                                                                     @ViewBuilder actions: () -> A,
                                                                     @ViewBuilder message: () -> M) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func confirmationDialog<A: View>(_ titleKey: LocalizedStringKey, isPresented: Binding<Bool>,
                                                      titleVisibility: Visibility = .automatic,
                                                      @ViewBuilder actions: () -> A) -> some View { self }
  nonisolated public func contextMenu<MenuItems: View>(@ViewBuilder menuItems: () -> MenuItems) -> some View { self }
}

/// An attachment anchor for a popover.
@available(iOS 13.0, *)
public enum PopoverAttachmentAnchor {
  case rect(Anchor<CGRect>.Source)
  case point(UnitPoint)
}

/// An opaque value derived from an anchor source and a particular view.
@available(iOS 13.0, *)
public struct Anchor<Value> {
  /// A type-erased geometry value that produces an anchored value of a
  /// given type.
  public struct Source {
    internal init() {}
  }
}

@available(iOS 13.0, *)
extension Anchor.Source where Value == CGRect {
  public static var bounds: Anchor<CGRect>.Source { Anchor<CGRect>.Source() }
}

// MARK: - Gestures

/// An instance that matches a sequence of events to a gesture, and
/// returns a stream of values for each of its states.
@available(iOS 13.0, *)
@MainActor @preconcurrency
public protocol Gesture<Value> {
  associatedtype Value
  associatedtype Body: Gesture
  var body: Self.Body { get }
}

@available(iOS 13.0, *)
extension Never: Gesture {
  public typealias Value = Never
}

/// A gesture that recognizes one or more taps.
@available(iOS 13.0, *)
public struct TapGesture: Gesture {
  public var count: Int
  nonisolated public init(count: Int = 1) { self.count = count }
  public typealias Value = ()
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A gesture that succeeds when the user performs a long press.
@available(iOS 13.0, *)
public struct LongPressGesture: Gesture {
  public var minimumDuration: Double
  public var maximumDistance: CGFloat
  nonisolated public init(minimumDuration: Double = 0.5, maximumDistance: CGFloat = 10) {
    self.minimumDuration = minimumDuration
    self.maximumDistance = maximumDistance
  }
  public typealias Value = Bool
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A dragging motion that invokes an action as the drag-event sequence
/// changes.
@available(iOS 13.0, *)
public struct DragGesture: Gesture {
  /// The attributes of a drag gesture.
  public struct Value: Equatable, Sendable {
    public var time: Date
    public var location: CGPoint
    public var startLocation: CGPoint
    public var translation: CGSize {
      CGSize(width: location.x - startLocation.x, height: location.y - startLocation.y)
    }
    public var velocity: CGSize { .zero }
    public var predictedEndLocation: CGPoint { location }
    public var predictedEndTranslation: CGSize { translation }
  }

  public var minimumDistance: CGFloat
  public var coordinateSpace: CoordinateSpace

  nonisolated public init(minimumDistance: CGFloat = 10, coordinateSpace: CoordinateSpace = .local) {
    self.minimumDistance = minimumDistance
    self.coordinateSpace = coordinateSpace
  }

  @available(iOS 17.0, *)
  nonisolated public init(minimumDistance: CGFloat = 10, coordinateSpace: some CoordinateSpaceProtocol = .local) {
    self.minimumDistance = minimumDistance
    self.coordinateSpace = coordinateSpace.coordinateSpace
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A gesture that updates state or runs actions as it changes and ends.
@available(iOS 13.0, *)
public struct _ChangedGesture<Content: Gesture>: Gesture {
  internal var content: Content
  internal var changed: ((Content.Value) -> Void)?
  internal var ended: ((Content.Value) -> Void)?
  public typealias Value = Content.Value
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A gesture that recognizes two gestures at the same time.
@available(iOS 13.0, *)
public struct SimultaneousGesture<First: Gesture, Second: Gesture>: Gesture {
  public var first: First
  public var second: Second
  nonisolated public init(_ first: First, _ second: Second) {
    self.first = first
    self.second = second
  }
  /// The value of a simultaneous gesture.
  public struct Value {
    public var first: First.Value?
    public var second: Second.Value?
  }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension Gesture {
  public func onChanged(_ action: @escaping (Self.Value) -> Void) -> _ChangedGesture<Self> where Self.Value: Equatable {
    _ChangedGesture(content: self, changed: action, ended: nil)
  }

  public func onEnded(_ action: @escaping (Self.Value) -> Void) -> _ChangedGesture<Self> {
    _ChangedGesture(content: self, changed: nil, ended: action)
  }

  public func updating<State>(_ state: GestureState<State>,
                              body: @escaping (Self.Value, inout State, inout Transaction) -> Void) -> Self {
    self
  }

  public func simultaneously<Other: Gesture>(with other: Other) -> SimultaneousGesture<Self, Other> {
    SimultaneousGesture(self, other)
  }
}

@available(iOS 13.0, *)
extension _ChangedGesture {
  public func onChanged(_ action: @escaping (Value) -> Void) -> _ChangedGesture<Content> where Value: Equatable {
    var g = self
    g.changed = action
    return g
  }

  public func onEnded(_ action: @escaping (Value) -> Void) -> _ChangedGesture<Content> {
    var g = self
    g.ended = action
    return g
  }
}

/// A property wrapper type that updates a property while the user
/// performs a gesture and resets the property back to its initial state
/// when the gesture ends.
@available(iOS 13.0, *)
@propertyWrapper
public struct GestureState<Value>: DynamicProperty {
  internal var initial: Value
  nonisolated public init(wrappedValue: Value) { self.initial = wrappedValue }
  nonisolated public init(initialValue: Value) { self.initial = initialValue }
  nonisolated public init(wrappedValue: Value, resetTransaction: Transaction) { self.initial = wrappedValue }
  public var wrappedValue: Value { initial }
  public var projectedValue: GestureState<Value> { self }
  public mutating func update() {}
}

/// Options that control how adding a gesture to a view affects other
/// gestures recognized by the view and its subviews.
@available(iOS 13.0, *)
public struct GestureMask: OptionSet, Sendable {
  public let rawValue: UInt32
  nonisolated public init(rawValue: UInt32) { self.rawValue = rawValue }
  public static let none = GestureMask([])
  public static let gesture = GestureMask(rawValue: 1 << 0)
  public static let subviews = GestureMask(rawValue: 1 << 1)
  public static let all = GestureMask(rawValue: 3)
}

@available(iOS 13.0, *)
extension View {
  /// Adds an action to perform when this view recognizes a tap gesture.
  nonisolated public func onTapGesture(count: Int = 1, perform action: @escaping () -> Void) -> some View {
    modifier(_CeriseTap(action: action))
  }

  nonisolated public func onLongPressGesture(minimumDuration: Double = 0.5, maximumDistance: CGFloat = 10,
                                             perform action: @escaping () -> Void,
                                             onPressingChanged: ((Bool) -> Void)? = nil) -> some View { self }

  /// Attaches a gesture to the view.
  nonisolated public func gesture<T: Gesture>(_ gesture: T, including mask: GestureMask = .all) -> some View {
    modifier(_CeriseTap(action: _tapAction(gesture)))
  }

  nonisolated public func simultaneousGesture<T: Gesture>(_ gesture: T, including mask: GestureMask = .all) -> some View {
    modifier(_CeriseTap(action: _tapAction(gesture)))
  }

  nonisolated public func highPriorityGesture<T: Gesture>(_ gesture: T, including mask: GestureMask = .all) -> some View {
    modifier(_CeriseTap(action: _tapAction(gesture)))
  }
}

/// What a gesture does when tapped, if it is a tap gesture with an action.
@available(iOS 13.0, *)
func _tapAction<T: Gesture>(_ gesture: T) -> (() -> Void)? {
  if let g = gesture as? _ChangedGesture<TapGesture>, let ended = g.ended {
    return { ended(()) }
  }
  return nil
}

/// `onTapGesture(count:perform:)`: the view, as a button.
@available(iOS 13.0, *)
struct _CeriseTap: ViewModifier, _PrimitiveModifier {
  var action: (() -> Void)?
  typealias Body = Never
  func body(content: Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    let nodes = content(ctx)
    guard let action else { return nodes }
    return [_ButtonNode(label: _single(nodes), action: action, prominent: nil)]
  }
}

// MARK: - Preferences

/// A named value produced by a view.
@available(iOS 13.0, *)
public protocol PreferenceKey {
  associatedtype Value
  static var defaultValue: Self.Value { get }
  static func reduce(value: inout Self.Value, nextValue: () -> Self.Value)
}

@available(iOS 13.0, *)
extension PreferenceKey where Value: ExpressibleByNilLiteral {
  public static var defaultValue: Value { nil }
}

@available(iOS 13.0, *)
extension View {
  nonisolated public func preference<K: PreferenceKey>(key: K.Type = K.self, value: K.Value) -> some View { self }
  nonisolated public func onPreferenceChange<K: PreferenceKey>(_ key: K.Type = K.self,
                                                              perform action: @escaping (K.Value) -> Void) -> some View
  where K.Value: Equatable { self }
  nonisolated public func transformPreference<K: PreferenceKey>(_ key: K.Type = K.self,
                                                               _ callback: @escaping (inout K.Value) -> Void) -> some View { self }
}

// MARK: - Property wrappers

/// A property wrapper type for an observable object that a parent or
/// ancestor view supplies.
@available(iOS 13.0, *)
@propertyWrapper
public struct EnvironmentObject<ObjectType: ObservableObject>: DynamicProperty {
  /// A wrapper of the underlying environment object that can create
  /// bindings to its properties.
  @dynamicMemberLookup
  public struct Wrapper {
    internal let root: ObjectType
    public subscript<Subject>(dynamicMember keyPath: ReferenceWritableKeyPath<ObjectType, Subject>) -> Binding<Subject> {
      let root = self.root
      return Binding(get: { root[keyPath: keyPath] }, set: { root[keyPath: keyPath] = $0 })
    }
  }

  internal var _values: EnvironmentValues?

  nonisolated public init() {}

  public var wrappedValue: ObjectType {
    guard let object = _values?[_object: ObjectIdentifier(ObjectType.self)] as? ObjectType else {
      fatalError("No ObservableObject of type \(ObjectType.self) found. A View.environmentObject(_:) for "
        + "\(ObjectType.self) may be missing as an ancestor of this view.")
    }
    return object
  }

  public var projectedValue: EnvironmentObject<ObjectType>.Wrapper { Wrapper(root: wrappedValue) }
  public mutating func update() {}
}

@available(iOS 13.0, *)
extension EnvironmentObject: _EnvironmentReading {
  static func _read(_ pointer: UnsafeMutableRawPointer, _ values: EnvironmentValues) {
    pointer.assumingMemoryBound(to: EnvironmentObject<ObjectType>.self).pointee._values = values
  }
}

/// Like `@ObservedObject`, an `@EnvironmentObject` updates its view when
/// the object will change. The environment is read first, so the object
/// is known here.
@available(iOS 13.0, *)
extension EnvironmentObject: _HostedProperty {
  static func _attach(_ pointer: UnsafeMutableRawPointer, kept: AnyObject?, host: _GraphHost) -> AnyObject {
    let box = (kept as? _ObservationBox) ?? _ObservationBox()
    let values = pointer.assumingMemoryBound(to: EnvironmentObject<ObjectType>.self).pointee._values
    guard let object = values?[_object: ObjectIdentifier(ObjectType.self)] as? ObjectType else {
      return box
    }
    if box.object !== object {
      box.object = object
      box.cancellable = object.objectWillChange.sink { [weak host] _ in
        MainActor.assumeIsolated { host?.invalidate() }
      }
    }
    return box
  }
}

/// A dynamic property that scales a numeric value.
@available(iOS 14.0, *)
@propertyWrapper
public struct ScaledMetric<Value: BinaryFloatingPoint>: DynamicProperty {
  internal var value: Value
  nonisolated public init(wrappedValue: Value) { self.value = wrappedValue }
  nonisolated public init(wrappedValue: Value, relativeTo textStyle: Font.TextStyle) { self.value = wrappedValue }
  public var wrappedValue: Value { value }
  public mutating func update() {}
}

// MARK: - Lists

/// A type of view that generates views from an underlying collection of
/// data.
@available(iOS 13.0, *)
public protocol DynamicViewContent: View {
  associatedtype Data: Collection
  var data: Self.Data { get }
}

@available(iOS 13.0, *)
extension ForEach: DynamicViewContent where Content: View {}

@available(iOS 13.0, *)
extension DynamicViewContent {
  /// Sets the deletion action for the dynamic view.
  public func onDelete(perform action: ((IndexSet) -> Void)?) -> some DynamicViewContent { self }
  /// Sets the move action for the dynamic view.
  public func onMove(perform action: ((IndexSet, Int) -> Void)?) -> some DynamicViewContent { self }
}
