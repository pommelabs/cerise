/* cerise: SKPayment and SKMutablePayment, a request to buy a product. */
#import <StoreKit/SKProduct.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(3.0))
@interface SKPayment : NSObject <NSCopying, NSMutableCopying>
+ (instancetype)paymentWithProduct:(SKProduct *)product;
@property (nonatomic, copy, readonly) NSString *productIdentifier;
@property (nonatomic, copy, readonly, nullable) NSData *requestData;
@property (nonatomic, readonly) NSInteger quantity;
@property (nonatomic, copy, readonly, nullable) NSString *applicationUsername API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly) BOOL simulatesAskToBuyInSandbox API_AVAILABLE(ios(8.3));
@end

API_AVAILABLE(ios(3.0))
@interface SKMutablePayment : SKPayment
@property (nonatomic, copy, readwrite) NSString *productIdentifier;
@property (nonatomic, copy, readwrite, nullable) NSData *requestData;
@property (nonatomic, readwrite) NSInteger quantity;
@property (nonatomic, copy, readwrite, nullable) NSString *applicationUsername API_AVAILABLE(ios(7.0));
@property (nonatomic, readwrite) BOOL simulatesAskToBuyInSandbox API_AVAILABLE(ios(8.3));
@end
NS_ASSUME_NONNULL_END
