/* cerise: MXCallStackTree, the backtraces of a diagnostic, readable as JSON. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
@interface MXCallStackTree : NSObject <NSSecureCoding>
- (NSData *)JSONRepresentation;
@end
NS_ASSUME_NONNULL_END
