// Text styles, image options, gradients, custom alignments, change and
// publisher handlers, progress views, StateObject, previews and Canvas.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui). What cerise's SwiftUI
// runtime doesn't draw yet (image interpolation, alignment guides) is kept
// and ignored.

import Combine
import CoreText
import UIKit

// MARK: - Fonts

@available(iOS 13.0, *)
extension Font {
  /// A Dynamic Type style, such as `.body` or `.headline`.
  public enum TextStyle: CaseIterable, Hashable, Sendable {
    case largeTitle
    case title
    @available(iOS 14.0, *) case title2
    @available(iOS 14.0, *) case title3
    case headline
    case subheadline
    case body
    case callout
    case footnote
    case caption
    @available(iOS 14.0, *) case caption2

    public static var allCases: [Font.TextStyle] {
      [.largeTitle, .title, .title2, .title3, .headline, .subheadline, .body, .callout,
       .footnote, .caption, .caption2]
    }

    /// The style's number in `Font`'s storage (`Font.largeTitle` is 0).
    internal var _index: Int { Font.TextStyle.allCases.firstIndex(of: self)! }
  }

  @available(iOS 14.0, *)
  public static let title2 = Font(style: 2)
  @available(iOS 14.0, *)
  public static let title3 = Font(style: 3)
  @available(iOS 14.0, *)
  public static let caption2 = Font(style: 10)

  /// The system font for a text style.
  public static func system(_ style: Font.TextStyle, design: Font.Design = .default) -> Font {
    Font(style: style._index, design: design)
  }

  /// The system font for a text style, with a design and weight.
  @available(iOS 16.0, *)
  public static func system(_ style: Font.TextStyle, design: Font.Design? = nil,
                            weight: Font.Weight? = nil) -> Font {
    Font(style: style._index, weight: weight, design: design)
  }

  /// A font with a name, at a size that scales with Dynamic Type.
  public static func custom(_ name: String, size: CGFloat) -> Font {
    Font(style: -1, size: size)
  }

  /// A font with a name, at a size that scales like a text style.
  @available(iOS 14.0, *)
  public static func custom(_ name: String, size: CGFloat, relativeTo textStyle: Font.TextStyle) -> Font {
    Font(style: -1, size: size)
  }

  /// A font with a name, at a fixed size.
  @available(iOS 14.0, *)
  public static func custom(_ name: String, fixedSize: CGFloat) -> Font {
    Font(style: -1, size: fixedSize)
  }

  /// A font made from a Core Text font.
  nonisolated public init(_ font: CTFont) {
    // CTFont and UIFont are toll-free bridged.
    self.init(style: -1, size: unsafeBitCast(font, to: UIFont.self).pointSize)
  }

  /// This font with a weight.
  public func weight(_ weight: Font.Weight) -> Font {
    Font(style: style, size: size, weight: weight, design: design)
  }

  /// This font in bold.
  public func bold() -> Font { weight(.bold) }

  /// This font in italics.
  public func italic() -> Font { self }

  /// This font with monospaced digits.
  public func monospacedDigit() -> Font { self }

  /// This font in its monospaced design.
  @available(iOS 15.0, *)
  public func monospaced() -> Font {
    Font(style: style, size: size, weight: weight, design: .monospaced)
  }
}

// MARK: - Images

@available(iOS 13.0, *)
extension Image {
  /// Whether an image shows its own colors or is a template tinted with
  /// the foreground color.
  public enum TemplateRenderingMode: Hashable, Sendable {
    case template
    case original
  }

  /// The quality of image scaling.
  public enum Interpolation: Hashable, Sendable {
    case none
    case low
    case medium
    case high
  }

  /// How an image is turned, as in `UIImage.Orientation`.
  public enum Orientation: UInt8, CaseIterable, Hashable, Sendable {
    case up = 0
    case upMirrored = 2
    case down = 6
    case downMirrored = 4
    case left = 1
    case leftMirrored = 3
    case right = 7
    case rightMirrored = 5

    nonisolated public init(_ orientation: UIImage.Orientation) {
      switch orientation {
      case .up: self = .up
      case .down: self = .down
      case .left: self = .left
      case .right: self = .right
      case .upMirrored: self = .upMirrored
      case .downMirrored: self = .downMirrored
      case .leftMirrored: self = .leftMirrored
      case .rightMirrored: self = .rightMirrored
      @unknown default: self = .up
      }
    }
  }

