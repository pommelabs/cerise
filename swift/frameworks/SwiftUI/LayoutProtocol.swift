// Custom layouts (the Layout protocol, its subviews and AnyLayout), the
// standard stacks as layouts, and Animatable with its vector arithmetic.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui/layout,
// .../animatable, .../vectorarithmetic). Expo UI's universal Row, Column
// and Host are custom layouts. A layout used as a view stores its content;
// cerise doesn't run custom layouts yet.

import Foundation
import UIKit

// MARK: - Animatable

/// A type with values that support addition and subtraction, and scaling.
@available(iOS 13.0, *)
public protocol VectorArithmetic: AdditiveArithmetic {
  mutating func scale(by rhs: Double)
  var magnitudeSquared: Double { get }
}

@available(iOS 13.0, *)
extension VectorArithmetic {
  public func scaled(by rhs: Double) -> Self {
    var copy = self
    copy.scale(by: rhs)
    return copy
  }
}

@available(iOS 13.0, *)
extension Double: VectorArithmetic {
  public mutating func scale(by rhs: Double) { self *= rhs }
  public var magnitudeSquared: Double { self * self }
}

@available(iOS 13.0, *)
extension Float: VectorArithmetic {
  public mutating func scale(by rhs: Double) { self *= Float(rhs) }
  public var magnitudeSquared: Double { Double(self * self) }
}

@available(iOS 13.0, *)
extension CGFloat: VectorArithmetic {
  public mutating func scale(by rhs: Double) { self *= CGFloat(rhs) }
  public var magnitudeSquared: Double { Double(self * self) }
}

/// An empty type for animatable data.
@available(iOS 13.0, *)
public struct EmptyAnimatableData: VectorArithmetic {
  public init() {}
  public static var zero: EmptyAnimatableData { EmptyAnimatableData() }
  public static func + (lhs: EmptyAnimatableData, rhs: EmptyAnimatableData) -> EmptyAnimatableData { lhs }
  public static func - (lhs: EmptyAnimatableData, rhs: EmptyAnimatableData) -> EmptyAnimatableData { lhs }
  public mutating func scale(by rhs: Double) {}
  public var magnitudeSquared: Double { 0 }
}

/// A pair of animatable values, which is itself animatable.
@available(iOS 13.0, *)
public struct AnimatablePair<First: VectorArithmetic, Second: VectorArithmetic>: VectorArithmetic {
  public var first: First
  public var second: Second
  public init(_ first: First, _ second: Second) {
    self.first = first
    self.second = second
  }
  public static var zero: AnimatablePair { AnimatablePair(.zero, .zero) }
  public static func + (lhs: AnimatablePair, rhs: AnimatablePair) -> AnimatablePair {
    AnimatablePair(lhs.first + rhs.first, lhs.second + rhs.second)
  }
  public static func - (lhs: AnimatablePair, rhs: AnimatablePair) -> AnimatablePair {
    AnimatablePair(lhs.first - rhs.first, lhs.second - rhs.second)
  }
  public mutating func scale(by rhs: Double) {
    first.scale(by: rhs)
    second.scale(by: rhs)
  }
  public var magnitudeSquared: Double { first.magnitudeSquared + second.magnitudeSquared }
}

/// A type that describes how to animate a property of a view.
@available(iOS 13.0, *)
public protocol Animatable {
  associatedtype AnimatableData: VectorArithmetic
  var animatableData: AnimatableData { get set }
}

@available(iOS 13.0, *)
extension Animatable where AnimatableData == EmptyAnimatableData {
  public var animatableData: EmptyAnimatableData {
    get { EmptyAnimatableData() }
    set {}
  }
}

@available(iOS 13.0, *)
extension Animatable where Self: VectorArithmetic {
  public var animatableData: Self {
    get { self }
    set { self = newValue }
  }
}

@available(iOS 13.0, *)
extension CGPoint: Animatable {
  public var animatableData: AnimatablePair<CGFloat, CGFloat> {
    get { AnimatablePair(x, y) }
    set { (x, y) = (newValue.first, newValue.second) }
  }
}

@available(iOS 13.0, *)
extension CGSize: Animatable {
  public var animatableData: AnimatablePair<CGFloat, CGFloat> {
    get { AnimatablePair(width, height) }
    set { (width, height) = (newValue.first, newValue.second) }
  }
}

@available(iOS 13.0, *)
extension CGRect: Animatable {
  public var animatableData: AnimatablePair<CGPoint.AnimatableData, CGSize.AnimatableData> {
    get { AnimatablePair(origin.animatableData, size.animatableData) }
    set { (origin.animatableData, size.animatableData) = (newValue.first, newValue.second) }
  }
}

// MARK: - Proposals

@available(iOS 16.0, *)
extension ProposedViewSize: Hashable {
  public func hash(into hasher: inout Hasher) {
    hasher.combine(width)
    hasher.combine(height)
  }

  /// This proposal, with unspecified dimensions replaced by `size`'s.
  public func replacingUnspecifiedDimensions(by size: CGSize = CGSize(width: 10, height: 10)) -> CGSize {
    CGSize(width: width ?? size.width, height: height ?? size.height)
  }
}

