/* cerise: MKReverseGeocoder, iPhone OS 3's lookup of a coordinate's
 * address, and its delegate.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkreversegeocoder).
 */
#import <MapKit/MKPlacemark.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MKReverseGeocoderDelegate;
API_DEPRECATED("Use CLGeocoder", ios(3.0, 5.0))
@interface MKReverseGeocoder : NSObject
- (instancetype)initWithCoordinate:(CLLocationCoordinate2D)coordinate;
- (void)start;
- (void)cancel;
@property (nonatomic, weak, nullable) id<MKReverseGeocoderDelegate> delegate;
@property (nonatomic, readonly) CLLocationCoordinate2D coordinate;
@property (nonatomic, readonly, nullable) MKPlacemark *placemark API_AVAILABLE(ios(3.2));
@property (nonatomic, readonly, getter=isQuerying) BOOL querying;
@end
API_DEPRECATED("Use CLGeocoder", ios(3.0, 5.0))
@protocol MKReverseGeocoderDelegate <NSObject>
@required
- (void)reverseGeocoder:(MKReverseGeocoder *)geocoder didFindPlacemark:(MKPlacemark *)placemark;
- (void)reverseGeocoder:(MKReverseGeocoder *)geocoder didFailWithError:(NSError *)error;
@end
NS_ASSUME_NONNULL_END
