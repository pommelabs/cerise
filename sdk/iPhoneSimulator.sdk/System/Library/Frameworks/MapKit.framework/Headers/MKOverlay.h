/* cerise: MKOverlay, the protocol of shapes and other content laid over
 * an area of a map.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkoverlay).
 */
#import <MapKit/MKAnnotation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(4.0))
@protocol MKOverlay <MKAnnotation>
@required
@property (nonatomic, readonly) CLLocationCoordinate2D coordinate;
@property (nonatomic, readonly) MKMapRect boundingMapRect;
@optional
- (BOOL)intersectsMapRect:(MKMapRect)mapRect;
@property (nonatomic, readonly) BOOL canReplaceMapContent API_AVAILABLE(ios(7.0));
@end
NS_ASSUME_NONNULL_END
