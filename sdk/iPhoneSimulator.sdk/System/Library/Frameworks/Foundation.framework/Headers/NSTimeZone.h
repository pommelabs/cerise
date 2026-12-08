/* cerise: NSTimeZone. */
#import <Foundation/NSObject.h>
#import <Foundation/NSDate.h>
#import <Foundation/NSNotification.h>
@class NSString, NSArray<ObjectType>, NSDictionary<KeyType, ObjectType>, NSData, NSLocale;
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, NSTimeZoneNameStyle) {
    NSTimeZoneNameStyleStandard = 0,
    NSTimeZoneNameStyleShortStandard = 1,
    NSTimeZoneNameStyleDaylightSaving = 2,
    NSTimeZoneNameStyleShortDaylightSaving = 3,
    NSTimeZoneNameStyleGeneric = 4,
    NSTimeZoneNameStyleShortGeneric = 5,
};
@interface NSTimeZone : NSObject <NSCopying, NSSecureCoding>
@property (readonly, copy) NSString *name;
@property (readonly, copy) NSData *data;
- (NSInteger)secondsFromGMTForDate:(NSDate *)aDate;
- (nullable NSString *)abbreviationForDate:(NSDate *)aDate;
- (BOOL)isDaylightSavingTimeForDate:(NSDate *)aDate;
- (NSTimeInterval)daylightSavingTimeOffsetForDate:(NSDate *)aDate;
- (nullable NSDate *)nextDaylightSavingTimeTransitionAfterDate:(NSDate *)aDate;
@property (nullable, readonly, copy) NSDate *nextDaylightSavingTimeTransition;
@end
@interface NSTimeZone (NSExtendedTimeZone)
@property (class, readonly, copy) NSTimeZone *systemTimeZone;
+ (void)resetSystemTimeZone;
@property (class, copy) NSTimeZone *defaultTimeZone;
@property (class, readonly, copy) NSTimeZone *localTimeZone;
@property (class, readonly, copy) NSArray<NSString *> *knownTimeZoneNames;
@property (class, readonly, copy) NSString *timeZoneDataVersion API_AVAILABLE(ios(4.0));
@property (class, copy) NSDictionary<NSString *, NSString *> *abbreviationDictionary API_AVAILABLE(ios(4.0));
@property (readonly) NSInteger secondsFromGMT;
@property (nullable, readonly, copy) NSString *abbreviation;
@property (readonly, getter=isDaylightSavingTime) BOOL daylightSavingTime;
@property (readonly) NSTimeInterval daylightSavingTimeOffset;
@property (readonly, copy) NSString *description;
- (BOOL)isEqualToTimeZone:(NSTimeZone *)aTimeZone;
- (nullable NSString *)localizedName:(NSTimeZoneNameStyle)style locale:(nullable NSLocale *)locale;
@end
@interface NSTimeZone (NSTimeZoneCreation)
+ (nullable instancetype)timeZoneWithName:(NSString *)tzName;
+ (nullable instancetype)timeZoneWithName:(NSString *)tzName data:(nullable NSData *)aData;
- (nullable instancetype)initWithName:(NSString *)tzName;
- (nullable instancetype)initWithName:(NSString *)tzName data:(nullable NSData *)aData;
+ (instancetype)timeZoneForSecondsFromGMT:(NSInteger)seconds;
+ (nullable instancetype)timeZoneWithAbbreviation:(NSString *)abbreviation;
@end
FOUNDATION_EXPORT NSNotificationName const NSSystemTimeZoneDidChangeNotification;
NS_ASSUME_NONNULL_END
