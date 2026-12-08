/* cerise: UISceneOptions. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UISceneDefinitions.h>
NS_ASSUME_NONNULL_BEGIN
@class UIScene, UIOpenURLContext, UNNotificationResponse, CKShareMetadata, UIApplicationShortcutItem;
UIKIT_EXTERN NS_SWIFT_UI_ACTOR NS_SWIFT_NAME(UIScene.ConnectionOptions)
@interface UISceneConnectionOptions : NSObject
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@property (nonatomic, readonly, copy) NSSet<UIOpenURLContext *> *URLContexts;
@property (nullable, nonatomic, readonly) NSString *sourceApplication;
@property (nullable, nonatomic, readonly) NSString *handoffUserActivityType;
@property (nonatomic, readonly, copy) NSSet<NSUserActivity *> *userActivities;
@property (nullable, nonatomic, readonly) UNNotificationResponse *notificationResponse;
@property (nullable, nonatomic, readonly) UIApplicationShortcutItem *shortcutItem;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR NS_SWIFT_NAME(UIScene.OpenURLOptions)
@interface UISceneOpenURLOptions : NSObject
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@property (nonatomic, readonly, nullable) NSString *sourceApplication;
@property (nonatomic, readonly, nullable) id annotation;
@property (nonatomic, readonly) BOOL openInPlace;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR NS_SWIFT_NAME(UIScene.OpenExternalURLOptions)
@interface UISceneOpenExternalURLOptions : NSObject
@property (nonatomic, assign) BOOL universalLinksOnly;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR NS_SWIFT_NAME(UIScene.ActivationRequestOptions)
@interface UISceneActivationRequestOptions : NSObject
@property (nullable, nonatomic, readwrite, strong) UIScene *requestingScene;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR NS_SWIFT_NAME(UIScene.DestructionRequestOptions)
API_AVAILABLE(ios(13.0))
@interface UISceneDestructionRequestOptions : NSObject
@end
NS_ASSUME_NONNULL_END
