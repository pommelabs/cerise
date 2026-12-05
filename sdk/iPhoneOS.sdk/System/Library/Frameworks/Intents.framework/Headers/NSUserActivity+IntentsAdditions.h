/* cerise: what Intents adds to NSUserActivity. Written from Apple's public
   Intents documentation. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN

@interface NSUserActivity (IntentsAdditions)
/* The phrase the system suggests when the person records a Siri shortcut
   for this activity. */
@property (readwrite, copy, nullable, NS_NONATOMIC_IOSONLY) NSString *suggestedInvocationPhrase API_AVAILABLE(ios(12.0)) API_UNAVAILABLE(macos, tvos);
@end

NS_ASSUME_NONNULL_END
