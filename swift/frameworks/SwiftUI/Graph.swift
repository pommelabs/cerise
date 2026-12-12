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
@_spi(Reflection) import Swift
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
  /// Whether buttons are drawn as glass (`.glass`, `.glassProminent`).
  var glassButtons = false
  /// `controlSize(_:)`.
  var controlSize: ControlSize = .regular
  /// `buttonBorderShape(_:)`, for bordered and glass buttons.
  var buttonBorderShape: ButtonBorderShape.Kind = .automatic
  var bold = false
  var textAlignment: TextAlignment = .leading
  var values = EnvironmentValues()
  /// The custom button style (`buttonStyle(_:)` with a ButtonStyle).
  var buttonStyle: (any ButtonStyle)? = nil
  var primitiveButtonStyle: (any PrimitiveButtonStyle)? = nil
  /// The custom toggle style.
  var toggleStyle: (any ToggleStyle)? = nil
  /// `labelStyle(_:)`.
  var labelStyle: (any LabelStyle)? = nil
  /// `menuStyle(_:)`.
  var menuStyle: (any MenuStyle)? = nil

  /// The app's accent color: its asset catalog's AccentColor, as Xcode
  /// sets it, or system blue.
  static let accentColor: UIColor =
    UIColor(named: "AccentColor") ?? UIColor(red: 0, green: 136 / 255, blue: 1, alpha: 1)

  /// The style `tint(_:)` set, if any.
  var tintStyle: (any _ResolvableStyle)? = nil

  /// The tint: the style `tint(_:)` set, resolved, or the accent color.
  var tint: UIColor {
    guard let style = tintStyle else { return Self.accentColor }
    var outer = self
    outer.tintStyle = nil
    return style._resolve(outer)
  }

  var foregroundColor: UIColor {
    foreground?._resolve(self) ?? UIColor(red: 0, green: 0, blue: 0, alpha: 1)
  }

  var uiFont: UIFont { (font ?? .body)._uiFont }

  /// The font for text, with `bold` and `italic` applied.
  func uiFont(bold: Bool, italic: Bool) -> UIFont {
    let base = uiFont
    var traits = base.fontDescriptor.symbolicTraits
    if bold || self.bold { traits.insert(.traitBold) }
    if italic { traits.insert(.traitItalic) }
    guard traits != base.fontDescriptor.symbolicTraits,
          let d = base.fontDescriptor.withSymbolicTraits(traits) else { return base }
    return UIFont(descriptor: d, size: base.pointSize)
  }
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
    // A text style's size and weight, from Apple's Human Interface
    // Guidelines; `weight(_:)` and a design apply to either kind of font.
    let (size, styleWeight): (CGFloat, UIFont.Weight) = if let size { (size, .regular) } else {
      switch style {
      case 0: (34, .regular)
      case 1: (28, .regular)
      case 2: (22, .regular)
      case 3: (20, .regular)
      case 4: (17, .semibold)
      case 5: (15, .regular)
      case 7: (16, .regular)
      case 8: (13, .regular)
      case 9: (12, .regular)
      case 10: (11, .regular)
      default: (17, .regular)
      }
    }
    let w = weight.map { UIFont.Weight(rawValue: $0.value) } ?? styleWeight
    let font = UIFont.systemFont(ofSize: size, weight: w)
    let systemDesign: UIFontDescriptor.SystemDesign? = switch design {
    case .serif: .serif
    case .rounded: .rounded
    case .monospaced: .monospaced
    default: nil
    }
    if let systemDesign, let d = font.fontDescriptor.withDesign(systemDesign) {
      return UIFont(descriptor: d, size: size)
    }
    return font
  }

  /// The distance from one baseline to the next that a text style sets,
  /// from Apple's Human Interface Guidelines: a little more than the
  /// font's own line height. Fonts of a fixed size use their line height.
  var _styleLineHeight: CGFloat? {
    guard size == nil else { return nil }
    return switch style {
    case 0: 41
    case 1: 34
    case 2: 28
    case 3: 25
    case 4, 6: 22
    case 5: 20
    case 7: 21
    case 8: 18
    case 9: 16
    case 10: 13
    default: 22
    }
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
  /// Strong, not unowned: closures a view keeps (actions, subscriptions)
  /// can outlive the host that built them, and must not crash when called.
  let host: _GraphHost
  var env: _Environment
  /// The view's position in the tree, for matching its state between
  /// updates.
  var path: String
  /// The content of the custom view modifiers (and button and toggle
  /// styles) being built, innermost last: `_ViewModifier_Content` and the
  /// styles' configuration labels build the last one.
  var contents: [(_BuildContext) -> [_Node]] = []
  /// Where `toolbar(_:)` puts its items: the bar of the navigation view
  /// being built, if any.
  var toolbar: _ToolbarItems? = nil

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
  if let r = view as? any UIViewRepresentable {
    return [_platformNode(r, ctx)]
  }
  if let r = view as? any UIViewControllerRepresentable {
    return [_platformNode(r, ctx)]
  }
  if V.Body.self == Never.self {
    _unimplemented("\(V.self) (a view without a body)")
  }
  var v = view
  _injectEnvironment(into: &v, ctx.env.values)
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
    // `State`'s setter is nonisolated, as Apple's is, but apps call it
    // from their views' main-actor code.
    MainActor.assumeIsolated { host?.invalidate() }
  }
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

