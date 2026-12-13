/* cerise: MKMultiPoint, a shape made of a list of map points.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkmultipoint).
 */
#import <MapKit/MKAnnotation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(4.0))
@interface MKMultiPoint : MKShape
- (MKMapPoint *)points NS_RETURNS_INNER_POINTER;
@property (nonatomic, readonly) NSUInteger pointCount;
- (void)getCoordinates:(CLLocationCoordinate2D *)coords range:(NSRange)range;
@end
NS_ASSUME_NONNULL_END
