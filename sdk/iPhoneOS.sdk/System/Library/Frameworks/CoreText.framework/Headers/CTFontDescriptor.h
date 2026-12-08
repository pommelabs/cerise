/* cerise: CTFontDescriptor and the font attribute and trait keys. */
#ifndef __CERISE_CTFONTDESCRIPTOR__
#define __CERISE_CTFONTDESCRIPTOR__
#include <CoreText/CTDefines.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef const struct CF_BRIDGED_TYPE(id) __CTFontDescriptor *CTFontDescriptorRef;
CT_EXPORT CFTypeID CTFontDescriptorGetTypeID(void) API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontURLAttribute API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontNameAttribute API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontDisplayNameAttribute API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontFamilyNameAttribute API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontStyleNameAttribute API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontTraitsAttribute API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontSizeAttribute API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontVariationAttribute API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontCascadeListAttribute API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontVariationAxesAttribute API_AVAILABLE(ios(11.0));
CT_EXPORT const CFStringRef kCTFontSymbolicTrait API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontWeightTrait API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontWidthTrait API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontSlantTrait API_AVAILABLE(ios(3.2));
CT_EXPORT CTFontDescriptorRef CTFontDescriptorCreateWithNameAndSize(CFStringRef name, CGFloat size) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CTFontDescriptorRef CTFontDescriptorCreateWithAttributes(CFDictionaryRef attributes) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CFDictionaryRef CTFontDescriptorCopyAttributes(CTFontDescriptorRef descriptor) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CFTypeRef _Nullable CTFontDescriptorCopyAttribute(CTFontDescriptorRef descriptor, CFStringRef attribute) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CT_EXPORT CTFontDescriptorRef CTFontDescriptorCreateCopyWithVariation(CTFontDescriptorRef original, CFNumberRef variationIdentifier, CGFloat variationValue) CF_RETURNS_RETAINED API_AVAILABLE(ios(3.2));
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
