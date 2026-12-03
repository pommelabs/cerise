/* cerise: INMediaItemResolutionResult, the resolution of a media item
   parameter. */
#import <Intents/INIntentResolutionResult.h>
#import <Intents/INMediaItem.h>
NS_ASSUME_NONNULL_BEGIN
INTENTS_EXTERN API_AVAILABLE(ios(12.0))
@interface INMediaItemResolutionResult : INIntentResolutionResult
+ (instancetype)successWithResolvedMediaItem:(INMediaItem *)resolvedMediaItem NS_SWIFT_NAME(success(with:));
+ (NSArray<INMediaItemResolutionResult *> *)successesWithResolvedMediaItems:(NSArray<INMediaItem *> *)resolvedMediaItems NS_SWIFT_NAME(successes(with:)) API_AVAILABLE(ios(13.0));
+ (instancetype)disambiguationWithMediaItemsToDisambiguate:(NSArray<INMediaItem *> *)mediaItemsToDisambiguate NS_SWIFT_NAME(disambiguation(with:));
+ (instancetype)confirmationRequiredWithMediaItemToConfirm:(nullable INMediaItem *)mediaItemToConfirm NS_SWIFT_NAME(confirmationRequired(with:));
@end
NS_ASSUME_NONNULL_END
