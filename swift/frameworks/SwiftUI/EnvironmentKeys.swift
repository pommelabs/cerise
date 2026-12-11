// Custom environment keys and the system's environment values: color
// scheme, size category and dynamic type size.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui/environmentvalues).

import UIKit

/// A key for a value in the environment, with the value views see when no
/// ancestor sets it.
@available(iOS 13.0, *)
public protocol EnvironmentKey {
  associatedtype Value
  static var defaultValue: Value { get }
}

@available(iOS 13.0, *)
extension EnvironmentValues {
  /// The value for `key`, or its default when no ancestor set it.
  public subscript<K: EnvironmentKey>(key: K.Type) -> K.Value {
    get { (storage[ObjectIdentifier(key)] as? K.Value) ?? K.defaultValue }
    set { storage[ObjectIdentifier(key)] = newValue }
  }

  /// Values apps and the system keys store, by key type.
  internal var storage: [ObjectIdentifier: Any] {
    get { (objects[ObjectIdentifier(_StorageKey.self)] as? _Storage)?.values ?? [:] }
    set {
      // Copy on write: environments are values.
      objects[ObjectIdentifier(_StorageKey.self)] = _Storage(newValue)
    }
  }
}

private enum _StorageKey {}

private final class _Storage {
  let values: [ObjectIdentifier: Any]
  init(_ values: [ObjectIdentifier: Any]) { self.values = values }
}

/// Light or dark appearance.
@available(iOS 13.0, *)
public enum ColorScheme: CaseIterable, Hashable, Sendable {
  case light
  case dark

  public init?(_ uiUserInterfaceStyle: UIUserInterfaceStyle) {
    switch uiUserInterfaceStyle {
    case .light: self = .light
    case .dark: self = .dark
    default: return nil
    }
  }
}

/// The contrast of colors the user chose.
@available(iOS 13.0, *)
public enum ColorSchemeContrast: CaseIterable, Hashable, Sendable {
  case standard
  case increased
}

/// The user's preferred size for content, the values of Dynamic Type.
@available(iOS 13.0, *)
public enum ContentSizeCategory: Hashable, CaseIterable, Sendable {
  case extraSmall
  case small
  case medium
  case large
  case extraLarge
  case extraExtraLarge
  case extraExtraExtraLarge
  case accessibilityMedium
  case accessibilityLarge
  case accessibilityExtraLarge
  case accessibilityExtraExtraLarge
  case accessibilityExtraExtraExtraLarge

  public var isAccessibilityCategory: Bool {
    switch self {
    case .accessibilityMedium, .accessibilityLarge, .accessibilityExtraLarge,
         .accessibilityExtraExtraLarge, .accessibilityExtraExtraExtraLarge:
      return true
    default:
      return false
    }
  }

  public static func < (lhs: ContentSizeCategory, rhs: ContentSizeCategory) -> Bool {
    allCases.firstIndex(of: lhs)! < allCases.firstIndex(of: rhs)!
  }
  public static func <= (lhs: ContentSizeCategory, rhs: ContentSizeCategory) -> Bool { !(rhs < lhs) }
  public static func > (lhs: ContentSizeCategory, rhs: ContentSizeCategory) -> Bool { rhs < lhs }
  public static func >= (lhs: ContentSizeCategory, rhs: ContentSizeCategory) -> Bool { !(lhs < rhs) }

  @available(iOS 14.0, *)
  public init?(_ uiSizeCategory: UIContentSizeCategory) {
    let names: [UIContentSizeCategory] = [
      .extraSmall, .small, .medium, .large, .extraLarge, .extraExtraLarge,
      .extraExtraExtraLarge, .accessibilityMedium, .accessibilityLarge,
      .accessibilityExtraLarge, .accessibilityExtraExtraLarge,
      .accessibilityExtraExtraExtraLarge,
    ]
    guard let i = names.firstIndex(of: uiSizeCategory) else { return nil }
    self = ContentSizeCategory.allCases[i]
  }
}