// MARK: - Layout

/// Layout-specific properties of a layout container.
@available(iOS 16.0, *)
public struct LayoutProperties: Sendable {
  public init() {}
  /// The orientation of the containing stack-like container.
  public var stackOrientation: Axis? = nil
}

/// A collection of the spacing preferences of a view.
@available(iOS 16.0, *)
public struct ViewSpacing: Sendable {
  internal var _top: CGFloat = 8
  internal var _leading: CGFloat = 8
  internal var _bottom: CGFloat = 8
  internal var _trailing: CGFloat = 8

  public init() {}
  public static let zero: ViewSpacing = {
    var s = ViewSpacing()
    (s._top, s._leading, s._bottom, s._trailing) = (0, 0, 0, 0)
    return s
  }()

  public mutating func formUnion(_ other: ViewSpacing, edges: Edge.Set = .all) {
    if edges.contains(.top) { _top = max(_top, other._top) }
    if edges.contains(.leading) { _leading = max(_leading, other._leading) }
    if edges.contains(.bottom) { _bottom = max(_bottom, other._bottom) }
    if edges.contains(.trailing) { _trailing = max(_trailing, other._trailing) }
  }

  public func union(_ other: ViewSpacing, edges: Edge.Set = .all) -> ViewSpacing {
    var copy = self
    copy.formUnion(other, edges: edges)
    return copy
  }

  public func distance(to next: ViewSpacing, along axis: Axis) -> CGFloat {
    axis == .horizontal ? max(_trailing, next._leading) : max(_bottom, next._top)
  }
}

/// A key for accessing a layout value of a layout container's subviews.
@available(iOS 16.0, *)
public protocol LayoutValueKey {
  associatedtype Value
  static var defaultValue: Value { get }
}

/// A proxy that represents one subview of a layout.
@available(iOS 16.0, *)
public struct LayoutSubview: Equatable {
  internal let _id: Int
  internal var _values: [ObjectIdentifier: Any] = [:]
  internal var _measure: (ProposedViewSize) -> CGSize = { $0.replacingUnspecifiedDimensions() }
  internal var _place: (CGPoint, UnitPoint, ProposedViewSize) -> Void = { _, _, _ in }

  public static func == (lhs: LayoutSubview, rhs: LayoutSubview) -> Bool { lhs._id == rhs._id }

  public subscript<K: LayoutValueKey>(key: K.Type) -> K.Value {
    (_values[ObjectIdentifier(key)] as? K.Value) ?? K.defaultValue
  }

  public var priority: Double { 0 }
  public var spacing: ViewSpacing { ViewSpacing() }

  public func sizeThatFits(_ proposal: ProposedViewSize) -> CGSize { _measure(proposal) }

  public func dimensions(in proposal: ProposedViewSize) -> ViewDimensions {
    ViewDimensions(_size: _measure(proposal))
  }

  public func place(at position: CGPoint, anchor: UnitPoint = .topLeading, proposal: ProposedViewSize) {
    _place(position, anchor, proposal)
  }

  @available(iOS 18.0, *)
  public var containerValues: ContainerValues { ContainerValues() }
}

/// An opaque collection of the container values of a view.
@available(iOS 18.0, *)
public struct ContainerValues {
  internal init() {}
}

/// A collection of proxy values that represent the subviews of a layout
/// view.
@available(iOS 16.0, *)
public struct LayoutSubviews: Equatable, RandomAccessCollection, Sendable {
  public typealias SubSequence = LayoutSubviews
  public typealias Element = LayoutSubview
  public typealias Index = Int

  internal var _subviews: [LayoutSubview]
  internal var _range: Range<Int>

  internal init(_ subviews: [LayoutSubview]) {
    _subviews = subviews
    _range = subviews.indices
  }

  public var layoutDirection: LayoutDirection { .leftToRight }
  public var startIndex: Int { _range.lowerBound }
  public var endIndex: Int { _range.upperBound }
  public subscript(index: Int) -> LayoutSubview { _subviews[index] }
  public subscript(bounds: Range<Int>) -> LayoutSubviews {
    var copy = self
    copy._range = bounds
    return copy
  }
  public subscript<S: Sequence>(indices: S) -> [LayoutSubview] where S.Element == Int {
    indices.map { _subviews[$0] }
  }

  public static func == (lhs: LayoutSubviews, rhs: LayoutSubviews) -> Bool {
    Array(lhs) == Array(rhs)
  }
}

@available(iOS 16.0, *)
extension LayoutSubviews: @unchecked Sendable {}

/// A type that defines the geometry of a collection of views.
@available(iOS 16.0, *)
public protocol Layout: Animatable {
  static var layoutProperties: LayoutProperties { get }
  associatedtype Cache = Void
  typealias Subviews = LayoutSubviews

  func makeCache(subviews: Subviews) -> Cache
  func updateCache(_ cache: inout Cache, subviews: Subviews)
  func spacing(subviews: Subviews, cache: inout Cache) -> ViewSpacing
  func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout Cache) -> CGSize
  func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout Cache)
  func explicitAlignment(
    of guide: HorizontalAlignment, in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews,
    cache: inout Cache
  ) -> CGFloat?
  func explicitAlignment(
    of guide: VerticalAlignment, in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews,
    cache: inout Cache
  ) -> CGFloat?
}

