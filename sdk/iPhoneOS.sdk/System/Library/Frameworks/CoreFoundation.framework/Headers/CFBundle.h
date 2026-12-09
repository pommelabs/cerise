/* cerise: CFBundle. */
#ifndef __COREFOUNDATION_CFBUNDLE__
#define __COREFOUNDATION_CFBUNDLE__
#include <CoreFoundation/CFBase.h>
#include <CoreFoundation/CFArray.h>
#include <CoreFoundation/CFDictionary.h>
#include <CoreFoundation/CFString.h>
#include <CoreFoundation/CFURL.h>
CF_EXTERN_C_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef struct CF_BRIDGED_TYPE(id) __CFBundle *CFBundleRef;
CF_EXPORT const CFStringRef kCFBundleInfoDictionaryVersionKey;
CF_EXPORT const CFStringRef kCFBundleExecutableKey;
CF_EXPORT const CFStringRef kCFBundleIdentifierKey;
CF_EXPORT const CFStringRef kCFBundleVersionKey;
CF_EXPORT const CFStringRef kCFBundleDevelopmentRegionKey;
CF_EXPORT const CFStringRef kCFBundleNameKey;
CF_EXPORT const CFStringRef kCFBundleLocalizationsKey;
CF_EXPORT CFBundleRef _Nullable CFBundleGetMainBundle(void);
CF_EXPORT CFBundleRef _Nullable CFBundleGetBundleWithIdentifier(CFStringRef bundleID);
CF_EXPORT CFTypeID CFBundleGetTypeID(void);
CF_EXPORT CFURLRef _Nullable CFBundleCopyBundleURL(CFBundleRef bundle) CF_RETURNS_RETAINED;
CF_EXPORT CFTypeRef _Nullable CFBundleGetValueForInfoDictionaryKey(CFBundleRef bundle, CFStringRef key);
CF_EXPORT CFDictionaryRef _Nullable CFBundleGetInfoDictionary(CFBundleRef bundle);
CF_EXPORT CFStringRef _Nullable CFBundleGetIdentifier(CFBundleRef bundle);
CF_EXPORT UInt32 CFBundleGetVersionNumber(CFBundleRef bundle);
CF_EXPORT CFURLRef _Nullable CFBundleCopyResourceURL(CFBundleRef bundle, CFStringRef resourceName, CFStringRef _Nullable resourceType, CFStringRef _Nullable subDirName) CF_RETURNS_RETAINED;
CF_EXPORT CFURLRef _Nullable CFBundleCopyResourcesDirectoryURL(CFBundleRef bundle) CF_RETURNS_RETAINED;
CF_EXPORT CFBundleRef _Nullable CFBundleCreate(CFAllocatorRef _Nullable allocator, CFURLRef bundleURL) CF_RETURNS_RETAINED;
CF_EXPORT CFURLRef _Nullable CFBundleCopyExecutableURL(CFBundleRef bundle) CF_RETURNS_RETAINED;
CF_EXPORT CFURLRef _Nullable CFBundleCopyPrivateFrameworksURL(CFBundleRef bundle) CF_RETURNS_RETAINED;
CF_EXPORT CFURLRef _Nullable CFBundleCopySharedFrameworksURL(CFBundleRef bundle) CF_RETURNS_RETAINED;
CF_EXPORT CFURLRef _Nullable CFBundleCopySharedSupportURL(CFBundleRef bundle) CF_RETURNS_RETAINED;
CF_EXPORT CFURLRef _Nullable CFBundleCopyBuiltInPlugInsURL(CFBundleRef bundle) CF_RETURNS_RETAINED;
CF_EXPORT void * _Nullable CFBundleGetFunctionPointerForName(CFBundleRef bundle, CFStringRef functionName);
CF_EXPORT void * _Nullable CFBundleGetDataPointerForName(CFBundleRef bundle, CFStringRef symbolName);
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
CF_EXTERN_C_END
#endif
