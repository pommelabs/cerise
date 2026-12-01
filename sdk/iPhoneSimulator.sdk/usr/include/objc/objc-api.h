/* cerise: Objective-C runtime declaration macros. */
#ifndef _CERISE_OBJC_OBJC_API_H_
#define _CERISE_OBJC_OBJC_API_H_
#include <Availability.h>
#include <AvailabilityMacros.h>
#include <TargetConditionals.h>

#ifndef __has_feature
#define __has_feature(x) 0
#endif
#ifndef __has_extension
#define __has_extension __has_feature
#endif
#ifndef __has_attribute
#define __has_attribute(x) 0
#endif

/* The modern (non-fragile, 64-bit) runtime, version 2 of the API. */
#define OBJC_API_VERSION 2
#define OBJC_NO_GC 1
#define NS_ENFORCE_NSOBJECT_DESIGNATED_INITIALIZER 1
#ifndef OBJC_OLD_DISPATCH_PROTOTYPES
#define OBJC_OLD_DISPATCH_PROTOTYPES 0
#endif

#define OBJC_AVAILABLE(x, i, t, w, b)                                         \
    __attribute__((availability(macosx, introduced = x)))                     \
    __attribute__((availability(ios, introduced = i)))                        \
    __attribute__((availability(tvos, introduced = t)))                       \
    __attribute__((availability(watchos, introduced = w)))
#define OBJC_DEPRECATED(m) __attribute__((deprecated(m)))
#define OBJC_UNAVAILABLE(m) __attribute__((unavailable(m)))
#define OBJC_OSX_DEPRECATED_OTHERS_UNAVAILABLE(x, m)                          \
    __attribute__((availability(ios, unavailable)))                           \
    __attribute__((availability(tvos, unavailable)))                          \
    __attribute__((availability(watchos, unavailable)))
#define OBJC_OSX_AVAILABLE_OTHERS_UNAVAILABLE(x)                              \
    __attribute__((availability(ios, unavailable)))                           \
    __attribute__((availability(tvos, unavailable)))                          \
    __attribute__((availability(watchos, unavailable)))
#define OBJC_ISA_AVAILABILITY __attribute__((deprecated))
#define OBJC_GC_UNAVAILABLE
#define OBJC2_UNAVAILABLE __attribute__((unavailable))
#define OBJC_ARM64_UNAVAILABLE __attribute__((unavailable("not available in arm64")))
#define OBJC_HIDE_64

#if __has_feature(objc_arc)
#define OBJC_ARC_UNAVAILABLE                                                  \
    __attribute__((unavailable("not available in automatic reference counting mode")))
#else
#define OBJC_ARC_UNAVAILABLE
#endif

#define OBJC_SWIFT_UNAVAILABLE(m) __attribute__((availability(swift, unavailable, message = m)))

#ifdef __cplusplus
#define OBJC_EXTERN extern "C"
#else
#define OBJC_EXTERN extern
#endif
#define OBJC_VISIBLE __attribute__((visibility("default")))
#define OBJC_EXPORT OBJC_EXTERN OBJC_VISIBLE
#define OBJC_IMPORT extern
#define OBJC_INLINE __inline
#define OBJC_ROOT_CLASS __attribute__((objc_root_class))
#define OBJC_NONLAZY_CLASS __attribute__((objc_nonlazy_class))
#define OBJC_RUNTIME_NAME(n) __attribute__((objc_runtime_name(n)))
#define OBJC_NOESCAPE __attribute__((noescape))
#define OBJC_RETURNS_RETAINED __attribute__((ns_returns_retained))
#define OBJC_BOXABLE __attribute__((objc_boxable))
#define OBJC_NOT_TAGGED_POINTER
#endif
