/* cerise: UIBarMinimization. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, UIBarMinimizationBehavior) {
    UIBarMinimizationBehaviorAutomatic = 0,
    UIBarMinimizationBehaviorNever = 1,
} API_AVAILABLE(ios(27.0));
UIKIT_EXTERN API_AVAILABLE(ios(27.0)) NS_SWIFT_UI_ACTOR
@interface UIBarMinimization : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, assign) UIBarMinimizationBehavior minimizationBehavior;
@end
NS_ASSUME_NONNULL_END
