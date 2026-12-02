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
