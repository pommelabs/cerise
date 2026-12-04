/* cerise: StoreKit's error domain and codes. */
#import <StoreKit/StoreKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
SK_EXTERN NSString *const SKErrorDomain API_AVAILABLE(ios(3.0));
typedef NS_ENUM(NSInteger, SKErrorCode) {
    SKErrorUnknown,
    SKErrorClientInvalid,
    SKErrorPaymentCancelled,
    SKErrorPaymentInvalid,
    SKErrorPaymentNotAllowed,
    SKErrorStoreProductNotAvailable,
    SKErrorCloudServicePermissionDenied,
    SKErrorCloudServiceNetworkConnectionFailed,
    SKErrorCloudServiceRevoked,
    SKErrorPrivacyAcknowledgementRequired,
    SKErrorUnauthorizedRequestData,
    SKErrorInvalidOfferIdentifier,
    SKErrorInvalidSignature,
    SKErrorMissingOfferParams,
    SKErrorInvalidOfferPrice,
    SKErrorOverlayCancelled,
    SKErrorOverlayInvalidConfiguration,
    SKErrorOverlayTimeout,
    SKErrorIneligibleForOffer,
    SKErrorUnsupportedPlatform,
    SKErrorOverlayPresentedInBackgroundScene,
} API_AVAILABLE(ios(3.0));
NS_ASSUME_NONNULL_END
