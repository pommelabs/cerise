/* cerise: UIAccessibilityConstants. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef uint64_t UIAccessibilityTraits NS_TYPED_ENUM;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitNone;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitButton;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitLink;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitHeader API_AVAILABLE(ios(6.0));
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitSearchField;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitImage;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitSelected;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitPlaysSound;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitKeyboardKey;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitStaticText;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitSummaryElement;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitNotEnabled;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitUpdatesFrequently;
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitStartsMediaSession API_AVAILABLE(ios(4.0));
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitAdjustable API_AVAILABLE(ios(4.0));
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitAllowsDirectInteraction API_AVAILABLE(ios(5.0));
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitCausesPageTurn API_AVAILABLE(ios(5.0));
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitTabBar API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitToggleButton API_AVAILABLE(ios(17.0));
UIKIT_EXTERN UIAccessibilityTraits const UIAccessibilityTraitSupportsZoom API_AVAILABLE(ios(17.0));
typedef unsigned int UIAccessibilityNotifications NS_TYPED_ENUM;
UIKIT_EXTERN UIAccessibilityNotifications const UIAccessibilityScreenChangedNotification;
UIKIT_EXTERN UIAccessibilityNotifications const UIAccessibilityLayoutChangedNotification;
UIKIT_EXTERN UIAccessibilityNotifications const UIAccessibilityAnnouncementNotification API_AVAILABLE(ios(4.0));
UIKIT_EXTERN UIAccessibilityNotifications const UIAccessibilityPageScrolledNotification API_AVAILABLE(ios(4.2));
UIKIT_EXTERN NSNotificationName const UIAccessibilityAnnouncementDidFinishNotification API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSString *const UIAccessibilityAnnouncementKeyStringValue API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSString *const UIAccessibilityAnnouncementKeyWasSuccessful API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringKey const UIAccessibilitySpeechAttributePunctuation API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringKey const UIAccessibilitySpeechAttributeLanguage API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringKey const UIAccessibilitySpeechAttributePitch API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringKey const UIAccessibilitySpeechAttributeQueueAnnouncement API_AVAILABLE(ios(11.0));
UIKIT_EXTERN NSAttributedStringKey const UIAccessibilitySpeechAttributeIPANotation API_AVAILABLE(ios(11.0));
UIKIT_EXTERN NSAttributedStringKey const UIAccessibilitySpeechAttributeSpellOut API_AVAILABLE(ios(13.0));
UIKIT_EXTERN NSAttributedStringKey const UIAccessibilityTextAttributeHeadingLevel API_AVAILABLE(ios(11.0));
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
UIKIT_EXTERN UIAccessibilityTextualContext const UIAccessibilityTextualContextWordProcessing API_AVAILABLE(ios(13.0));
UIKIT_EXTERN UIAccessibilityTextualContext const UIAccessibilityTextualContextNarrative API_AVAILABLE(ios(13.0));
UIKIT_EXTERN UIAccessibilityTextualContext const UIAccessibilityTextualContextMessaging API_AVAILABLE(ios(13.0));
UIKIT_EXTERN UIAccessibilityTextualContext const UIAccessibilityTextualContextSpreadsheet API_AVAILABLE(ios(13.0));
UIKIT_EXTERN UIAccessibilityTextualContext const UIAccessibilityTextualContextFileSystem API_AVAILABLE(ios(13.0));
UIKIT_EXTERN UIAccessibilityTextualContext const UIAccessibilityTextualContextSourceCode API_AVAILABLE(ios(13.0));
UIKIT_EXTERN UIAccessibilityTextualContext const UIAccessibilityTextualContextConsole API_AVAILABLE(ios(13.0));
typedef NSString *UIAccessibilityPriority NS_TYPED_ENUM;
NS_ASSUME_NONNULL_END
