/* cerise: MTKTextureLoader, which makes Metal textures from image files,
   data and CGImages. Written from Apple's MTKTextureLoader documentation. */
#import <MetalKit/MTKDefines.h>
#import <Metal/Metal.h>
#import <CoreGraphics/CoreGraphics.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *MTKTextureLoaderError NS_STRING_ENUM NS_SWIFT_NAME(MTKTextureLoader.Error);
MTK_EXTERN MTKTextureLoaderError const MTKTextureLoaderErrorDomain API_AVAILABLE(ios(9.0));
MTK_EXTERN MTKTextureLoaderError const MTKTextureLoaderErrorKey API_AVAILABLE(ios(9.0));
typedef NSString *MTKTextureLoaderOption NS_STRING_ENUM NS_SWIFT_NAME(MTKTextureLoader.Option);
MTK_EXTERN MTKTextureLoaderOption const MTKTextureLoaderOptionAllocateMipmaps API_AVAILABLE(ios(9.0));
MTK_EXTERN MTKTextureLoaderOption const MTKTextureLoaderOptionGenerateMipmaps API_AVAILABLE(ios(10.0));
MTK_EXTERN MTKTextureLoaderOption const MTKTextureLoaderOptionSRGB API_AVAILABLE(ios(9.0));
MTK_EXTERN MTKTextureLoaderOption const MTKTextureLoaderOptionTextureUsage API_AVAILABLE(ios(9.0));
MTK_EXTERN MTKTextureLoaderOption const MTKTextureLoaderOptionTextureCPUCacheMode API_AVAILABLE(ios(9.0));
MTK_EXTERN MTKTextureLoaderOption const MTKTextureLoaderOptionTextureStorageMode API_AVAILABLE(ios(10.0));
MTK_EXTERN MTKTextureLoaderOption const MTKTextureLoaderOptionCubeLayout API_AVAILABLE(ios(10.0));
MTK_EXTERN MTKTextureLoaderOption const MTKTextureLoaderOptionOrigin API_AVAILABLE(ios(10.0));
MTK_EXTERN MTKTextureLoaderOption const MTKTextureLoaderOptionLoadAsArray API_AVAILABLE(ios(15.0));
typedef NSString *MTKTextureLoaderCubeLayout NS_STRING_ENUM NS_SWIFT_NAME(MTKTextureLoader.CubeLayout);
MTK_EXTERN MTKTextureLoaderCubeLayout const MTKTextureLoaderCubeLayoutVertical API_AVAILABLE(ios(10.0));
typedef NSString *MTKTextureLoaderOrigin NS_STRING_ENUM NS_SWIFT_NAME(MTKTextureLoader.Origin);
MTK_EXTERN MTKTextureLoaderOrigin const MTKTextureLoaderOriginTopLeft API_AVAILABLE(ios(10.0));
MTK_EXTERN MTKTextureLoaderOrigin const MTKTextureLoaderOriginBottomLeft API_AVAILABLE(ios(10.0));
MTK_EXTERN MTKTextureLoaderOrigin const MTKTextureLoaderOriginFlippedVertically API_AVAILABLE(ios(10.0));
typedef void (^MTKTextureLoaderCallback)(id<MTLTexture> __nullable texture, NSError * __nullable error);
typedef void (^MTKTextureLoaderArrayCallback)(NSArray<id<MTLTexture>> *textures, NSError * __nullable error);
MTK_EXPORT API_AVAILABLE(ios(9.0))
@interface MTKTextureLoader : NSObject
@property (nonatomic, readonly) id<MTLDevice> device;
- (instancetype)init NS_UNAVAILABLE;
- (instancetype)initWithDevice:(id<MTLDevice>)device;
- (void)newTextureWithContentsOfURL:(NSURL *)URL options:(nullable NSDictionary<MTKTextureLoaderOption, id> *)options completionHandler:(MTKTextureLoaderCallback)completionHandler NS_SWIFT_NAME(newTexture(URL:options:completionHandler:));
- (void)newTextureWithData:(NSData *)data options:(nullable NSDictionary<MTKTextureLoaderOption, id> *)options completionHandler:(MTKTextureLoaderCallback)completionHandler NS_SWIFT_NAME(newTexture(data:options:completionHandler:));
- (void)newTextureWithCGImage:(CGImageRef)cgImage options:(nullable NSDictionary<MTKTextureLoaderOption, id> *)options completionHandler:(MTKTextureLoaderCallback)completionHandler NS_SWIFT_NAME(newTexture(cgImage:options:completionHandler:));
- (nullable id<MTLTexture>)newTextureWithContentsOfURL:(NSURL *)URL options:(nullable NSDictionary<MTKTextureLoaderOption, id> *)options error:(NSError **)error NS_SWIFT_NAME(newTexture(URL:options:));
- (nullable id<MTLTexture>)newTextureWithData:(NSData *)data options:(nullable NSDictionary<MTKTextureLoaderOption, id> *)options error:(NSError **)error NS_SWIFT_NAME(newTexture(data:options:));
- (nullable id<MTLTexture>)newTextureWithCGImage:(CGImageRef)cgImage options:(nullable NSDictionary<MTKTextureLoaderOption, id> *)options error:(NSError **)error NS_SWIFT_NAME(newTexture(cgImage:options:));
- (nullable id<MTLTexture>)newTextureWithName:(NSString *)name scaleFactor:(CGFloat)scaleFactor bundle:(nullable NSBundle *)bundle options:(nullable NSDictionary<MTKTextureLoaderOption, id> *)options error:(NSError **)error NS_SWIFT_NAME(newTexture(name:scaleFactor:bundle:options:)) API_AVAILABLE(ios(10.0));
@end
NS_ASSUME_NONNULL_END
