/* cerise: CFAttributedString. A subset: creating an attributed string
   from a string and one attribute dictionary, and reading it back.
   Toll-free bridged with NSAttributedString.

   Written from Apple's public Core Foundation documentation
   (developer.apple.com/documentation/corefoundation/cfattributedstring). */
#ifndef __COREFOUNDATION_CFATTRIBUTEDSTRING__
#define __COREFOUNDATION_CFATTRIBUTEDSTRING__
#include <CoreFoundation/CFBase.h>
#include <CoreFoundation/CFString.h>
#include <CoreFoundation/CFDictionary.h>

CF_EXTERN_C_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef const struct CF_BRIDGED_TYPE(NSAttributedString) __CFAttributedString *CFAttributedStringRef;
typedef struct CF_BRIDGED_MUTABLE_TYPE(NSMutableAttributedString) __CFAttributedString *CFMutableAttributedStringRef;
CF_EXPORT CFTypeID CFAttributedStringGetTypeID(void);
CF_EXPORT CFAttributedStringRef _Nullable CFAttributedStringCreate(CFAllocatorRef _Nullable alloc, CFStringRef str, CFDictionaryRef _Nullable attributes) CF_RETURNS_RETAINED;
CF_EXPORT CFAttributedStringRef CFAttributedStringCreateCopy(CFAllocatorRef _Nullable alloc, CFAttributedStringRef aStr) CF_RETURNS_RETAINED;
CF_EXPORT CFMutableAttributedStringRef CFAttributedStringCreateMutable(CFAllocatorRef _Nullable alloc, CFIndex maxLength) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef CFAttributedStringGetString(CFAttributedStringRef aStr);
CF_EXPORT CFIndex CFAttributedStringGetLength(CFAttributedStringRef aStr);
CF_EXPORT CFDictionaryRef _Nullable CFAttributedStringGetAttributes(CFAttributedStringRef aStr, CFIndex loc, CFRange * _Nullable effectiveRange);
CF_EXPORT void CFAttributedStringReplaceString(CFMutableAttributedStringRef aStr, CFRange range, CFStringRef _Nullable replacement);
CF_EXPORT void CFAttributedStringSetAttribute(CFMutableAttributedStringRef aStr, CFRange range, CFStringRef attrName, CFTypeRef value);
CF_EXPORT void CFAttributedStringSetAttributes(CFMutableAttributedStringRef aStr, CFRange range, CFDictionaryRef _Nullable replacement, Boolean clearOtherAttributes);
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
CF_EXTERN_C_END
#endif
