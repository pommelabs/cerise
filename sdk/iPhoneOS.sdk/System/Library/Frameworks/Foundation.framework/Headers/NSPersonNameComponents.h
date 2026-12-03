/* cerise: NSPersonNameComponents, the parts of a person's name. */
#import <Foundation/NSObject.h>
#import <Foundation/NSString.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(macos(10.11), ios(9.0))
@interface NSPersonNameComponents : NSObject <NSCopying, NSSecureCoding>
@property (copy, nullable) NSString *namePrefix;
@property (copy, nullable) NSString *givenName;
@property (copy, nullable) NSString *middleName;
@property (copy, nullable) NSString *familyName;
@property (copy, nullable) NSString *nameSuffix;
@property (copy, nullable) NSString *nickname;
@property (copy, nullable) NSPersonNameComponents *phoneticRepresentation;
@end
NS_ASSUME_NONNULL_END
