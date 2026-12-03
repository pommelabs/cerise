/* cerise: CAScrollLayer. */
#import <QuartzCore/CALayer.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *CAScrollLayerScrollMode NS_TYPED_ENUM;
@interface CAScrollLayer : CALayer
- (void)scrollToPoint:(CGPoint)p;
- (void)scrollToRect:(CGRect)r;
@property (copy) CAScrollLayerScrollMode scrollMode;
@end
@interface CALayer (CALayerScrolling)
- (void)scrollPoint:(CGPoint)p;
- (void)scrollRectToVisible:(CGRect)r;
@property (readonly) CGRect visibleRect;
@end
CA_EXTERN CAScrollLayerScrollMode const kCAScrollNone NS_SWIFT_NAME(CAScrollLayerScrollMode.none);
CA_EXTERN CAScrollLayerScrollMode const kCAScrollVertically NS_SWIFT_NAME(CAScrollLayerScrollMode.vertically);
CA_EXTERN CAScrollLayerScrollMode const kCAScrollHorizontally NS_SWIFT_NAME(CAScrollLayerScrollMode.horizontally);
CA_EXTERN CAScrollLayerScrollMode const kCAScrollBoth NS_SWIFT_NAME(CAScrollLayerScrollMode.both);
NS_ASSUME_NONNULL_END
