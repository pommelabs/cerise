// SwiftUI: more stacks, shapes, materials and the modifiers that use
// them, as VLC's widget extension uses them.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui). Which declarations are
// frozen, inlinable or resilient was checked against the symbols an Xcode
// 27.2 build of VLC's MediaLibraryWidget extension imports: a type whose
// enum cases or initializers that build doesn't import is @frozen here, with
// inlinable initializers. Bodies are cerise's own (Graph.swift, Layout.swift).

import os

// MARK: - Stacks

/// A view that arranges its children in a horizontal line.
@available(iOS 13.0, *)
public struct HStack<Content: View>: View {
  internal var content: Content
  internal var alignment: VerticalAlignment
  internal var spacing: CGFloat?
  public init(
    alignment: VerticalAlignment = .center, spacing: CGFloat? = nil,
    @ViewBuilder content: () -> Content
  ) {
    self.content = content()
    self.alignment = alignment
    self.spacing = spacing
  }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A view that overlays its children, aligning them in both axes.
@available(iOS 13.0, *)
public struct ZStack<Content: View>: View {
  internal var content: Content
  internal var alignment: Alignment
  public init(alignment: Alignment = .center, @ViewBuilder content: () -> Content) {
    self.content = content()
    self.alignment = alignment
  }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

// MARK: - Geometry

/// The inset distances for the sides of a rectangle.
@available(iOS 13.0, *)
@frozen
public struct EdgeInsets: Equatable, Sendable {
  public var top: CGFloat
  public var leading: CGFloat
  public var bottom: CGFloat
  public var trailing: CGFloat

  @inlinable
  public init(top: CGFloat, leading: CGFloat, bottom: CGFloat, trailing: CGFloat) {
    self.top = top
    self.leading = leading
    self.bottom = bottom
    self.trailing = trailing
  }

  @inlinable
  public init() { self.init(top: 0, leading: 0, bottom: 0, trailing: 0) }
}

/// Ways to fit a view into a space with a different aspect ratio.
@available(iOS 13.0, *)
@frozen
public enum ContentMode: Hashable, CaseIterable, Sendable {
  case fit
  case fill
}

/// How lines of text line up with each other.
@available(iOS 13.0, *)
@frozen
public enum TextAlignment: Hashable, CaseIterable, Sendable {
  case leading
  case center
  case trailing
}

// MARK: - Shapes

/// The outline of a 2D shape.
@available(iOS 13.0, *)
public struct Path: Equatable, @unchecked Sendable {
  internal var _cgPath: CGPath

  public init() { _cgPath = CGPathCreateMutable() }

  public init(_ rect: CGRect) {
    let p = CGPathCreateMutable()
    CGPathAddRect(p, nil, rect)
    _cgPath = p
  }

  public init(roundedRect rect: CGRect, cornerRadius: CGFloat) {
    let p = CGPathCreateMutable()
    let r = min(cornerRadius, rect.width / 2, rect.height / 2)
    CGPathAddRoundedRect(p, nil, rect, r, r)
    _cgPath = p
  }

  public var cgPath: CGPath { _cgPath }

  public static func == (a: Path, b: Path) -> Bool { a._cgPath === b._cgPath }
}

/// A 2D shape that you can use when drawing a view.
@available(iOS 13.0, *)
public protocol Shape: Sendable, View {
  /// The shape's outline, in a frame of reference.
  func path(in rect: CGRect) -> Path
}

/// A rectangular shape aligned inside the frame of the view containing it.
@available(iOS 13.0, *)
@frozen
public struct Rectangle: Shape {
  public init() {}
  public func path(in rect: CGRect) -> Path { Path(rect) }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A shape that is replaced by an inset version of the current container
/// shape: in a widget, the widget's rounded rectangle.
@available(iOS 14.0, *)
@frozen
public struct ContainerRelativeShape: Shape {
  @inlinable public init() {}
  public func path(in rect: CGRect) -> Path { Path(rect) }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 17.0, *)
extension Shape where Self == ContainerRelativeShape {
  /// A shape that is replaced by the current container shape.
  @_alwaysEmitIntoClient
  public static var containerRelative: ContainerRelativeShape { ContainerRelativeShape() }
}

@available(iOS 13.0, *)
extension Shape where Self == Rectangle {
  /// A rectangular shape.
  @_alwaysEmitIntoClient
  public static var rect: Rectangle { Rectangle() }
}

/// How to fill a shape.
@available(iOS 13.0, *)
@frozen
public struct FillStyle: Equatable, Sendable {
  public var isEOFilled: Bool
  public var isAntialiased: Bool

  @inlinable
  public init(eoFill: Bool = false, antialiased: Bool = true) {
    self.isEOFilled = eoFill
    self.isAntialiased = antialiased
  }
}

// MARK: - Materials

/// A background material, which blurs what is behind it.
@available(iOS 15.0, *)
public struct Material: ShapeStyle {
  /// How opaque the material is, from 0 (ultra thin) to 4 (ultra thick).
  internal let _thickness: Int

