/* cerise: certificates. */
#ifndef _CERISE_SECURITY_SECCERTIFICATE_H_
#define _CERISE_SECURITY_SECCERTIFICATE_H_
#include <Security/SecBase.h>
CF_ASSUME_NONNULL_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
CF_EXTERN_C_BEGIN
CFTypeID SecCertificateGetTypeID(void);
SecCertificateRef _Nullable SecCertificateCreateWithData(CFAllocatorRef _Nullable allocator, CFDataRef data);
CFDataRef SecCertificateCopyData(SecCertificateRef certificate);
CFStringRef _Nullable SecCertificateCopySubjectSummary(SecCertificateRef certificate);
OSStatus SecCertificateCopyCommonName(SecCertificateRef certificate, CFStringRef * _Nonnull CF_RETURNS_RETAINED commonName) API_AVAILABLE(ios(10.3));
OSStatus SecCertificateCopyEmailAddresses(SecCertificateRef certificate, CFArrayRef * _Nonnull CF_RETURNS_RETAINED emailAddresses) API_AVAILABLE(ios(10.3));
CFDataRef _Nullable SecCertificateCopyNormalizedIssuerSequence(SecCertificateRef certificate) API_AVAILABLE(ios(10.3));
CFDataRef _Nullable SecCertificateCopyNormalizedSubjectSequence(SecCertificateRef certificate) API_AVAILABLE(ios(10.3));
SecKeyRef _Nullable SecCertificateCopyKey(SecCertificateRef certificate) API_AVAILABLE(ios(12.0));
CFDataRef _Nullable SecCertificateCopySerialNumberData(SecCertificateRef certificate, CFErrorRef * _Nullable error) API_AVAILABLE(ios(11.0));
CFDateRef _Nullable SecCertificateCopyNotValidBeforeDate(SecCertificateRef certificate) API_AVAILABLE(ios(18.0));
CFDateRef _Nullable SecCertificateCopyNotValidAfterDate(SecCertificateRef certificate) API_AVAILABLE(ios(18.0));
CF_EXTERN_C_END
CF_IMPLICIT_BRIDGING_DISABLED
CF_ASSUME_NONNULL_END
#endif
