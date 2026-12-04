/* cerise: PHObject, the base class of Photos model objects. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN

API_AVAILABLE(ios(8))
@interface PHObject : NSObject <NSCopying>
@property (nonatomic, copy, readonly) NSString *localIdentifier;
@end

/// A read-only stand-in for an object that a change request creates.
API_AVAILABLE(ios(8))
@interface PHObjectPlaceholder : PHObject
@end

NS_ASSUME_NONNULL_END
