/* cerise: CFError. */
#ifndef __COREFOUNDATION_CFERROR__
#define __COREFOUNDATION_CFERROR__
#include <CoreFoundation/CFBase.h>
#include <CoreFoundation/CFString.h>
#include <CoreFoundation/CFDictionary.h>
CF_EXTERN_C_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef CFStringRef CFErrorDomain CF_EXTENSIBLE_STRING_ENUM;
typedef struct CF_BRIDGED_TYPE(NSError) __CFError *CFErrorRef;
CF_EXPORT CFTypeID CFErrorGetTypeID(void);
CF_EXPORT const CFErrorDomain kCFErrorDomainPOSIX;
CF_EXPORT const CFErrorDomain kCFErrorDomainOSStatus;
CF_EXPORT const CFErrorDomain kCFErrorDomainMach;
CF_EXPORT const CFErrorDomain kCFErrorDomainCocoa;
CF_EXPORT const CFStringRef kCFErrorLocalizedDescriptionKey;
CF_EXPORT const CFStringRef kCFErrorLocalizedFailureReasonKey;
CF_EXPORT const CFStringRef kCFErrorLocalizedRecoverySuggestionKey;
CF_EXPORT const CFStringRef kCFErrorDescriptionKey;
CF_EXPORT const CFStringRef kCFErrorUnderlyingErrorKey;
CF_EXPORT const CFStringRef kCFErrorURLKey API_AVAILABLE(ios(5.0));
CF_EXPORT const CFStringRef kCFErrorFilePathKey API_AVAILABLE(ios(5.0));
CF_EXPORT CFErrorRef CFErrorCreate(CFAllocatorRef _Nullable allocator, CFErrorDomain domain, CFIndex code, CFDictionaryRef _Nullable userInfo) CF_RETURNS_RETAINED;
CF_EXPORT CFErrorDomain CFErrorGetDomain(CFErrorRef err);
CF_EXPORT CFIndex CFErrorGetCode(CFErrorRef err);
CF_EXPORT CFDictionaryRef _Nullable CFErrorCopyUserInfo(CFErrorRef err) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef CFErrorCopyDescription(CFErrorRef err) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef _Nullable CFErrorCopyFailureReason(CFErrorRef err) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef _Nullable CFErrorCopyRecoverySuggestion(CFErrorRef err) CF_RETURNS_RETAINED;
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
CF_EXTERN_C_END
#endif
