/* cerise: SKPaymentTransaction, a payment in the payment queue. */
#import <StoreKit/SKPayment.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, SKPaymentTransactionState) {
    SKPaymentTransactionStatePurchasing,
    SKPaymentTransactionStatePurchased,
    SKPaymentTransactionStateFailed,
    SKPaymentTransactionStateRestored,
    SKPaymentTransactionStateDeferred API_AVAILABLE(ios(8.0)),
} API_AVAILABLE(ios(3.0));

API_AVAILABLE(ios(3.0))
@interface SKPaymentTransaction : NSObject
@property (nonatomic, readonly, nullable) NSError *error;
@property (nonatomic, readonly, nullable) SKPaymentTransaction *originalTransaction;
@property (nonatomic, readonly) SKPayment *payment;
@property (nonatomic, readonly, nullable) NSDate *transactionDate;
@property (nonatomic, readonly, nullable) NSString *transactionIdentifier;
@property (nonatomic, readonly, nullable) NSData *transactionReceipt API_DEPRECATED("Use NSBundle's appStoreReceiptURL", ios(3.0, 7.0));
@property (nonatomic, readonly) SKPaymentTransactionState transactionState;
@end
NS_ASSUME_NONNULL_END
