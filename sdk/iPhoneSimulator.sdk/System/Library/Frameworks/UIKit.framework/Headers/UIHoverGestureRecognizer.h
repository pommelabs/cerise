/* cerise: UIHoverGestureRecognizer. */
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIGestureRecognizer.h>
NS_ASSUME_NONNULL_BEGIN

UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.0))
@interface UIHoverGestureRecognizer : UIGestureRecognizer
@property (nonatomic, readonly) CGFloat zOffset API_AVAILABLE(ios(16.1));
@property (nonatomic, readonly) CGFloat altitudeAngle API_AVAILABLE(ios(16.4));
- (CGFloat)azimuthAngleInView:(nullable UIView *)view API_AVAILABLE(ios(16.4));
- (CGVector)azimuthUnitVectorInView:(nullable UIView *)view API_AVAILABLE(ios(16.4));
@property (nonatomic, readonly) CGFloat rollAngle API_AVAILABLE(ios(17.5));

@end
NS_ASSUME_NONNULL_END
