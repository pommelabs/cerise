// cerise's SwiftUI runtime: how views become layout nodes.
//
// Written for cerise; none of this is Apple's API, and none of it reaches
// the SDK's interface (everything here is internal). Apple's SwiftUI keeps
// an attribute graph that updates only what changed. cerise's is simpler:
// every update evaluates the whole view tree again into a tree of layout
// nodes (Layout.swift), lays it out and replaces the UIKit views that show
// it (Hosting.swift). What persists between updates is the storage of
// `@State` properties, kept by the host and matched to views by their
// position in the tree.

import UIKit
@_spi(Cerise) import SwiftUICore
@_spi(Cerise) import DeveloperToolsSupport

// MARK: - Environment

/// The values a view inherits from the views around it.
@available(iOS 13.0, *)
struct _Environment {
  var font: Font? = nil
  var foreground: (any _ResolvableStyle)? = nil
  var imageScale: Image.Scale = .medium
  var prominentButtons = false
  var values = EnvironmentValues()

  /// The app's accent color: its asset catalog's AccentColor, as Xcode
  /// sets it, or system blue.
  static let accentColor: UIColor =
    UIColor(named: "AccentColor") ?? UIColor(red: 0, green: 136 / 255, blue: 1, alpha: 1)

  var tint: UIColor { Self.accentColor }

  var foregroundColor: UIColor {
    foreground?._resolve(self) ?? UIColor(red: 0, green: 0, blue: 0, alpha: 1)
  }

  var uiFont: UIFont { (font ?? .body)._uiFont }
}

/// A shape style cerise can turn into a UIKit color.
@available(iOS 13.0, *)
protocol _ResolvableStyle: Sendable {
  func _resolve(_ env: _Environment) -> UIColor
}

@available(iOS 13.0, *)
extension Color: _ResolvableStyle {
  func _resolve(_ env: _Environment) -> UIColor { _uiColor(tint: env.tint) }
}

@available(iOS 15.0, *)
extension TintShapeStyle: _ResolvableStyle {
  func _resolve(_ env: _Environment) -> UIColor { env.tint }
}

@available(iOS 15.0, *)
extension HierarchicalShapeStyle: _ResolvableStyle {
  func _resolve(_ env: _Environment) -> UIColor {
    // The primary level is the current foreground style; each level after
    // it is more transparent, as in Apple's label colors.
    let base = env.foreground.map { $0._resolve(env) } ?? UIColor(red: 0, green: 0, blue: 0, alpha: 1)
    if level == 0 { return base }
    let alpha: [CGFloat] = [1, 0.6, 0.3, 0.18]
    var w: CGFloat = 0
    var a: CGFloat = 1
    if !base.getWhite(&w, alpha: &a) { a = 1 }
    return base.withAlphaComponent(a * alpha[min(Int(level), 3)])
  }
}

@available(iOS 13.0, *)
extension Font {
  /// The text style's size and weight at the default Dynamic Type size,
  /// from Apple's Human Interface Guidelines.
  var _uiFont: UIFont {
    let (size, weight): (CGFloat, UIFont.Weight) = switch style {
    case 0: (34, .regular)
    case 1: (28, .regular)
    case 2: (22, .regular)
    case 3: (20, .regular)
    case 4: (17, .semibold)
    case 5: (15, .regular)
    case 7: (16, .regular)
    case 8: (13, .regular)
    case 9: (12, .regular)
    default: (17, .regular)
    }
    return UIFont.systemFont(ofSize: size, weight: weight)
  }
}

// MARK: - Building nodes

/// A view that cerise builds nodes for itself, instead of through its body.
@available(iOS 13.0, *)
protocol _PrimitiveView {
  @MainActor func _nodes(_ ctx: _BuildContext) -> [_Node]
}

/// A modifier that cerise applies itself.
@available(iOS 13.0, *)
protocol _PrimitiveModifier {
  /// The nodes for `content` (built in the context passed to it) with the
  /// modifier applied.
  @MainActor func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node]
}

/// Where in the view tree a view is being built, and what it inherits.
@available(iOS 13.0, *)
struct _BuildContext {
  unowned let host: _GraphHost
  var env: _Environment
  /// The view's position in the tree, for matching its state between
  /// updates.
  var path: String

  func child(_ component: String) -> _BuildContext {
    var c = self
    c.path += "/" + component
    return c
  }
}

/// The nodes for `view`.
@available(iOS 13.0, *)
@MainActor
func _buildNodes<V: View>(_ view: V, _ ctx: _BuildContext) -> [_Node] {
  if let p = view as? any _PrimitiveView {
    return p._nodes(ctx)
  }
  if V.Body.self == Never.self {
    _unimplemented("\(V.self) (a view without a body)")
  }
  var v = view
  ctx.host.attachState(to: &v, path: ctx.path)
  let body = v.body
  return _buildNodes(body, ctx.child("\(type(of: body))"))
}

