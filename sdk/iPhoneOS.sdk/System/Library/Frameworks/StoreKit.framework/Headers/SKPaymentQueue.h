/* cerise: SKPaymentQueue and its transaction observers. */
#import <StoreKit/SKPaymentTransaction.h>
NS_ASSUME_NONNULL_BEGIN
@protocol SKPaymentTransactionObserver;

API_AVAILABLE(ios(13.0))
@interface SKStorefront : NSObject
@property (nonatomic, readonly) NSString *countryCode;
@property (nonatomic, readonly) NSString *identifier;
@end

API_AVAILABLE(ios(3.0))
@interface SKPaymentQueue : NSObject
+ (instancetype)defaultQueue;
+ (BOOL)canMakePayments;
@property (nonatomic, readonly, nullable) SKStorefront *storefront API_AVAILABLE(ios(13.0));
- (void)addPayment:(SKPayment *)payment;
- (void)restoreCompletedTransactions API_AVAILABLE(ios(3.0));
- (void)restoreCompletedTransactionsWithApplicationUsername:(nullable NSString *)username API_AVAILABLE(ios(7.0));
- (void)finishTransaction:(SKPaymentTransaction *)transaction;
- (void)addTransactionObserver:(id<SKPaymentTransactionObserver>)observer;
- (void)removeTransactionObserver:(id<SKPaymentTransactionObserver>)observer;
@property (nonatomic, readonly) NSArray<id<SKPaymentTransactionObserver>> *transactionObservers API_AVAILABLE(ios(14.0));
@property (nonatomic, readonly) NSArray<SKPaymentTransaction *> *transactions;
- (void)presentCodeRedemptionSheet API_AVAILABLE(ios(14.0));
- (void)showPriceConsentIfNeeded API_AVAILABLE(ios(13.4));
@end

@protocol SKPaymentTransactionObserver <NSObject>
@required
- (void)paymentQueue:(SKPaymentQueue *)queue updatedTransactions:(NSArray<SKPaymentTransaction *> *)transactions API_AVAILABLE(ios(3.0));
@optional
- (void)paymentQueue:(SKPaymentQueue *)queue removedTransactions:(NSArray<SKPaymentTransaction *> *)transactions API_AVAILABLE(ios(3.0));
- (void)paymentQueue:(SKPaymentQueue *)queue restoreCompletedTransactionsFailedWithError:(NSError *)error API_AVAILABLE(ios(3.0));
- (void)paymentQueueRestoreCompletedTransactionsFinished:(SKPaymentQueue *)queue API_AVAILABLE(ios(3.0));
- (BOOL)paymentQueue:(SKPaymentQueue *)queue shouldAddStorePayment:(SKPayment *)payment forProduct:(SKProduct *)product API_AVAILABLE(ios(11.0));
- (void)paymentQueueDidChangeStorefront:(SKPaymentQueue *)queue API_AVAILABLE(ios(13.0));
@end
NS_ASSUME_NONNULL_END
