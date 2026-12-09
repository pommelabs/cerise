/* cerise: CFLocale. A subset: the current and system locales, creating a
 * locale from an identifier, its values and display names, and the lists
 * of known identifiers, languages and countries. Names and signatures from
 * Apple's public CFLocale reference. */
#ifndef __COREFOUNDATION_CFLOCALE__
#define __COREFOUNDATION_CFLOCALE__
#include <CoreFoundation/CFBase.h>
#include <CoreFoundation/CFArray.h>
#include <CoreFoundation/CFDictionary.h>
#include <CoreFoundation/CFString.h>
#include <CoreFoundation/CFNotificationCenter.h>
CF_EXTERN_C_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef CFStringRef CFLocaleIdentifier;
typedef CFStringRef CFLocaleKey;
typedef const struct CF_BRIDGED_TYPE(NSLocale) __CFLocale *CFLocaleRef;
CF_EXPORT CFTypeID CFLocaleGetTypeID(void);
CF_EXPORT CFLocaleRef _Nullable CFLocaleGetSystem(void);
CF_EXPORT CFLocaleRef _Nullable CFLocaleCopyCurrent(void) CF_RETURNS_RETAINED;
CF_EXPORT CFArrayRef CFLocaleCopyAvailableLocaleIdentifiers(void) CF_RETURNS_RETAINED;
CF_EXPORT CFArrayRef CFLocaleCopyISOLanguageCodes(void) CF_RETURNS_RETAINED;
CF_EXPORT CFArrayRef CFLocaleCopyISOCountryCodes(void) CF_RETURNS_RETAINED;
CF_EXPORT CFArrayRef CFLocaleCopyISOCurrencyCodes(void) CF_RETURNS_RETAINED;
CF_EXPORT CFArrayRef CFLocaleCopyPreferredLanguages(void) CF_RETURNS_RETAINED;
CF_EXPORT CFLocaleIdentifier _Nullable CFLocaleCreateCanonicalLocaleIdentifierFromString(CFAllocatorRef _Nullable allocator, CFStringRef localeIdentifier) CF_RETURNS_RETAINED;
CF_EXPORT CFDictionaryRef _Nullable CFLocaleCreateComponentsFromLocaleIdentifier(CFAllocatorRef _Nullable allocator, CFLocaleIdentifier localeID) CF_RETURNS_RETAINED;
CF_EXPORT CFLocaleRef _Nullable CFLocaleCreate(CFAllocatorRef _Nullable allocator, CFLocaleIdentifier _Nullable localeIdentifier) CF_RETURNS_RETAINED;
CF_EXPORT CFLocaleRef _Nullable CFLocaleCreateCopy(CFAllocatorRef _Nullable allocator, CFLocaleRef _Nullable locale) CF_RETURNS_RETAINED;
CF_EXPORT CFLocaleIdentifier _Nullable CFLocaleGetIdentifier(CFLocaleRef _Nullable locale);
CF_EXPORT CFTypeRef _Nullable CFLocaleGetValue(CFLocaleRef _Nullable locale, CFLocaleKey key);
CF_EXPORT CFStringRef _Nullable CFLocaleCopyDisplayNameForPropertyValue(CFLocaleRef _Nullable displayLocale, CFLocaleKey key, CFStringRef value) CF_RETURNS_RETAINED;
CF_EXPORT const CFNotificationName kCFLocaleCurrentLocaleDidChangeNotification;
CF_EXPORT const CFLocaleKey kCFLocaleIdentifier;
CF_EXPORT const CFLocaleKey kCFLocaleLanguageCode;
CF_EXPORT const CFLocaleKey kCFLocaleCountryCode;
CF_EXPORT const CFLocaleKey kCFLocaleScriptCode;
CF_EXPORT const CFLocaleKey kCFLocaleVariantCode;
CF_EXPORT const CFLocaleKey kCFLocaleExemplarCharacterSet;
CF_EXPORT const CFLocaleKey kCFLocaleCalendarIdentifier;
CF_EXPORT const CFLocaleKey kCFLocaleCalendar;
CF_EXPORT const CFLocaleKey kCFLocaleCollationIdentifier;
CF_EXPORT const CFLocaleKey kCFLocaleUsesMetricSystem;
CF_EXPORT const CFLocaleKey kCFLocaleMeasurementSystem;
CF_EXPORT const CFLocaleKey kCFLocaleDecimalSeparator;
CF_EXPORT const CFLocaleKey kCFLocaleGroupingSeparator;
CF_EXPORT const CFLocaleKey kCFLocaleCurrencySymbol;
CF_EXPORT const CFLocaleKey kCFLocaleCurrencyCode;
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
CF_EXTERN_C_END
#endif
