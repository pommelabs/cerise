/* cerise: trust policies. */
#ifndef _CERISE_SECURITY_SECPOLICY_H_
#define _CERISE_SECURITY_SECPOLICY_H_
#include <Security/SecBase.h>
CF_ASSUME_NONNULL_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
CF_EXTERN_C_BEGIN
extern const CFStringRef kSecPolicyAppleX509Basic API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecPolicyAppleSSL API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecPolicyAppleRevocation API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecPolicyOid API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecPolicyName API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecPolicyClient API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecPolicyRevocationFlags API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecPolicyTeamIdentifier API_AVAILABLE(ios(7.0));
CF_ENUM(CFOptionFlags) {
    kSecRevocationOCSPMethod = (1 << 0),
    kSecRevocationCRLMethod = (1 << 1),
    kSecRevocationPreferCRL = (1 << 2),
    kSecRevocationRequirePositiveResponse = (1 << 3),
    kSecRevocationNetworkAccessDisabled = (1 << 4),
    kSecRevocationUseAnyAvailableMethod = (kSecRevocationOCSPMethod | kSecRevocationCRLMethod),
};
CFTypeID SecPolicyGetTypeID(void);
CFDictionaryRef _Nullable SecPolicyCopyProperties(SecPolicyRef policyRef) API_AVAILABLE(ios(7.0));
SecPolicyRef SecPolicyCreateBasicX509(void);
SecPolicyRef SecPolicyCreateSSL(Boolean server, CFStringRef _Nullable hostname);
SecPolicyRef _Nullable SecPolicyCreateRevocation(CFOptionFlags revocationFlags) API_AVAILABLE(ios(7.0));
SecPolicyRef _Nullable SecPolicyCreateWithProperties(CFTypeRef policyIdentifier, CFDictionaryRef _Nullable properties) API_AVAILABLE(ios(7.0));
CF_EXTERN_C_END
CF_IMPLICIT_BRIDGING_DISABLED
CF_ASSUME_NONNULL_END
#endif
