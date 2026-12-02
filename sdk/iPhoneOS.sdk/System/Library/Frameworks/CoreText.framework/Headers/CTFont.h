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
CT_EXPORT CTFontRef CTFontCreateWithFontDescriptor(CTFontDescriptorRef descriptor, CGFloat size, const CGAffineTransform *_Nullable matrix) CF_RETURNS_RETAINED;
CT_EXPORT CTFontRef CTFontCreateForString(CTFontRef currentFont, CFStringRef string, CFRange range) CF_RETURNS_RETAINED;
CT_EXPORT CTFontDescriptorRef CTFontCopyFontDescriptor(CTFontRef font) CF_RETURNS_RETAINED;
CT_EXPORT CGFloat CTFontGetSize(CTFontRef font);
CT_EXPORT CTFontSymbolicTraits CTFontGetSymbolicTraits(CTFontRef font);
CT_EXPORT CFStringRef CTFontCopyPostScriptName(CTFontRef font) CF_RETURNS_RETAINED;
CT_EXPORT CFStringRef CTFontCopyFamilyName(CTFontRef font) CF_RETURNS_RETAINED;
CT_EXPORT CFTypeRef _Nullable CTFontCopyAttribute(CTFontRef font, CFStringRef attribute) CF_RETURNS_RETAINED;
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
