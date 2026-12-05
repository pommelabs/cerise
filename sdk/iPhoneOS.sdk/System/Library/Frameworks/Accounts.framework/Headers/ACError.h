/* cerise: Accounts' errors. */
#import <Foundation/Foundation.h>
FOUNDATION_EXPORT NSString * const ACErrorDomain API_DEPRECATED("", ios(5.0, 15.0));
typedef NS_ENUM(NSInteger, ACErrorCode) {
    ACErrorUnknown = 1,
    ACErrorAccountMissingRequiredProperty,
    ACErrorAccountAuthenticationFailed,
    ACErrorAccountTypeInvalid,
    ACErrorAccountAlreadyExists,
    ACErrorAccountNotFound,
    ACErrorPermissionDenied,
    ACErrorAccessInfoInvalid,
    ACErrorClientPermissionDenied,
    ACErrorAccessDeniedByProtectionPolicy,
    ACErrorCredentialNotFound,
    ACErrorFetchCredentialFailed,
    ACErrorStoreCredentialFailed,
    ACErrorRemoveCredentialFailed,
    ACErrorUpdatingNonexistentAccount,
    ACErrorInvalidClientBundleID,
    ACErrorDeniedByPlugin,
    ACErrorCoreDataSaveFailed,
    ACErrorFailedSerializingAccountInfo,
    ACErrorInvalidCommand,
    ACErrorMissingTransportMessageID,
    ACErrorCredentialItemNotFound,
    ACErrorCredentialItemNotExpired,
} API_DEPRECATED("", ios(5.0, 15.0));
