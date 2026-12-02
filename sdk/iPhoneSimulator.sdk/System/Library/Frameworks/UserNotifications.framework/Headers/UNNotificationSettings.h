/* cerise: UNNotificationSettings. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, UNAuthorizationStatus) {
  UNAuthorizationStatusNotDetermined = 0,
  UNAuthorizationStatusDenied,
  UNAuthorizationStatusAuthorized,
  UNAuthorizationStatusProvisional API_AVAILABLE(ios(12.0)),
  UNAuthorizationStatusEphemeral API_AVAILABLE(ios(14.0)),
} API_AVAILABLE(ios(10.0));
typedef NS_ENUM(NSInteger, UNShowPreviewsSetting) {
  UNShowPreviewsSettingAlways,
  UNShowPreviewsSettingWhenAuthenticated,
  UNShowPreviewsSettingNever,
} API_AVAILABLE(ios(11.0));
typedef NS_ENUM(NSInteger, UNNotificationSetting) {
  UNNotificationSettingNotSupported = 0,
  UNNotificationSettingDisabled,
  UNNotificationSettingEnabled,
} API_AVAILABLE(ios(10.0));
typedef NS_ENUM(NSInteger, UNAlertStyle) {
  UNAlertStyleNone = 0,
  UNAlertStyleBanner,
  UNAlertStyleAlert,
} API_AVAILABLE(ios(10.0));
API_AVAILABLE(ios(10.0))
@interface UNNotificationSettings : NSObject <NSCopying, NSSecureCoding>
@property (NS_NONATOMIC_IOSONLY, readonly) UNAuthorizationStatus authorizationStatus;
@property (NS_NONATOMIC_IOSONLY, readonly) UNNotificationSetting soundSetting;
@property (NS_NONATOMIC_IOSONLY, readonly) UNNotificationSetting badgeSetting;
@property (NS_NONATOMIC_IOSONLY, readonly) UNNotificationSetting alertSetting;
@property (NS_NONATOMIC_IOSONLY, readonly) UNNotificationSetting notificationCenterSetting;
@property (NS_NONATOMIC_IOSONLY, readonly) UNNotificationSetting lockScreenSetting;
@property (NS_NONATOMIC_IOSONLY, readonly) UNNotificationSetting carPlaySetting;
@property (NS_NONATOMIC_IOSONLY, readonly) UNAlertStyle alertStyle;
@property (NS_NONATOMIC_IOSONLY, readonly) UNShowPreviewsSetting showPreviewsSetting API_AVAILABLE(ios(11.0));
@property (NS_NONATOMIC_IOSONLY, readonly) UNNotificationSetting criticalAlertSetting API_AVAILABLE(ios(12.0));
@property (NS_NONATOMIC_IOSONLY, readonly) BOOL providesAppNotificationSettings API_AVAILABLE(ios(12.0));
@property (NS_NONATOMIC_IOSONLY, readonly) UNNotificationSetting timeSensitiveSetting API_AVAILABLE(ios(15.0));
@property (NS_NONATOMIC_IOSONLY, readonly) UNNotificationSetting scheduledDeliverySetting API_AVAILABLE(ios(15.0));
@property (NS_NONATOMIC_IOSONLY, readonly) UNNotificationSetting directMessagesSetting API_AVAILABLE(ios(15.0));
- (instancetype)init NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
