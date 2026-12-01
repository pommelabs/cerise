/* cerise: NSISO8601DateFormatter. */
#import <Foundation/NSFormatter.h>
@class NSString, NSDate, NSTimeZone;
NS_ASSUME_NONNULL_BEGIN
typedef NSUInteger NSISO8601DateFormatOptions; /* enumerators await measurement */
@interface NSISO8601DateFormatter : NSFormatter <NSSecureCoding>
@property (null_resettable, copy) NSTimeZone *timeZone;
@property NSISO8601DateFormatOptions formatOptions;
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (NSString *)stringFromDate:(NSDate *)date;
- (nullable NSDate *)dateFromString:(NSString *)string;
+ (NSString *)stringFromDate:(NSDate *)date timeZone:(NSTimeZone *)timeZone formatOptions:(NSISO8601DateFormatOptions)formatOptions;
@end
NS_ASSUME_NONNULL_END
