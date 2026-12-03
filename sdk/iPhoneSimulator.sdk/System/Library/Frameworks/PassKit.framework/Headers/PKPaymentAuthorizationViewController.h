/* cerise: PKPaymentAuthorizationViewController, the Apple Pay payment
   sheet, its delegate, and the result the delegate reports back. */
#import <UIKit/UIKit.h>
#import <PassKit/PKConstants.h>
#import <PassKit/PKPayment.h>
#import <PassKit/PKPaymentRequest.h>
NS_ASSUME_NONNULL_BEGIN
@protocol PKPaymentAuthorizationViewControllerDelegate;
PK_EXTERN API_AVAILABLE(ios(11.0))
@interface PKPaymentAuthorizationResult : NSObject
- (instancetype)initWithStatus:(PKPaymentAuthorizationStatus)status errors:(nullable NSArray<NSError *> *)errors NS_DESIGNATED_INITIALIZER;
@property (nonatomic, assign) PKPaymentAuthorizationStatus status;
@property (nonatomic, copy, null_resettable) NSArray<NSError *> *errors;
@end
PK_EXTERN API_AVAILABLE(ios(8.0))
@interface PKPaymentAuthorizationViewController : UIViewController
+ (BOOL)canMakePayments;
+ (BOOL)canMakePaymentsUsingNetworks:(NSArray<PKPaymentNetwork> *)supportedNetworks;
+ (BOOL)canMakePaymentsUsingNetworks:(NSArray<PKPaymentNetwork> *)supportedNetworks capabilities:(PKMerchantCapability)capabilties API_AVAILABLE(ios(9.0));
- (nullable instancetype)initWithPaymentRequest:(PKPaymentRequest *)request NS_DESIGNATED_INITIALIZER;
@property (nonatomic, weak, nullable) id<PKPaymentAuthorizationViewControllerDelegate> delegate;
@end
API_AVAILABLE(ios(8.0))
@protocol PKPaymentAuthorizationViewControllerDelegate <NSObject>
@required
- (void)paymentAuthorizationViewControllerDidFinish:(PKPaymentAuthorizationViewController *)controller;
@optional
- (void)paymentAuthorizationViewController:(PKPaymentAuthorizationViewController *)controller
                       didAuthorizePayment:(PKPayment *)payment
                                   handler:(void (^)(PKPaymentAuthorizationResult *result))completion API_AVAILABLE(ios(11.0));
- (void)paymentAuthorizationViewControllerWillAuthorizePayment:(PKPaymentAuthorizationViewController *)controller API_AVAILABLE(ios(8.3));
@end
NS_ASSUME_NONNULL_END
