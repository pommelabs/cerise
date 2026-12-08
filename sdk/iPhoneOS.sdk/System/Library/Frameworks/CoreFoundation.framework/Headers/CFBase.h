/* cerise: CoreFoundation base types and polymorphic functions. */
#ifndef __COREFOUNDATION_CFBASE__
#define __COREFOUNDATION_CFBASE__
#include <TargetConditionals.h>
#include <Availability.h>
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>
#include <MacTypes.h>

#if defined(__cplusplus)
#define CF_EXTERN_C_BEGIN extern "C" {
#define CF_EXTERN_C_END }
#define CF_EXPORT extern "C" __attribute__((visibility("default")))
#else
#define CF_EXTERN_C_BEGIN
#define CF_EXTERN_C_END
#define CF_EXPORT extern __attribute__((visibility("default")))
#endif
#define CF_EXTERN CF_EXPORT
#define CF_INLINE static __inline__ __attribute__((always_inline))
#define __CF_ENUM_ATTRIBUTES __attribute__((enum_extensibility(open)))
#define __CF_CLOSED_ENUM_ATTRIBUTES __attribute__((enum_extensibility(closed)))
#define __CF_OPTIONS_ATTRIBUTES __attribute__((flag_enum, enum_extensibility(open)))
#define __CF_ENUM_GET_MACRO(_1, _2, NAME, ...) NAME
#define __CF_ANON_ENUM(_type) enum __CF_ENUM_ATTRIBUTES : _type
#define __CF_NAMED_ENUM(_type, _name) enum __CF_ENUM_ATTRIBUTES _name : _type _name; enum _name : _type
#define CF_ENUM(...) __CF_ENUM_GET_MACRO(__VA_ARGS__, __CF_NAMED_ENUM, __CF_ANON_ENUM, )(__VA_ARGS__)
#define CF_CLOSED_ENUM(_type, _name) enum __CF_CLOSED_ENUM_ATTRIBUTES _name : _type _name; enum _name : _type
#if defined(__cplusplus)
/* In C++, an option set is the integer type itself, so that 0 and the
 * results of | and & convert to it without casts (as in
 * swift-corelibs-foundation's CFBase.h). The enum names the flags. */
#define CF_OPTIONS(_type, _name) __attribute__((availability(swift,unavailable))) _type _name; enum __CF_OPTIONS_ATTRIBUTES : _name
#else
#define CF_OPTIONS(_type, _name) enum __CF_OPTIONS_ATTRIBUTES _name : _type _name; enum _name : _type
#endif
#define CF_ASSUME_NONNULL_BEGIN _Pragma("clang assume_nonnull begin")
#define CF_ASSUME_NONNULL_END _Pragma("clang assume_nonnull end")
#define CF_IMPLICIT_BRIDGING_ENABLED _Pragma("clang arc_cf_code_audited begin")
#define CF_IMPLICIT_BRIDGING_DISABLED _Pragma("clang arc_cf_code_audited end")
#define CF_RETURNS_RETAINED __attribute__((cf_returns_retained))
#define CF_RETURNS_NOT_RETAINED __attribute__((cf_returns_not_retained))
#define CF_CONSUMED __attribute__((cf_consumed))
#define CF_RELEASES_ARGUMENT __attribute__((cf_consumed))
#define CF_BRIDGED_TYPE(T) __attribute__((objc_bridge(T)))
#define CF_BRIDGED_MUTABLE_TYPE(T) __attribute__((objc_bridge_mutable(T)))
#define CF_RELATED_TYPE(T, C, I) __attribute__((objc_bridge_related(T, C, I)))
#define CF_SWIFT_NAME(_name) __attribute__((swift_name(#_name)))
#define CF_REFINED_FOR_SWIFT __attribute__((swift_private))
#define CF_NOESCAPE __attribute__((noescape))
#define CF_FORMAT_FUNCTION(F, A) __attribute__((format(__CFString__, F, A)))
#define CF_FORMAT_ARGUMENT(A) __attribute__((format_arg(A)))
#if __has_feature(objc_arc)
#define CF_AUTOMATED_REFCOUNT_UNAVAILABLE __attribute__((unavailable("not available in automatic reference counting mode")))
#else
#define CF_AUTOMATED_REFCOUNT_UNAVAILABLE
#endif
#define CF_STRING_ENUM __attribute__((swift_wrapper(enum)))
#define CF_EXTENSIBLE_STRING_ENUM __attribute__((swift_wrapper(struct)))
#define CF_TYPED_ENUM CF_STRING_ENUM
#define CF_TYPED_EXTENSIBLE_ENUM CF_EXTENSIBLE_STRING_ENUM
#define CF_WARN_UNUSED_RESULT __attribute__((warn_unused_result))
#define CF_NO_TAIL_CALL __attribute__((not_tail_called))
#ifndef CF_USE_OSBYTEORDER_H
#define CF_USE_OSBYTEORDER_H 1
#endif

CF_EXTERN_C_BEGIN
CF_ASSUME_NONNULL_BEGIN

typedef unsigned long CFTypeID;
typedef unsigned long CFOptionFlags;
typedef unsigned long CFHashCode;
typedef signed long CFIndex;

typedef const void *CFTypeRef;
typedef const struct CF_BRIDGED_TYPE(NSString) __CFString *CFStringRef;
typedef struct CF_BRIDGED_MUTABLE_TYPE(NSMutableString) __CFString *CFMutableStringRef;
typedef CFTypeRef CFPropertyListRef;

