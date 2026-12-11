// SwiftUI: the declarations apps compile against.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui). Names, argument labels,
// generic signatures and which declarations are protocols, structs or enums
// were checked against the symbols an Xcode 27.2 build of conformance's
// hello-swiftui imports (apps/hello-swiftui/reference/xcode-27.2/), so that
// an app built against cerise links against the same SwiftUI symbols. Bodies
// are cerise's own: Graph.swift, Layout.swift and Hosting.swift are a small
// SwiftUI runtime over UIKit, and what it doesn't cover yet stops the app
// with a message.
//
// On iOS, many SwiftUI types are defined in SwiftUICore and re-exported by
// SwiftUI, but their symbols all carry the SwiftUI module name, so one
// module describes them here.
//
// ABI notes:
// - Types are resilient (not @frozen). Apple has frozen a few (Text, Color,
//   Image, ...); a client reaches a frozen type's metadata directly, but the
//   accessor that resilient access uses is exported for every type, so
//   resilient access is always correct, while a guessed frozen layout would
//   not be.
// - Modifiers are ordinary functions returning `some View`. Apple's are
//   often @inlinable, and an optimized app then inlines them; calling them
//   instead links the same exported functions.
// - Helpers that Apple emits into the client (@_alwaysEmitIntoClient), and
//   whose own symbols therefore don't exist in SwiftUI, are the same here:
//   for example `ShapeStyle.tint` calls `TintShapeStyle.init()`.

// As on iOS, importing SwiftUI also imports UIKit (and through it Foundation
// and CoreGraphics, whose CGFloat members such as `.infinity` apps use) and
// DeveloperToolsSupport (for asset symbols such as `Color(.brand)`).
@_exported import SwiftUICore
@_spi(Cerise) import SwiftUICore
@_exported import DeveloperToolsSupport
@_spi(Cerise) import DeveloperToolsSupport
@_exported import UIKit
@_exported import CoreGraphics
import Combine

internal func _unimplemented(_ what: String = #function) -> Never {
  fatalError("cerise: SwiftUI \(what) is not implemented")
}

// MARK: - View



@available(iOS 13.0, *)
extension View {
  nonisolated public static func _makeView(view: _GraphValue<Self>, inputs: _ViewInputs) -> _ViewOutputs {
    _unimplemented()
  }
  nonisolated public static func _makeViewList(view: _GraphValue<Self>, inputs: _ViewListInputs) -> _ViewListOutputs {
    _unimplemented()
  }
  nonisolated public static func _viewListCount(inputs: _ViewListCountInputs) -> Int? {
    _unimplemented()
  }
}

@available(iOS 13.0, *)
extension Never: View {
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A view that shows nothing.
@available(iOS 13.0, *)
@frozen
public struct EmptyView: View {
  @inlinable nonisolated public init() {}
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A view made of several views, as a tuple.
@available(iOS 13.0, *)
public struct TupleView<T>: View {
  public var value: T
  nonisolated public init(_ value: T) { self.value = value }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension ViewBuilder {
  @_alwaysEmitIntoClient
  public static func buildExpression<Content: View>(_ content: Content) -> Content { content }

  @_alwaysEmitIntoClient
  public static func buildBlock() -> EmptyView { EmptyView() }

  @_alwaysEmitIntoClient
  public static func buildBlock<C0: View, C1: View>(_ c0: C0, _ c1: C1) -> TupleView<(C0, C1)> {
    TupleView((c0, c1))
  }

  @_alwaysEmitIntoClient
  public static func buildBlock<C0: View, C1: View, C2: View>(
    _ c0: C0, _ c1: C1, _ c2: C2
  ) -> TupleView<(C0, C1, C2)> {
    TupleView((c0, c1, c2))
  }

  @_alwaysEmitIntoClient
  public static func buildBlock<C0: View, C1: View, C2: View, C3: View>(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3
  ) -> TupleView<(C0, C1, C2, C3)> {
    TupleView((c0, c1, c2, c3))
  }

  @_alwaysEmitIntoClient
  public static func buildBlock<C0: View, C1: View, C2: View, C3: View, C4: View>(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4
  ) -> TupleView<(C0, C1, C2, C3, C4)> {
    TupleView((c0, c1, c2, c3, c4))
  }

  @_alwaysEmitIntoClient
  public static func buildBlock<C0: View, C1: View, C2: View, C3: View, C4: View, C5: View>(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4, _ c5: C5
  ) -> TupleView<(C0, C1, C2, C3, C4, C5)> {
    TupleView((c0, c1, c2, c3, c4, c5))
  }

  @_alwaysEmitIntoClient
  public static func buildBlock<C0: View, C1: View, C2: View, C3: View, C4: View, C5: View, C6: View>(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4, _ c5: C5, _ c6: C6
  ) -> TupleView<(C0, C1, C2, C3, C4, C5, C6)> {
    TupleView((c0, c1, c2, c3, c4, c5, c6))
  }

  @_alwaysEmitIntoClient
  public static func buildBlock<C0: View, C1: View, C2: View, C3: View, C4: View, C5: View, C6: View, C7: View>(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4, _ c5: C5, _ c6: C6, _ c7: C7
  ) -> TupleView<(C0, C1, C2, C3, C4, C5, C6, C7)> {
    TupleView((c0, c1, c2, c3, c4, c5, c6, c7))
  }

  @_alwaysEmitIntoClient
  public static func buildBlock<C0: View, C1: View, C2: View, C3: View, C4: View, C5: View, C6: View, C7: View, C8: View>(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4, _ c5: C5, _ c6: C6, _ c7: C7, _ c8: C8
  ) -> TupleView<(C0, C1, C2, C3, C4, C5, C6, C7, C8)> {
    TupleView((c0, c1, c2, c3, c4, c5, c6, c7, c8))
  }

  @_alwaysEmitIntoClient
  public static func buildBlock<C0: View, C1: View, C2: View, C3: View, C4: View, C5: View, C6: View, C7: View, C8: View, C9: View>(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4, _ c5: C5, _ c6: C6, _ c7: C7, _ c8: C8, _ c9: C9
  ) -> TupleView<(C0, C1, C2, C3, C4, C5, C6, C7, C8, C9)> {
    TupleView((c0, c1, c2, c3, c4, c5, c6, c7, c8, c9))
  }
  /// Any number of views. The overloads above take ten or fewer.
  @_alwaysEmitIntoClient
  public static func buildBlock<each Content: View>(_ content: repeat each Content) -> TupleView<(repeat each Content)> {
    TupleView((repeat each content))
  }
}

// MARK: - Layout values

/// The edges of a rectangle.
@available(iOS 13.0, *)
public enum Edge: Int8, CaseIterable, Hashable, Sendable {
  case top, leading, bottom, trailing

  /// A set of edges.
  ///
  /// Frozen, one byte: an Xcode 27.2 build of VLC's widget gets one back in
  /// w0 and passes it to padding(_:_:) in w0.
  @frozen
  public struct Set: OptionSet, Sendable {
    public typealias Element = Edge.Set
    public let rawValue: Int8
    nonisolated public init(rawValue: Int8) { self.rawValue = rawValue }
    nonisolated public init(_ e: Edge) { self.init(rawValue: 1 << e.rawValue) }

