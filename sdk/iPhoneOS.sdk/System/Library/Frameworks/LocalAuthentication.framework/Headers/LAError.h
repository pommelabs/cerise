/* cerise: LocalAuthentication's error codes. */
#import <Foundation/Foundation.h>
extern NSString *const __nonnull LAErrorDomain API_AVAILABLE(ios(8.3));
typedef NS_ERROR_ENUM(LAErrorDomain, LAError) {
    LAErrorAuthenticationFailed = -1,
    LAErrorUserCancel = -2,
    LAErrorUserFallback = -3,
    LAErrorSystemCancel = -4,
    LAErrorPasscodeNotSet = -5,
    LAErrorTouchIDNotAvailable API_DEPRECATED_WITH_REPLACEMENT("LAErrorBiometryNotAvailable", ios(8.0, 11.0)) = -6,
    LAErrorTouchIDNotEnrolled API_DEPRECATED_WITH_REPLACEMENT("LAErrorBiometryNotEnrolled", ios(8.0, 11.0)) = -7,
    LAErrorTouchIDLockout API_DEPRECATED_WITH_REPLACEMENT("LAErrorBiometryLockout", ios(9.0, 11.0)) = -8,
    LAErrorAppCancel = -9,
    LAErrorInvalidContext = -10,
    LAErrorBiometryNotAvailable API_AVAILABLE(ios(11.0)) = -6,
    LAErrorBiometryNotEnrolled API_AVAILABLE(ios(11.0)) = -7,
    LAErrorBiometryLockout API_AVAILABLE(ios(11.0)) = -8,
    LAErrorNotInteractive = -1004,
    LAErrorCompanionNotAvailable API_AVAILABLE(ios(18.0)) = -11,
};