typedef CF_ENUM(CFIndex, CFComparisonResult) {
    kCFCompareLessThan = -1L,
    kCFCompareEqualTo = 0,
    kCFCompareGreaterThan = 1
};
typedef CFComparisonResult (*CFComparatorFunction)(const void *val1, const void *val2, void * _Nullable context);

static const CFIndex kCFNotFound = -1;

typedef struct {
    CFIndex location;
    CFIndex length;
} CFRange;
CF_INLINE CFRange CFRangeMake(CFIndex loc, CFIndex len) {
    CFRange range;
    range.location = loc;
    range.length = len;
    return range;
}
CF_EXPORT CFRange __CFRangeMake(CFIndex loc, CFIndex len);

typedef const struct CF_BRIDGED_TYPE(NSNull) __CFNull *CFNullRef;
CF_EXPORT CFTypeID CFNullGetTypeID(void);
CF_EXPORT const CFNullRef kCFNull;

typedef const struct CF_BRIDGED_TYPE(id) __CFAllocator *CFAllocatorRef;
CF_EXPORT const CFAllocatorRef _Nullable kCFAllocatorDefault;
CF_EXPORT const CFAllocatorRef kCFAllocatorSystemDefault;
CF_EXPORT const CFAllocatorRef kCFAllocatorMalloc;
CF_EXPORT const CFAllocatorRef kCFAllocatorMallocZone;
CF_EXPORT const CFAllocatorRef kCFAllocatorNull;
CF_EXPORT const CFAllocatorRef kCFAllocatorUseContext;

typedef const void *_Nullable (*CFAllocatorRetainCallBack)(const void *info);
typedef void (*CFAllocatorReleaseCallBack)(const void *info);
typedef CFStringRef _Nullable (*CFAllocatorCopyDescriptionCallBack)(const void *info);
typedef void *_Nullable (*CFAllocatorAllocateCallBack)(CFIndex allocSize, CFOptionFlags hint, void * _Nullable info);
typedef void *_Nullable (*CFAllocatorReallocateCallBack)(void *ptr, CFIndex newsize, CFOptionFlags hint, void * _Nullable info);
typedef void (*CFAllocatorDeallocateCallBack)(void *ptr, void * _Nullable info);
typedef CFIndex (*CFAllocatorPreferredSizeCallBack)(CFIndex size, CFOptionFlags hint, void * _Nullable info);
typedef struct {
    CFIndex version;
    void * _Nullable info;
    CFAllocatorRetainCallBack _Nullable retain;
    CFAllocatorReleaseCallBack _Nullable release;
    CFAllocatorCopyDescriptionCallBack _Nullable copyDescription;
    CFAllocatorAllocateCallBack allocate;
    CFAllocatorReallocateCallBack _Nullable reallocate;
    CFAllocatorDeallocateCallBack _Nullable deallocate;
    CFAllocatorPreferredSizeCallBack _Nullable preferredSize;
} CFAllocatorContext;

CF_EXPORT CFTypeID CFAllocatorGetTypeID(void);
CF_EXPORT void CFAllocatorSetDefault(CFAllocatorRef allocator);
CF_EXPORT CFAllocatorRef CFAllocatorGetDefault(void);
CF_EXPORT CFAllocatorRef _Nullable CFAllocatorCreate(CFAllocatorRef _Nullable allocator, CFAllocatorContext *context) CF_RETURNS_RETAINED;
CF_EXPORT void *_Nullable CFAllocatorAllocate(CFAllocatorRef _Nullable allocator, CFIndex size, CFOptionFlags hint);
CF_EXPORT void *_Nullable CFAllocatorReallocate(CFAllocatorRef _Nullable allocator, void * _Nullable ptr, CFIndex newsize, CFOptionFlags hint);
CF_EXPORT void CFAllocatorDeallocate(CFAllocatorRef _Nullable allocator, void *ptr);
CF_EXPORT CFIndex CFAllocatorGetPreferredSizeForSize(CFAllocatorRef _Nullable allocator, CFIndex size, CFOptionFlags hint);
CF_EXPORT void CFAllocatorGetContext(CFAllocatorRef _Nullable allocator, CFAllocatorContext *context);

CF_EXPORT CFTypeID CFGetTypeID(CFTypeRef cf);
CF_EXPORT CFStringRef _Nullable CFCopyTypeIDDescription(CFTypeID type_id) CF_RETURNS_RETAINED;
CF_EXPORT CFTypeRef CFRetain(CFTypeRef cf);
CF_EXPORT void CFRelease(CFTypeRef cf);
CF_EXPORT CFTypeRef CFAutorelease(CFTypeRef CF_RELEASES_ARGUMENT arg) API_AVAILABLE(ios(7.0));
CF_EXPORT CFIndex CFGetRetainCount(CFTypeRef cf);
CF_EXPORT Boolean CFEqual(CFTypeRef cf1, CFTypeRef cf2);
CF_EXPORT CFHashCode CFHash(CFTypeRef cf);
CF_EXPORT CFStringRef _Nullable CFCopyDescription(CFTypeRef _Nullable cf) CF_RETURNS_RETAINED;
CF_EXPORT CFAllocatorRef _Nullable CFGetAllocator(CFTypeRef cf);
CF_EXPORT CFTypeRef _Nullable CFMakeCollectable(CFTypeRef _Nullable cf) CF_AUTOMATED_REFCOUNT_UNAVAILABLE;

CF_ASSUME_NONNULL_END
CF_EXTERN_C_END

#endif
