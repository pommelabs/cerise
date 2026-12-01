/* cerise: CAGradientLayer. */
#import <QuartzCore/CALayer.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *CAGradientLayerType NS_TYPED_ENUM;
@interface CAGradientLayer : CALayer
@property (nullable, copy) NSArray *colors;
@property (nullable, copy) NSArray<NSNumber *> *locations;
@property CGPoint startPoint;
@property CGPoint endPoint;
@property (copy) CAGradientLayerType type;
@end
CA_EXTERN CAGradientLayerType const kCAGradientLayerAxial;
CA_EXTERN CAGradientLayerType const kCAGradientLayerRadial;
CA_EXTERN CAGradientLayerType const kCAGradientLayerConic;
NS_ASSUME_NONNULL_END
