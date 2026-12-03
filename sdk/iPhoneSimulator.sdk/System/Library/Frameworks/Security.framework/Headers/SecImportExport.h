/* cerise: importing PKCS #12 data. */
#ifndef _CERISE_SECURITY_SECIMPORTEXPORT_H_
#define _CERISE_SECURITY_SECIMPORTEXPORT_H_
#include <Security/SecBase.h>
CF_ASSUME_NONNULL_BEGIN
CF_EXTERN_C_BEGIN
extern const CFStringRef kSecImportExportPassphrase;
extern const CFStringRef kSecImportItemLabel;
extern const CFStringRef kSecImportItemKeyID;
extern const CFStringRef kSecImportItemTrust;
extern const CFStringRef kSecImportItemCertChain;
extern const CFStringRef kSecImportItemIdentity;
OSStatus SecPKCS12Import(CFDataRef pkcs12_data, CFDictionaryRef options, CFArrayRef * _Nonnull CF_RETURNS_RETAINED items);
CF_EXTERN_C_END
CF_ASSUME_NONNULL_END
#endif
