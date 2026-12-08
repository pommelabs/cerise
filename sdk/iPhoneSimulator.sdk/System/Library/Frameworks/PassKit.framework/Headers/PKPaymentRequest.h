/* cerise: PKPaymentRequest, which describes an Apple Pay payment. */
#import <Foundation/Foundation.h>
#import <PassKit/PKConstants.h>
#import <PassKit/PKContact.h>
#import <PassKit/PKPaymentSummaryItem.h>
NS_ASSUME_NONNULL_BEGIN
PK_EXTERN API_AVAILABLE(ios(8.0))
@interface PKPaymentRequest : NSObject
@property (nonatomic, copy) NSString *merchantIdentifier;
@property (nonatomic, copy) NSString *countryCode;
@property (nonatomic, copy) NSArray<PKPaymentNetwork> *supportedNetworks;
@property (nonatomic, assign) PKMerchantCapability merchantCapabilities;
@property (nonatomic, copy) NSArray<PKPaymentSummaryItem *> *paymentSummaryItems;
@property (nonatomic, copy) NSString *currencyCode;
@property (nonatomic, strong) NSSet<PKContactField> *requiredBillingContactFields API_AVAILABLE(ios(11.0));
@property (nonatomic, strong) NSSet<PKContactField> *requiredShippingContactFields API_AVAILABLE(ios(11.0));
@property (nonatomic, strong, nullable) PKContact *billingContact API_AVAILABLE(ios(9.0));
@property (nonatomic, strong, nullable) PKContact *shippingContact API_AVAILABLE(ios(9.0));
@property (nonatomic, copy, nullable) NSData *applicationData;
@property (nonatomic, copy, nullable) NSSet<NSString *> *supportedCountries API_AVAILABLE(ios(11.0));
@end
NS_ASSUME_NONNULL_END
