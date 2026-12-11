/* cerise: CAMetalLayer, a layer whose contents are Metal drawables. A
   subset. Written from Apple's CAMetalLayer documentation. */
#import <QuartzCore/CALayer.h>
#import <Metal/Metal.h>
NS_ASSUME_NONNULL_BEGIN
@class CAMetalLayer;
@protocol CAMetalDrawable <MTLDrawable>
@property (readonly) id<MTLTexture> texture;
@property (readonly) CAMetalLayer *layer;
@end
CA_EXTERN API_AVAILABLE(ios(8.0))
@interface CAMetalLayer : CALayer
@property (nullable, retain) id<MTLDevice> device;
@property MTLPixelFormat pixelFormat;
@property BOOL framebufferOnly;
@property CGSize drawableSize;
- (nullable id<CAMetalDrawable>)nextDrawable;
@property NSUInteger maximumDrawableCount API_AVAILABLE(ios(11.2));
@property BOOL presentsWithTransaction;
@property (nullable) CGColorSpaceRef colorspace;
@property BOOL wantsExtendedDynamicRangeContent API_AVAILABLE(ios(16.0));
@property BOOL allowsNextDrawableTimeout API_AVAILABLE(ios(11.0));
@end
NS_ASSUME_NONNULL_END
