// Containers and layout views: Spacer, Divider, ScrollView, List, Form,
// Section, the navigation and tab views, the lazy stacks and grid,
// GeometryReader and TimelineView.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui). Bodies are cerise's own:
// lists and forms are drawn as scrolling stacks, navigation and tab views
// show their root and first tab, and lazy containers build everything.

import UIKit
@_spi(Cerise) import SwiftUICore

/// The horizontal or vertical dimension in a 2D coordinate system.
@available(iOS 13.0, *)
@frozen
public enum Axis: Int8, CaseIterable, Hashable, Sendable {
  case horizontal
  case vertical

  /// A set of axes.
  @frozen
  public struct Set: OptionSet, Hashable, Sendable {
    public typealias Element = Axis.Set
    public let rawValue: Int8
    nonisolated public init(rawValue: Int8) { self.rawValue = rawValue }
    public static let horizontal = Axis.Set(rawValue: 1 << 0)
    public static let vertical = Axis.Set(rawValue: 1 << 1)
  }
}

/// Whether something is shown.
@available(iOS 15.0, *)
@frozen
public enum Visibility: Hashable, CaseIterable, Sendable {
  case automatic
  case visible
  case hidden
}

/// An edge on the vertical axis.
@available(iOS 15.0, *)
@frozen
public enum VerticalEdge: Int8, Hashable, CaseIterable, Sendable {
  case top
  case bottom

  /// A set of vertical edges.
  @frozen
  public struct Set: OptionSet, Sendable {
    public typealias Element = VerticalEdge.Set
    public let rawValue: Int8
    nonisolated public init(rawValue: Int8) { self.rawValue = rawValue }
    public static let top = VerticalEdge.Set(rawValue: 1 << 0)
    public static let bottom = VerticalEdge.Set(rawValue: 1 << 1)
    public static let all: VerticalEdge.Set = [.top, .bottom]
  }
}

/// An edge on the horizontal axis.
@available(iOS 15.0, *)
@frozen
public enum HorizontalEdge: Int8, Hashable, CaseIterable, Sendable {
  case leading
  case trailing

  /// A set of horizontal edges.
  @frozen
  public struct Set: OptionSet, Sendable {
    public typealias Element = HorizontalEdge.Set
    public let rawValue: Int8
    nonisolated public init(rawValue: Int8) { self.rawValue = rawValue }
    public static let leading = HorizontalEdge.Set(rawValue: 1 << 0)
    public static let trailing = HorizontalEdge.Set(rawValue: 1 << 1)
    public static let all: HorizontalEdge.Set = [.leading, .trailing]
  }
}

// MARK: - Spacer and Divider

/// A flexible space that expands along the major axis of its containing
/// stack, or on both axes if not in a stack.
@available(iOS 13.0, *)
@frozen
public struct Spacer: View {
  public var minLength: CGFloat?
  @inlinable nonisolated public init(minLength: CGFloat? = nil) { self.minLength = minLength }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A visual element that separates content: a line along the minor axis
/// of its stack.
@available(iOS 13.0, *)
public struct Divider: View {
  nonisolated public init() {}
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

// MARK: - Scrolling

/// A scrollable view.
@available(iOS 13.0, *)
public struct ScrollView<Content: View>: View {
  public var content: Content
  public var axes: Axis.Set
  public var showsIndicators: Bool

