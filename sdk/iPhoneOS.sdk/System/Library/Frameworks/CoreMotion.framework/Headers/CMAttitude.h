/* cerise: CMAttitude, the device's orientation relative to a reference
 * frame. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
typedef struct {
	double m11, m12, m13;
	double m21, m22, m23;
	double m31, m32, m33;
} CMRotationMatrix;
typedef struct {
	double x, y, z, w;
} CMQuaternion;
/* Reference frames, as bits so several can be tested at once. */
typedef NS_OPTIONS(NSUInteger, CMAttitudeReferenceFrame) {
	CMAttitudeReferenceFrameXArbitraryZVertical = 1 << 0,
	CMAttitudeReferenceFrameXArbitraryCorrectedZVertical = 1 << 1,
	CMAttitudeReferenceFrameXMagneticNorthZVertical = 1 << 2,
	CMAttitudeReferenceFrameXTrueNorthZVertical = 1 << 3,
} API_AVAILABLE(ios(5.0));
API_AVAILABLE(ios(4.0))
@interface CMAttitude : NSObject <NSCopying, NSSecureCoding>
/* Radians. */
@property (readonly, nonatomic) double roll;
@property (readonly, nonatomic) double pitch;
@property (readonly, nonatomic) double yaw;
@property (readonly, nonatomic) CMRotationMatrix rotationMatrix;
@property (readonly, nonatomic) CMQuaternion quaternion;
/* Makes this attitude relative to `attitude`. */
- (void)multiplyByInverseOfAttitude:(CMAttitude *)attitude;
@end
NS_ASSUME_NONNULL_END
