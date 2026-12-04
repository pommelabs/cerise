/* cerise: UIAccessibilityConstants. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef uint64_t UIAccessibilityTraits NS_TYPED_ENUM;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitNone;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitButton;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitLink;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitHeader;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitSearchField;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitImage;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitSelected;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitPlaysSound;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitKeyboardKey;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitStaticText;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitSummaryElement;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitNotEnabled;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitUpdatesFrequently;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitStartsMediaSession;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitAdjustable;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitAllowsDirectInteraction;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitCausesPageTurn;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitTabBar;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitToggleButton;
UIKIT_EXTERN UIAccessibilityTraits UIAccessibilityTraitSupportsZoom;
typedef unsigned int UIAccessibilityNotifications NS_TYPED_ENUM;
UIKIT_EXTERN UIAccessibilityNotifications const UIAccessibilityScreenChangedNotification;
UIKIT_EXTERN UIAccessibilityNotifications const UIAccessibilityLayoutChangedNotification;
UIKIT_EXTERN UIAccessibilityNotifications const UIAccessibilityAnnouncementNotification;
UIKIT_EXTERN UIAccessibilityNotifications const UIAccessibilityPageScrolledNotification;
UIKIT_EXTERN NSNotificationName const UIAccessibilityAnnouncementDidFinishNotification;
UIKIT_EXTERN NSString *const UIAccessibilityAnnouncementKeyStringValue;
UIKIT_EXTERN NSString *const UIAccessibilityAnnouncementKeyWasSuccessful;
UIKIT_EXTERN NSString *const UIAccessibilitySpeechAttributePunctuation;
UIKIT_EXTERN NSString *const UIAccessibilitySpeechAttributeLanguage;
UIKIT_EXTERN NSString *const UIAccessibilitySpeechAttributePitch;
UIKIT_EXTERN NSString *const UIAccessibilitySpeechAttributeQueueAnnouncement;
UIKIT_EXTERN NSString *const UIAccessibilitySpeechAttributeIPANotation;
UIKIT_EXTERN NSString *const UIAccessibilitySpeechAttributeSpellOut;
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
