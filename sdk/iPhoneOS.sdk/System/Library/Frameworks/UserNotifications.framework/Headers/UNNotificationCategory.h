/* cerise: UNNotificationCategory, a kind of notification and its actions. */
#import <Foundation/Foundation.h>
#import <UserNotifications/UNNotificationAction.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_OPTIONS(NSUInteger, UNNotificationCategoryOptions) {
  UNNotificationCategoryOptionCustomDismissAction = (1 << 0),
  UNNotificationCategoryOptionAllowInCarPlay API_UNAVAILABLE(macos) = (1 << 1),
  UNNotificationCategoryOptionHiddenPreviewsShowTitle API_AVAILABLE(ios(11.0)) = (1 << 2),
  UNNotificationCategoryOptionHiddenPreviewsShowSubtitle API_AVAILABLE(ios(11.0)) = (1 << 3),
  UNNotificationCategoryOptionAllowAnnouncement API_DEPRECATED("Announcement is always allowed", ios(13.0, 15.0)) = (1 << 4),
} API_AVAILABLE(ios(10.0));
static const UNNotificationCategoryOptions UNNotificationCategoryOptionNone NS_SWIFT_UNAVAILABLE("Use [] instead.") API_AVAILABLE(ios(10.0)) = 0;
API_AVAILABLE(ios(10.0))
@interface UNNotificationCategory : NSObject <NSCopying, NSSecureCoding>
@property (NS_NONATOMIC_IOSONLY, copy, readonly) NSString *identifier;
@property (NS_NONATOMIC_IOSONLY, copy, readonly) NSArray<UNNotificationAction *> *actions;
@property (NS_NONATOMIC_IOSONLY, copy, readonly) NSArray<NSString *> *intentIdentifiers;
@property (NS_NONATOMIC_IOSONLY, readonly) UNNotificationCategoryOptions options;
@property (NS_NONATOMIC_IOSONLY, readonly, copy) NSString *hiddenPreviewsBodyPlaceholder API_AVAILABLE(ios(11.0));
@property (NS_NONATOMIC_IOSONLY, readonly, copy) NSString *categorySummaryFormat API_AVAILABLE(ios(12.0));
+ (instancetype)categoryWithIdentifier:(NSString *)identifier actions:(NSArray<UNNotificationAction *> *)actions intentIdentifiers:(NSArray<NSString *> *)intentIdentifiers options:(UNNotificationCategoryOptions)options;
+ (instancetype)categoryWithIdentifier:(NSString *)identifier actions:(NSArray<UNNotificationAction *> *)actions intentIdentifiers:(NSArray<NSString *> *)intentIdentifiers hiddenPreviewsBodyPlaceholder:(NSString *)hiddenPreviewsBodyPlaceholder options:(UNNotificationCategoryOptions)options API_AVAILABLE(ios(11.0));
+ (instancetype)categoryWithIdentifier:(NSString *)identifier actions:(NSArray<UNNotificationAction *> *)actions intentIdentifiers:(NSArray<NSString *> *)intentIdentifiers hiddenPreviewsBodyPlaceholder:(nullable NSString *)hiddenPreviewsBodyPlaceholder categorySummaryFormat:(nullable NSString *)categorySummaryFormat options:(UNNotificationCategoryOptions)options API_AVAILABLE(ios(12.0));
- (instancetype)init NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