/// A property that reads the environment (`Environment`).
@available(iOS 13.0, *)
protocol _EnvironmentReading {
  static func _read(_ pointer: UnsafeMutableRawPointer, _ values: EnvironmentValues)
}

@available(iOS 13.0, *)
extension Environment: _EnvironmentReading {
  static func _read(_ pointer: UnsafeMutableRawPointer, _ values: EnvironmentValues) {
    pointer.assumingMemoryBound(to: Environment<Value>.self).pointee.values = values
  }
}

/// Gives `view`'s `@Environment` properties the environment it is built in.
@available(iOS 13.0, *)
func _injectEnvironment<V>(into view: inout V, _ values: EnvironmentValues) {
  withUnsafeMutableBytes(of: &view) { bytes in
    guard let base = bytes.baseAddress else { return }
    _ = _forEachField(of: V.self, options: [.ignoreUnknown]) { _, offset, type, _ in
      if let reading = type as? any _EnvironmentReading.Type {
        reading._read(base + offset, values)
      }
      return true
    }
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
extension HStack: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    [_StackNode(axis: .horizontal, alignment: alignment.key, spacing: spacing,
                children: _buildNodes(content, ctx))]
  }
}

@available(iOS 13.0, *)
extension ZStack: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    [_ZStackNode(alignment: alignment, children: _buildNodes(content, ctx))]
  }
}

/// A shape fills the space it is offered with the foreground style.
@available(iOS 13.0, *)
@MainActor
func _shapeNodes<S: Shape>(_ shape: S, _ ctx: _BuildContext) -> [_Node] {
  [_ShapeNode(path: { shape.path(in: $0).cgPath }, color: ctx.env.foregroundColor)]
}

@available(iOS 13.0, *)
extension Rectangle: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _shapeNodes(self, ctx) }
}

@available(iOS 14.0, *)
extension ContainerRelativeShape: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _shapeNodes(self, ctx) }
}

@available(iOS 15.0, *)
extension Material: _ResolvableStyle {
  func _resolve(_ env: _Environment) -> UIColor {
    // cerise doesn't blur; a material is a translucent light gray, more
    // opaque the thicker it is.
    UIColor(white: 0.97, alpha: 0.35 + 0.15 * CGFloat(_thickness))
  }
}

@available(iOS 13.0, *)
extension Text: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    var env = ctx.env
    if let font { env.font = font }
    let color = foreground?._resolve(env) ?? env.foregroundColor
    let font = env.uiFont(bold: style.bold, italic: style.italic)
    var attributed: NSAttributedString?
    if !_runs.isEmpty {
      let m = NSMutableAttributedString()
      for run in _runs {
        var attributes: [NSAttributedString.Key: Any] = [:]
        if let c = run.color { attributes[.foregroundColor] = c._resolve(env) }
        if run.underline { attributes[.underlineStyle] = NSUnderlineStyle.single.rawValue }
        m.append(NSAttributedString(string: run.string, attributes: attributes))
      }
      attributed = m
    }
    // A text style spaces its lines further apart than the font alone
    // would, but adds nothing after the last line.
    let lineSpacing = ((env.font ?? .body)._styleLineHeight).map { max(0, $0 - font.lineHeight) } ?? 0
    return [_TextNode(string: _string, font: font, color: color, alignment: env.textAlignment,
                      attributed: attributed, lineSpacing: lineSpacing)]
  }
}

