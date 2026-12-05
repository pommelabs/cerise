/* cerise: UIAccessibilityConstants. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef uint64_t UIAccessibilityTraits NS_TYPED_ENUM;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitNone;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitButton;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitLink;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitHeader;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitSearchField;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitImage;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitSelected;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitPlaysSound;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitKeyboardKey;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitStaticText;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitSummaryElement;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitNotEnabled;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitUpdatesFrequently;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitStartsMediaSession;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitAdjustable;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitAllowsDirectInteraction;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitCausesPageTurn;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitTabBar;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitToggleButton;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitSupportsZoom;
typedef unsigned int UIAccessibilityNotifications NS_TYPED_ENUM;
UIKIT_EXTERN UIAccessibilityNotifications const UIAccessibilityScreenChangedNotification;
UIKIT_EXTERN UIAccessibilityNotifications const UIAccessibilityLayoutChangedNotification;
UIKIT_EXTERN UIAccessibilityNotifications const UIAccessibilityAnnouncementNotification;
UIKIT_EXTERN UIAccessibilityNotifications const UIAccessibilityPageScrolledNotification;
UIKIT_EXTERN NSNotificationName const UIAccessibilityAnnouncementDidFinishNotification;
UIKIT_EXTERN NSString *const UIAccessibilityAnnouncementKeyStringValue;
UIKIT_EXTERN NSString *const UIAccessibilityAnnouncementKeyWasSuccessful;
UIKIT_EXTERN NSAttributedStringKey const UIAccessibilitySpeechAttributePunctuation;
UIKIT_EXTERN NSAttributedStringKey const UIAccessibilitySpeechAttributeLanguage;
UIKIT_EXTERN NSAttributedStringKey const UIAccessibilitySpeechAttributePitch;
UIKIT_EXTERN NSAttributedStringKey const UIAccessibilitySpeechAttributeQueueAnnouncement;
UIKIT_EXTERN NSAttributedStringKey const UIAccessibilitySpeechAttributeIPANotation;
UIKIT_EXTERN NSAttributedStringKey const UIAccessibilitySpeechAttributeSpellOut;
UIKIT_EXTERN NSAttributedStringKey const UIAccessibilityTextAttributeHeadingLevel;
typedef NS_ENUM(NSInteger, UIAccessibilityNavigationStyle) {
    UIAccessibilityNavigationStyleAutomatic = 0,
    UIAccessibilityNavigationStyleSeparate = 1,
    UIAccessibilityNavigationStyleCombined = 2,
};
typedef NS_ENUM(NSInteger, UIAccessibilityContainerType) {
    UIAccessibilityContainerTypeNone = 0,
    UIAccessibilityContainerTypeDataTable = 1,
    UIAccessibilityContainerTypeList = 2,
    UIAccessibilityContainerTypeLandmark = 3,
    UIAccessibilityContainerTypeSemanticGroup = 4,
};
typedef NS_ENUM(NSInteger, UIAccessibilityScrollDirection) {
    UIAccessibilityScrollDirectionRight = 1,
    UIAccessibilityScrollDirectionLeft = 2,
    UIAccessibilityScrollDirectionUp = 3,
    UIAccessibilityScrollDirectionDown = 4,
    UIAccessibilityScrollDirectionNext = 5,
    UIAccessibilityScrollDirectionPrevious = 6,
};
typedef NS_ENUM(NSInteger, UIAccessibilityExpandedStatus) {
    UIAccessibilityExpandedStatusUnsupported = 0,
    UIAccessibilityExpandedStatusExpanded = 1,
    UIAccessibilityExpandedStatusCollapsed = 2,
};
typedef NSString *UIAccessibilityTextualContext NS_TYPED_ENUM;
typedef NSString *UIAccessibilityPriority NS_TYPED_ENUM;
NS_ASSUME_NONNULL_END
