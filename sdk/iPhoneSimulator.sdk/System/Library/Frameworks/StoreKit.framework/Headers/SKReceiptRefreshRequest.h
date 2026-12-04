/* cerise: SKReceiptRefreshRequest, which fetches a fresh App Store receipt. */
#import <StoreKit/SKRequest.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(7.0))
@interface SKReceiptRefreshRequest : SKRequest
- (instancetype)initWithReceiptProperties:(nullable NSDictionary<NSString *, id> *)properties;
@property (nonatomic, readonly, nullable) NSDictionary<NSString *, id> *receiptProperties;
@end
SK_EXTERN NSString *const SKReceiptPropertyIsExpired API_AVAILABLE(ios(7.0));
SK_EXTERN NSString *const SKReceiptPropertyIsRevoked API_AVAILABLE(ios(7.0));
SK_EXTERN NSString *const SKReceiptPropertyIsVolumePurchase API_AVAILABLE(ios(7.0));
NS_ASSUME_NONNULL_END
