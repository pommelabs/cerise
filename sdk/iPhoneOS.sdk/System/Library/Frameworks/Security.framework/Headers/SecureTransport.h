/* cerise: Secure Transport. Only the protocol constants are declared;
   apps use them to configure URL sessions. */
#ifndef _CERISE_SECURITY_SECURETRANSPORT_H_
#define _CERISE_SECURITY_SECURETRANSPORT_H_
#include <Security/SecBase.h>
#include <Security/SecProtocolTypes.h>
typedef struct CF_BRIDGED_TYPE(id) SSLContext *SSLContextRef;
typedef CF_ENUM(int, SSLCipherSuite) { SSL_NULL_WITH_NULL_NULL = 0 };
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
