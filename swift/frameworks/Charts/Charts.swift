// Swift Charts: declarative charts built from marks.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/charts: Chart, ChartContent,
// ChartContentBuilder, PlottableValue, Plottable, the marks (AreaMark,
// BarMark, LineMark, PointMark, RectangleMark, RuleMark, SectorMark),
// MarkDimension, BasicChartSymbolShape, and the chart content and view
// modifiers). Bodies are cerise's own. Marks record what they plot, but a
// Chart doesn't draw them yet: it lays out as an empty, flexible view.

import Foundation
import SwiftUI
@_spi(Cerise) import SwiftUICore

// MARK: - Plotting values

/// A type that can serve as data for a chart's axes.
@available(iOS 16.0, *)
public protocol Plottable {
  associatedtype PrimitivePlottable: Plottable = Self
  var primitivePlottable: PrimitivePlottable { get }
  init?(primitivePlottable: PrimitivePlottable)
}

@available(iOS 16.0, *)
extension Plottable where PrimitivePlottable == Self {
  public var primitivePlottable: Self { self }
  public init?(primitivePlottable: Self) { self = primitivePlottable }
}

@available(iOS 16.0, *) extension String: Plottable {}
@available(iOS 16.0, *) extension Double: Plottable {}
@available(iOS 16.0, *) extension Float: Plottable {}
@available(iOS 16.0, *) extension CGFloat: Plottable {}
@available(iOS 16.0, *) extension Int: Plottable {}
@available(iOS 16.0, *) extension Int8: Plottable {}
@available(iOS 16.0, *) extension Int16: Plottable {}
@available(iOS 16.0, *) extension Int32: Plottable {}
@available(iOS 16.0, *) extension Int64: Plottable {}
@available(iOS 16.0, *) extension UInt: Plottable {}
@available(iOS 16.0, *) extension UInt8: Plottable {}
@available(iOS 16.0, *) extension UInt16: Plottable {}
@available(iOS 16.0, *) extension UInt32: Plottable {}
@available(iOS 16.0, *) extension UInt64: Plottable {}
@available(iOS 16.0, *) extension Date: Plottable {}

/// A value plotted along one of a chart's dimensions, with a label.
@available(iOS 16.0, *)
public struct PlottableValue<Value: Plottable> {
  let label: Text
  let value: Value

  public static func value(_ label: Text, _ value: Value) -> PlottableValue<Value> {
    PlottableValue(label: label, value: value)
  }

  public static func value<S: StringProtocol>(_ label: S, _ value: Value) -> PlottableValue<Value> {
    PlottableValue(label: Text(String(label)), value: value)
  }

  public static func value(_ label: LocalizedStringKey, _ value: Value) -> PlottableValue<Value> {
    PlottableValue(label: Text(label), value: value)
  }
}

@available(iOS 16.0, *)
extension PlottableValue where Value == Date {
  public static func value(
    _ label: LocalizedStringKey, _ value: Date, unit: Calendar.Component, calendar: Calendar = .current
  ) -> PlottableValue<Date> {
    PlottableValue(label: Text(label), value: value)
  }

  public static func value<S: StringProtocol>(
    _ label: S, _ value: Date, unit: Calendar.Component, calendar: Calendar = .current
  ) -> PlottableValue<Date> {
    PlottableValue(label: Text(String(label)), value: value)
  }
}

// MARK: - Chart content

/// A type that represents the content you draw on a chart.
@available(iOS 16.0, *)
public protocol ChartContent {
  associatedtype Body: ChartContent
  @ChartContentBuilder var body: Body { get }
}

@available(iOS 16.0, *)
extension Never: ChartContent {
  public typealias Body = Never
  public var body: Never { fatalError("Never has no body") }
}

@available(iOS 16.0, *)
extension Optional: ChartContent where Wrapped: ChartContent {
  public var body: Never { fatalError("primitive chart content has no body") }
}

/// Content made of several pieces of chart content.
@available(iOS 16.0, *)
public struct TupleChartContent<Value>: ChartContent {
  public var value: Value
  public init(_ value: Value) { self.value = value }
  public var body: Never { fatalError("primitive chart content has no body") }
}

/// Content that is one of two kinds, chosen by a condition.
@available(iOS 16.0, *)
public struct BuilderConditional<TrueContent: ChartContent, FalseContent: ChartContent>: ChartContent {
  enum Storage {
    case trueContent(TrueContent)
    case falseContent(FalseContent)
  }
  let storage: Storage
  public var body: Never { fatalError("primitive chart content has no body") }
}

