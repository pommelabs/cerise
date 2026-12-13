/* cerise: MKMapView, the map, and its delegate.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkmapview and
 * mkmapviewdelegate, and mkoverlaylevel).
 */
#import <UIKit/UIKit.h>
#import <MapKit/MKAnnotationView.h>
#import <MapKit/MKUserLocation.h>
#import <MapKit/MKOverlay.h>
#import <MapKit/MKOverlayRenderer.h>
#import <MapKit/MKOverlayView.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MKMapViewDelegate;
typedef NS_ENUM(NSUInteger, MKMapType) {
	MKMapTypeStandard = 0,
	MKMapTypeSatellite,
	MKMapTypeHybrid,
	MKMapTypeSatelliteFlyover API_AVAILABLE(ios(9.0)),
	MKMapTypeHybridFlyover API_AVAILABLE(ios(9.0)),
	MKMapTypeMutedStandard API_AVAILABLE(ios(11.0)),
};
typedef NS_ENUM(NSInteger, MKUserTrackingMode) {
	MKUserTrackingModeNone = 0,
	MKUserTrackingModeFollow,
	MKUserTrackingModeFollowWithHeading,
} API_AVAILABLE(ios(5.0));
typedef NS_ENUM(NSInteger, MKOverlayLevel) {
	MKOverlayLevelAboveRoads = 0,
	MKOverlayLevelAboveLabels,
} API_AVAILABLE(ios(7.0));
@interface MKMapView : UIView <NSCoding>
@property (nonatomic, weak, nullable) id<MKMapViewDelegate> delegate;
@property (nonatomic) MKMapType mapType;
@property (nonatomic) MKCoordinateRegion region;
- (void)setRegion:(MKCoordinateRegion)region animated:(BOOL)animated;
@property (nonatomic) CLLocationCoordinate2D centerCoordinate;
- (void)setCenterCoordinate:(CLLocationCoordinate2D)coordinate animated:(BOOL)animated;
- (MKCoordinateRegion)regionThatFits:(MKCoordinateRegion)region;
@property (nonatomic) MKMapRect visibleMapRect API_AVAILABLE(ios(4.0));
- (void)setVisibleMapRect:(MKMapRect)mapRect animated:(BOOL)animate API_AVAILABLE(ios(4.0));
- (CGPoint)convertCoordinate:(CLLocationCoordinate2D)coordinate toPointToView:(nullable UIView *)view;
- (CLLocationCoordinate2D)convertPoint:(CGPoint)point toCoordinateFromView:(nullable UIView *)view;
- (CGRect)convertRegion:(MKCoordinateRegion)region toRectToView:(nullable UIView *)view;
- (MKCoordinateRegion)convertRect:(CGRect)rect toRegionFromView:(nullable UIView *)view;
@property (nonatomic, getter=isZoomEnabled) BOOL zoomEnabled;
@property (nonatomic, getter=isScrollEnabled) BOOL scrollEnabled;
@property (nonatomic, getter=isRotateEnabled) BOOL rotateEnabled API_AVAILABLE(ios(7.0));
@property (nonatomic, getter=isPitchEnabled) BOOL pitchEnabled API_AVAILABLE(ios(7.0));
@property (nonatomic) BOOL showsUserLocation;
@property (nonatomic, readonly) MKUserLocation *userLocation;
@property (nonatomic) MKUserTrackingMode userTrackingMode API_AVAILABLE(ios(5.0));
@property (nonatomic, readonly, getter=isUserLocationVisible) BOOL userLocationVisible;
- (void)addAnnotation:(id<MKAnnotation>)annotation;
- (void)addAnnotations:(NSArray<id<MKAnnotation>> *)annotations;
- (void)removeAnnotation:(id<MKAnnotation>)annotation;
- (void)removeAnnotations:(NSArray<id<MKAnnotation>> *)annotations;
@property (nonatomic, readonly) NSArray<id<MKAnnotation>> *annotations;
- (NSSet<id<MKAnnotation>> *)annotationsInMapRect:(MKMapRect)mapRect API_AVAILABLE(ios(4.2));
- (nullable MKAnnotationView *)viewForAnnotation:(id<MKAnnotation>)annotation;
- (nullable MKAnnotationView *)dequeueReusableAnnotationViewWithIdentifier:(NSString *)identifier;
- (void)selectAnnotation:(id<MKAnnotation>)annotation animated:(BOOL)animated;
- (void)deselectAnnotation:(nullable id<MKAnnotation>)annotation animated:(BOOL)animated;
@property (nonatomic, copy) NSArray<id<MKAnnotation>> *selectedAnnotations;
@property (nonatomic, readonly) CGRect annotationVisibleRect;
- (void)showAnnotations:(NSArray<id<MKAnnotation>> *)annotations animated:(BOOL)animated API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly) NSArray<id<MKOverlay>> *overlays API_AVAILABLE(ios(4.0));
- (NSArray<id<MKOverlay>> *)overlaysInLevel:(MKOverlayLevel)level API_AVAILABLE(ios(7.0));
- (void)addOverlay:(id<MKOverlay>)overlay API_AVAILABLE(ios(4.0));
- (void)addOverlays:(NSArray<id<MKOverlay>> *)overlays API_AVAILABLE(ios(4.0));
- (void)addOverlay:(id<MKOverlay>)overlay level:(MKOverlayLevel)level API_AVAILABLE(ios(7.0));
- (void)addOverlays:(NSArray<id<MKOverlay>> *)overlays level:(MKOverlayLevel)level API_AVAILABLE(ios(7.0));
- (void)insertOverlay:(id<MKOverlay>)overlay atIndex:(NSUInteger)index API_AVAILABLE(ios(4.0));
- (void)insertOverlay:(id<MKOverlay>)overlay atIndex:(NSUInteger)index level:(MKOverlayLevel)level API_AVAILABLE(ios(7.0));
- (void)insertOverlay:(id<MKOverlay>)overlay aboveOverlay:(id<MKOverlay>)sibling API_AVAILABLE(ios(4.0));
- (void)insertOverlay:(id<MKOverlay>)overlay belowOverlay:(id<MKOverlay>)sibling API_AVAILABLE(ios(4.0));
- (void)exchangeOverlayAtIndex:(NSUInteger)index1 withOverlayAtIndex:(NSUInteger)index2 API_AVAILABLE(ios(4.0));
- (void)exchangeOverlay:(id<MKOverlay>)overlay1 withOverlay:(id<MKOverlay>)overlay2 API_AVAILABLE(ios(7.0));
- (void)removeOverlay:(id<MKOverlay>)overlay API_AVAILABLE(ios(4.0));
- (void)removeOverlays:(NSArray<id<MKOverlay>> *)overlays API_AVAILABLE(ios(4.0));
- (nullable MKOverlayRenderer *)rendererForOverlay:(id<MKOverlay>)overlay API_AVAILABLE(ios(7.0));
- (nullable MKOverlayView *)viewForOverlay:(id<MKOverlay>)overlay API_DEPRECATED("Use rendererForOverlay:", ios(4.0, 7.0));
@end
@protocol MKMapViewDelegate <NSObject>
@optional
- (void)mapView:(MKMapView *)mapView regionWillChangeAnimated:(BOOL)animated;
- (void)mapView:(MKMapView *)mapView regionDidChangeAnimated:(BOOL)animated;
- (void)mapViewWillStartLoadingMap:(MKMapView *)mapView;
- (void)mapViewDidFinishLoadingMap:(MKMapView *)mapView;
- (void)mapViewDidFailLoadingMap:(MKMapView *)mapView withError:(NSError *)error;
- (nullable MKAnnotationView *)mapView:(MKMapView *)mapView viewForAnnotation:(id<MKAnnotation>)annotation;
- (void)mapView:(MKMapView *)mapView didAddAnnotationViews:(NSArray<MKAnnotationView *> *)views;
- (void)mapView:(MKMapView *)mapView annotationView:(MKAnnotationView *)view calloutAccessoryControlTapped:(UIControl *)control;
- (void)mapView:(MKMapView *)mapView didSelectAnnotationView:(MKAnnotationView *)view API_AVAILABLE(ios(4.0));
- (void)mapView:(MKMapView *)mapView didDeselectAnnotationView:(MKAnnotationView *)view API_AVAILABLE(ios(4.0));
- (void)mapViewWillStartLocatingUser:(MKMapView *)mapView API_AVAILABLE(ios(4.0));
- (void)mapViewDidStopLocatingUser:(MKMapView *)mapView API_AVAILABLE(ios(4.0));
- (void)mapView:(MKMapView *)mapView didUpdateUserLocation:(MKUserLocation *)userLocation API_AVAILABLE(ios(4.0));
- (void)mapView:(MKMapView *)mapView didFailToLocateUserWithError:(NSError *)error API_AVAILABLE(ios(4.0));
- (void)mapView:(MKMapView *)mapView annotationView:(MKAnnotationView *)view didChangeDragState:(MKAnnotationViewDragState)newState fromOldState:(MKAnnotationViewDragState)oldState API_AVAILABLE(ios(4.0));
- (MKOverlayRenderer *)mapView:(MKMapView *)mapView rendererForOverlay:(id<MKOverlay>)overlay API_AVAILABLE(ios(7.0));
- (void)mapView:(MKMapView *)mapView didAddOverlayRenderers:(NSArray<MKOverlayRenderer *> *)renderers API_AVAILABLE(ios(7.0));
- (MKOverlayView *)mapView:(MKMapView *)mapView viewForOverlay:(id<MKOverlay>)overlay API_DEPRECATED("Use mapView:rendererForOverlay:", ios(4.0, 7.0));
- (void)mapView:(MKMapView *)mapView didAddOverlayViews:(NSArray *)overlayViews API_DEPRECATED("Use mapView:didAddOverlayRenderers:", ios(4.0, 7.0));
@end
NS_ASSUME_NONNULL_END
