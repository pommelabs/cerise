/* cerise: access control for keychain items and keys. */
#ifndef _CERISE_SECURITY_SECACCESSCONTROL_H_
#define _CERISE_SECURITY_SECACCESSCONTROL_H_
#include <Security/SecBase.h>
CF_ASSUME_NONNULL_BEGIN
CF_EXTERN_C_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
typedef CF_OPTIONS(CFOptionFlags, SecAccessControlCreateFlags) {
    kSecAccessControlUserPresence = 1u << 0,
    kSecAccessControlBiometryAny API_AVAILABLE(ios(11.3)) = 1u << 1,
    kSecAccessControlTouchIDAny API_DEPRECATED_WITH_REPLACEMENT("kSecAccessControlBiometryAny", ios(9.0, 11.3)) = 1u << 1,
    kSecAccessControlBiometryCurrentSet API_AVAILABLE(ios(11.3)) = 1u << 3,
    kSecAccessControlTouchIDCurrentSet API_DEPRECATED_WITH_REPLACEMENT("kSecAccessControlBiometryCurrentSet", ios(9.0, 11.3)) = 1u << 3,
    kSecAccessControlDevicePasscode = 1u << 4,
    kSecAccessControlWatch API_UNAVAILABLE(ios) = 1u << 5,
    kSecAccessControlOr = 1u << 14,
    kSecAccessControlAnd = 1u << 15,
    kSecAccessControlPrivateKeyUsage = 1u << 30,
    kSecAccessControlApplicationPassword = 1u << 31,
} API_AVAILABLE(ios(8.0));
CFTypeID SecAccessControlGetTypeID(void) API_AVAILABLE(ios(8.0));
SecAccessControlRef _Nullable SecAccessControlCreateWithFlags(CFAllocatorRef _Nullable allocator, CFTypeRef protection, SecAccessControlCreateFlags flags, CFErrorRef _Nullable * _Nullable error) API_AVAILABLE(ios(8.0));
CF_IMPLICIT_BRIDGING_DISABLED
CF_EXTERN_C_END
CF_ASSUME_NONNULL_END
#endif
