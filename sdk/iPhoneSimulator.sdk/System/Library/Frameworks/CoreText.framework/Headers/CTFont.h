/* cerise: CTFont. A subset: creating fonts and reading their names. */
#ifndef __CERISE_CTFONT__
#define __CERISE_CTFONT__
#include <CoreText/CTFontDescriptor.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef const struct CF_BRIDGED_TYPE(UIFont) __CTFont *CTFontRef;
typedef CF_OPTIONS(uint32_t, CTFontSymbolicTraits) {
    kCTFontTraitItalic = (1 << 0),
    kCTFontTraitBold = (1 << 1),
    kCTFontTraitExpanded = (1 << 5),
    kCTFontTraitCondensed = (1 << 6),
    kCTFontTraitMonoSpace = (1 << 10),
    kCTFontTraitVertical = (1 << 11),
    kCTFontTraitUIOptimized = (1 << 12),
    kCTFontTraitColorGlyphs = (1 << 13),
    kCTFontTraitComposite = (1 << 14),
    kCTFontTraitClassMask = (15U << 28),
    kCTFontItalicTrait = kCTFontTraitItalic,
    kCTFontBoldTrait = kCTFontTraitBold,
    kCTFontExpandedTrait = kCTFontTraitExpanded,
    kCTFontCondensedTrait = kCTFontTraitCondensed,
    kCTFontMonoSpaceTrait = kCTFontTraitMonoSpace,
    kCTFontVerticalTrait = kCTFontTraitVertical,
    kCTFontUIOptimizedTrait = kCTFontTraitUIOptimized,
    kCTFontColorGlyphsTrait = kCTFontTraitColorGlyphs,
    kCTFontCompositeTrait = kCTFontTraitComposite,
    kCTFontClassMaskTrait = kCTFontTraitClassMask,
};
CT_EXPORT CFTypeID CTFontGetTypeID(void) API_AVAILABLE(ios(3.2));
CT_EXPORT CTFontRef CTFontCreateWithName(CFStringRef name, CGFloat size, const CGAffineTransform *_Nullable matrix) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CTFontRef CTFontCreateWithGraphicsFont(CGFontRef graphicsFont, CGFloat size, const CGAffineTransform *_Nullable matrix, CTFontDescriptorRef _Nullable attributes) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CGFontRef CTFontCopyGraphicsFont(CTFontRef font, CTFontDescriptorRef _Nullable * _Nullable attributes) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CTFontRef CTFontCreateWithFontDescriptor(CTFontDescriptorRef descriptor, CGFloat size, const CGAffineTransform *_Nullable matrix) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CTFontRef CTFontCreateForString(CTFontRef currentFont, CFStringRef string, CFRange range) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CTFontDescriptorRef CTFontCopyFontDescriptor(CTFontRef font) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CGFloat CTFontGetSize(CTFontRef font) API_AVAILABLE(ios(3.2));
CT_EXPORT CTFontSymbolicTraits CTFontGetSymbolicTraits(CTFontRef font) API_AVAILABLE(ios(3.2));
CT_EXPORT CFStringRef CTFontCopyPostScriptName(CTFontRef font) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CFStringRef CTFontCopyFamilyName(CTFontRef font) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CFTypeRef _Nullable CTFontCopyAttribute(CTFontRef font, CFStringRef attribute) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
typedef CF_ENUM(uint32_t, CTFontOrientation) {
    kCTFontOrientationDefault = 0,
    kCTFontOrientationHorizontal = 1,
    kCTFontOrientationVertical = 2,
};
CT_EXPORT CTFontRef CTFontCreateCopyWithAttributes(CTFontRef font, CGFloat size, const CGAffineTransform *_Nullable matrix, CTFontDescriptorRef _Nullable attributes) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CGFloat CTFontGetAscent(CTFontRef font) API_AVAILABLE(ios(3.2));
CT_EXPORT CGFloat CTFontGetDescent(CTFontRef font) API_AVAILABLE(ios(3.2));
CT_EXPORT CGFloat CTFontGetLeading(CTFontRef font) API_AVAILABLE(ios(3.2));
CT_EXPORT CGFloat CTFontGetCapHeight(CTFontRef font) API_AVAILABLE(ios(3.2));
CT_EXPORT CGFloat CTFontGetXHeight(CTFontRef font) API_AVAILABLE(ios(3.2));
CT_EXPORT unsigned CTFontGetUnitsPerEm(CTFontRef font) API_AVAILABLE(ios(3.2));
CT_EXPORT CFIndex CTFontGetGlyphCount(CTFontRef font) API_AVAILABLE(ios(3.2));
CT_EXPORT CGRect CTFontGetBoundingBox(CTFontRef font) API_AVAILABLE(ios(3.2));
CT_EXPORT CGFloat CTFontGetUnderlinePosition(CTFontRef font) API_AVAILABLE(ios(3.2));
CT_EXPORT CGFloat CTFontGetUnderlineThickness(CTFontRef font) API_AVAILABLE(ios(3.2));
CT_EXPORT CGFloat CTFontGetSlantAngle(CTFontRef font) API_AVAILABLE(ios(3.2));
CT_EXPORT CGGlyph CTFontGetGlyphWithName(CTFontRef font, CFStringRef glyphName) API_AVAILABLE(ios(3.2));
CT_EXPORT void CTFontDrawGlyphs(CTFontRef font, const CGGlyph glyphs[_Nonnull], const CGPoint positions[_Nonnull], size_t count, CGContextRef context) API_AVAILABLE(ios(4.2));
CT_EXPORT bool CTFontGetGlyphsForCharacters(CTFontRef font, const UniChar characters[_Nonnull], CGGlyph glyphs[_Nonnull], CFIndex count) API_AVAILABLE(ios(3.2));
CT_EXPORT double CTFontGetAdvancesForGlyphs(CTFontRef font, CTFontOrientation orientation, const CGGlyph glyphs[_Nonnull], CGSize *_Nullable advances, CFIndex count) API_AVAILABLE(ios(3.2));
CT_EXPORT CGRect CTFontGetBoundingRectsForGlyphs(CTFontRef font, CTFontOrientation orientation, const CGGlyph glyphs[_Nonnull], CGRect *_Nullable boundingRects, CFIndex count) API_AVAILABLE(ios(3.2));
CT_EXPORT CGPathRef _Nullable CTFontCreatePathForGlyph(CTFontRef font, CGGlyph glyph, const CGAffineTransform *_Nullable matrix) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
/* Variation axes: an array of dictionaries keyed by the axis keys below. */
CT_EXPORT const CFStringRef kCTFontVariationAxisIdentifierKey API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontVariationAxisMinimumValueKey API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontVariationAxisMaximumValueKey API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontVariationAxisDefaultValueKey API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontVariationAxisNameKey API_AVAILABLE(ios(3.2));
CT_EXPORT CFArrayRef _Nullable CTFontCopyVariationAxes(CTFontRef font) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CFDictionaryRef _Nullable CTFontCopyVariation(CTFontRef font) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
