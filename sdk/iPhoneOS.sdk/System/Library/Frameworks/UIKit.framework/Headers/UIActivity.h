/* cerise: UIActivity, a service the share sheet offers, and the names of
   the built-in ones. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class UIImage, UIViewController;
typedef NSString *UIActivityType NS_TYPED_EXTENSIBLE_ENUM;
UIKIT_EXTERN UIActivityType const UIActivityTypePostToFacebook;
UIKIT_EXTERN UIActivityType const UIActivityTypePostToTwitter;
UIKIT_EXTERN UIActivityType const UIActivityTypePostToWeibo;
UIKIT_EXTERN UIActivityType const UIActivityTypeMessage;
UIKIT_EXTERN UIActivityType const UIActivityTypeMail;
UIKIT_EXTERN UIActivityType const UIActivityTypePrint;
UIKIT_EXTERN UIActivityType const UIActivityTypeCopyToPasteboard;
UIKIT_EXTERN UIActivityType const UIActivityTypeAssignToContact;
UIKIT_EXTERN UIActivityType const UIActivityTypeSaveToCameraRoll;
UIKIT_EXTERN UIActivityType const UIActivityTypeAddToReadingList;
UIKIT_EXTERN UIActivityType const UIActivityTypePostToFlickr;
UIKIT_EXTERN UIActivityType const UIActivityTypePostToVimeo;
UIKIT_EXTERN UIActivityType const UIActivityTypePostToTencentWeibo;
UIKIT_EXTERN UIActivityType const UIActivityTypeAirDrop;
UIKIT_EXTERN UIActivityType const UIActivityTypeOpenInIBooks;
UIKIT_EXTERN UIActivityType const UIActivityTypeMarkupAsPDF;
UIKIT_EXTERN UIActivityType const UIActivityTypeSharePlay API_AVAILABLE(ios(15.4));
UIKIT_EXTERN UIActivityType const UIActivityTypeCollaborationInviteWithLink API_AVAILABLE(ios(16.0));
UIKIT_EXTERN UIActivityType const UIActivityTypeCollaborationCopyLink API_AVAILABLE(ios(16.0));
UIKIT_EXTERN UIActivityType const UIActivityTypeAddToHomeScreen API_AVAILABLE(ios(17.0));
typedef NS_ENUM(NSInteger, UIActivityCategory) {
    UIActivityCategoryAction,
    UIActivityCategoryShare,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(6.0))
@interface UIActivity : NSObject
@property (class, nonatomic, readonly) UIActivityCategory activityCategory API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly, nullable) UIActivityType activityType;
@property (nonatomic, readonly, nullable) NSString *activityTitle;
@property (nonatomic, readonly, nullable) UIImage *activityImage;
- (BOOL)canPerformWithActivityItems:(NSArray *)activityItems;
- (void)prepareWithActivityItems:(NSArray *)activityItems;
@property (nonatomic, readonly, nullable) UIViewController *activityViewController;
- (void)performActivity;
- (void)activityDidFinish:(BOOL)completed;
@end
NS_ASSUME_NONNULL_END
