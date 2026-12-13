/* cerise: MKDirections, which finds routes between two places, with its
 * request and its responses: routes with their steps, and travel times.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkdirections,
 * mkdirections/request, mkdirections/response, mkdirections/etaresponse,
 * mkroute, mkroute/step and mkdirectionstransporttype).
 */
#import <MapKit/MKMapItem.h>
#import <MapKit/MKPolyline.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_OPTIONS(NSUInteger, MKDirectionsTransportType) {
	MKDirectionsTransportTypeAutomobile = 1 << 0,
	MKDirectionsTransportTypeWalking = 1 << 1,
	MKDirectionsTransportTypeTransit API_AVAILABLE(ios(9.0)) = 1 << 2,
	MKDirectionsTransportTypeAny = 0x0FFFFFFF,
} API_AVAILABLE(ios(7.0));
API_AVAILABLE(ios(6.0))
@interface MKDirectionsRequest : NSObject
@property (nonatomic, strong, nullable) MKMapItem *source API_AVAILABLE(ios(7.0));
@property (nonatomic, strong, nullable) MKMapItem *destination API_AVAILABLE(ios(7.0));
@property (nonatomic) MKDirectionsTransportType transportType API_AVAILABLE(ios(7.0));
@property (nonatomic) BOOL requestsAlternateRoutes API_AVAILABLE(ios(7.0));
@property (nonatomic, copy, nullable) NSDate *departureDate API_AVAILABLE(ios(7.0));
@property (nonatomic, copy, nullable) NSDate *arrivalDate API_AVAILABLE(ios(7.0));
+ (BOOL)isDirectionsRequestURL:(NSURL *)url;
@end
API_AVAILABLE(ios(7.0))
@interface MKRouteStep : NSObject
@property (nonatomic, readonly) NSString *instructions;
@property (nonatomic, readonly, nullable) NSString *notice;
@property (nonatomic, readonly) MKPolyline *polyline;
@property (nonatomic, readonly) CLLocationDistance distance;
@property (nonatomic, readonly) MKDirectionsTransportType transportType;
@end
API_AVAILABLE(ios(7.0))
@interface MKRoute : NSObject
@property (nonatomic, readonly) NSString *name;
@property (nonatomic, readonly) NSArray<NSString *> *advisoryNotices;
@property (nonatomic, readonly) CLLocationDistance distance;
@property (nonatomic, readonly) NSTimeInterval expectedTravelTime;
@property (nonatomic, readonly) MKDirectionsTransportType transportType;
@property (nonatomic, readonly) MKPolyline *polyline;
@property (nonatomic, readonly) NSArray<MKRouteStep *> *steps;
@end
API_AVAILABLE(ios(7.0))
@interface MKDirectionsResponse : NSObject
@property (nonatomic, readonly) MKMapItem *source;
@property (nonatomic, readonly) MKMapItem *destination;
@property (nonatomic, readonly) NSArray<MKRoute *> *routes;
@end
API_AVAILABLE(ios(7.0))
@interface MKETAResponse : NSObject
@property (nonatomic, readonly) MKMapItem *source;
@property (nonatomic, readonly) MKMapItem *destination;
@property (nonatomic, readonly) NSTimeInterval expectedTravelTime;
@property (nonatomic, readonly) CLLocationDistance distance API_AVAILABLE(ios(9.0));
@property (nonatomic, readonly) NSDate *expectedArrivalDate API_AVAILABLE(ios(9.0));
@property (nonatomic, readonly) NSDate *expectedDepartureDate API_AVAILABLE(ios(9.0));
@property (nonatomic, readonly) MKDirectionsTransportType transportType API_AVAILABLE(ios(9.0));
@end
typedef void (^MKDirectionsHandler)(MKDirectionsResponse * _Nullable response, NSError * _Nullable error);
typedef void (^MKETAHandler)(MKETAResponse * _Nullable response, NSError * _Nullable error);
API_AVAILABLE(ios(7.0))
@interface MKDirections : NSObject
- (instancetype)initWithRequest:(MKDirectionsRequest *)request;
- (void)calculateDirectionsWithCompletionHandler:(MKDirectionsHandler)completionHandler;
- (void)calculateETAWithCompletionHandler:(MKETAHandler)completionHandler;
- (void)cancel;
@property (nonatomic, readonly, getter=isCalculating) BOOL calculating;
@end
NS_ASSUME_NONNULL_END
