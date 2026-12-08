/* cerise: MetricKit's own measurement unit, for display brightness. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(13.0))
@interface MXUnitAveragePixelLuminance : NSDimension
@property (class, readonly, copy) MXUnitAveragePixelLuminance *apl;
@end
NS_ASSUME_NONNULL_END
