/* cerise: MTKView, a UIView backed by a CAMetalLayer that calls its
   delegate to draw each frame. Written from Apple's MTKView documentation. */
#import <MetalKit/MTKDefines.h>
#import <UIKit/UIKit.h>
#import <QuartzCore/CAMetalLayer.h>
#import <Metal/Metal.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MTKViewDelegate;
MTK_EXPORT API_AVAILABLE(ios(9.0))
@interface MTKView : UIView <NSCoding, CALayerDelegate>
- (instancetype)initWithFrame:(CGRect)frameRect device:(nullable id<MTLDevice>)device NS_DESIGNATED_INITIALIZER;
- (instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
@property (nonatomic, weak, nullable) id<MTKViewDelegate> delegate;
@property (nonatomic, retain, nullable) id<MTLDevice> device;
@property (nonatomic, readonly, nullable) id<CAMetalDrawable> currentDrawable;
@property (nonatomic) BOOL framebufferOnly;
@property (nonatomic) BOOL presentsWithTransaction API_AVAILABLE(ios(9.0));
@property (nonatomic) MTLPixelFormat colorPixelFormat;
@property (nonatomic) MTLPixelFormat depthStencilPixelFormat;
@property (nonatomic) MTLTextureUsage depthStencilAttachmentTextureUsage API_AVAILABLE(ios(16.0));
@property (nonatomic) MTLStorageMode depthStencilStorageMode API_AVAILABLE(ios(16.0));
@property (nonatomic) NSUInteger sampleCount;
@property (nonatomic) MTLClearColor clearColor;
@property (nonatomic) double clearDepth;
@property (nonatomic) uint32_t clearStencil;
@property (nonatomic, readonly, nullable) id<MTLTexture> depthStencilTexture;
@property (nonatomic, readonly, nullable) id<MTLTexture> multisampleColorTexture;
- (void)releaseDrawables;
@property (nonatomic, readonly, nullable) MTLRenderPassDescriptor *currentRenderPassDescriptor;
@property (nonatomic) NSInteger preferredFramesPerSecond;
@property (nonatomic) BOOL enableSetNeedsDisplay;
@property (nonatomic) BOOL autoResizeDrawable;
@property (nonatomic) CGSize drawableSize;
@property (nonatomic, readonly) CGSize preferredDrawableSize API_AVAILABLE(ios(13.0));
@property (nonatomic, readonly, nullable) id<MTLDevice> preferredDevice API_AVAILABLE(ios(13.0));
@property (nonatomic, getter=isPaused) BOOL paused;
- (void)draw;
@end
API_AVAILABLE(ios(9.0)) NS_SWIFT_UI_ACTOR
@protocol MTKViewDelegate <NSObject>
- (void)mtkView:(MTKView *)view drawableSizeWillChange:(CGSize)size;
- (void)drawInMTKView:(MTKView *)view;
@end
NS_ASSUME_NONNULL_END
