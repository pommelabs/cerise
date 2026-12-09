/* cerise: SCNetworkReachability, which reports whether a host or address
   can be reached with the current network configuration. */
#ifndef _SCNETWORKREACHABILITY_H
#define _SCNETWORKREACHABILITY_H
#include <CoreFoundation/CoreFoundation.h>
#include <dispatch/dispatch.h>
#include <sys/socket.h>
#include <SystemConfiguration/SCNetwork.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
__BEGIN_DECLS
typedef const struct CF_BRIDGED_TYPE(id) __SCNetworkReachability *SCNetworkReachabilityRef;
typedef struct {
    CFIndex version;
    void *__nullable info;
    const void *__nonnull (*__nullable retain)(const void *info);
    void (*__nullable release)(const void *info);
    CFStringRef __nonnull (*__nullable copyDescription)(const void *info);
} SCNetworkReachabilityContext;
typedef CF_OPTIONS(uint32_t, SCNetworkReachabilityFlags) {
    kSCNetworkReachabilityFlagsTransientConnection = 1 << 0,
    kSCNetworkReachabilityFlagsReachable = 1 << 1,
    kSCNetworkReachabilityFlagsConnectionRequired = 1 << 2,
    kSCNetworkReachabilityFlagsConnectionOnTraffic = 1 << 3,
    kSCNetworkReachabilityFlagsInterventionRequired = 1 << 4,
    kSCNetworkReachabilityFlagsConnectionOnDemand = 1 << 5,
    kSCNetworkReachabilityFlagsIsLocalAddress = 1 << 16,
    kSCNetworkReachabilityFlagsIsDirect = 1 << 17,
    kSCNetworkReachabilityFlagsIsWWAN = 1 << 18,
    kSCNetworkReachabilityFlagsConnectionAutomatic = kSCNetworkReachabilityFlagsConnectionOnTraffic
};
typedef void (*SCNetworkReachabilityCallBack)(SCNetworkReachabilityRef target, SCNetworkReachabilityFlags flags, void *__nullable info);
SCNetworkReachabilityRef __nullable SCNetworkReachabilityCreateWithAddress(CFAllocatorRef __nullable allocator, const struct sockaddr *address);
SCNetworkReachabilityRef __nullable SCNetworkReachabilityCreateWithAddressPair(CFAllocatorRef __nullable allocator, const struct sockaddr *__nullable localAddress, const struct sockaddr *__nullable remoteAddress);
SCNetworkReachabilityRef __nullable SCNetworkReachabilityCreateWithName(CFAllocatorRef __nullable allocator, const char *nodename);
CFTypeID SCNetworkReachabilityGetTypeID(void);
Boolean SCNetworkReachabilityGetFlags(SCNetworkReachabilityRef target, SCNetworkReachabilityFlags *flags);
Boolean SCNetworkReachabilitySetCallback(SCNetworkReachabilityRef target, SCNetworkReachabilityCallBack __nullable callout, SCNetworkReachabilityContext *__nullable context);
Boolean SCNetworkReachabilityScheduleWithRunLoop(SCNetworkReachabilityRef target, CFRunLoopRef runLoop, CFStringRef runLoopMode);
Boolean SCNetworkReachabilityUnscheduleFromRunLoop(SCNetworkReachabilityRef target, CFRunLoopRef runLoop, CFStringRef runLoopMode);
Boolean SCNetworkReachabilitySetDispatchQueue(SCNetworkReachabilityRef target, dispatch_queue_t __nullable queue) API_AVAILABLE(ios(4.0));
__END_DECLS
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
