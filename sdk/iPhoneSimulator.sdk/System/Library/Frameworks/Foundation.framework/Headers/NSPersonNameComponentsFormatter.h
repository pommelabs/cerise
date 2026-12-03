/* cerise: NSPersonNameComponentsFormatter, which turns name components
   into a localized string and back. */
#import <Foundation/NSFormatter.h>
#import <Foundation/NSPersonNameComponents.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, NSPersonNameComponentsFormatterStyle) {
    NSPersonNameComponentsFormatterStyleDefault = 0,
    NSPersonNameComponentsFormatterStyleShort,
    NSPersonNameComponentsFormatterStyleMedium,
    NSPersonNameComponentsFormatterStyleLong,
    NSPersonNameComponentsFormatterStyleAbbreviated,
} API_AVAILABLE(macos(10.11), ios(9.0));
typedef NS_OPTIONS(NSUInteger, NSPersonNameComponentsFormatterOptions) {
    NSPersonNameComponentsFormatterPhonetic = (1UL << 1),
} API_AVAILABLE(macos(10.11), ios(9.0));
API_AVAILABLE(macos(10.11), ios(9.0))
@interface NSPersonNameComponentsFormatter : NSFormatter
@property NSPersonNameComponentsFormatterStyle style;
@property (getter=isPhonetic) BOOL phonetic;
@property (null_resettable, copy) NSLocale *locale API_AVAILABLE(macos(12.0), ios(15.0));
+ (NSString *)localizedStringFromPersonNameComponents:(NSPersonNameComponents *)components
                                                style:(NSPersonNameComponentsFormatterStyle)nameFormatStyle
                                              options:(NSPersonNameComponentsFormatterOptions)nameOptions;
- (NSString *)stringFromPersonNameComponents:(NSPersonNameComponents *)components;
- (NSAttributedString *)annotatedStringFromPersonNameComponents:(NSPersonNameComponents *)components;
- (nullable NSPersonNameComponents *)personNameComponentsFromString:(NSString *)string;
@end
NS_ASSUME_NONNULL_END