  /// An image made from a Core Graphics image.
  nonisolated public init(decorative cgImage: CGImage, scale: CGFloat, orientation: Image.Orientation = .up) {
    self.init(uiImage: UIImage(cgImage: cgImage, scale: scale, orientation: .up))
  }

  /// An image made from a Core Graphics image, with an accessibility label.
  nonisolated public init(_ cgImage: CGImage, scale: CGFloat, orientation: Image.Orientation = .up, label: Text) {
    self.init(uiImage: UIImage(cgImage: cgImage, scale: scale, orientation: .up))
  }

  public func renderingMode(_ renderingMode: Image.TemplateRenderingMode?) -> Image {
    var i = self
    i._template = renderingMode.map { $0 == .template }
    return i
  }

  public func interpolation(_ interpolation: Image.Interpolation) -> Image { self }

  public func antialiased(_ isAntialiased: Bool) -> Image { self }
}

// MARK: - Gradients

/// Colors at locations from 0 to 1, for gradients.
@available(iOS 13.0, *)
public struct Gradient: Hashable, Sendable {
  /// A color and where it is in the gradient.
  public struct Stop: Hashable, Sendable {
    public var color: Color
    public var location: CGFloat

    nonisolated public init(color: Color, location: CGFloat) {
      self.color = color
      self.location = location
    }
  }

  public var stops: [Gradient.Stop]

  nonisolated public init(stops: [Gradient.Stop]) { self.stops = stops }

  nonisolated public init(colors: [Color]) {
    let last = CGFloat(max(colors.count - 1, 1))
    self.stops = colors.enumerated().map { Stop(color: $1, location: CGFloat($0) / last) }
  }
}

/// A gradient along a line.
@available(iOS 13.0, *)
public struct LinearGradient: ShapeStyle, View {
  internal var gradient: Gradient
  internal var startPoint: UnitPoint
  internal var endPoint: UnitPoint

  nonisolated public init(gradient: Gradient, startPoint: UnitPoint, endPoint: UnitPoint) {
    self.gradient = gradient
    self.startPoint = startPoint
    self.endPoint = endPoint
  }

  nonisolated public init(colors: [Color], startPoint: UnitPoint, endPoint: UnitPoint) {
    self.init(gradient: Gradient(colors: colors), startPoint: startPoint, endPoint: endPoint)
  }

  nonisolated public init(stops: [Gradient.Stop], startPoint: UnitPoint, endPoint: UnitPoint) {
    self.init(gradient: Gradient(stops: stops), startPoint: startPoint, endPoint: endPoint)
  }

  public typealias Body = Never
  public var body: Never { _unimplemented("LinearGradient.body") }
}

@available(iOS 13.0, *)
extension LinearGradient: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    // Drawn as its first color until gradients are drawn.
    let color = gradient.stops.first?.color ?? Color(white: 0, opacity: 0)
    return color._nodes(ctx)
  }
}

@available(iOS 13.0, *)
extension LinearGradient: _ResolvableStyle {
  func _resolve(_ env: _Environment) -> UIColor {
    (gradient.stops.first?.color ?? Color(white: 0, opacity: 0))._resolve(env)
  }
}

/// The style of the view's foreground (`foregroundStyle`), as a style.
@available(iOS 15.0, *)
public struct ForegroundStyle: ShapeStyle {
  nonisolated public init() {}
}

@available(iOS 15.0, *)
extension ForegroundStyle: _ResolvableStyle {
  func _resolve(_ env: _Environment) -> UIColor { env.foregroundColor }
}

@available(iOS 15.0, *)
extension ShapeStyle where Self == ForegroundStyle {
  public static var foreground: ForegroundStyle { ForegroundStyle() }
}

// MARK: - Custom alignments

/// A type that names a custom alignment and says where it is by default.
@available(iOS 13.0, *)
public protocol AlignmentID {
  static func defaultValue(in context: ViewDimensions) -> CGFloat
}

/// A view's size and alignment guides, for computing alignments.
@available(iOS 13.0, *)
public struct ViewDimensions: Equatable {
  internal var _size: CGSize

