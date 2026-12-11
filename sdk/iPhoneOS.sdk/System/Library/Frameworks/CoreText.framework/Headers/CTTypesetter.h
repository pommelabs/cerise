/* cerise: CTTypesetter, from Apple's public Core Text documentation. */
#ifndef __CERISE_CTTYPESETTER__
#define __CERISE_CTTYPESETTER__
#include <CoreText/CTDefines.h>
#include <CoreText/CTLine.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef const struct CF_BRIDGED_TYPE(id) __CTTypesetter *CTTypesetterRef;
CT_EXPORT const CFStringRef kCTTypesetterOptionForcedEmbeddingLevel API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTTypesetterOptionAllowUnboundedLayout API_AVAILABLE(ios(12.0));
CT_EXPORT CFTypeID CTTypesetterGetTypeID(void) API_AVAILABLE(ios(3.2));
CT_EXPORT CTTypesetterRef CTTypesetterCreateWithAttributedString(CFAttributedStringRef string) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CTTypesetterRef CTTypesetterCreateWithAttributedStringAndOptions(CFAttributedStringRef string, CFDictionaryRef _Nullable options) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CTLineRef CTTypesetterCreateLine(CTTypesetterRef typesetter, CFRange stringRange) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CTLineRef CTTypesetterCreateLineWithOffset(CTTypesetterRef typesetter, CFRange stringRange, double offset) CF_RETURNS_RETAINED API_AVAILABLE(ios(6.0));
CT_EXPORT CFIndex CTTypesetterSuggestLineBreak(CTTypesetterRef typesetter, CFIndex startIndex, double width) API_AVAILABLE(ios(3.2));
CT_EXPORT CFIndex CTTypesetterSuggestLineBreakWithOffset(CTTypesetterRef typesetter, CFIndex startIndex, double width, double offset) API_AVAILABLE(ios(6.0));
CT_EXPORT CFIndex CTTypesetterSuggestClusterBreak(CTTypesetterRef typesetter, CFIndex startIndex, double width) API_AVAILABLE(ios(3.2));
CT_EXPORT CFIndex CTTypesetterSuggestClusterBreakWithOffset(CTTypesetterRef typesetter, CFIndex startIndex, double width, double offset) API_AVAILABLE(ios(6.0));
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
