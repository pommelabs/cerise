/* cerise: MetricKit's own measurement unit, for display brightness. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
@interface MXUnitAveragePixelLuminance : NSDimension
@property (class, readonly, copy) MXUnitAveragePixelLuminance *apl;
@end
NS_ASSUME_NONNULL_END
