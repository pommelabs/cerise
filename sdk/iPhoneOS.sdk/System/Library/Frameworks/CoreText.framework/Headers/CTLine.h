/* cerise: CTLine, one line of laid-out text. */
#ifndef __CERISE_CTLINE__
#define __CERISE_CTLINE__
#include <CoreText/CTDefines.h>
#include <CoreText/CTRun.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef const struct CF_BRIDGED_TYPE(id) __CTLine *CTLineRef;
typedef CF_OPTIONS(CFOptionFlags, CTLineBoundsOptions) {
    kCTLineBoundsExcludeTypographicLeading = 1 << 0,
    kCTLineBoundsExcludeTypographicShifts = 1 << 1,
    kCTLineBoundsUseHangingPunctuation = 1 << 2,
    kCTLineBoundsUseGlyphPathBounds = 1 << 3,
    kCTLineBoundsUseOpticalBounds = 1 << 4,
    kCTLineBoundsIncludeLanguageExtents = 1 << 5,
};
CT_EXPORT CFTypeID CTLineGetTypeID(void) API_AVAILABLE(ios(3.2));
CT_EXPORT CTLineRef CTLineCreateWithAttributedString(CFAttributedStringRef attrString) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CFIndex CTLineGetGlyphCount(CTLineRef line) API_AVAILABLE(ios(3.2));
CT_EXPORT CFArrayRef CTLineGetGlyphRuns(CTLineRef line) API_AVAILABLE(ios(3.2));
CT_EXPORT CFRange CTLineGetStringRange(CTLineRef line) API_AVAILABLE(ios(3.2));
CT_EXPORT CGRect CTLineGetBoundsWithOptions(CTLineRef line, CTLineBoundsOptions options) API_AVAILABLE(ios(6.0));
CT_EXPORT double CTLineGetTypographicBounds(CTLineRef line, CGFloat *_Nullable ascent, CGFloat *_Nullable descent, CGFloat *_Nullable leading) API_AVAILABLE(ios(3.2));
CT_EXPORT CGRect CTLineGetImageBounds(CTLineRef line, CGContextRef _Nullable context) API_AVAILABLE(ios(3.2));
CT_EXPORT CFIndex CTLineGetStringIndexForPosition(CTLineRef line, CGPoint position) API_AVAILABLE(ios(3.2));
CT_EXPORT CGFloat CTLineGetOffsetForStringIndex(CTLineRef line, CFIndex charIndex, CGFloat *_Nullable secondaryOffset) API_AVAILABLE(ios(3.2));
CT_EXPORT void CTLineDraw(CTLineRef line, CGContextRef context) API_AVAILABLE(ios(3.2));
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
