/* cerise: scene accessories (iOS 27): a scene that a view controller asks
   the system to show alongside it, such as on an external display, while it
   is on screen. Written from Apple's UIKit documentation. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UISceneSession.h>
#import <UIKit/UIViewController.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(27.0))
@interface UISceneAccessory : NSObject
+ (instancetype)externalNonInteractiveSceneAccessoryWithConfiguration:(UISceneConfiguration *)sceneConfiguration NS_SWIFT_NAME(externalNonInteractive(sceneConfiguration:));
+ (instancetype)externalNonInteractiveSceneAccessoryWithConfiguration:(UISceneConfiguration *)sceneConfiguration userInfo:(nullable id)userInfo NS_SWIFT_NAME(externalNonInteractive(sceneConfiguration:userInfo:));
+ (instancetype)cameraCaptureSceneAccessoryWithConfiguration:(UISceneConfiguration *)sceneConfiguration NS_SWIFT_NAME(cameraCapture(sceneConfiguration:));
+ (instancetype)cameraCaptureSceneAccessoryWithConfiguration:(UISceneConfiguration *)sceneConfiguration userInfo:(nullable id)userInfo NS_SWIFT_NAME(cameraCapture(sceneConfiguration:userInfo:));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(27.0))
@interface UISceneAccessoryRegistration : NSObject
@property (nonatomic, readonly, getter=isAvailable) BOOL available;
@property (nonatomic, readwrite, getter=isEnabled) BOOL enabled;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

@interface UIViewController (UISceneAccessory)
- (UISceneAccessoryRegistration *)registerSceneAccessory:(UISceneAccessory *)accessory NS_SWIFT_NAME(registerSceneAccessory(_:)) API_AVAILABLE(ios(27.0));
- (void)unregisterSceneAccessory:(UISceneAccessoryRegistration *)registration NS_SWIFT_NAME(unregisterSceneAccessory(_:)) API_AVAILABLE(ios(27.0));
@end
NS_ASSUME_NONNULL_END
