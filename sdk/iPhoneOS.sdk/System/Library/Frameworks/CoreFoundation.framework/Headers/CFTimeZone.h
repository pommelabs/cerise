/* cerise: CFTimeZone. Names and signatures from Apple's public
   CFTimeZone reference. */
#ifndef __COREFOUNDATION_CFTIMEZONE__
#define __COREFOUNDATION_CFTIMEZONE__
#include <CoreFoundation/CFBase.h>
#include <CoreFoundation/CFArray.h>
#include <CoreFoundation/CFData.h>
#include <CoreFoundation/CFDate.h>
#include <CoreFoundation/CFDictionary.h>
#include <CoreFoundation/CFString.h>
#include <CoreFoundation/CFNotificationCenter.h>
CF_EXTERN_C_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CF_EXPORT CFTypeID CFTimeZoneGetTypeID(void);
CF_EXPORT CFTimeZoneRef CFTimeZoneCopySystem(void) CF_RETURNS_RETAINED;
CF_EXPORT void CFTimeZoneResetSystem(void);
CF_EXPORT CFTimeZoneRef CFTimeZoneCopyDefault(void) CF_RETURNS_RETAINED;
CF_EXPORT void CFTimeZoneSetDefault(CFTimeZoneRef tz);
CF_EXPORT CFArrayRef CFTimeZoneCopyKnownNames(void) CF_RETURNS_RETAINED;
CF_EXPORT CFDictionaryRef CFTimeZoneCopyAbbreviationDictionary(void) CF_RETURNS_RETAINED;
CF_EXPORT void CFTimeZoneSetAbbreviationDictionary(CFDictionaryRef dict);
CF_EXPORT CFTimeZoneRef _Nullable CFTimeZoneCreate(CFAllocatorRef _Nullable allocator, CFStringRef name, CFDataRef data) CF_RETURNS_RETAINED;
CF_EXPORT CFTimeZoneRef _Nullable CFTimeZoneCreateWithTimeIntervalFromGMT(CFAllocatorRef _Nullable allocator, CFTimeInterval ti) CF_RETURNS_RETAINED;
CF_EXPORT CFTimeZoneRef _Nullable CFTimeZoneCreateWithName(CFAllocatorRef _Nullable allocator, CFStringRef name, Boolean tryAbbrev) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef CFTimeZoneGetName(CFTimeZoneRef tz);
CF_EXPORT CFDataRef CFTimeZoneGetData(CFTimeZoneRef tz);
CF_EXPORT CFTimeInterval CFTimeZoneGetSecondsFromGMT(CFTimeZoneRef tz, CFAbsoluteTime at);
CF_EXPORT CFStringRef _Nullable CFTimeZoneCopyAbbreviation(CFTimeZoneRef tz, CFAbsoluteTime at) CF_RETURNS_RETAINED;
CF_EXPORT Boolean CFTimeZoneIsDaylightSavingTime(CFTimeZoneRef tz, CFAbsoluteTime at);
CF_EXPORT CFTimeInterval CFTimeZoneGetDaylightSavingTimeOffset(CFTimeZoneRef tz, CFAbsoluteTime at);
CF_EXPORT CFAbsoluteTime CFTimeZoneGetNextDaylightSavingTimeTransition(CFTimeZoneRef tz, CFAbsoluteTime at);
CF_EXPORT const CFNotificationName kCFTimeZoneSystemTimeZoneDidChangeNotification;
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
CF_EXTERN_C_END
#endif
