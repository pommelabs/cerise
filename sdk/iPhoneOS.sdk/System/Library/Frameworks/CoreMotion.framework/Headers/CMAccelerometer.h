/* cerise: accelerometer samples, in g (9.81 m/s^2). */
#import <CoreMotion/CMLogItem.h>
NS_ASSUME_NONNULL_BEGIN
typedef struct {
	double x;
	double y;
	double z;
} CMAcceleration;
API_AVAILABLE(ios(4.0))
@interface CMAccelerometerData : CMLogItem
@property (readonly, nonatomic) CMAcceleration acceleration;
@end
NS_ASSUME_NONNULL_END
