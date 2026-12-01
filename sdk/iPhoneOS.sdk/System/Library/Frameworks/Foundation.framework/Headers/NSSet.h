#import <Foundation/NSObject.h>
NS_ASSUME_NONNULL_BEGIN
@interface NSSet<__covariant ObjectType> : NSObject <NSCopying, NSMutableCopying, NSSecureCoding, NSFastEnumeration>
@property (readonly) NSUInteger count;
- (nullable ObjectType)member:(ObjectType)object;
- (BOOL)containsObject:(ObjectType)anObject;
@property (nullable, readonly) ObjectType anyObject;
+ (instancetype)set;
+ (instancetype)setWithObject:(ObjectType)object;
@end
@interface NSMutableSet<ObjectType> : NSSet<ObjectType>
- (void)addObject:(ObjectType)object;
- (void)removeObject:(ObjectType)object;
@end
NS_ASSUME_NONNULL_END
