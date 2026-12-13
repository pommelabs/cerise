/* cerise: MKOverlayRenderer, which draws an overlay, and its subclasses
 * for shapes: the path renderer and the polyline, polygon and circle
 * renderers.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkoverlayrenderer,
 * mkoverlaypathrenderer, mkpolylinerenderer, mkpolygonrenderer and
 * mkcirclerenderer).
 */
#import <UIKit/UIKit.h>
#import <MapKit/MKOverlay.h>
#import <MapKit/MKPolyline.h>
#import <MapKit/MKPolygon.h>
#import <MapKit/MKCircle.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(7.0))
@interface MKOverlayRenderer : NSObject
- (instancetype)initWithOverlay:(id<MKOverlay>)overlay;
@property (nonatomic, readonly) id<MKOverlay> overlay;
@property (nonatomic) CGFloat alpha;
@property (nonatomic, readonly) CGFloat contentScaleFactor;
- (void)setNeedsDisplay;
- (void)setNeedsDisplayInMapRect:(MKMapRect)mapRect;
@end
API_AVAILABLE(ios(7.0))
@interface MKOverlayPathRenderer : MKOverlayRenderer
@property (nonatomic, strong, nullable) UIColor *fillColor;
@property (nonatomic, strong, nullable) UIColor *strokeColor;
@property (nonatomic) CGFloat lineWidth;
@property (nonatomic) CGLineJoin lineJoin;
@property (nonatomic) CGLineCap lineCap;
@property (nonatomic) CGFloat miterLimit;
@property (nonatomic) CGFloat lineDashPhase;
@property (nonatomic, copy, nullable) NSArray<NSNumber *> *lineDashPattern;
@end
API_AVAILABLE(ios(7.0))
@interface MKPolylineRenderer : MKOverlayPathRenderer
- (instancetype)initWithPolyline:(MKPolyline *)polyline;
@property (nonatomic, readonly) MKPolyline *polyline;
@end
API_AVAILABLE(ios(7.0))
@interface MKPolygonRenderer : MKOverlayPathRenderer
- (instancetype)initWithPolygon:(MKPolygon *)polygon;
@property (nonatomic, readonly) MKPolygon *polygon;
@end
API_AVAILABLE(ios(7.0))
@interface MKCircleRenderer : MKOverlayPathRenderer
- (instancetype)initWithCircle:(MKCircle *)circle;
@property (nonatomic, readonly) MKCircle *circle;
@end
NS_ASSUME_NONNULL_END