@available(iOS 13.0, *)
extension Image: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    // A template image is drawn in the foreground style, as SwiftUI does
    // for `renderingMode(.template)` and for template images.
    func node(_ image: UIImage?) -> _Node {
      let template = _template ?? (image?.renderingMode == .alwaysTemplate)
      let tint = template ? ctx.env.foregroundColor : nil
      var gradient: (stops: [(UIColor, CGFloat)], start: UnitPoint, end: UnitPoint)?
      if template, let g = ctx.env.foreground as? LinearGradient {
        gradient = (g.gradient.stops.map { ($0.color._resolve(ctx.env), $0.location) }, g.startPoint, g.endPoint)
      }
      return _ImageNode(image: image, resizable: _resizable, tint: tint, gradient: gradient)
    }
    switch source {
    case .named(let name, let bundle):
      return [node(UIImage(named: name, in: bundle, compatibleWith: nil))]
    case .uiImage(let image):
      return [node(image)]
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
    if let style = ctx.env.primitiveButtonStyle {
      return _primitiveStyledButtonNodes(style, label: label, action: action, ctx)
    }
    if let style = ctx.env.buttonStyle {
      return _styledButtonNodes(style, label: label, action: action, ctx)
    }
    var env = ctx.env
    let prominent = env.prominentButtons
    // A prominent button's label is white unless a foreground style says
    // otherwise, as `.foregroundStyle` on the button does in SwiftUI.
    if prominent, env.foreground == nil {
      env.foreground = Color(UIColor(red: 1, green: 1, blue: 1, alpha: 1))
    } else if env.foreground == nil, env.glassButtons {
      env.foreground = Color(UIColor(red: 0, green: 0, blue: 0, alpha: 1))
    } else if env.foreground == nil {
      env.foreground = TintShapeStyle()
    }
    var inner = ctx
    inner.env = env
    let label = _buildNode(self.label, inner.child("label"))
    guard env.glassButtons else {
      return [_ButtonNode(label: label, action: action, prominent: prominent ? ctx.env.tint : nil)]
    }
    return [_ButtonNode(label: label, action: action, prominent: nil,
                        glass: _ButtonNode.Glass(tint: prominent ? ctx.env.tint : nil,
                                                 large: ctx.env.controlSize != .regular
                                                   && ctx.env.controlSize != .small
                                                   && ctx.env.controlSize != .mini,
                                                 shape: ctx.env.buttonBorderShape))]
  }
}

@available(iOS 13.0, *)
extension ModifiedContent: _PrimitiveView where Content: View, Modifier: ViewModifier {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    let content = self.content
    if let m = modifier as? any _PrimitiveModifier {
      return m._apply(ctx) { _buildNodes(content, $0.child("content")) }
    }
    if let effect = modifier as? any GeometryEffect {
      // A geometry effect has no body: it moves its content by the
      // transform it gives for the size the content is placed at.
      let child = _single(_buildNodes(content, ctx.child("content")))
      return [_GeometryEffectNode(child: child) { effect.effectValue(size: $0) }]
    }
    // A custom modifier: its body, with its content standing for the view
    // it modifies.
    var m = modifier
    _injectEnvironment(into: &m, ctx.env.values)
    ctx.host.attachState(to: &m, path: ctx.path + "/modifier")
    let body = m.body(content: _ViewModifier_Content<Modifier>())
    var c = ctx.child("\(type(of: body))")
    c.contents.append { _buildNodes(content, $0.child("content")) }
    return _buildNodes(body, c)
  }
}

@available(iOS 13.0, *)
extension _ViewModifier_Content: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _buildContent(ctx) }
}

/// The nodes of the innermost content being built (see
/// `_BuildContext.contents`), built in the context it was made in, but
/// with what the modifier changed in the environment.
@available(iOS 13.0, *)
@MainActor
func _buildContent(_ ctx: _BuildContext) -> [_Node] {
  guard let build = ctx.contents.last else { return [] }
  var c = ctx
  c.contents.removeLast()
  return build(c)
}

// MARK: - Primitive modifiers

