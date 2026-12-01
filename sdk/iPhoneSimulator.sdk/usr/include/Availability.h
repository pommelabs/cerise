/* cerise: availability annotations. Accepted and ignored for now. */
#ifndef __CERISE_AVAILABILITY__
#define __CERISE_AVAILABILITY__

#define __IPHONE_15_0 150000
#define __IPHONE_26_0 260000
#define __IPHONE_27_0 270000
#define __IPHONE_27_2 270200
#define __IPHONE_OS_VERSION_MAX_ALLOWED __IPHONE_27_2
#ifndef __IPHONE_OS_VERSION_MIN_REQUIRED
#define __IPHONE_OS_VERSION_MIN_REQUIRED __ENVIRONMENT_IPHONE_OS_VERSION_MIN_REQUIRED__
#endif

#define API_AVAILABLE(...)
#define API_UNAVAILABLE(...)
#define API_DEPRECATED(...)
#define NS_AVAILABLE_IOS(v)
#define NS_DEPRECATED_IOS(...)
#define NS_SWIFT_NAME(n)
#define NS_SWIFT_UNAVAILABLE(m)
#define NS_REFINED_FOR_SWIFT
#define NS_SWIFT_UI_ACTOR

#endif
