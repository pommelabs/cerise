/* cerise: CTRun, a run of glyphs in a line that share attributes. */
#ifndef __CERISE_CTRUN__
#define __CERISE_CTRUN__
#include <CoreText/CTDefines.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef const struct CF_BRIDGED_TYPE(id) __CTRun *CTRunRef;
typedef CF_OPTIONS(uint32_t, CTRunStatus) {
    kCTRunStatusNoStatus = 0,
    kCTRunStatusRightToLeft = (1 << 0),
    kCTRunStatusNonMonotonic = (1 << 1),
    kCTRunStatusHasNonIdentityMatrix = (1 << 2),
};
CT_EXPORT CFTypeID CTRunGetTypeID(void) API_AVAILABLE(ios(3.2));
CT_EXPORT CTRunStatus CTRunGetStatus(CTRunRef run) API_AVAILABLE(ios(3.2));
CT_EXPORT CFIndex CTRunGetGlyphCount(CTRunRef run) API_AVAILABLE(ios(3.2));
CT_EXPORT CFDictionaryRef CTRunGetAttributes(CTRunRef run) API_AVAILABLE(ios(3.2));
CT_EXPORT CFRange CTRunGetStringRange(CTRunRef run) API_AVAILABLE(ios(3.2));
CT_EXPORT const CGGlyph *_Nullable CTRunGetGlyphsPtr(CTRunRef run) API_AVAILABLE(ios(3.2));
CT_EXPORT void CTRunGetGlyphs(CTRunRef run, CFRange range, CGGlyph buffer[_Nonnull]) API_AVAILABLE(ios(3.2));
CT_EXPORT const CGPoint *_Nullable CTRunGetPositionsPtr(CTRunRef run) API_AVAILABLE(ios(3.2));
CT_EXPORT void CTRunGetPositions(CTRunRef run, CFRange range, CGPoint buffer[_Nonnull]) API_AVAILABLE(ios(3.2));
CT_EXPORT const CGSize *_Nullable CTRunGetAdvancesPtr(CTRunRef run) API_AVAILABLE(ios(3.2));
CT_EXPORT void CTRunGetAdvances(CTRunRef run, CFRange range, CGSize buffer[_Nonnull]) API_AVAILABLE(ios(3.2));
CT_EXPORT const CFIndex *_Nullable CTRunGetStringIndicesPtr(CTRunRef run) API_AVAILABLE(ios(3.2));
CT_EXPORT void CTRunGetStringIndices(CTRunRef run, CFRange range, CFIndex buffer[_Nonnull]) API_AVAILABLE(ios(3.2));
CT_EXPORT double CTRunGetTypographicBounds(CTRunRef run, CFRange range, CGFloat *_Nullable ascent, CGFloat *_Nullable descent, CGFloat *_Nullable leading) API_AVAILABLE(ios(3.2));
CT_EXPORT void CTRunDraw(CTRunRef run, CGContextRef context, CFRange range) API_AVAILABLE(ios(3.2));
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
