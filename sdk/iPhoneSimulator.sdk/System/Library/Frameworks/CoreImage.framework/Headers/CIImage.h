/* cerise: CIImage, a recipe for an image that a CIContext renders. */
#import <CoreImage/CoreImageDefines.h>
#import <CoreImage/CIColor.h>
// As in Apple's CoreImage, CIImage brings ImageIO in (CGImageSource and
// the image property keys).
#import <ImageIO/ImageIO.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *CIImageOption NS_TYPED_ENUM;
CORE_IMAGE_EXPORT CIImageOption const kCIImageColorSpace;
CORE_IMAGE_EXPORT CIImageOption const kCIImageApplyOrientationProperty API_AVAILABLE(ios(11.0));
@protocol MTLTexture;
CORE_IMAGE_EXPORT API_AVAILABLE(ios(5.0))
@interface CIImage : NSObject <NSSecureCoding, NSCopying>
+ (CIImage *)imageWithCGImage:(CGImageRef)image;
+ (CIImage *)imageWithCGImage:(CGImageRef)image options:(nullable NSDictionary<CIImageOption, id> *)options;
+ (nullable CIImage *)imageWithData:(NSData *)data;
+ (nullable CIImage *)imageWithContentsOfURL:(NSURL *)url;
+ (CIImage *)imageWithColor:(CIColor *)color;
+ (CIImage *)emptyImage;
- (instancetype)initWithCGImage:(CGImageRef)image;
- (instancetype)initWithCGImage:(CGImageRef)image options:(nullable NSDictionary<CIImageOption, id> *)options;
- (nullable instancetype)initWithData:(NSData *)data;
- (nullable instancetype)initWithContentsOfURL:(NSURL *)url;
- (instancetype)initWithColor:(CIColor *)color;
+ (nullable CIImage *)imageWithMTLTexture:(id<MTLTexture>)texture options:(nullable NSDictionary<CIImageOption, id> *)options API_AVAILABLE(ios(9.0));
- (nullable instancetype)initWithMTLTexture:(id<MTLTexture>)texture options:(nullable NSDictionary<CIImageOption, id> *)options API_AVAILABLE(ios(9.0));
- (CIImage *)imageBySettingAlphaOneInExtent:(CGRect)extent NS_SWIFT_NAME(settingAlphaOne(in:)) API_AVAILABLE(ios(10.0));
- (CIImage *)imageByApplyingTransform:(CGAffineTransform)matrix NS_SWIFT_NAME(transformed(by:));
- (CIImage *)imageByApplyingOrientation:(int)orientation NS_SWIFT_NAME(oriented(forExifOrientation:)) API_AVAILABLE(ios(8.0));
- (CIImage *)imageByCroppingToRect:(CGRect)rect NS_SWIFT_NAME(cropped(to:));
- (CIImage *)imageByClampingToExtent NS_SWIFT_NAME(clampedToExtent()) API_AVAILABLE(ios(8.0));
- (CIImage *)imageByCompositingOverImage:(CIImage *)dest NS_SWIFT_NAME(composited(over:)) API_AVAILABLE(ios(8.0));
- (CIImage *)imageByApplyingFilter:(NSString *)filterName withInputParameters:(nullable NSDictionary<NSString *, id> *)params NS_SWIFT_NAME(applyingFilter(_:parameters:)) API_AVAILABLE(ios(8.0));
- (CIImage *)imageByApplyingFilter:(NSString *)filterName NS_SWIFT_NAME(applyingFilter(_:)) API_AVAILABLE(ios(11.0));
@property (nonatomic, readonly) CGRect extent;
@property (nonatomic, readonly, nullable) CGImageRef CGImage API_AVAILABLE(ios(10.0));
@property (nonatomic, readonly, nullable) NSURL *url API_AVAILABLE(ios(9.0));
@property (nonatomic, readonly, nullable) CGColorSpaceRef colorSpace CF_RETURNS_NOT_RETAINED API_AVAILABLE(ios(9.0));
@property (nonatomic, readonly) NSDictionary<NSString *, id> *properties API_AVAILABLE(ios(5.0));
@end
NS_ASSUME_NONNULL_END
