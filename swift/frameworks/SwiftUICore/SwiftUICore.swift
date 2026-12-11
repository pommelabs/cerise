// SwiftUICore: the protocols at the centre of SwiftUI (View, App, Scene,
// ShapeStyle, ...) and the types their requirements name.
//
// On iOS, SwiftUI's core declarations live in SwiftUICore and SwiftUI
// re-exports them; @_originallyDefinedIn keeps their symbols' SwiftUI module
// name. cerise splits them the same way because it decides how apps reach
// conformances: a conformance declared in another module than its protocol
// is resilient, so apps look its witness table up through the conformance
// descriptor (`...Mc`), as an Xcode 27.2 build of conformance's hello-swiftui
// does for `Text: View`, instead of linking the table itself. Everything
// here is linked from SwiftUI.framework, which on iOS re-exports SwiftUICore;
// swift/build.py merges both into SwiftUI.tbd.
//
// Written for cerise from Apple's public documentation; see SwiftUI.swift.

@_spi(Cerise) import DeveloperToolsSupport
import UIKit
// Extensions of these protocols are in SwiftUI.swift: a member's symbol
// names the module its extension is declared in.

/// Graph types SwiftUI uses to build views. Their contents are private to
/// SwiftUI; they appear in View's requirements.
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public struct _GraphValue<Value>: Equatable {
  public static func == (lhs: _GraphValue<Value>, rhs: _GraphValue<Value>) -> Bool { true }
}
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public struct _ViewInputs {}
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public struct _ViewOutputs {}
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public struct _ViewListInputs {}
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public struct _ViewListOutputs {}
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public struct _ViewListCountInputs {}

@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
@MainActor @preconcurrency
public protocol View {
  associatedtype Body: View
  @ViewBuilder @MainActor @preconcurrency var body: Body { get }
  nonisolated static func _makeView(view: _GraphValue<Self>, inputs: _ViewInputs) -> _ViewOutputs
  nonisolated static func _makeViewList(view: _GraphValue<Self>, inputs: _ViewListInputs) -> _ViewListOutputs
  nonisolated static func _viewListCount(inputs: _ViewListCountInputs) -> Int?
}

/// Builds views from the statements of a closure. The builder methods are
/// in SwiftUI (they are emitted into apps, so where they are declared
/// doesn't show in any symbol).
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
@resultBuilder
public struct ViewBuilder {
  @_alwaysEmitIntoClient
  public static func buildBlock<Content: View>(_ content: Content) -> Content { content }
}

/// How to fill or stroke a shape, or color text.
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public protocol ShapeStyle: Sendable {}

/// A type that can appear in a localized string with a printf-style format
/// specifier.
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public protocol _FormatSpecifiable: Equatable {}

