/* cerise: NSTextCheckingResult. */
#import <Foundation/NSObject.h>
#import <Foundation/NSRange.h>
#import <Foundation/NSDate.h>
@class NSString, NSArray<ObjectType>, NSDictionary<KeyType, ObjectType>, NSDate, NSTimeZone, NSOrthography, NSURL, NSRegularExpression;
NS_ASSUME_NONNULL_BEGIN
typedef NS_OPTIONS(uint64_t, NSTextCheckingType) {
    NSTextCheckingTypeOrthography = 1,
    NSTextCheckingTypeSpelling = 2,
    NSTextCheckingTypeGrammar = 4,
    NSTextCheckingTypeDate = 8,
    NSTextCheckingTypeAddress = 16,
    NSTextCheckingTypeLink = 32,
    NSTextCheckingTypeQuote = 64,
    NSTextCheckingTypeDash = 0x80,
    NSTextCheckingTypeReplacement = 0x100,
    NSTextCheckingTypeCorrection = 0x200,
    NSTextCheckingTypeRegularExpression = 0x400,
    NSTextCheckingTypePhoneNumber = 0x800,
    NSTextCheckingTypeTransitInformation = 0x1000,
};
typedef uint64_t NSTextCheckingTypes;
typedef NSString *NSTextCheckingKey NS_TYPED_EXTENSIBLE_ENUM;
API_AVAILABLE(ios(4.0))
@interface NSTextCheckingResult : NSObject <NSCopying, NSSecureCoding>
@property (readonly) NSTextCheckingType resultType;
@property (readonly) NSRange range;
@property (nullable, readonly, copy) NSDate *date;
@property (nullable, readonly, copy) NSTimeZone *timeZone;
@property (readonly) NSTimeInterval duration;
@property (nullable, readonly, copy) NSDictionary<NSTextCheckingKey, NSString *> *components;
@property (nullable, readonly, copy) NSURL *URL;
@property (nullable, readonly, copy) NSString *replacementString;
@property (nullable, readonly, copy) NSString *phoneNumber;
@property (nullable, readonly, copy) NSDictionary<NSTextCheckingKey, NSString *> *addressComponents;
@property (nullable, readonly, copy) NSRegularExpression *regularExpression;
@property (readonly) NSUInteger numberOfRanges;
- (NSRange)rangeAtIndex:(NSUInteger)idx;
- (NSRange)rangeWithName:(NSString *)name API_AVAILABLE(ios(11.0));
- (NSTextCheckingResult *)resultByAdjustingRangesWithOffset:(NSInteger)offset API_AVAILABLE(ios(5.0));
@end
NS_ASSUME_NONNULL_END
