/* cerise: CFFileDescriptor. Names and signatures from Apple's public
   CFFileDescriptor reference. */
#ifndef __COREFOUNDATION_CFFILEDESCRIPTOR__
#define __COREFOUNDATION_CFFILEDESCRIPTOR__
#include <CoreFoundation/CFBase.h>
#include <CoreFoundation/CFRunLoop.h>
CF_EXTERN_C_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef int CFFileDescriptorNativeDescriptor;
typedef struct CF_BRIDGED_MUTABLE_TYPE(id) __CFFileDescriptor *CFFileDescriptorRef;
CF_ENUM(CFOptionFlags) {
    kCFFileDescriptorReadCallBack = 1UL << 0,
    kCFFileDescriptorWriteCallBack = 1UL << 1
};
typedef void (*CFFileDescriptorCallBack)(CFFileDescriptorRef f, CFOptionFlags callBackTypes, void * _Nullable info);
typedef struct {
    CFIndex version;
    void * _Nullable info;
    void * _Nullable (* _Nullable retain)(void * _Nullable info);
    void (* _Nullable release)(void * _Nullable info);
    CFStringRef _Nonnull (* _Nullable copyDescription)(void * _Nullable info);
} CFFileDescriptorContext;
CF_EXPORT CFTypeID CFFileDescriptorGetTypeID(void);
CF_EXPORT CFFileDescriptorRef _Nullable CFFileDescriptorCreate(CFAllocatorRef _Nullable allocator, CFFileDescriptorNativeDescriptor fd, Boolean closeOnInvalidate, CFFileDescriptorCallBack callout, const CFFileDescriptorContext * _Nullable context) CF_RETURNS_RETAINED;
CF_EXPORT CFFileDescriptorNativeDescriptor CFFileDescriptorGetNativeDescriptor(CFFileDescriptorRef f);
CF_EXPORT void CFFileDescriptorGetContext(CFFileDescriptorRef f, CFFileDescriptorContext *context);
CF_EXPORT void CFFileDescriptorEnableCallBacks(CFFileDescriptorRef f, CFOptionFlags callBackTypes);
CF_EXPORT void CFFileDescriptorDisableCallBacks(CFFileDescriptorRef f, CFOptionFlags callBackTypes);
CF_EXPORT void CFFileDescriptorInvalidate(CFFileDescriptorRef f);
CF_EXPORT Boolean CFFileDescriptorIsValid(CFFileDescriptorRef f);
CF_EXPORT CFRunLoopSourceRef _Nullable CFFileDescriptorCreateRunLoopSource(CFAllocatorRef _Nullable allocator, CFFileDescriptorRef f, CFIndex order) CF_RETURNS_RETAINED;
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
CF_EXTERN_C_END
#endif
