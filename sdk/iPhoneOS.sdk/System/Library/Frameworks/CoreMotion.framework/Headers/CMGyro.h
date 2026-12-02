/* cerise: gyroscope samples, in radians per second. */
#import <CoreMotion/CMLogItem.h>
NS_ASSUME_NONNULL_BEGIN
typedef struct {
	double x;
	double y;
	double z;
} CMRotationRate;
API_AVAILABLE(ios(4.0))
@interface CMGyroData : CMLogItem
@property (readonly, nonatomic) CMRotationRate rotationRate;
@end
NS_ASSUME_NONNULL_END
