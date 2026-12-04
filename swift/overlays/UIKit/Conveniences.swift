// Swift-only UIKit API: the conveniences UIKit's overlay adds to imported
// types.
//
// Written for cerise from Apple's public documentation (UIImage.pngData(),
// UIImage.jpegData(compressionQuality:), CGRect.inset(by:),
// UIContentSizeCategory.isAccessibilityCategory, UIAccessibilityTraits and
// UILayoutPriority's arithmetic operators).

import Foundation

extension UIImage {
  /// The image as PNG data.
  public func pngData() -> Data? {
    return UIImagePNGRepresentation(self)
  }

  /// The image as JPEG data at the given quality, from 0.0 to 1.0.
  public func jpegData(compressionQuality: CGFloat) -> Data? {
    return UIImageJPEGRepresentation(self, compressionQuality)
  }
}

extension CGRect {
  /// The rectangle with the insets applied.
  public func inset(by insets: UIEdgeInsets) -> CGRect {
    return UIEdgeInsetsInsetRect(self, insets)
  }
}

extension UIContentSizeCategory {
  /// Whether the category is one of the accessibility sizes.
  public var isAccessibilityCategory: Bool {
    return __UIContentSizeCategoryIsAccessibilityCategory(self)
  }

  public static func < (lhs: UIContentSizeCategory, rhs: UIContentSizeCategory) -> Bool {
    return __UIContentSizeCategoryCompareToCategory(lhs, rhs) == .orderedAscending
  }

  public static func <= (lhs: UIContentSizeCategory, rhs: UIContentSizeCategory) -> Bool {
    return __UIContentSizeCategoryCompareToCategory(lhs, rhs) != .orderedDescending
  }

  public static func > (lhs: UIContentSizeCategory, rhs: UIContentSizeCategory) -> Bool {
    return __UIContentSizeCategoryCompareToCategory(lhs, rhs) == .orderedDescending
  }

  public static func >= (lhs: UIContentSizeCategory, rhs: UIContentSizeCategory) -> Bool {
    return __UIContentSizeCategoryCompareToCategory(lhs, rhs) != .orderedAscending
  }
}

extension UIAccessibilityTraits: OptionSet {}

extension UILayoutPriority {
  public static func + (lhs: UILayoutPriority, rhs: Float) -> UILayoutPriority {
    return UILayoutPriority(rawValue: lhs.rawValue + rhs)
  }

  public static func - (lhs: UILayoutPriority, rhs: Float) -> UILayoutPriority {
    return UILayoutPriority(rawValue: lhs.rawValue - rhs)
  }
}
