/* cerise: cryptographic keys. */
#ifndef _CERISE_SECURITY_SECKEY_H_
#define _CERISE_SECURITY_SECKEY_H_
#include <Security/SecBase.h>
CF_ASSUME_NONNULL_BEGIN
CF_EXTERN_C_BEGIN
typedef CF_OPTIONS(uint32_t, SecPadding) {
    kSecPaddingNone = 0,
    kSecPaddingPKCS1 = 1,
    kSecPaddingOAEP = 2,
    kSecPaddingSigRaw = 0x4000,
    kSecPaddingPKCS1MD2 = 0x8000,
    kSecPaddingPKCS1MD5 = 0x8001,
    kSecPaddingPKCS1SHA1 = 0x8002,
    kSecPaddingPKCS1SHA224 = 0x8003,
    kSecPaddingPKCS1SHA256 = 0x8004,
    kSecPaddingPKCS1SHA384 = 0x8005,
    kSecPaddingPKCS1SHA512 = 0x8006,
};
typedef CF_ENUM(CFIndex, SecKeyOperationType) {
    kSecKeyOperationTypeSign = 0,
    kSecKeyOperationTypeVerify = 1,
    kSecKeyOperationTypeEncrypt = 2,
    kSecKeyOperationTypeDecrypt = 3,
    kSecKeyOperationTypeKeyExchange = 4,
};
typedef CFStringRef SecKeyAlgorithm CF_STRING_ENUM;
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureRaw API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureDigestPKCS1v15Raw API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureDigestPKCS1v15SHA1 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureDigestPKCS1v15SHA256 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureDigestPKCS1v15SHA384 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureDigestPKCS1v15SHA512 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureMessagePKCS1v15SHA1 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureMessagePKCS1v15SHA256 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureMessagePKCS1v15SHA384 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureMessagePKCS1v15SHA512 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureDigestPSSSHA256 API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureMessagePSSSHA256 API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureRFC4754 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureDigestX962 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureDigestX962SHA256 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureMessageX962SHA256 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureMessageX962SHA384 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureMessageX962SHA512 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSAEncryptionRaw API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSAEncryptionPKCS1 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSAEncryptionOAEPSHA1 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSAEncryptionOAEPSHA256 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSAEncryptionOAEPSHA256AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionStandardVariableIVX963SHA256AESGCM API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionCofactorVariableIVX963SHA256AESGCM API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDHKeyExchangeStandard API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDHKeyExchangeStandardX963SHA256 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDHKeyExchangeCofactor API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureDigestPKCS1v15SHA224 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureMessagePKCS1v15SHA224 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureDigestPSSSHA1 API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureDigestPSSSHA224 API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureDigestPSSSHA384 API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureDigestPSSSHA512 API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureMessagePSSSHA1 API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureMessagePSSSHA224 API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureMessagePSSSHA384 API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSASignatureMessagePSSSHA512 API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureDigestX962SHA1 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureDigestX962SHA224 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureDigestX962SHA384 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureDigestX962SHA512 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureMessageX962SHA1 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureMessageX962SHA224 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureDigestRFC4754 API_AVAILABLE(ios(17.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureDigestRFC4754SHA1 API_AVAILABLE(ios(17.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureDigestRFC4754SHA224 API_AVAILABLE(ios(17.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureDigestRFC4754SHA256 API_AVAILABLE(ios(17.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureDigestRFC4754SHA384 API_AVAILABLE(ios(17.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureDigestRFC4754SHA512 API_AVAILABLE(ios(17.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureMessageRFC4754SHA1 API_AVAILABLE(ios(17.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureMessageRFC4754SHA224 API_AVAILABLE(ios(17.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureMessageRFC4754SHA256 API_AVAILABLE(ios(17.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureMessageRFC4754SHA384 API_AVAILABLE(ios(17.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDSASignatureMessageRFC4754SHA512 API_AVAILABLE(ios(17.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSAEncryptionOAEPSHA224 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSAEncryptionOAEPSHA384 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSAEncryptionOAEPSHA512 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSAEncryptionOAEPSHA1AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSAEncryptionOAEPSHA224AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSAEncryptionOAEPSHA384AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmRSAEncryptionOAEPSHA512AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionStandardX963SHA1AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionStandardX963SHA224AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionStandardX963SHA256AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionStandardX963SHA384AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionStandardX963SHA512AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionCofactorX963SHA1AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionCofactorX963SHA224AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionCofactorX963SHA256AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionCofactorX963SHA384AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionCofactorX963SHA512AESGCM API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionStandardVariableIVX963SHA224AESGCM API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionStandardVariableIVX963SHA384AESGCM API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionStandardVariableIVX963SHA512AESGCM API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionCofactorVariableIVX963SHA224AESGCM API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionCofactorVariableIVX963SHA384AESGCM API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECIESEncryptionCofactorVariableIVX963SHA512AESGCM API_AVAILABLE(ios(11.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDHKeyExchangeStandardX963SHA1 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDHKeyExchangeStandardX963SHA224 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDHKeyExchangeStandardX963SHA384 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDHKeyExchangeStandardX963SHA512 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDHKeyExchangeCofactorX963SHA1 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDHKeyExchangeCofactorX963SHA224 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDHKeyExchangeCofactorX963SHA256 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDHKeyExchangeCofactorX963SHA384 API_AVAILABLE(ios(10.0));
extern const SecKeyAlgorithm kSecKeyAlgorithmECDHKeyExchangeCofactorX963SHA512 API_AVAILABLE(ios(10.0));
extern const CFStringRef kSecKeyKeyExchangeParameterRequestedSize API_AVAILABLE(ios(10.0));
extern const CFStringRef kSecKeyKeyExchangeParameterSharedInfo API_AVAILABLE(ios(10.0));
CF_IMPLICIT_BRIDGING_ENABLED
CFTypeID SecKeyGetTypeID(void);
OSStatus SecKeyGeneratePair(CFDictionaryRef parameters, SecKeyRef * _Nullable CF_RETURNS_RETAINED publicKey, SecKeyRef * _Nullable CF_RETURNS_RETAINED privateKey) API_DEPRECATED("Use SecKeyCreateRandomKey", ios(2.0, 15.0));
OSStatus SecKeyRawSign(SecKeyRef key, SecPadding padding, const uint8_t *dataToSign, size_t dataToSignLen, uint8_t *sig, size_t *sigLen);
OSStatus SecKeyRawVerify(SecKeyRef key, SecPadding padding, const uint8_t *signedData, size_t signedDataLen, const uint8_t *sig, size_t sigLen);
OSStatus SecKeyEncrypt(SecKeyRef key, SecPadding padding, const uint8_t *plainText, size_t plainTextLen, uint8_t *cipherText, size_t *cipherTextLen);
OSStatus SecKeyDecrypt(SecKeyRef key, SecPadding padding, const uint8_t *cipherText, size_t cipherTextLen, uint8_t *plainText, size_t *plainTextLen);
size_t SecKeyGetBlockSize(SecKeyRef key);
SecKeyRef _Nullable SecKeyCreateRandomKey(CFDictionaryRef parameters, CFErrorRef _Nullable * _Nullable error) API_AVAILABLE(ios(10.0));
SecKeyRef _Nullable SecKeyCreateWithData(CFDataRef keyData, CFDictionaryRef attributes, CFErrorRef _Nullable * _Nullable error) API_AVAILABLE(ios(10.0));
CFDataRef _Nullable SecKeyCopyExternalRepresentation(SecKeyRef key, CFErrorRef _Nullable * _Nullable error) API_AVAILABLE(ios(10.0));
CFDictionaryRef _Nullable SecKeyCopyAttributes(SecKeyRef key) API_AVAILABLE(ios(10.0));
SecKeyRef _Nullable SecKeyCopyPublicKey(SecKeyRef key) API_AVAILABLE(ios(10.0));
CFDataRef _Nullable SecKeyCreateSignature(SecKeyRef key, SecKeyAlgorithm algorithm, CFDataRef dataToSign, CFErrorRef _Nullable * _Nullable error) API_AVAILABLE(ios(10.0));
Boolean SecKeyVerifySignature(SecKeyRef key, SecKeyAlgorithm algorithm, CFDataRef signedData, CFDataRef signature, CFErrorRef _Nullable * _Nullable error) API_AVAILABLE(ios(10.0));
CFDataRef _Nullable SecKeyCreateEncryptedData(SecKeyRef key, SecKeyAlgorithm algorithm, CFDataRef plaintext, CFErrorRef _Nullable * _Nullable error) API_AVAILABLE(ios(10.0));
CFDataRef _Nullable SecKeyCreateDecryptedData(SecKeyRef key, SecKeyAlgorithm algorithm, CFDataRef ciphertext, CFErrorRef _Nullable * _Nullable error) API_AVAILABLE(ios(10.0));
CFDataRef _Nullable SecKeyCopyKeyExchangeResult(SecKeyRef privateKey, SecKeyAlgorithm algorithm, SecKeyRef publicKey, CFDictionaryRef parameters, CFErrorRef _Nullable * _Nullable error) API_AVAILABLE(ios(10.0));
Boolean SecKeyIsAlgorithmSupported(SecKeyRef key, SecKeyOperationType operation, SecKeyAlgorithm algorithm) API_AVAILABLE(ios(10.0));
CF_IMPLICIT_BRIDGING_DISABLED
CF_EXTERN_C_END
CF_ASSUME_NONNULL_END
#endif
