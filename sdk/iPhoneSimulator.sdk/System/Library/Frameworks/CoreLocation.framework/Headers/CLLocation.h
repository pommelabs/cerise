/* cerise: the location value types and CLLocation.
 *
 * Written from Apple's public Core Location documentation
 * (developer.apple.com/documentation/corelocation/cllocation).
 */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
/* Latitude or longitude, in degrees (WGS 84). */
typedef double CLLocationDegrees;
/* Accuracy radius, in metres; negative when not valid. */
typedef double CLLocationAccuracy;
/* Metres per second. */
typedef double CLLocationSpeed;
typedef double CLLocationSpeedAccuracy;
/* Degrees clockwise from true north. */
typedef double CLLocationDirection;
typedef double CLLocationDirectionAccuracy;
/* Metres. */
typedef double CLLocationDistance;

typedef struct CLLocationCoordinate2D {
    CLLocationDegrees latitude;
    CLLocationDegrees longitude;
} CLLocationCoordinate2D;

FOUNDATION_EXTERN const CLLocationDistance kCLDistanceFilterNone;
FOUNDATION_EXTERN const CLLocationAccuracy kCLLocationAccuracyBestForNavigation API_AVAILABLE(ios(4.0));
FOUNDATION_EXTERN const CLLocationAccuracy kCLLocationAccuracyBest;
FOUNDATION_EXTERN const CLLocationAccuracy kCLLocationAccuracyNearestTenMeters;
FOUNDATION_EXTERN const CLLocationAccuracy kCLLocationAccuracyHundredMeters;
FOUNDATION_EXTERN const CLLocationAccuracy kCLLocationAccuracyKilometer;
FOUNDATION_EXTERN const CLLocationAccuracy kCLLocationAccuracyThreeKilometers;
FOUNDATION_EXTERN const CLLocationDistance CLLocationDistanceMax API_AVAILABLE(ios(6.0));
FOUNDATION_EXTERN const CLLocationCoordinate2D kCLLocationCoordinate2DInvalid API_AVAILABLE(ios(4.0));

FOUNDATION_EXTERN BOOL CLLocationCoordinate2DIsValid(CLLocationCoordinate2D coord) API_AVAILABLE(ios(4.0));
FOUNDATION_EXTERN CLLocationCoordinate2D CLLocationCoordinate2DMake(CLLocationDegrees latitude, CLLocationDegrees longitude) API_AVAILABLE(ios(4.0));
@class CLFloor;
@interface CLLocation : NSObject <NSCopying, NSSecureCoding>
- (instancetype)initWithLatitude:(CLLocationDegrees)latitude longitude:(CLLocationDegrees)longitude;
- (instancetype)initWithCoordinate:(CLLocationCoordinate2D)coordinate altitude:(CLLocationDistance)altitude horizontalAccuracy:(CLLocationAccuracy)hAccuracy verticalAccuracy:(CLLocationAccuracy)vAccuracy timestamp:(NSDate *)timestamp;
- (instancetype)initWithCoordinate:(CLLocationCoordinate2D)coordinate altitude:(CLLocationDistance)altitude horizontalAccuracy:(CLLocationAccuracy)hAccuracy verticalAccuracy:(CLLocationAccuracy)vAccuracy course:(CLLocationDirection)course speed:(CLLocationSpeed)speed timestamp:(NSDate *)timestamp API_AVAILABLE(ios(4.2));
@property (readonly, nonatomic) CLLocationCoordinate2D coordinate;
@property (readonly, nonatomic) CLLocationDistance altitude;
@property (readonly, nonatomic) CLLocationAccuracy horizontalAccuracy;
@property (readonly, nonatomic) CLLocationAccuracy verticalAccuracy;
@property (readonly, nonatomic) CLLocationDirection course API_AVAILABLE(ios(2.2));
@property (readonly, nonatomic) CLLocationSpeed speed API_AVAILABLE(ios(2.2));
@property (readonly, nonatomic, copy) NSDate *timestamp;
@property (readonly, nonatomic, copy, nullable) CLFloor *floor API_AVAILABLE(ios(8.0));
- (CLLocationDistance)getDistanceFrom:(const CLLocation *)location API_DEPRECATED_WITH_REPLACEMENT("-distanceFromLocation:", ios(2.0, 3.2));
- (CLLocationDistance)distanceFromLocation:(const CLLocation *)location API_AVAILABLE(ios(3.2));
@end
NS_ASSUME_NONNULL_END
