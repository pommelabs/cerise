/* cerise: MKAnnotationView and MKPinAnnotationView, the views that show
 * annotations on a map.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit/mkannotationview and
 * mkpinannotationview).
 */
#import <UIKit/UIKit.h>
#import <MapKit/MKAnnotation.h>
NS_ASSUME_NONNULL_BEGIN
MK_EXTERN NSString * const MKAnnotationCalloutInfoDidChangeNotification;
typedef NS_ENUM(NSUInteger, MKAnnotationViewDragState) {
	MKAnnotationViewDragStateNone = 0,
	MKAnnotationViewDragStateStarting,
	MKAnnotationViewDragStateDragging,
	MKAnnotationViewDragStateCanceling,
	MKAnnotationViewDragStateEnding,
} API_AVAILABLE(ios(4.0));
@interface MKAnnotationView : UIView
- (instancetype)initWithAnnotation:(nullable id<MKAnnotation>)annotation reuseIdentifier:(nullable NSString *)reuseIdentifier NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)aDecoder NS_DESIGNATED_INITIALIZER;
@property (nonatomic, readonly, nullable) NSString *reuseIdentifier;
- (void)prepareForReuse;
@property (nonatomic, strong, nullable) id<MKAnnotation> annotation;
@property (nonatomic, strong, nullable) UIImage *image;
@property (nonatomic) CGPoint centerOffset;
@property (nonatomic) CGPoint calloutOffset;
@property (nonatomic, getter=isEnabled) BOOL enabled;
@property (nonatomic, getter=isHighlighted) BOOL highlighted;
@property (nonatomic, getter=isSelected) BOOL selected;
- (void)setSelected:(BOOL)selected animated:(BOOL)animated;
@property (nonatomic) BOOL canShowCallout;
@property (strong, nonatomic, nullable) UIView *leftCalloutAccessoryView;
@property (strong, nonatomic, nullable) UIView *rightCalloutAccessoryView;
@property (nonatomic, getter=isDraggable) BOOL draggable API_AVAILABLE(ios(4.0));
@property (nonatomic) MKAnnotationViewDragState dragState API_AVAILABLE(ios(4.0));
- (void)setDragState:(MKAnnotationViewDragState)newDragState animated:(BOOL)animated API_AVAILABLE(ios(4.2));
@end
typedef NS_ENUM(NSUInteger, MKPinAnnotationColor) {
	MKPinAnnotationColorRed = 0,
	MKPinAnnotationColorGreen,
	MKPinAnnotationColorPurple,
} API_DEPRECATED_WITH_REPLACEMENT("MKPinAnnotationView.pinTintColor", ios(3.0, 9.0));
@interface MKPinAnnotationView : MKAnnotationView
+ (UIColor *)redPinColor API_AVAILABLE(ios(9.0));
+ (UIColor *)greenPinColor API_AVAILABLE(ios(9.0));
+ (UIColor *)purplePinColor API_AVAILABLE(ios(9.0));
@property (nonatomic, strong, null_resettable) UIColor *pinTintColor API_AVAILABLE(ios(9.0));
@property (nonatomic) BOOL animatesDrop;
@property (nonatomic) MKPinAnnotationColor pinColor API_DEPRECATED_WITH_REPLACEMENT("pinTintColor", ios(3.0, 9.0));
@end
NS_ASSUME_NONNULL_END
