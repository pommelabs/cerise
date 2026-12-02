/* cerise: UNNotificationResponse, the user's answer to a notification. */
#import <Foundation/Foundation.h>
#import <UserNotifications/UNNotification.h>
NS_ASSUME_NONNULL_BEGIN
/* The action identifier when the user opened the app from the notification. */
FOUNDATION_EXPORT NSString *const UNNotificationDefaultActionIdentifier API_AVAILABLE(ios(10.0));
/* The action identifier when the user dismissed the notification. */
FOUNDATION_EXPORT NSString *const UNNotificationDismissActionIdentifier API_AVAILABLE(ios(10.0));
API_AVAILABLE(ios(10.0))
@interface UNNotificationResponse : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, readonly, copy) UNNotification *notification;
@property (nonatomic, readonly, copy) NSString *actionIdentifier;
- (instancetype)init NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
