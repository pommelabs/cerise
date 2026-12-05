/* cerise: errors an AutoFill credential provider extension reports. */
#import <AuthenticationServices/ASFoundation.h>
NS_ASSUME_NONNULL_BEGIN
AS_EXTERN NSErrorDomain const ASExtensionErrorDomain API_AVAILABLE(ios(12.0));
typedef NS_ERROR_ENUM(ASExtensionErrorDomain, ASExtensionErrorCode) {
  ASExtensionErrorCodeFailed = 0,
  ASExtensionErrorCodeUserCanceled = 1,
  ASExtensionErrorCodeUserInteractionRequired = 100,
  ASExtensionErrorCodeCredentialIdentityNotFound = 101,
} API_AVAILABLE(ios(12.0));
AS_EXTERN NSErrorUserInfoKey const ASExtensionLocalizedFailureReasonErrorKey API_AVAILABLE(ios(17.4));
NS_ASSUME_NONNULL_END
