/* cerise: SecItem, the keychain item API. */
#ifndef _CERISE_SECURITY_SECITEM_H_
#define _CERISE_SECURITY_SECITEM_H_
#include <Security/SecBase.h>
CF_ASSUME_NONNULL_BEGIN
CF_EXTERN_C_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
/* Item classes. */
extern const CFStringRef kSecClass;
extern const CFStringRef kSecClassGenericPassword;
extern const CFStringRef kSecClassInternetPassword;
extern const CFStringRef kSecClassCertificate;
extern const CFStringRef kSecClassKey;
extern const CFStringRef kSecClassIdentity;
/* Attribute keys. */
extern const CFStringRef kSecAttrAccessControl API_AVAILABLE(ios(8.0));
extern const CFStringRef kSecAttrAccessible API_AVAILABLE(ios(4.0));
extern const CFStringRef kSecAttrAccessGroup;
extern const CFStringRef kSecAttrSynchronizable API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecAttrSynchronizableAny API_AVAILABLE(ios(7.0));
extern const CFStringRef kSecAttrCreationDate;
extern const CFStringRef kSecAttrModificationDate;
extern const CFStringRef kSecAttrDescription;
extern const CFStringRef kSecAttrComment;
extern const CFStringRef kSecAttrCreator;
extern const CFStringRef kSecAttrType;
extern const CFStringRef kSecAttrLabel;
extern const CFStringRef kSecAttrIsInvisible;
extern const CFStringRef kSecAttrIsNegative;
extern const CFStringRef kSecAttrAccount;
extern const CFStringRef kSecAttrService;
extern const CFStringRef kSecAttrGeneric;
extern const CFStringRef kSecAttrSecurityDomain;
extern const CFStringRef kSecAttrServer;
extern const CFStringRef kSecAttrProtocol;
extern const CFStringRef kSecAttrAuthenticationType;
extern const CFStringRef kSecAttrPort;
extern const CFStringRef kSecAttrPath;
extern const CFStringRef kSecAttrSubject;
extern const CFStringRef kSecAttrIssuer;
extern const CFStringRef kSecAttrSerialNumber;
extern const CFStringRef kSecAttrSubjectKeyID;
extern const CFStringRef kSecAttrPublicKeyHash;
extern const CFStringRef kSecAttrCertificateType;
extern const CFStringRef kSecAttrCertificateEncoding;
extern const CFStringRef kSecAttrKeyClass;
extern const CFStringRef kSecAttrApplicationLabel;
extern const CFStringRef kSecAttrIsPermanent;
extern const CFStringRef kSecAttrIsSensitive;
extern const CFStringRef kSecAttrIsExtractable;
extern const CFStringRef kSecAttrApplicationTag;
extern const CFStringRef kSecAttrKeyType;
extern const CFStringRef kSecAttrKeySizeInBits;
extern const CFStringRef kSecAttrEffectiveKeySize;
extern const CFStringRef kSecAttrCanEncrypt;
extern const CFStringRef kSecAttrCanDecrypt;
extern const CFStringRef kSecAttrCanDerive;
extern const CFStringRef kSecAttrCanSign;
extern const CFStringRef kSecAttrCanVerify;
extern const CFStringRef kSecAttrCanWrap;
extern const CFStringRef kSecAttrCanUnwrap;
extern const CFStringRef kSecAttrTokenID API_AVAILABLE(ios(9.0));
/* Accessibility values. */
extern const CFStringRef kSecAttrAccessibleWhenPasscodeSetThisDeviceOnly API_AVAILABLE(ios(8.0));
extern const CFStringRef kSecAttrAccessibleWhenUnlockedThisDeviceOnly API_AVAILABLE(ios(4.0));
extern const CFStringRef kSecAttrAccessibleWhenUnlocked API_AVAILABLE(ios(4.0));
extern const CFStringRef kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly API_AVAILABLE(ios(4.0));
extern const CFStringRef kSecAttrAccessibleAfterFirstUnlock API_AVAILABLE(ios(4.0));
extern const CFStringRef kSecAttrAccessibleAlways API_AVAILABLE(ios(4.0));
extern const CFStringRef kSecAttrAccessibleAlwaysThisDeviceOnly API_AVAILABLE(ios(4.0));
/* Key types and classes. */
extern const CFStringRef kSecAttrKeyTypeRSA;
extern const CFStringRef kSecAttrKeyTypeEC API_AVAILABLE(ios(4.0));
extern const CFStringRef kSecAttrKeyTypeECSECPrimeRandom API_AVAILABLE(ios(10.0));
extern const CFStringRef kSecAttrKeyClassPublic;
extern const CFStringRef kSecAttrKeyClassPrivate;
extern const CFStringRef kSecAttrKeyClassSymmetric;
extern const CFStringRef kSecAttrTokenIDSecureEnclave API_AVAILABLE(ios(9.0));
/* Search keys. */
extern const CFStringRef kSecMatchPolicy;
extern const CFStringRef kSecMatchItemList;
extern const CFStringRef kSecMatchSearchList;
extern const CFStringRef kSecMatchIssuers;
extern const CFStringRef kSecMatchEmailAddressIfPresent;
extern const CFStringRef kSecMatchSubjectContains;
extern const CFStringRef kSecMatchCaseInsensitive;
extern const CFStringRef kSecMatchTrustedOnly;
extern const CFStringRef kSecMatchValidOnDate;
extern const CFStringRef kSecMatchLimit;
extern const CFStringRef kSecMatchLimitOne;
extern const CFStringRef kSecMatchLimitAll;
/* Return keys. */
extern const CFStringRef kSecReturnData;
extern const CFStringRef kSecReturnAttributes;
extern const CFStringRef kSecReturnRef;
extern const CFStringRef kSecReturnPersistentRef;
/* Value keys. */
extern const CFStringRef kSecValueData;
extern const CFStringRef kSecValueRef;
extern const CFStringRef kSecValuePersistentRef;
/* Other keys. */
extern const CFStringRef kSecUseOperationPrompt API_AVAILABLE(ios(8.0));
extern const CFStringRef kSecUseAuthenticationUI API_AVAILABLE(ios(9.0));
extern const CFStringRef kSecUseAuthenticationContext API_AVAILABLE(ios(9.0));
extern const CFStringRef kSecUseDataProtectionKeychain API_AVAILABLE(ios(13.0));
extern const CFStringRef kSecUseAuthenticationUIAllow API_AVAILABLE(ios(9.0));
extern const CFStringRef kSecUseAuthenticationUIFail API_AVAILABLE(ios(9.0));
extern const CFStringRef kSecUseAuthenticationUISkip API_AVAILABLE(ios(9.0));
OSStatus SecItemCopyMatching(CFDictionaryRef query, CFTypeRef * _Nullable CF_RETURNS_RETAINED result);
OSStatus SecItemAdd(CFDictionaryRef attributes, CFTypeRef * _Nullable CF_RETURNS_RETAINED result);
OSStatus SecItemUpdate(CFDictionaryRef query, CFDictionaryRef attributesToUpdate);
OSStatus SecItemDelete(CFDictionaryRef query);
CF_IMPLICIT_BRIDGING_DISABLED
CF_EXTERN_C_END
CF_ASSUME_NONNULL_END
#endif
