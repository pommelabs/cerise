/* cerise: CNPostalAddress, an immutable postal address value, and its
   mutable counterpart. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(9.0))
@interface CNPostalAddress : NSObject <NSCopying, NSMutableCopying, NSSecureCoding>
@property (nonatomic, readonly, copy) NSString *street;
@property (nonatomic, readonly, copy) NSString *subLocality API_AVAILABLE(ios(10.3));
@property (nonatomic, readonly, copy) NSString *city;
@property (nonatomic, readonly, copy) NSString *subAdministrativeArea API_AVAILABLE(ios(10.3));
@property (nonatomic, readonly, copy) NSString *state;
@property (nonatomic, readonly, copy) NSString *postalCode;
@property (nonatomic, readonly, copy) NSString *country;
@property (nonatomic, readonly, copy) NSString *ISOCountryCode;
+ (NSString *)localizedStringForKey:(NSString *)key;
@end
API_AVAILABLE(ios(9.0))
@interface CNMutablePostalAddress : CNPostalAddress
@property (nonatomic, copy) NSString *street;
@property (nonatomic, copy) NSString *subLocality API_AVAILABLE(ios(10.3));
@property (nonatomic, copy) NSString *city;
@property (nonatomic, copy) NSString *subAdministrativeArea API_AVAILABLE(ios(10.3));
@property (nonatomic, copy) NSString *state;
@property (nonatomic, copy) NSString *postalCode;
@property (nonatomic, copy) NSString *country;
@property (nonatomic, copy) NSString *ISOCountryCode;
@end
NS_ASSUME_NONNULL_END
