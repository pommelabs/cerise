/* cerise: NSUUID. */
#import <Foundation/NSObject.h>
#include <uuid/uuid.h>
@class NSString;
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(6.0))
@interface NSUUID : NSObject <NSCopying, NSSecureCoding>
+ (instancetype)UUID;
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithUUIDString:(NSString *)string;
- (instancetype)initWithUUIDBytes:(const uuid_t _Nullable)bytes;
- (void)getUUIDBytes:(uuid_t _Nonnull)uuid;
- (NSComparisonResult)compare:(NSUUID *)otherUUID API_AVAILABLE(ios(15.0));
@property (readonly, copy) NSString *UUIDString;
@end
NS_ASSUME_NONNULL_END