/// `padding(_:_:)`.
@available(iOS 13.0, *)
struct _CerisePadding: ViewModifier, _PrimitiveModifier {
  var edges: Edge.Set
  var length: CGFloat?
  /// `padding(_ insets:)`'s own amount for each edge.
  var edgeInsets: EdgeInsets? = nil
  typealias Body = Never
  func body(content: Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    // Apple's default padding is 16 points on iPhone.
    let l = length ?? 16
    let insets = edgeInsets.map {
      UIEdgeInsets(top: $0.top, left: $0.leading, bottom: $0.bottom, right: $0.trailing)
    } ?? UIEdgeInsets(
      top: edges.contains(.top) ? l : 0, left: edges.contains(.leading) ? l : 0,
      bottom: edges.contains(.bottom) ? l : 0, right: edges.contains(.trailing) ? l : 0)
    return [_PaddingNode(insets: insets, child: _single(content(ctx)))]
  }
}

@available(iOS 13.0, *)
extension _FixedSizeLayout: _PrimitiveModifier {
  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    [_FixedSizeNode(horizontal: horizontal, vertical: vertical, child: _single(content(ctx)))]
  }
}

/// Accessibility attachments change nothing that is drawn.
@available(iOS 13.0, *)
extension _AccessibilityAttachmentModifier: _PrimitiveModifier {
  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    content(ctx)
  }
}

