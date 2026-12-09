/* cerise: MKPlacemark, a placemark that is also a map annotation.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkplacemark).
 */
#import <MapKit/MKAnnotation.h>
NS_ASSUME_NONNULL_BEGIN
@interface MKPlacemark : CLPlacemark <MKAnnotation>
- (instancetype)initWithCoordinate:(CLLocationCoordinate2D)coordinate addressDictionary:(nullable NSDictionary<NSString *, id> *)addressDictionary;
- (instancetype)initWithCoordinate:(CLLocationCoordinate2D)coordinate API_AVAILABLE(ios(10.0));
@property (nonatomic, readonly, nullable) NSString *countryCode;
@end
NS_ASSUME_NONNULL_END
