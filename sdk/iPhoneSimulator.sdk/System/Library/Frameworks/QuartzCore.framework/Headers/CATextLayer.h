/* cerise: CATextLayer. */
#import <QuartzCore/CALayer.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *CATextLayerTruncationMode NS_TYPED_ENUM;
typedef NSString *CATextLayerAlignmentMode NS_TYPED_ENUM;
@interface CATextLayer : CALayer
@property (nullable, copy) id string;
@property (nullable) CFTypeRef font;
@property CGFloat fontSize;
@property (nullable) CGColorRef foregroundColor;
@property (getter=isWrapped) BOOL wrapped;
@property (copy) CATextLayerTruncationMode truncationMode;
@property (copy) CATextLayerAlignmentMode alignmentMode;
@property BOOL allowsFontSubpixelQuantization;
@end
CA_EXTERN CATextLayerTruncationMode const kCATruncationNone NS_SWIFT_NAME(CATextLayerTruncationMode.none) API_AVAILABLE(ios(3.2));
CA_EXTERN CATextLayerTruncationMode const kCATruncationStart NS_SWIFT_NAME(CATextLayerTruncationMode.start) API_AVAILABLE(ios(3.2));
CA_EXTERN CATextLayerTruncationMode const kCATruncationEnd NS_SWIFT_NAME(CATextLayerTruncationMode.end) API_AVAILABLE(ios(3.2));
CA_EXTERN CATextLayerTruncationMode const kCATruncationMiddle NS_SWIFT_NAME(CATextLayerTruncationMode.middle) API_AVAILABLE(ios(3.2));
CA_EXTERN CATextLayerAlignmentMode const kCAAlignmentNatural NS_SWIFT_NAME(CATextLayerAlignmentMode.natural) API_AVAILABLE(ios(3.2));
CA_EXTERN CATextLayerAlignmentMode const kCAAlignmentLeft NS_SWIFT_NAME(CATextLayerAlignmentMode.left) API_AVAILABLE(ios(3.2));
CA_EXTERN CATextLayerAlignmentMode const kCAAlignmentRight NS_SWIFT_NAME(CATextLayerAlignmentMode.right) API_AVAILABLE(ios(3.2));
CA_EXTERN CATextLayerAlignmentMode const kCAAlignmentCenter NS_SWIFT_NAME(CATextLayerAlignmentMode.center) API_AVAILABLE(ios(3.2));
CA_EXTERN CATextLayerAlignmentMode const kCAAlignmentJustified NS_SWIFT_NAME(CATextLayerAlignmentMode.justified) API_AVAILABLE(ios(3.2));
NS_ASSUME_NONNULL_END