/// The Dynamic Type size, from xSmall to accessibility5.
@available(iOS 15.0, *)
public enum DynamicTypeSize: Hashable, Comparable, CaseIterable, Sendable {
  case xSmall
  case small
  case medium
  case large
  case xLarge
  case xxLarge
  case xxxLarge
  case accessibility1
  case accessibility2
  case accessibility3
  case accessibility4
  case accessibility5

  public var isAccessibilitySize: Bool { self >= .accessibility1 }

  public init?(_ uiSizeCategory: UIContentSizeCategory) {
    guard let c = ContentSizeCategory(uiSizeCategory),
          let i = ContentSizeCategory.allCases.firstIndex(of: c) else { return nil }
    self = DynamicTypeSize.allCases[i]
  }
}

/// The direction text runs in.
@available(iOS 13.0, *)
public enum LayoutDirection: Hashable, CaseIterable, Sendable {
  case leftToRight
  case rightToLeft
}

@available(iOS 13.0, *)
private enum _ColorSchemeKey: EnvironmentKey {
  static var defaultValue: ColorScheme {
    MainActor.assumeIsolated {
      UITraitCollection.current.userInterfaceStyle == .dark ? .dark : .light
    }
  }
}

@available(iOS 13.0, *)
private enum _ColorSchemeContrastKey: EnvironmentKey {
  static var defaultValue: ColorSchemeContrast { .standard }
}

@available(iOS 13.0, *)
private enum _SizeCategoryKey: EnvironmentKey {
  static var defaultValue: ContentSizeCategory { .large }
}

@available(iOS 13.0, *)
private enum _LayoutDirectionKey: EnvironmentKey {
  static var defaultValue: LayoutDirection { .leftToRight }
}

@available(iOS 13.0, *)
private enum _IsEnabledKey: EnvironmentKey {
  static var defaultValue: Bool { true }
}

@available(iOS 13.0, *)
private enum _LocaleKey: EnvironmentKey {
  static var defaultValue: Locale { .current }
}

@available(iOS 13.0, *)
extension EnvironmentValues {
  /// Light or dark appearance.
  public var colorScheme: ColorScheme {
    get { self[_ColorSchemeKey.self] }
    set { self[_ColorSchemeKey.self] = newValue }
  }

  /// The contrast the user chose.
  public var colorSchemeContrast: ColorSchemeContrast {
    self[_ColorSchemeContrastKey.self]
  }

  /// The user's preferred content size.
  public var sizeCategory: ContentSizeCategory {
    get { self[_SizeCategoryKey.self] }
    set { self[_SizeCategoryKey.self] = newValue }
  }

  /// The Dynamic Type size.
  @available(iOS 15.0, *)
  public var dynamicTypeSize: DynamicTypeSize {
    get { DynamicTypeSize.allCases[ContentSizeCategory.allCases.firstIndex(of: sizeCategory)!] }
    set { sizeCategory = ContentSizeCategory.allCases[DynamicTypeSize.allCases.firstIndex(of: newValue)!] }
  }

  /// The direction text runs in.
  public var layoutDirection: LayoutDirection {
    get { self[_LayoutDirectionKey.self] }
    set { self[_LayoutDirectionKey.self] = newValue }
  }

  /// Whether controls in the view respond to the user.
  public var isEnabled: Bool {
    get { self[_IsEnabledKey.self] }
    set { self[_IsEnabledKey.self] = newValue }
  }

  /// The locale views format values for.
  public var locale: Locale {
    get { self[_LocaleKey.self] }
    set { self[_LocaleKey.self] = newValue }
  }
}

/// A modifier that changes a value in the environment.
@available(iOS 13.0, *)
@frozen
public struct _EnvironmentKeyTransformModifier<Value>: ViewModifier {
  public var keyPath: WritableKeyPath<EnvironmentValues, Value>
  public var transform: (inout Value) -> Void

