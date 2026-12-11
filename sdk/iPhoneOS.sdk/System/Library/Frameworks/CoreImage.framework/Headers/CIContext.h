/* cerise: CIContext, which renders CIImage recipes into bitmaps. */
#import <CoreImage/CoreImageDefines.h>
#import <CoreImage/CIImage.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *CIContextOption NS_TYPED_ENUM;
CORE_IMAGE_EXPORT CIContextOption const kCIContextOutputColorSpace;
CORE_IMAGE_EXPORT CIContextOption const kCIContextWorkingColorSpace;
CORE_IMAGE_EXPORT CIContextOption const kCIContextUseSoftwareRenderer;
CORE_IMAGE_EXPORT CIContextOption const kCIContextCacheIntermediates API_AVAILABLE(ios(10.0));
@protocol MTLDevice, MTLCommandQueue;
CORE_IMAGE_EXPORT API_AVAILABLE(ios(5.0))
@interface CIContext : NSObject
+ (CIContext *)contextWithOptions:(nullable NSDictionary<CIContextOption, id> *)options;
+ (CIContext *)context API_AVAILABLE(ios(9.0));
+ (CIContext *)contextWithMTLDevice:(id<MTLDevice>)device API_AVAILABLE(ios(9.0));
+ (CIContext *)contextWithMTLDevice:(id<MTLDevice>)device options:(nullable NSDictionary<CIContextOption, id> *)options API_AVAILABLE(ios(9.0));
+ (CIContext *)contextWithMTLCommandQueue:(id<MTLCommandQueue>)commandQueue API_AVAILABLE(ios(13.0));
- (instancetype)initWithOptions:(nullable NSDictionary<CIContextOption, id> *)options API_AVAILABLE(ios(9.0));
- (instancetype)init;
@property (nullable, nonatomic, readonly) CGColorSpaceRef workingColorSpace API_AVAILABLE(ios(9.0));
- (nullable CGImageRef)createCGImage:(CIImage *)image fromRect:(CGRect)fromRect CF_RETURNS_RETAINED;
- (nullable CGImageRef)createCGImage:(CIImage *)image fromRect:(CGRect)fromRect format:(int)format colorSpace:(nullable CGColorSpaceRef)colorSpace CF_RETURNS_RETAINED;
- (void)clearCaches API_AVAILABLE(ios(10.0));
@end
NS_ASSUME_NONNULL_END
