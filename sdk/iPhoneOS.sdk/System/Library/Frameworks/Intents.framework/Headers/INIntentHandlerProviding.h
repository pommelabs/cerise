/* cerise: INIntentHandlerProviding, which returns the object that
   handles a given intent. */
#import <Intents/IntentsDefines.h>
#import <Intents/INIntent.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(10.0))
@protocol INIntentHandlerProviding <NSObject>
- (nullable id)handlerForIntent:(INIntent *)intent;
@end
NS_ASSUME_NONNULL_END
