/* cerise: INIntentResponse, the base class of an app's answer to an
   intent. */
#import <Intents/IntentsDefines.h>
NS_ASSUME_NONNULL_BEGIN
INTENTS_EXTERN API_AVAILABLE(ios(10.0))
@interface INIntentResponse : NSObject <NSCopying, NSSecureCoding>
@property (readwrite, strong, nullable, NS_NONATOMIC_IOSONLY) NSUserActivity *userActivity;
@end
NS_ASSUME_NONNULL_END