  public static var ultraThin: Material { Material(_thickness: 0) }
  public static var thin: Material { Material(_thickness: 1) }
  public static var regular: Material { Material(_thickness: 2) }
  public static var thick: Material { Material(_thickness: 3) }
  public static var ultraThick: Material { Material(_thickness: 4) }
}

@available(iOS 15.0, *)
extension ShapeStyle where Self == Material {
  @_alwaysEmitIntoClient public static var ultraThinMaterial: Material { .ultraThin }
  @_alwaysEmitIntoClient public static var thinMaterial: Material { .thin }
  @_alwaysEmitIntoClient public static var regularMaterial: Material { .regular }
  @_alwaysEmitIntoClient public static var thickMaterial: Material { .thick }
  @_alwaysEmitIntoClient public static var ultraThickMaterial: Material { .ultraThick }
}

// MARK: - Container backgrounds

/// Where a container background goes: a widget's background, for example.
@available(iOS 17.0, *)
public struct ContainerBackgroundPlacement: Hashable, Sendable {
  internal let _id: Int
  @_spi(Cerise) public init(_id: Int) { self._id = _id }
}

// MARK: - The environment

/// A property wrapper that reads a value from a view's environment.
@available(iOS 13.0, *)
@propertyWrapper
public struct Environment<Value>: DynamicProperty {
  internal var keyPath: KeyPath<EnvironmentValues, Value>
  internal var values: EnvironmentValues?

  public init(_ keyPath: KeyPath<EnvironmentValues, Value>) {
    self.keyPath = keyPath
  }

  public var wrappedValue: Value { (values ?? EnvironmentValues())[keyPath: keyPath] }

  /// Where an environment property's value comes from: a key path into the
  /// environment, or a value already read. Godot's prebuilt engine refers
  /// to this type.
  @usableFromInline
  internal enum Content {
    case keyPath(KeyPath<EnvironmentValues, Value>)
    case value(Value)
  }
}

/// Logs SwiftUI writes to.
@available(iOS 14.0, *)
@usableFromInline
internal enum Log {
  /// The log for misuse of the API found at run time, such as reading the
  /// environment outside a view's body.
  @usableFromInline
  static var runtimeIssuesLog: OSLog { OSLog(subsystem: "SwiftUI", category: "runtime issues") }
}

// MARK: - Modifiers

@available(iOS 13.0, *)
extension View {
  /// Sets the transparency of this view.
  nonisolated public func opacity(_ opacity: Double) -> some View {
    modifier(_CeriseOpacity(opacity: opacity))
  }

  /// Sets a clipping shape for this view.
  nonisolated public func clipShape<S: Shape>(_ shape: S, style: FillStyle = FillStyle()) -> some View {
    modifier(_CeriseClip(path: { shape.path(in: $0) }))
  }

  /// Constrains this view's dimensions to the specified aspect ratio.
  nonisolated public func aspectRatio(_ aspectRatio: CGFloat? = nil, contentMode: ContentMode) -> some View {
    modifier(_CeriseAspectRatio(ratio: aspectRatio, mode: contentMode))
  }

  /// Sets the alignment of a text view that contains multiple lines.
  nonisolated public func multilineTextAlignment(_ alignment: TextAlignment) -> some View {
    modifier(_CeriseEnvironmentModifier { $0.textAlignment = alignment })
  }

  /// Applies a bold font weight to the text in this view.
  @available(iOS 16.0, *)
  nonisolated public func bold(_ isActive: Bool = true) -> some View {
    modifier(_CeriseEnvironmentModifier { $0.bold = isActive })
  }

  /// Sets the container background of the enclosing container, such as a
  /// widget's.
  @available(iOS 17.0, *)
  nonisolated public func containerBackground<V: View>(
    for placement: ContainerBackgroundPlacement, alignment: Alignment = .center,
    @ViewBuilder content: () -> V
  ) -> some View {
    modifier(_CeriseContainerBackground(background: content(), alignment: alignment))
  }
}

@available(iOS 13.0, *)
extension Text {
  /// Applies italics to the text.
  public func italic() -> Text {
    var t = self
    t.style.italic = true
    return t
  }

  /// Applies a bold font weight to the text.
  public func bold() -> Text {
    var t = self
    t.style.bold = true
    return t
  }
}

@available(iOS 13.0, *)
extension Image {
  /// The modes that SwiftUI uses to resize an image to fit its space.
  public enum ResizingMode: Hashable, Sendable {
    case tile
    case stretch
  }

  /// Sets the mode by which SwiftUI resizes an image to fit its space.
  public func resizable(capInsets: EdgeInsets = EdgeInsets(), resizingMode: ResizingMode = .stretch) -> Image {
    var i = self
    i._resizable = true
    return i
  }
}

@available(iOS 13.0, *)
extension ShapeStyle where Self == Color {
  @_alwaysEmitIntoClient public static var black: Color { .black }
  @_alwaysEmitIntoClient public static var white: Color { .white }
  @_alwaysEmitIntoClient public static var gray: Color { .gray }
  @_alwaysEmitIntoClient public static var red: Color { .red }
  @_alwaysEmitIntoClient public static var green: Color { .green }
  @_alwaysEmitIntoClient public static var blue: Color { .blue }
  @_alwaysEmitIntoClient public static var orange: Color { .orange }
  @_alwaysEmitIntoClient public static var yellow: Color { .yellow }
  @_alwaysEmitIntoClient public static var pink: Color { .pink }
  @_alwaysEmitIntoClient public static var purple: Color { .purple }
  @_alwaysEmitIntoClient public static var clear: Color { .clear }
}
