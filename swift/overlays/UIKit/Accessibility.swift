// UIAccessibility: the Swift namespace for UIKit's accessibility functions,
// notifications and settings.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/uikit/uiaccessibility).

import Foundation

public enum UIAccessibility {
  public typealias Notification = UIAccessibilityNotifications

  /// Posts a notification to assistive apps.
  public static func post(notification: Notification, argument: Any?) {
    UIAccessibilityPostNotification(notification, argument)
  }

  /// Converts a rectangle in a view's coordinates to screen coordinates.
  public static func convertToScreenCoordinates(_ rect: CGRect, in view: UIView) -> CGRect {
    return UIAccessibilityConvertFrameToScreenCoordinates(rect, view)
  }

  public static var isVoiceOverRunning: Bool { UIAccessibilityIsVoiceOverRunning() }
  public static var isMonoAudioEnabled: Bool { UIAccessibilityIsMonoAudioEnabled() }
  public static var isClosedCaptioningEnabled: Bool { UIAccessibilityIsClosedCaptioningEnabled() }
  public static var isInvertColorsEnabled: Bool { UIAccessibilityIsInvertColorsEnabled() }
  public static var isGuidedAccessEnabled: Bool { UIAccessibilityIsGuidedAccessEnabled() }
  public static var isBoldTextEnabled: Bool { UIAccessibilityIsBoldTextEnabled() }
  public static var buttonShapesEnabled: Bool { UIAccessibilityButtonShapesEnabled() }
  public static var isGrayscaleEnabled: Bool { UIAccessibilityIsGrayscaleEnabled() }
  public static var isReduceTransparencyEnabled: Bool { UIAccessibilityIsReduceTransparencyEnabled() }
  public static var isReduceMotionEnabled: Bool { UIAccessibilityIsReduceMotionEnabled() }
  public static var prefersCrossFadeTransitions: Bool { UIAccessibilityPrefersCrossFadeTransitions() }
  public static var isVideoAutoplayEnabled: Bool { UIAccessibilityIsVideoAutoplayEnabled() }
  public static var isDarkerSystemColorsEnabled: Bool { UIAccessibilityDarkerSystemColorsEnabled() }
  public static var isSwitchControlRunning: Bool { UIAccessibilityIsSwitchControlRunning() }
  public static var isSpeakSelectionEnabled: Bool { UIAccessibilityIsSpeakSelectionEnabled() }
  public static var isSpeakScreenEnabled: Bool { UIAccessibilityIsSpeakScreenEnabled() }
  public static var isShakeToUndoEnabled: Bool { UIAccessibilityIsShakeToUndoEnabled() }
  public static var isOnOffSwitchLabelsEnabled: Bool { UIAccessibilityIsOnOffSwitchLabelsEnabled() }

  public static let voiceOverStatusDidChangeNotification =
    NSNotification.Name.UIAccessibilityVoiceOverStatusDidChange
  public static let invertColorsStatusDidChangeNotification =
    NSNotification.Name.UIAccessibilityInvertColorsStatusDidChange
  public static let boldTextStatusDidChangeNotification =
    NSNotification.Name.UIAccessibilityBoldTextStatusDidChange
  public static let grayscaleStatusDidChangeNotification =
    NSNotification.Name.UIAccessibilityGrayscaleStatusDidChange
  public static let reduceTransparencyStatusDidChangeNotification =
    NSNotification.Name.UIAccessibilityReduceTransparencyStatusDidChange
  public static let reduceMotionStatusDidChangeNotification =
    NSNotification.Name.UIAccessibilityReduceMotionStatusDidChange
  public static let prefersCrossFadeTransitionsStatusDidChange =
    NSNotification.Name.UIAccessibilityPrefersCrossFadeTransitionsStatusDidChange
  public static let darkerSystemColorsStatusDidChangeNotification =
    NSNotification.Name.UIAccessibilityDarkerSystemColorsStatusDidChange
  public static let announcementDidFinishNotification =
    NSNotification.Name.UIAccessibilityAnnouncementDidFinish
}
