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

import DeveloperToolsSupport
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

/// A style for buttons that defines their whole interaction.
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public protocol PrimitiveButtonStyle {}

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
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public struct Color: Hashable, Sendable {
  internal let value: Int

  internal init(_value: Int) { self.value = _value }

  @available(iOS 17.0, *)
  public init(_ resource: ColorResource) { self.value = 0 }

  public init(_ name: String, bundle: Bundle? = nil) { self.value = 0 }

  /// Creates a color from a UIKit color.
  ///
  /// Disfavored so that `Color(.name)` picks the asset catalog's
  /// `ColorResource` when Xcode's generated asset symbols also declare
  /// `UIColor.name`, as it does with Apple's SDK.
  @available(iOS 15.0, *)
  @_disfavoredOverload
  public init(_ color: UIColor) { self.value = 0 }

  /// Creates a color from a UIKit color.
  @available(iOS 15.0, *)
  @_alwaysEmitIntoClient
  public init(uiColor: UIColor) { self.init(uiColor) }

  public func opacity(_ opacity: Double) -> Color { self }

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
@available(iOS 13.0, *)
@_originallyDefinedIn(module: "SwiftUI", iOS 18.0)
public struct AnyView {
  internal var storage: Any

  /// Creates an instance that type-erases a view.
  public init<V: View>(_ view: V) { self.storage = view }

  /// Creates an instance that type-erases a view, if the value is one.
  public init?(_fromValue value: Any) {
    guard let v = value as? any View else { return nil }
    self.storage = v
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
