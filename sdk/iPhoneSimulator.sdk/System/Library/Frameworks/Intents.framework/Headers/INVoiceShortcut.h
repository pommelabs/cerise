/* cerise: INVoiceShortcut, a shortcut the user has added to Siri with a
   phrase. */
#import <Intents/INShortcut.h>
NS_ASSUME_NONNULL_BEGIN
INTENTS_EXTERN API_AVAILABLE(ios(12.0))
@interface INVoiceShortcut : NSObject <NSSecureCoding, NSCopying>
@property (readonly, strong, NS_NONATOMIC_IOSONLY) NSUUID *identifier;
@property (readonly, copy, NS_NONATOMIC_IOSONLY) NSString *invocationPhrase;
@property (readonly, copy, NS_NONATOMIC_IOSONLY) INShortcut *shortcut;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