/// The nodes for a view whose type is only known at run time.
@available(iOS 13.0, *)
@MainActor
func _buildNodes(any view: Any, _ ctx: _BuildContext) -> [_Node] {
  guard let v = view as? any View else { return [] }
  return _buildNodes(v, ctx)
}

/// One node for `view`: its nodes, stacked vertically if there are several,
/// as a view list is where SwiftUI expects one view.
@available(iOS 13.0, *)
@MainActor
func _buildNode<V: View>(_ view: V, _ ctx: _BuildContext) -> _Node {
  _single(_buildNodes(view, ctx))
}

@available(iOS 13.0, *)
@MainActor
func _single(_ nodes: [_Node]) -> _Node {
  nodes.count == 1 ? nodes[0] : _StackNode(axis: .vertical, alignment: 1, spacing: nil, children: nodes)
}

// MARK: - State

/// A `@State` property's storage, which the host keeps between updates.
@available(iOS 13.0, *)
final class _StateBox<Value> {
  var value: Value
  weak var host: _GraphHost?

  init(_ value: Value) { self.value = value }

  func set(_ newValue: Value) {
    value = newValue
    let host = self.host
    _onMainActor { host?.invalidate() }
  }
}

/// Runs `body`, which must be on the main thread, from code the compiler
/// can't prove is: `State`'s setter is nonisolated, as Apple's is, but
/// apps call it from their views' main-actor code. (Checking at run time
/// would need the concurrency runtime, which cerise doesn't build yet.)
func _onMainActor(_ body: @escaping @MainActor () -> Void) {
  unsafeBitCast(body, to: (() -> Void).self)()
}

/// A property whose storage the host keeps (`State`).
@available(iOS 13.0, *)
protocol _HostedProperty {
  /// Replaces the property's storage at `pointer` with `kept`, the
  /// storage from the previous update, or returns its own to keep.
  static func _attach(_ pointer: UnsafeMutableRawPointer, kept: AnyObject?, host: _GraphHost) -> AnyObject
}

@available(iOS 13.0, *)
extension State: _HostedProperty {
  static func _attach(_ pointer: UnsafeMutableRawPointer, kept: AnyObject?, host: _GraphHost) -> AnyObject {
    let state = pointer.assumingMemoryBound(to: State<Value>.self)
    if let kept = kept as? _StateBox<Value> {
      state.pointee._box = kept
    }
    state.pointee._box.host = host
    return state.pointee._box
  }
}

// MARK: - Primitive views

@available(iOS 13.0, *)
extension EmptyView: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { [] }
}

@available(iOS 13.0, *)
extension TupleView: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    // The tuple's elements are views; reflection lists them.
    Mirror(reflecting: value).children.enumerated().flatMap { i, child in
      _buildNodes(any: child.value, ctx.child("\(i)"))
    }
  }
}

@available(iOS 13.0, *)
extension Group: _PrimitiveView where Content: View {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _buildNodes(content, ctx) }
}

@available(iOS 13.0, *)
extension Optional: _PrimitiveView where Wrapped: View {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    switch self {
    case .some(let v): _buildNodes(v, ctx.child("some"))
    case .none: []
    }
  }
}

@available(iOS 13.0, *)
extension _ConditionalContent: _PrimitiveView where TrueContent: View, FalseContent: View {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    switch storage {
    case .trueContent(let v): _buildNodes(v, ctx.child("true"))
    case .falseContent(let v): _buildNodes(v, ctx.child("false"))
    }
  }
}

@available(iOS 13.0, *)
extension AnyView: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    _buildNodes(any: _storage, ctx.child("\(type(of: _storage))"))
  }
}

@available(iOS 13.0, *)
extension ForEach: _PrimitiveView where Content: View {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    data.enumerated().flatMap { i, element in _buildNodes(content(element), ctx.child("\(i)")) }
  }
}

@available(iOS 13.0, *)
extension VStack: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    [_StackNode(axis: .vertical, alignment: alignment.key, spacing: spacing,
                children: _buildNodes(content, ctx))]
  }
}

@available(iOS 13.0, *)
extension Text: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    var env = ctx.env
    if let font { env.font = font }
    let color = foreground?._resolve(env) ?? env.foregroundColor
    return [_TextNode(string: _string, font: env.uiFont, color: color)]
  }
}

@available(iOS 13.0, *)
extension Image: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    switch source {
    case .named(let name, let bundle):
      return [_ImageNode(image: UIImage(named: name, in: bundle, compatibleWith: nil))]
    case .system(let name):
      // SF Symbols are Apple's, so cerise draws a stand-in the size of a
      // symbol in the current font: a circle in the foreground color.
      let scale: CGFloat = switch ctx.env.imageScale {
      case .small: 0.78
      case .medium: 1
      case .large: 1.29
      }
      let side = (ctx.env.uiFont.pointSize * scale).rounded()
      return [_SymbolNode(name: name, side: side, color: ctx.env.foregroundColor)]
    }
  }
}

