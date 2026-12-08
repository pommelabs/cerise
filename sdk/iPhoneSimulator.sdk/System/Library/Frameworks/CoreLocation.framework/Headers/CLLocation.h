/* cerise: the location value types. */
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
NS_ASSUME_NONNULL_END
