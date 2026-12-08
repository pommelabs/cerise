/* cerise: NSLocale. */
#import <Foundation/NSObject.h>
#import <Foundation/NSNotification.h>
@class NSArray<ObjectType>, NSString, NSCharacterSet;
NS_ASSUME_NONNULL_BEGIN
typedef NSString *NSLocaleKey NS_TYPED_ENUM;
typedef NS_ENUM(NSUInteger, NSLocaleLanguageDirection) {
    NSLocaleLanguageDirectionUnknown = 0,
    NSLocaleLanguageDirectionLeftToRight = 1,
    NSLocaleLanguageDirectionRightToLeft = 2,
    NSLocaleLanguageDirectionTopToBottom = 3,
    NSLocaleLanguageDirectionBottomToTop = 4,
};
@interface NSLocale : NSObject <NSCopying, NSSecureCoding>
- (nullable id)objectForKey:(NSLocaleKey)key;
- (nullable NSString *)displayNameForKey:(NSLocaleKey)key value:(id)value;
- (instancetype)initWithLocaleIdentifier:(NSString *)string NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
@end
@interface NSLocale (NSExtendedLocale)
@property (readonly, copy) NSString *localeIdentifier;
@property (nullable, readonly, copy) NSString *languageCode;
@property (nullable, readonly, copy) NSString *countryCode;
@property (nullable, readonly, copy) NSString *regionCode API_AVAILABLE(ios(17.0));
@property (nullable, readonly, copy) NSString *scriptCode;
@property (nullable, readonly, copy) NSString *variantCode;
@property (nullable, readonly, copy) NSString *currencySymbol;
@property (nullable, readonly, copy) NSString *currencyCode;
@property (readonly, copy) NSString *decimalSeparator;
@property (nullable, readonly, copy) NSString *groupingSeparator;
@property (readonly) BOOL usesMetricSystem;
@property (readonly, copy) NSString *calendarIdentifier;
- (NSString *)localizedStringForLocaleIdentifier:(NSString *)localeIdentifier;
- (nullable NSString *)localizedStringForLanguageCode:(NSString *)languageCode;
- (nullable NSString *)localizedStringForCountryCode:(NSString *)countryCode;
@end
@interface NSLocale (NSLocaleCreation)
@property (class, readonly, strong) NSLocale *autoupdatingCurrentLocale;
@property (class, readonly, copy) NSLocale *currentLocale;
@property (class, readonly, copy) NSLocale *systemLocale;
+ (instancetype)localeWithLocaleIdentifier:(NSString *)ident;
- (instancetype)init NS_UNAVAILABLE;
@end
@interface NSLocale (NSLocaleGeneralInfo)
@property (class, readonly, copy) NSArray<NSString *> *availableLocaleIdentifiers;
@property (class, readonly, copy) NSArray<NSString *> *ISOLanguageCodes;
@property (class, readonly, copy) NSArray<NSString *> *ISOCountryCodes;
@property (class, readonly, copy) NSArray<NSString *> *ISOCurrencyCodes;
@property (class, readonly, copy) NSArray<NSString *> *preferredLanguages;
+ (NSDictionary<NSString *, NSString *> *)componentsFromLocaleIdentifier:(NSString *)string;
+ (NSString *)localeIdentifierFromComponents:(NSDictionary<NSString *, NSString *> *)dict;
+ (NSString *)canonicalLocaleIdentifierFromString:(NSString *)string;
+ (NSString *)canonicalLanguageIdentifierFromString:(NSString *)string;
@property (class, readonly, copy) NSArray<NSString *> *commonISOCurrencyCodes;
+ (nullable NSString *)localeIdentifierFromWindowsLocaleCode:(uint32_t)lcid;
+ (uint32_t)windowsLocaleCodeFromLocaleIdentifier:(NSString *)localeIdentifier;
+ (NSLocaleLanguageDirection)characterDirectionForLanguage:(NSString *)isoLangCode;
+ (NSLocaleLanguageDirection)lineDirectionForLanguage:(NSString *)isoLangCode;
@end
FOUNDATION_EXPORT NSNotificationName const NSCurrentLocaleDidChangeNotification;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleIdentifier;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleLanguageCode;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleCountryCode;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleScriptCode;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleVariantCode;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleExemplarCharacterSet;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleCalendar;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleCollationIdentifier;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleUsesMetricSystem;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleMeasurementSystem;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleDecimalSeparator;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleGroupingSeparator;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleCurrencySymbol;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleCurrencyCode;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleCollatorIdentifier;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleQuotationBeginDelimiterKey;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleQuotationEndDelimiterKey;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleAlternateQuotationBeginDelimiterKey;
FOUNDATION_EXPORT NSLocaleKey const NSLocaleAlternateQuotationEndDelimiterKey;
NS_ASSUME_NONNULL_END
