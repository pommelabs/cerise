/* cerise: UIGlassEffect and UIGlassContainerEffect, the Liquid Glass
   effects (iOS 26). Written from Apple's UIKit documentation. The raw values
   of UIGlassEffectStyle aren't documented; these follow the declaration
   order (regular, then clear). */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIVisualEffect.h>
NS_ASSUME_NONNULL_BEGIN
@class UIColor;
typedef NS_ENUM(NSInteger, UIGlassEffectStyle) {
    UIGlassEffectStyleRegular,
    UIGlassEffectStyleClear,
} NS_SWIFT_NAME(UIGlassEffect.Style) API_AVAILABLE(ios(26.0));

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(26.0))
@interface UIGlassEffect : UIVisualEffect
+ (UIGlassEffect *)effectWithStyle:(UIGlassEffectStyle)style;
@property (nonatomic, getter=isInteractive) BOOL interactive;
@property (nonatomic, copy, nullable) UIColor *tintColor;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(26.0))
@interface UIGlassContainerEffect : UIVisualEffect
@property (nonatomic) CGFloat spacing;
@end
NS_ASSUME_NONNULL_END
