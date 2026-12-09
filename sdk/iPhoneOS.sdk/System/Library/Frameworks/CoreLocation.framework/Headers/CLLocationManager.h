/* cerise: CLLocationManager, which delivers location and heading updates,
 * and its authorization states.
 *
 * Written from Apple's public Core Location documentation
 * (developer.apple.com/documentation/corelocation/cllocationmanager).
 */
#import <CoreLocation/CLHeading.h>
NS_ASSUME_NONNULL_BEGIN
@protocol CLLocationManagerDelegate;
typedef NS_ENUM(int, CLAuthorizationStatus) {
	kCLAuthorizationStatusNotDetermined = 0,
	kCLAuthorizationStatusRestricted,
	kCLAuthorizationStatusDenied,
	kCLAuthorizationStatusAuthorizedAlways API_AVAILABLE(ios(8.0)),
	kCLAuthorizationStatusAuthorizedWhenInUse API_AVAILABLE(ios(8.0)),
	kCLAuthorizationStatusAuthorized API_DEPRECATED("Use kCLAuthorizationStatusAuthorizedAlways", ios(2.0, 8.0)) = kCLAuthorizationStatusAuthorizedAlways,
};
typedef NS_ENUM(int, CLDeviceOrientation) {
	CLDeviceOrientationUnknown = 0,
	CLDeviceOrientationPortrait,
	CLDeviceOrientationPortraitUpsideDown,
	CLDeviceOrientationLandscapeLeft,
	CLDeviceOrientationLandscapeRight,
	CLDeviceOrientationFaceUp,
	CLDeviceOrientationFaceDown,
};
typedef NS_ENUM(NSInteger, CLActivityType) {
	CLActivityTypeOther = 1,
	CLActivityTypeAutomotiveNavigation,
	CLActivityTypeFitness,
	CLActivityTypeOtherNavigation,
	CLActivityTypeAirborne API_AVAILABLE(ios(12.0)),
} API_AVAILABLE(ios(6.0));
@interface CLLocationManager : NSObject
+ (BOOL)locationServicesEnabled API_AVAILABLE(ios(4.0));
+ (BOOL)headingAvailable API_AVAILABLE(ios(4.0));
+ (BOOL)significantLocationChangeMonitoringAvailable API_AVAILABLE(ios(4.0));
+ (CLAuthorizationStatus)authorizationStatus API_DEPRECATED_WITH_REPLACEMENT("-authorizationStatus", ios(4.2, 14.0));
@property (readonly, nonatomic) CLAuthorizationStatus authorizationStatus API_AVAILABLE(ios(14.0));
@property (weak, nonatomic, nullable) id<CLLocationManagerDelegate> delegate;
@property (readonly, nonatomic) BOOL locationServicesEnabled API_DEPRECATED_WITH_REPLACEMENT("+locationServicesEnabled", ios(2.0, 4.0));
@property (copy, nonatomic, nullable) NSString *purpose API_DEPRECATED("Set the purpose string in Info.plist using key NSLocationUsageDescription", ios(3.2, 6.0));
@property (assign, nonatomic) CLActivityType activityType API_AVAILABLE(ios(6.0));
@property (assign, nonatomic) CLLocationDistance distanceFilter;
@property (assign, nonatomic) CLLocationAccuracy desiredAccuracy;
@property (assign, nonatomic) BOOL pausesLocationUpdatesAutomatically API_AVAILABLE(ios(6.0));
@property (assign, nonatomic) BOOL allowsBackgroundLocationUpdates API_AVAILABLE(ios(9.0));
@property (readonly, nonatomic, copy, nullable) CLLocation *location;
@property (readonly, nonatomic) BOOL headingAvailable API_DEPRECATED_WITH_REPLACEMENT("+headingAvailable", ios(3.0, 4.0));
@property (assign, nonatomic) CLLocationDegrees headingFilter API_AVAILABLE(ios(3.0));
@property (assign, nonatomic) CLDeviceOrientation headingOrientation API_AVAILABLE(ios(4.0));
@property (readonly, nonatomic, copy, nullable) CLHeading *heading API_AVAILABLE(ios(4.0));
- (void)requestWhenInUseAuthorization API_AVAILABLE(ios(8.0));
- (void)requestAlwaysAuthorization API_AVAILABLE(ios(8.0));
- (void)startUpdatingLocation;
- (void)stopUpdatingLocation;
- (void)requestLocation API_AVAILABLE(ios(9.0));
- (void)startUpdatingHeading API_AVAILABLE(ios(3.0));
- (void)stopUpdatingHeading API_AVAILABLE(ios(3.0));
- (void)dismissHeadingCalibrationDisplay API_AVAILABLE(ios(3.0));
- (void)startMonitoringSignificantLocationChanges API_AVAILABLE(ios(4.0));
- (void)stopMonitoringSignificantLocationChanges API_AVAILABLE(ios(4.0));
@end
@protocol CLLocationManagerDelegate <NSObject>
@optional
- (void)locationManager:(CLLocationManager *)manager didUpdateToLocation:(CLLocation *)newLocation fromLocation:(CLLocation *)oldLocation API_DEPRECATED("Implement -locationManager:didUpdateLocations: instead", ios(2.0, 6.0));
- (void)locationManager:(CLLocationManager *)manager didUpdateLocations:(NSArray<CLLocation *> *)locations API_AVAILABLE(ios(6.0));
- (void)locationManager:(CLLocationManager *)manager didUpdateHeading:(CLHeading *)newHeading API_AVAILABLE(ios(3.0));
- (BOOL)locationManagerShouldDisplayHeadingCalibration:(CLLocationManager *)manager API_AVAILABLE(ios(3.0));
- (void)locationManager:(CLLocationManager *)manager didFailWithError:(NSError *)error;
- (void)locationManager:(CLLocationManager *)manager didChangeAuthorizationStatus:(CLAuthorizationStatus)status API_DEPRECATED_WITH_REPLACEMENT("-locationManagerDidChangeAuthorization:", ios(4.2, 14.0));
- (void)locationManagerDidChangeAuthorization:(CLLocationManager *)manager API_AVAILABLE(ios(14.0));
- (void)locationManagerDidPauseLocationUpdates:(CLLocationManager *)manager API_AVAILABLE(ios(6.0));
- (void)locationManagerDidResumeLocationUpdates:(CLLocationManager *)manager API_AVAILABLE(ios(6.0));
@end
NS_ASSUME_NONNULL_END
