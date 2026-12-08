/* cerise: UIImage. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <CoreImage/CoreImage.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIColor.h>
#import <UIKit/UIGeometry.h>
#import <UIKit/UIFont.h>
@class UIGraphicsImageRendererFormat;
@class UITraitCollection, UIImageAsset, UIImageConfiguration, UIImageSymbolConfiguration;
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, UIImageOrientation) {
    UIImageOrientationUp = 0,
    UIImageOrientationDown = 1,
    UIImageOrientationLeft = 2,
    UIImageOrientationRight = 3,
    UIImageOrientationUpMirrored = 4,
    UIImageOrientationDownMirrored = 5,
    UIImageOrientationLeftMirrored = 6,
    UIImageOrientationRightMirrored = 7,
};
typedef NS_ENUM(NSInteger, UIImageResizingMode) {
    UIImageResizingModeTile = 0,
    UIImageResizingModeStretch = 1,
};
typedef NS_ENUM(NSInteger, UIImageRenderingMode) {
    UIImageRenderingModeAutomatic = 0,
    UIImageRenderingModeAlwaysOriginal = 1,
    UIImageRenderingModeAlwaysTemplate = 2,
};
typedef NS_ENUM(NSInteger, UIImageSymbolScale) {
    UIImageSymbolScaleDefault = -1,
    UIImageSymbolScaleUnspecified = 0,
    UIImageSymbolScaleSmall = 1,
    UIImageSymbolScaleMedium = 2,
    UIImageSymbolScaleLarge = 3,
};
typedef NS_ENUM(NSInteger, UIImageSymbolWeight) {
    UIImageSymbolWeightUnspecified = 0,
    UIImageSymbolWeightUltraLight = 1,
    UIImageSymbolWeightThin = 2,
    UIImageSymbolWeightLight = 3,
    UIImageSymbolWeightRegular = 4,
    UIImageSymbolWeightMedium = 5,
    UIImageSymbolWeightSemibold = 6,
    UIImageSymbolWeightBold = 7,
    UIImageSymbolWeightHeavy = 8,
    UIImageSymbolWeightBlack = 9,
};
typedef NS_ENUM(NSInteger, UIImageDynamicRange) {
    UIImageDynamicRangeUnspecified = -1,
    UIImageDynamicRangeStandard = 0,
    UIImageDynamicRangeConstrainedHigh = 1,
    UIImageDynamicRangeHigh = 2,
};
UIKIT_EXTERN NS_SWIFT_SENDABLE
@interface UIImage : NSObject <NSSecureCoding>
+ (nullable UIImage *)imageNamed:(NSString *)name;
+ (nullable UIImage *)imageNamed:(NSString *)name inBundle:(nullable NSBundle *)bundle compatibleWithTraitCollection:(nullable UITraitCollection *)traitCollection API_AVAILABLE(ios(8.0));
+ (nullable UIImage *)imageNamed:(NSString *)name inBundle:(nullable NSBundle *)bundle withConfiguration:(nullable UIImageConfiguration *)configuration API_AVAILABLE(ios(13.0));
+ (nullable UIImage *)systemImageNamed:(NSString *)name NS_SWIFT_NAME(init(systemName:)) API_AVAILABLE(ios(13.0));
+ (nullable UIImage *)systemImageNamed:(NSString *)name withConfiguration:(nullable UIImageConfiguration *)configuration NS_SWIFT_NAME(init(systemName:withConfiguration:)) API_AVAILABLE(ios(13.0));
+ (nullable UIImage *)imageWithContentsOfFile:(NSString *)path;
+ (nullable UIImage *)imageWithData:(NSData *)data;
+ (nullable UIImage *)imageWithData:(NSData *)data scale:(CGFloat)scale API_AVAILABLE(ios(6.0));
+ (UIImage *)imageWithCGImage:(CGImageRef)cgImage;
+ (UIImage *)imageWithCGImage:(CGImageRef)cgImage scale:(CGFloat)scale orientation:(UIImageOrientation)orientation API_AVAILABLE(ios(4.0));
- (nullable instancetype)initWithContentsOfFile:(NSString *)path;
- (nullable instancetype)initWithData:(NSData *)data;
- (nullable instancetype)initWithData:(NSData *)data scale:(CGFloat)scale API_AVAILABLE(ios(6.0));
- (instancetype)initWithCGImage:(CGImageRef)cgImage;
- (instancetype)initWithCGImage:(CGImageRef)cgImage scale:(CGFloat)scale orientation:(UIImageOrientation)orientation API_AVAILABLE(ios(4.0));
+ (UIImage *)imageWithCIImage:(CIImage *)ciImage API_AVAILABLE(ios(5.0));
+ (UIImage *)imageWithCIImage:(CIImage *)ciImage scale:(CGFloat)scale orientation:(UIImageOrientation)orientation API_AVAILABLE(ios(6.0));
- (instancetype)initWithCIImage:(CIImage *)ciImage API_AVAILABLE(ios(5.0));
- (instancetype)initWithCIImage:(CIImage *)ciImage scale:(CGFloat)scale orientation:(UIImageOrientation)orientation API_AVAILABLE(ios(6.0));
@property (nonatomic, readonly) CGSize size;
@property (nullable, nonatomic, readonly) CGImageRef CGImage;
- (nullable CGImageRef)CGImage NS_RETURNS_INNER_POINTER CF_RETURNS_NOT_RETAINED;
/* The Core Image image behind this image; nil unless it was made from one. */
@property (nullable, nonatomic, readonly) CIImage *CIImage API_AVAILABLE(ios(5.0));
@property (nonatomic, readonly) UIImageOrientation imageOrientation;
@property (nonatomic, readonly) CGFloat scale API_AVAILABLE(ios(4.0));
@property (nonatomic, readonly, getter=isSymbolImage) BOOL symbolImage API_AVAILABLE(ios(13.0));
@property (nonatomic, readonly) BOOL isHighDynamicRange API_AVAILABLE(ios(17.0));
@property (nonatomic, readonly) UIGraphicsImageRendererFormat *imageRendererFormat API_AVAILABLE(ios(10.0));
+ (nullable UIImage *)animatedImageNamed:(NSString *)name duration:(NSTimeInterval)duration API_AVAILABLE(ios(5.0));
+ (nullable UIImage *)animatedImageWithImages:(NSArray<UIImage *> *)images duration:(NSTimeInterval)duration API_AVAILABLE(ios(5.0));
@property (nullable, nonatomic, readonly) NSArray<UIImage *> *images API_AVAILABLE(ios(5.0));
@property (nonatomic, readonly) NSTimeInterval duration API_AVAILABLE(ios(5.0));
- (void)drawAtPoint:(CGPoint)point;
- (void)drawAtPoint:(CGPoint)point blendMode:(CGBlendMode)blendMode alpha:(CGFloat)alpha;
- (void)drawInRect:(CGRect)rect;
- (void)drawInRect:(CGRect)rect blendMode:(CGBlendMode)blendMode alpha:(CGFloat)alpha;
- (void)drawAsPatternInRect:(CGRect)rect;
- (UIImage *)resizableImageWithCapInsets:(UIEdgeInsets)capInsets API_AVAILABLE(ios(5.0));
- (UIImage *)resizableImageWithCapInsets:(UIEdgeInsets)capInsets resizingMode:(UIImageResizingMode)resizingMode API_AVAILABLE(ios(6.0));
@property (nonatomic, readonly) UIEdgeInsets capInsets API_AVAILABLE(ios(5.0));
@property (nonatomic, readonly) UIImageResizingMode resizingMode API_AVAILABLE(ios(6.0));
- (UIImage *)imageWithAlignmentRectInsets:(UIEdgeInsets)alignmentInsets API_AVAILABLE(ios(6.0));
@property (nonatomic, readonly) UIEdgeInsets alignmentRectInsets API_AVAILABLE(ios(6.0));
- (UIImage *)imageWithRenderingMode:(UIImageRenderingMode)renderingMode API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly) UIImageRenderingMode renderingMode API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly) UITraitCollection *traitCollection API_AVAILABLE(ios(8.0));
@property (nullable, nonatomic, readonly) UIImageAsset *imageAsset API_AVAILABLE(ios(8.0));
@property (nonatomic, readonly) BOOL flipsForRightToLeftLayoutDirection API_AVAILABLE(ios(9.0));
- (UIImage *)imageFlippedForRightToLeftLayoutDirection API_AVAILABLE(ios(9.0));
- (UIImage *)imageWithHorizontallyFlippedOrientation API_AVAILABLE(ios(10.0));
@property (nonatomic, readonly) CGFloat baselineOffsetFromBottom API_AVAILABLE(ios(13.0));
@property (nonatomic, readonly) BOOL hasBaseline API_AVAILABLE(ios(13.0));
- (UIImage *)imageWithBaselineOffsetFromBottom:(CGFloat)baselineOffset API_AVAILABLE(ios(13.0));
- (UIImage *)imageWithoutBaseline API_AVAILABLE(ios(13.0));
@property (nullable, nonatomic, copy, readonly) __kindof UIImageConfiguration *configuration API_AVAILABLE(ios(13.0));
- (UIImage *)imageWithConfiguration:(UIImageConfiguration *)configuration API_AVAILABLE(ios(13.0));
@property (nullable, nonatomic, copy, readonly) UIImageSymbolConfiguration *symbolConfiguration API_AVAILABLE(ios(13.0));
- (nullable UIImage *)imageByApplyingSymbolConfiguration:(UIImageSymbolConfiguration *)configuration API_AVAILABLE(ios(13.0));
- (UIImage *)imageWithTintColor:(UIColor *)color API_AVAILABLE(ios(13.0));
- (UIImage *)imageWithTintColor:(UIColor *)color renderingMode:(UIImageRenderingMode)renderingMode API_AVAILABLE(ios(13.0));
- (nullable UIImage *)imageByPreparingThumbnailOfSize:(CGSize)size API_AVAILABLE(ios(15.0));
- (void)prepareThumbnailOfSize:(CGSize)size completionHandler:(void (^)(UIImage * _Nullable))completionHandler API_AVAILABLE(ios(15.0));
- (nullable UIImage *)imageByPreparingForDisplay API_AVAILABLE(ios(15.0));
- (void)prepareForDisplayWithCompletionHandler:(void (^)(UIImage * _Nullable))completionHandler API_AVAILABLE(ios(15.0));
@property (class, readonly, strong) UIImage *actionsImage API_AVAILABLE(ios(13.0));
@property (class, readonly, strong) UIImage *addImage API_AVAILABLE(ios(13.0));
@property (class, readonly, strong) UIImage *removeImage API_AVAILABLE(ios(13.0));
@property (class, readonly, strong) UIImage *checkmarkImage API_AVAILABLE(ios(13.0));
@property (class, readonly, strong) UIImage *strokedCheckmarkImage API_AVAILABLE(ios(13.0));
@end
@interface UIImage (NSItemProvider) <NSItemProviderReading, NSItemProviderWriting>
@end
UIKIT_EXTERN NSData * _Nullable UIImagePNGRepresentation(UIImage *image);
UIKIT_EXTERN NSData * _Nullable UIImageJPEGRepresentation(UIImage *image, CGFloat compressionQuality);
UIKIT_EXTERN NSData * _Nullable UIImageHEICRepresentation(UIImage *image) API_AVAILABLE(ios(17.0));
UIKIT_EXTERN NS_SWIFT_SENDABLE
@interface UIImageConfiguration : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, nullable, readonly) UITraitCollection *traitCollection;
- (instancetype)configurationWithTraitCollection:(nullable UITraitCollection *)traitCollection;
- (instancetype)configurationByApplyingConfiguration:(nullable UIImageConfiguration *)otherConfiguration;
+ (instancetype)new NS_UNAVAILABLE;
- (instancetype)init NS_UNAVAILABLE;
@end
UIKIT_EXTERN NS_SWIFT_SENDABLE
@interface UIImageSymbolConfiguration : UIImageConfiguration
@property (class, nonatomic, readonly) UIImageSymbolConfiguration *unspecifiedConfiguration;
+ (instancetype)configurationWithTextStyle:(UIFontTextStyle)textStyle;
+ (instancetype)configurationWithTextStyle:(UIFontTextStyle)textStyle scale:(UIImageSymbolScale)scale;
+ (instancetype)configurationWithPointSize:(CGFloat)pointSize;
+ (instancetype)configurationWithPointSize:(CGFloat)pointSize weight:(UIImageSymbolWeight)weight;
+ (instancetype)configurationWithPointSize:(CGFloat)pointSize weight:(UIImageSymbolWeight)weight scale:(UIImageSymbolScale)scale;
+ (instancetype)configurationWithWeight:(UIImageSymbolWeight)weight;
+ (instancetype)configurationWithScale:(UIImageSymbolScale)scale;
+ (instancetype)configurationWithFont:(UIFont *)font;
+ (instancetype)configurationWithFont:(UIFont *)font scale:(UIImageSymbolScale)scale;
+ (instancetype)configurationWithHierarchicalColor:(UIColor *)hierarchicalColor;
+ (instancetype)configurationWithPaletteColors:(NSArray<UIColor *> *)paletteColors;
+ (instancetype)configurationPreferringMulticolor NS_SWIFT_NAME(preferringMulticolor());
+ (instancetype)configurationPreferringMonochrome NS_SWIFT_NAME(preferringMonochrome());
- (instancetype)configurationWithoutTextStyle;
- (instancetype)configurationWithoutScale;
- (instancetype)configurationWithoutWeight;
- (instancetype)configurationWithoutPointSizeAndWeight;
- (BOOL)isEqualToConfiguration:(nullable UIImageSymbolConfiguration *)otherConfiguration;
@end
/* Core Image images from UIKit images (Apple's CIImage documentation). */
@interface CIImage (UIKitAdditions)
- (nullable instancetype)initWithImage:(UIImage *)image API_AVAILABLE(ios(5.0));
- (nullable instancetype)initWithImage:(UIImage *)image options:(nullable NSDictionary<CIImageOption, id> *)options API_AVAILABLE(ios(5.0));
@end
NS_ASSUME_NONNULL_END
