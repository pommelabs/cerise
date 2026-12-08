/* cerise: CAEmitterLayer, from Apple's documentation. */
#import <QuartzCore/CALayer.h>
NS_ASSUME_NONNULL_BEGIN
@class CAEmitterCell;
typedef NSString *CAEmitterLayerEmitterShape NS_TYPED_ENUM;
typedef NSString *CAEmitterLayerEmitterMode NS_TYPED_ENUM;
typedef NSString *CAEmitterLayerRenderMode NS_TYPED_ENUM;
API_AVAILABLE(ios(5.0))
@interface CAEmitterLayer : CALayer
@property (nullable, copy) NSArray<CAEmitterCell *> *emitterCells;
@property float birthRate;
@property float lifetime;
@property CGPoint emitterPosition;
@property CGFloat emitterZPosition;
@property CGSize emitterSize;
@property CGFloat emitterDepth;
@property (copy) CAEmitterLayerEmitterShape emitterShape;
@property (copy) CAEmitterLayerEmitterMode emitterMode;
@property (copy) CAEmitterLayerRenderMode renderMode;
@property BOOL preservesDepth;
@property float velocity;
@property float scale;
@property float spin;
@property unsigned int seed;
@end
CA_EXTERN CAEmitterLayerEmitterShape const kCAEmitterLayerPoint NS_SWIFT_NAME(CAEmitterLayerEmitterShape.point) API_AVAILABLE(ios(5.0));
CA_EXTERN CAEmitterLayerEmitterShape const kCAEmitterLayerLine NS_SWIFT_NAME(CAEmitterLayerEmitterShape.line) API_AVAILABLE(ios(5.0));
CA_EXTERN CAEmitterLayerEmitterShape const kCAEmitterLayerRectangle NS_SWIFT_NAME(CAEmitterLayerEmitterShape.rectangle) API_AVAILABLE(ios(5.0));
CA_EXTERN CAEmitterLayerEmitterShape const kCAEmitterLayerCuboid NS_SWIFT_NAME(CAEmitterLayerEmitterShape.cuboid) API_AVAILABLE(ios(5.0));
CA_EXTERN CAEmitterLayerEmitterShape const kCAEmitterLayerCircle NS_SWIFT_NAME(CAEmitterLayerEmitterShape.circle) API_AVAILABLE(ios(5.0));
CA_EXTERN CAEmitterLayerEmitterShape const kCAEmitterLayerSphere NS_SWIFT_NAME(CAEmitterLayerEmitterShape.sphere) API_AVAILABLE(ios(5.0));
CA_EXTERN CAEmitterLayerEmitterMode const kCAEmitterLayerPoints NS_SWIFT_NAME(CAEmitterLayerEmitterMode.points) API_AVAILABLE(ios(5.0));
CA_EXTERN CAEmitterLayerEmitterMode const kCAEmitterLayerOutline NS_SWIFT_NAME(CAEmitterLayerEmitterMode.outline) API_AVAILABLE(ios(5.0));
CA_EXTERN CAEmitterLayerEmitterMode const kCAEmitterLayerSurface NS_SWIFT_NAME(CAEmitterLayerEmitterMode.surface) API_AVAILABLE(ios(5.0));
CA_EXTERN CAEmitterLayerEmitterMode const kCAEmitterLayerVolume NS_SWIFT_NAME(CAEmitterLayerEmitterMode.volume) API_AVAILABLE(ios(5.0));
CA_EXTERN CAEmitterLayerRenderMode const kCAEmitterLayerUnordered NS_SWIFT_NAME(CAEmitterLayerRenderMode.unordered) API_AVAILABLE(ios(5.0));
CA_EXTERN CAEmitterLayerRenderMode const kCAEmitterLayerOldestFirst NS_SWIFT_NAME(CAEmitterLayerRenderMode.oldestFirst) API_AVAILABLE(ios(5.0));
CA_EXTERN CAEmitterLayerRenderMode const kCAEmitterLayerOldestLast NS_SWIFT_NAME(CAEmitterLayerRenderMode.oldestLast) API_AVAILABLE(ios(5.0));
CA_EXTERN CAEmitterLayerRenderMode const kCAEmitterLayerBackToFront NS_SWIFT_NAME(CAEmitterLayerRenderMode.backToFront) API_AVAILABLE(ios(5.0));
CA_EXTERN CAEmitterLayerRenderMode const kCAEmitterLayerAdditive NS_SWIFT_NAME(CAEmitterLayerRenderMode.additive) API_AVAILABLE(ios(5.0));
NS_ASSUME_NONNULL_END
