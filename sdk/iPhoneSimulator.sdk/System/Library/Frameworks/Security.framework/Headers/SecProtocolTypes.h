/* cerise: TLS protocol versions and cipher suites. */
#ifndef _CERISE_SECURITY_SECPROTOCOLTYPES_H_
#define _CERISE_SECURITY_SECPROTOCOLTYPES_H_
#include <stdint.h>
#include <CoreFoundation/CFBase.h>
typedef CF_ENUM(uint16_t, tls_protocol_version_t) {
    tls_protocol_version_TLSv10 CF_SWIFT_NAME(TLSv10) = 0x0301,
    tls_protocol_version_TLSv11 CF_SWIFT_NAME(TLSv11) = 0x0302,
    tls_protocol_version_TLSv12 CF_SWIFT_NAME(TLSv12) = 0x0303,
    tls_protocol_version_TLSv13 CF_SWIFT_NAME(TLSv13) = 0x0304,
    tls_protocol_version_DTLSv10 CF_SWIFT_NAME(DTLSv10) = 0xfeff,
    tls_protocol_version_DTLSv12 CF_SWIFT_NAME(DTLSv12) = 0xfefd,
};
typedef CF_ENUM(uint16_t, tls_ciphersuite_group_t) {
    tls_ciphersuite_group_default = 0,
    tls_ciphersuite_group_compatibility = 1,
    tls_ciphersuite_group_legacy = 2,
    tls_ciphersuite_group_ats = 3,
    tls_ciphersuite_group_ats_compatibility = 4,
};
typedef CF_ENUM(int, SSLProtocol) {
    kSSLProtocolUnknown = 0,
    kTLSProtocol1 = 4,
    kTLSProtocol11 = 7,
    kTLSProtocol12 = 8,
    kDTLSProtocol1 = 9,
    kTLSProtocol13 = 10,
    kDTLSProtocol12 = 11,
    kTLSProtocolMaxSupported = 999,
    kSSLProtocol2 = 1,
    kSSLProtocol3 = 2,
    kSSLProtocol3Only = 3,
    kTLSProtocol1Only = 5,
    kSSLProtocolAll = 6,
};
#endif
