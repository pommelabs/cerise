/* cerise: CFNetServices, Bonjour service registration and resolution.
   Names and signatures from Apple's public CFNetServices reference
   (developer.apple.com/documentation/cfnetwork/cfnetservices). Browsing
   and monitoring aren't declared yet. */
#ifndef _CERISE_CFNETSERVICES_H_
#define _CERISE_CFNETSERVICES_H_
#include <CFNetwork/CFNetworkDefs.h>
#include <CoreFoundation/CFStream.h>
CF_EXTERN_C_BEGIN
CF_ASSUME_NONNULL_BEGIN
typedef struct __CFNetService *CFNetServiceRef;
CFN_EXPORT const SInt32 kCFStreamErrorDomainNetServices;
typedef CF_ENUM(int, CFNetServicesError) {
    kCFNetServicesErrorUnknown = -72000L,
    kCFNetServicesErrorCollision = -72001L,
    kCFNetServicesErrorNotFound = -72002L,
    kCFNetServicesErrorInProgress = -72003L,
    kCFNetServicesErrorBadArgument = -72004L,
    kCFNetServicesErrorCancel = -72005L,
    kCFNetServicesErrorInvalid = -72006L,
    kCFNetServicesErrorTimeout = -72007L,
    kCFNetServicesErrorMissingRequiredConfiguration = -72008L,
};
typedef CF_OPTIONS(CFOptionFlags, CFNetServiceRegisterFlags) {
    kCFNetServiceFlagNoAutoRename = 1
};
typedef void (*CFNetServiceClientCallBack)(CFNetServiceRef theService, CFStreamError * _Nullable error, void * _Nullable info);
typedef struct CFNetServiceClientContext {
    CFIndex version;
    void * _Nullable info;
    CFAllocatorRetainCallBack _Nullable retain;
    CFAllocatorReleaseCallBack _Nullable release;
    CFAllocatorCopyDescriptionCallBack _Nullable copyDescription;
} CFNetServiceClientContext;
CFN_EXPORT CFTypeID CFNetServiceGetTypeID(void);
CFN_EXPORT CFNetServiceRef CFNetServiceCreate(CFAllocatorRef _Nullable alloc, CFStringRef domain, CFStringRef serviceType, CFStringRef name, SInt32 port) CF_RETURNS_RETAINED;
CFN_EXPORT CFNetServiceRef CFNetServiceCreateCopy(CFAllocatorRef _Nullable alloc, CFNetServiceRef service) CF_RETURNS_RETAINED;
CFN_EXPORT CFStringRef CFNetServiceGetDomain(CFNetServiceRef theService);
CFN_EXPORT CFStringRef CFNetServiceGetType(CFNetServiceRef theService);
CFN_EXPORT CFStringRef CFNetServiceGetName(CFNetServiceRef theService);
CFN_EXPORT Boolean CFNetServiceRegisterWithOptions(CFNetServiceRef theService, CFOptionFlags options, CFStreamError * _Nullable error);
CFN_EXPORT Boolean CFNetServiceResolveWithTimeout(CFNetServiceRef theService, CFTimeInterval timeout, CFStreamError * _Nullable error);
CFN_EXPORT void CFNetServiceCancel(CFNetServiceRef theService);
CFN_EXPORT CFStringRef _Nullable CFNetServiceGetTargetHost(CFNetServiceRef theService);
CFN_EXPORT SInt32 CFNetServiceGetPortNumber(CFNetServiceRef theService);
CFN_EXPORT CFArrayRef _Nullable CFNetServiceGetAddressing(CFNetServiceRef theService);
CFN_EXPORT CFDataRef _Nullable CFNetServiceGetTXTData(CFNetServiceRef theService);
CFN_EXPORT Boolean CFNetServiceSetTXTData(CFNetServiceRef theService, CFDataRef txtRecord);
CFN_EXPORT CFDictionaryRef _Nullable CFNetServiceCreateDictionaryWithTXTData(CFAllocatorRef _Nullable alloc, CFDataRef txtRecord) CF_RETURNS_RETAINED;
CFN_EXPORT CFDataRef _Nullable CFNetServiceCreateTXTDataWithDictionary(CFAllocatorRef _Nullable alloc, CFDictionaryRef keyValuePairs) CF_RETURNS_RETAINED;
CFN_EXPORT Boolean CFNetServiceSetClient(CFNetServiceRef theService, CFNetServiceClientCallBack _Nullable clientCB, CFNetServiceClientContext * _Nullable clientContext);
CFN_EXPORT void CFNetServiceScheduleWithRunLoop(CFNetServiceRef theService, CFRunLoopRef runLoop, CFStringRef runLoopMode);
CFN_EXPORT void CFNetServiceUnscheduleFromRunLoop(CFNetServiceRef theService, CFRunLoopRef runLoop, CFStringRef runLoopMode);
CF_ASSUME_NONNULL_END
CF_EXTERN_C_END
#endif
