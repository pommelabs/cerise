/* cerise: UNNotificationSound, the sound a notification plays. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *UNNotificationSoundName NS_TYPED_EXTENSIBLE_ENUM;
API_AVAILABLE(ios(10.0))
@interface UNNotificationSound : NSObject <NSCopying, NSSecureCoding>
@property (class, NS_NONATOMIC_IOSONLY, copy, readonly) UNNotificationSound *defaultSound NS_SWIFT_NAME(default);
@property (class, NS_NONATOMIC_IOSONLY, copy, readonly) UNNotificationSound *defaultCriticalSound API_AVAILABLE(ios(12.0)) NS_SWIFT_NAME(defaultCritical);
@property (class, NS_NONATOMIC_IOSONLY, copy, readonly) UNNotificationSound *defaultRingtoneSound API_AVAILABLE(ios(15.2)) NS_SWIFT_NAME(defaultRingtone);
+ (instancetype)defaultCriticalSoundWithAudioVolume:(float)volume API_AVAILABLE(ios(12.0));
+ (instancetype)soundNamed:(UNNotificationSoundName)name;
+ (instancetype)criticalSoundNamed:(UNNotificationSoundName)name API_AVAILABLE(ios(12.0));
+ (instancetype)criticalSoundNamed:(UNNotificationSoundName)name withAudioVolume:(float)volume API_AVAILABLE(ios(12.0));
+ (instancetype)ringtoneSoundNamed:(UNNotificationSoundName)name API_AVAILABLE(ios(15.2));
- (instancetype)init NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
