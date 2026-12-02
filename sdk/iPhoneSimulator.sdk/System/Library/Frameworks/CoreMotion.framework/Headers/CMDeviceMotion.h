/* cerise: CMDeviceMotion, fused readings from all the motion sensors. */
#import <CoreMotion/CMAccelerometer.h>
#import <CoreMotion/CMAttitude.h>
#import <CoreMotion/CMGyro.h>
#import <CoreMotion/CMMagnetometer.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(int, CMMagneticFieldCalibrationAccuracy) {
	CMMagneticFieldCalibrationAccuracyUncalibrated = -1,
	CMMagneticFieldCalibrationAccuracyLow,
	CMMagneticFieldCalibrationAccuracyMedium,
	CMMagneticFieldCalibrationAccuracyHigh,
} API_AVAILABLE(ios(5.0));
typedef struct {
	CMMagneticField field;
	CMMagneticFieldCalibrationAccuracy accuracy;
} CMCalibratedMagneticField;
API_AVAILABLE(ios(4.0))
@interface CMDeviceMotion : CMLogItem
@property (readonly, nonatomic) CMAttitude *attitude;
@property (readonly, nonatomic) CMRotationRate rotationRate;
/* Gravity and the user's own acceleration, in g. */
@property (readonly, nonatomic) CMAcceleration gravity;
@property (readonly, nonatomic) CMAcceleration userAcceleration;
@property (readonly, nonatomic) CMCalibratedMagneticField magneticField API_AVAILABLE(ios(5.0));
/* Degrees from the reference frame's north, or -1 if unknown. */
@property (readonly, nonatomic) double heading API_AVAILABLE(ios(11.0));
@end
NS_ASSUME_NONNULL_END
