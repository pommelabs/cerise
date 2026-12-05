/* cerise: INEnumResolutionResult, how an app resolves a parameter whose
   value is one of a custom enum's cases. Code generated for a custom
   intent's enum subclasses it. */
#import <Intents/INIntentResolutionResult.h>
NS_ASSUME_NONNULL_BEGIN
INTENTS_EXTERN API_AVAILABLE(ios(13.0))
@interface INEnumResolutionResult : INIntentResolutionResult
+ (instancetype)successWithResolvedValue:(NSInteger)resolvedValue NS_REFINED_FOR_SWIFT;
+ (instancetype)confirmationRequiredWithValueToConfirm:(NSInteger)valueToConfirm NS_REFINED_FOR_SWIFT;
@end
NS_ASSUME_NONNULL_END