/// Chart content with no marks.
@available(iOS 16.0, *)
public struct BuilderEmpty: ChartContent {
  public init() {}
  public var body: Never { fatalError("primitive chart content has no body") }
}

/// A type-erased piece of chart content.
@available(iOS 16.0, *)
public struct AnyChartContent: ChartContent {
  let base: Any
  public init<C: ChartContent>(_ content: C) { base = content }
  public init<C: ChartContent>(erasing content: C) { base = content }
  public var body: Never { fatalError("primitive chart content has no body") }
}

/// Builds chart content from closures.
@available(iOS 16.0, *)
@resultBuilder
public struct ChartContentBuilder {
  public static func buildExpression<C: ChartContent>(_ content: C) -> C { content }
  public static func buildBlock() -> BuilderEmpty { BuilderEmpty() }
  public static func buildBlock<C: ChartContent>(_ content: C) -> C { content }
  public static func buildBlock<each C: ChartContent>(
    _ content: repeat each C
  ) -> TupleChartContent<(repeat each C)> {
    TupleChartContent((repeat each content))
  }
  public static func buildIf<C: ChartContent>(_ content: C?) -> C? { content }
  public static func buildOptional<C: ChartContent>(_ content: C?) -> C? { content }
  public static func buildEither<T: ChartContent, F: ChartContent>(
    first: T
  ) -> BuilderConditional<T, F> {
    BuilderConditional(storage: .trueContent(first))
  }
  public static func buildEither<T: ChartContent, F: ChartContent>(
    second: F
  ) -> BuilderConditional<T, F> {
    BuilderConditional(storage: .falseContent(second))
  }
  public static func buildLimitedAvailability<C: ChartContent>(_ content: C) -> AnyChartContent {
    AnyChartContent(content)
  }
}

@available(iOS 16.0, *)
extension ForEach: ChartContent where Content: ChartContent {
  public var body: Never { fatalError("primitive chart content has no body") }

  public init(
    _ data: Data, @ChartContentBuilder content: @escaping (Data.Element) -> Content
  ) where ID == Data.Element.ID, Data.Element: Identifiable {
    self.init(_data: data, content: content)
  }

  public init(
    _ data: Data, id: KeyPath<Data.Element, ID>,
    @ChartContentBuilder content: @escaping (Data.Element) -> Content
  ) {
    self.init(_data: data, content: content)
  }
}

// MARK: - Marks

/// How wide a mark is along a dimension.
@available(iOS 16.0, *)
public struct MarkDimension: ExpressibleByFloatLiteral, ExpressibleByIntegerLiteral, Sendable {
  enum Kind: Sendable {
    case automatic
    case fixed(CGFloat)
    case ratio(CGFloat)
    case inset(CGFloat)
  }
  let kind: Kind

  public static var automatic: MarkDimension { MarkDimension(kind: .automatic) }
  public static func fixed(_ value: CGFloat) -> MarkDimension { MarkDimension(kind: .fixed(value)) }
  public static func ratio(_ value: CGFloat) -> MarkDimension { MarkDimension(kind: .ratio(value)) }
  public static func inset(_ value: CGFloat) -> MarkDimension { MarkDimension(kind: .inset(value)) }

  init(kind: Kind) { self.kind = kind }
  public init(floatLiteral value: Double) { kind = .fixed(CGFloat(value)) }
  public init(integerLiteral value: Int) { kind = .fixed(CGFloat(value)) }
}

/// How a line or area connects its points.
@available(iOS 16.0, *)
public struct InterpolationMethod: Sendable {
  let name: String
  public static let linear = InterpolationMethod(name: "linear")
  public static let monotone = InterpolationMethod(name: "monotone")
  public static let catmullRom = InterpolationMethod(name: "catmullRom")
  public static let cardinal = InterpolationMethod(name: "cardinal")
  public static let stepStart = InterpolationMethod(name: "stepStart")
  public static let stepCenter = InterpolationMethod(name: "stepCenter")
  public static let stepEnd = InterpolationMethod(name: "stepEnd")
}

/// A value a mark plots, kept for drawing (cerise's own).
@available(iOS 16.0, *)
struct _PlottedValue {
  let label: Text
  let value: Any
  init<V: Plottable>(_ p: PlottableValue<V>) {
    label = p.label
    value = p.value
  }
}

/// The plotted values of a mark (cerise's own).
@available(iOS 16.0, *)
struct _MarkValues {
  var x: _PlottedValue?
  var y: _PlottedValue?
  var x2: _PlottedValue?
  var y2: _PlottedValue?
  var angle: _PlottedValue?
}

