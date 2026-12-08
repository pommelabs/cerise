/* cerise: UIUserNotificationSettings (deprecated in iOS 10 for
   UserNotifications, still exported). */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN

typedef NS_OPTIONS(NSUInteger, UIUserNotificationType) {
  UIUserNotificationTypeNone = 0,
  UIUserNotificationTypeBadge = 1 << 0,
  UIUserNotificationTypeSound = 1 << 1,
  UIUserNotificationTypeAlert = 1 << 2,
} API_DEPRECATED("", ios(8.0, 10.0));

UIKIT_EXTERN API_DEPRECATED("", ios(8.0, 10.0))
API_AVAILABLE(ios(8.0))
@interface UIUserNotificationCategory : NSObject <NSCopying, NSSecureCoding>
@property (nullable, nonatomic, copy, readonly) NSString *identifier;
@end

UIKIT_EXTERN API_DEPRECATED("", ios(8.0, 10.0))
API_AVAILABLE(ios(8.0))
@interface UIUserNotificationSettings : NSObject
+ (instancetype)settingsForTypes:(UIUserNotificationType)types
                      categories:(nullable NSSet<UIUserNotificationCategory *> *)categories;
@property (nonatomic, readonly) UIUserNotificationType types;
@property (nullable, nonatomic, copy, readonly) NSSet<UIUserNotificationCategory *> *categories;
@end

NS_ASSUME_NONNULL_END