    public static let top = Edge.Set(.top)
    public static let leading = Edge.Set(.leading)
    public static let bottom = Edge.Set(.bottom)
    public static let trailing = Edge.Set(.trailing)
    public static let all: Edge.Set = [.top, .leading, .bottom, .trailing]
    public static let horizontal: Edge.Set = [.leading, .trailing]
    public static let vertical: Edge.Set = [.top, .bottom]
  }
}

/// How views line up horizontally.
///
/// Frozen. One word: an Xcode 27.2 build of VLC's widget gets a HorizontalAlignment back in x0 and passes it in one register (VStack.init(alignment:spacing:content:)).
@available(iOS 13.0, *)
@frozen
public struct HorizontalAlignment: Equatable {
  internal let key: Int
  public static let leading = HorizontalAlignment(key: 0)
  public static let center = HorizontalAlignment(key: 1)
  public static let trailing = HorizontalAlignment(key: 2)
}

/// How views line up vertically.
///
/// Frozen. One word, like HorizontalAlignment.
@available(iOS 13.0, *)
@frozen
public struct VerticalAlignment: Equatable {
  internal let key: Int
  public static let top = VerticalAlignment(key: 0)
  public static let center = VerticalAlignment(key: 1)
  public static let bottom = VerticalAlignment(key: 2)
}

/// How views line up in both directions.
///
/// Frozen. Two words, horizontal then vertical: an Xcode 27.2 build of VLC's widget passes an Alignment in two registers (x0,x1 to ZStack.init(alignment:content:), x1,x2 to containerBackground(for:alignment:content:)).
@available(iOS 13.0, *)
@frozen
public struct Alignment: Equatable {
  public var horizontal: HorizontalAlignment
  public var vertical: VerticalAlignment

  nonisolated public init(horizontal: HorizontalAlignment, vertical: VerticalAlignment) {
    self.horizontal = horizontal
    self.vertical = vertical
  }

  public static let center = Alignment(horizontal: .center, vertical: .center)
  public static let leading = Alignment(horizontal: .leading, vertical: .center)
  public static let trailing = Alignment(horizontal: .trailing, vertical: .center)
  public static let top = Alignment(horizontal: .center, vertical: .top)
  public static let bottom = Alignment(horizontal: .center, vertical: .bottom)
  public static let topLeading = Alignment(horizontal: .leading, vertical: .top)
  public static let topTrailing = Alignment(horizontal: .trailing, vertical: .top)
  public static let bottomLeading = Alignment(horizontal: .leading, vertical: .bottom)
  public static let bottomTrailing = Alignment(horizontal: .trailing, vertical: .bottom)
}

// MARK: - Stacks

/// A view that arranges its children in a vertical line.
@available(iOS 13.0, *)
public struct VStack<Content: View>: View {
  internal var content: Content
  internal var alignment: HorizontalAlignment
  internal var spacing: CGFloat?
  nonisolated public init(
    alignment: HorizontalAlignment = .center, spacing: CGFloat? = nil,
    @ViewBuilder content: () -> Content
  ) {
    self.content = content()
    self.alignment = alignment
    self.spacing = spacing
  }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

// MARK: - Text

/// A key for looking up a localized string, made from a string literal.
///
/// Frozen, with this layout (a String, a Bool, then one word for the
/// arguments): an Xcode 27.2 build of VLC's MediaLibraryWidget passes a key to
/// WidgetKit's configurationDisplayName(_:) by value in x0-x3 (the key's
/// string, a flag, an arguments array). A resilient key is passed
/// indirectly, which Apple's WidgetKit reads as a bad string.
@available(iOS 13.0, *)
@frozen
public struct LocalizedStringKey: Equatable, ExpressibleByStringInterpolation {
  internal var key: String
  internal var hasFormatting: Bool = false
  internal var arguments: [Any] = []

  /// Keys are equal when their arguments read the same.
  public static func == (a: LocalizedStringKey, b: LocalizedStringKey) -> Bool {
    a.key == b.key && a.hasFormatting == b.hasFormatting
      && a.arguments.map { "\($0)" } == b.arguments.map { "\($0)" }
  }

  nonisolated public init(_ value: String) { self.key = value }
  nonisolated public init(stringLiteral value: String) { self.key = value }
  nonisolated public init(stringInterpolation: StringInterpolation) {
    self.key = stringInterpolation.key
    self.hasFormatting = !stringInterpolation.arguments.isEmpty
    self.arguments = stringInterpolation.arguments
  }

  /// Builds a key and its arguments from an interpolated string literal.
  public struct StringInterpolation: StringInterpolationProtocol {
    internal var key: String
    internal var arguments: [Any] = []

    nonisolated public init(literalCapacity: Int, interpolationCount: Int) { self.key = "" }

    public mutating func appendLiteral(_ literal: String) {
      for c in literal { key += c == "%" ? "%%" : String(c) }
    }

    public mutating func appendInterpolation(_ string: String) {
      key += "%@"
      arguments.append(string)
    }

    public mutating func appendInterpolation<T>(_ value: T, specifier: String)
      where T: _FormatSpecifiable
    {
      key += specifier
      arguments.append(value)
    }

    @_alwaysEmitIntoClient
    public mutating func appendInterpolation<T>(_ value: T) where T: _FormatSpecifiable {
      appendInterpolation(value, specifier: _formatSpecifier(T.self))
    }
  }
}


@available(iOS 13.0, *)
extension Int: _FormatSpecifiable {}
@available(iOS 13.0, *)
extension Int8: _FormatSpecifiable {}
@available(iOS 13.0, *)
extension Int16: _FormatSpecifiable {}
@available(iOS 13.0, *)
extension Int32: _FormatSpecifiable {}
@available(iOS 13.0, *)
extension Int64: _FormatSpecifiable {}
@available(iOS 13.0, *)
extension UInt: _FormatSpecifiable {}
@available(iOS 13.0, *)
extension UInt8: _FormatSpecifiable {}
@available(iOS 13.0, *)
extension UInt16: _FormatSpecifiable {}
@available(iOS 13.0, *)
extension UInt32: _FormatSpecifiable {}
@available(iOS 13.0, *)
extension UInt64: _FormatSpecifiable {}
@available(iOS 13.0, *)
extension Float: _FormatSpecifiable {}
@available(iOS 13.0, *)
extension Double: _FormatSpecifiable {}

/// The format specifier for an interpolated value of type `T`.
@available(iOS 13.0, *)
@_alwaysEmitIntoClient @usableFromInline
internal func _formatSpecifier<T>(_ type: T.Type) -> String {
  switch type {
  case is Int.Type, is Int64.Type: return "%lld"
  case is Int8.Type, is Int16.Type, is Int32.Type: return "%d"
  case is UInt.Type, is UInt64.Type: return "%llu"
  case is UInt8.Type, is UInt16.Type, is UInt32.Type: return "%u"
  case is Float.Type, is Double.Type: return "%lf"
  default: return "%@"
  }
}

/// A font.
///
/// Frozen, one reference: an Xcode 27.2 build of VLC's widget gets a Font
/// back in x0 from system(size:weight:design:), passes it to Text.font(_:)
/// in x0 (nil as 0) and releases it with swift_release (size 8).
@available(iOS 13.0, *)
@frozen
public struct Font: Hashable, Sendable {
  /// What a font holds, shared between copies.
  @usableFromInline
  internal final class _Box: Sendable {
    let style: Int
    let size: CGFloat?
    let weight: Weight?
    let design: Design?
    init(style: Int, size: CGFloat?, weight: Weight?, design: Design?) {
      self.style = style
      self.size = size
      self.weight = weight
      self.design = design
    }
  }

