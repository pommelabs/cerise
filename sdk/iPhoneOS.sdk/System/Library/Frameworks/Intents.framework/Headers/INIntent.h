/* cerise: INIntent, the base class of every request SiriKit or a
   shortcut hands to an app. */
#import <Intents/IntentsDefines.h>
#import <Intents/INImage.h>
NS_ASSUME_NONNULL_BEGIN
INTENTS_EXTERN API_AVAILABLE(ios(10.0))
@interface INIntent : NSObject <NSCopying, NSSecureCoding>
@property (readonly, copy, NS_NONATOMIC_IOSONLY) NSString *identifier;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSString *intentDescription API_AVAILABLE(ios(11.0));
@property (copy, nullable, NS_NONATOMIC_IOSONLY) NSString *suggestedInvocationPhrase API_AVAILABLE(ios(12.0));
- (void)setImage:(nullable INImage *)image forParameterNamed:(NSString *)parameterName NS_REFINED_FOR_SWIFT API_AVAILABLE(ios(12.0));
- (nullable INImage *)imageForParameterNamed:(NSString *)parameterName NS_REFINED_FOR_SWIFT API_AVAILABLE(ios(12.0));
- (nullable INImage *)keyImage API_AVAILABLE(ios(12.0));
@end
NS_ASSUME_NONNULL_END
