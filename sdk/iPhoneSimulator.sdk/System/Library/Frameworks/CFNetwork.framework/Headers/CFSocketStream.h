/* cerise: socket streams and their TLS settings. */
#ifndef _CERISE_CFSOCKETSTREAM_H_
#define _CERISE_CFSOCKETSTREAM_H_
#include <CoreFoundation/CoreFoundation.h>
#include <CFNetwork/CFNetworkDefs.h>
CF_EXTERN_C_BEGIN
CF_ASSUME_NONNULL_BEGIN
CFN_EXPORT const CFStringRef kCFStreamPropertySSLPeerTrust;
CFN_EXPORT const CFStringRef kCFStreamSSLValidatesCertificateChain;
CFN_EXPORT const CFStringRef kCFStreamPropertySSLSettings;
CFN_EXPORT const CFStringRef kCFStreamSSLLevel;
CFN_EXPORT const CFStringRef kCFStreamSSLPeerName;
CFN_EXPORT const CFStringRef kCFStreamSSLCertificates;
CFN_EXPORT const CFStringRef kCFStreamSSLIsServer;
CFN_EXPORT const CFStringRef kCFStreamSSLAllowsExpiredCertificates API_DEPRECATED("Use kCFStreamSSLValidatesCertificateChain", ios(2.0, 4.0));
CFN_EXPORT const CFStringRef kCFStreamSSLAllowsExpiredRoots API_DEPRECATED("Use kCFStreamSSLValidatesCertificateChain", ios(2.0, 4.0));
CFN_EXPORT const CFStringRef kCFStreamSSLAllowsAnyRoot API_DEPRECATED("Use kCFStreamSSLValidatesCertificateChain", ios(2.0, 4.0));
CFN_EXPORT const CFStringRef kCFStreamNetworkServiceType API_AVAILABLE(ios(4.0));
CFN_EXPORT const CFStringRef kCFStreamNetworkServiceTypeVideo API_AVAILABLE(ios(5.0));
CFN_EXPORT const CFStringRef kCFStreamNetworkServiceTypeVoice API_AVAILABLE(ios(5.0));
CFN_EXPORT const CFStringRef kCFStreamNetworkServiceTypeBackground API_AVAILABLE(ios(5.0));
CFN_EXPORT const CFStringRef kCFStreamNetworkServiceTypeResponsiveData API_AVAILABLE(ios(6.0));
CFN_EXPORT const CFStringRef kCFStreamNetworkServiceTypeCallSignaling API_AVAILABLE(ios(10.0));
CFN_EXPORT const CFStringRef kCFStreamNetworkServiceTypeAVStreaming API_AVAILABLE(ios(6.0));
CFN_EXPORT const CFStringRef kCFStreamNetworkServiceTypeResponsiveAV API_AVAILABLE(ios(6.0));
CFN_EXPORT const CFStringRef kCFStreamNetworkServiceTypeVoIP API_AVAILABLE(ios(4.0));
CFN_EXPORT const CFStringRef kCFStreamPropertyNoCellular API_AVAILABLE(ios(5.0));
CFN_EXPORT const CFStringRef kCFStreamPropertyConnectionIsCellular API_AVAILABLE(ios(6.0));
CFN_EXPORT const CFStringRef kCFStreamPropertyAllowExpensiveNetworkAccess API_AVAILABLE(ios(13.0));
CFN_EXPORT const CFStringRef kCFStreamPropertyConnectionIsExpensive API_AVAILABLE(ios(13.0));
CFN_EXPORT const CFStringRef kCFStreamPropertyAllowConstrainedNetworkAccess API_AVAILABLE(ios(13.0));
CFN_EXPORT const CFStringRef kCFStreamPropertyConnectionIsConstrained;
CFN_EXPORT void CFStreamCreatePairWithSocketToHost(CFAllocatorRef _Nullable alloc, CFStringRef host, UInt32 port, CFReadStreamRef _Nullable * _Nullable readStream, CFWriteStreamRef _Nullable * _Nullable writeStream);
CF_ASSUME_NONNULL_END
CF_EXTERN_C_END
#endif