  internal var _box: _Box

  internal init(style: Int, size: CGFloat? = nil, weight: Weight? = nil, design: Design? = nil) {
    self._box = _Box(style: style, size: size, weight: weight, design: design)
  }

  internal var style: Int { _box.style }
  /// For `system(size:weight:design:)`: the point size, weight and design.
  internal var size: CGFloat? { _box.size }
  internal var weight: Weight? { _box.weight }
  internal var design: Design? { _box.design }

  public static func == (a: Font, b: Font) -> Bool {
    a.style == b.style && a.size == b.size && a.weight == b.weight && a.design == b.design
  }

  public func hash(into hasher: inout Hasher) {
    hasher.combine(style)
    hasher.combine(size)
    hasher.combine(weight)
    hasher.combine(design)
  }

  public static let largeTitle = Font(style: 0)
  public static let title = Font(style: 1)
  public static let headline = Font(style: 4)
  public static let subheadline = Font(style: 5)
  public static let body = Font(style: 6)
  public static let callout = Font(style: 7)
  public static let footnote = Font(style: 8)
  public static let caption = Font(style: 9)

  /// A system font of a fixed size.
  public static func system(size: CGFloat, weight: Weight? = nil, design: Design? = nil) -> Font {
    Font(style: -1, size: size, weight: weight, design: design)
  }

  /// A weight to use for fonts.
  @frozen
  public struct Weight: Hashable, Sendable {
    public var value: CGFloat
    @inlinable internal init(value: CGFloat) { self.value = value }

    public static let ultraLight = Weight(value: -0.8)
    public static let thin = Weight(value: -0.6)
    public static let light = Weight(value: -0.4)
    public static let regular = Weight(value: 0)
    public static let medium = Weight(value: 0.23)
    public static let semibold = Weight(value: 0.3)
    public static let bold = Weight(value: 0.4)
    public static let heavy = Weight(value: 0.56)
    public static let black = Weight(value: 0.62)
  }

  /// A design to use for fonts.
  public enum Design: Hashable, Sendable {
    case `default`
    case serif
    case rounded
    case monospaced
  }
}

/// A view that shows read-only text.
///
/// Frozen, 32 bytes: an Xcode 27.2 build of VLC's widget gets a Text back in
/// x0, x1, w2 and x3, and passes it the same way. The first 17 bytes are a
/// two-case enum whose case 0 is a String (released with
/// swift_bridgeObjectRelease) and case 1 a native reference (swift_release),
/// with the case in byte 16; the last word is an array.
@available(iOS 13.0, *)
@frozen
public struct Text: Equatable, @unchecked Sendable {
  @usableFromInline
  @frozen
  internal enum _Storage {
    case verbatim(String)
    case anyTextStorage(_StorageBox)
  }

  /// Text that isn't a plain string: an attributed string's characters
  /// and its runs.
  @usableFromInline
  internal final class _StorageBox {
    let string: String
    let runs: [_TextRun]
    init(_ string: String, runs: [_TextRun] = []) {
      self.string = string
      self.runs = runs
    }
  }

  /// A run of an attributed string's characters with the attributes
  /// cerise draws: a foreground color and an underline.
  internal struct _TextRun {
    var string: String
    var color: (any _ResolvableStyle)?
    var underline: Bool
  }

  /// The runs of an attributed `Text`, if it is one.
  internal var _runs: [_TextRun] {
    if case .anyTextStorage(let box) = _storage { return box.runs }
    return []
  }

  internal var _storage: _Storage
  /// Text's own modifiers: cerise keeps one `_TextStyle` here.
  internal var _modifiers: [Any] = []

  internal var storage: String {
    get {
      switch _storage {
      case .verbatim(let s): return s
      case .anyTextStorage(let box): return box.string
      }
    }
    set { _storage = .verbatim(newValue) }
  }

  internal var style: _TextStyle {
    get { _modifiers.first as? _TextStyle ?? _TextStyle() }
    set { _modifiers = [newValue] }
  }

  public static func == (a: Text, b: Text) -> Bool {
    a.storage == b.storage && a.style == b.style
  }

  nonisolated public init(
    _ key: LocalizedStringKey, tableName: String? = nil, bundle: Bundle? = nil,
    comment: StaticString? = nil
  ) {
    let format = (bundle ?? Bundle.main).localizedString(forKey: key.key, value: key.key, table: tableName)
    self._storage = .verbatim(_format(format, key.arguments))
  }

  nonisolated public init(verbatim content: String) {
    self._storage = .verbatim(content)
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ content: S) {
    self._storage = .verbatim(String(content))
  }

  public func font(_ font: Font?) -> Text {
    var t = self
    t.style.font = font
    return t
  }

  @available(iOS 17.0, *)
  public func foregroundStyle<S: ShapeStyle>(_ style: S) -> Text {
    var t = self
    t.style.foreground = style as? any _ResolvableStyle
    return t
  }

  internal var _string: String { storage }
  internal var font: Font? { style.font }
  internal var foreground: (any _ResolvableStyle)? { style.foreground }
}

/// What `Text`'s own modifiers set.
@available(iOS 13.0, *)
internal struct _TextStyle: Equatable, Sendable {
  var font: Font?
  var foreground: (any _ResolvableStyle)?
  var italic = false
  var bold = false

  static func == (a: _TextStyle, b: _TextStyle) -> Bool {
    a.font == b.font && (a.foreground == nil) == (b.foreground == nil) && a.italic == b.italic && a.bold == b.bold
  }
}

/// `format` with its printf-style specifiers (`%@`, `%d`, `%lld`, `%f`,
/// `%.2f`, ...) replaced by `arguments`, as a localized string key's
/// arguments are.
@available(iOS 13.0, *)
internal func _format(_ format: String, _ arguments: [Any]) -> String {
  var out = ""
  var args = arguments.makeIterator()
  var i = format.startIndex
  while i < format.endIndex {
    let c = format[i]
    i = format.index(after: i)
    guard c == "%", i < format.endIndex else { out.append(c); continue }
    var precision: Int?
    var spec = ""
    while i < format.endIndex {
      let d = format[i]
      i = format.index(after: i)
      if d == "." {
        var digits = ""
        while i < format.endIndex, format[i].isNumber {
          digits.append(format[i])
          i = format.index(after: i)
        }
        precision = Int(digits)
        continue
      }
      spec.append(d)
      if d.isLetter && d != "l" && d != "h" || d == "%" || d == "@" { break }
    }
    switch spec.last {
    case "%": out += "%"
    case "f", "F", "e", "g":
      let v = args.next()
      let x: Double = (v as? Double) ?? (v as? Float).map(Double.init) ?? 0
      out += _fixed(x, precision ?? 6)
    default:
      if let v = args.next() { out += "\(v)" }
    }
  }
  return out
}

@available(iOS 13.0, *)
internal func _fixed(_ x: Double, _ digits: Int) -> String {
  if !x.isFinite { return "\(x)" }
  var scale = 1.0
  for _ in 0..<digits { scale *= 10 }
  let n = (abs(x) * scale).rounded()
  let whole = Int(n / scale)
  var frac = String(Int(n - Double(whole) * scale))
  while frac.count < digits { frac = "0" + frac }
  return (x < 0 && n != 0 ? "-" : "") + "\(whole)" + (digits > 0 ? "." + frac : "")
}

@available(iOS 13.0, *)
extension Text: View {
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

// MARK: - Images

/// A view that shows an image.
///
/// Frozen, one reference: an Xcode 27.2 build of VLC's widget gets an Image
/// back in x0 from Image(uiImage:), passes it to resizable(capInsets:
/// resizingMode:) in x1 and releases it with swift_release (size 8).
@available(iOS 13.0, *)
@frozen
public struct Image: Equatable, Sendable {
  internal enum Source: Equatable, @unchecked Sendable {
    case named(String, Bundle?)
    case system(String)
    case uiImage(UIImage)
  }

