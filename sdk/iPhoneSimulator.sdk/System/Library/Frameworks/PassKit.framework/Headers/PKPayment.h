/* cerise: PKPayment, the result of an authorized Apple Pay payment, with
   its token and payment method. */
#import <Foundation/Foundation.h>
#import <PassKit/PKConstants.h>
#import <PassKit/PKContact.h>
NS_ASSUME_NONNULL_BEGIN
PK_EXTERN API_AVAILABLE(ios(9.0))
@interface PKPaymentMethod : NSObject
@property (nonatomic, copy, readonly, nullable) NSString *displayName;
@property (nonatomic, copy, readonly, nullable) PKPaymentNetwork network;
@property (nonatomic, readonly) PKPaymentMethodType type;
@end
PK_EXTERN API_AVAILABLE(ios(8.0))
@interface PKPaymentToken : NSObject
@property (nonatomic, strong, readonly) PKPaymentMethod *paymentMethod API_AVAILABLE(ios(9.0));
@property (nonatomic, copy, readonly) NSString *transactionIdentifier;
@property (nonatomic, copy, readonly) NSData *paymentData;
@end
PK_EXTERN API_AVAILABLE(ios(8.0))
@interface PKPayment : NSObject
@property (nonatomic, strong, readonly) PKPaymentToken *token;
@property (nonatomic, strong, readonly, nullable) PKContact *billingContact API_AVAILABLE(ios(9.0));
@property (nonatomic, strong, readonly, nullable) PKContact *shippingContact API_AVAILABLE(ios(9.0));
@end
NS_ASSUME_NONNULL_END
