/* cerise: NSCalendar. */
#import <Foundation/NSObject.h>
#import <Foundation/NSRange.h>
#import <Foundation/NSDate.h>
#import <Foundation/NSNotification.h>
@class NSDateComponents, NSLocale, NSTimeZone, NSString, NSArray<ObjectType>;
NS_ASSUME_NONNULL_BEGIN
typedef NSString *NSCalendarIdentifier NS_TYPED_ENUM;
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierGregorian API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierBuddhist API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierChinese API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierHebrew API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierIslamic API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierJapanese API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierPersian API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierISO8601 API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierCoptic API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierEthiopicAmeteMihret API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierEthiopicAmeteAlem API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierIndian API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierIslamicCivil API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierIslamicTabular API_AVAILABLE(ios(8.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierIslamicUmmAlQura API_AVAILABLE(ios(8.0));
FOUNDATION_EXPORT NSCalendarIdentifier const NSCalendarIdentifierRepublicOfChina API_AVAILABLE(ios(4.0));
typedef NS_OPTIONS(NSUInteger, NSCalendarUnit) {
    NSCalendarUnitEra = 2,
    NSCalendarUnitYear = 4,
    NSCalendarUnitMonth = 8,
    NSCalendarUnitDay = 16,
    NSCalendarUnitHour = 32,
    NSCalendarUnitMinute = 64,
    NSCalendarUnitSecond = 0x80,
    NSCalendarUnitWeekday = 0x200,
    NSCalendarUnitWeekdayOrdinal = 0x400,
    NSCalendarUnitQuarter = 0x800,
    NSCalendarUnitWeekOfMonth = 0x1000,
    NSCalendarUnitWeekOfYear = 0x2000,
    NSCalendarUnitYearForWeekOfYear = 0x4000,
    NSCalendarUnitNanosecond = 0x8000,
    NSCalendarUnitCalendar = 0x100000,
    NSCalendarUnitTimeZone = 0x200000,
    // The pre-iOS 8 names, still accepted.
    NSEraCalendarUnit = NSCalendarUnitEra,
    NSYearCalendarUnit = NSCalendarUnitYear,
    NSMonthCalendarUnit = NSCalendarUnitMonth,
    NSDayCalendarUnit = NSCalendarUnitDay,
    NSHourCalendarUnit = NSCalendarUnitHour,
    NSMinuteCalendarUnit = NSCalendarUnitMinute,
    NSSecondCalendarUnit = NSCalendarUnitSecond,
    NSWeekCalendarUnit = 0x100,
    NSWeekdayCalendarUnit = NSCalendarUnitWeekday,
    NSWeekdayOrdinalCalendarUnit = NSCalendarUnitWeekdayOrdinal,
    NSQuarterCalendarUnit = NSCalendarUnitQuarter,
    NSWeekOfMonthCalendarUnit = NSCalendarUnitWeekOfMonth,
    NSWeekOfYearCalendarUnit = NSCalendarUnitWeekOfYear,
    NSYearForWeekOfYearCalendarUnit = NSCalendarUnitYearForWeekOfYear,
    NSCalendarCalendarUnit = NSCalendarUnitCalendar,
    NSTimeZoneCalendarUnit = NSCalendarUnitTimeZone,
};
// The pre-iOS 8 calendar identifiers.
FOUNDATION_EXPORT NSString * const NSGregorianCalendar;
FOUNDATION_EXPORT NSString * const NSBuddhistCalendar;
FOUNDATION_EXPORT NSString * const NSChineseCalendar;
FOUNDATION_EXPORT NSString * const NSHebrewCalendar;
FOUNDATION_EXPORT NSString * const NSIslamicCalendar;
FOUNDATION_EXPORT NSString * const NSIslamicCivilCalendar;
FOUNDATION_EXPORT NSString * const NSJapaneseCalendar;
FOUNDATION_EXPORT NSString * const NSPersianCalendar API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSString * const NSISO8601Calendar API_AVAILABLE(ios(4.0));
typedef NS_OPTIONS(NSUInteger, NSCalendarOptions) {
    NSCalendarWrapComponents = 1,
    NSCalendarMatchStrictly = 2,
    NSCalendarSearchBackwards = 4,
    NSCalendarMatchPreviousTimePreservingSmallerUnits = 0x100,
    NSCalendarMatchNextTimePreservingSmallerUnits = 0x200,
    NSCalendarMatchNextTime = 0x400,
    NSCalendarMatchFirst = 0x1000,
    NSCalendarMatchLast = 0x2000,
};
@interface NSCalendar : NSObject <NSCopying, NSSecureCoding>
@property (class, readonly, copy) NSCalendar *currentCalendar;
@property (class, readonly, strong) NSCalendar *autoupdatingCurrentCalendar;
+ (nullable NSCalendar *)calendarWithIdentifier:(NSCalendarIdentifier)calendarIdentifierConstant API_AVAILABLE(ios(8.0));
- (instancetype)init NS_UNAVAILABLE;
- (nullable id)initWithCalendarIdentifier:(NSCalendarIdentifier)ident NS_DESIGNATED_INITIALIZER;
@property (readonly, copy) NSCalendarIdentifier calendarIdentifier;
@property (nullable, copy) NSLocale *locale;
@property (copy) NSTimeZone *timeZone;
@property NSUInteger firstWeekday;
@property NSUInteger minimumDaysInFirstWeek;
- (NSRange)rangeOfUnit:(NSCalendarUnit)smaller inUnit:(NSCalendarUnit)larger forDate:(NSDate *)date;
- (nullable NSDate *)dateFromComponents:(NSDateComponents *)comps;
- (NSDateComponents *)components:(NSCalendarUnit)unitFlags fromDate:(NSDate *)date;
- (nullable NSDate *)dateByAddingComponents:(NSDateComponents *)comps toDate:(NSDate *)date options:(NSCalendarOptions)opts;
- (NSDateComponents *)components:(NSCalendarUnit)unitFlags fromDate:(NSDate *)startingDate toDate:(NSDate *)resultDate options:(NSCalendarOptions)opts;
- (NSInteger)component:(NSCalendarUnit)unit fromDate:(NSDate *)date API_AVAILABLE(ios(8.0));
- (nullable NSDate *)dateWithEra:(NSInteger)eraValue year:(NSInteger)yearValue month:(NSInteger)monthValue day:(NSInteger)dayValue hour:(NSInteger)hourValue minute:(NSInteger)minuteValue second:(NSInteger)secondValue nanosecond:(NSInteger)nanosecondValue API_AVAILABLE(ios(8.0));
- (NSDate *)startOfDayForDate:(NSDate *)date API_AVAILABLE(ios(8.0));
- (NSDateComponents *)componentsInTimeZone:(NSTimeZone *)timezone fromDate:(NSDate *)date API_AVAILABLE(ios(8.0));
- (NSComparisonResult)compareDate:(NSDate *)date1 toDate:(NSDate *)date2 toUnitGranularity:(NSCalendarUnit)unit API_AVAILABLE(ios(8.0));
- (BOOL)isDate:(NSDate *)date1 equalToDate:(NSDate *)date2 toUnitGranularity:(NSCalendarUnit)unit API_AVAILABLE(ios(8.0));
- (BOOL)isDate:(NSDate *)date1 inSameDayAsDate:(NSDate *)date2 API_AVAILABLE(ios(8.0));
- (BOOL)isDateInToday:(NSDate *)date API_AVAILABLE(ios(8.0));
- (BOOL)isDateInYesterday:(NSDate *)date API_AVAILABLE(ios(8.0));
- (BOOL)isDateInTomorrow:(NSDate *)date API_AVAILABLE(ios(8.0));
- (BOOL)isDateInWeekend:(NSDate *)date API_AVAILABLE(ios(8.0));
- (nullable NSDate *)dateByAddingUnit:(NSCalendarUnit)unit value:(NSInteger)value toDate:(NSDate *)date options:(NSCalendarOptions)options API_AVAILABLE(ios(8.0));
- (nullable NSDate *)dateBySettingHour:(NSInteger)h minute:(NSInteger)m second:(NSInteger)s ofDate:(NSDate *)date options:(NSCalendarOptions)opts API_AVAILABLE(ios(8.0));
@property (readonly, copy) NSArray<NSString *> *eraSymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *longEraSymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *monthSymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *shortMonthSymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *veryShortMonthSymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *standaloneMonthSymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *shortStandaloneMonthSymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *veryShortStandaloneMonthSymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *weekdaySymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *shortWeekdaySymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *veryShortWeekdaySymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *standaloneWeekdaySymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *shortStandaloneWeekdaySymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *veryShortStandaloneWeekdaySymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *quarterSymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *shortQuarterSymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *standaloneQuarterSymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSArray<NSString *> *shortStandaloneQuarterSymbols API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSString *AMSymbol API_AVAILABLE(ios(5.0));
@property (readonly, copy) NSString *PMSymbol API_AVAILABLE(ios(5.0));
- (NSRange)minimumRangeOfUnit:(NSCalendarUnit)unit;
- (NSRange)maximumRangeOfUnit:(NSCalendarUnit)unit;
- (NSUInteger)ordinalityOfUnit:(NSCalendarUnit)smaller inUnit:(NSCalendarUnit)larger forDate:(NSDate *)date;
- (BOOL)rangeOfUnit:(NSCalendarUnit)unit startDate:(NSDate * _Nullable * _Nullable)datep interval:(nullable NSTimeInterval *)tip forDate:(NSDate *)date;
- (nullable NSDate *)dateWithEra:(NSInteger)eraValue yearForWeekOfYear:(NSInteger)yearValue weekOfYear:(NSInteger)weekValue weekday:(NSInteger)weekdayValue hour:(NSInteger)hourValue minute:(NSInteger)minuteValue second:(NSInteger)secondValue nanosecond:(NSInteger)nanosecondValue API_AVAILABLE(ios(8.0));
- (void)getEra:(nullable NSInteger *)eraValuePointer year:(nullable NSInteger *)yearValuePointer month:(nullable NSInteger *)monthValuePointer day:(nullable NSInteger *)dayValuePointer fromDate:(NSDate *)date API_AVAILABLE(ios(8.0));
- (void)getEra:(nullable NSInteger *)eraValuePointer yearForWeekOfYear:(nullable NSInteger *)yearValuePointer weekOfYear:(nullable NSInteger *)weekValuePointer weekday:(nullable NSInteger *)weekdayValuePointer fromDate:(NSDate *)date API_AVAILABLE(ios(8.0));
- (void)getHour:(nullable NSInteger *)hourValuePointer minute:(nullable NSInteger *)minuteValuePointer second:(nullable NSInteger *)secondValuePointer nanosecond:(nullable NSInteger *)nanosecondValuePointer fromDate:(NSDate *)date API_AVAILABLE(ios(8.0));
- (NSDateComponents *)components:(NSCalendarUnit)unitFlags fromDateComponents:(NSDateComponents *)startingDateComp toDateComponents:(NSDateComponents *)resultDateComp options:(NSCalendarOptions)options API_AVAILABLE(ios(8.0));
- (BOOL)rangeOfWeekendStartDate:(NSDate * _Nullable * _Nullable)datep interval:(nullable NSTimeInterval *)tip containingDate:(NSDate *)date API_AVAILABLE(ios(8.0));
- (BOOL)nextWeekendStartDate:(NSDate * _Nullable * _Nullable)datep interval:(nullable NSTimeInterval *)tip options:(NSCalendarOptions)options afterDate:(NSDate *)date API_AVAILABLE(ios(8.0));
- (void)enumerateDatesStartingAfterDate:(NSDate *)start matchingComponents:(NSDateComponents *)comps options:(NSCalendarOptions)opts usingBlock:(void (NS_NOESCAPE ^)(NSDate * _Nullable date, BOOL exactMatch, BOOL *stop))block API_AVAILABLE(ios(8.0));
- (nullable NSDate *)nextDateAfterDate:(NSDate *)date matchingComponents:(NSDateComponents *)comps options:(NSCalendarOptions)options API_AVAILABLE(ios(8.0));
- (nullable NSDate *)nextDateAfterDate:(NSDate *)date matchingUnit:(NSCalendarUnit)unit value:(NSInteger)value options:(NSCalendarOptions)options API_AVAILABLE(ios(8.0));
- (nullable NSDate *)nextDateAfterDate:(NSDate *)date matchingHour:(NSInteger)hourValue minute:(NSInteger)minuteValue second:(NSInteger)secondValue options:(NSCalendarOptions)options API_AVAILABLE(ios(8.0));
- (nullable NSDate *)dateBySettingUnit:(NSCalendarUnit)unit value:(NSInteger)v ofDate:(NSDate *)date options:(NSCalendarOptions)opts API_AVAILABLE(ios(8.0));
- (BOOL)date:(NSDate *)date matchesComponents:(NSDateComponents *)components API_AVAILABLE(ios(8.0));
@end
FOUNDATION_EXPORT NSNotificationName const NSCalendarDayChangedNotification API_AVAILABLE(ios(8.0));
NS_ENUM(NSInteger) {
    NSDateComponentUndefined = NSIntegerMax,
};
@interface NSDateComponents : NSObject <NSCopying, NSSecureCoding>
@property (nullable, copy) NSCalendar *calendar API_AVAILABLE(ios(4.0));
@property (nullable, copy) NSTimeZone *timeZone API_AVAILABLE(ios(4.0));
@property NSInteger era;
@property NSInteger year;
@property NSInteger month;
@property NSInteger day;
@property NSInteger hour;
@property NSInteger minute;
@property NSInteger second;
@property NSInteger nanosecond API_AVAILABLE(ios(5.0));
@property NSInteger weekday;
@property NSInteger weekdayOrdinal;
@property NSInteger quarter API_AVAILABLE(ios(4.0));
@property NSInteger weekOfMonth API_AVAILABLE(ios(5.0));
@property NSInteger weekOfYear API_AVAILABLE(ios(5.0));
@property NSInteger yearForWeekOfYear API_AVAILABLE(ios(5.0));
@property (getter=isLeapMonth) BOOL leapMonth API_AVAILABLE(ios(6.0));
@property (nullable, readonly, copy) NSDate *date API_AVAILABLE(ios(4.0));
- (void)setValue:(NSInteger)value forComponent:(NSCalendarUnit)unit API_AVAILABLE(ios(8.0));
- (NSInteger)valueForComponent:(NSCalendarUnit)unit API_AVAILABLE(ios(8.0));
@property (getter=isValidDate, readonly) BOOL validDate API_AVAILABLE(ios(8.0));
- (BOOL)isValidDateInCalendar:(NSCalendar *)calendar API_AVAILABLE(ios(8.0));
@end
NS_ASSUME_NONNULL_END
