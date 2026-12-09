/* cerise: Core Location's error domain and codes.
 *
 * Written from Apple's public Core Location documentation
 * (developer.apple.com/documentation/corelocation/clerror).
 */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
FOUNDATION_EXTERN NSErrorDomain const kCLErrorDomain;
typedef NS_ERROR_ENUM(kCLErrorDomain, CLError) {
	kCLErrorLocationUnknown = 0,
	kCLErrorDenied,
	kCLErrorNetwork,
	kCLErrorHeadingFailure,
	kCLErrorRegionMonitoringDenied,
	kCLErrorRegionMonitoringFailure,
	kCLErrorRegionMonitoringSetupDelayed,
	kCLErrorRegionMonitoringResponseDelayed,
	kCLErrorGeocodeFoundNoResult,
	kCLErrorGeocodeFoundPartialResult,
	kCLErrorGeocodeCanceled,
	kCLErrorDeferredFailed,
	kCLErrorDeferredNotUpdatingLocation,
	kCLErrorDeferredAccuracyTooLow,
	kCLErrorDeferredDistanceFiltered,
	kCLErrorDeferredCanceled,
	kCLErrorRangingUnavailable,
	kCLErrorRangingFailure,
	kCLErrorPromptDeclined,
};
NS_ASSUME_NONNULL_END
