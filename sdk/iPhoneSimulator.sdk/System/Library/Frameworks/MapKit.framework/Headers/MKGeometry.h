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
NS_INLINE double MKMapRectGetMinX(MKMapRect rect)
{
	return rect.origin.x;
}
NS_INLINE double MKMapRectGetMinY(MKMapRect rect)
{
	return rect.origin.y;
}
NS_INLINE double MKMapRectGetMidX(MKMapRect rect)
{
	return rect.origin.x + rect.size.width / 2.0;
}
NS_INLINE double MKMapRectGetMidY(MKMapRect rect)
{
	return rect.origin.y + rect.size.height / 2.0;
}
NS_INLINE double MKMapRectGetMaxX(MKMapRect rect)
{
	return rect.origin.x + rect.size.width;
}
NS_INLINE double MKMapRectGetMaxY(MKMapRect rect)
{
	return rect.origin.y + rect.size.height;
}
NS_INLINE double MKMapRectGetWidth(MKMapRect rect)
{
	return rect.size.width;
}
NS_INLINE double MKMapRectGetHeight(MKMapRect rect)
{
	return rect.size.height;
}
NS_INLINE BOOL MKMapPointEqualToPoint(MKMapPoint point1, MKMapPoint point2)
{
	return point1.x == point2.x && point1.y == point2.y;
}
NS_INLINE BOOL MKMapSizeEqualToSize(MKMapSize size1, MKMapSize size2)
{
	return size1.width == size2.width && size1.height == size2.height;
}
NS_INLINE BOOL MKMapRectEqualToRect(MKMapRect rect1, MKMapRect rect2)
{
	return MKMapPointEqualToPoint(rect1.origin, rect2.origin) && MKMapSizeEqualToSize(rect1.size, rect2.size);
}
NS_INLINE BOOL MKMapRectIsNull(MKMapRect rect)
{
	return __builtin_isinf(rect.origin.x) || __builtin_isinf(rect.origin.y);
}
NS_INLINE BOOL MKMapRectIsEmpty(MKMapRect rect)
{
	return MKMapRectIsNull(rect) || (rect.size.width == 0.0 && rect.size.height == 0.0);
}
MK_EXTERN BOOL MKMapRectContainsRect(MKMapRect rect1, MKMapRect rect2) API_AVAILABLE(ios(4.0));
MK_EXTERN MKMapRect MKMapRectInset(MKMapRect rect, double dx, double dy) API_AVAILABLE(ios(4.0));
MK_EXTERN MKMapRect MKMapRectOffset(MKMapRect rect, double dx, double dy) API_AVAILABLE(ios(4.0));
MK_EXTERN void MKMapRectDivide(MKMapRect rect, MKMapRect *slice, MKMapRect *remainder, double amount, CGRectEdge edge) API_AVAILABLE(ios(4.0));
MK_EXTERN BOOL MKMapRectSpans180thMeridian(MKMapRect rect) API_AVAILABLE(ios(4.0));
MK_EXTERN MKMapRect MKMapRectRemainder(MKMapRect rect) API_AVAILABLE(ios(4.0));
MK_EXTERN CGFloat MKRoadWidthAtZoomScale(MKZoomScale zoomScale) API_AVAILABLE(ios(4.0));
MK_EXTERN NSString *MKStringFromMapPoint(MKMapPoint point) API_AVAILABLE(ios(4.0));
MK_EXTERN NSString *MKStringFromMapSize(MKMapSize size) API_AVAILABLE(ios(4.0));
MK_EXTERN NSString *MKStringFromMapRect(MKMapRect rect) API_AVAILABLE(ios(4.0));
NS_ASSUME_NONNULL_END