/// A value that describes the purpose of a button.
@available(iOS 15.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public struct ButtonRole: Equatable, Sendable {
  internal let _id: Int
  public static let destructive = ButtonRole(_id: 0)
  public static let cancel = ButtonRole(_id: 1)
  @available(iOS 26.0, *) public static let close = ButtonRole(_id: 2)
  @available(iOS 26.0, *) public static let confirm = ButtonRole(_id: 3)
}

/// A style for buttons that defines their whole interaction: the style's
/// body decides when to call the button's action.
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
@MainActor @preconcurrency
public protocol PrimitiveButtonStyle {
  associatedtype Body: View
  typealias Configuration = PrimitiveButtonStyleConfiguration
  @ViewBuilder func makeBody(configuration: Self.Configuration) -> Self.Body
}

/// What a primitive button style is given: the button's label, its role,
/// and a way to perform its action.
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public struct PrimitiveButtonStyleConfiguration {
  /// A view that is the button's label. (SwiftUI makes it a View.)
  public struct Label {
    @_spi(Cerise) public init() {}
  }

  internal let _role: Any?
  internal let _trigger: () -> Void

  @_spi(Cerise) public init(role: Any?, trigger: @escaping () -> Void) {
    _role = role
    _trigger = trigger
  }

  /// The button's role, if it has one.
  @available(iOS 15.0, *)
  public var role: ButtonRole? { _role as? ButtonRole }

  /// The button's label.
  public var label: Label { Label() }

  /// Performs the button's action.
  public func trigger() { _trigger() }
}

/// A type with stored values that SwiftUI updates before a view's body is
/// evaluated.
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public protocol DynamicProperty {
  mutating func update()
}

/// A part of an app's user interface, such as a window.
@available(iOS 14.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
@MainActor @preconcurrency
public protocol Scene {
  associatedtype Body: Scene
  @SceneBuilder @MainActor @preconcurrency var body: Body { get }
}

/// Builds scenes from the statements of a closure.
@available(iOS 14.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
@resultBuilder
public struct SceneBuilder {
  public static func buildBlock<Content: Scene>(_ content: Content) -> Content { content }

  @_alwaysEmitIntoClient
  public static func buildExpression<Content: Scene>(_ content: Content) -> Content { content }
}

/// An app: the type marked @main whose body lists its scenes.
@available(iOS 14.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
@MainActor @preconcurrency
public protocol App {
  associatedtype Body: Scene
  @SceneBuilder @MainActor @preconcurrency var body: Body { get }
  @MainActor @preconcurrency init()
}

// MARK: - Types Xcode-built interfaces name as SwiftUICore's
//
// Swift interfaces that Xcode writes name these `SwiftUICore.Color` and so
// on, so they must be declared here for those interfaces to compile.

/// A color.
///
/// Frozen, one reference: an Xcode 27.2 build of VLC's widget gets a Color
/// back in x0 and releases it with swift_release (size 8, not POD).
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
@frozen
public struct Color: Hashable, Sendable {
  /// What a color holds, shared between copies.
  @usableFromInline
  internal final class _Box: @unchecked Sendable {
    let source: Source
    let opacityFactor: Double
    init(source: Source, opacityFactor: Double) {
      self.source = source
      self.opacityFactor = opacityFactor
    }
  }

  internal var _box: _Box

  public static func == (a: Color, b: Color) -> Bool {
    a.source == b.source && a.opacityFactor == b.opacityFactor
  }

  public func hash(into hasher: inout Hasher) {
    hasher.combine(source)
    hasher.combine(opacityFactor)
  }

  /// Where the color comes from.
  internal enum Source: Hashable, @unchecked Sendable {
    /// One of the standard colors (`.red`, `.primary`, ...), by number.
    case standard(Int)
    /// A color in an asset catalog.
    case named(String, Bundle?)
    /// A UIKit color.
    case uiColor(UIColor)
  }

  internal var source: Source { _box.source }
  internal var opacityFactor: Double {
    get { _box.opacityFactor }
    set { _box = _Box(source: source, opacityFactor: newValue) }
  }

  internal init(source: Source) { self._box = _Box(source: source, opacityFactor: 1) }

  internal init(_value: Int) { self.init(source: .standard(_value)) }

  @available(iOS 17.0, *)
  public init(_ resource: ColorResource) {
    self.init(source: .named(resource._name, resource._bundle))
  }

  public init(_ name: String, bundle: Bundle? = nil) { self.init(source: .named(name, bundle)) }

  /// Creates a color from a UIKit color.
  ///
  /// Disfavored so that `Color(.name)` picks the asset catalog's
  /// `ColorResource` when Xcode's generated asset symbols also declare
  /// `UIColor.name`, as it does with Apple's SDK.
  @available(iOS 15.0, *)
  @_disfavoredOverload
  public init(_ color: UIColor) { self.init(source: .uiColor(color)) }

  /// Creates a color from a UIKit color.
  @available(iOS 15.0, *)
  @_alwaysEmitIntoClient
  public init(uiColor: UIColor) { self.init(uiColor) }

  /// A profile that specifies how to interpret a color value for display.
  public enum RGBColorSpace: Hashable, Sendable {
    /// The extended red, green, blue (sRGB) color space.
    case sRGB
    /// The extended sRGB color space with a linear transfer function.
    case sRGBLinear
    /// The Display P3 color space.
    case displayP3
  }

  /// Creates a constant color from red, green, and blue component values.
  public init(_ colorSpace: Color.RGBColorSpace = .sRGB, red: Double, green: Double, blue: Double, opacity: Double = 1) {
    self.init(source: .uiColor(Color._uiColor(colorSpace, red, green, blue, opacity)))
  }

  /// Creates a constant grayscale color.
  public init(_ colorSpace: Color.RGBColorSpace = .sRGB, white: Double, opacity: Double = 1) {
    self.init(source: .uiColor(Color._uiColor(colorSpace, white, white, white, opacity)))
  }

  internal static func _uiColor(_ space: Color.RGBColorSpace, _ r: Double, _ g: Double, _ b: Double, _ a: Double) -> UIColor {
    // Linear components are converted to sRGB's transfer function.
    func encode(_ c: Double) -> Double {
      guard space == .sRGBLinear else { return c }
      return c <= 0.0031308 ? 12.92 * c : 1.055 * pow(c, 1 / 2.4) - 0.055
    }
    if space == .displayP3 {
      return UIColor(displayP3Red: CGFloat(r), green: CGFloat(g), blue: CGFloat(b), alpha: CGFloat(a))
    }
    return UIColor(red: CGFloat(encode(r)), green: CGFloat(encode(g)), blue: CGFloat(encode(b)), alpha: CGFloat(a))
  }

  public func opacity(_ opacity: Double) -> Color {
    var c = self
    c.opacityFactor *= opacity
    return c
  }

  public static var black: Color { Color(_value: 1) }
  public static var white: Color { Color(_value: 2) }
  public static var gray: Color { Color(_value: 3) }
  public static var red: Color { Color(_value: 4) }
  public static var green: Color { Color(_value: 5) }
  public static var blue: Color { Color(_value: 6) }
  public static var orange: Color { Color(_value: 7) }
  public static var yellow: Color { Color(_value: 8) }
  public static var pink: Color { Color(_value: 9) }
  public static var purple: Color { Color(_value: 10) }
  public static var primary: Color { Color(_value: 11) }
  public static var secondary: Color { Color(_value: 12) }
  public static var clear: Color { Color(_value: 13) }
  @available(iOS 15.0, *)
  public static var mint: Color { Color(_value: 14) }
  @available(iOS 15.0, *)
  public static var teal: Color { Color(_value: 15) }
  @available(iOS 15.0, *)
  public static var cyan: Color { Color(_value: 16) }
  @available(iOS 15.0, *)
  public static var indigo: Color { Color(_value: 17) }
  @available(iOS 15.0, *)
  public static var brown: Color { Color(_value: 18) }
  public static var accentColor: Color { Color(_value: 19) }
}

/// A geometric angle whose value you access in either radians or degrees.
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
@frozen
public struct Angle: Hashable, Comparable, Sendable {
  public var radians: Double
  @inlinable public var degrees: Double {
    get { radians * (180.0 / .pi) }
    set { radians = newValue * (.pi / 180.0) }
  }
  @inlinable public init() { self.init(radians: 0) }
  @inlinable public init(radians: Double) { self.radians = radians }
  @inlinable public init(degrees: Double) { self.init(radians: degrees * (.pi / 180.0)) }
  @inlinable public static func radians(_ radians: Double) -> Angle { Angle(radians: radians) }
  @inlinable public static func degrees(_ degrees: Double) -> Angle { Angle(degrees: degrees) }
  public static let zero = Angle()
  @inlinable public static func < (lhs: Angle, rhs: Angle) -> Bool { lhs.radians < rhs.radians }
}

/// A normalized 2D point in a view's coordinate space.
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public struct UnitPoint: Hashable, Sendable {
  public var x: CGFloat
  public var y: CGFloat

  public init() { self.init(x: 0, y: 0) }

  public init(x: CGFloat, y: CGFloat) {
    self.x = x
    self.y = y
  }

  public static let zero = UnitPoint(x: 0, y: 0)
  public static let center = UnitPoint(x: 0.5, y: 0.5)
  public static let leading = UnitPoint(x: 0, y: 0.5)
  public static let trailing = UnitPoint(x: 1, y: 0.5)
  public static let top = UnitPoint(x: 0.5, y: 0)
  public static let bottom = UnitPoint(x: 0.5, y: 1)
  public static let topLeading = UnitPoint(x: 0, y: 0)
  public static let topTrailing = UnitPoint(x: 1, y: 0)
  public static let bottomLeading = UnitPoint(x: 0, y: 1)
  public static let bottomTrailing = UnitPoint(x: 1, y: 1)
}

/// A type-erased view.
///
/// Frozen, one reference: an Xcode 27.2 build of VLC's widget gets an
/// AnyView back in x0 and retains it with swift_retain (size 8).
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
@frozen
public struct AnyView {
  /// The view, shared between copies.
  @usableFromInline
  internal final class _Box {
    let view: Any
    init(_ view: Any) { self.view = view }
  }

  internal var _box: _Box
  internal var storage: Any { _box.view }

  /// For SwiftUI (cerise's own; not part of Apple's API).
  @_spi(Cerise) public var _storage: Any { storage }

  /// Creates an instance that type-erases a view.
  public init<V: View>(_ view: V) { self._box = _Box(view) }

  /// Creates an instance that type-erases a view, if the value is one.
  public init?(_fromValue value: Any) {
    guard let v = value as? any View else { return nil }
    self._box = _Box(v)
  }

  /// Creates an instance that type-erases a view.
  @_alwaysEmitIntoClient
  public init<V: View>(erasing view: V) { self.init(view) }
}

/// A structure that computes views on demand from an underlying collection
/// of identified data.
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public struct ForEach<Data: RandomAccessCollection, ID: Hashable, Content> {
  /// The collection of underlying identified data.
  public var data: Data
  /// A function to create content on demand using the underlying data.
  public var content: (Data.Element) -> Content

  /// For SwiftUI's initializers (cerise's own; not part of Apple's API).
  @_spi(Cerise) public init(_data: Data, content: @escaping (Data.Element) -> Content) {
    self.data = _data
    self.content = content
  }
}

// MARK: - Resolving colors (cerise's own)

@available(iOS 13.0, *)
extension Color {
  /// The UIKit color this color draws with. `tint` is the app's accent
  /// color, which `.accentColor` stands for.
  @_spi(Cerise) public func _uiColor(tint: UIColor) -> UIColor {
    let base: UIColor
    switch source {
    case .standard(let n): base = Color._standard(n, tint: tint)
    case .named(let name, let bundle):
      base = UIColor(named: name, in: bundle, compatibleWith: nil) ?? .clear
    case .uiColor(let c): base = c
    }
    if opacityFactor == 1 { return base }
    var a: CGFloat = 1
    var w: CGFloat = 0
    if !base.getWhite(&w, alpha: &a) { a = 1 }
    return base.withAlphaComponent(a * CGFloat(opacityFactor))
  }

  private static func _standard(_ n: Int, tint: UIColor) -> UIColor {
    // Apple's documented light-mode values for the system colors.
    func rgb(_ r: Int, _ g: Int, _ b: Int) -> UIColor {
      UIColor(red: CGFloat(r) / 255, green: CGFloat(g) / 255, blue: CGFloat(b) / 255, alpha: 1)
    }
    switch n {
    case 1: return rgb(0, 0, 0)
    case 2: return rgb(255, 255, 255)
    case 3: return rgb(142, 142, 147)
    case 4: return rgb(255, 56, 60)
    case 5: return rgb(52, 199, 89)
    case 6: return rgb(0, 136, 255)
    case 7: return rgb(255, 141, 40)
    case 8: return rgb(255, 204, 0)
    case 9: return rgb(255, 45, 85)
    case 10: return rgb(203, 48, 224)
    case 11: return rgb(0, 0, 0)
    case 12: return UIColor(red: 60 / 255, green: 60 / 255, blue: 67 / 255, alpha: 0.6)
    case 13: return UIColor(white: 0, alpha: 0)
    case 14: return rgb(0, 200, 179)
    case 15: return rgb(0, 195, 208)
    case 16: return rgb(0, 192, 232)
    case 17: return rgb(97, 85, 245)
    case 18: return rgb(172, 127, 94)
    default: return tint
    }
  }
}

/// A two-way connection to a value stored elsewhere. In SwiftUICore, as on
/// iOS, where Swift interfaces name it `SwiftUICore.Binding`.
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
@propertyWrapper
@dynamicMemberLookup
public struct Binding<Value> {
  internal var get: () -> Value
  internal var set: (Value) -> Void

  public init(get: @escaping () -> Value, set: @escaping (Value) -> Void) {
    self.get = get
    self.set = set
  }

  public static func constant(_ value: Value) -> Binding<Value> {
    Binding(get: { value }, set: { _ in })
  }

  public var wrappedValue: Value {
    get { get() }
    nonmutating set { set(newValue) }
  }

  public var projectedValue: Binding<Value> { self }

  /// A binding from its projected value, for `$name` closure parameters.
  public init(projectedValue: Binding<Value>) { self = projectedValue }

  public subscript<Subject>(dynamicMember keyPath: WritableKeyPath<Value, Subject>) -> Binding<Subject> {
    let base = self
    return Binding<Subject>(
      get: { base.wrappedValue[keyPath: keyPath] },
      set: { base.wrappedValue[keyPath: keyPath] = $0 })
  }
}
