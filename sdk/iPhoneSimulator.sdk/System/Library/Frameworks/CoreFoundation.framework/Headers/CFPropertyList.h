/* cerise: CFPropertyList. */
#ifndef __COREFOUNDATION_CFPROPERTYLIST__
#define __COREFOUNDATION_CFPROPERTYLIST__
#include <CoreFoundation/CFBase.h>
#include <CoreFoundation/CFData.h>
#include <CoreFoundation/CFError.h>
#include <CoreFoundation/CFString.h>
CF_EXTERN_C_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef CF_OPTIONS(CFOptionFlags, CFPropertyListMutabilityOptions) {
    kCFPropertyListImmutable = 0,
    kCFPropertyListMutableContainers = 1,
    kCFPropertyListMutableContainersAndLeaves = 2,
};
typedef CF_ENUM(CFIndex, CFPropertyListFormat) {
    kCFPropertyListOpenStepFormat = 1,
    kCFPropertyListXMLFormat_v1_0 = 100,
    kCFPropertyListBinaryFormat_v1_0 = 200,
};
CF_EXPORT Boolean CFPropertyListIsValid(CFPropertyListRef plist, CFPropertyListFormat format);
CF_EXPORT CFPropertyListRef _Nullable CFPropertyListCreateWithData(CFAllocatorRef _Nullable allocator, CFDataRef data, CFOptionFlags options, CFPropertyListFormat * _Nullable format, CFErrorRef * _Nullable error) CF_RETURNS_RETAINED API_AVAILABLE(ios(4.0));
CF_EXPORT CFDataRef _Nullable CFPropertyListCreateData(CFAllocatorRef _Nullable allocator, CFPropertyListRef propertyList, CFPropertyListFormat format, CFOptionFlags options, CFErrorRef * _Nullable error) CF_RETURNS_RETAINED API_AVAILABLE(ios(4.0));
CF_EXPORT CFPropertyListRef _Nullable CFPropertyListCreateFromXMLData(CFAllocatorRef _Nullable allocator, CFDataRef xmlData, CFOptionFlags mutabilityOption, CFStringRef _Nullable * _Nullable errorString) CF_RETURNS_RETAINED API_DEPRECATED("Use CFPropertyListCreateWithData instead.", ios(2.0, 8.0));
CF_EXPORT CFDataRef _Nullable CFPropertyListCreateXMLData(CFAllocatorRef _Nullable allocator, CFPropertyListRef propertyList) CF_RETURNS_RETAINED API_DEPRECATED("Use CFPropertyListCreateData instead.", ios(2.0, 8.0));
CF_EXPORT CFPropertyListRef CFPropertyListCreateDeepCopy(CFAllocatorRef _Nullable allocator, CFPropertyListRef propertyList, CFOptionFlags mutabilityOption) CF_RETURNS_RETAINED;
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
CF_EXTERN_C_END
#endif