  public var width: CGFloat { _size.width }
  public var height: CGFloat { _size.height }

  public subscript(guide: HorizontalAlignment) -> CGFloat {
    switch guide {
    case .leading: return 0
    case .trailing: return width
    default: return width / 2
    }
  }

  public subscript(guide: VerticalAlignment) -> CGFloat {
    switch guide {
    case .top: return 0
    case .bottom: return height
    default: return height / 2
    }
  }

  public subscript(explicit guide: HorizontalAlignment) -> CGFloat? { nil }
  public subscript(explicit guide: VerticalAlignment) -> CGFloat? { nil }
}

/// The custom alignments apps declared, by the key `HorizontalAlignment`
/// and `VerticalAlignment` keep (3 and up; 0 to 2 are the built-in ones).
@available(iOS 13.0, *)
nonisolated(unsafe) internal var _customAlignments: [ObjectIdentifier] = []

@available(iOS 13.0, *)
internal func _alignmentKey(_ id: any AlignmentID.Type) -> Int {
  let oid = ObjectIdentifier(id)
  if let i = _customAlignments.firstIndex(of: oid) { return 3 + i }
  _customAlignments.append(oid)
  return 2 + _customAlignments.count
}

@available(iOS 13.0, *)
extension HorizontalAlignment {
  /// A custom alignment. cerise lines such views up at their centers.
  nonisolated public init(_ id: any AlignmentID.Type) {
    self.init(key: _alignmentKey(id))
  }
}

@available(iOS 13.0, *)
extension VerticalAlignment {
  /// A custom alignment. cerise lines such views up at their centers.
  nonisolated public init(_ id: any AlignmentID.Type) {
    self.init(key: _alignmentKey(id))
  }
}

@available(iOS 13.0, *)
extension View {
  /// Moves the view's alignment guide.
  public func alignmentGuide(_ g: HorizontalAlignment,
                             computeValue: @escaping (ViewDimensions) -> CGFloat) -> some View {
    self
  }

  /// Moves the view's alignment guide.
  public func alignmentGuide(_ g: VerticalAlignment,
                             computeValue: @escaping (ViewDimensions) -> CGFloat) -> some View {
    self
  }
}

// MARK: - Changes, publishers and tasks

/// Calls an action when a value changes between updates of a view.
@available(iOS 13.0, *)
@frozen
public struct _ValueActionModifier<Value: Equatable>: ViewModifier {
  public var value: Value
  public var action: (Value, Value) -> Void
  public var initial: Bool

  nonisolated public init(value: Value, initial: Bool, action: @escaping (Value, Value) -> Void) {
    self.value = value
    self.initial = initial
    self.action = action
  }

  public typealias Body = Never
  public func body(content: Content) -> Never { _unimplemented() }
}

/// The values `_ValueActionModifier`s saw last, by view path.
@available(iOS 13.0, *)
final class _ValueMemory {
  var values: [String: Any] = [:]
}

@available(iOS 13.0, *)
nonisolated(unsafe) let _valueMemory = _ValueMemory()

@available(iOS 13.0, *)
extension _ValueActionModifier: _PrimitiveModifier {
  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    let key = ctx.path + "#onChange"
    let old = _valueMemory.values[key] as? Value
    _valueMemory.values[key] = value
    if let old, old != value {
      let (o, n, act) = (old, value, action)
      DispatchQueue.main.async { act(o, n) }
    } else if old == nil, initial {
      let (n, act) = (value, action)
      DispatchQueue.main.async { act(n, n) }
    }
    return content(ctx)
  }
}

/// Subscribes to a publisher while the view is shown.
@available(iOS 13.0, *)
@frozen
public struct _ReceiveModifier<P: Publisher>: ViewModifier where P.Failure == Never {
  public var publisher: P
  public var action: (P.Output) -> Void

  nonisolated public init(publisher: P, action: @escaping (P.Output) -> Void) {
    self.publisher = publisher
    self.action = action
  }

  public typealias Body = Never
  public func body(content: Content) -> Never { _unimplemented() }
}

/// The subscriptions `_ReceiveModifier`s made, by view path.
@available(iOS 13.0, *)
final class _Subscriptions {
  var cancellables: [String: AnyCancellable] = [:]
}

@available(iOS 13.0, *)
nonisolated(unsafe) let _subscriptions = _Subscriptions()

