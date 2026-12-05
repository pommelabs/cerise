/* cerise: AAAttribution, the token Apple Ads attribution uses. cerise has
   no ad network, so the token call fails with an error. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN

FOUNDATION_EXPORT NSErrorDomain const AAAttributionErrorDomain API_AVAILABLE(ios(14.3));

typedef NS_ERROR_ENUM(AAAttributionErrorDomain, AAAttributionErrorCode) {
    AAAttributionErrorCodeNetworkError = 1,
    AAAttributionErrorCodeInternalError = 2,
    AAAttributionErrorCodePlatformNotSupported = 3,
} API_AVAILABLE(ios(14.3));

API_AVAILABLE(ios(14.3))
@interface AAAttribution : NSObject
+ (nullable NSString *)attributionTokenWithError:(NSError *_Nullable *_Nullable)error NS_SWIFT_NAME(attributionToken());
@end

NS_ASSUME_NONNULL_END
