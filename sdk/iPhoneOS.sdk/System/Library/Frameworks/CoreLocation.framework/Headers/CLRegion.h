/* cerise: CLRegion, an area to watch for, and CLCircularRegion, one
 * given by a center and a radius.
 *
 * Written from Apple's public Core Location documentation
 * (developer.apple.com/documentation/corelocation/clregion and
 * clcircularregion).
 */
#import <CoreLocation/CLLocation.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, CLRegionState) {
	CLRegionStateUnknown,
	CLRegionStateInside,
	CLRegionStateOutside,
} API_AVAILABLE(ios(7.0));
API_AVAILABLE(ios(4.0))
@interface CLRegion : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, readonly, copy) NSString *identifier;
@property (nonatomic) BOOL notifyOnEntry API_AVAILABLE(ios(7.0));
@property (nonatomic) BOOL notifyOnExit API_AVAILABLE(ios(7.0));
@end
API_AVAILABLE(ios(7.0))
@interface CLCircularRegion : CLRegion
- (instancetype)initWithCenter:(CLLocationCoordinate2D)center radius:(CLLocationDistance)radius identifier:(NSString *)identifier;
@property (nonatomic, readonly) CLLocationCoordinate2D center;
@property (nonatomic, readonly) CLLocationDistance radius;
- (BOOL)containsCoordinate:(CLLocationCoordinate2D)coordinate;
@end
NS_ASSUME_NONNULL_END
