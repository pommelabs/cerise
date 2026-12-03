/* cerise: INIntentResolutionResult, how an app answers when SiriKit asks
   it to resolve one of an intent's parameters. */
#import <Intents/IntentsDefines.h>
NS_ASSUME_NONNULL_BEGIN
INTENTS_EXTERN API_AVAILABLE(ios(10.0))
@interface INIntentResolutionResult : NSObject
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)needsValue NS_SWIFT_NAME(needsValue());
+ (instancetype)notRequired NS_SWIFT_NAME(notRequired());
+ (instancetype)unsupported NS_SWIFT_NAME(unsupported());
@end
NS_ASSUME_NONNULL_END
