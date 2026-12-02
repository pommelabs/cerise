/* cerise: UILocalNotification (deprecated in iOS 10 for UserNotifications,
   still exported). */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN

UIKIT_EXTERN NSString *const UILocalNotificationDefaultSoundName API_DEPRECATED("", ios(4.0, 10.0));

UIKIT_EXTERN API_DEPRECATED("", ios(4.0, 10.0))
@interface UILocalNotification : NSObject <NSCopying, NSCoding>
@property (nullable, nonatomic, copy) NSDate *fireDate;
@property (nullable, nonatomic, copy) NSTimeZone *timeZone;
@property (nonatomic) NSCalendarUnit repeatInterval;
@property (nullable, nonatomic, copy) NSString *alertBody;
@property (nullable, nonatomic, copy) NSString *alertTitle;
@property (nullable, nonatomic, copy) NSString *soundName;
@property (nonatomic) NSInteger applicationIconBadgeNumber;
@property (nullable, nonatomic, copy) NSDictionary *userInfo;
@property (nullable, nonatomic, copy) NSString *category;
@end

NS_ASSUME_NONNULL_END