  nonisolated public init(_ axes: Axis.Set = .vertical, showsIndicators: Bool = true, @ViewBuilder content: () -> Content) {
    self.axes = axes
    self.showsIndicators = showsIndicators
    self.content = content()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A proxy that scrolls a ScrollViewReader's scroll views.
@available(iOS 14.0, *)
public struct ScrollViewProxy {
  internal init() {}
  /// Scrolls to the view with identifier `id` (cerise doesn't scroll).
  public func scrollTo<ID: Hashable>(_ id: ID, anchor: UnitPoint? = nil) {}
}

/// A view that gives its content a proxy for scrolling.
@available(iOS 14.0, *)
public struct ScrollViewReader<Content: View>: View {
  public var content: (ScrollViewProxy) -> Content
  nonisolated public init(@ViewBuilder content: @escaping (ScrollViewProxy) -> Content) { self.content = content }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

// MARK: - Lists and forms

/// A container that presents rows of data arranged in a single column.
@available(iOS 13.0, *)
public struct List<SelectionValue: Hashable, Content: View>: View {
  internal var content: Content

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension List where SelectionValue == Never {
  nonisolated public init(@ViewBuilder content: () -> Content) { self.content = content() }

  nonisolated public init<Data: RandomAccessCollection, RowContent: View>(
    _ data: Data, @ViewBuilder rowContent: @escaping (Data.Element) -> RowContent
  ) where Content == ForEach<Data, Data.Element.ID, RowContent>, Data.Element: Identifiable {
    self.content = ForEach(data, content: rowContent)
  }

  nonisolated public init<Data: RandomAccessCollection, ID: Hashable, RowContent: View>(
    _ data: Data, id: KeyPath<Data.Element, ID>, @ViewBuilder rowContent: @escaping (Data.Element) -> RowContent
  ) where Content == ForEach<Data, ID, RowContent> {
    self.content = ForEach(data, id: id, content: rowContent)
  }
}

@available(iOS 13.0, *)
extension List {
  nonisolated public init(selection: Binding<SelectionValue?>?, @ViewBuilder content: () -> Content) {
    self.content = content()
  }

  nonisolated public init(selection: Binding<Set<SelectionValue>>?, @ViewBuilder content: () -> Content) {
    self.content = content()
  }
}

/// A container for grouping controls used for data entry.
@available(iOS 13.0, *)
public struct Form<Content: View>: View {
  internal var content: Content
  nonisolated public init(@ViewBuilder content: () -> Content) { self.content = content() }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A container view that you can use to add hierarchy to certain
/// collection views.
@available(iOS 13.0, *)
public struct Section<Parent, Content, Footer> {
  internal var header: Parent
  internal var content: Content
  internal var footer: Footer
}

@available(iOS 13.0, *)
extension Section: View where Parent: View, Content: View, Footer: View {
  public typealias Body = Never
  public var body: Never { _unimplemented() }

  nonisolated public init(@ViewBuilder content: () -> Content, @ViewBuilder header: () -> Parent,
              @ViewBuilder footer: () -> Footer) {
    self.header = header()
    self.content = content()
    self.footer = footer()
  }

  nonisolated public init(header: Parent, footer: Footer, @ViewBuilder content: () -> Content) {
    self.header = header
    self.content = content()
    self.footer = footer
  }
}

@available(iOS 13.0, *)
extension Section where Parent == EmptyView, Content: View, Footer == EmptyView {
  nonisolated public init(@ViewBuilder content: () -> Content) {
    self.header = EmptyView()
    self.content = content()
    self.footer = EmptyView()
  }
}

@available(iOS 13.0, *)
extension Section where Parent: View, Content: View, Footer == EmptyView {
  nonisolated public init(@ViewBuilder content: () -> Content, @ViewBuilder header: () -> Parent) {
    self.header = header()
    self.content = content()
    self.footer = EmptyView()
  }

  nonisolated public init(header: Parent, @ViewBuilder content: () -> Content) {
    self.header = header
    self.content = content()
    self.footer = EmptyView()
  }
}

@available(iOS 13.0, *)
extension Section where Parent == EmptyView, Content: View, Footer: View {
  nonisolated public init(@ViewBuilder content: () -> Content, @ViewBuilder footer: () -> Footer) {
    self.header = EmptyView()
    self.content = content()
    self.footer = footer()
  }

  nonisolated public init(footer: Footer, @ViewBuilder content: () -> Content) {
    self.header = EmptyView()
    self.content = content()
    self.footer = footer
  }
}

@available(iOS 13.0, *)
extension Section where Parent == Text, Content: View, Footer == EmptyView {
  nonisolated public init(_ titleKey: LocalizedStringKey, @ViewBuilder content: () -> Content) {
    self.header = Text(titleKey)
    self.content = content()
    self.footer = EmptyView()
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, @ViewBuilder content: () -> Content) {
    self.header = Text(title)
    self.content = content()
    self.footer = EmptyView()
  }
}

// MARK: - Navigation

/// A view for presenting a stack of views (deprecated in iOS 16).
@available(iOS 13.0, *)
public struct NavigationView<Content: View>: View {
  internal var content: Content
  nonisolated public init(@ViewBuilder content: () -> Content) { self.content = content() }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A type-erased list of data representing the content of a navigation
/// stack.
@available(iOS 16.0, *)
public struct NavigationPath: Equatable {
  internal var _elements: [AnyHashable] = []
  nonisolated public init() {}
  nonisolated public init<S: Sequence>(_ elements: S) where S.Element: Hashable { _elements = elements.map(AnyHashable.init) }
  public var count: Int { _elements.count }
  public var isEmpty: Bool { _elements.isEmpty }
  public mutating func append<V: Hashable>(_ value: V) { _elements.append(AnyHashable(value)) }
  public mutating func removeLast(_ k: Int = 1) { _elements.removeLast(k) }
}

/// A view that displays a root view and lets you present more views over
/// it.
@available(iOS 16.0, *)
public struct NavigationStack<Data, Root: View>: View {
  internal var root: Root

  nonisolated public init(@ViewBuilder root: () -> Root) where Data == NavigationPath { self.root = root() }
  nonisolated public init(path: Binding<NavigationPath>, @ViewBuilder root: () -> Root) where Data == NavigationPath {
    self.root = root()
  }
  nonisolated public init(path: Binding<Data>, @ViewBuilder root: () -> Root)
  where Data: MutableCollection, Data: RandomAccessCollection, Data: RangeReplaceableCollection,
        Data.Element: Hashable {
    self.root = root()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A view that controls a navigation presentation.
@available(iOS 13.0, *)
public struct NavigationLink<Label: View, Destination: View>: View {
  internal var label: Label
  internal var destination: Destination?

  nonisolated public init(@ViewBuilder destination: () -> Destination, @ViewBuilder label: () -> Label) {
    self.label = label()
    self.destination = destination()
  }

  nonisolated public init(destination: Destination, @ViewBuilder label: () -> Label) {
    self.label = label()
    self.destination = destination
  }

  nonisolated public init(destination: Destination, isActive: Binding<Bool>, @ViewBuilder label: () -> Label) {
    self.label = label()
    self.destination = destination
  }

  nonisolated public init(isActive: Binding<Bool>, @ViewBuilder destination: () -> Destination,
              @ViewBuilder label: () -> Label) {
    self.label = label()
    self.destination = destination()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension NavigationLink where Label == Text {
  nonisolated public init(_ titleKey: LocalizedStringKey, @ViewBuilder destination: () -> Destination) {
    self.label = Text(titleKey)
    self.destination = destination()
  }

  nonisolated public init(_ titleKey: LocalizedStringKey, destination: Destination) {
    self.label = Text(titleKey)
    self.destination = destination
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, @ViewBuilder destination: () -> Destination) {
    self.label = Text(title)
    self.destination = destination()
  }
}

@available(iOS 16.0, *)
extension NavigationLink where Destination == Never {
  nonisolated public init<P: Hashable>(value: P?, @ViewBuilder label: () -> Label) {
    self.label = label()
    self.destination = nil
  }
}

/// A view that switches between child views using interactive user
/// interface elements.
@available(iOS 13.0, *)
public struct TabView<SelectionValue: Hashable, Content: View>: View {
  internal var content: Content

  nonisolated public init(selection: Binding<SelectionValue>?, @ViewBuilder content: () -> Content) {
    self.content = content()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension TabView where SelectionValue == Int {
  nonisolated public init(@ViewBuilder content: () -> Content) { self.content = content() }
}

// MARK: - Lazy stacks and grids

/// Kinds of child views that a lazy stack or grid pins to its bounds.
@available(iOS 14.0, *)
public struct PinnedScrollableViews: OptionSet, Sendable {
  public let rawValue: UInt32
  nonisolated public init(rawValue: UInt32) { self.rawValue = rawValue }
  public static let sectionHeaders = PinnedScrollableViews(rawValue: 1 << 0)
  public static let sectionFooters = PinnedScrollableViews(rawValue: 1 << 1)
}

/// A view that arranges its children in a line that grows vertically,
/// creating items only as needed.
@available(iOS 14.0, *)
public struct LazyVStack<Content: View>: View {
  internal var alignment: HorizontalAlignment
  internal var spacing: CGFloat?
  internal var content: Content

  nonisolated public init(alignment: HorizontalAlignment = .center, spacing: CGFloat? = nil,
              pinnedViews: PinnedScrollableViews = .init(), @ViewBuilder content: () -> Content) {
    self.alignment = alignment
    self.spacing = spacing
    self.content = content()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A view that arranges its children in a line that grows horizontally,
/// creating items only as needed.
@available(iOS 14.0, *)
public struct LazyHStack<Content: View>: View {
  internal var alignment: VerticalAlignment
  internal var spacing: CGFloat?
  internal var content: Content

  nonisolated public init(alignment: VerticalAlignment = .center, spacing: CGFloat? = nil,
              pinnedViews: PinnedScrollableViews = .init(), @ViewBuilder content: () -> Content) {
    self.alignment = alignment
    self.spacing = spacing
    self.content = content()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A description of a row or a column in a lazy grid.
@available(iOS 14.0, *)
public struct GridItem: Sendable {
  /// The size of a row or column.
  public enum Size: Sendable {
    case fixed(CGFloat)
    case flexible(minimum: CGFloat = 10, maximum: CGFloat = .infinity)
    case adaptive(minimum: CGFloat, maximum: CGFloat = .infinity)
  }

  public var size: GridItem.Size
  public var spacing: CGFloat?
  public var alignment: Alignment?

  nonisolated public init(_ size: GridItem.Size = .flexible(), spacing: CGFloat? = nil, alignment: Alignment? = nil) {
    self.size = size
    self.spacing = spacing
    self.alignment = alignment
  }
}

/// A container view that arranges its child views in a grid that grows
/// vertically.
@available(iOS 14.0, *)
public struct LazyVGrid<Content: View>: View {
  internal var columns: [GridItem]
  internal var spacing: CGFloat?
  internal var content: Content

  nonisolated public init(columns: [GridItem], alignment: HorizontalAlignment = .center, spacing: CGFloat? = nil,
              pinnedViews: PinnedScrollableViews = .init(), @ViewBuilder content: () -> Content) {
    self.columns = columns
    self.spacing = spacing
    self.content = content()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A container view that arranges its child views in a grid that grows
/// horizontally.
@available(iOS 14.0, *)
public struct LazyHGrid<Content: View>: View {
  internal var rows: [GridItem]
  internal var spacing: CGFloat?
  internal var content: Content

  nonisolated public init(rows: [GridItem], alignment: VerticalAlignment = .center, spacing: CGFloat? = nil,
              pinnedViews: PinnedScrollableViews = .init(), @ViewBuilder content: () -> Content) {
    self.rows = rows
    self.spacing = spacing
    self.content = content()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

// MARK: - GeometryReader and TimelineView

/// A container view that defines its content as a function of its own
/// size.
@available(iOS 13.0, *)
@frozen
public struct GeometryReader<Content: View>: View {
  public var content: (GeometryProxy) -> Content

  @inlinable nonisolated public init(@ViewBuilder content: @escaping (GeometryProxy) -> Content) {
    self.content = content
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension GeometryProxy {
  /// The safe area inset of the container view.
  public var safeAreaInsets: EdgeInsets { _safeAreaInsets }

  /// The container view's bounds rectangle, in a coordinate space.
  public func frame(in coordinateSpace: CoordinateSpace) -> CGRect { CGRect(origin: .zero, size: size) }
}

/// A resolved coordinate space.
@available(iOS 13.0, *)
public enum CoordinateSpace: Hashable, Sendable {
  case global
  case local
  case named(AnyHashable)
}

/// A frame of reference within the layout system.
@available(iOS 17.0, *)
public protocol CoordinateSpaceProtocol {
  var coordinateSpace: CoordinateSpace { get }
}

/// The global coordinate space.
@available(iOS 17.0, *)
public struct GlobalCoordinateSpace: CoordinateSpaceProtocol {
  nonisolated public init() {}
  public var coordinateSpace: CoordinateSpace { .global }
}

/// The local coordinate space.
@available(iOS 17.0, *)
public struct LocalCoordinateSpace: CoordinateSpaceProtocol {
  nonisolated public init() {}
  public var coordinateSpace: CoordinateSpace { .local }
}

@available(iOS 17.0, *)
extension CoordinateSpaceProtocol where Self == GlobalCoordinateSpace {
  public static var global: GlobalCoordinateSpace { GlobalCoordinateSpace() }
}

@available(iOS 17.0, *)
extension CoordinateSpaceProtocol where Self == LocalCoordinateSpace {
  public static var local: LocalCoordinateSpace { LocalCoordinateSpace() }
}

@available(iOS 17.0, *)
extension GeometryProxy {
  public func frame(in coordinateSpace: some CoordinateSpaceProtocol) -> CGRect {
    CGRect(origin: .zero, size: size)
  }
}

/// A type that provides a sequence of dates for a timeline view.
@available(iOS 15.0, *)
public protocol TimelineSchedule {
  /// The mode a timeline is in (normal, or low frequency on an
  /// always-on display).
  typealias Mode = _TimelineScheduleMode
  associatedtype Entries: Sequence where Entries.Element == Date
  func entries(from startDate: Date, mode: Self.Mode) -> Self.Entries
}

@available(iOS 15.0, *)
public enum _TimelineScheduleMode: Hashable, Sendable {
  case normal
  case lowFrequency
}

/// A schedule of dates at a fixed interval.
@available(iOS 15.0, *)
public struct PeriodicTimelineSchedule: TimelineSchedule, Sendable {
  internal var start: Date
  internal var interval: TimeInterval
  nonisolated public init(from startDate: Date, by interval: TimeInterval) {
    self.start = startDate
    self.interval = interval
  }
  public func entries(from startDate: Date, mode: Mode) -> [Date] { [startDate] }
}

/// A schedule that updates every minute.
@available(iOS 15.0, *)
public struct EveryMinuteTimelineSchedule: TimelineSchedule, Sendable {
  nonisolated public init() {}
  public func entries(from startDate: Date, mode: Mode) -> [Date] { [startDate] }
}

/// A schedule for animations.
@available(iOS 15.0, *)
public struct AnimationTimelineSchedule: TimelineSchedule, Sendable {
  nonisolated public init(minimumInterval: Double? = nil, paused: Bool = false) {}
  public func entries(from startDate: Date, mode: Mode) -> [Date] { [startDate] }
}

@available(iOS 15.0, *)
extension TimelineSchedule where Self == PeriodicTimelineSchedule {
  public static func periodic(from startDate: Date, by interval: TimeInterval) -> PeriodicTimelineSchedule {
    PeriodicTimelineSchedule(from: startDate, by: interval)
  }
}

@available(iOS 15.0, *)
extension TimelineSchedule where Self == EveryMinuteTimelineSchedule {
  public static var everyMinute: EveryMinuteTimelineSchedule { EveryMinuteTimelineSchedule() }
}

@available(iOS 15.0, *)
extension TimelineSchedule where Self == AnimationTimelineSchedule {
  public static var animation: AnimationTimelineSchedule { AnimationTimelineSchedule() }
  public static func animation(minimumInterval: Double? = nil, paused: Bool = false) -> AnimationTimelineSchedule {
    AnimationTimelineSchedule(minimumInterval: minimumInterval, paused: paused)
  }
}

/// A view that updates according to a schedule that you provide.
@available(iOS 15.0, *)
public struct TimelineView<Schedule: TimelineSchedule, Content> {
  /// Information passed to a timeline view's content.
  public struct Context {
    /// The date from the schedule that triggered the update.
    public let date: Date
    /// The rate at which the timeline updates.
    public let cadence: Cadence

    /// How often a timeline updates.
    public enum Cadence: Comparable, Sendable {
      case live
      case seconds
      case minutes
    }
  }

  internal var schedule: Schedule
  internal var content: (TimelineViewDefaultContext) -> Content
}

/// The context type a timeline view's content closure receives. It doesn't
/// depend on the view's own generic parameters, so `Content` can be inferred
/// from the closure.
@available(iOS 15.0, *)
public typealias TimelineViewDefaultContext = TimelineView<EveryMinuteTimelineSchedule, Never>.Context

@available(iOS 15.0, *)
extension TimelineView: View where Content: View {
  nonisolated public init(_ schedule: Schedule, @ViewBuilder content: @escaping (TimelineViewDefaultContext) -> Content) {
    self.schedule = schedule
    self.content = content
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

// MARK: - Building

/// A spacer: as long as its stack offers along the stack's axis.
@available(iOS 13.0, *)
final class _SpacerNode: _Node {
  let minLength: CGFloat
  /// The axis of the stack it is in, if any.
  var axis: _StackNode.Axis?

  init(minLength: CGFloat) { self.minLength = minLength }

  override func size(_ p: _Proposal) -> CGSize {
    switch axis {
    case .vertical: CGSize(width: 0, height: max(minLength, p.height ?? minLength))
    case .horizontal: CGSize(width: max(minLength, p.width ?? minLength), height: 0)
    case nil: CGSize(width: max(minLength, p.width ?? minLength), height: max(minLength, p.height ?? minLength))
    }
  }
}

/// A divider: a hairline across the stack it is in.
@available(iOS 13.0, *)
final class _DividerNode: _Node {
  var axis: _StackNode.Axis?
  let color: UIColor

  init(color: UIColor) { self.color = color }

  override func size(_ p: _Proposal) -> CGSize {
    let t = 1 / max(1, UIScreen.main.scale)
    return axis == .horizontal ? CGSize(width: t, height: p.height ?? 0) : CGSize(width: p.width ?? 0, height: t)
  }

  override func render(into host: _RenderTarget) {
    let v = UIView(frame: frame)
    v.backgroundColor = color
    host.view.addSubview(v)
  }
}

/// A scroll view: its content at its ideal size along the scrolling axes.
@available(iOS 13.0, *)
final class _ScrollNode: _Node {
  let child: _Node
  let axes: Axis.Set
  private var contentSize = CGSize.zero

  init(child: _Node, axes: Axis.Set) {
    self.child = child
    self.axes = axes
  }

  override var children: [_Node] { [child] }

  private func childProposal(_ p: _Proposal) -> _Proposal {
    _Proposal(width: axes.contains(.horizontal) ? nil : p.width,
              height: axes.contains(.vertical) ? nil : p.height)
  }

  override func size(_ p: _Proposal) -> CGSize {
    let s = child.size(childProposal(p))
    return CGSize(width: p.width ?? s.width, height: p.height ?? s.height)
  }

  override func place(_ rect: CGRect) {
    frame = rect
    let s = child.size(childProposal(_Proposal(width: rect.width, height: rect.height)))
    contentSize = CGSize(width: max(s.width, axes.contains(.horizontal) ? 0 : rect.width),
                         height: max(s.height, axes.contains(.vertical) ? 0 : rect.height))
    child.place(CGRect(origin: .zero, size: contentSize))
  }

  override func render(into host: _RenderTarget) {
    let scroll = UIScrollView(frame: frame)
    scroll.contentSize = contentSize
    let bounds = CGRect(origin: .zero, size: contentSize)
    child.render(into: _RenderTarget(view: scroll, bounds: bounds, safeBounds: bounds))
    host.view.addSubview(scroll)
  }
}

/// A view whose content is built once its size is known.
@available(iOS 13.0, *)
final class _DeferredNode: _Node {
  let build: (CGRect) -> _Node
  private var child: _Node?

  init(build: @escaping (CGRect) -> _Node) { self.build = build }

  override var children: [_Node] { child.map { [$0] } ?? [] }

  override func size(_ p: _Proposal) -> CGSize {
    CGSize(width: p.width ?? 10, height: p.height ?? 10)
  }

  override func place(_ rect: CGRect) {
    frame = rect
    let c = build(rect)
    child = c
    let s = c.size(_Proposal(width: rect.width, height: rect.height))
    c.place(CGRect(origin: rect.origin, size: CGSize(width: min(s.width, rect.width), height: min(s.height, rect.height))))
  }

  override func render(into host: _RenderTarget) { child?.render(into: host) }
}

@available(iOS 13.0, *)
extension Spacer: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { [_SpacerNode(minLength: minLength ?? 8)] }
}

@available(iOS 13.0, *)
extension Divider: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    [_DividerNode(color: UIColor(red: 0.24, green: 0.24, blue: 0.26, alpha: 0.29))]
  }
}

@available(iOS 13.0, *)
extension ScrollView: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    let stackAxis: _StackNode.Axis = axes == .horizontal ? .horizontal : .vertical
    let nodes = _buildNodes(content, ctx)
    let child = nodes.count == 1 ? nodes[0] : _StackNode(axis: stackAxis, alignment: 1, spacing: nil, children: nodes)
    return [_ScrollNode(child: child, axes: axes)]
  }
}

@available(iOS 14.0, *)
extension ScrollViewReader: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _buildNodes(content(ScrollViewProxy()), ctx) }
}

/// The rows of a list or form: a scrolling column.
@available(iOS 13.0, *)
@MainActor
func _listNodes<C: View>(_ content: C, _ ctx: _BuildContext) -> [_Node] {
  let rows = _buildNodes(content, ctx).map { row in
    _PaddingNode(insets: UIEdgeInsets(top: 11, left: 16, bottom: 11, right: 16), child: row) as _Node
  }
  return [_ScrollNode(child: _StackNode(axis: .vertical, alignment: 0, spacing: 0, children: rows), axes: .vertical)]
}

@available(iOS 13.0, *)
extension List: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _listNodes(content, ctx) }
}

@available(iOS 13.0, *)
extension Form: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _listNodes(content, ctx) }
}

@available(iOS 13.0, *)
extension Section: _PrimitiveView where Parent: View, Content: View, Footer: View {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    _buildNodes(header, ctx.child("header")) + _buildNodes(content, ctx.child("content"))
      + _buildNodes(footer, ctx.child("footer"))
  }
}

@available(iOS 13.0, *)
extension NavigationView: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _navigationNodes(content, ctx) }
}

@available(iOS 16.0, *)
extension NavigationStack: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _navigationNodes(root, ctx) }
}

/// A navigation view's root under its bar, with the items the root's
/// `toolbar(_:)` modifiers give the bar.
@available(iOS 13.0, *)
@MainActor
func _navigationNodes<V: View>(_ root: V, _ ctx: _BuildContext) -> [_Node] {
  var c = ctx
  let items = _ToolbarItems()
  c.toolbar = items
  let content = _single(_buildNodes(root, c))
  return [_NavigationNode(content: content, leading: items.leading, trailing: items.trailing,
                          bottomLeading: items.bottomLeading, bottomTrailing: items.bottomTrailing)]
}

@available(iOS 13.0, *)
extension NavigationLink: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _buildNodes(label, ctx.child("label")) }
}

@available(iOS 13.0, *)
extension TabView: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    // Tabs (iOS 18's Tab API) show in the floating glass tab bar.
    if #available(iOS 18.0, *), let tabs = (content as? any _TabViewContent)?._tabs(), !tabs.isEmpty {
      return [_tabBar(tabs, ctx)]
    }
    return Array(_buildNodes(content, ctx).prefix(1))
  }
}

@available(iOS 14.0, *)
extension LazyVStack: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    [_StackNode(axis: .vertical, alignment: alignment.key, spacing: spacing, children: _buildNodes(content, ctx))]
  }
}

@available(iOS 14.0, *)
extension LazyHStack: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    [_StackNode(axis: .horizontal, alignment: alignment.key, spacing: spacing, children: _buildNodes(content, ctx))]
  }
}

@available(iOS 14.0, *)
extension LazyVGrid: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    let items = _buildNodes(content, ctx)
    let n = max(1, columns.count)
    let rows = stride(from: 0, to: items.count, by: n).map { i -> _Node in
      _StackNode(axis: .horizontal, alignment: 1, spacing: columns.first?.spacing,
                 children: Array(items[i..<min(i + n, items.count)]))
    }
    return [_StackNode(axis: .vertical, alignment: 1, spacing: spacing, children: rows)]
  }
}

@available(iOS 14.0, *)
extension LazyHGrid: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    let items = _buildNodes(content, ctx)
    let n = max(1, rows.count)
    let columns = stride(from: 0, to: items.count, by: n).map { i -> _Node in
      _StackNode(axis: .vertical, alignment: 1, spacing: rows.first?.spacing,
                 children: Array(items[i..<min(i + n, items.count)]))
    }
    return [_StackNode(axis: .horizontal, alignment: 1, spacing: spacing, children: columns)]
  }
}

@available(iOS 13.0, *)
extension GeometryReader: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    let content = self.content
    return [_DeferredNode { rect in
      MainActor.assumeIsolated {
        let proxy = GeometryProxy(_size: rect.size, _safeAreaInsets: _SafeArea.insets(of: rect))
        return _single(_buildNodes(content(proxy), ctx))
      }
    }]
  }
}

@available(iOS 15.0, *)
extension TimelineView: _PrimitiveView where Content: View {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    _buildNodes(content(TimelineViewDefaultContext(date: Date(), cadence: .live)), ctx)
  }
}
