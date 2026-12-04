/* cerise: SKProductsRequest, which looks products up on the App Store. */
#import <StoreKit/SKRequest.h>
#import <StoreKit/SKProduct.h>
NS_ASSUME_NONNULL_BEGIN
@class SKProductsRequest, SKProductsResponse;

@protocol SKProductsRequestDelegate <SKRequestDelegate>
@required
- (void)productsRequest:(SKProductsRequest *)request didReceiveResponse:(SKProductsResponse *)response API_AVAILABLE(ios(3.0));
@end

API_AVAILABLE(ios(3.0))
@interface SKProductsRequest : SKRequest
- (instancetype)initWithProductIdentifiers:(NSSet<NSString *> *)productIdentifiers NS_DESIGNATED_INITIALIZER;
@property (nonatomic, weak, nullable) id<SKProductsRequestDelegate> delegate;
@end

API_AVAILABLE(ios(3.0))
@interface SKProductsResponse : NSObject
@property (nonatomic, readonly) NSArray<SKProduct *> *products;
@property (nonatomic, readonly) NSArray<NSString *> *invalidProductIdentifiers;
@end
NS_ASSUME_NONNULL_END
