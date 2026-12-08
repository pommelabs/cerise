/* cerise: CIFilter, an image-processing operation looked up by name,
   and the protocol every typed built-in filter conforms to. */
#import <CoreImage/CoreImageDefines.h>
#import <CoreImage/CIImage.h>
NS_ASSUME_NONNULL_BEGIN
CORE_IMAGE_EXPORT NSString * const kCIAttributeFilterName;
CORE_IMAGE_EXPORT NSString * const kCIAttributeFilterDisplayName;
/* Keys and values that describe a filter's inputs (its attributes). */
CORE_IMAGE_EXPORT NSString * const kCIAttributeClass;
CORE_IMAGE_EXPORT NSString * const kCIAttributeType;
CORE_IMAGE_EXPORT NSString * const kCIAttributeDisplayName;
CORE_IMAGE_EXPORT NSString * const kCIAttributeDefault;
CORE_IMAGE_EXPORT NSString * const kCIAttributeIdentity;
CORE_IMAGE_EXPORT NSString * const kCIAttributeMin;
CORE_IMAGE_EXPORT NSString * const kCIAttributeMax;
CORE_IMAGE_EXPORT NSString * const kCIAttributeTypeScalar;
CORE_IMAGE_EXPORT NSString * const kCIAttributeTypeImage API_AVAILABLE(ios(5.0));
CORE_IMAGE_EXPORT NSString * const kCIOutputImageKey API_AVAILABLE(ios(5.0));
CORE_IMAGE_EXPORT NSString * const kCIInputImageKey API_AVAILABLE(ios(5.0));
CORE_IMAGE_EXPORT NSString * const kCIInputBackgroundImageKey API_AVAILABLE(ios(5.0));
CORE_IMAGE_EXPORT NSString * const kCIInputRadiusKey API_AVAILABLE(ios(7.0));
CORE_IMAGE_EXPORT NSString * const kCIInputIntensityKey API_AVAILABLE(ios(7.0));
CORE_IMAGE_EXPORT NSString * const kCIInputScaleKey API_AVAILABLE(ios(7.0));
CORE_IMAGE_EXPORT NSString * const kCIInputAngleKey API_AVAILABLE(ios(7.0));
CORE_IMAGE_EXPORT NSString * const kCIInputCenterKey API_AVAILABLE(ios(7.0));
CORE_IMAGE_EXPORT NSString * const kCIInputColorKey API_AVAILABLE(ios(7.0));
CORE_IMAGE_EXPORT NSString * const kCIInputSaturationKey API_AVAILABLE(ios(7.0));
CORE_IMAGE_EXPORT NSString * const kCIInputBrightnessKey API_AVAILABLE(ios(7.0));
CORE_IMAGE_EXPORT NSString * const kCIInputContrastKey API_AVAILABLE(ios(7.0));
CORE_IMAGE_EXPORT NSString * const kCIInputTransformKey API_AVAILABLE(ios(7.0));
CORE_IMAGE_EXPORT NSString * const kCIInputExtentKey API_AVAILABLE(ios(7.0));
CORE_IMAGE_EXPORT NSString * const kCIInputEVKey API_AVAILABLE(ios(7.0));
CORE_IMAGE_EXPORT NSString * const kCIInputSharpnessKey API_AVAILABLE(ios(7.0));
CORE_IMAGE_EXPORT NSString * const kCIInputWidthKey API_AVAILABLE(ios(7.0));
CORE_IMAGE_EXPORT NSString * const kCIInputAmountKey API_AVAILABLE(ios(12.0));
CORE_IMAGE_EXPORT NSString * const kCICategoryBuiltIn;
CORE_IMAGE_EXPORT API_AVAILABLE(ios(5.0))
@interface CIFilter : NSObject <NSSecureCoding, NSCopying>
@property (readonly, nonatomic, nullable) CIImage *outputImage API_AVAILABLE(ios(5.0));
@property (nonatomic, copy) NSString *name;
@property (readonly, nonatomic) NSArray<NSString *> *inputKeys;
@property (readonly, nonatomic) NSArray<NSString *> *outputKeys;
@property (readonly, nonatomic) NSDictionary<NSString *, id> *attributes;
- (void)setDefaults;
+ (nullable CIFilter *)filterWithName:(NSString *)name;
+ (nullable CIFilter *)filterWithName:(NSString *)name withInputParameters:(nullable NSDictionary<NSString *, id> *)params NS_SWIFT_NAME(init(name:parameters:)) API_AVAILABLE(ios(8.0));
+ (NSArray<NSString *> *)filterNamesInCategory:(nullable NSString *)category;
+ (NSArray<NSString *> *)filterNamesInCategories:(nullable NSArray<NSString *> *)categories;
@end
NS_SWIFT_NAME(CIFilterProtocol)
@protocol CIFilter
@property (readonly, nonatomic, nullable) CIImage *outputImage;
@optional
+ (nullable NSDictionary<NSString *, id> *)customAttributes;
@end
NS_ASSUME_NONNULL_END
