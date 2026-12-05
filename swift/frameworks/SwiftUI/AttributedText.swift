// Text from an AttributedString, SwiftUI's attribute scope, size classes,
// Reduce Motion, and the iOS 26 safe area bar.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui). cerise draws attributed
// text as its characters, in the text's own font and color.

import UIKit
import Foundation

@available(iOS 15.0, *)
extension Text {
  /// Text with the characters of an attributed string.
  nonisolated public init(_ attributedContent: AttributedString) {
    let ns = NSAttributedString(attributedContent)
    var runs: [Text._TextRun] = []
    ns.enumerateAttributes(in: NSRange(location: 0, length: ns.length)) { attributes, range, _ in
      let piece = (ns.string as NSString).substring(with: range)
      var color: (any _ResolvableStyle)?
      if let c = attributes[NSAttributedString.Key("SwiftUI.ForegroundColor")] as? Color {
        color = c
      } else if let c = attributes[.foregroundColor] as? UIColor {
        color = Color(c)
      }
      let underline = attributes[NSAttributedString.Key("SwiftUI.UnderlineStyle")] != nil
        || (attributes[.underlineStyle] as? Int ?? 0) != 0
      runs.append(Text._TextRun(string: piece, color: color, underline: underline))
    }
    self.init(verbatim: attributedContent.characters)
    if runs.contains(where: { $0.color != nil || $0.underline }) {
      _storage = .anyTextStorage(_StorageBox(attributedContent.characters, runs: runs))
    }
  }
}

@available(iOS 15.0, *)
extension AttributeScopes {
  /// SwiftUI's attributes.
  public struct SwiftUIAttributes {
    public let foregroundColor: ForegroundColorAttribute
    public let backgroundColor: BackgroundColorAttribute
    public let font: FontAttribute
    public let underlineStyle: UnderlineStyleAttribute
    public let strikethroughStyle: StrikethroughStyleAttribute
    public let kern: KerningAttribute
    public let tracking: TrackingAttribute
    public let baselineOffset: BaselineOffsetAttribute

    public enum ForegroundColorAttribute: AttributedStringKey {
      public typealias Value = Color
      public static let name = "SwiftUI.ForegroundColor"
    }
    public enum BackgroundColorAttribute: AttributedStringKey {
      public typealias Value = Color
      public static let name = "SwiftUI.BackgroundColor"
    }
    public enum FontAttribute: AttributedStringKey {
      public typealias Value = Font
      public static let name = "SwiftUI.Font"
    }
    public enum UnderlineStyleAttribute: AttributedStringKey {
      public typealias Value = Text.LineStyle
      public static let name = "SwiftUI.UnderlineStyle"
    }
    public enum StrikethroughStyleAttribute: AttributedStringKey {
      public typealias Value = Text.LineStyle
      public static let name = "SwiftUI.StrikethroughStyle"
    }
    public enum KerningAttribute: AttributedStringKey {
      public typealias Value = CGFloat
      public static let name = "SwiftUI.Kern"
    }
    public enum TrackingAttribute: AttributedStringKey {
      public typealias Value = CGFloat
      public static let name = "SwiftUI.Tracking"
    }
    public enum BaselineOffsetAttribute: AttributedStringKey {
      public typealias Value = CGFloat
      public static let name = "SwiftUI.BaselineOffset"
    }
  }

  public var swiftUI: SwiftUIAttributes.Type { SwiftUIAttributes.self }
}

@available(iOS 15.0, *)
extension AttributeDynamicLookup {
  public subscript<T: AttributedStringKey>(
    dynamicMember keyPath: KeyPath<AttributeScopes.SwiftUIAttributes, T>
  ) -> T { self[T.self] }
}

/// The general width or height class of the space a view has.
@available(iOS 13.0, *)
public enum UserInterfaceSizeClass: Hashable, Sendable {
  case compact
  case regular
}

@available(iOS 13.0, *)
extension UserInterfaceSizeClass {
  @available(iOS 14.0, *)
  nonisolated public init?(_ uiUserInterfaceSizeClass: UIUserInterfaceSizeClass) {
    switch uiUserInterfaceSizeClass {
    case .compact: self = .compact
    case .regular: self = .regular
    default: return nil
    }
  }
}

@available(iOS 13.0, *)
private enum _HorizontalSizeClassKey: EnvironmentKey {
  static var defaultValue: UserInterfaceSizeClass? { .compact }
}

@available(iOS 13.0, *)
private enum _VerticalSizeClassKey: EnvironmentKey {
  static var defaultValue: UserInterfaceSizeClass? { .regular }
}

@available(iOS 13.0, *)
extension EnvironmentValues {
  /// The width class: compact on iPhone in portrait, which is what cerise
  /// shows.
  public var horizontalSizeClass: UserInterfaceSizeClass? {
    get { self[_HorizontalSizeClassKey.self] }
    set { self[_HorizontalSizeClassKey.self] = newValue }
  }

  /// The height class: regular on iPhone in portrait.
  public var verticalSizeClass: UserInterfaceSizeClass? {
    get { self[_VerticalSizeClassKey.self] }
    set { self[_VerticalSizeClassKey.self] = newValue }
  }

  /// Whether the user asked for less motion.
  public var accessibilityReduceMotion: Bool { UIAccessibility.isReduceMotionEnabled }
  /// Whether the user asked for less transparency.
  public var accessibilityReduceTransparency: Bool { UIAccessibility.isReduceTransparencyEnabled }
  /// Whether VoiceOver is on.
  public var accessibilityVoiceOverEnabled: Bool { UIAccessibility.isVoiceOverRunning }
}

@available(iOS 26.0, *)
extension View {
  /// Shows `content` along an edge of the safe area, in a bar that the
  /// view's scroll content passes under. (cerise places it like
  /// `safeAreaInset(edge:)`.)
  nonisolated public func safeAreaBar<V: View>(edge: VerticalEdge, alignment: HorizontalAlignment = .center,
                                               spacing: CGFloat? = nil, @ViewBuilder content: () -> V) -> some View {
    safeAreaInset(edge: edge, alignment: alignment, spacing: spacing, content: content)
  }
}
