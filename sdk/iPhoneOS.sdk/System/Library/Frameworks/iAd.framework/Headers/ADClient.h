/* cerise: ADClient, the old Search Ads attribution client. cerise answers
   every request with an error, as iOS does since iAd's attribution ended. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN

FOUNDATION_EXPORT NSString *const ADClientErrorDomain API_DEPRECATED("Use AdServices", ios(7.1, 14.5));

typedef NS_ENUM(NSInteger, ADClientError) {
    ADClientErrorUnknown = 0,
    ADClientErrorTrackingRestrictedOrDenied = 1,
    ADClientErrorMissingData = 2,
    ADClientErrorCorruptResponse = 3,
    ADClientErrorRequestClientError = 4,
    ADClientErrorRequestServerError = 5,
    ADClientErrorRequestNetworkError = 6,
    ADClientErrorUnsupportedPlatform = 7,
    ADClientErrorLimitAdTracking = ADClientErrorTrackingRestrictedOrDenied,
} API_DEPRECATED("Use AdServices", ios(7.1, 14.5));

API_DEPRECATED("Use AdServices", ios(7.1, 14.5))
@interface ADClient : NSObject
+ (ADClient *)sharedClient;
- (void)requestAttributionDetailsWithBlock:(void (^)(NSDictionary<NSString *, NSObject *> *_Nullable attributionDetails, NSError *_Nullable error))completionHandler;
@end

NS_ASSUME_NONNULL_END
