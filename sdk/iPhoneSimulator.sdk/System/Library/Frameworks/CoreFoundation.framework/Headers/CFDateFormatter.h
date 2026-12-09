/* cerise: CFDateFormatter. A subset: creating a formatter for a locale and
 * styles, its format, converting dates to strings and back, and its
 * properties. Names and signatures from Apple's public CFDateFormatter
 * reference. */
#ifndef __COREFOUNDATION_CFDATEFORMATTER__
#define __COREFOUNDATION_CFDATEFORMATTER__
#include <CoreFoundation/CFBase.h>
#include <CoreFoundation/CFDate.h>
#include <CoreFoundation/CFLocale.h>
CF_EXTERN_C_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef CFStringRef CFDateFormatterKey;
typedef struct __CFDateFormatter *CFDateFormatterRef;
typedef CF_ENUM(CFIndex, CFDateFormatterStyle) {
	kCFDateFormatterNoStyle = 0,
	kCFDateFormatterShortStyle = 1,
	kCFDateFormatterMediumStyle = 2,
	kCFDateFormatterLongStyle = 3,
	kCFDateFormatterFullStyle = 4,
};
CF_EXPORT CFTypeID CFDateFormatterGetTypeID(void);
CF_EXPORT CFDateFormatterRef _Nullable CFDateFormatterCreate(CFAllocatorRef _Nullable allocator, CFLocaleRef _Nullable locale, CFDateFormatterStyle dateStyle, CFDateFormatterStyle timeStyle) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef _Nullable CFDateFormatterCreateDateFormatFromTemplate(CFAllocatorRef _Nullable allocator, CFStringRef tmplate, CFOptionFlags options, CFLocaleRef _Nullable locale) CF_RETURNS_RETAINED API_AVAILABLE(ios(4.0));
CF_EXPORT CFLocaleRef CFDateFormatterGetLocale(CFDateFormatterRef formatter);
CF_EXPORT CFDateFormatterStyle CFDateFormatterGetDateStyle(CFDateFormatterRef formatter);
CF_EXPORT CFDateFormatterStyle CFDateFormatterGetTimeStyle(CFDateFormatterRef formatter);
CF_EXPORT CFStringRef CFDateFormatterGetFormat(CFDateFormatterRef formatter);
CF_EXPORT void CFDateFormatterSetFormat(CFDateFormatterRef formatter, CFStringRef formatString);
CF_EXPORT CFStringRef _Nullable CFDateFormatterCreateStringWithDate(CFAllocatorRef _Nullable allocator, CFDateFormatterRef formatter, CFDateRef date) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef _Nullable CFDateFormatterCreateStringWithAbsoluteTime(CFAllocatorRef _Nullable allocator, CFDateFormatterRef formatter, CFAbsoluteTime at) CF_RETURNS_RETAINED;
CF_EXPORT CFDateRef _Nullable CFDateFormatterCreateDateFromString(CFAllocatorRef _Nullable allocator, CFDateFormatterRef formatter, CFStringRef string, CFRange * _Nullable rangep) CF_RETURNS_RETAINED;
CF_EXPORT Boolean CFDateFormatterGetAbsoluteTimeFromString(CFDateFormatterRef formatter, CFStringRef string, CFRange * _Nullable rangep, CFAbsoluteTime * _Nullable atp);
CF_EXPORT void CFDateFormatterSetProperty(CFDateFormatterRef formatter, CFStringRef key, CFTypeRef _Nullable value);
CF_EXPORT CFTypeRef _Nullable CFDateFormatterCopyProperty(CFDateFormatterRef formatter, CFDateFormatterKey key) CF_RETURNS_RETAINED;
CF_EXPORT const CFDateFormatterKey kCFDateFormatterIsLenient;
CF_EXPORT const CFDateFormatterKey kCFDateFormatterTimeZone;
CF_EXPORT const CFDateFormatterKey kCFDateFormatterCalendarName;
CF_EXPORT const CFDateFormatterKey kCFDateFormatterDefaultFormat;
CF_EXPORT const CFDateFormatterKey kCFDateFormatterTwoDigitStartDate;
CF_EXPORT const CFDateFormatterKey kCFDateFormatterDefaultDate;
CF_EXPORT const CFDateFormatterKey kCFDateFormatterCalendar;
CF_EXPORT const CFDateFormatterKey kCFDateFormatterAMSymbol;
CF_EXPORT const CFDateFormatterKey kCFDateFormatterPMSymbol;
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
CF_EXTERN_C_END
#endif
