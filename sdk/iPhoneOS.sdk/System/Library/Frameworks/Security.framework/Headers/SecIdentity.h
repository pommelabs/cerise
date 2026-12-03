/* cerise: identities (a certificate with its private key). */
#ifndef _CERISE_SECURITY_SECIDENTITY_H_
#define _CERISE_SECURITY_SECIDENTITY_H_
#include <Security/SecBase.h>
CF_ASSUME_NONNULL_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
CF_EXTERN_C_BEGIN
CFTypeID SecIdentityGetTypeID(void);
OSStatus SecIdentityCopyCertificate(SecIdentityRef identityRef, SecCertificateRef * _Nonnull CF_RETURNS_RETAINED certificateRef);
OSStatus SecIdentityCopyPrivateKey(SecIdentityRef identityRef, SecKeyRef * _Nonnull CF_RETURNS_RETAINED privateKeyRef);
SecIdentityRef _Nullable SecIdentityCreate(CFAllocatorRef _Nullable allocator, SecCertificateRef certificate, SecKeyRef privateKey) API_AVAILABLE(ios(18.0));
CF_EXTERN_C_END
CF_IMPLICIT_BRIDGING_DISABLED
CF_ASSUME_NONNULL_END
#endif
