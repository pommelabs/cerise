/* cerise: INAddMediaIntent, a request to add media to the library or a
   playlist, with its response, item resolution result and handling
   protocol. */
#import <Intents/INIntent.h>
#import <Intents/INIntentResponse.h>
#import <Intents/INMediaItem.h>
#import <Intents/INMediaSearch.h>
#import <Intents/INMediaDestination.h>
#import <Intents/INMediaItemResolutionResult.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, INAddMediaIntentResponseCode) {
    INAddMediaIntentResponseCodeUnspecified = 0,
    INAddMediaIntentResponseCodeReady,
    INAddMediaIntentResponseCodeInProgress,
    INAddMediaIntentResponseCodeSuccess,
    INAddMediaIntentResponseCodeHandleInApp,
    INAddMediaIntentResponseCodeFailure,
    INAddMediaIntentResponseCodeFailureRequiringAppLaunch,
} API_AVAILABLE(ios(14.0));
INTENTS_EXTERN API_AVAILABLE(ios(14.0))
@interface INAddMediaIntent : INIntent
- (instancetype)initWithMediaItems:(nullable NSArray<INMediaItem *> *)mediaItems
                       mediaSearch:(nullable INMediaSearch *)mediaSearch
                  mediaDestination:(nullable INMediaDestination *)mediaDestination NS_DESIGNATED_INITIALIZER;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSArray<INMediaItem *> *mediaItems;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) INMediaSearch *mediaSearch;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) INMediaDestination *mediaDestination;
@end
INTENTS_EXTERN API_AVAILABLE(ios(14.0))
@interface INAddMediaIntentResponse : INIntentResponse
- (instancetype)init NS_UNAVAILABLE;
- (instancetype)initWithCode:(INAddMediaIntentResponseCode)code userActivity:(nullable NSUserActivity *)userActivity NS_DESIGNATED_INITIALIZER;
@property (readonly, NS_NONATOMIC_IOSONLY) INAddMediaIntentResponseCode code;
@end
INTENTS_EXTERN API_AVAILABLE(ios(14.0))
@interface INAddMediaMediaItemResolutionResult : INMediaItemResolutionResult
- (instancetype)initWithMediaItemResolutionResult:(INMediaItemResolutionResult *)mediaItemResolutionResult;
@end
API_AVAILABLE(ios(14.0))
@protocol INAddMediaIntentHandling <NSObject>
@required
- (void)handleAddMedia:(INAddMediaIntent *)intent
            completion:(void (^)(INAddMediaIntentResponse *response))completion NS_SWIFT_NAME(handle(intent:completion:));
@optional
- (void)confirmAddMedia:(INAddMediaIntent *)intent
             completion:(void (^)(INAddMediaIntentResponse *response))completion NS_SWIFT_NAME(confirm(intent:completion:));
- (void)resolveMediaItemsForAddMedia:(INAddMediaIntent *)intent
                      withCompletion:(void (^)(NSArray<INAddMediaMediaItemResolutionResult *> *resolutionResults))completion NS_SWIFT_NAME(resolveMediaItems(for:with:));
@end
NS_ASSUME_NONNULL_END
