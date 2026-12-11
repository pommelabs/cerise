/* cerise: UIVibrancyEffect. */
#import <Foundation/Foundation.h>
#import <UIKit/UIVisualEffect.h>
#import <UIKit/UIBlurEffect.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, UIVibrancyEffectStyle) {
    UIVibrancyEffectStyleLabel = 0,
    UIVibrancyEffectStyleSecondaryLabel = 1,
    UIVibrancyEffectStyleTertiaryLabel = 2,
    UIVibrancyEffectStyleQuaternaryLabel = 3,
    UIVibrancyEffectStyleFill = 4,
    UIVibrancyEffectStyleSecondaryFill = 5,
    UIVibrancyEffectStyleTertiaryFill = 6,
    UIVibrancyEffectStyleSeparator = 7,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(8.0))
@interface UIVibrancyEffect : UIVisualEffect
+ (UIVibrancyEffect *)effectForBlurEffect:(UIBlurEffect *)blurEffect NS_SWIFT_NAME(init(blurEffect:));
+ (UIVibrancyEffect *)effectForBlurEffect:(UIBlurEffect *)blurEffect style:(UIVibrancyEffectStyle)style NS_SWIFT_NAME(init(blurEffect:style:)) API_AVAILABLE(ios(13.0));
@end
NS_ASSUME_NONNULL_END
