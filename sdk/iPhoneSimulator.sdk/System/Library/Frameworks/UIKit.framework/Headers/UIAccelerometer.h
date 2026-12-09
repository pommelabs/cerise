/* cerise: UIAccelerometer and UIAcceleration, iPhone OS 2's accelerometer
 * readings (deprecated since iOS 5; Core Motion replaces them).
 *
 * Written from Apple's public UIKit documentation
 * (developer.apple.com/documentation/uikit/uiaccelerometer).
 */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef double UIAccelerationValue;
@protocol UIAccelerometerDelegate;
UIKIT_EXTERN API_DEPRECATED("UIAcceleration has been replaced by the CoreMotion framework", ios(2.0, 5.0)) NS_SWIFT_UI_ACTOR
@interface UIAcceleration : NSObject
@property (nonatomic, readonly) NSTimeInterval timestamp;
@property (nonatomic, readonly) UIAccelerationValue x;
@property (nonatomic, readonly) UIAccelerationValue y;
@property (nonatomic, readonly) UIAccelerationValue z;
@end
UIKIT_EXTERN API_DEPRECATED("UIAccelerometer has been replaced by the CoreMotion framework", ios(2.0, 5.0)) NS_SWIFT_UI_ACTOR
@interface UIAccelerometer : NSObject
+ (UIAccelerometer *)sharedAccelerometer;
@property (nonatomic) NSTimeInterval updateInterval;
@property (nullable, nonatomic, weak) id<UIAccelerometerDelegate> delegate;
@end
NS_SWIFT_UI_ACTOR
@protocol UIAccelerometerDelegate <NSObject>
@optional
- (void)accelerometer:(UIAccelerometer *)accelerometer didAccelerate:(UIAcceleration *)acceleration API_DEPRECATED("UIAcceleration has been replaced by the CoreMotion framework", ios(2.0, 5.0));
@end
NS_ASSUME_NONNULL_END
