/* cerise: CLHeading, a compass reading.
 *
 * Written from Apple's public Core Location documentation
 * (developer.apple.com/documentation/corelocation/clheading).
 */
#import <CoreLocation/CLLocation.h>
NS_ASSUME_NONNULL_BEGIN
typedef double CLHeadingComponentValue;
FOUNDATION_EXTERN const CLLocationDegrees kCLHeadingFilterNone;
API_AVAILABLE(ios(3.0))
@interface CLHeading : NSObject <NSCopying, NSSecureCoding>
@property (readonly, nonatomic) CLLocationDirection magneticHeading;
@property (readonly, nonatomic) CLLocationDirection trueHeading;
@property (readonly, nonatomic) CLLocationDirection headingAccuracy;
@property (readonly, nonatomic) CLHeadingComponentValue x;
@property (readonly, nonatomic) CLHeadingComponentValue y;
@property (readonly, nonatomic) CLHeadingComponentValue z;
@property (readonly, nonatomic, copy) NSDate *timestamp;
@end
NS_ASSUME_NONNULL_END
