/* cerise: CTFont. A subset: creating fonts and reading their names. */
#ifndef __CERISE_CTFONT__
#define __CERISE_CTFONT__
#include <CoreText/CTFontDescriptor.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef const struct CF_BRIDGED_TYPE(id) __CTFont *CTFontRef;
typedef CF_OPTIONS(uint32_t, CTFontSymbolicTraits) {
    kCTFontTraitItalic = (1 << 0),
    kCTFontTraitBold = (1 << 1),
    kCTFontTraitExpanded = (1 << 5),
    kCTFontTraitCondensed = (1 << 6),
    kCTFontTraitMonoSpace = (1 << 10),
};
CT_EXPORT CFTypeID CTFontGetTypeID(void);
CT_EXPORT CTFontRef CTFontCreateWithName(CFStringRef name, CGFloat size, const CGAffineTransform *_Nullable matrix) CF_RETURNS_RETAINED;
CT_EXPORT CTFontRef CTFontCreateWithGraphicsFont(CGFontRef graphicsFont, CGFloat size, const CGAffineTransform *_Nullable matrix, CTFontDescriptorRef _Nullable attributes) CF_RETURNS_RETAINED;
CT_EXPORT CGFontRef CTFontCopyGraphicsFont(CTFontRef font, CTFontDescriptorRef _Nullable * _Nullable attributes) CF_RETURNS_RETAINED;
CT_EXPORT CTFontRef CTFontCreateWithFontDescriptor(CTFontDescriptorRef descriptor, CGFloat size, const CGAffineTransform *_Nullable matrix) CF_RETURNS_RETAINED;
CT_EXPORT CTFontRef CTFontCreateForString(CTFontRef currentFont, CFStringRef string, CFRange range) CF_RETURNS_RETAINED;
CT_EXPORT CTFontDescriptorRef CTFontCopyFontDescriptor(CTFontRef font) CF_RETURNS_RETAINED;
CT_EXPORT CGFloat CTFontGetSize(CTFontRef font);
CT_EXPORT CTFontSymbolicTraits CTFontGetSymbolicTraits(CTFontRef font);
CT_EXPORT CFStringRef CTFontCopyPostScriptName(CTFontRef font) CF_RETURNS_RETAINED;
CT_EXPORT CFStringRef CTFontCopyFamilyName(CTFontRef font) CF_RETURNS_RETAINED;
CT_EXPORT CFTypeRef _Nullable CTFontCopyAttribute(CTFontRef font, CFStringRef attribute) CF_RETURNS_RETAINED;
typedef CF_ENUM(uint32_t, CTFontOrientation) {
    kCTFontOrientationDefault = 0,
    kCTFontOrientationHorizontal = 1,
    kCTFontOrientationVertical = 2,
};
CT_EXPORT CTFontRef CTFontCreateCopyWithAttributes(CTFontRef font, CGFloat size, const CGAffineTransform *_Nullable matrix, CTFontDescriptorRef _Nullable attributes) CF_RETURNS_RETAINED;
CT_EXPORT CGFloat CTFontGetAscent(CTFontRef font);
CT_EXPORT CGFloat CTFontGetDescent(CTFontRef font);
CT_EXPORT CGFloat CTFontGetLeading(CTFontRef font);
CT_EXPORT CGFloat CTFontGetCapHeight(CTFontRef font);
CT_EXPORT CGFloat CTFontGetXHeight(CTFontRef font);
CT_EXPORT unsigned CTFontGetUnitsPerEm(CTFontRef font);
CT_EXPORT CFIndex CTFontGetGlyphCount(CTFontRef font);
CT_EXPORT CGRect CTFontGetBoundingBox(CTFontRef font);
CT_EXPORT bool CTFontGetGlyphsForCharacters(CTFontRef font, const UniChar characters[_Nonnull], CGGlyph glyphs[_Nonnull], CFIndex count);
CT_EXPORT double CTFontGetAdvancesForGlyphs(CTFontRef font, CTFontOrientation orientation, const CGGlyph glyphs[_Nonnull], CGSize *_Nullable advances, CFIndex count);
CT_EXPORT CGRect CTFontGetBoundingRectsForGlyphs(CTFontRef font, CTFontOrientation orientation, const CGGlyph glyphs[_Nonnull], CGRect *_Nullable boundingRects, CFIndex count);
CT_EXPORT CGPathRef _Nullable CTFontCreatePathForGlyph(CTFontRef font, CGGlyph glyph, const CGAffineTransform *_Nullable matrix) CF_RETURNS_RETAINED;
/* Variation axes: an array of dictionaries keyed by the axis keys below. */
CT_EXPORT const CFStringRef kCTFontVariationAxisIdentifierKey;
CT_EXPORT const CFStringRef kCTFontVariationAxisMinimumValueKey;
CT_EXPORT const CFStringRef kCTFontVariationAxisMaximumValueKey;
CT_EXPORT const CFStringRef kCTFontVariationAxisDefaultValueKey;
CT_EXPORT const CFStringRef kCTFontVariationAxisNameKey;
CT_EXPORT CFArrayRef _Nullable CTFontCopyVariationAxes(CTFontRef font) CF_RETURNS_RETAINED;
CT_EXPORT CFDictionaryRef _Nullable CTFontCopyVariation(CTFontRef font) CF_RETURNS_RETAINED;
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
