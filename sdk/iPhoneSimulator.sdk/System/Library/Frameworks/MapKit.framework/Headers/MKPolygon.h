/* cerise: MKPolygon, a closed shape through a list of points, which may
 * have holes.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkpolygon).
 */
#import <MapKit/MKMultiPoint.h>
#import <MapKit/MKOverlay.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(4.0))
@interface MKPolygon : MKMultiPoint <MKOverlay>
+ (instancetype)polygonWithPoints:(const MKMapPoint *)points count:(NSUInteger)count;
+ (instancetype)polygonWithPoints:(const MKMapPoint *)points count:(NSUInteger)count interiorPolygons:(nullable NSArray<MKPolygon *> *)interiorPolygons;
+ (instancetype)polygonWithCoordinates:(const CLLocationCoordinate2D *)coords count:(NSUInteger)count;
+ (instancetype)polygonWithCoordinates:(const CLLocationCoordinate2D *)coords count:(NSUInteger)count interiorPolygons:(nullable NSArray<MKPolygon *> *)interiorPolygons;
@property (nonatomic, readonly, nullable) NSArray<MKPolygon *> *interiorPolygons;
@end
NS_ASSUME_NONNULL_END
