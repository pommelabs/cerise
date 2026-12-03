/* cerise: Secure Transport, the deprecated C TLS API. Declared from
   Apple's "Secure Transport" documentation pages. */
#ifndef _CERISE_SECURITY_SECURETRANSPORT_H_
#define _CERISE_SECURITY_SECURETRANSPORT_H_
#include <Security/SecBase.h>
#include <Security/SecProtocolTypes.h>
typedef struct CF_BRIDGED_TYPE(id) SSLContext *SSLContextRef;
typedef CF_ENUM(int, SSLCipherSuite) { SSL_NULL_WITH_NULL_NULL = 0 };
typedef const void *SSLConnectionRef;
typedef CF_ENUM(int, SSLProtocolSide) {
    kSSLServerSide = 0,
    kSSLClientSide = 1,
};
typedef CF_ENUM(int, SSLConnectionType) {
    kSSLStreamType = 0,
    kSSLDatagramType = 1,
};
typedef CF_ENUM(int, SSLSessionState) {
    kSSLIdle = 0,
    kSSLHandshake = 1,
    kSSLConnected = 2,
    kSSLClosed = 3,
    kSSLAborted = 4,
};
typedef OSStatus (*SSLReadFunc)(SSLConnectionRef connection, void *data, size_t *dataLength);
typedef OSStatus (*SSLWriteFunc)(SSLConnectionRef connection, const void *data, size_t *dataLength);
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CFTypeID SSLContextGetTypeID(void);
SSLContextRef _Nullable SSLCreateContext(CFAllocatorRef _Nullable alloc, SSLProtocolSide protocolSide, SSLConnectionType connectionType);
OSStatus SSLGetSessionState(SSLContextRef context, SSLSessionState *state);
OSStatus SSLSetIOFuncs(SSLContextRef context, SSLReadFunc readFunc, SSLWriteFunc writeFunc);
OSStatus SSLSetConnection(SSLContextRef context, SSLConnectionRef _Nullable connection);
OSStatus SSLGetConnection(SSLContextRef context, SSLConnectionRef * _Nonnull CF_RETURNS_NOT_RETAINED connection);
OSStatus SSLSetPeerDomainName(SSLContextRef context, const char * _Nullable peerName, size_t peerNameLen);
OSStatus SSLSetCertificate(SSLContextRef context, CFArrayRef _Nullable certRefs);
OSStatus SSLSetProtocolVersionMin(SSLContextRef context, SSLProtocol minVersion);
OSStatus SSLSetProtocolVersionMax(SSLContextRef context, SSLProtocol maxVersion);
OSStatus SSLGetProtocolVersionMin(SSLContextRef context, SSLProtocol *minVersion);
OSStatus SSLGetProtocolVersionMax(SSLContextRef context, SSLProtocol *maxVersion);
OSStatus SSLGetNegotiatedProtocolVersion(SSLContextRef context, SSLProtocol *protocol);
OSStatus SSLGetNumberSupportedCiphers(SSLContextRef context, size_t *numCiphers);
OSStatus SSLGetSupportedCiphers(SSLContextRef context, SSLCipherSuite *ciphers, size_t *numCiphers);
OSStatus SSLSetEnabledCiphers(SSLContextRef context, const SSLCipherSuite *ciphers, size_t numCiphers);
OSStatus SSLGetNegotiatedCipher(SSLContextRef context, SSLCipherSuite *cipherSuite);
OSStatus SSLCopyPeerTrust(SSLContextRef context, SecTrustRef * _Nullable CF_RETURNS_RETAINED trust);
OSStatus SSLHandshake(SSLContextRef context);
OSStatus SSLRead(SSLContextRef context, void *data, size_t dataLength, size_t *processed);
OSStatus SSLWrite(SSLContextRef context, const void * _Nullable data, size_t dataLength, size_t *processed);
OSStatus SSLGetBufferedReadSize(SSLContextRef context, size_t *bufferSize);
OSStatus SSLClose(SSLContextRef context);
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
CF_ENUM(OSStatus) {
    errSSLProtocol = -9800,
    errSSLNegotiation = -9801,
    errSSLFatalAlert = -9802,
    errSSLWouldBlock = -9803,
    errSSLSessionNotFound = -9804,
    errSSLClosedGraceful = -9805,
    errSSLClosedAbort = -9806,
    errSSLXCertChainInvalid = -9807,
    errSSLBadCert = -9808,
    errSSLCrypto = -9809,
    errSSLInternal = -9810,
    errSSLClosedNoNotify = -9816,
    errSSLPeerAuthCompleted = -9841,
    errSSLClientCertRequested = -9842,
    errSSLHostNameMismatch = -9843,
    errSSLConnectionRefused = -9844,
    errSSLDecryptionFail = -9845,
    errSSLUnknownRootCert = -9812,
    errSSLNoRootCert = -9813,
    errSSLCertExpired = -9814,
    errSSLCertNotYetValid = -9815,
};
#endif
