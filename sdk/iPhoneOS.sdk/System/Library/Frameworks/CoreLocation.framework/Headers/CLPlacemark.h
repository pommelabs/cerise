/* cerise: CLPlacemark, the address details of a location.
 *
 * Written from Apple's public Core Location documentation
 * (developer.apple.com/documentation/corelocation/clplacemark).
 */
#import <CoreLocation/CLLocation.h>
#import <CoreLocation/CLRegion.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(5.0))
@interface CLPlacemark : NSObject <NSCopying, NSSecureCoding>
- (instancetype)initWithPlacemark:(CLPlacemark *)placemark;
@property (nonatomic, readonly, copy, nullable) CLLocation *location;
@property (nonatomic, readonly, copy, nullable) NSDictionary *addressDictionary API_DEPRECATED("Use the individual address properties", ios(5.0, 11.0));
@property (nonatomic, readonly, copy, nullable) NSString *name;
@property (nonatomic, readonly, copy, nullable) NSString *thoroughfare;
@property (nonatomic, readonly, copy, nullable) NSString *subThoroughfare;
@property (nonatomic, readonly, copy, nullable) NSString *locality;
@property (nonatomic, readonly, copy, nullable) NSString *subLocality;
@property (nonatomic, readonly, copy, nullable) NSString *administrativeArea;
@property (nonatomic, readonly, copy, nullable) NSString *subAdministrativeArea;
@property (nonatomic, readonly, copy, nullable) NSString *postalCode;
@property (nonatomic, readonly, copy, nullable) NSString *ISOcountryCode;
@property (nonatomic, readonly, copy, nullable) NSString *country;
@property (nonatomic, readonly, copy, nullable) NSString *inlandWater;
@property (nonatomic, readonly, copy, nullable) NSString *ocean;
@property (nonatomic, readonly, copy, nullable) CLRegion *region;
@property (nonatomic, readonly, copy, nullable) NSArray<NSString *> *areasOfInterest;
@property (nonatomic, readonly, copy, nullable) NSTimeZone *timeZone API_AVAILABLE(ios(9.0));
@end
NS_ASSUME_NONNULL_END
