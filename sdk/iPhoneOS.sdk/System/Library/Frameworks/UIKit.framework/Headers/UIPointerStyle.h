/* cerise: UIPointerStyle, effects and shapes. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UITargetedPreview.h>
#import <UIKit/UIBezierPath.h>
NS_ASSUME_NONNULL_BEGIN
@class UIPointerEffect, UIPointerShape;
typedef NS_ENUM(NSInteger, UIPointerEffectTintMode) {
    UIPointerEffectTintModeNone = 0,
    UIPointerEffectTintModeOverlay,
    UIPointerEffectTintModeUnderlay,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.4))
@interface UIPointerStyle : NSObject <NSCopying>
+ (instancetype)styleWithEffect:(UIPointerEffect *)effect shape:(nullable UIPointerShape *)shape;
+ (instancetype)styleWithShape:(UIPointerShape *)shape constrainedAxes:(UIAxis)axes;
+ (instancetype)hiddenPointerStyle;
+ (instancetype)systemPointerStyle API_AVAILABLE(ios(15.0));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIPointerEffect : NSObject <NSCopying>
@property (nonatomic, readonly, copy) UITargetedPreview *preview;
+ (instancetype)effectWithPreview:(UITargetedPreview *)preview;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.4))
@interface UIPointerHighlightEffect : UIPointerEffect
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.4))
@interface UIPointerLiftEffect : UIPointerEffect
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.4))
@interface UIPointerHoverEffect : UIPointerEffect
@property (nonatomic) UIPointerEffectTintMode preferredTintMode;
@property (nonatomic) BOOL prefersShadow;
@property (nonatomic) BOOL prefersScaledContent;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIPointerShape : NSObject <NSCopying>
+ (instancetype)shapeWithPath:(UIBezierPath *)path;
+ (instancetype)shapeWithRoundedRect:(CGRect)rect;
+ (instancetype)shapeWithRoundedRect:(CGRect)rect cornerRadius:(CGFloat)cornerRadius;
+ (instancetype)beamWithPreferredLength:(CGFloat)length axis:(UIAxis)axis;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
