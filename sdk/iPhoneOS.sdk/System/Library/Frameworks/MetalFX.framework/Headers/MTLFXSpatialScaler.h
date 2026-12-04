/* cerise: MetalFX's spatial upscaler descriptor. */
#import <Metal/Metal.h>
NS_ASSUME_NONNULL_BEGIN
/* The settings of an upscaler that works from one frame at a time. */
MTL_EXPORT API_AVAILABLE(ios(16.0))
@interface MTLFXSpatialScalerDescriptor : NSObject <NSCopying>
@property (nonatomic) MTLPixelFormat colorTextureFormat;
@property (nonatomic) MTLPixelFormat outputTextureFormat;
@property (nonatomic) NSUInteger inputWidth;
@property (nonatomic) NSUInteger inputHeight;
@property (nonatomic) NSUInteger outputWidth;
@property (nonatomic) NSUInteger outputHeight;
/* Whether the device can run a spatial upscaler. */
+ (BOOL)supportsDevice:(id<MTLDevice>)device;
@end
NS_ASSUME_NONNULL_END
