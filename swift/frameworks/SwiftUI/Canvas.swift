// GraphicsContext's drawing: shadings, fills, strokes and clips.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui/graphicscontext). Drawing goes
// to the Core Graphics context the canvas draws into.

import CoreGraphics
import UIKit

@available(iOS 15.0, *)
extension GraphicsContext {
  /// A color or pattern to fill or stroke with.
  public struct Shading: Sendable {
    internal enum _Kind: @unchecked Sendable {
      case color(UIColor)
      case foreground
      case style(any _ResolvableStyle)
    }
    internal let _kind: _Kind

    /// The canvas's foreground style.
    public static var foreground: Shading { Shading(_kind: .foreground) }
    /// A solid color.
    public static func color(_ color: Color) -> Shading { Shading(_kind: .style(color)) }
    /// A color from red, green, blue and opacity components.
    public static func color(_ colorSpace: Color.RGBColorSpace = .sRGB, red: Double, green: Double,
                             blue: Double, opacity: Double = 1) -> Shading {
      Shading(_kind: .color(UIColor(red: red, green: green, blue: blue, alpha: opacity)))
    }
    /// A shape style. (cerise resolves gradients to their first color.)
    public static func style<S: ShapeStyle>(_ style: S) -> Shading {
      if let r = style as? any _ResolvableStyle { return Shading(_kind: .style(r)) }
      return .foreground
    }
  }

  /// Options for `clipToLayer` and `clip(to:)`.
  public struct ClipOptions: OptionSet, Sendable {
    public let rawValue: UInt32
    nonisolated public init(rawValue: UInt32) { self.rawValue = rawValue }
    /// Clips to the outside of the shape or layer instead of the inside.
    public static var inverse: ClipOptions { ClipOptions(rawValue: 1) }
  }

  internal func _color(_ shading: Shading) -> UIColor {
    switch _maskMode {
    case .normal: return UIColor(white: 1, alpha: 1)
    case .inverse: return UIColor(white: 0, alpha: 1)
    case .none: break
    }
    switch shading._kind {
    case .color(let c): return c
    case .foreground: return UIColor(red: 0, green: 0, blue: 0, alpha: 1)
    case .style(let s): return s._resolve(_Environment())
    }
  }

  /// Fills a path.
  public func fill(_ path: Path, with shading: Shading, style: FillStyle = FillStyle()) {
    let cg = _cgContext
    cg.saveGState()
    defer { cg.restoreGState() }
    cg.setFillColor(_color(shading).cgColor)
    cg.addPath(path.cgPath)
    cg.fillPath(using: style.isEOFilled ? .evenOdd : .winding)
  }

  /// Strokes a path with a line style.
  public func stroke(_ path: Path, with shading: Shading, style: StrokeStyle) {
    let cg = _cgContext
    cg.saveGState()
    defer { cg.restoreGState() }
    cg.setStrokeColor(_color(shading).cgColor)
    cg.setLineWidth(style.lineWidth)
    cg.setLineCap(style.lineCap)
    cg.setLineJoin(style.lineJoin)
    cg.setMiterLimit(style.miterLimit)
    cg.addPath(path.cgPath)
    cg.strokePath()
  }

  /// Strokes a path with a line width.
  public func stroke(_ path: Path, with shading: Shading, lineWidth: CGFloat = 1) {
    stroke(path, with: shading, style: StrokeStyle(lineWidth: lineWidth))
  }

  /// Limits later drawing to the inside of a path.
  public mutating func clip(to path: Path, style: FillStyle = FillStyle(), options: ClipOptions = ClipOptions()) {
    _cgContext.addPath(path.cgPath)
    _cgContext.clip(using: style.isEOFilled ? .evenOdd : .winding)
  }

  /// Limits later drawing to what `content` draws: where it draws opaquely,
  /// later drawing shows; elsewhere it doesn't.
  public mutating func clipToLayer(opacity: Double = 1, options: ClipOptions = ClipOptions(),
                                   content: (inout GraphicsContext) throws -> Void) rethrows {
    let cg = _cgContext
    let bounds = cg.boundingBoxOfClipPath
    guard bounds.width > 0, bounds.height > 0, bounds.width.isFinite, bounds.height.isFinite else { return }
    // The mask is drawn in device pixels so it lines up with this context.
    let device = cg.convertToDeviceSpace(bounds)
    let width = Int(device.width.rounded(.up)), height = Int(device.height.rounded(.up))
    guard width > 0, height > 0,
          let mask = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8,
                               bytesPerRow: 0, space: CGColorSpaceCreateDeviceGray(),
                               bitmapInfo: CGImageAlphaInfo.none.rawValue) else { return }
    if options.contains(.inverse) {
      mask.setFillColor(gray: 1, alpha: 1)
      mask.fill(CGRect(x: 0, y: 0, width: width, height: height))
    }
    mask.scaleBy(x: CGFloat(width) / bounds.width, y: CGFloat(height) / bounds.height)
    mask.translateBy(x: -bounds.minX, y: -bounds.minY)
    var layer = GraphicsContext(_cgContext: mask)
    layer._maskMode = options.contains(.inverse) ? .inverse : .normal
    try content(&layer)
    guard let image = mask.makeImage() else { return }
    cg.clip(to: bounds, mask: image)
    if opacity < 1 { cg.setAlpha(CGFloat(opacity)) }
  }
}
