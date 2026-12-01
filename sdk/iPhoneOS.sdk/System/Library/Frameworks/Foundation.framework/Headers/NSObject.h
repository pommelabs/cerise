#import <objc/NSObject.h>
#import <Foundation/NSObjCRuntime.h>
@class NSZone;
@protocol NSCopying
- (id)copyWithZone:(struct _NSZone *)zone;
@end
@protocol NSMutableCopying
- (id)mutableCopyWithZone:(struct _NSZone *)zone;
@end
@protocol NSCoding
@end
@protocol NSSecureCoding <NSCoding>
@end
@protocol NSFastEnumeration
@end
