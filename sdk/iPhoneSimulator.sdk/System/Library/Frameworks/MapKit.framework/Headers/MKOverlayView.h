/* cerise: MKOverlayView, iOS 4's view that draws an overlay, and its
 * subclasses for shapes. iOS 7 replaced them with overlay renderers.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkoverlayview,
 * mkoverlaypathview, mkpolylineview, mkpolygonview and mkcircleview).
 */
#import <UIKit/UIKit.h>
#import <MapKit/MKOverlay.h>
#import <MapKit/MKPolyline.h>
#import <MapKit/MKPolygon.h>
#import <MapKit/MKCircle.h>
NS_ASSUME_NONNULL_BEGIN
API_DEPRECATED("Use MKOverlayRenderer", ios(4.0, 7.0))
@interface MKOverlayView : UIView
- (instancetype)initWithOverlay:(id<MKOverlay>)overlay;
@property (nonatomic, readonly) id<MKOverlay> overlay;
@end
API_DEPRECATED("Use MKOverlayPathRenderer", ios(4.0, 7.0))
@interface MKOverlayPathView : MKOverlayView
@property (nonatomic, strong, nullable) UIColor *fillColor;
@property (nonatomic, strong, nullable) UIColor *strokeColor;
@property (nonatomic) CGFloat lineWidth;
@property (nonatomic) CGLineJoin lineJoin;
@property (nonatomic) CGLineCap lineCap;
@property (nonatomic) CGFloat miterLimit;
@property (nonatomic) CGFloat lineDashPhase;
@property (nonatomic, copy, nullable) NSArray<NSNumber *> *lineDashPattern;
@end
API_DEPRECATED("Use MKPolylineRenderer", ios(4.0, 7.0))
@interface MKPolylineView : MKOverlayPathView
- (instancetype)initWithPolyline:(MKPolyline *)polyline;
@property (nonatomic, readonly) MKPolyline *polyline;
@end
API_DEPRECATED("Use MKPolygonRenderer", ios(4.0, 7.0))
@interface MKPolygonView : MKOverlayPathView
- (instancetype)initWithPolygon:(MKPolygon *)polygon;
@property (nonatomic, readonly) MKPolygon *polygon;
@end
API_DEPRECATED("Use MKCircleRenderer", ios(4.0, 7.0))
@interface MKCircleView : MKOverlayPathView
- (instancetype)initWithCircle:(MKCircle *)circle;
@property (nonatomic, readonly) MKCircle *circle;
@end
NS_ASSUME_NONNULL_END
