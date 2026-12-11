/* cerise: GLKNamedEffect, the protocol GLKit effects adopt. Written from
   Apple's GLKit documentation. */
#import <Foundation/Foundation.h>
#import <GLKit/GLKitBase.h>
NS_ASSUME_NONNULL_BEGIN
GLK_API_AVAILABLE
@protocol GLKNamedEffect
@required
- (void)prepareToDraw;
@end
NS_ASSUME_NONNULL_END
