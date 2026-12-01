#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *UISceneSessionRole NS_TYPED_EXTENSIBLE_ENUM;
UIKIT_EXTERN UISceneSessionRole const UIWindowSceneSessionRoleApplication;
UIKIT_EXTERN UISceneSessionRole const UIWindowSceneSessionRoleExternalDisplayNonInteractive;

typedef NS_ENUM(NSInteger, UISceneActivationState) {
    UISceneActivationStateUnattached = -1,
    UISceneActivationStateForegroundActive,
    UISceneActivationStateForegroundInactive,
    UISceneActivationStateBackground
};
NS_ASSUME_NONNULL_END
