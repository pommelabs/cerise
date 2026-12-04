/* cerise: NSRelativeDateTimeFormatter, from Apple's documentation. */
#import <Foundation/NSFormatter.h>
#import <Foundation/NSDate.h>
#import <Foundation/NSCalendar.h>
NS_ASSUME_NONNULL_BEGIN
@class NSLocale, NSDateComponents;

typedef NS_ENUM(NSInteger, NSRelativeDateTimeFormatterStyle) {
    NSRelativeDateTimeFormatterStyleNumeric = 0,
    NSRelativeDateTimeFormatterStyleNamed,
} API_AVAILABLE(ios(13.0));

typedef NS_ENUM(NSInteger, NSRelativeDateTimeFormatterUnitsStyle) {
    NSRelativeDateTimeFormatterUnitsStyleFull = 0,
    NSRelativeDateTimeFormatterUnitsStyleSpellOut,
    NSRelativeDateTimeFormatterUnitsStyleShort,
    NSRelativeDateTimeFormatterUnitsStyleAbbreviated,
} API_AVAILABLE(ios(13.0));

API_AVAILABLE(ios(13.0))
@interface NSRelativeDateTimeFormatter : NSFormatter
@property NSRelativeDateTimeFormatterStyle dateTimeStyle;
@property NSRelativeDateTimeFormatterUnitsStyle unitsStyle;
@property NSFormattingContext formattingContext;
@property (null_resettable, copy) NSCalendar *calendar;
@property (null_resettable, copy) NSLocale *locale;
- (NSString *)localizedStringFromDateComponents:(NSDateComponents *)dateComponents;
- (NSString *)localizedStringFromTimeInterval:(NSTimeInterval)timeInterval;
- (NSString *)localizedStringForDate:(NSDate *)date relativeToDate:(NSDate *)referenceDate;
- (nullable NSString *)stringForObjectValue:(nullable id)obj;
@end
NS_ASSUME_NONNULL_END