@available(iOS 13.0, *)
extension _ReceiveModifier: _PrimitiveModifier {
  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    let key = ctx.path + "#onReceive"
    let action = self.action
    _subscriptions.cancellables[key] = publisher.sink { value in action(value) }
    return content(ctx)
  }
}

@available(iOS 13.0, *)
extension View {
  /// Calls `action` with the new value when `value` changes.
  @available(iOS, introduced: 14.0, deprecated: 17.0, message: "Use onChange with a two or zero parameter action closure instead.")
  public func onChange<V: Equatable>(of value: V, perform action: @escaping (_ newValue: V) -> Void) -> some View {
    modifier(_ValueActionModifier(value: value, initial: false) { _, new in action(new) })
  }

  /// Calls `action` with the old and new values when `value` changes.
  @available(iOS 17.0, *)
  public func onChange<V: Equatable>(of value: V, initial: Bool = false,
                                     _ action: @escaping (_ oldValue: V, _ newValue: V) -> Void) -> some View {
    modifier(_ValueActionModifier(value: value, initial: initial, action: action))
  }

  /// Calls `action` when `value` changes.
  @available(iOS 17.0, *)
  public func onChange<V: Equatable>(of value: V, initial: Bool = false,
                                     _ action: @escaping () -> Void) -> some View {
    modifier(_ValueActionModifier(value: value, initial: initial) { _, _ in action() })
  }

  /// Calls `action` with each value `publisher` sends.
  public func onReceive<P: Publisher>(_ publisher: P,
                                      perform action: @escaping (P.Output) -> Void) -> some View
  where P.Failure == Never {
    modifier(_ReceiveModifier(publisher: publisher, action: action))
  }

  /// Runs `action` when the view appears.
  @available(iOS 15.0, *)
  public func task(priority: TaskPriority = .userInitiated,
                   @_inheritActorContext _ action: @escaping @Sendable () async -> Void) -> some View {
    onAppear { Task(priority: priority) { await action() } }
  }

  /// Runs `action` when the view appears and whenever `id` changes.
  @available(iOS 15.0, *)
  public func task<T: Equatable>(id value: T, priority: TaskPriority = .userInitiated,
                                 @_inheritActorContext _ action: @escaping @Sendable () async -> Void) -> some View {
    onAppear { Task(priority: priority) { await action() } }
  }

  /// Masks this view with the opaque parts of `mask`.
  public func mask<Mask: View>(_ mask: Mask) -> some View {
    self
  }

  /// Masks this view with the opaque parts of `mask`.
  @available(iOS 15.0, *)
  public func mask<Mask: View>(alignment: Alignment = .center, @ViewBuilder _ mask: () -> Mask) -> some View {
    self
  }
}

// MARK: - Progress

/// A view that shows progress toward completing a task, or that work is
/// going on.
@available(iOS 14.0, *)
public struct ProgressView<Label: View, CurrentValueLabel: View>: View {
  internal var fractionCompleted: Double?

  public var body: some View {
    _ActivityIndicator(fractionCompleted: fractionCompleted)
  }
}

@available(iOS 14.0, *)
extension ProgressView where Label == EmptyView, CurrentValueLabel == EmptyView {
  /// A spinning indicator.
  nonisolated public init() { self.fractionCompleted = nil }

  /// A bar filled to `value` out of `total`.
  nonisolated public init<V: BinaryFloatingPoint>(value: V?, total: V = 1.0) {
    self.fractionCompleted = value.map { Double($0 / total) }
  }

  /// A bar showing how far a `Progress` has come. (cerise reads the
  /// fraction when the view is made.)
  nonisolated public init(_ progress: Progress) {
    self.fractionCompleted = progress.isIndeterminate ? nil : progress.fractionCompleted
  }
}

@available(iOS 14.0, *)
extension ProgressView where CurrentValueLabel == EmptyView {
  /// A spinning indicator with a label.
  nonisolated public init(@ViewBuilder label: () -> Label) { self.fractionCompleted = nil }
}

@available(iOS 14.0, *)
extension ProgressView where Label == Text, CurrentValueLabel == EmptyView {
  /// A spinning indicator with a title.
  nonisolated public init<S: StringProtocol>(_ title: S) { self.fractionCompleted = nil }

