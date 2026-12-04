/* cerise: MetalFX's temporal upscaler descriptor. */
#import <Metal/Metal.h>
NS_ASSUME_NONNULL_BEGIN
/* The settings of an upscaler that also uses earlier frames, depth and
   motion vectors. */
MTL_EXPORT API_AVAILABLE(ios(16.0))
@interface MTLFXTemporalScalerDescriptor : NSObject <NSCopying>
@property (nonatomic) MTLPixelFormat colorTextureFormat;
@property (nonatomic) MTLPixelFormat depthTextureFormat;
@property (nonatomic) MTLPixelFormat motionTextureFormat;
@property (nonatomic) MTLPixelFormat outputTextureFormat;
@property (nonatomic) NSUInteger inputWidth;
@property (nonatomic) NSUInteger inputHeight;
@property (nonatomic) NSUInteger outputWidth;
@property (nonatomic) NSUInteger outputHeight;
@property (nonatomic, getter=isAutoExposureEnabled) BOOL autoExposureEnabled;
/* Whether the device can run a temporal upscaler. */
+ (BOOL)supportsDevice:(id<MTLDevice>)device;
@end
NS_ASSUME_NONNULL_END