/// Declares a mark type: chart content with no body of its own.
@available(iOS 16.0, *)
public struct AreaMark: ChartContent {
  var values = _MarkValues()
  public init<X: Plottable, Y: Plottable>(
    x: PlottableValue<X>, y: PlottableValue<Y>, stacking: MarkStackingMethod = .standard
  ) {
    values.x = _PlottedValue(x)
    values.y = _PlottedValue(y)
  }
  public init<X: Plottable, Y: Plottable>(
    x: PlottableValue<X>, yStart: PlottableValue<Y>, yEnd: PlottableValue<Y>
  ) {
    values.x = _PlottedValue(x)
    values.y = _PlottedValue(yStart)
    values.y2 = _PlottedValue(yEnd)
  }
  public var body: Never { fatalError("primitive chart content has no body") }
}

/// How marks at the same position stack.
@available(iOS 16.0, *)
public struct MarkStackingMethod: Equatable, Sendable {
  let name: String
  public static let standard = MarkStackingMethod(name: "standard")
  public static let normalized = MarkStackingMethod(name: "normalized")
  public static let center = MarkStackingMethod(name: "center")
  public static let unstacked = MarkStackingMethod(name: "unstacked")
}

@available(iOS 16.0, *)
public struct BarMark: ChartContent {
  var values = _MarkValues()
  var width: MarkDimension = .automatic
  var height: MarkDimension = .automatic
  public init<X: Plottable, Y: Plottable>(
    x: PlottableValue<X>, y: PlottableValue<Y>, width: MarkDimension = .automatic,
    height: MarkDimension = .automatic, stacking: MarkStackingMethod = .standard
  ) {
    values.x = _PlottedValue(x)
    values.y = _PlottedValue(y)
    self.width = width
    self.height = height
  }
  public init<X: Plottable, Y: Plottable>(
    xStart: PlottableValue<X>, xEnd: PlottableValue<X>, y: PlottableValue<Y>,
    height: MarkDimension = .automatic
  ) {
    values.x = _PlottedValue(xStart)
    values.x2 = _PlottedValue(xEnd)
    values.y = _PlottedValue(y)
    self.height = height
  }
  public init<X: Plottable, Y: Plottable>(
    x: PlottableValue<X>, yStart: PlottableValue<Y>, yEnd: PlottableValue<Y>,
    width: MarkDimension = .automatic
  ) {
    values.x = _PlottedValue(x)
    values.y = _PlottedValue(yStart)
    values.y2 = _PlottedValue(yEnd)
    self.width = width
  }
  public var body: Never { fatalError("primitive chart content has no body") }
}

@available(iOS 16.0, *)
public struct LineMark: ChartContent {
  var values = _MarkValues()
  public init<X: Plottable, Y: Plottable>(x: PlottableValue<X>, y: PlottableValue<Y>) {
    values.x = _PlottedValue(x)
    values.y = _PlottedValue(y)
  }
  public init<X: Plottable, Y: Plottable, S: Plottable>(
    x: PlottableValue<X>, y: PlottableValue<Y>, series: PlottableValue<S>
  ) {
    values.x = _PlottedValue(x)
    values.y = _PlottedValue(y)
  }
  public var body: Never { fatalError("primitive chart content has no body") }
}

@available(iOS 16.0, *)
public struct PointMark: ChartContent {
  var values = _MarkValues()
  public init<X: Plottable, Y: Plottable>(x: PlottableValue<X>, y: PlottableValue<Y>) {
    values.x = _PlottedValue(x)
    values.y = _PlottedValue(y)
  }
  public init<X: Plottable>(x: PlottableValue<X>) { values.x = _PlottedValue(x) }
  public init<Y: Plottable>(y: PlottableValue<Y>) { values.y = _PlottedValue(y) }
  public var body: Never { fatalError("primitive chart content has no body") }
}

@available(iOS 16.0, *)
public struct RectangleMark: ChartContent {
  var values = _MarkValues()
  var width: MarkDimension = .automatic
  var height: MarkDimension = .automatic
  public init<X: Plottable, Y: Plottable>(
    x: PlottableValue<X>, y: PlottableValue<Y>, width: MarkDimension = .automatic,
    height: MarkDimension = .automatic
  ) {
    values.x = _PlottedValue(x)
    values.y = _PlottedValue(y)
    self.width = width
    self.height = height
  }
  public init<X: Plottable, Y: Plottable>(
    xStart: PlottableValue<X>, xEnd: PlottableValue<X>, yStart: PlottableValue<Y>,
    yEnd: PlottableValue<Y>
  ) {
    values.x = _PlottedValue(xStart)
    values.x2 = _PlottedValue(xEnd)
    values.y = _PlottedValue(yStart)
    values.y2 = _PlottedValue(yEnd)
  }
  public var body: Never { fatalError("primitive chart content has no body") }
}

