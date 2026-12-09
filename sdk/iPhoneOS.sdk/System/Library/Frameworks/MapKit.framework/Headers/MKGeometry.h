/* cerise: MapKit's coordinate spans and regions, map points and sizes, and
 * the functions that convert between them.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkcoordinateregion and the
 * related type and function pages).
 */
#import <MapKit/MKFoundation.h>
#import <CoreLocation/CoreLocation.h>
#import <CoreGraphics/CoreGraphics.h>
NS_ASSUME_NONNULL_BEGIN
typedef struct {
	CLLocationDegrees latitudeDelta;
	CLLocationDegrees longitudeDelta;
} MKCoordinateSpan;
typedef struct {
	CLLocationCoordinate2D center;
	MKCoordinateSpan span;
} MKCoordinateRegion;
NS_INLINE MKCoordinateSpan MKCoordinateSpanMake(CLLocationDegrees latitudeDelta, CLLocationDegrees longitudeDelta)
{
	MKCoordinateSpan span;
	span.latitudeDelta = latitudeDelta;
	span.longitudeDelta = longitudeDelta;
	return span;
}
NS_INLINE MKCoordinateRegion MKCoordinateRegionMake(CLLocationCoordinate2D centerCoordinate, MKCoordinateSpan span)
{
	MKCoordinateRegion region;
	region.center = centerCoordinate;
	region.span = span;
	return region;
}
MK_EXTERN MKCoordinateRegion MKCoordinateRegionMakeWithDistance(CLLocationCoordinate2D centerCoordinate, CLLocationDistance latitudinalMeters, CLLocationDistance longitudinalMeters);
typedef struct {
	double x;
	double y;
} MKMapPoint;
typedef struct {
	double width;
	double height;
} MKMapSize;
typedef struct {
	MKMapPoint origin;
	MKMapSize size;
} MKMapRect;
typedef CGFloat MKZoomScale;
MK_EXTERN const MKMapSize MKMapSizeWorld API_AVAILABLE(ios(4.0));
MK_EXTERN const MKMapRect MKMapRectWorld API_AVAILABLE(ios(4.0));
MK_EXTERN const MKMapRect MKMapRectNull API_AVAILABLE(ios(4.0));
MK_EXTERN MKMapPoint MKMapPointForCoordinate(CLLocationCoordinate2D coordinate) API_AVAILABLE(ios(4.0));
MK_EXTERN CLLocationCoordinate2D MKCoordinateForMapPoint(MKMapPoint mapPoint) API_AVAILABLE(ios(4.0));
MK_EXTERN CLLocationDistance MKMetersPerMapPointAtLatitude(CLLocationDegrees latitude) API_AVAILABLE(ios(4.0));
MK_EXTERN double MKMapPointsPerMeterAtLatitude(CLLocationDegrees latitude) API_AVAILABLE(ios(4.0));
MK_EXTERN CLLocationDistance MKMetersBetweenMapPoints(MKMapPoint a, MKMapPoint b) API_AVAILABLE(ios(4.0));
MK_EXTERN MKMapRect MKMapRectUnion(MKMapRect rect1, MKMapRect rect2) API_AVAILABLE(ios(4.0));
MK_EXTERN MKMapRect MKMapRectIntersection(MKMapRect rect1, MKMapRect rect2) API_AVAILABLE(ios(4.0));
MK_EXTERN BOOL MKMapRectContainsPoint(MKMapRect rect, MKMapPoint point) API_AVAILABLE(ios(4.0));
MK_EXTERN BOOL MKMapRectIntersectsRect(MKMapRect rect1, MKMapRect rect2) API_AVAILABLE(ios(4.0));
MK_EXTERN MKCoordinateRegion MKCoordinateRegionForMapRect(MKMapRect rect) API_AVAILABLE(ios(4.0));
NS_INLINE MKMapPoint MKMapPointMake(double x, double y)
{
	return (MKMapPoint){x, y};
}
NS_INLINE MKMapSize MKMapSizeMake(double width, double height)
{
	return (MKMapSize){width, height};
}
NS_INLINE MKMapRect MKMapRectMake(double x, double y, double width, double height)
{
	return (MKMapRect){{x, y}, {width, height}};
}
NS_ASSUME_NONNULL_END
