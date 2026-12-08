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
CA_EXTERN CAEmitterLayerEmitterShape const kCAEmitterLayerPoint NS_SWIFT_NAME(CAEmitterLayerEmitterShape.point);
CA_EXTERN CAEmitterLayerEmitterShape const kCAEmitterLayerLine NS_SWIFT_NAME(CAEmitterLayerEmitterShape.line);
CA_EXTERN CAEmitterLayerEmitterShape const kCAEmitterLayerRectangle NS_SWIFT_NAME(CAEmitterLayerEmitterShape.rectangle);
CA_EXTERN CAEmitterLayerEmitterShape const kCAEmitterLayerCuboid NS_SWIFT_NAME(CAEmitterLayerEmitterShape.cuboid);
CA_EXTERN CAEmitterLayerEmitterShape const kCAEmitterLayerCircle NS_SWIFT_NAME(CAEmitterLayerEmitterShape.circle);
CA_EXTERN CAEmitterLayerEmitterShape const kCAEmitterLayerSphere NS_SWIFT_NAME(CAEmitterLayerEmitterShape.sphere);
CA_EXTERN CAEmitterLayerEmitterMode const kCAEmitterLayerPoints NS_SWIFT_NAME(CAEmitterLayerEmitterMode.points);
CA_EXTERN CAEmitterLayerEmitterMode const kCAEmitterLayerOutline NS_SWIFT_NAME(CAEmitterLayerEmitterMode.outline);
CA_EXTERN CAEmitterLayerEmitterMode const kCAEmitterLayerSurface NS_SWIFT_NAME(CAEmitterLayerEmitterMode.surface);
CA_EXTERN CAEmitterLayerEmitterMode const kCAEmitterLayerVolume NS_SWIFT_NAME(CAEmitterLayerEmitterMode.volume);
CA_EXTERN CAEmitterLayerRenderMode const kCAEmitterLayerUnordered NS_SWIFT_NAME(CAEmitterLayerRenderMode.unordered);
CA_EXTERN CAEmitterLayerRenderMode const kCAEmitterLayerOldestFirst NS_SWIFT_NAME(CAEmitterLayerRenderMode.oldestFirst);
CA_EXTERN CAEmitterLayerRenderMode const kCAEmitterLayerOldestLast NS_SWIFT_NAME(CAEmitterLayerRenderMode.oldestLast);
CA_EXTERN CAEmitterLayerRenderMode const kCAEmitterLayerBackToFront NS_SWIFT_NAME(CAEmitterLayerRenderMode.backToFront);
CA_EXTERN CAEmitterLayerRenderMode const kCAEmitterLayerAdditive NS_SWIFT_NAME(CAEmitterLayerRenderMode.additive);
NS_ASSUME_NONNULL_END
