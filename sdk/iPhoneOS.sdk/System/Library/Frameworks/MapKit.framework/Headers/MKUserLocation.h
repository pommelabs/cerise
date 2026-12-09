/* cerise: MKUserLocation, the annotation for the device's own location.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkuserlocation).
 */
#import <MapKit/MKAnnotation.h>
NS_ASSUME_NONNULL_BEGIN
@interface MKUserLocation : NSObject <MKAnnotation>
@property (readonly, nonatomic, getter=isUpdating) BOOL updating;
@property (readonly, nonatomic, nullable) CLLocation *location;
@property (readonly, nonatomic, nullable) CLHeading *heading API_AVAILABLE(ios(5.0));
@property (nonatomic, copy, nullable) NSString *title;
@property (nonatomic, copy, nullable) NSString *subtitle;
@end
NS_ASSUME_NONNULL_END
