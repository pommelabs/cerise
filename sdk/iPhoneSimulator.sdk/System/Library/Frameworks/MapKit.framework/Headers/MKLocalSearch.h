/* cerise: MKLocalSearch, a search for places by name or address, with
 * its request and response.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mklocalsearch,
 * mklocalsearchrequest and mklocalsearchresponse).
 */
#import <MapKit/MKGeometry.h>
#import <MapKit/MKMapItem.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_OPTIONS(NSUInteger, MKLocalSearchResultType) {
	MKLocalSearchResultTypeAddress = 1 << 0,
	MKLocalSearchResultTypePointOfInterest = 1 << 1,
} API_AVAILABLE(ios(13.0));
API_AVAILABLE(ios(6.1))
@interface MKLocalSearchRequest : NSObject <NSCopying>
- (instancetype)initWithNaturalLanguageQuery:(NSString *)naturalLanguageQuery API_AVAILABLE(ios(15.0));
- (instancetype)initWithNaturalLanguageQuery:(NSString *)naturalLanguageQuery region:(MKCoordinateRegion)region API_AVAILABLE(ios(15.0));
@property (nonatomic, copy, nullable) NSString *naturalLanguageQuery;
@property (nonatomic, assign) MKCoordinateRegion region;
@property (nonatomic, assign) MKLocalSearchResultType resultTypes API_AVAILABLE(ios(13.0));
@end
API_AVAILABLE(ios(6.1))
@interface MKLocalSearchResponse : NSObject
@property (nonatomic, readonly) NSArray<MKMapItem *> *mapItems;
@property (nonatomic, readonly) MKCoordinateRegion boundingRegion;
@end
typedef void (^MKLocalSearchCompletionHandler)(MKLocalSearchResponse * _Nullable response, NSError * _Nullable error);
API_AVAILABLE(ios(6.1))
@interface MKLocalSearch : NSObject
- (instancetype)initWithRequest:(MKLocalSearchRequest *)request;
- (void)startWithCompletionHandler:(MKLocalSearchCompletionHandler)completionHandler;
- (void)cancel;
@property (nonatomic, readonly, getter=isSearching) BOOL searching;
@end
NS_ASSUME_NONNULL_END
