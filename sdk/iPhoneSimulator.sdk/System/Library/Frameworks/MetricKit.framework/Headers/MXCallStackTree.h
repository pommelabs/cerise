/* cerise: MXCallStackTree, the backtraces of a diagnostic, readable as JSON. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(14.0))
@interface MXCallStackTree : NSObject <NSSecureCoding>
- (NSData *)JSONRepresentation;
@end
NS_ASSUME_NONNULL_END
