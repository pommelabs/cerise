// UNNotificationResponse (UIKitAdditions): the scene a notification response
// is meant for. Written from Apple's public documentation for
// UNNotificationResponse.targetScene. As in Apple's UIKit, including this
// header brings UserNotifications in with UIKit.
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UserNotifications/UNNotificationResponse.h>

NS_ASSUME_NONNULL_BEGIN

@class UIScene;

@interface UNNotificationResponse (UIKitAdditions)
@property (nullable, nonatomic, readonly) UIScene *targetScene API_AVAILABLE(ios(13.0)) API_UNAVAILABLE(tvos, watchos);
@end

NS_ASSUME_NONNULL_END
