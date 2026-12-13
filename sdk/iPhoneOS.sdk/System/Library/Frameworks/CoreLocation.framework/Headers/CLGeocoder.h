/* cerise: CLGeocoder, which finds the address of a location and the
 * locations of an address.
 *
 * Written from Apple's public Core Location documentation
 * (developer.apple.com/documentation/corelocation/clgeocoder).
 */
#import <CoreLocation/CLLocation.h>
#import <CoreLocation/CLPlacemark.h>
#import <CoreLocation/CLRegion.h>
NS_ASSUME_NONNULL_BEGIN
typedef void (^CLGeocodeCompletionHandler)(NSArray<CLPlacemark *> * _Nullable placemarks, NSError * _Nullable error);
API_AVAILABLE(ios(5.0))
@interface CLGeocoder : NSObject
@property (nonatomic, readonly, getter=isGeocoding) BOOL geocoding;
- (void)reverseGeocodeLocation:(CLLocation *)location completionHandler:(CLGeocodeCompletionHandler)completionHandler;
- (void)reverseGeocodeLocation:(CLLocation *)location preferredLocale:(nullable NSLocale *)locale completionHandler:(CLGeocodeCompletionHandler)completionHandler API_AVAILABLE(ios(11.0));
- (void)geocodeAddressDictionary:(NSDictionary *)addressDictionary completionHandler:(CLGeocodeCompletionHandler)completionHandler API_DEPRECATED("Use geocodeAddressString:completionHandler:", ios(5.0, 11.0));
- (void)geocodeAddressString:(NSString *)addressString completionHandler:(CLGeocodeCompletionHandler)completionHandler;
- (void)geocodeAddressString:(NSString *)addressString inRegion:(nullable CLRegion *)region completionHandler:(CLGeocodeCompletionHandler)completionHandler;
- (void)geocodeAddressString:(NSString *)addressString inRegion:(nullable CLRegion *)region preferredLocale:(nullable NSLocale *)locale completionHandler:(CLGeocodeCompletionHandler)completionHandler API_AVAILABLE(ios(11.0));
- (void)cancelGeocode;
@end
NS_ASSUME_NONNULL_END
