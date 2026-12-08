// QuartzCore's Swift API: CAFrameRateRange's initializer, which Flutter's
// engine (Flutter.framework) calls to set its display link's frame rate.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/quartzcore/caframeraterange).

@_exported import QuartzCore // Clang module

@available(iOS 15.0, *)
extension CAFrameRateRange {
  /// A range from `minimum` to `maximum` frames per second, preferring
  /// `preferred` (or no preference, 0, when nil).
  public init(minimum: Float, maximum: Float, preferred: Float? = nil) {
    self = CAFrameRateRangeMake(minimum, maximum, preferred ?? 0)
  }

  /// Whether two ranges are the same.
  public func isEqual(to range: CAFrameRateRange) -> Bool {
    minimum == range.minimum && maximum == range.maximum && preferred == range.preferred
  }
}
