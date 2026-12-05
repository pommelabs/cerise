// The CoreGraphics Swift overlay: CGColor's components as an array.
//
// CoreGraphics.apinotes imports CGColorGetComponents as __unsafeComponents;
// this gives the [CGFloat]? that Swift code reads, as in Apple's overlay.
// Inlined into the app, so the dylib exports nothing new.

@_exported import CoreGraphics // Clang module

extension CGColor {
  /// The color's components, alpha last, or nil when it has none.
  @_alwaysEmitIntoClient
  public var components: [CGFloat]? {
    guard let p = __unsafeComponents else { return nil }
    return Array(UnsafeBufferPointer(start: p, count: numberOfComponents))
  }
}

// Colors are immutable, as in Apple's overlay.
extension CGColor: @unchecked Sendable {}
