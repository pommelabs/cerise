/* cerise: CFData. */
#ifndef __COREFOUNDATION_CFDATA__
#define __COREFOUNDATION_CFDATA__
#include <CoreFoundation/CFBase.h>
CF_EXTERN_C_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef const struct CF_BRIDGED_TYPE(NSData) __CFData *CFDataRef;
typedef struct CF_BRIDGED_MUTABLE_TYPE(NSMutableData) __CFData *CFMutableDataRef;
CF_EXPORT CFTypeID CFDataGetTypeID(void);
/* The Create functions return implicitly unwrapped values in Swift, as
   Apple's documentation declares them (CFDataCreateMutable(_:_:) -> CFMutableData!). */
CF_EXPORT CFDataRef _Null_unspecified CFDataCreate(CFAllocatorRef _Nullable allocator, const UInt8 * _Nullable bytes, CFIndex length) CF_RETURNS_RETAINED;
CF_EXPORT CFDataRef _Null_unspecified CFDataCreateWithBytesNoCopy(CFAllocatorRef _Nullable allocator, const UInt8 *bytes, CFIndex length, CFAllocatorRef _Nullable bytesDeallocator) CF_RETURNS_RETAINED;
CF_EXPORT CFDataRef _Null_unspecified CFDataCreateCopy(CFAllocatorRef _Nullable allocator, CFDataRef theData) CF_RETURNS_RETAINED;
CF_EXPORT CFMutableDataRef _Null_unspecified CFDataCreateMutable(CFAllocatorRef _Nullable allocator, CFIndex capacity) CF_RETURNS_RETAINED;
CF_EXPORT CFMutableDataRef _Null_unspecified CFDataCreateMutableCopy(CFAllocatorRef _Nullable allocator, CFIndex capacity, CFDataRef theData) CF_RETURNS_RETAINED;
CF_EXPORT CFIndex CFDataGetLength(CFDataRef theData);
CF_EXPORT const UInt8 * _Nullable CFDataGetBytePtr(CFDataRef theData);
CF_EXPORT UInt8 * _Nullable CFDataGetMutableBytePtr(CFMutableDataRef theData);
CF_EXPORT void CFDataGetBytes(CFDataRef theData, CFRange range, UInt8 *buffer);
CF_EXPORT void CFDataSetLength(CFMutableDataRef theData, CFIndex length);
CF_EXPORT void CFDataIncreaseLength(CFMutableDataRef theData, CFIndex extraLength);
CF_EXPORT void CFDataAppendBytes(CFMutableDataRef theData, const UInt8 *bytes, CFIndex length);
CF_EXPORT void CFDataReplaceBytes(CFMutableDataRef theData, CFRange range, const UInt8 * _Nullable newBytes, CFIndex newLength);
CF_EXPORT void CFDataDeleteBytes(CFMutableDataRef theData, CFRange range);
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
CF_EXTERN_C_END
#endif
