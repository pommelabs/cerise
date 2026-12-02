/* cerise: CMMotionManager, which starts and stops the motion sensors and
 * reports their samples, either on request (the *Data properties) or to a
 * handler on an operation queue. */
#import <Foundation/Foundation.h>
#import <CoreMotion/CMAccelerometer.h>
#import <CoreMotion/CMAttitude.h>
#import <CoreMotion/CMDeviceMotion.h>
#import <CoreMotion/CMGyro.h>
#import <CoreMotion/CMMagnetometer.h>
NS_ASSUME_NONNULL_BEGIN
typedef void (^CMAccelerometerHandler)(CMAccelerometerData * _Nullable accelerometerData, NSError * _Nullable error);
typedef void (^CMGyroHandler)(CMGyroData * _Nullable gyroData, NSError * _Nullable error);
typedef void (^CMDeviceMotionHandler)(CMDeviceMotion * _Nullable motion, NSError * _Nullable error);
typedef void (^CMMagnetometerHandler)(CMMagnetometerData * _Nullable magnetometerData, NSError * _Nullable error) API_AVAILABLE(ios(5.0));

API_AVAILABLE(ios(4.0))
@interface CMMotionManager : NSObject

/* Accelerometer. Intervals are in seconds. */
@property (assign, nonatomic) NSTimeInterval accelerometerUpdateInterval;
@property (readonly, nonatomic, getter=isAccelerometerAvailable) BOOL accelerometerAvailable;
@property (readonly, nonatomic, getter=isAccelerometerActive) BOOL accelerometerActive;
@property (readonly, nullable) CMAccelerometerData *accelerometerData;
- (void)startAccelerometerUpdates;
- (void)startAccelerometerUpdatesToQueue:(NSOperationQueue *)queue withHandler:(CMAccelerometerHandler)handler;
- (void)stopAccelerometerUpdates;

/* Gyroscope. */
@property (assign, nonatomic) NSTimeInterval gyroUpdateInterval;
@property (readonly, nonatomic, getter=isGyroAvailable) BOOL gyroAvailable;
@property (readonly, nonatomic, getter=isGyroActive) BOOL gyroActive;
@property (readonly, nullable) CMGyroData *gyroData;
- (void)startGyroUpdates;
- (void)startGyroUpdatesToQueue:(NSOperationQueue *)queue withHandler:(CMGyroHandler)handler;
- (void)stopGyroUpdates;

/* Magnetometer. */
@property (assign, nonatomic) NSTimeInterval magnetometerUpdateInterval API_AVAILABLE(ios(5.0));
@property (readonly, nonatomic, getter=isMagnetometerAvailable) BOOL magnetometerAvailable API_AVAILABLE(ios(5.0));
@property (readonly, nonatomic, getter=isMagnetometerActive) BOOL magnetometerActive API_AVAILABLE(ios(5.0));
@property (readonly, nullable) CMMagnetometerData *magnetometerData API_AVAILABLE(ios(5.0));
- (void)startMagnetometerUpdates API_AVAILABLE(ios(5.0));
- (void)startMagnetometerUpdatesToQueue:(NSOperationQueue *)queue withHandler:(CMMagnetometerHandler)handler API_AVAILABLE(ios(5.0));
- (void)stopMagnetometerUpdates API_AVAILABLE(ios(5.0));

/* Device motion. */
@property (assign, nonatomic) NSTimeInterval deviceMotionUpdateInterval;
@property (readonly, nonatomic) CMAttitudeReferenceFrame attitudeReferenceFrame API_AVAILABLE(ios(5.0));
+ (CMAttitudeReferenceFrame)availableAttitudeReferenceFrames API_AVAILABLE(ios(5.0));
@property (readonly, nonatomic, getter=isDeviceMotionAvailable) BOOL deviceMotionAvailable;
@property (readonly, nonatomic, getter=isDeviceMotionActive) BOOL deviceMotionActive;
@property (readonly, nullable) CMDeviceMotion *deviceMotion;
@property (assign, nonatomic) BOOL showsDeviceMovementDisplay API_AVAILABLE(ios(5.0));
- (void)startDeviceMotionUpdates;
- (void)startDeviceMotionUpdatesToQueue:(NSOperationQueue *)queue withHandler:(CMDeviceMotionHandler)handler;
- (void)startDeviceMotionUpdatesUsingReferenceFrame:(CMAttitudeReferenceFrame)referenceFrame API_AVAILABLE(ios(5.0));
- (void)startDeviceMotionUpdatesUsingReferenceFrame:(CMAttitudeReferenceFrame)referenceFrame toQueue:(NSOperationQueue *)queue withHandler:(CMDeviceMotionHandler)handler API_AVAILABLE(ios(5.0));
- (void)stopDeviceMotionUpdates;

@end
NS_ASSUME_NONNULL_END
