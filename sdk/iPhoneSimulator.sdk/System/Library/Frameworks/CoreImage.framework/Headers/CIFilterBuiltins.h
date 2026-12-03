/* cerise: typed interfaces to a subset of Core Image's built-in filters.
   Each protocol lists a filter's inputs as properties, and the CIFilter
   (Builtins) category returns a filter that conforms to it. */
#import <CoreImage/CIFilter.h>
#import <CoreImage/CIColor.h>
#import <CoreImage/CIVector.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(13.0))
@protocol CIQRCodeGenerator <CIFilter>
@property (nonatomic, retain) NSData *message;
@property (nonatomic, retain) NSString *correctionLevel;
@end
API_AVAILABLE(ios(13.0))
@protocol CIColorInvert <CIFilter>
@property (nonatomic, retain, nullable) CIImage *inputImage;
@end
API_AVAILABLE(ios(13.0))
@protocol CIMaskToAlpha <CIFilter>
@property (nonatomic, retain, nullable) CIImage *inputImage;
@end
API_AVAILABLE(ios(13.0))
@protocol CIGaussianBlur <CIFilter>
@property (nonatomic, retain, nullable) CIImage *inputImage;
@property (nonatomic) float radius;
@end
API_AVAILABLE(ios(13.0))
@protocol CIColorControls <CIFilter>
@property (nonatomic, retain, nullable) CIImage *inputImage;
@property (nonatomic) float saturation;
@property (nonatomic) float brightness;
@property (nonatomic) float contrast;
@end
API_AVAILABLE(ios(13.0))
@protocol CISepiaTone <CIFilter>
@property (nonatomic, retain, nullable) CIImage *inputImage;
@property (nonatomic) float intensity;
@end
API_AVAILABLE(ios(13.0))
@protocol CIAffineClamp <CIFilter>
@property (nonatomic, retain, nullable) CIImage *inputImage;
@property (nonatomic) CGAffineTransform transform;
@end
API_AVAILABLE(ios(13.0))
@protocol CIConstantColorGenerator <CIFilter>
@property (nonatomic, retain) CIColor *color;
@end
API_AVAILABLE(ios(13.0))
@protocol CISourceOverCompositing <CIFilter>
@property (nonatomic, retain, nullable) CIImage *inputImage;
@property (nonatomic, retain, nullable) CIImage *backgroundImage;
@end
@interface CIFilter (Builtins)
+ (CIFilter<CIQRCodeGenerator> *)QRCodeGenerator API_AVAILABLE(ios(13.0));
+ (CIFilter<CIColorInvert> *)colorInvertFilter NS_SWIFT_NAME(colorInvert()) API_AVAILABLE(ios(13.0));
+ (CIFilter<CIMaskToAlpha> *)maskToAlphaFilter NS_SWIFT_NAME(maskToAlpha()) API_AVAILABLE(ios(13.0));
+ (CIFilter<CIGaussianBlur> *)gaussianBlurFilter NS_SWIFT_NAME(gaussianBlur()) API_AVAILABLE(ios(13.0));
+ (CIFilter<CIColorControls> *)colorControlsFilter NS_SWIFT_NAME(colorControls()) API_AVAILABLE(ios(13.0));
+ (CIFilter<CISepiaTone> *)sepiaToneFilter NS_SWIFT_NAME(sepiaTone()) API_AVAILABLE(ios(13.0));
+ (CIFilter<CIAffineClamp> *)affineClampFilter NS_SWIFT_NAME(affineClamp()) API_AVAILABLE(ios(13.0));
+ (CIFilter<CIConstantColorGenerator> *)constantColorGeneratorFilter NS_SWIFT_NAME(constantColorGenerator()) API_AVAILABLE(ios(13.0));
+ (CIFilter<CISourceOverCompositing> *)sourceOverCompositingFilter NS_SWIFT_NAME(sourceOverCompositing()) API_AVAILABLE(ios(13.0));
@end
NS_ASSUME_NONNULL_END