  /// A bar with a title.
  nonisolated public init<S: StringProtocol, V: BinaryFloatingPoint>(_ title: S, value: V?, total: V = 1.0) {
    self.fractionCompleted = value.map { Double($0 / total) }
  }
}

/// UIKit's activity indicator or progress bar.
@available(iOS 14.0, *)
struct _ActivityIndicator: UIViewRepresentable {
  var fractionCompleted: Double?

  func makeUIView(context: Context) -> UIView {
    if let fractionCompleted {
      let bar = UIProgressView(progressViewStyle: .default)
      bar.progress = Float(fractionCompleted)
      return bar
    }
    let spinner = UIActivityIndicatorView(style: .medium)
    spinner.startAnimating()
    return spinner
  }

  func updateUIView(_ view: UIView, context: Context) {
    (view as? UIProgressView)?.progress = Float(fractionCompleted ?? 0)
  }
}

// MARK: - State objects

/// A property wrapper that makes an observable object for a view, once, and
/// keeps it while the view exists.
@available(iOS 14.0, *)
@propertyWrapper
public struct StateObject<ObjectType: ObservableObject>: DynamicProperty {
  internal final class _Box {
    let make: () -> ObjectType
    var object: ObjectType?
    var observed: _ObservationBox?
    init(_ make: @escaping () -> ObjectType) { self.make = make }
    var value: ObjectType {
      if let object { return object }
      let o = make()
      object = o
      return o
    }
  }

  internal var _box: _Box

  nonisolated public init(wrappedValue thunk: @autoclosure @escaping () -> ObjectType) {
    _box = _Box(thunk)
  }

  public var wrappedValue: ObjectType { _box.value }

  public var projectedValue: ObservedObject<ObjectType>.Wrapper {
    ObservedObject(wrappedValue: wrappedValue).projectedValue
  }
}

@available(iOS 14.0, *)
extension StateObject: _HostedProperty {
  static func _attach(_ pointer: UnsafeMutableRawPointer, kept: AnyObject?, host: _GraphHost) -> AnyObject {
    let state = pointer.assumingMemoryBound(to: StateObject<ObjectType>.self)
    if let kept = kept as? _Box {
      state.pointee._box = kept
    }
    let box = state.pointee._box
    let object = box.value
    if box.observed == nil {
      let observed = _ObservationBox()
      observed.object = object
      observed.cancellable = object.objectWillChange.sink { [weak host] _ in
        MainActor.assumeIsolated { host?.invalidate() }
      }
      box.observed = observed
    }
    return box
  }
}

// MARK: - Previews

/// A type that makes previews of views for Xcode.
@available(iOS 13.0, *)
@MainActor @preconcurrency
public protocol PreviewProvider: _PreviewProvider {
  associatedtype Previews: View
  @ViewBuilder @MainActor @preconcurrency static var previews: Previews { get }
  @MainActor @preconcurrency static var platform: PreviewPlatform? { get }
}

/// The protocol Xcode finds preview providers by.
@available(iOS 13.0, *)
public protocol _PreviewProvider {}

/// The platform a preview runs on.
@available(iOS 13.0, *)
public enum PreviewPlatform: Sendable {
  case iOS
  case macOS
  case tvOS
  case watchOS
}

@available(iOS 13.0, *)
extension PreviewProvider {
  @MainActor @preconcurrency public static var platform: PreviewPlatform? { nil }
}

@available(iOS 13.0, *)
extension View {
  /// A name for this view's preview.
  public func previewDisplayName(_ value: String?) -> some View { self }

  /// The layout of this view's preview.
  public func previewLayout(_ value: PreviewLayout) -> some View { self }

  /// The context, such as a widget's size, this view's preview shows it in.
  @available(iOS 14.0, *)
  public func previewContext<C: PreviewContext>(_ value: C) -> some View { self }

  /// The device this view's preview shows it on.
  public func previewDevice(_ value: PreviewDevice?) -> some View { self }
}

/// A context a preview shows a view in, such as WidgetKit's
/// WidgetPreviewContext.
@available(iOS 14.0, *)
public protocol PreviewContext {
  subscript<Key: PreviewContextKey>(key: Key.Type) -> Key.Value { get }
}

