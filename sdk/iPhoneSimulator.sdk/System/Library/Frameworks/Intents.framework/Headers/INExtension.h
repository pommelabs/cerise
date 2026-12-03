/* cerise: INExtension, the principal class of an Intents extension. */
#import <Intents/IntentsDefines.h>
#import <Intents/INIntentHandlerProviding.h>
NS_ASSUME_NONNULL_BEGIN
INTENTS_EXTERN API_AVAILABLE(ios(10.0))
@interface INExtension : NSObject <INIntentHandlerProviding>
@end
NS_ASSUME_NONNULL_END
