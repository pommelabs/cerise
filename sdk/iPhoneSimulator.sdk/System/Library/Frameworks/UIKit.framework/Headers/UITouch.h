/* cerise: UITouch. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class UIWindow, UIView, UIGestureRecognizer;
typedef NS_ENUM(NSInteger, UITouchPhase) {
    UITouchPhaseBegan = 0,
    UITouchPhaseMoved = 1,
    UITouchPhaseStationary = 2,
    UITouchPhaseEnded = 3,
    UITouchPhaseCancelled = 4,
    UITouchPhaseRegionEntered = 5,
    UITouchPhaseRegionMoved = 6,
    UITouchPhaseRegionExited = 7,
};
typedef NS_ENUM(NSInteger, UITouchType) {
    UITouchTypeDirect = 0,
    UITouchTypeIndirect = 1,
    UITouchTypePencil = 2,
    UITouchTypeStylus = 2,
    UITouchTypeIndirectPointer = 3,
};
typedef NS_OPTIONS(NSInteger, UITouchProperties) {
    UITouchPropertyForce = 1,
    UITouchPropertyAzimuth = 2,
    UITouchPropertyAltitude = 4,
    UITouchPropertyLocation = 8,
    UITouchPropertyRoll = 16,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UITouch : NSObject
@property (nonatomic, readonly) NSTimeInterval timestamp;
@property (nonatomic, readonly) UITouchPhase phase;
@property (nonatomic, readonly) NSUInteger tapCount;
@property (nonatomic, readonly) UITouchType type;
@property (nonatomic, readonly) CGFloat majorRadius;
@property (nonatomic, readonly) CGFloat majorRadiusTolerance;
@property (nullable, nonatomic, readonly, strong) UIWindow *window;
@property (nullable, nonatomic, readonly, strong) UIView *view;
@property (nullable, nonatomic, readonly, copy) NSArray<UIGestureRecognizer *> *gestureRecognizers;
- (CGPoint)locationInView:(nullable UIView *)view;
- (CGPoint)previousLocationInView:(nullable UIView *)view;
- (CGPoint)preciseLocationInView:(nullable UIView *)view;
- (CGPoint)precisePreviousLocationInView:(nullable UIView *)view;
@property (nonatomic, readonly) CGFloat force;
@property (nonatomic, readonly) CGFloat maximumPossibleForce;
@property (nonatomic, readonly) CGFloat altitudeAngle;
- (CGFloat)azimuthAngleInView:(nullable UIView *)view;
- (CGVector)azimuthUnitVectorInView:(nullable UIView *)view;
@property (nonatomic, readonly) NSNumber *_Nullable estimationUpdateIndex;
@property (nonatomic, readonly) UITouchProperties estimatedProperties;
@property (nonatomic, readonly) UITouchProperties estimatedPropertiesExpectingUpdates;
@end
NS_ASSUME_NONNULL_END
