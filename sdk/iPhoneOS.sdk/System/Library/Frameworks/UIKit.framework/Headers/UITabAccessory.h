/* cerise: UITabAccessory. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIView.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, UITabAccessoryEnvironment) {
    UITabAccessoryEnvironmentUnspecified = 0,
    UITabAccessoryEnvironmentNone = 1,
    UITabAccessoryEnvironmentRegular = 2,
    UITabAccessoryEnvironmentInline = 3,
} API_AVAILABLE(ios(26.0));
UIKIT_EXTERN API_AVAILABLE(ios(26.0)) NS_SWIFT_UI_ACTOR
@interface UITabAccessory : NSObject
@property (nonatomic, readonly, strong) UIView *contentView;
- (instancetype)initWithContentView:(UIView *)contentView NS_DESIGNATED_INITIALIZER;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