@available(iOS 13.0, *)
extension Color: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    [_ColorNode(color: _uiColor(tint: ctx.env.tint))]
  }
}

@available(iOS 13.0, *)
extension Button: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    var env = ctx.env
    let prominent = env.prominentButtons
    if prominent {
      env.foreground = Color(UIColor(red: 1, green: 1, blue: 1, alpha: 1))
    } else if env.foreground == nil {
      env.foreground = TintShapeStyle()
    }
    var inner = ctx
    inner.env = env
    let label = _buildNode(self.label, inner.child("label"))
    return [_ButtonNode(label: label, action: action, prominent: prominent ? ctx.env.tint : nil)]
  }
}

@available(iOS 13.0, *)
extension ModifiedContent: _PrimitiveView where Content: View, Modifier: ViewModifier {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    let content = self.content
    if let m = modifier as? any _PrimitiveModifier {
      return m._apply(ctx) { _buildNodes(content, $0.child("content")) }
    }
    _unimplemented("the modifier \(Modifier.self)")
  }
}

// MARK: - Primitive modifiers

/// `padding(_:_:)`.
@available(iOS 13.0, *)
struct _CerisePadding: ViewModifier, _PrimitiveModifier {
  var edges: Edge.Set
  var length: CGFloat?
  typealias Body = Never
  func body(content: Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    // Apple's default padding is 16 points on iPhone.
    let l = length ?? 16
    let insets = UIEdgeInsets(
      top: edges.contains(.top) ? l : 0, left: edges.contains(.leading) ? l : 0,
      bottom: edges.contains(.bottom) ? l : 0, right: edges.contains(.trailing) ? l : 0)
    return [_PaddingNode(insets: insets, child: _single(content(ctx)))]
  }
}

/// `frame(width:height:alignment:)` and `frame(minWidth:...)`.
@available(iOS 13.0, *)
struct _CeriseFrame: ViewModifier, _PrimitiveModifier {
  var minWidth: CGFloat?, idealWidth: CGFloat?, maxWidth: CGFloat?
  var minHeight: CGFloat?, idealHeight: CGFloat?, maxHeight: CGFloat?
  var fixed: Bool
  var alignment: Alignment
  typealias Body = Never
  func body(content: Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    [_FrameNode(
      width: (minWidth, idealWidth, maxWidth), height: (minHeight, idealHeight, maxHeight),
      fixed: fixed, alignment: alignment, child: _single(content(ctx)))]
  }
}

/// `background(_:ignoresSafeAreaEdges:)` with a shape style.
@available(iOS 13.0, *)
struct _CeriseBackground: ViewModifier, _PrimitiveModifier {
  var style: (any _ResolvableStyle)?
  var ignoredEdges: Edge.Set
  typealias Body = Never
  func body(content: Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    let color = style?._resolve(ctx.env) ?? UIColor(white: 0, alpha: 0)
    return [_BackgroundNode(color: color, ignoredEdges: ignoredEdges, child: _single(content(ctx)))]
  }
}

/// Modifiers that change what the content inherits: `font(_:)`,
/// `foregroundStyle(_:)`, `imageScale(_:)`, `buttonStyle(_:)`.
@available(iOS 13.0, *)
struct _CeriseEnvironmentModifier: ViewModifier, _PrimitiveModifier {
  var change: (inout _Environment) -> Void
  typealias Body = Never
  func body(content: Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    var c = ctx
    change(&c.env)
    return content(c)
  }
}

@available(iOS 13.0, *)
extension _EnvironmentKeyWritingModifier: _PrimitiveModifier {
  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    var c = ctx
    c.env.values[keyPath: keyPath] = value
    return content(c)
  }
}

@available(iOS 13.0, *)
extension _SafeAreaRegionsIgnoringLayout: _PrimitiveModifier {
  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    [_SafeAreaIgnoringNode(edges: edges, child: _single(content(ctx)))]
  }
}

@available(iOS 13.0, *)
extension _HiddenModifier: _PrimitiveModifier {
  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    [_HiddenNode(child: _single(content(ctx)))]
  }
}

@available(iOS 13.0, *)
extension _OverlayModifier: _PrimitiveModifier {
  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    let base = _single(content(ctx))
    let over = _buildNode(overlay, ctx.child("overlay"))
    return [_OverlayNode(child: base, overlay: over, alignment: alignment)]
  }
}

@available(iOS 13.0, *)
extension _AppearanceActionModifier: _PrimitiveModifier {
  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    if let appear { ctx.host.onAppear(path: ctx.path, appear) }
    return content(ctx)
  }
}
