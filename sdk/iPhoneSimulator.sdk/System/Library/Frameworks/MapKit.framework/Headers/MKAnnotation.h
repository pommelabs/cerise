/* cerise: MKAnnotation, the protocol of objects pinned to a map, and
 * MKPointAnnotation, the plain one.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkannotation and
 * mkpointannotation).
 */
#import <MapKit/MKGeometry.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MKAnnotation <NSObject>
@property (nonatomic, readonly) CLLocationCoordinate2D coordinate;
@optional
@property (nonatomic, readonly, copy, nullable) NSString *title;
@property (nonatomic, readonly, copy, nullable) NSString *subtitle;
- (void)setCoordinate:(CLLocationCoordinate2D)newCoordinate API_AVAILABLE(ios(4.0));
@end
API_AVAILABLE(ios(4.0))
@interface MKShape : NSObject <MKAnnotation>
@property (nonatomic, copy, nullable) NSString *title;
@property (nonatomic, copy, nullable) NSString *subtitle;
@end
API_AVAILABLE(ios(4.0))
@interface MKPointAnnotation : MKShape
@property (nonatomic, assign) CLLocationCoordinate2D coordinate;
@end
NS_ASSUME_NONNULL_END
