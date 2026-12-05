/* cerise: UNNotificationAction, a button on a notification. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_OPTIONS(NSUInteger, UNNotificationActionOptions) {
  UNNotificationActionOptionAuthenticationRequired = (1 << 0),
  UNNotificationActionOptionDestructive = (1 << 1),
  UNNotificationActionOptionForeground = (1 << 2),
} API_AVAILABLE(ios(10.0));
static const UNNotificationActionOptions UNNotificationActionOptionNone NS_SWIFT_UNAVAILABLE("Use [] instead.") API_AVAILABLE(ios(10.0)) = 0;
API_AVAILABLE(ios(15.0))
@interface UNNotificationActionIcon : NSObject <NSCopying, NSSecureCoding>
+ (instancetype)iconWithTemplateImageName:(NSString *)templateImageName;
+ (instancetype)iconWithSystemImageName:(NSString *)systemImageName;
- (instancetype)init NS_UNAVAILABLE;
@end
API_AVAILABLE(ios(10.0))
@interface UNNotificationAction : NSObject <NSCopying, NSSecureCoding>
@property (NS_NONATOMIC_IOSONLY, copy, readonly) NSString *identifier;
@property (NS_NONATOMIC_IOSONLY, copy, readonly) NSString *title;
@property (NS_NONATOMIC_IOSONLY, readonly) UNNotificationActionOptions options;
@property (NS_NONATOMIC_IOSONLY, readonly, copy, nullable) UNNotificationActionIcon *icon API_AVAILABLE(ios(15.0));
+ (instancetype)actionWithIdentifier:(NSString *)identifier title:(NSString *)title options:(UNNotificationActionOptions)options;
+ (instancetype)actionWithIdentifier:(NSString *)identifier title:(NSString *)title options:(UNNotificationActionOptions)options icon:(nullable UNNotificationActionIcon *)icon API_AVAILABLE(ios(15.0));
- (instancetype)init NS_UNAVAILABLE;
@end
API_AVAILABLE(ios(10.0))
@interface UNTextInputNotificationAction : UNNotificationAction
@property (NS_NONATOMIC_IOSONLY, copy, readonly) NSString *textInputButtonTitle;
@property (NS_NONATOMIC_IOSONLY, copy, readonly) NSString *textInputPlaceholder;
+ (instancetype)actionWithIdentifier:(NSString *)identifier title:(NSString *)title options:(UNNotificationActionOptions)options textInputButtonTitle:(NSString *)textInputButtonTitle textInputPlaceholder:(NSString *)textInputPlaceholder;
@end
NS_ASSUME_NONNULL_END
