/* cerise: CFReadStream and CFWriteStream, toll-free bridged with
   NSInputStream and NSOutputStream. */
#ifndef _CERISE_CFSTREAM_H_
#define _CERISE_CFSTREAM_H_
#include <CoreFoundation/CFBase.h>
#include <CoreFoundation/CFString.h>
#include <CoreFoundation/CFDictionary.h>
#include <CoreFoundation/CFURL.h>
#include <CoreFoundation/CFRunLoop.h>
#include <CoreFoundation/CFSocket.h>
#include <CoreFoundation/CFError.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_EXTERN_C_BEGIN
CF_ASSUME_NONNULL_BEGIN
typedef CF_ENUM(CFIndex, CFStreamStatus) {
    kCFStreamStatusNotOpen = 0,
    kCFStreamStatusOpening,
    kCFStreamStatusOpen,
    kCFStreamStatusReading,
    kCFStreamStatusWriting,
    kCFStreamStatusAtEnd,
    kCFStreamStatusClosed,
    kCFStreamStatusError,
};
typedef CF_OPTIONS(CFOptionFlags, CFStreamEventType) {
    kCFStreamEventNone = 0,
    kCFStreamEventOpenCompleted = 1,
    kCFStreamEventHasBytesAvailable = 2,
    kCFStreamEventCanAcceptBytes = 4,
    kCFStreamEventErrorOccurred = 8,
    kCFStreamEventEndEncountered = 16,
};
typedef struct {
    CFIndex version;
    void * _Nullable info;
    void * _Nullable (* _Nullable retain)(void * _Nullable info);
    void (* _Nullable release)(void * _Nullable info);
    CFStringRef _Nullable (* _Nullable copyDescription)(void * _Nullable info);
} CFStreamClientContext;
typedef struct CF_BRIDGED_MUTABLE_TYPE(NSInputStream) __CFReadStream *CFReadStreamRef;
typedef struct CF_BRIDGED_MUTABLE_TYPE(NSOutputStream) __CFWriteStream *CFWriteStreamRef;
typedef void (*CFReadStreamClientCallBack)(CFReadStreamRef _Null_unspecified stream, CFStreamEventType type, void * _Null_unspecified clientCallBackInfo);
typedef void (*CFWriteStreamClientCallBack)(CFWriteStreamRef _Null_unspecified stream, CFStreamEventType type, void * _Null_unspecified clientCallBackInfo);
typedef CFStringRef CFStreamPropertyKey CF_EXTENSIBLE_STRING_ENUM;
typedef struct {
    CFIndex domain;
    SInt32 error;
} CFStreamError;
typedef CF_ENUM(CFIndex, CFStreamErrorDomain) {
    kCFStreamErrorDomainCustom = -1L,
    kCFStreamErrorDomainPOSIX = 1,
    kCFStreamErrorDomainMacOSStatus,
};
CF_EXPORT const CFStreamPropertyKey kCFStreamPropertyDataWritten;
CF_EXPORT const CFStreamPropertyKey kCFStreamPropertyAppendToFile;
CF_EXPORT const CFStreamPropertyKey kCFStreamPropertyFileCurrentOffset;
CF_EXPORT const CFStreamPropertyKey kCFStreamPropertySocketNativeHandle;
CF_EXPORT const CFStreamPropertyKey kCFStreamPropertySocketRemoteHostName;
CF_EXPORT const CFStreamPropertyKey kCFStreamPropertySocketRemotePortNumber;
CF_EXPORT const CFStringRef kCFStreamPropertyShouldCloseNativeSocket;
// SOCKS proxy and SSL security level properties of socket streams, which
// CoreFoundation declares and exports (swift-corelibs-foundation's CFStream.h).
CF_EXPORT const int kCFStreamErrorDomainSOCKS;
CF_EXPORT const CFStringRef kCFStreamPropertySOCKSProxy;
CF_EXPORT const CFStringRef kCFStreamPropertySOCKSProxyHost;
CF_EXPORT const CFStringRef kCFStreamPropertySOCKSProxyPort;
CF_EXPORT const CFStringRef kCFStreamPropertySOCKSVersion;
CF_EXPORT const CFStringRef kCFStreamSocketSOCKSVersion4;
CF_EXPORT const CFStringRef kCFStreamSocketSOCKSVersion5;
CF_EXPORT const CFStringRef kCFStreamPropertySOCKSUser;
CF_EXPORT const CFStringRef kCFStreamPropertySOCKSPassword;
CF_EXPORT const int kCFStreamErrorDomainSSL;
CF_EXPORT const CFStringRef kCFStreamPropertySocketSecurityLevel;
CF_EXPORT const CFStringRef kCFStreamSocketSecurityLevelNone;
CF_EXPORT const CFStringRef kCFStreamSocketSecurityLevelSSLv2;
CF_EXPORT const CFStringRef kCFStreamSocketSecurityLevelSSLv3;
CF_EXPORT const CFStringRef kCFStreamSocketSecurityLevelTLSv1;
CF_EXPORT const CFStringRef kCFStreamSocketSecurityLevelNegotiatedSSL;
CF_EXPORT CFTypeID CFReadStreamGetTypeID(void);
CF_EXPORT CFTypeID CFWriteStreamGetTypeID(void);
CF_EXPORT CFReadStreamRef CFReadStreamCreateWithBytesNoCopy(CFAllocatorRef _Nullable alloc, const UInt8 *bytes, CFIndex length, CFAllocatorRef _Nullable bytesDeallocator);
CF_EXPORT CFWriteStreamRef CFWriteStreamCreateWithBuffer(CFAllocatorRef _Nullable alloc, UInt8 *buffer, CFIndex bufferCapacity);
CF_EXPORT CFWriteStreamRef CFWriteStreamCreateWithAllocatedBuffers(CFAllocatorRef _Nullable alloc, CFAllocatorRef _Nullable bufferAllocator);
CF_EXPORT CFReadStreamRef _Nullable CFReadStreamCreateWithFile(CFAllocatorRef _Nullable alloc, CFURLRef fileURL);
CF_EXPORT CFWriteStreamRef _Nullable CFWriteStreamCreateWithFile(CFAllocatorRef _Nullable alloc, CFURLRef fileURL);
CF_EXPORT void CFStreamCreateBoundPair(CFAllocatorRef _Nullable alloc, CFReadStreamRef _Nullable * _Nullable readStream, CFWriteStreamRef _Nullable * _Nullable writeStream, CFIndex transferBufferSize);
CF_EXPORT void CFStreamCreatePairWithPeerSocketSignature(CFAllocatorRef _Nullable alloc, const CFSocketSignature *signature, CFReadStreamRef _Nullable * _Nullable readStream, CFWriteStreamRef _Nullable * _Nullable writeStream);
CF_EXPORT void CFStreamCreatePairWithSocket(CFAllocatorRef _Nullable alloc, CFSocketNativeHandle sock, CFReadStreamRef _Nullable * _Nullable readStream, CFWriteStreamRef _Nullable * _Nullable writeStream);
CF_EXPORT CFStreamStatus CFReadStreamGetStatus(CFReadStreamRef stream);
CF_EXPORT CFStreamStatus CFWriteStreamGetStatus(CFWriteStreamRef stream);
CF_EXPORT CFErrorRef _Nullable CFReadStreamCopyError(CFReadStreamRef stream);
CF_EXPORT CFErrorRef _Nullable CFWriteStreamCopyError(CFWriteStreamRef stream);
CF_EXPORT CFStreamError CFReadStreamGetError(CFReadStreamRef stream);
CF_EXPORT CFStreamError CFWriteStreamGetError(CFWriteStreamRef stream);
CF_EXPORT Boolean CFReadStreamOpen(CFReadStreamRef stream);
CF_EXPORT Boolean CFWriteStreamOpen(CFWriteStreamRef stream);
CF_EXPORT void CFReadStreamClose(CFReadStreamRef stream);
CF_EXPORT void CFWriteStreamClose(CFWriteStreamRef stream);
CF_EXPORT Boolean CFReadStreamHasBytesAvailable(CFReadStreamRef stream);
CF_EXPORT CFIndex CFReadStreamRead(CFReadStreamRef stream, UInt8 *buffer, CFIndex bufferLength);
CF_EXPORT const UInt8 * _Nullable CFReadStreamGetBuffer(CFReadStreamRef stream, CFIndex maxBytesToRead, CFIndex *numBytesRead);
CF_EXPORT Boolean CFWriteStreamCanAcceptBytes(CFWriteStreamRef stream);
CF_EXPORT CFIndex CFWriteStreamWrite(CFWriteStreamRef stream, const UInt8 *buffer, CFIndex bufferLength);
CF_EXPORT CFTypeRef _Nullable CFReadStreamCopyProperty(CFReadStreamRef stream, CFStreamPropertyKey propertyName);
CF_EXPORT CFTypeRef _Nullable CFWriteStreamCopyProperty(CFWriteStreamRef stream, CFStreamPropertyKey propertyName);
CF_EXPORT Boolean CFReadStreamSetProperty(CFReadStreamRef stream, CFStreamPropertyKey propertyName, CFTypeRef _Nullable propertyValue);
CF_EXPORT Boolean CFWriteStreamSetProperty(CFWriteStreamRef stream, CFStreamPropertyKey propertyName, CFTypeRef _Nullable propertyValue);
CF_EXPORT Boolean CFReadStreamSetClient(CFReadStreamRef stream, CFOptionFlags streamEvents, CFReadStreamClientCallBack _Nullable clientCB, CFStreamClientContext * _Nullable clientContext);
CF_EXPORT Boolean CFWriteStreamSetClient(CFWriteStreamRef stream, CFOptionFlags streamEvents, CFWriteStreamClientCallBack _Nullable clientCB, CFStreamClientContext * _Nullable clientContext);
CF_EXPORT void CFReadStreamScheduleWithRunLoop(CFReadStreamRef stream, CFRunLoopRef runLoop, CFRunLoopMode runLoopMode);
CF_EXPORT void CFWriteStreamScheduleWithRunLoop(CFWriteStreamRef stream, CFRunLoopRef runLoop, CFRunLoopMode runLoopMode);
CF_EXPORT void CFReadStreamUnscheduleFromRunLoop(CFReadStreamRef stream, CFRunLoopRef runLoop, CFRunLoopMode runLoopMode);
CF_EXPORT void CFWriteStreamUnscheduleFromRunLoop(CFWriteStreamRef stream, CFRunLoopRef runLoop, CFRunLoopMode runLoopMode);
CF_ASSUME_NONNULL_END
CF_EXTERN_C_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
