/* cerise: INSearchForMediaIntent, a request to find media in the app,
   with its response and handling protocol. */
#import <Intents/INIntent.h>
#import <Intents/INIntentResponse.h>
#import <Intents/INMediaItem.h>
#import <Intents/INMediaSearch.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, INSearchForMediaIntentResponseCode) {
    INSearchForMediaIntentResponseCodeUnspecified = 0,
    INSearchForMediaIntentResponseCodeReady,
    INSearchForMediaIntentResponseCodeContinueInApp,
    INSearchForMediaIntentResponseCodeInProgress,
    INSearchForMediaIntentResponseCodeSuccess,
    INSearchForMediaIntentResponseCodeFailure,
    INSearchForMediaIntentResponseCodeFailureRequiringAppLaunch,
} API_AVAILABLE(ios(13.0));
INTENTS_EXTERN API_AVAILABLE(ios(13.0))
@interface INSearchForMediaIntent : INIntent
- (instancetype)initWithMediaItems:(nullable NSArray<INMediaItem *> *)mediaItems
                       mediaSearch:(nullable INMediaSearch *)mediaSearch NS_DESIGNATED_INITIALIZER;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSArray<INMediaItem *> *mediaItems;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) INMediaSearch *mediaSearch;
@end
INTENTS_EXTERN API_AVAILABLE(ios(13.0))
@interface INSearchForMediaIntentResponse : INIntentResponse
- (instancetype)init NS_UNAVAILABLE;
- (instancetype)initWithCode:(INSearchForMediaIntentResponseCode)code userActivity:(nullable NSUserActivity *)userActivity NS_DESIGNATED_INITIALIZER;
@property (readonly, NS_NONATOMIC_IOSONLY) INSearchForMediaIntentResponseCode code;
@property (copy, nullable, NS_NONATOMIC_IOSONLY) NSArray<INMediaItem *> *mediaItems;
@end
API_AVAILABLE(ios(13.0))
@protocol INSearchForMediaIntentHandling <NSObject>
@required
- (void)handleSearchForMedia:(INSearchForMediaIntent *)intent
                  completion:(void (^)(INSearchForMediaIntentResponse *response))completion NS_SWIFT_NAME(handle(intent:completion:));
@optional
- (void)confirmSearchForMedia:(INSearchForMediaIntent *)intent
                   completion:(void (^)(INSearchForMediaIntentResponse *response))completion NS_SWIFT_NAME(confirm(intent:completion:));
@end
NS_ASSUME_NONNULL_END
