/* cerise: CFString (core functions; encodings and compare flags come
   with the CoreFoundation ABI measurement). */
#ifndef __COREFOUNDATION_CFSTRING__
#define __COREFOUNDATION_CFSTRING__
#include <CoreFoundation/CFBase.h>
#include <CoreFoundation/CFArray.h>
#include <CoreFoundation/CFDictionary.h>
#include <stdarg.h>

CF_EXTERN_C_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
typedef UInt32 CFStringEncoding;
typedef CF_ENUM(CFStringEncoding, CFStringBuiltInEncodings) {
    kCFStringEncodingMacRoman = 0,
    kCFStringEncodingWindowsLatin1 = 1280,
    kCFStringEncodingISOLatin1 = 513,
    kCFStringEncodingNextStepLatin = 2817,
    kCFStringEncodingASCII = 1536,
    kCFStringEncodingUnicode = 0x100,
    kCFStringEncodingUTF8 = 0x8000100,
    kCFStringEncodingNonLossyASCII = 3071,
    kCFStringEncodingUTF16 = 0x100,
    kCFStringEncodingUTF16BE = 0x10000100,
    kCFStringEncodingUTF16LE = 0x14000100,
    kCFStringEncodingUTF32 = 0xc000100,
    kCFStringEncodingUTF32BE = 0x18000100,
    kCFStringEncodingUTF32LE = 0x1c000100,
};
#define kCFStringEncodingInvalidId 0xffffffffU
typedef CF_OPTIONS(CFOptionFlags, CFStringCompareFlags) {
    kCFCompareCaseInsensitive = 1,
    kCFCompareBackwards = 4,
    kCFCompareAnchored = 8,
    kCFCompareNonliteral = 16,
    kCFCompareLocalized = 32,
    kCFCompareNumerically = 64,
    kCFCompareDiacriticInsensitive = 0x80,
    kCFCompareWidthInsensitive = 0x100,
    kCFCompareForcedOrdering = 0x200,
};
typedef CF_ENUM(CFIndex, CFStringNormalizationForm) {
    kCFStringNormalizationFormD = 0,
    kCFStringNormalizationFormKD = 1,
    kCFStringNormalizationFormC = 2,
    kCFStringNormalizationFormKC = 3,
};
CF_EXPORT CFComparisonResult CFStringCompare(CFStringRef theString1, CFStringRef theString2, CFStringCompareFlags compareOptions);
CF_EXPORT CFComparisonResult CFStringCompareWithOptions(CFStringRef theString1, CFStringRef theString2, CFRange rangeToCompare, CFStringCompareFlags compareOptions);
CF_EXPORT Boolean CFStringFindWithOptions(CFStringRef theString, CFStringRef stringToFind, CFRange rangeToSearch, CFStringCompareFlags searchOptions, CFRange * _Nullable result);
CF_EXPORT CFRange CFStringFind(CFStringRef theString, CFStringRef stringToFind, CFStringCompareFlags compareOptions);
CF_EXPORT void CFStringNormalize(CFMutableStringRef theString, CFStringNormalizationForm theForm);
CF_EXPORT void CFStringLowercase(CFMutableStringRef theString, CFTypeRef _Nullable locale);
CF_EXPORT void CFStringUppercase(CFMutableStringRef theString, CFTypeRef _Nullable locale);
CF_EXPORT void CFStringTrimWhitespace(CFMutableStringRef theString);
CF_EXPORT unsigned long CFStringConvertEncodingToNSStringEncoding(CFStringEncoding encoding);
CF_EXPORT CFStringEncoding CFStringConvertNSStringEncodingToEncoding(unsigned long encoding);
CF_EXPORT CFStringEncoding CFStringConvertIANACharSetNameToEncoding(CFStringRef _Null_unspecified theString);
CF_EXPORT CFStringRef _Nullable CFStringConvertEncodingToIANACharSetName(CFStringEncoding encoding);
CF_EXPORT UInt32 CFStringConvertEncodingToWindowsCodepage(CFStringEncoding encoding);
CF_EXPORT CFStringEncoding CFStringConvertWindowsCodepageToEncoding(UInt32 codepage);

#ifdef __CONSTANT_CFSTRINGS__
#define CFSTR(cStr) ((CFStringRef)__builtin___CFStringMakeConstantString("" cStr ""))
#else
#define CFSTR(cStr) __CFStringMakeConstantString("" cStr "")
#endif
CF_EXPORT CFStringRef __CFStringMakeConstantString(const char *cStr) __attribute__((format_arg(1)));