/// `onGeometryChange(for:of:action:)`: calls the action with the value
/// once the content is placed, and again whenever the value changes.
@available(iOS 16.0, *)
extension _GeometryActionModifier: _PrimitiveModifier {
  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    let host = ctx.host, key = ctx.path, value = self.value, action = self.action
    return [_GeometryNode(child: _single(content(ctx))) { size in
      let v = value(GeometryProxy(_size: size))
      if let old = host.geometryValues[key] as? Value, old == v { return }
      host.geometryValues[key] = v
      // After layout, as SwiftUI does: the action may change state.
      DispatchQueue.main.async { MainActor.assumeIsolated { action(v) } }
    }]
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

/// `opacity(_:)`.
@available(iOS 13.0, *)
struct _CeriseOpacity: ViewModifier, _PrimitiveModifier {
  var opacity: Double
  typealias Body = Never
  func body(content: Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    [_LayerNode(alpha: CGFloat(opacity), clip: nil, child: _single(content(ctx)))]
  }
}

/// `clipShape(_:style:)`.
@available(iOS 13.0, *)
struct _CeriseClip: ViewModifier, _PrimitiveModifier {
  var path: (CGRect) -> Path
  typealias Body = Never
  func body(content: Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    let path = self.path
    return [_LayerNode(alpha: 1, clip: { path($0).cgPath }, child: _single(content(ctx)))]
  }
}

/// `aspectRatio(_:contentMode:)`.
@available(iOS 13.0, *)
struct _CeriseAspectRatio: ViewModifier, _PrimitiveModifier {
  var ratio: CGFloat?
  var mode: ContentMode
  typealias Body = Never
  func body(content: Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    [_AspectRatioNode(ratio: ratio, fill: mode == .fill, child: _single(content(ctx)))]
  }
}

/// `containerBackground(for:alignment:content:)`: outside a widget, the
/// background is drawn behind the view, the view's size.
@available(iOS 13.0, *)
struct _CeriseContainerBackground<Background: View>: ViewModifier, _PrimitiveModifier {
  var background: Background
  var alignment: Alignment
  typealias Body = Never
  func body(content: Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    let base = _single(content(ctx))
    let behind = _buildNode(background, ctx.child("background"))
    return [_UnderlayNode(child: base, underlay: behind, alignment: alignment)]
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

// MARK: - Toolbars

/// The items a navigation view's bar shows, as `toolbar(_:)` modifiers
/// inside it give them.
@available(iOS 13.0, *)
@MainActor
final class _ToolbarItems {
  var leading: [_Node] = []
  var trailing: [_Node] = []
  /// The bottom toolbar's items, either side of its flexible space.
  var bottomLeading: [_Node] = []
  var bottomTrailing: [_Node] = []
}

/// Toolbar content that cerise lays out itself.
@available(iOS 14.0, *)
protocol _PrimitiveToolbarContent {
  @MainActor func _collect(into items: _ToolbarItems, _ ctx: _BuildContext)
}

/// Adds `content`'s items to `items`.
@available(iOS 14.0, *)
@MainActor
func _collectToolbar<C: ToolbarContent>(_ content: C, into items: _ToolbarItems, _ ctx: _BuildContext) {
  if let p = content as? any _PrimitiveToolbarContent {
    p._collect(into: items, ctx)
  } else if C.Body.self != Never.self {
    _collectToolbar(content.body, into: items, ctx.child("\(C.Body.self)"))
  }
}

/// Adds the nodes of an item's views to the side of the bar `placement`
/// puts them on: the leading side for navigation and cancellation, the
/// trailing side otherwise.
@available(iOS 14.0, *)
@MainActor
func _addToolbarViews<V: View>(_ view: V, _ placement: ToolbarItemPlacement, into items: _ToolbarItems,
                               _ ctx: _BuildContext) {
  var c = ctx
  c.toolbar = nil
  let built = _buildNodes(view, c)
  // A group's items share one glass capsule in the navigation bar, as on
  // iOS 26; a lone item sits in a glass circle.
  let nodes: [_Node] = built.count > 1 ? [_GlassGroupNode(items: built)] : built.map { _GlassCircleNode(child: $0) }
  switch placement._id {
  case ToolbarItemPlacement.bottomBar._id:
    // The bottom toolbar's items are glass circles; a spacer pushes the
    // items after it to the trailing side.
    let circle = { (n: _Node) -> _Node in _GlassCircleNode(child: n, side: _GlassCircleNode.bottomSide) }
    if let i = built.firstIndex(where: { $0 is _SpacerNode }) {
      items.bottomLeading += built[..<i].map(circle)
      items.bottomTrailing += built[(i + 1)...].filter { !($0 is _SpacerNode) }.map(circle)
    } else {
      items.bottomLeading += built.map(circle)
    }
  case ToolbarItemPlacement.navigation._id, ToolbarItemPlacement.cancellationAction._id,
       ToolbarItemPlacement.navigationBarLeading._id:
    items.leading += nodes
  default:
    items.trailing += nodes
  }
}

@available(iOS 14.0, *)
extension ToolbarItem: _PrimitiveToolbarContent {
  func _collect(into items: _ToolbarItems, _ ctx: _BuildContext) {
    _addToolbarViews(content, placement, into: items, ctx.child("item"))
  }
}

@available(iOS 14.0, *)
extension ToolbarItemGroup: _PrimitiveToolbarContent {
  func _collect(into items: _ToolbarItems, _ ctx: _BuildContext) {
    _addToolbarViews(content, placement, into: items, ctx.child("group"))
  }
}

@available(iOS 14.0, *)
extension _TupleToolbarContent: _PrimitiveToolbarContent {
  func _collect(into items: _ToolbarItems, _ ctx: _BuildContext) {
    for (i, child) in Mirror(reflecting: value).children.enumerated() {
      guard let c = child.value as? any ToolbarContent else { continue }
      _collectToolbar(c, into: items, ctx.child("\(i)"))
    }
  }
}

@available(iOS 14.0, *)
extension _ConditionalToolbarContent: _PrimitiveToolbarContent {
  func _collect(into items: _ToolbarItems, _ ctx: _BuildContext) {
    switch storage {
    case .first(let c): _collectToolbar(c, into: items, ctx.child("true"))
    case .second(let c): _collectToolbar(c, into: items, ctx.child("false"))
    }
  }
}

@available(iOS 14.0, *)
extension Optional: _PrimitiveToolbarContent where Wrapped: ToolbarContent {
  func _collect(into items: _ToolbarItems, _ ctx: _BuildContext) {
    if let c = self { _collectToolbar(c, into: items, ctx) }
  }
}

/// `toolbar(content:)`: its items go to the enclosing navigation view's
/// bar; the view itself is unchanged.
@available(iOS 14.0, *)
struct _CeriseToolbar<C: ToolbarContent>: ViewModifier, _PrimitiveModifier {
  var content: C
  typealias Body = Never
  func body(content: Content) -> Never { _unimplemented() }

  func _apply(_ ctx: _BuildContext, content build: (_BuildContext) -> [_Node]) -> [_Node] {
    if let items = ctx.toolbar {
      _collectToolbar(content, into: items, ctx.child("toolbar"))
    }
    return build(ctx)
  }
}
