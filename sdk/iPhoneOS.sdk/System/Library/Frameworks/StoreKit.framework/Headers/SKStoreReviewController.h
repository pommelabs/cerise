/* cerise: SKStoreReviewController, the system's rate-this-app prompt. */
#import <StoreKit/StoreKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(10.3))
@interface SKStoreReviewController : NSObject
+ (void)requestReviewInScene:(UIWindowScene *)windowScene API_AVAILABLE(ios(14.0));
+ (void)requestReview API_DEPRECATED("Use requestReviewInScene:", ios(10.3, 14.0));
@end
NS_ASSUME_NONNULL_END