@available(iOS 16.0, *)
public struct RuleMark: ChartContent {
  var values = _MarkValues()
  public init<X: Plottable>(x: PlottableValue<X>) { values.x = _PlottedValue(x) }
  public init<Y: Plottable>(y: PlottableValue<Y>) { values.y = _PlottedValue(y) }
  public init<X: Plottable, Y: Plottable>(
    x: PlottableValue<X>, yStart: PlottableValue<Y>, yEnd: PlottableValue<Y>
  ) {
    values.x = _PlottedValue(x)
    values.y = _PlottedValue(yStart)
    values.y2 = _PlottedValue(yEnd)
  }
  public init<X: Plottable, Y: Plottable>(
    xStart: PlottableValue<X>, xEnd: PlottableValue<X>, y: PlottableValue<Y>
  ) {
    values.x = _PlottedValue(xStart)
    values.x2 = _PlottedValue(xEnd)
    values.y = _PlottedValue(y)
  }
  public var body: Never { fatalError("primitive chart content has no body") }
}

/// A slice of a pie or donut chart.
@available(iOS 17.0, *)
public struct SectorMark: ChartContent {
  var values = _MarkValues()
  public init<V: Plottable>(
    angle: PlottableValue<V>, innerRadius: MarkDimension = .automatic,
    outerRadius: MarkDimension = .automatic, angularInset: CGFloat? = nil
  ) {
    values.angle = _PlottedValue(angle)
  }
  public var body: Never { fatalError("primitive chart content has no body") }
}

// MARK: - Chart content modifiers

/// Chart content with a modifier applied (cerise's own wrapper; Apple's
/// modifiers return `some ChartContent`).
@available(iOS 16.0, *)
public struct _ModifiedChartContent<Content: ChartContent>: ChartContent {
  let content: Content
  let modifier: String
  public var body: Never { fatalError("primitive chart content has no body") }
}

/// The shapes a point can be drawn as.
@available(iOS 16.0, *)
public struct BasicChartSymbolShape: ChartSymbolShape {
  let name: String
  public static var circle: BasicChartSymbolShape { BasicChartSymbolShape(name: "circle") }
  public static var square: BasicChartSymbolShape { BasicChartSymbolShape(name: "square") }
  public static var triangle: BasicChartSymbolShape { BasicChartSymbolShape(name: "triangle") }
  public static var diamond: BasicChartSymbolShape { BasicChartSymbolShape(name: "diamond") }
  public static var pentagon: BasicChartSymbolShape { BasicChartSymbolShape(name: "pentagon") }
  public static var plus: BasicChartSymbolShape { BasicChartSymbolShape(name: "plus") }
  public static var cross: BasicChartSymbolShape { BasicChartSymbolShape(name: "cross") }
  public static var asterisk: BasicChartSymbolShape { BasicChartSymbolShape(name: "asterisk") }
  public var perceptualUnitRect: CGRect { CGRect(x: 0, y: 0, width: 1, height: 1) }
  public func path(in rect: CGRect) -> Path { Path(rect) }
  public typealias Body = Never
  public var body: Never { fatalError("cerise: a chart symbol shape has no body") }
}

/// A shape a chart can draw at each point.
@available(iOS 16.0, *)
public protocol ChartSymbolShape: Shape {
  var perceptualUnitRect: CGRect { get }
}

