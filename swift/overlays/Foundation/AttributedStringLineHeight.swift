// AttributedString.LineHeight (iOS 26): how far apart a paragraph's
// baselines are. SwiftUI's lineHeight(_:) modifier takes one.

import CoreGraphics

@available(iOS 26.0, *)
extension AttributedString {
  /// The line height definition of a paragraph.
  public struct LineHeight: Hashable, Sendable {
    internal enum Kind: Hashable, Sendable {
      case variable
      case multiple(CGFloat)
      case exact(CGFloat)
      case leading(CGFloat)
    }
    internal let kind: Kind

    /// Variable line height based on font metrics.
    public static var variable: LineHeight { LineHeight(kind: .variable) }
    /// Constant line height based on a multiple of the point size that is
    /// perceived as tight.
    public static var tight: LineHeight { LineHeight(kind: .multiple(1.0)) }
    /// Constant line height based on a multiple of the point size that is
    /// perceived as normal.
    public static var normal: LineHeight { LineHeight(kind: .multiple(1.2)) }
    /// Constant line height based on a multiple of the point size that is
    /// perceived as loose.
    public static var loose: LineHeight { LineHeight(kind: .multiple(1.5)) }
    /// Constant line height based on a fixed total.
    public static func exact(points: CGFloat) -> LineHeight { LineHeight(kind: .exact(points)) }
    /// Constant line height based on point size and a fixed increase.
    public static func leading(increase: CGFloat) -> LineHeight { LineHeight(kind: .leading(increase)) }
    /// Constant line height based on a multiple of the point size.
    public static func multiple(factor: CGFloat) -> LineHeight { LineHeight(kind: .multiple(factor)) }
  }
}
