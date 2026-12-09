// UIAccessibility: the Swift namespace for UIKit's accessibility functions,
// notifications and settings.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/uikit/uiaccessibility).

import Foundation

// Its members call UIKit's C functions and constants, emitted into the
// client: on iOS they are those functions under Swift names, so UIKit exports
// no Swift symbols for them.
public enum UIAccessibility {
  public typealias Notification = UIAccessibilityNotifications

  /// Posts a notification to assistive apps.
  @_alwaysEmitIntoClient public static func post(notification: Notification, argument: Any?) {
    UIAccessibilityPostNotification(notification, argument)
  }

  /// Converts a rectangle in a view's coordinates to screen coordinates.
  @_alwaysEmitIntoClient public static func convertToScreenCoordinates(_ rect: CGRect, in view: UIView) -> CGRect {
    return UIAccessibilityConvertFrameToScreenCoordinates(rect, view)
  }

  @_alwaysEmitIntoClient public static var isVoiceOverRunning: Bool { UIAccessibilityIsVoiceOverRunning() }
  @_alwaysEmitIntoClient public static var isMonoAudioEnabled: Bool { UIAccessibilityIsMonoAudioEnabled() }
  @_alwaysEmitIntoClient public static var isClosedCaptioningEnabled: Bool { UIAccessibilityIsClosedCaptioningEnabled() }
  @_alwaysEmitIntoClient public static var isInvertColorsEnabled: Bool { UIAccessibilityIsInvertColorsEnabled() }
  @_alwaysEmitIntoClient public static var isGuidedAccessEnabled: Bool { UIAccessibilityIsGuidedAccessEnabled() }
  @_alwaysEmitIntoClient public static var isBoldTextEnabled: Bool { UIAccessibilityIsBoldTextEnabled() }
  @available(iOS 14.0, *)
  @_alwaysEmitIntoClient public static var buttonShapesEnabled: Bool { UIAccessibilityButtonShapesEnabled() }
  @_alwaysEmitIntoClient public static var isGrayscaleEnabled: Bool { UIAccessibilityIsGrayscaleEnabled() }
  @_alwaysEmitIntoClient public static var isReduceTransparencyEnabled: Bool { UIAccessibilityIsReduceTransparencyEnabled() }
  @_alwaysEmitIntoClient public static var isReduceMotionEnabled: Bool { UIAccessibilityIsReduceMotionEnabled() }
  @available(iOS 14.0, *)
  @_alwaysEmitIntoClient public static var prefersCrossFadeTransitions: Bool { UIAccessibilityPrefersCrossFadeTransitions() }
  @available(iOS 13.0, *)
  @_alwaysEmitIntoClient public static var isVideoAutoplayEnabled: Bool { UIAccessibilityIsVideoAutoplayEnabled() }
  @_alwaysEmitIntoClient public static var isDarkerSystemColorsEnabled: Bool { UIAccessibilityDarkerSystemColorsEnabled() }
  @_alwaysEmitIntoClient public static var isSwitchControlRunning: Bool { UIAccessibilityIsSwitchControlRunning() }
  @_alwaysEmitIntoClient public static var isSpeakSelectionEnabled: Bool { UIAccessibilityIsSpeakSelectionEnabled() }
  @_alwaysEmitIntoClient public static var isSpeakScreenEnabled: Bool { UIAccessibilityIsSpeakScreenEnabled() }
  @available(iOS 9.0, *)
  @_alwaysEmitIntoClient public static var isShakeToUndoEnabled: Bool { UIAccessibilityIsShakeToUndoEnabled() }
  @available(iOS 13.0, *)
  @_alwaysEmitIntoClient public static var isOnOffSwitchLabelsEnabled: Bool { UIAccessibilityIsOnOffSwitchLabelsEnabled() }

  @available(iOS 11.0, *)
  @_alwaysEmitIntoClient public static var voiceOverStatusDidChangeNotification: NSNotification.Name {
    NSNotification.Name.UIAccessibilityVoiceOverStatusDidChange
  }
  @_alwaysEmitIntoClient public static var invertColorsStatusDidChangeNotification: NSNotification.Name {
    NSNotification.Name.UIAccessibilityInvertColorsStatusDidChange
  }
  @_alwaysEmitIntoClient public static var boldTextStatusDidChangeNotification: NSNotification.Name {
    NSNotification.Name.UIAccessibilityBoldTextStatusDidChange
  }
  @_alwaysEmitIntoClient public static var grayscaleStatusDidChangeNotification: NSNotification.Name {
    NSNotification.Name.UIAccessibilityGrayscaleStatusDidChange
  }
  @_alwaysEmitIntoClient public static var reduceTransparencyStatusDidChangeNotification: NSNotification.Name {
    NSNotification.Name.UIAccessibilityReduceTransparencyStatusDidChange
  }
  @_alwaysEmitIntoClient public static var reduceMotionStatusDidChangeNotification: NSNotification.Name {
    NSNotification.Name.UIAccessibilityReduceMotionStatusDidChange
  }
  @_alwaysEmitIntoClient public static var prefersCrossFadeTransitionsStatusDidChange: NSNotification.Name {
    NSNotification.Name.UIAccessibilityPrefersCrossFadeTransitionsStatusDidChange
  }
  @_alwaysEmitIntoClient public static var darkerSystemColorsStatusDidChangeNotification: NSNotification.Name {
    NSNotification.Name.UIAccessibilityDarkerSystemColorsStatusDidChange
  }
  /// The announced text, in an announcementDidFinishNotification's userInfo.
  @_alwaysEmitIntoClient public static var announcementStringValueUserInfoKey: String {
    UIAccessibilityAnnouncementKeyStringValue
  }
  /// Whether the announcement finished, in its userInfo.
  @_alwaysEmitIntoClient public static var announcementWasSuccessfulUserInfoKey: String {
    UIAccessibilityAnnouncementKeyWasSuccessful
  }
  @_alwaysEmitIntoClient public static var announcementDidFinishNotification: NSNotification.Name {
    NSNotification.Name.UIAccessibilityAnnouncementDidFinish
  }
}
