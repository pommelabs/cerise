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
CFTypeID SSLContextGetTypeID(void) API_AVAILABLE(ios(5.0));
SSLContextRef _Nullable SSLCreateContext(CFAllocatorRef _Nullable alloc, SSLProtocolSide protocolSide, SSLConnectionType connectionType) API_AVAILABLE(ios(5.0));
OSStatus SSLGetSessionState(SSLContextRef context, SSLSessionState *state) API_AVAILABLE(ios(5.0));
OSStatus SSLSetIOFuncs(SSLContextRef context, SSLReadFunc readFunc, SSLWriteFunc writeFunc) API_AVAILABLE(ios(5.0));
OSStatus SSLSetConnection(SSLContextRef context, SSLConnectionRef _Nullable connection) API_AVAILABLE(ios(5.0));
OSStatus SSLGetConnection(SSLContextRef context, SSLConnectionRef * _Nonnull CF_RETURNS_NOT_RETAINED connection) API_AVAILABLE(ios(5.0));
OSStatus SSLSetPeerDomainName(SSLContextRef context, const char * _Nullable peerName, size_t peerNameLen) API_AVAILABLE(ios(5.0));
OSStatus SSLSetCertificate(SSLContextRef context, CFArrayRef _Nullable certRefs) API_AVAILABLE(ios(5.0));
OSStatus SSLSetProtocolVersionMin(SSLContextRef context, SSLProtocol minVersion) API_AVAILABLE(ios(5.0));
OSStatus SSLSetProtocolVersionMax(SSLContextRef context, SSLProtocol maxVersion) API_AVAILABLE(ios(5.0));
OSStatus SSLGetProtocolVersionMin(SSLContextRef context, SSLProtocol *minVersion) API_AVAILABLE(ios(5.0));
OSStatus SSLGetProtocolVersionMax(SSLContextRef context, SSLProtocol *maxVersion) API_AVAILABLE(ios(5.0));
OSStatus SSLGetNegotiatedProtocolVersion(SSLContextRef context, SSLProtocol *protocol) API_AVAILABLE(ios(5.0));
OSStatus SSLGetNumberSupportedCiphers(SSLContextRef context, size_t *numCiphers) API_AVAILABLE(ios(5.0));
OSStatus SSLGetSupportedCiphers(SSLContextRef context, SSLCipherSuite *ciphers, size_t *numCiphers) API_AVAILABLE(ios(5.0));
OSStatus SSLSetEnabledCiphers(SSLContextRef context, const SSLCipherSuite *ciphers, size_t numCiphers) API_AVAILABLE(ios(5.0));
OSStatus SSLGetNegotiatedCipher(SSLContextRef context, SSLCipherSuite *cipherSuite) API_AVAILABLE(ios(5.0));
OSStatus SSLCopyPeerTrust(SSLContextRef context, SecTrustRef * _Nullable CF_RETURNS_RETAINED trust) API_AVAILABLE(ios(5.0));
OSStatus SSLHandshake(SSLContextRef context) API_AVAILABLE(ios(5.0));
OSStatus SSLRead(SSLContextRef context, void *data, size_t dataLength, size_t *processed) API_AVAILABLE(ios(5.0));
OSStatus SSLWrite(SSLContextRef context, const void * _Nullable data, size_t dataLength, size_t *processed) API_AVAILABLE(ios(5.0));
OSStatus SSLGetBufferedReadSize(SSLContextRef context, size_t *bufferSize) API_AVAILABLE(ios(5.0));
typedef CF_ENUM(int, SSLSessionOption) {
    kSSLSessionOptionBreakOnServerAuth = 0,
    kSSLSessionOptionBreakOnCertRequested = 1,
    kSSLSessionOptionBreakOnClientAuth = 2,
    kSSLSessionOptionFalseStart = 3,
    kSSLSessionOptionSendOneByteRecord = 4,
    kSSLSessionOptionAllowServerIdentityChange = 5,
    kSSLSessionOptionFallback = 6,
    kSSLSessionOptionBreakOnClientHello = 7,
    kSSLSessionOptionAllowRenegotiation = 8,
    kSSLSessionOptionEnableSessionTickets = 9,
};
OSStatus SSLSetSessionOption(SSLContextRef context, SSLSessionOption option, Boolean value) API_AVAILABLE(ios(5.0));
OSStatus SSLGetSessionOption(SSLContextRef context, SSLSessionOption option, Boolean *value) API_AVAILABLE(ios(5.0));
OSStatus SSLSetPeerID(SSLContextRef context, const void * _Nullable peerID, size_t peerIDLen) API_AVAILABLE(ios(5.0));
OSStatus SSLGetPeerID(SSLContextRef context, const void * _Nullable * _Nonnull peerID, size_t *peerIDLen) API_AVAILABLE(ios(5.0));
OSStatus SSLGetPeerDomainNameLength(SSLContextRef context, size_t *peerNameLen) API_AVAILABLE(ios(5.0));
OSStatus SSLGetPeerDomainName(SSLContextRef context, char *peerName, size_t *peerNameLen) API_AVAILABLE(ios(5.0));
OSStatus SSLGetNumberEnabledCiphers(SSLContextRef context, size_t *numCiphers) API_AVAILABLE(ios(5.0));
OSStatus SSLGetEnabledCiphers(SSLContextRef context, SSLCipherSuite *ciphers, size_t *numCiphers) API_AVAILABLE(ios(5.0));
OSStatus SSLSetSessionTicketsEnabled(SSLContextRef context, Boolean enabled) API_AVAILABLE(ios(11.0));
OSStatus SSLSetALPNProtocols(SSLContextRef context, CFArrayRef protocols) API_AVAILABLE(ios(11.0));
OSStatus SSLCopyALPNProtocols(SSLContextRef context, CFArrayRef _Nullable * _Nonnull CF_RETURNS_RETAINED protocols) API_AVAILABLE(ios(11.0));
OSStatus SSLClose(SSLContextRef context) API_AVAILABLE(ios(5.0));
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
