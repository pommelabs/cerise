/* cerise: UIVisualEffect. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class UITraitCollection;
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(8.0))
@interface UIVisualEffect : NSObject <NSCopying, NSSecureCoding>
+ (UIVisualEffect *)effectCompositedWithEffects:(nullable NSArray<UIVisualEffect *> *)effects;
@end
NS_ASSUME_NONNULL_END
