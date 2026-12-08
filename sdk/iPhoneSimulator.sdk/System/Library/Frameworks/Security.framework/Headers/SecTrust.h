/* cerise: certificate trust evaluation. */
#ifndef _CERISE_SECURITY_SECTRUST_H_
#define _CERISE_SECURITY_SECTRUST_H_
#include <Security/SecBase.h>
#include <dispatch/dispatch.h>
CF_ASSUME_NONNULL_BEGIN
CF_EXTERN_C_BEGIN
typedef CF_ENUM(uint32_t, SecTrustResultType) {
    kSecTrustResultInvalid = 0,
    kSecTrustResultProceed = 1,
    kSecTrustResultConfirm = 2,
    kSecTrustResultDeny = 3,
    kSecTrustResultUnspecified = 4,
    kSecTrustResultRecoverableTrustFailure = 5,
    kSecTrustResultFatalTrustFailure = 6,
    kSecTrustResultOtherError = 7,
};
typedef void (^SecTrustCallback)(SecTrustRef trustRef, SecTrustResultType trustResult);
typedef void (^SecTrustWithErrorCallback)(SecTrustRef trustRef, bool result, CFErrorRef _Nullable error);
extern const CFStringRef kSecPropertyTypeTitle API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecPropertyTypeError API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecTrustEvaluationDate API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecTrustExtendedValidation API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecTrustOrganizationName API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecTrustResultValue API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecTrustRevocationChecked API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecTrustRevocationValidUntilDate API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecTrustCertificateTransparency API_AVAILABLE(ios(9.0));
CF_IMPLICIT_BRIDGING_ENABLED
CFTypeID SecTrustGetTypeID(void);
OSStatus SecTrustCreateWithCertificates(CFTypeRef certificates, CFTypeRef _Nullable policies, SecTrustRef * _Nonnull CF_RETURNS_RETAINED trust);
OSStatus SecTrustSetPolicies(SecTrustRef trust, CFTypeRef policies) API_AVAILABLE(ios(6.0));
OSStatus SecTrustCopyPolicies(SecTrustRef trust, CFArrayRef * _Nonnull CF_RETURNS_RETAINED policies) API_AVAILABLE(ios(7.0));
OSStatus SecTrustSetNetworkFetchAllowed(SecTrustRef trust, Boolean allowFetch) API_AVAILABLE(ios(7.0));
OSStatus SecTrustGetNetworkFetchAllowed(SecTrustRef trust, Boolean *allowFetch) API_AVAILABLE(ios(7.0));
OSStatus SecTrustSetAnchorCertificates(SecTrustRef trust, CFArrayRef _Nullable anchorCertificates);
OSStatus SecTrustSetAnchorCertificatesOnly(SecTrustRef trust, Boolean anchorCertificatesOnly);
OSStatus SecTrustCopyCustomAnchorCertificates(SecTrustRef trust, CFArrayRef * _Nonnull CF_RETURNS_RETAINED anchors) API_AVAILABLE(ios(7.0));
OSStatus SecTrustSetVerifyDate(SecTrustRef trust, CFDateRef verifyDate);
CFAbsoluteTime SecTrustGetVerifyTime(SecTrustRef trust);
OSStatus SecTrustEvaluate(SecTrustRef trust, SecTrustResultType *result) API_DEPRECATED("Use SecTrustEvaluateWithError", ios(2.0, 13.0));
OSStatus SecTrustEvaluateAsync(SecTrustRef trust, dispatch_queue_t _Nullable queue, SecTrustCallback result) API_DEPRECATED("Use SecTrustEvaluateAsyncWithError", ios(7.0, 13.0));
bool SecTrustEvaluateWithError(SecTrustRef trust, CFErrorRef _Nullable * _Nullable CF_RETURNS_RETAINED error) API_AVAILABLE(ios(12.0));
OSStatus SecTrustEvaluateAsyncWithError(SecTrustRef trust, dispatch_queue_t queue, SecTrustWithErrorCallback result) API_AVAILABLE(ios(13.0));
OSStatus SecTrustGetTrustResult(SecTrustRef trust, SecTrustResultType *result) API_AVAILABLE(ios(7.0));
SecKeyRef _Nullable SecTrustCopyPublicKey(SecTrustRef trust) API_DEPRECATED("Use SecTrustCopyKey", ios(2.0, 14.0));
SecKeyRef _Nullable SecTrustCopyKey(SecTrustRef trust) API_AVAILABLE(ios(14.0));
CFIndex SecTrustGetCertificateCount(SecTrustRef trust);
SecCertificateRef _Nullable SecTrustGetCertificateAtIndex(SecTrustRef trust, CFIndex ix) API_DEPRECATED("Use SecTrustCopyCertificateChain", ios(2.0, 15.0));
CFArrayRef _Nullable SecTrustCopyCertificateChain(SecTrustRef trust) API_AVAILABLE(ios(15.0));
CFDataRef SecTrustCopyExceptions(SecTrustRef trust) API_AVAILABLE(ios(4.0));
bool SecTrustSetExceptions(SecTrustRef trust, CFDataRef _Nullable exceptions) API_AVAILABLE(ios(4.0));
CFArrayRef _Nullable SecTrustCopyProperties(SecTrustRef trust) API_DEPRECATED("Use SecTrustEvaluateWithError", ios(2.0, 15.0));
CFDictionaryRef _Nullable SecTrustCopyResult(SecTrustRef trust) API_AVAILABLE(ios(7.0));
OSStatus SecTrustSetOCSPResponse(SecTrustRef trust, CFTypeRef _Nullable responseData) API_AVAILABLE(ios(7.0));
OSStatus SecTrustSetSignedCertificateTimestamps(SecTrustRef trust, CFArrayRef _Nullable sctArray) API_AVAILABLE(ios(12.1.1));
CF_IMPLICIT_BRIDGING_DISABLED
CF_EXTERN_C_END
CF_ASSUME_NONNULL_END
#endif
