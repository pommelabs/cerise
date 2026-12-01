/* cerise: NSISO8601DateFormatter. */
#import <Foundation/NSFormatter.h>
@class NSString, NSDate, NSTimeZone;
NS_ASSUME_NONNULL_BEGIN
typedef NS_OPTIONS(NSUInteger, NSISO8601DateFormatOptions) {
    NSISO8601DateFormatWithYear = 1,
    NSISO8601DateFormatWithMonth = 2,
    NSISO8601DateFormatWithWeekOfYear = 4,
    NSISO8601DateFormatWithDay = 16,
    NSISO8601DateFormatWithTime = 32,
    NSISO8601DateFormatWithTimeZone = 64,
    NSISO8601DateFormatWithSpaceBetweenDateAndTime = 0x80,
    NSISO8601DateFormatWithDashSeparatorInDate = 0x100,
    NSISO8601DateFormatWithColonSeparatorInTime = 0x200,
    NSISO8601DateFormatWithColonSeparatorInTimeZone = 0x400,
    NSISO8601DateFormatWithFractionalSeconds = 0x800,
    NSISO8601DateFormatWithFullDate = 275,
    NSISO8601DateFormatWithFullTime = 1632,
    NSISO8601DateFormatWithInternetDateTime = 1907,
};
@interface NSISO8601DateFormatter : NSFormatter <NSSecureCoding>
@property (null_resettable, copy) NSTimeZone *timeZone;
@property NSISO8601DateFormatOptions formatOptions;
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (NSString *)stringFromDate:(NSDate *)date;
- (nullable NSDate *)dateFromString:(NSString *)string;
+ (NSString *)stringFromDate:(NSDate *)date timeZone:(NSTimeZone *)timeZone formatOptions:(NSISO8601DateFormatOptions)formatOptions;
@end
NS_ASSUME_NONNULL_END
