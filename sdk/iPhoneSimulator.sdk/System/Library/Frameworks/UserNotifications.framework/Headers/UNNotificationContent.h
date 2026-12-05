/* cerise: UNNotificationContent, what a notification shows. */
#import <Foundation/Foundation.h>
#import <UserNotifications/UNNotificationAttachment.h>
#import <UserNotifications/UNNotificationSound.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSUInteger, UNNotificationInterruptionLevel) {
  UNNotificationInterruptionLevelPassive,
  UNNotificationInterruptionLevelActive,
  UNNotificationInterruptionLevelTimeSensitive,
  UNNotificationInterruptionLevelCritical,
} API_AVAILABLE(ios(15.0));
API_AVAILABLE(ios(10.0))
@interface UNNotificationContent : NSObject <NSCopying, NSMutableCopying, NSSecureCoding>
@property (NS_NONATOMIC_IOSONLY, readonly, copy) NSArray<UNNotificationAttachment *> *attachments;
@property (NS_NONATOMIC_IOSONLY, readonly, copy, nullable) NSNumber *badge;
@property (NS_NONATOMIC_IOSONLY, readonly, copy) NSString *body;
@property (NS_NONATOMIC_IOSONLY, readonly, copy) NSString *categoryIdentifier;
@property (NS_NONATOMIC_IOSONLY, readonly, copy) NSString *launchImageName;
@property (NS_NONATOMIC_IOSONLY, readonly, copy, nullable) UNNotificationSound *sound;
@property (NS_NONATOMIC_IOSONLY, readonly, copy) NSString *subtitle;
@property (NS_NONATOMIC_IOSONLY, readonly, copy) NSString *threadIdentifier;
@property (NS_NONATOMIC_IOSONLY, readonly, copy) NSString *title;
@property (NS_NONATOMIC_IOSONLY, readonly, copy) NSDictionary *userInfo;
@property (NS_NONATOMIC_IOSONLY, readonly, copy) NSString *summaryArgument API_AVAILABLE(ios(12.0));
@property (NS_NONATOMIC_IOSONLY, readonly, assign) NSUInteger summaryArgumentCount API_AVAILABLE(ios(12.0));
@property (NS_NONATOMIC_IOSONLY, readonly, copy, nullable) NSString *targetContentIdentifier API_AVAILABLE(ios(13.0));
@property (NS_NONATOMIC_IOSONLY, readonly, assign) UNNotificationInterruptionLevel interruptionLevel API_AVAILABLE(ios(15.0));
@property (NS_NONATOMIC_IOSONLY, readonly, assign) double relevanceScore API_AVAILABLE(ios(15.0));
@property (NS_NONATOMIC_IOSONLY, readonly, copy, nullable) NSString *filterCriteria API_AVAILABLE(ios(16.0));
@end
API_AVAILABLE(ios(10.0))
@interface UNMutableNotificationContent : UNNotificationContent
@property (NS_NONATOMIC_IOSONLY, copy) NSArray<UNNotificationAttachment *> *attachments;
@property (NS_NONATOMIC_IOSONLY, copy, nullable) NSNumber *badge;
@property (NS_NONATOMIC_IOSONLY, copy) NSString *body;
@property (NS_NONATOMIC_IOSONLY, copy) NSString *categoryIdentifier;
@property (NS_NONATOMIC_IOSONLY, copy) NSString *launchImageName;
@property (NS_NONATOMIC_IOSONLY, copy, nullable) UNNotificationSound *sound;
@property (NS_NONATOMIC_IOSONLY, copy) NSString *subtitle;
@property (NS_NONATOMIC_IOSONLY, copy) NSString *threadIdentifier;
@property (NS_NONATOMIC_IOSONLY, copy) NSString *title;
@property (NS_NONATOMIC_IOSONLY, copy) NSDictionary *userInfo;
@property (NS_NONATOMIC_IOSONLY, copy) NSString *summaryArgument API_AVAILABLE(ios(12.0));
@property (NS_NONATOMIC_IOSONLY, assign) NSUInteger summaryArgumentCount API_AVAILABLE(ios(12.0));
@property (NS_NONATOMIC_IOSONLY, copy, nullable) NSString *targetContentIdentifier API_AVAILABLE(ios(13.0));
@property (NS_NONATOMIC_IOSONLY, assign) UNNotificationInterruptionLevel interruptionLevel API_AVAILABLE(ios(15.0));
@property (NS_NONATOMIC_IOSONLY, assign) double relevanceScore API_AVAILABLE(ios(15.0));
@property (NS_NONATOMIC_IOSONLY, copy, nullable) NSString *filterCriteria API_AVAILABLE(ios(16.0));
@end
NS_ASSUME_NONNULL_END
