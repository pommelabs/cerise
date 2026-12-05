// Swift-only UIKit API: the conveniences UIKit's overlay adds to imported
// types. Those that only call UIKit's own API are emitted into the client,
// since iOS's UIKit exports no symbols for them (checked against the iOS 27.2
// simulator: an app that references them fails to launch).
//
// Written for cerise from Apple's public documentation (UIImage.pngData(),
// UIImage.jpegData(compressionQuality:), CGRect.inset(by:),
// UIContentSizeCategory.isAccessibilityCategory, UIAccessibilityTraits and
// UILayoutPriority's arithmetic operators).

import Symbols
import Foundation

extension UIImage {
  /// The image as PNG data.
  @_alwaysEmitIntoClient
  public func pngData() -> Data? {
    return UIImagePNGRepresentation(self)
  }

  /// The image as JPEG data at the given quality, from 0.0 to 1.0.
  @_alwaysEmitIntoClient
  public func jpegData(compressionQuality: CGFloat) -> Data? {
    return UIImageJPEGRepresentation(self, compressionQuality)
  }
}

extension CGRect {
  /// The rectangle with the insets applied.
  @_alwaysEmitIntoClient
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
  @_alwaysEmitIntoClient
  public static func + (lhs: UILayoutPriority, rhs: Float) -> UILayoutPriority {
    return UILayoutPriority(rawValue: lhs.rawValue + rhs)
  }

  @_alwaysEmitIntoClient
  public static func - (lhs: UILayoutPriority, rhs: Float) -> UILayoutPriority {
    return UILayoutPriority(rawValue: lhs.rawValue - rhs)
  }
}

// From Apple's public documentation of UIButton.init(configuration:primaryAction:),
// UISlider.TrackConfiguration and UITabBarController.Sidebar.Delegate.
extension UIButton {
  @available(iOS 15.0, *)
  @_alwaysEmitIntoClient
  public convenience init(configuration: UIButton.Configuration) {
    self.init(configuration: configuration, primaryAction: nil)
  }
}

@available(iOS 26.0, *)
extension UISlider.TrackConfiguration {
  @_alwaysEmitIntoClient
  public convenience init(
    allowsTickValuesOnly: Bool = true,
    neutralValue: Float = 0,
    minimumEnabledValue: Float = 0,
    maximumEnabledValue: Float = 1,
    ticks: [UISlider.TrackConfiguration.Tick] = []
  ) {
    self.init(ticks: ticks)
    self.allowsTickValuesOnly = allowsTickValuesOnly
    self.neutralValue = neutralValue
    self.minimumEnabledValue = minimumEnabledValue
    self.maximumEnabledValue = maximumEnabledValue
  }
}

@available(iOS 26.0, *)
extension UISlider.TrackConfiguration.Tick {
  @_alwaysEmitIntoClient
  public convenience init(position: Float) {
    self.init(position: position, title: nil, image: nil)
  }
}

@available(iOS 18.0, *)
extension UITabBarController.Sidebar {
  public typealias Delegate = UITabBarControllerSidebarDelegate
}

@available(iOS 17.0, *)
extension UITextItem {
  /// What a text item is: a link, an attachment or a tag.
  public enum Content {
    case link(URL)
    case textAttachment(NSTextAttachment)
    case tag(String)
  }

  public var content: Content {
    switch __contentType {
    case .textAttachment: return .textAttachment(__textAttachment!)
    case .tag: return .tag(__tagIdentifier!)
    default: return .link(__link!)
    }
  }
}

@available(iOS 26.0, *)
extension UISymbolContentTransition {
  /// A transition that animates a symbol change with a content transition effect.
  public convenience init(_ contentTransition: any SymbolEffect & ContentTransitionSymbolEffect,
                          options: SymbolEffectOptions = .default) {
    // ContentTransitionSymbolEffect is a marker protocol, so the transition
    // comes from the concrete effect.
    let transition: NSSymbolContentTransition
    switch contentTransition as any SymbolEffect {
    case let effect as ReplaceSymbolEffect: transition = effect._contentTransition
    case let effect as AutomaticContentTransition: transition = effect._contentTransition
    case is AutomaticSymbolEffect:
      if #available(iOS 18.0, *) {
        transition = NSSymbolAutomaticContentTransition.__transition()
      } else {
        transition = NSSymbolReplaceContentTransition.__transition()
      }
    default: transition = NSSymbolReplaceContentTransition.__transition()
    }
    self.init(contentTransition: transition, options: options._options)
  }
}

// Insets and offsets compare member by member, as in Apple's UIKit overlay.
extension UIEdgeInsets: Equatable {
  public static func == (a: UIEdgeInsets, b: UIEdgeInsets) -> Bool {
    a.top == b.top && a.left == b.left && a.bottom == b.bottom && a.right == b.right
  }
}

extension NSDirectionalEdgeInsets: Equatable {
  public static func == (a: NSDirectionalEdgeInsets, b: NSDirectionalEdgeInsets) -> Bool {
    a.top == b.top && a.leading == b.leading && a.bottom == b.bottom && a.trailing == b.trailing
  }
}

extension UIOffset: Equatable {
  public static func == (a: UIOffset, b: UIOffset) -> Bool {
    a.horizontal == b.horizontal && a.vertical == b.vertical
  }
}
