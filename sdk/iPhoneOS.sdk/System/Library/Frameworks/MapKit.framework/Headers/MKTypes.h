/* cerise: MapKit's error domain and codes.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkerror).
 */
#import <MapKit/MKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
MK_EXTERN NSString * const MKErrorDomain;
typedef NS_ENUM(NSUInteger, MKErrorCode) {
	MKErrorUnknown = 1,
	MKErrorServerFailure,
	MKErrorLoadingThrottled,
	MKErrorPlacemarkNotFound,
	MKErrorDirectionsNotFound API_AVAILABLE(ios(7.0)),
};
NS_ASSUME_NONNULL_END