  @inlinable
  public init(keyPath: WritableKeyPath<EnvironmentValues, Value>, transform: @escaping (inout Value) -> Void) {
    self.keyPath = keyPath
    self.transform = transform
  }

  public typealias Body = Never
  public func body(content: Content) -> Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension _EnvironmentKeyTransformModifier: _PrimitiveModifier {
  func _apply(_ ctx: _BuildContext, content: (_BuildContext) -> [_Node]) -> [_Node] {
    var c = ctx
    transform(&c.env.values[keyPath: keyPath])
    return content(c)
  }
}

@available(iOS 13.0, *)
extension View {
  /// Sets the environment value at `keyPath` for this view and its
  /// children.
  public func environment<V>(_ keyPath: WritableKeyPath<EnvironmentValues, V>, _ value: V) -> some View {
    modifier(_EnvironmentKeyWritingModifier(keyPath: keyPath, value: value))
  }

  /// Changes the environment value at `keyPath` for this view and its
  /// children.
  public func transformEnvironment<V>(_ keyPath: WritableKeyPath<EnvironmentValues, V>,
                                      transform: @escaping (inout V) -> Void) -> some View {
    modifier(_EnvironmentKeyTransformModifier(keyPath: keyPath, transform: transform))
  }

  /// Sets the color scheme for this view and its children.
  @available(iOS, introduced: 13.0, deprecated: 100000.0, renamed: "preferredColorScheme(_:)")
  public func colorScheme(_ colorScheme: ColorScheme) -> some View {
    environment(\.colorScheme, colorScheme)
  }

  /// The color scheme this view's presentation prefers.
  public func preferredColorScheme(_ colorScheme: ColorScheme?) -> some View {
    self
  }

  /// Sets the Dynamic Type size for this view and its children.
  @available(iOS 15.0, *)
  public func dynamicTypeSize(_ size: DynamicTypeSize) -> some View {
    environment(\.dynamicTypeSize, size)
  }

  /// Limits the Dynamic Type sizes this view uses.
  @available(iOS 15.0, *)
  public func dynamicTypeSize<T: RangeExpression>(_ range: T) -> some View where T.Bound == DynamicTypeSize {
    self
  }

  /// Turns controls in this view on or off.
  public func disabled(_ disabled: Bool) -> some View {
    transformEnvironment(\.isEnabled) { $0 = $0 && !disabled }
  }
}

/// Whether a view is presented, and a way to dismiss it. Superseded by
/// `dismiss` and `isPresented` in iOS 15, but still in use.
@available(iOS, introduced: 13.0, deprecated: 100000.0, message: "Use EnvironmentValues.isPresented or EnvironmentValues.dismiss")
public struct PresentationMode {
  /// Whether the view is currently presented.
  public var isPresented: Bool { _dismiss != nil }

  internal var _dismiss: (() -> Void)?

  internal init(_dismiss: (() -> Void)? = nil) { self._dismiss = _dismiss }

  /// Dismisses the view if it is presented. (cerise: sheets set this;
  /// other presentations don't yet, and there it does nothing.)
  public mutating func dismiss() { _dismiss?() }
}

@available(iOS, introduced: 13.0, deprecated: 100000.0, message: "Use EnvironmentValues.isPresented or EnvironmentValues.dismiss")
private enum _PresentationModeKey: EnvironmentKey {
  static var defaultValue: Binding<PresentationMode> { .constant(PresentationMode()) }
}

@available(iOS 13.0, *)
extension EnvironmentValues {
  /// A binding to the current presentation mode of the view.
  @available(iOS, introduced: 13.0, deprecated: 100000.0, message: "Use EnvironmentValues.isPresented or EnvironmentValues.dismiss")
  public var presentationMode: Binding<PresentationMode> {
    get { self[_PresentationModeKey.self] }
    set { self[_PresentationModeKey.self] = newValue }
  }
}
