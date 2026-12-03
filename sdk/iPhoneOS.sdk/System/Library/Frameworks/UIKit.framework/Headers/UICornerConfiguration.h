/* cerise: UICornerRadius and UICornerConfiguration, and UIView's corner
   configuration (iOS 26). Written from Apple's UIKit documentation. Swift
   sees both classes as the UIKit overlay's value types of the same names
   (UIKit.apinotes, SwiftBridge). */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIGeometry.h>
#import <UIKit/UIView.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(26.0))
@interface UICornerRadius : NSObject <NSCopying>
+ (instancetype)fixedRadius:(CGFloat)radius;
+ (instancetype)containerConcentricRadius;
+ (instancetype)containerConcentricRadiusWithMinimum:(CGFloat)minimum;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(26.0))
@interface UICornerConfiguration : NSObject <NSCopying>
+ (instancetype)configurationWithRadius:(UICornerRadius *)radius;
+ (instancetype)configurationWithTopLeftRadius:(nullable UICornerRadius *)topLeftRadius topRightRadius:(nullable UICornerRadius *)topRightRadius bottomLeftRadius:(nullable UICornerRadius *)bottomLeftRadius bottomRightRadius:(nullable UICornerRadius *)bottomRightRadius;
+ (instancetype)capsuleConfiguration;
+ (instancetype)capsuleConfigurationWithMaximumRadius:(CGFloat)maximumRadius;
+ (instancetype)configurationWithUniformRadius:(UICornerRadius *)radius;
+ (instancetype)configurationWithUniformTopRadius:(UICornerRadius *)topRadius uniformBottomRadius:(UICornerRadius *)bottomRadius;
+ (instancetype)configurationWithUniformLeftRadius:(UICornerRadius *)leftRadius uniformRightRadius:(UICornerRadius *)rightRadius;
+ (instancetype)configurationWithUniformTopRadius:(UICornerRadius *)topRadius bottomLeftRadius:(nullable UICornerRadius *)bottomLeftRadius bottomRightRadius:(nullable UICornerRadius *)bottomRightRadius;
+ (instancetype)configurationWithUniformBottomRadius:(UICornerRadius *)bottomRadius topLeftRadius:(nullable UICornerRadius *)topLeftRadius topRightRadius:(nullable UICornerRadius *)topRightRadius;
+ (instancetype)configurationWithUniformLeftRadius:(UICornerRadius *)leftRadius topRightRadius:(nullable UICornerRadius *)topRightRadius bottomRightRadius:(nullable UICornerRadius *)bottomRightRadius;
+ (instancetype)configurationWithUniformRightRadius:(UICornerRadius *)rightRadius topLeftRadius:(nullable UICornerRadius *)topLeftRadius bottomLeftRadius:(nullable UICornerRadius *)bottomLeftRadius;
@end

@interface UIView (UICornerConfiguration)
@property (nonatomic, copy) UICornerConfiguration *cornerConfiguration API_AVAILABLE(ios(26.0));
- (CGFloat)effectiveRadiusForCorner:(UIRectCorner)corner NS_SWIFT_NAME(effectiveRadius(corner:)) API_AVAILABLE(ios(26.0));
@end
NS_ASSUME_NONNULL_END