@available(iOS 16.0, *)
extension ChartContent {
  public func foregroundStyle<S: ShapeStyle>(_ style: S) -> some ChartContent {
    _ModifiedChartContent(content: self, modifier: "foregroundStyle")
  }
  public func foregroundStyle<D: Plottable>(by value: PlottableValue<D>) -> some ChartContent {
    _ModifiedChartContent(content: self, modifier: "foregroundStyleBy")
  }
  public func opacity(_ value: Double) -> some ChartContent {
    _ModifiedChartContent(content: self, modifier: "opacity")
  }
  public func cornerRadius(_ radius: CGFloat, style: RoundedCornerStyle = .continuous) -> some ChartContent {
    _ModifiedChartContent(content: self, modifier: "cornerRadius")
  }
  public func lineStyle(_ style: StrokeStyle) -> some ChartContent {
    _ModifiedChartContent(content: self, modifier: "lineStyle")
  }
  public func interpolationMethod(_ method: InterpolationMethod) -> some ChartContent {
    _ModifiedChartContent(content: self, modifier: "interpolationMethod")
  }
  public func symbol<S: ChartSymbolShape>(_ symbol: S) -> some ChartContent {
    _ModifiedChartContent(content: self, modifier: "symbol")
  }
  public func symbol<D: Plottable>(by value: PlottableValue<D>) -> some ChartContent {
    _ModifiedChartContent(content: self, modifier: "symbolBy")
  }
  public func symbolSize(_ size: CGFloat) -> some ChartContent {
    _ModifiedChartContent(content: self, modifier: "symbolSize")
  }
  public func symbolSize(_ size: CGSize) -> some ChartContent {
    _ModifiedChartContent(content: self, modifier: "symbolSize")
  }
  public func position<P: Plottable>(by value: PlottableValue<P>) -> some ChartContent {
    _ModifiedChartContent(content: self, modifier: "positionBy")
  }
  public func annotation<C: View>(
    position: AnnotationPosition = .automatic, alignment: Alignment = .center, spacing: CGFloat? = nil,
    @ViewBuilder content: () -> C
  ) -> some ChartContent {
    _ModifiedChartContent(content: self, modifier: "annotation")
  }
  public func accessibilityLabel(_ label: Text) -> some ChartContent {
    _ModifiedChartContent(content: self, modifier: "accessibilityLabel")
  }
  public func accessibilityValue(_ value: Text) -> some ChartContent {
    _ModifiedChartContent(content: self, modifier: "accessibilityValue")
  }
}

/// Where an annotation or legend sits relative to what it labels.
@available(iOS 16.0, *)
public struct AnnotationPosition: Sendable {
  let name: String
  public static let automatic = AnnotationPosition(name: "automatic")
  public static let overlay = AnnotationPosition(name: "overlay")
  public static let top = AnnotationPosition(name: "top")
  public static let bottom = AnnotationPosition(name: "bottom")
  public static let leading = AnnotationPosition(name: "leading")
  public static let trailing = AnnotationPosition(name: "trailing")
  public static let topLeading = AnnotationPosition(name: "topLeading")
  public static let topTrailing = AnnotationPosition(name: "topTrailing")
  public static let bottomLeading = AnnotationPosition(name: "bottomLeading")
  public static let bottomTrailing = AnnotationPosition(name: "bottomTrailing")
}

// MARK: - Chart

/// A SwiftUI view that displays a chart.
@available(iOS 16.0, *)
public struct Chart<Content: View>: View {
  let content: Content
  // cerise doesn't draw marks yet: the chart takes the space it's offered.
  public var body: some View { Color.clear }
}

@available(iOS 16.0, *)
extension Chart {
  public init<C: ChartContent>(@ChartContentBuilder content: () -> C) where Content == _ChartContentView<C> {
    self.content = _ChartContentView(content: content())
  }

  public init<Data: RandomAccessCollection, ID: Hashable, C: ChartContent>(
    _ data: Data, id: KeyPath<Data.Element, ID>,
    @ChartContentBuilder content: @escaping (Data.Element) -> C
  ) where Content == _ChartContentView<ForEach<Data, ID, C>> {
    self.content = _ChartContentView(content: ForEach(data, id: id, content: content))
  }

  public init<Data: RandomAccessCollection, C: ChartContent>(
    _ data: Data, @ChartContentBuilder content: @escaping (Data.Element) -> C
  ) where Data.Element: Identifiable, Content == _ChartContentView<ForEach<Data, Data.Element.ID, C>> {
    self.content = _ChartContentView(content: ForEach(data, content: content))
  }
}

/// Holds a chart's content (cerise's own).
@available(iOS 16.0, *)
public struct _ChartContentView<C: ChartContent>: View {
  let content: C
  public var body: some View { Color.clear }
}

// MARK: - Chart view modifiers

@available(iOS 16.0, *)
extension View {
  public func chartXAxis(_ visibility: Visibility) -> some View { self }
  public func chartYAxis(_ visibility: Visibility) -> some View { self }
  public func chartLegend(_ visibility: Visibility) -> some View { self }
  public func chartLegend(
    position: AnnotationPosition = .automatic, alignment: Alignment? = nil, spacing: CGFloat? = nil
  ) -> some View { self }
  public func chartXAxisLabel(_ label: String) -> some View { self }
  public func chartYAxisLabel(_ label: String) -> some View { self }
  public func chartPlotStyle<C: View>(@ViewBuilder content: @escaping (ChartPlotContent) -> C) -> some View {
    self
  }
}

/// The plot area of a chart, for chartPlotStyle.
@available(iOS 16.0, *)
public struct ChartPlotContent: View {
  public var body: some View { Color.clear }
}
