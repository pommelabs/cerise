/* cerise: magnetometer samples, in microteslas. */
#import <CoreMotion/CMLogItem.h>
NS_ASSUME_NONNULL_BEGIN
typedef struct {
	double x;
	double y;
	double z;
} CMMagneticField;
API_AVAILABLE(ios(5.0))
@interface CMMagnetometerData : CMLogItem
@property (readonly, nonatomic) CMMagneticField magneticField;
@end
NS_ASSUME_NONNULL_END
