/* cerise: CTFontManager. A subset: listing the installed font families, and
   registering the fonts in a file. */
#ifndef __CERISE_CTFONTMANAGER__
#define __CERISE_CTFONTMANAGER__
#include <CoreText/CTDefines.h>
CF_ASSUME_NONNULL_BEGIN
CT_EXPORT CFArrayRef CTFontManagerCopyAvailableFontFamilyNames(void) CF_RETURNS_RETAINED;
CT_EXPORT CFArrayRef _Nullable CTFontManagerCreateFontDescriptorsFromURL(CFURLRef fileURL) CF_RETURNS_RETAINED;

typedef CF_ENUM(uint32_t, CTFontManagerScope) {
    kCTFontManagerScopeNone = 0,
    kCTFontManagerScopeProcess = 1,
    kCTFontManagerScopePersistent = 2,
};
CT_EXPORT bool CTFontManagerRegisterFontsForURL(CFURLRef fontURL, CTFontManagerScope scope, CFErrorRef _Nullable * _Nullable error);
CT_EXPORT bool CTFontManagerUnregisterFontsForURL(CFURLRef fontURL, CTFontManagerScope scope, CFErrorRef _Nullable * _Nullable error);
CT_EXPORT bool CTFontManagerRegisterGraphicsFont(CGFontRef font, CFErrorRef _Nullable * _Nullable error);
CT_EXPORT bool CTFontManagerUnregisterGraphicsFont(CGFontRef font, CFErrorRef _Nullable * _Nullable error);

CT_EXPORT const CFStringRef kCTFontManagerErrorDomain;
CT_EXPORT const CFStringRef kCTFontManagerErrorFontURLsKey;
typedef CF_ENUM(CFIndex, CTFontManagerError) {
    kCTFontManagerErrorFileNotFound = 101,
    kCTFontManagerErrorInsufficientPermissions = 102,
    kCTFontManagerErrorUnrecognizedFormat = 103,
    kCTFontManagerErrorInvalidFontData = 104,
    kCTFontManagerErrorAlreadyRegistered = 105,
    kCTFontManagerErrorNotRegistered = 201,
    kCTFontManagerErrorInUse = 202,
    kCTFontManagerErrorSystemRequired = 203,
};
CF_ASSUME_NONNULL_END
#endif
