/* cerise: MKCircle, a circle of a radius in meters around a point.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkcircle).
 */
#import <MapKit/MKAnnotation.h>
#import <MapKit/MKOverlay.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(4.0))
@interface MKCircle : MKShape <MKOverlay>
+ (instancetype)circleWithCenterCoordinate:(CLLocationCoordinate2D)coord radius:(CLLocationDistance)radius;
+ (instancetype)circleWithMapRect:(MKMapRect)mapRect;
@property (nonatomic, readonly) CLLocationCoordinate2D coordinate;
@property (nonatomic, readonly) CLLocationDistance radius;
@property (nonatomic, readonly) MKMapRect boundingMapRect;
@end
NS_ASSUME_NONNULL_END