@available(iOS 16.0, *)
extension Layout {
  public static var layoutProperties: LayoutProperties { LayoutProperties() }

  public func updateCache(_ cache: inout Cache, subviews: Subviews) {
    cache = makeCache(subviews: subviews)
  }

  public func spacing(subviews: Subviews, cache: inout Cache) -> ViewSpacing { ViewSpacing() }

  public func explicitAlignment(
    of guide: HorizontalAlignment, in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews,
    cache: inout Cache
  ) -> CGFloat? { nil }

  public func explicitAlignment(
    of guide: VerticalAlignment, in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews,
    cache: inout Cache
  ) -> CGFloat? { nil }

  /// Combines the views in `content` into a single view, laid out by this
  /// layout.
  public func callAsFunction<V: View>(@ViewBuilder _ content: () -> V) -> some View {
    _LayoutRoot(layout: AnyLayout(self), content: content())
  }
}

@available(iOS 16.0, *)
extension Layout where Cache == () {
  public func makeCache(subviews: Subviews) -> Cache { () }
}

/// A view laid out by a custom layout (cerise's own).
@available(iOS 16.0, *)
public struct _LayoutRoot<Content: View>: View {
  internal var layout: AnyLayout
  internal var content: Content
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A type-erased instance of the layout protocol.
@available(iOS 16.0, *)
public struct AnyLayout: Layout {
  internal var _layout: Any

  public init<L: Layout>(_ layout: L) { _layout = layout }

  public struct Cache {
    internal var _value: Any?
  }

  public func makeCache(subviews: Subviews) -> Cache { Cache() }
  public func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout Cache) -> CGSize {
    proposal.replacingUnspecifiedDimensions()
  }
  public func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout Cache) {}

  public typealias AnimatableData = EmptyAnimatableData
}

/// A horizontal container that you can use in conditional layouts.
@available(iOS 16.0, *)
public struct HStackLayout: Layout {
  public var alignment: VerticalAlignment
  public var spacing: CGFloat?
  public init(alignment: VerticalAlignment = .center, spacing: CGFloat? = nil) {
    self.alignment = alignment
    self.spacing = spacing
  }
  public static var layoutProperties: LayoutProperties {
    var p = LayoutProperties()
    p.stackOrientation = .horizontal
    return p
  }
  public func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
    let sizes = subviews.map { $0.sizeThatFits(.unspecified) }
    let gaps = CGFloat(max(0, sizes.count - 1)) * (spacing ?? 8)
    return CGSize(width: sizes.reduce(0) { $0 + $1.width } + gaps, height: sizes.map(\.height).max() ?? 0)
  }
  public func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
    var x = bounds.minX
    for s in subviews {
      let size = s.sizeThatFits(.unspecified)
      s.place(at: CGPoint(x: x, y: bounds.midY), anchor: .leading, proposal: ProposedViewSize(size))
      x += size.width + (spacing ?? 8)
    }
  }
}

/// A vertical container that you can use in conditional layouts.
@available(iOS 16.0, *)
public struct VStackLayout: Layout {
  public var alignment: HorizontalAlignment
  public var spacing: CGFloat?
  public init(alignment: HorizontalAlignment = .center, spacing: CGFloat? = nil) {
    self.alignment = alignment
    self.spacing = spacing
  }
  public static var layoutProperties: LayoutProperties {
    var p = LayoutProperties()
    p.stackOrientation = .vertical
    return p
  }
  public func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
    let sizes = subviews.map { $0.sizeThatFits(.unspecified) }
    let gaps = CGFloat(max(0, sizes.count - 1)) * (spacing ?? 8)
    return CGSize(width: sizes.map(\.width).max() ?? 0, height: sizes.reduce(0) { $0 + $1.height } + gaps)
  }
  public func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
    var y = bounds.minY
    for s in subviews {
      let size = s.sizeThatFits(.unspecified)
      s.place(at: CGPoint(x: bounds.midX, y: y), anchor: .top, proposal: ProposedViewSize(size))
      y += size.height + (spacing ?? 8)
    }
  }
}

/// An overlaying container that you can use in conditional layouts.
@available(iOS 16.0, *)
public struct ZStackLayout: Layout {
  public var alignment: Alignment
  public init(alignment: Alignment = .center) { self.alignment = alignment }
  public func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
    let sizes = subviews.map { $0.sizeThatFits(proposal) }
    return CGSize(width: sizes.map(\.width).max() ?? 0, height: sizes.map(\.height).max() ?? 0)
  }
  public func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
    for s in subviews {
      s.place(at: CGPoint(x: bounds.midX, y: bounds.midY), anchor: .center, proposal: ProposedViewSize(bounds.size))
    }
  }
}

@available(iOS 16.0, *)
extension View {
  /// Associates a value with a custom layout property.
  nonisolated public func layoutValue<K: LayoutValueKey>(key: K.Type, value: K.Value) -> some View { self }
}