  /// What an image holds, shared between copies.
  @usableFromInline
  internal final class _Box: @unchecked Sendable {
    let source: Source
    let resizable: Bool
    /// `renderingMode(_:)`: drawn as a template (in the foreground style)
    /// or as the original; nil for the image's own mode.
    let template: Bool?
    init(source: Source, resizable: Bool, template: Bool? = nil) {
      self.source = source
      self.resizable = resizable
      self.template = template
    }
  }

  internal var _box: _Box

  internal init(source: Source) { self._box = _Box(source: source, resizable: false) }

  internal var source: Source { _box.source }
  /// Whether the image fills the space it is offered (`resizable()`).
  internal var _resizable: Bool {
    get { _box.resizable }
    set { _box = _Box(source: source, resizable: newValue, template: _box.template) }
  }
  /// Whether the image is drawn as a template, if `renderingMode(_:)` said.
  internal var _template: Bool? {
    get { _box.template }
    set { _box = _Box(source: source, resizable: _box.resizable, template: newValue) }
  }

  public static func == (a: Image, b: Image) -> Bool {
    a.source == b.source && a._resizable == b._resizable && a._template == b._template
  }

  /// An image made from a UIKit image.
  nonisolated public init(uiImage: UIImage) { self.init(source: .uiImage(uiImage)) }

  nonisolated public init(systemName: String) { self.init(source: .system(systemName)) }

  nonisolated public init(_ name: String, bundle: Bundle? = nil) { self.init(source: .named(name, bundle)) }

  /// An image from the asset catalog that accessibility ignores.
  nonisolated public init(decorative name: String, bundle: Bundle? = nil) {
    self.init(source: .named(name, bundle))
  }

  @available(iOS 17.0, *)
  nonisolated public init(_ resource: ImageResource) { self.init(source: .named(resource._name, resource._bundle)) }

  /// The size of an image relative to the text around it.
  public enum Scale: Hashable, Sendable {
    case small, medium, large
  }
}

@available(iOS 13.0, *)
extension Image: View {
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

// MARK: - Colors and shape styles


@available(iOS 13.0, *)
extension Color: ShapeStyle {}

@available(iOS 13.0, *)
extension Color: View {
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// The app's tint color.
@available(iOS 15.0, *)
public struct TintShapeStyle: ShapeStyle {
  nonisolated public init() {}
}

@available(iOS 15.0, *)
extension ShapeStyle where Self == TintShapeStyle {
  @_alwaysEmitIntoClient
  public static var tint: TintShapeStyle { TintShapeStyle() }
}

/// The primary, secondary, ... levels of the current foreground style.
@available(iOS 15.0, *)
public struct HierarchicalShapeStyle: ShapeStyle {
  internal let level: UInt32

  public static let primary = HierarchicalShapeStyle(level: 0)
  public static let secondary = HierarchicalShapeStyle(level: 1)
  public static let tertiary = HierarchicalShapeStyle(level: 2)
  public static let quaternary = HierarchicalShapeStyle(level: 3)
}

@available(iOS 15.0, *)
extension ShapeStyle where Self == HierarchicalShapeStyle {
  @_alwaysEmitIntoClient
  public static var primary: HierarchicalShapeStyle { HierarchicalShapeStyle.primary }
  @_alwaysEmitIntoClient
  public static var secondary: HierarchicalShapeStyle { HierarchicalShapeStyle.secondary }
  @_alwaysEmitIntoClient
  public static var tertiary: HierarchicalShapeStyle { HierarchicalShapeStyle.tertiary }
  @_alwaysEmitIntoClient
  public static var quaternary: HierarchicalShapeStyle { HierarchicalShapeStyle.quaternary }
}

// MARK: - Buttons

/// A control that runs an action when tapped.
@available(iOS 13.0, *)
public struct Button<Label: View>: View {
  internal var label: Label
  internal var action: @MainActor () -> Void

