/* cerise: CTFontManager. A subset: listing the installed font families, and
   registering the fonts in a file. */
#ifndef __CERISE_CTFONTMANAGER__
#define __CERISE_CTFONTMANAGER__
#include <CoreText/CTDefines.h>
CF_ASSUME_NONNULL_BEGIN
CT_EXPORT CFArrayRef CTFontManagerCopyAvailableFontFamilyNames(void) CF_RETURNS_RETAINED API_AVAILABLE(ios(10.0));
CT_EXPORT CFArrayRef _Nullable CTFontManagerCreateFontDescriptorsFromURL(CFURLRef fileURL) CF_RETURNS_RETAINED API_AVAILABLE(ios(7.0));

typedef CF_ENUM(uint32_t, CTFontManagerScope) {
    kCTFontManagerScopeNone = 0,
    kCTFontManagerScopeProcess = 1,
    kCTFontManagerScopePersistent = 2,
};
CT_EXPORT bool CTFontManagerRegisterFontsForURL(CFURLRef fontURL, CTFontManagerScope scope, CFErrorRef _Nullable * _Nullable error) API_AVAILABLE(ios(4.1));
CT_EXPORT bool CTFontManagerUnregisterFontsForURL(CFURLRef fontURL, CTFontManagerScope scope, CFErrorRef _Nullable * _Nullable error) API_AVAILABLE(ios(4.1));
CT_EXPORT bool CTFontManagerRegisterGraphicsFont(CGFontRef font, CFErrorRef _Nullable * _Nullable error) API_AVAILABLE(ios(4.1));
CT_EXPORT bool CTFontManagerUnregisterGraphicsFont(CGFontRef font, CFErrorRef _Nullable * _Nullable error) API_AVAILABLE(ios(4.1));

CT_EXPORT const CFStringRef kCTFontManagerErrorDomain API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTFontManagerErrorFontURLsKey API_AVAILABLE(ios(3.2));
/* Case names from Apple's CTFontManagerError documentation; the raw values
   follow .NET for iOS's MIT-licensed CoreText bindings (dotnet/macios,
   src/CoreText/CTEnums.cs). */
typedef CF_ENUM(CFIndex, CTFontManagerError) {
    kCTFontManagerErrorFileNotFound = 101,
    kCTFontManagerErrorInsufficientPermissions = 102,
    kCTFontManagerErrorUnrecognizedFormat = 103,
    kCTFontManagerErrorInvalidFontData = 104,
    kCTFontManagerErrorAlreadyRegistered = 105,
    kCTFontManagerErrorExceededResourceLimit = 106,
    kCTFontManagerErrorAssetNotFound = 107,
    kCTFontManagerErrorNotRegistered = 201,
    kCTFontManagerErrorInUse = 202,
    kCTFontManagerErrorSystemRequired = 203,
    kCTFontManagerErrorRegistrationFailed = 301,
    kCTFontManagerErrorMissingEntitlement = 302,
    kCTFontManagerErrorInsufficientInfo = 303,
    kCTFontManagerErrorCancelledByUser = 304,
    kCTFontManagerErrorDuplicatedName = 305,
    kCTFontManagerErrorInvalidFilePath = 306,
    kCTFontManagerErrorUnsupportedScope = 307,
};
CF_ASSUME_NONNULL_END
#endif
