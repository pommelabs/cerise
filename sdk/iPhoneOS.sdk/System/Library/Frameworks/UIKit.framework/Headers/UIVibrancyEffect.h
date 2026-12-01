/* cerise: UIVibrancyEffect. */
#import <Foundation/Foundation.h>
#import <UIKit/UIVisualEffect.h>
#import <UIKit/UIBlurEffect.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSInteger UIVibrancyEffectStyle; /* enumerators await measurement */
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIVibrancyEffect : UIVisualEffect
+ (UIVibrancyEffect *)effectForBlurEffect:(UIBlurEffect *)blurEffect;
+ (UIVibrancyEffect *)effectForBlurEffect:(UIBlurEffect *)blurEffect style:(UIVibrancyEffectStyle)style;
@end
NS_ASSUME_NONNULL_END