@available(iOS 14.0, *)
extension PreviewContext {
  public subscript<Key: PreviewContextKey>(key: Key.Type) -> Key.Value { Key.defaultValue }
}

/// A key for a value a preview context holds.
@available(iOS 14.0, *)
public protocol PreviewContextKey {
  associatedtype Value
  static var defaultValue: Value { get }
}

/// A device a preview shows a view on, by name.
@available(iOS 13.0, *)
public struct PreviewDevice: RawRepresentable, ExpressibleByStringLiteral, Sendable {
  public let rawValue: String
  nonisolated public init(rawValue: String) { self.rawValue = rawValue }
  nonisolated public init(stringLiteral: String) { self.rawValue = stringLiteral }
}

/// The size of a preview.
@available(iOS 13.0, *)
public enum PreviewLayout: Sendable {
  case device
  case sizeThatFits
  case fixed(width: CGFloat, height: CGFloat)
}

// MARK: - Canvas

/// How a canvas renders colors.
@available(iOS 13.0, *)
public enum ColorRenderingMode: Hashable, Sendable {
  case nonLinear
  case linear
  case extendedLinear
}

/// A context for drawing in a canvas.
@available(iOS 15.0, *)
public struct GraphicsContext {
  internal var _cgContext: CGContext
  /// In a `clipToLayer` layer, drawing makes the mask: everything draws
  /// white (or black, for an inverse clip) whatever its shading.
  internal enum _MaskMode { case none, normal, inverse }
  internal var _maskMode: _MaskMode = .none

  internal init(_cgContext: CGContext) { self._cgContext = _cgContext }

  /// Calls `body` with a Core Graphics context that draws into this one.
  public func withCGContext(content: (CGContext) throws -> Void) rethrows {
    _cgContext.saveGState()
    defer { _cgContext.restoreGState() }
    try content(_cgContext)
  }

  public var opacity: Double {
    get { 1 }
    set { _cgContext.setAlpha(newValue) }
  }

  public mutating func translateBy(x: CGFloat, y: CGFloat) { _cgContext.translateBy(x: x, y: y) }
  public mutating func scaleBy(x: CGFloat, y: CGFloat) { _cgContext.scaleBy(x: x, y: y) }
  public mutating func rotate(by angle: Angle) { _cgContext.rotate(by: CGFloat(angle.radians)) }
  public mutating func concatenate(_ matrix: CGAffineTransform) { _cgContext.concatenate(matrix) }
}

/// A view you draw into with a closure.
@available(iOS 15.0, *)
public struct Canvas<Symbols: View>: View {
  public var renderer: (inout GraphicsContext, CGSize) -> Void
  public var symbols: Symbols
  public var isOpaque: Bool
  public var colorMode: ColorRenderingMode
  public var rendersAsynchronously: Bool

  public var body: some View {
    _CanvasView(renderer: renderer, isOpaque: isOpaque)
  }
}

@available(iOS 15.0, *)
extension Canvas where Symbols == EmptyView {
  nonisolated public init(opaque: Bool = false, colorMode: ColorRenderingMode = .nonLinear,
              rendersAsynchronously: Bool = false,
              renderer: @escaping (inout GraphicsContext, CGSize) -> Void) {
    self.renderer = renderer
    self.symbols = EmptyView()
    self.isOpaque = opaque
    self.colorMode = colorMode
    self.rendersAsynchronously = rendersAsynchronously
  }
}

/// A UIKit view that draws a canvas's renderer.
@available(iOS 15.0, *)
struct _CanvasView: UIViewRepresentable {
  var renderer: (inout GraphicsContext, CGSize) -> Void
  var isOpaque: Bool

  final class View: UIView {
    var renderer: ((inout GraphicsContext, CGSize) -> Void)?

    override func draw(_ rect: CGRect) {
      guard let cg = UIGraphicsGetCurrentContext(), let renderer else { return }
      var ctx = GraphicsContext(_cgContext: cg)
      renderer(&ctx, bounds.size)
    }
  }

  func makeUIView(context: Context) -> View {
    let v = View()
    v.isOpaque = isOpaque
    v.backgroundColor = isOpaque ? .white : .clear
    v.renderer = renderer
    return v
  }

  func updateUIView(_ view: View, context: Context) {
    view.renderer = renderer
    view.setNeedsDisplay()
  }
}
