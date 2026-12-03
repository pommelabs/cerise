/* cerise: CNPhoneNumber, an immutable phone number value. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(9.0))
@interface CNPhoneNumber : NSObject <NSCopying, NSSecureCoding>
+ (instancetype)phoneNumberWithStringValue:(NSString *)stringValue;
- (instancetype)initWithStringValue:(NSString *)string;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@property (nonatomic, readonly, copy) NSString *stringValue;
@end
NS_ASSUME_NONNULL_END
