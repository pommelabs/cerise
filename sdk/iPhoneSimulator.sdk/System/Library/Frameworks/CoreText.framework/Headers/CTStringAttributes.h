/* cerise: the attribute keys Core Text reads from an attributed string.
   A subset. */
#ifndef __CERISE_CTSTRINGATTRIBUTES__
#define __CERISE_CTSTRINGATTRIBUTES__
#include <CoreText/CTDefines.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CT_EXPORT const CFStringRef kCTFontAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTKernAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTLigatureAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTForegroundColorAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTForegroundColorFromContextAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTStrokeWidthAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTStrokeColorAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTUnderlineStyleAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTBaselineOffsetAttributeName API_AVAILABLE(ios(11.0));
CT_EXPORT const CFStringRef kCTParagraphStyleAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTUnderlineColorAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTSuperscriptAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTVerticalFormsAttributeName API_AVAILABLE(ios(4.3));
CT_EXPORT const CFStringRef kCTWritingDirectionAttributeName API_AVAILABLE(ios(5.0));
typedef CF_OPTIONS(int32_t, CTUnderlineStyle) {
    kCTUnderlineStyleNone = 0x00,
    kCTUnderlineStyleSingle = 0x01,
    kCTUnderlineStyleThick = 0x02,
    kCTUnderlineStyleDouble = 0x09,
};
typedef CF_OPTIONS(int32_t, CTUnderlineStyleModifiers) {
    kCTUnderlinePatternSolid = 0x0000,
    kCTUnderlinePatternDot = 0x0100,
    kCTUnderlinePatternDash = 0x0200,
    kCTUnderlinePatternDashDot = 0x0300,
    kCTUnderlinePatternDashDotDot = 0x0400,
};
typedef CF_ENUM(int, CTWritingDirectionModifier) {
    kCTWritingDirectionEmbedding = (0 << 1),
    kCTWritingDirectionOverride = (1 << 1),
};
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