CF_EXPORT CFTypeID CFStringGetTypeID(void);
CF_EXPORT CFStringRef _Nullable CFStringCreateWithCString(CFAllocatorRef _Nullable alloc, const char *cStr, CFStringEncoding encoding) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef _Nullable CFStringCreateWithBytes(CFAllocatorRef _Nullable alloc, const UInt8 *bytes, CFIndex numBytes, CFStringEncoding encoding, Boolean isExternalRepresentation) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef CFStringCreateWithCharacters(CFAllocatorRef _Nullable alloc, const UniChar *chars, CFIndex numChars) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef _Nullable CFStringCreateWithCStringNoCopy(CFAllocatorRef _Nullable alloc, const char *cStr, CFStringEncoding encoding, CFAllocatorRef _Nullable contentsDeallocator) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef _Nullable CFStringCreateWithBytesNoCopy(CFAllocatorRef _Nullable alloc, const UInt8 *bytes, CFIndex numBytes, CFStringEncoding encoding, Boolean isExternalRepresentation, CFAllocatorRef _Nullable contentsDeallocator) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef CFStringCreateWithSubstring(CFAllocatorRef _Nullable alloc, CFStringRef str, CFRange range) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef CFStringCreateCopy(CFAllocatorRef _Nullable alloc, CFStringRef theString) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef CFStringCreateWithFormat(CFAllocatorRef _Nullable alloc, CFDictionaryRef _Nullable formatOptions, CFStringRef format, ...) CF_FORMAT_FUNCTION(3, 4) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef CFStringCreateWithFormatAndArguments(CFAllocatorRef _Nullable alloc, CFDictionaryRef _Nullable formatOptions, CFStringRef format, va_list arguments) CF_FORMAT_FUNCTION(3, 0) CF_RETURNS_RETAINED;
CF_EXPORT CFMutableStringRef CFStringCreateMutable(CFAllocatorRef _Nullable alloc, CFIndex maxLength) CF_RETURNS_RETAINED;
CF_EXPORT CFMutableStringRef CFStringCreateMutableCopy(CFAllocatorRef _Nullable alloc, CFIndex maxLength, CFStringRef theString) CF_RETURNS_RETAINED;
CF_EXPORT CFIndex CFStringGetLength(CFStringRef theString);
CF_EXPORT UniChar CFStringGetCharacterAtIndex(CFStringRef theString, CFIndex idx);
CF_EXPORT void CFStringGetCharacters(CFStringRef theString, CFRange range, UniChar *buffer);
CF_EXPORT Boolean CFStringGetCString(CFStringRef theString, char *buffer, CFIndex bufferSize, CFStringEncoding encoding);
CF_EXPORT const char * _Nullable CFStringGetCStringPtr(CFStringRef theString, CFStringEncoding encoding);
CF_EXPORT const UniChar * _Nullable CFStringGetCharactersPtr(CFStringRef theString);
CF_EXPORT CFIndex CFStringGetBytes(CFStringRef theString, CFRange range, CFStringEncoding encoding, UInt8 lossByte, Boolean isExternalRepresentation, UInt8 * _Nullable buffer, CFIndex maxBufLen, CFIndex * _Nullable usedBufLen);
CF_EXPORT CFIndex CFStringGetMaximumSizeForEncoding(CFIndex length, CFStringEncoding encoding);
CF_EXPORT CFStringEncoding CFStringGetSystemEncoding(void);
CF_EXPORT CFStringEncoding CFStringGetFastestEncoding(CFStringRef theString);
CF_EXPORT CFStringEncoding CFStringGetSmallestEncoding(CFStringRef theString);
CF_EXPORT Boolean CFStringHasPrefix(CFStringRef theString, CFStringRef prefix);
CF_EXPORT Boolean CFStringHasSuffix(CFStringRef theString, CFStringRef suffix);
CF_EXPORT CFArrayRef _Nullable CFStringCreateArrayBySeparatingStrings(CFAllocatorRef _Nullable alloc, CFStringRef theString, CFStringRef separatorString) CF_RETURNS_RETAINED;
CF_EXPORT CFStringRef CFStringCreateByCombiningStrings(CFAllocatorRef _Nullable alloc, CFArrayRef theArray, CFStringRef separatorString) CF_RETURNS_RETAINED;
CF_EXPORT SInt32 CFStringGetIntValue(CFStringRef str);
CF_EXPORT double CFStringGetDoubleValue(CFStringRef str);
CF_EXPORT void CFStringAppend(CFMutableStringRef theString, CFStringRef appendedString);
CF_EXPORT void CFStringInsert(CFMutableStringRef str, CFIndex idx, CFStringRef insertedStr);
CF_EXPORT void CFStringDelete(CFMutableStringRef theString, CFRange range);
CF_EXPORT void CFStringReplace(CFMutableStringRef theString, CFRange range, CFStringRef replacement);
CF_EXPORT void CFStringReplaceAll(CFMutableStringRef theString, CFStringRef replacement);
CF_EXPORT CFIndex CFStringFindAndReplace(CFMutableStringRef theString, CFStringRef stringToFind, CFStringRef replacementString, CFRange rangeToSearch, CFStringCompareFlags compareOptions);
CF_EXPORT void CFStringAppendCString(CFMutableStringRef theString, const char *cStr, CFStringEncoding encoding);
CF_EXPORT void CFStringAppendCharacters(CFMutableStringRef theString, const UniChar *chars, CFIndex numChars);
CF_EXPORT void CFStringAppendFormat(CFMutableStringRef theString, CFDictionaryRef _Nullable formatOptions, CFStringRef format, ...) CF_FORMAT_FUNCTION(3, 4);
CF_EXPORT void CFStringInsert(CFMutableStringRef str, CFIndex idx, CFStringRef insertedStr);
CF_EXPORT void CFStringDelete(CFMutableStringRef theString, CFRange range);
CF_EXPORT void CFStringReplace(CFMutableStringRef theString, CFRange range, CFStringRef replacement);
CF_EXPORT void CFStringReplaceAll(CFMutableStringRef theString, CFStringRef replacement);
CF_EXPORT void CFShow(CFTypeRef obj);
/* Applies an ICU transform (such as "Any-Latin; Latin-ASCII") or one of
   the kCFStringTransform names to the string, in place. */
CF_EXPORT const CFStringRef kCFStringTransformToLatin;
CF_EXPORT const CFStringRef kCFStringTransformStripCombiningMarks;
CF_EXPORT const CFStringRef kCFStringTransformStripDiacritics;
CF_EXPORT const CFStringRef kCFStringTransformToXMLHex;
CF_EXPORT Boolean CFStringTransform(CFMutableStringRef string, CFRange * _Nullable range, CFStringRef transform, Boolean reverse);
CF_EXPORT void CFShowStr(CFStringRef str);
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
CF_EXTERN_C_END
#endif
