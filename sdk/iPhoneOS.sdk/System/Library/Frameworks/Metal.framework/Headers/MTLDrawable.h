/* cerise: MTLDrawable, a displayable resource. From Apple's Metal
   documentation. */
#import <Metal/MTLDefines.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MTLDrawable;
typedef void (^MTLDrawablePresentedHandler)(id<MTLDrawable>);
API_AVAILABLE(ios(8.0))
@protocol MTLDrawable <NSObject>
- (void)present;
- (void)presentAtTime:(CFTimeInterval)presentationTime;
- (void)presentAfterMinimumDuration:(CFTimeInterval)duration API_AVAILABLE(ios(10.3));
- (void)addPresentedHandler:(MTLDrawablePresentedHandler)block API_AVAILABLE(ios(10.3));
@property (nonatomic, readonly) CFTimeInterval presentedTime API_AVAILABLE(ios(10.3));
@property (nonatomic, readonly) NSUInteger drawableID API_AVAILABLE(ios(10.3));
@end
NS_ASSUME_NONNULL_END