  @preconcurrency
  nonisolated public init(action: @escaping @MainActor () -> Void, @ViewBuilder label: () -> Label) {
    self.label = label()
    self.action = action
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension Button where Label == Text {
  @preconcurrency
  nonisolated public init(_ titleKey: LocalizedStringKey, action: @escaping @MainActor () -> Void) {
    self.label = Text(titleKey)
    self.action = action
  }
}


/// The prominent bordered style.
@available(iOS 15.0, *)
public struct BorderedProminentButtonStyle: PrimitiveButtonStyle, _CeriseBuiltinButtonStyle {
  public func makeBody(configuration: Configuration) -> some View {
    Button(action: configuration.trigger) { configuration.label }
  }
  nonisolated public init() {}
}

@available(iOS 15.0, *)
extension PrimitiveButtonStyle where Self == BorderedProminentButtonStyle {
  @_alwaysEmitIntoClient
  public static var borderedProminent: BorderedProminentButtonStyle {
    BorderedProminentButtonStyle()
  }
}

// MARK: - Modifiers

@available(iOS 13.0, *)
extension View {
  nonisolated public func padding(_ edges: Edge.Set = .all, _ length: CGFloat? = nil) -> some View {
    modifier(_CerisePadding(edges: edges, length: length))
  }

  nonisolated public func padding(_ length: CGFloat) -> some View {
    modifier(_CerisePadding(edges: .all, length: length))
  }

  /// Pads each edge by its own amount.
  nonisolated public func padding(_ insets: EdgeInsets) -> some View {
    modifier(_CerisePadding(edges: .all, length: nil, edgeInsets: insets))
  }

  nonisolated public func frame(
    width: CGFloat? = nil, height: CGFloat? = nil, alignment: Alignment = .center
  ) -> some View {
    modifier(_CeriseFrame(
      minWidth: nil, idealWidth: width, maxWidth: nil,
      minHeight: nil, idealHeight: height, maxHeight: nil, fixed: true, alignment: alignment))
  }

  nonisolated public func frame(
    minWidth: CGFloat? = nil, idealWidth: CGFloat? = nil, maxWidth: CGFloat? = nil,
    minHeight: CGFloat? = nil, idealHeight: CGFloat? = nil, maxHeight: CGFloat? = nil,
    alignment: Alignment = .center
  ) -> some View {
    modifier(_CeriseFrame(
      minWidth: minWidth, idealWidth: idealWidth, maxWidth: maxWidth,
      minHeight: minHeight, idealHeight: idealHeight, maxHeight: maxHeight,
      fixed: false, alignment: alignment))
  }

  nonisolated public func imageScale(_ scale: Image.Scale) -> some View {
    modifier(_CeriseEnvironmentModifier { $0.imageScale = scale })
  }

  nonisolated public func font(_ font: Font?) -> some View {
    modifier(_CeriseEnvironmentModifier { $0.font = font })
  }

  @available(iOS 15.0, *)
  nonisolated public func foregroundStyle<S: ShapeStyle>(_ style: S) -> some View {
    let resolvable = style as? any _ResolvableStyle
    return modifier(_CeriseEnvironmentModifier { $0.foreground = resolvable })
  }

  @available(iOS 15.0, *)
  nonisolated public func background<S: ShapeStyle>(
    _ style: S, ignoresSafeAreaEdges edges: Edge.Set = .all
  ) -> some View {
    modifier(_CeriseBackground(style: style as? any _ResolvableStyle, ignoredEdges: edges))
  }

  nonisolated public func buttonStyle<S: PrimitiveButtonStyle>(_ style: S) -> some View {
    guard style is _CeriseBuiltinButtonStyle else {
      return modifier(_CeriseEnvironmentModifier { $0.primitiveButtonStyle = style; $0.buttonStyle = nil })
    }
    var prominent = style is BorderedProminentButtonStyle
    var glass = false
    if #available(iOS 26.0, *), style is GlassProminentButtonStyle { prominent = true; glass = true }
    if #available(iOS 26.0, *), style is GlassButtonStyle { glass = true }
    return modifier(_CeriseEnvironmentModifier {
      $0.prominentButtons = prominent; $0.glassButtons = glass
      $0.buttonStyle = nil; $0.primitiveButtonStyle = nil
    })
  }
}

// MARK: - View modifiers

/// A modifier that you apply to a view, producing a different version of
/// it. Declared here rather than in SwiftUICore so that conformances to it
/// in this module are non-resilient for apps, which then link their witness
/// tables directly, as Xcode-built apps do for `_SafeAreaRegionsIgnoringLayout`.
@available(iOS 13.0, *)
@MainActor @preconcurrency
public protocol ViewModifier {
  associatedtype Body: View
  typealias Content = _ViewModifier_Content<Self>
  @ViewBuilder @MainActor @preconcurrency func body(content: Self.Content) -> Self.Body
}

/// The content a view modifier's body receives.
@available(iOS 13.0, *)
public struct _ViewModifier_Content<Modifier: ViewModifier>: View {
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A view with a modifier applied. `View.modifier(_:)` builds it in the app
/// (Apple's is inlinable), so the stored properties are part of the ABI.
@available(iOS 13.0, *)
@frozen
public struct ModifiedContent<Content, Modifier> {
  public var content: Content
  public var modifier: Modifier

  @inlinable
  nonisolated public init(content: Content, modifier: Modifier) {
    self.content = content
    self.modifier = modifier
  }
}

@available(iOS 13.0, *)
extension ModifiedContent: View where Content: View, Modifier: ViewModifier {
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension View {
  @inlinable
  nonisolated public func modifier<T>(_ modifier: T) -> ModifiedContent<Self, T> {
    ModifiedContent(content: self, modifier: modifier)
  }
}

/// Kinds of safe area: the container's and the keyboard's.
@available(iOS 14.0, *)
public struct SafeAreaRegions: OptionSet, Sendable {
  public let rawValue: UInt
  nonisolated public init(rawValue: UInt) { self.rawValue = rawValue }
  public static var container: SafeAreaRegions { SafeAreaRegions(rawValue: 1 << 0) }
  public static var keyboard: SafeAreaRegions { SafeAreaRegions(rawValue: 1 << 1) }
  public static var all: SafeAreaRegions { SafeAreaRegions(rawValue: .max) }
}

/// The modifier `ignoresSafeArea(_:edges:)` applies. Apple's modifier is
/// inlinable, so apps build this struct themselves.
@available(iOS 14.0, *)
@frozen
public struct _SafeAreaRegionsIgnoringLayout: ViewModifier {
  public var regions: SafeAreaRegions
  public var edges: Edge.Set

  @inlinable
  nonisolated public init(regions: SafeAreaRegions, edges: Edge.Set) {
    self.regions = regions
    self.edges = edges
  }

  public typealias Body = Never
  public func body(content: Content) -> Never { _unimplemented() }
}

@available(iOS 14.0, *)
extension View {
  @inlinable
  nonisolated public func ignoresSafeArea(
    _ regions: SafeAreaRegions = .all, edges: Edge.Set = .all
  ) -> some View {
    modifier(_SafeAreaRegionsIgnoringLayout(regions: regions, edges: edges))
  }
}

// MARK: - UIKit integration

/// A proposal for a view's size, either dimension possibly unspecified.
@available(iOS 16.0, *)
public struct ProposedViewSize: Equatable, Sendable {
  public var width: CGFloat?
  public var height: CGFloat?
  nonisolated public init(width: CGFloat?, height: CGFloat?) {
    self.width = width
    self.height = height
  }
  nonisolated public init(_ size: CGSize) { self.init(width: size.width, height: size.height) }
  public static var zero: ProposedViewSize { ProposedViewSize(width: 0, height: 0) }
  public static var unspecified: ProposedViewSize { ProposedViewSize(width: nil, height: nil) }
  public static var infinity: ProposedViewSize {
    ProposedViewSize(width: .infinity, height: .infinity)
  }
}

/// How a platform view takes part in layout. Private to SwiftUI; it
/// appears in UIViewControllerRepresentable's requirements.
@available(iOS 13.0, *)
public struct _PlatformViewRepresentableLayoutOptions: OptionSet, Sendable {
  public let rawValue: Int
  nonisolated public init(rawValue: Int) { self.rawValue = rawValue }
}

/// A description of a platform view's tree, for testing. Private to
/// SwiftUI; it appears in UIViewControllerRepresentable's requirements.
@available(iOS 13.0, *)
public enum _IdentifiedViewTree {
  case empty
}

/// What a UIViewControllerRepresentable's methods receive: its coordinator
/// and the SwiftUI environment.
@available(iOS 13.0, *)
@MainActor @preconcurrency
public struct UIViewControllerRepresentableContext<Representable: UIViewControllerRepresentable> {
  public let coordinator: Representable.Coordinator
  /// The current transaction.
  public var transaction: Transaction { Transaction() }
  /// Environment data that describes the current state of the system.
  public var environment: EnvironmentValues { EnvironmentValues() }
  internal init(coordinator: Representable.Coordinator) { self.coordinator = coordinator }
}

/// A view that shows a UIKit view controller.
@available(iOS 13.0, *)
@MainActor @preconcurrency
public protocol UIViewControllerRepresentable: View where Self.Body == Never {
  associatedtype UIViewControllerType: UIViewController
  associatedtype Coordinator = Void
  typealias Context = UIViewControllerRepresentableContext<Self>
  @MainActor @preconcurrency func makeUIViewController(context: Self.Context) -> Self.UIViewControllerType
  @MainActor @preconcurrency func updateUIViewController(_ uiViewController: Self.UIViewControllerType, context: Self.Context)
  @available(iOS 16.0, *)
  @MainActor @preconcurrency func sizeThatFits(
    _ proposal: ProposedViewSize, uiViewController: Self.UIViewControllerType, context: Self.Context
  ) -> CGSize?
  @MainActor @preconcurrency static func dismantleUIViewController(
    _ uiViewController: Self.UIViewControllerType, coordinator: Self.Coordinator)
  @MainActor @preconcurrency func makeCoordinator() -> Self.Coordinator
  @MainActor @preconcurrency static func _layoutOptions(
    _ provider: Self.UIViewControllerType) -> _PlatformViewRepresentableLayoutOptions
  @MainActor @preconcurrency func _identifiedViewTree(
    in uiViewController: Self.UIViewControllerType) -> _IdentifiedViewTree
}

@available(iOS 13.0, *)
extension UIViewControllerRepresentable where Self.Coordinator == () {
  public func makeCoordinator() -> Self.Coordinator { () }
}

@available(iOS 13.0, *)
extension UIViewControllerRepresentable {
  @available(iOS 16.0, *)
  public func sizeThatFits(
    _ proposal: ProposedViewSize, uiViewController: Self.UIViewControllerType, context: Self.Context
  ) -> CGSize? {
    nil
  }
  public static func dismantleUIViewController(
    _ uiViewController: Self.UIViewControllerType, coordinator: Self.Coordinator
  ) {}
  public static func _layoutOptions(
    _ provider: Self.UIViewControllerType
  ) -> _PlatformViewRepresentableLayoutOptions {
    []
  }
  public func _identifiedViewTree(in uiViewController: Self.UIViewControllerType) -> _IdentifiedViewTree {
    .empty
  }
  nonisolated public static func _makeView(view: _GraphValue<Self>, inputs: _ViewInputs) -> _ViewOutputs {
    _unimplemented()
  }
  nonisolated public static func _makeViewList(view: _GraphValue<Self>, inputs: _ViewListInputs) -> _ViewListOutputs {
    _unimplemented()
  }
  public var body: Never { _unimplemented() }
}

/// Gives a SwiftUI app a UIKit app delegate: SwiftUI creates one of the
/// given class and forwards the application's delegate calls to it.
@available(iOS 14.0, *)
@MainActor @preconcurrency
@propertyWrapper
public struct UIApplicationDelegateAdaptor<DelegateType: NSObject & UIApplicationDelegate>: DynamicProperty {
  nonisolated public init(_ delegateType: DelegateType.Type = DelegateType.self) { _unimplemented() }
  public var wrappedValue: DelegateType { _unimplemented() }
}

// MARK: - State


/// A value that SwiftUI stores for a view and watches for changes.
@available(iOS 13.0, *)
@propertyWrapper
public struct State<Value>: DynamicProperty {
  internal var _box: _StateBox<Value>

  nonisolated public init(wrappedValue value: Value) { self._box = _StateBox(value) }
  nonisolated public init(initialValue value: Value) { self._box = _StateBox(value) }

  public var wrappedValue: Value {
    get { _box.value }
    nonmutating set { _box.set(newValue) }
  }

  public var projectedValue: Binding<Value> {
    let box = _box
    return Binding(get: { box.value }, set: { box.set($0) })
  }
}

@available(iOS 13.0, *)
extension State where Value: ExpressibleByNilLiteral {
  nonisolated public init() { self._box = _StateBox(nil) }
}

@available(iOS 13.0, *)
extension DynamicProperty {
  public mutating func update() {}
}

// MARK: - Apps and scenes


@available(iOS 14.0, *)
extension Never: Scene {}


/// A scene with a window for each of its views.
@available(iOS 14.0, *)
public struct WindowGroup<Content: View>: Scene {
  internal var content: Content

  nonisolated public init(@ViewBuilder content: () -> Content) {
    self.content = content()
  }

  /// What Apple's inlinable initializers call (`init(content:)` from iOS 26,
  /// and those with an id or a title).
  @available(iOS 14.0, *)
  @usableFromInline
  internal init(id: String?, title: Text?, lazyContent: @escaping () -> Content) {
    self.content = lazyContent()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}


@available(iOS 14.0, *)
extension App {
  @MainActor @preconcurrency
  public static func main() {
    _runApp(Self.self)
  }
}

// MARK: - Previews

@available(iOS 17.0, *)
extension Preview {
  nonisolated public init(
    _ name: String? = nil, traits: PreviewTrait<Preview.ViewTraits>...,
    body: @escaping @MainActor () -> any View
  ) {
    self.init(_name: name, _content: { _unimplemented("Preview") })
  }
}

/// Makes a preview of the view the closure returns, which Xcode shows next
/// to the source. banane expands it with its own macro plugin.
///
/// Available from iOS 13, not 17: apps that support earlier iOS versions
/// write previews too (SwiftDraw has `@available(iOS 15.0, *) #Preview { ... }`),
/// and the expansion is a declaration marked available from iOS 17. A macro
/// has no symbol, so this changes nothing in what apps link.
@available(iOS 13.0, *)
@freestanding(declaration)
public macro Preview(
  _ name: String? = nil, @ViewBuilder body: @escaping @MainActor () -> any View
) = #externalMacro(module: "BananePreviewMacros", type: "PreviewMacro")

/// A preview with traits, such as `.sizeThatFitsLayout` or `.landscapeLeft`.
@available(iOS 17.0, *)
@freestanding(declaration)
public macro Preview(
  _ name: String? = nil, traits: PreviewTrait<Preview.ViewTraits>,
  _ additionalTraits: PreviewTrait<Preview.ViewTraits>...,
  @ViewBuilder body: @escaping @MainActor () -> any View
) = #externalMacro(module: "BananePreviewMacros", type: "PreviewMacro")

/// Makes a property in an extension of `EnvironmentValues` (or
/// `Transaction`, `ContainerValues`, `FocusedValues`) an entry with a key of
/// its own, with the property's initial value as the default.
///
/// Like `#Preview`, banane's compiler plugin expands it: a private key type
/// named `__Key_<property>` and accessors that go through that key.
@available(iOS 13.0, *)
@attached(accessor)
@attached(peer, names: prefixed(__Key_))
public macro Entry() = #externalMacro(module: "BananePreviewMacros", type: "EntryMacro")

// MARK: - Views for composition

@available(iOS 13.0, *)
extension AnyView: View {
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension ForEach: View where Content: View {
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension ForEach where Content: View {
  /// Creates an instance that computes views on demand over a given
  /// constant range.
  nonisolated public init(_ data: Data, id: KeyPath<Data.Element, ID>,
              @ViewBuilder content: @escaping (Data.Element) -> Content) {
    self.init(_data: data, content: content)
  }
}

@available(iOS 13.0, *)
extension ForEach where Data == Range<Int>, ID == Int, Content: View {
  /// Creates an instance that computes views on demand over a given
  /// constant range.
  nonisolated public init(_ data: Range<Int>, @ViewBuilder content: @escaping (Int) -> Content) {
    self.init(_data: data, content: content)
  }
}

@available(iOS 13.0, *)
extension ForEach where ID == Data.Element.ID, Content: View, Data.Element: Identifiable {
  /// Creates an instance that uniquely identifies and creates views across
  /// updates based on the identity of the underlying data.
  nonisolated public init(_ data: Data, @ViewBuilder content: @escaping (Data.Element) -> Content) {
    self.init(_data: data, content: content)
  }
}

/// A type that collects multiple instances of a content type into a single
/// unit.
@available(iOS 13.0, *)
public struct Group<Content> {
  internal var content: Content
}

@available(iOS 13.0, *)
extension Group: View where Content: View {
  public typealias Body = Never
  public var body: Never { _unimplemented() }

  /// Creates a group of views.
  nonisolated public init(@ViewBuilder content: () -> Content) {
    self.content = content()
  }
}

/// View content that shows one of two possible children.
@available(iOS 13.0, *)
@frozen
public struct _ConditionalContent<TrueContent, FalseContent> {
  @frozen
  public enum Storage {
    case trueContent(TrueContent)
    case falseContent(FalseContent)
  }

  @usableFromInline
  internal let storage: Storage
}

@available(iOS 13.0, *)
extension _ConditionalContent: View where TrueContent: View, FalseContent: View {
  public typealias Body = Never
  public var body: Never { _unimplemented() }

  @usableFromInline
  internal init(storage: Storage) {
    self.storage = storage
  }
}

@available(iOS 13.0, *)
extension ViewBuilder {
  @_alwaysEmitIntoClient
  public static func buildIf<Content: View>(_ content: Content?) -> Content? { content }

  @_alwaysEmitIntoClient
  public static func buildEither<TrueContent: View, FalseContent: View>(
    first: TrueContent
  ) -> _ConditionalContent<TrueContent, FalseContent> {
    _ConditionalContent(storage: .trueContent(first))
  }

  @_alwaysEmitIntoClient
  public static func buildEither<TrueContent: View, FalseContent: View>(
    second: FalseContent
  ) -> _ConditionalContent<TrueContent, FalseContent> {
    _ConditionalContent(storage: .falseContent(second))
  }

  @_alwaysEmitIntoClient
  public static func buildLimitedAvailability<Content: View>(_ content: Content) -> AnyView {
    AnyView(content)
  }
}

@available(iOS 13.0, *)
extension Optional: View where Wrapped: View {
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

// MARK: - More view modifiers

/// A modifier that hides a view.
@available(iOS 13.0, *)
@frozen
public struct _HiddenModifier: ViewModifier {
  @inlinable nonisolated public init() {}
  public typealias Body = Never
  public func body(content: Content) -> Never { _unimplemented() }
}

/// A modifier that fixes a view at its ideal size.
@available(iOS 13.0, *)
@frozen
public struct _FixedSizeLayout: ViewModifier {
  @usableFromInline internal var horizontal: Bool
  @usableFromInline internal var vertical: Bool

  @inlinable
  nonisolated public init(horizontal: Bool = true, vertical: Bool = true) {
    self.horizontal = horizontal
    self.vertical = vertical
  }

  public typealias Body = Never
  public func body(content: Content) -> Never { _unimplemented() }
}

/// A modifier that layers a view in front of another.
@available(iOS 13.0, *)
@frozen
public struct _OverlayModifier<Overlay: View>: ViewModifier {
  public var overlay: Overlay
  public var alignment: Alignment

  @inlinable
  nonisolated public init(overlay: Overlay, alignment: Alignment = .center) {
    self.overlay = overlay
    self.alignment = alignment
  }

  public typealias Body = Never
  public func body(content: Content) -> Never { _unimplemented() }
}

/// A modifier that runs actions when a view appears and disappears.
@available(iOS 13.0, *)
@frozen
public struct _AppearanceActionModifier: ViewModifier {
  public var appear: (() -> Void)?
  public var disappear: (() -> Void)?

  @inlinable
  nonisolated public init(appear: (() -> Void)? = nil, disappear: (() -> Void)? = nil) {
    self.appear = appear
    self.disappear = disappear
  }

  public typealias Body = Never
  public func body(content: Content) -> Never { _unimplemented() }
}

/// A collection of environment values propagated through a view
/// hierarchy.
@available(iOS 13.0, *)
public struct EnvironmentValues {
  internal var objects: [ObjectIdentifier: AnyObject] = [:]
  nonisolated public init() {}
}

/// A modifier that writes a value into the environment.
@available(iOS 13.0, *)
@frozen
public struct _EnvironmentKeyWritingModifier<Value>: ViewModifier {
  public var keyPath: WritableKeyPath<EnvironmentValues, Value>
  public var value: Value

  @inlinable
  nonisolated public init(keyPath: WritableKeyPath<EnvironmentValues, Value>, value: Value) {
    self.keyPath = keyPath
    self.value = value
  }

  public typealias Body = Never
  public func body(content: Content) -> Never { _unimplemented() }
}

/// A proxy for access to the size and coordinate space of the container
/// view.
@available(iOS 13.0, *)
public struct GeometryProxy {
  internal var _size: CGSize
  /// How far the safe area reaches into the container on each edge.
  internal var _safeAreaInsets = EdgeInsets()

  /// The size of the container view.
  public var size: CGSize { _size }
}

/// A modifier that calls an action when a value derived from the view's
/// geometry changes.
@available(iOS 16.0, *)
public struct _GeometryActionModifier<Value: Equatable>: ViewModifier {
  internal var value: (GeometryProxy) -> Value
  internal var action: (Value) -> Void

  nonisolated public init(value: @escaping (GeometryProxy) -> Value, action: @escaping (Value) -> Void) {
    self.value = value
    self.action = action
  }

  public typealias Body = Never
  public func body(content: Content) -> Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension View {
  /// Hides this view unconditionally.
  @inlinable
  nonisolated public func hidden() -> some View {
    modifier(_HiddenModifier())
  }

  /// Fixes this view at its ideal size in the specified dimensions.
  @inlinable
  nonisolated public func fixedSize(horizontal: Bool, vertical: Bool) -> some View {
    modifier(_FixedSizeLayout(horizontal: horizontal, vertical: vertical))
  }

  /// Fixes this view at its ideal size.
  @inlinable
  nonisolated public func fixedSize() -> some View {
    modifier(_FixedSizeLayout(horizontal: true, vertical: true))
  }

  /// Layers the views that you specify in front of this view.
  @available(iOS 15.0, *)
  @inlinable
  nonisolated public func overlay<V: View>(
    alignment: Alignment = .center, @ViewBuilder content: () -> V
  ) -> some View {
    modifier(_OverlayModifier(overlay: content(), alignment: alignment))
  }

  /// Adds an action to perform before this view appears.
  @inlinable
  nonisolated public func onAppear(perform action: (() -> Void)? = nil) -> some View {
    modifier(_AppearanceActionModifier(appear: action, disappear: nil))
  }

  /// Adds an action to perform after this view disappears.
  @inlinable
  nonisolated public func onDisappear(perform action: (() -> Void)? = nil) -> some View {
    modifier(_AppearanceActionModifier(appear: nil, disappear: action))
  }

  /// Supplies an observable object to a view's hierarchy.
  nonisolated public func environmentObject<T: ObservableObject>(_ object: T) -> some View {
    modifier(_EnvironmentKeyWritingModifier<AnyObject?>(
      keyPath: \EnvironmentValues[_object: ObjectIdentifier(T.self)], value: object))
  }

  /// Adds an action to be performed when a value, created from a geometry
  /// proxy, changes.
  @available(iOS 16.0, *)
  @inlinable
  nonisolated public func onGeometryChange<T: Equatable>(
    for type: T.Type, of transform: @escaping (GeometryProxy) -> T,
    action: @escaping (_ newValue: T) -> Void
  ) -> some View {
    modifier(_GeometryActionModifier(value: transform, action: action))
  }
}

@available(iOS 13.0, *)
extension EnvironmentValues {
  internal subscript(_object id: ObjectIdentifier) -> AnyObject? {
    get { objects[id] }
    set { objects[id] = newValue }
  }
}

// MARK: - Hosting SwiftUI in UIKit

/// Options for how a hosting controller tracks its content's size.
@available(iOS 13.0, *)
public struct UIHostingControllerSizingOptions: OptionSet, Sendable {
  public let rawValue: Int
  nonisolated public init(rawValue: Int) { self.rawValue = rawValue }

  /// The controller tracks its content's ideal size in its preferred
  /// content size.
  public static let preferredContentSize = UIHostingControllerSizingOptions(rawValue: 1 << 0)
  /// The controller's view tracks its content's ideal size in its
  /// intrinsic content size.
  @available(iOS 16.0, *)
  public static var intrinsicContentSize: UIHostingControllerSizingOptions {
    UIHostingControllerSizingOptions(rawValue: 1 << 1)
  }
}

/// A UIKit view controller that manages a SwiftUI view hierarchy.
@available(iOS 13.0, *)
@MainActor @preconcurrency
open class UIHostingController<Content: View>: UIViewController {
  /// The root view of the SwiftUI view hierarchy managed by this view
  /// controller.
  public var rootView: Content {
    didSet { MainActor.assumeIsolated { _host.invalidate() } }
  }

  /// Keeps the root view's state and shows it in this controller's view.
  /// Weak: the host can outlive the controller (its view may still be in a
  /// window), and then shows nothing rather than reading a freed object.
  private lazy var _host: _GraphHost = _GraphHost { [weak self] in self?.rootView }

  open override func loadView() {
    view = _HostingView(host: _host)
  }

  /// Creates a hosting controller object that wraps the specified SwiftUI
  /// view.
  nonisolated public init(rootView: Content) {
    self.rootView = rootView
    super.init(nibName: nil, bundle: nil)
  }

  /// Creates a hosting controller object from an archive and the specified
  /// SwiftUI view.
  nonisolated public init?(coder aDecoder: NSCoder, rootView: Content) {
    self.rootView = rootView
    super.init(coder: aDecoder)
  }

  public required init?(coder aDecoder: NSCoder) {
    _unimplemented("UIHostingController.init(coder:)")
  }

  /// The options for how the hosting controller tracks changes to the size
  /// of its SwiftUI content (iOS 16 and later).
  public var sizingOptions: UIHostingControllerSizingOptions = []

  internal var _safeAreaRegions: UInt = .max

  /// The safe area regions that this view controller adds to its view.
  @available(iOS 16.4, *)
  final public var safeAreaRegions: SafeAreaRegions {
    get { SafeAreaRegions(rawValue: _safeAreaRegions) }
    set { _safeAreaRegions = newValue.rawValue }
  }

  /// Calculates and returns the most appropriate size for the current view.
  public func sizeThatFits(in size: CGSize) -> CGSize { size }
}

@available(iOS 13.0, *)
extension UIColor {
  /// Creates a color object from a SwiftUI color.
  @available(iOS 14.0, *)
  public convenience init(_ color: Color) {
    self.init(red: 0, green: 0, blue: 0, alpha: 1)
  }
}

/// Layout traits of a platform view. Private to SwiftUI; it appears in
/// UIViewRepresentable's requirements.
@available(iOS 13.0, *)
public struct _LayoutTraits: Equatable {
  public static func == (lhs: _LayoutTraits, rhs: _LayoutTraits) -> Bool { true }
}

/// A proposed size. Private to SwiftUI; it appears in
/// UIViewRepresentable's requirements.
@available(iOS 13.0, *)
public struct _ProposedSize: Hashable {
  internal var width: CGFloat?
  internal var height: CGFloat?
}

/// What a UIViewRepresentable's methods receive: its coordinator and the
/// SwiftUI environment.
@available(iOS 13.0, *)
@MainActor @preconcurrency
public struct UIViewRepresentableContext<Representable: UIViewRepresentable> {
  public let coordinator: Representable.Coordinator
  /// The current transaction.
  public var transaction: Transaction { Transaction() }
  /// Environment data that describes the current state of the system.
  public var environment: EnvironmentValues { EnvironmentValues() }
  internal init(coordinator: Representable.Coordinator) { self.coordinator = coordinator }
}

/// A wrapper for a UIKit view that you use to integrate that view into
/// your SwiftUI view hierarchy.
@available(iOS 13.0, *)
@MainActor @preconcurrency
public protocol UIViewRepresentable: View where Self.Body == Never {
  associatedtype UIViewType: UIView
  associatedtype Coordinator = Void
  typealias Context = UIViewRepresentableContext<Self>
  @MainActor @preconcurrency func makeUIView(context: Self.Context) -> Self.UIViewType
  @MainActor @preconcurrency func updateUIView(_ uiView: Self.UIViewType, context: Self.Context)
  @MainActor @preconcurrency static func dismantleUIView(
    _ uiView: Self.UIViewType, coordinator: Self.Coordinator)
  @MainActor @preconcurrency func makeCoordinator() -> Self.Coordinator
  @MainActor @preconcurrency func _overrideSizeThatFits(
    _ size: inout CGSize, in proposedSize: _ProposedSize, uiView: Self.UIViewType)
  @MainActor @preconcurrency func _overrideLayoutTraits(
    _ layoutTraits: inout _LayoutTraits, for uiView: Self.UIViewType)
  @MainActor @preconcurrency static func _modifyBridgedViewInputs(_ inputs: inout _ViewInputs)
  @MainActor @preconcurrency static func _layoutOptions(
    _ provider: Self.UIViewType) -> _PlatformViewRepresentableLayoutOptions
  @available(iOS 16.0, *)
  @MainActor @preconcurrency func sizeThatFits(
    _ proposal: ProposedViewSize, uiView: Self.UIViewType, context: Self.Context) -> CGSize?
  @MainActor @preconcurrency func _identifiedViewTree(
    in uiView: Self.UIViewType) -> _IdentifiedViewTree
}

@available(iOS 13.0, *)
extension UIViewRepresentable where Self.Coordinator == () {
  public func makeCoordinator() -> Self.Coordinator { () }
}

@available(iOS 13.0, *)
extension UIViewRepresentable {
  public static func dismantleUIView(_ uiView: Self.UIViewType, coordinator: Self.Coordinator) {}
  public func _overrideSizeThatFits(
    _ size: inout CGSize, in proposedSize: _ProposedSize, uiView: Self.UIViewType
  ) {}
  public func _overrideLayoutTraits(_ layoutTraits: inout _LayoutTraits, for uiView: Self.UIViewType) {}
  public static func _modifyBridgedViewInputs(_ inputs: inout _ViewInputs) {}
  public static func _layoutOptions(_ provider: Self.UIViewType) -> _PlatformViewRepresentableLayoutOptions {
    []
  }
  @available(iOS 16.0, *)
  public func sizeThatFits(
    _ proposal: ProposedViewSize, uiView: Self.UIViewType, context: Self.Context
  ) -> CGSize? {
    nil
  }
  public func _identifiedViewTree(in uiView: Self.UIViewType) -> _IdentifiedViewTree {
    .empty
  }
  nonisolated public static func _makeView(view: _GraphValue<Self>, inputs: _ViewInputs) -> _ViewOutputs {
    _unimplemented()
  }
  nonisolated public static func _makeViewList(view: _GraphValue<Self>, inputs: _ViewListInputs) -> _ViewListOutputs {
    _unimplemented()
  }
  public var body: Never { _unimplemented() }
}
