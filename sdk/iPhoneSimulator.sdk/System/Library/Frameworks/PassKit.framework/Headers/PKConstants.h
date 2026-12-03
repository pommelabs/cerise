/* cerise: PassKit's common definitions and payment network names. */
#import <Foundation/Foundation.h>
#define PK_EXTERN extern __attribute__((visibility("default")))
NS_ASSUME_NONNULL_BEGIN
typedef NSString *PKPaymentNetwork NS_TYPED_EXTENSIBLE_ENUM API_AVAILABLE(ios(10.0));
PK_EXTERN PKPaymentNetwork const PKPaymentNetworkAmex API_AVAILABLE(ios(8.0));
PK_EXTERN PKPaymentNetwork const PKPaymentNetworkDiscover API_AVAILABLE(ios(9.0));
PK_EXTERN PKPaymentNetwork const PKPaymentNetworkMaestro API_AVAILABLE(ios(12.0));
PK_EXTERN PKPaymentNetwork const PKPaymentNetworkMasterCard API_AVAILABLE(ios(8.0));
PK_EXTERN PKPaymentNetwork const PKPaymentNetworkVisa API_AVAILABLE(ios(8.0));
PK_EXTERN PKPaymentNetwork const PKPaymentNetworkJCB API_AVAILABLE(ios(10.1));
PK_EXTERN PKPaymentNetwork const PKPaymentNetworkChinaUnionPay API_AVAILABLE(ios(9.2));
PK_EXTERN PKPaymentNetwork const PKPaymentNetworkInterac API_AVAILABLE(ios(9.2));
PK_EXTERN PKPaymentNetwork const PKPaymentNetworkElectron API_AVAILABLE(ios(12.0));
typedef NSString *PKContactField NS_TYPED_ENUM API_AVAILABLE(ios(11.0));
PK_EXTERN PKContactField const PKContactFieldPostalAddress API_AVAILABLE(ios(11.0));
PK_EXTERN PKContactField const PKContactFieldEmailAddress API_AVAILABLE(ios(11.0));
PK_EXTERN PKContactField const PKContactFieldPhoneNumber API_AVAILABLE(ios(11.0));
PK_EXTERN PKContactField const PKContactFieldName API_AVAILABLE(ios(11.0));
typedef NS_OPTIONS(NSUInteger, PKMerchantCapability) {
    PKMerchantCapability3DS = 1UL << 0,
    PKMerchantCapabilityEMV = 1UL << 1,
    PKMerchantCapabilityCredit = 1UL << 2,
    PKMerchantCapabilityDebit = 1UL << 3,
} API_AVAILABLE(ios(8.0));
typedef NS_ENUM(NSInteger, PKPaymentAuthorizationStatus) {
    PKPaymentAuthorizationStatusSuccess,
    PKPaymentAuthorizationStatusFailure,
} API_AVAILABLE(ios(8.0));
typedef NS_ENUM(NSUInteger, PKPaymentMethodType) {
    PKPaymentMethodTypeUnknown = 0,
    PKPaymentMethodTypeDebit,
    PKPaymentMethodTypeCredit,
    PKPaymentMethodTypePrepaid,
    PKPaymentMethodTypeStore,
    PKPaymentMethodTypeEMoney,
} API_AVAILABLE(ios(9.0));
NS_ASSUME_NONNULL_END
