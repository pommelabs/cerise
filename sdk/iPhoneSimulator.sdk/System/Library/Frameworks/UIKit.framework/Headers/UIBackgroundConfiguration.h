/* cerise: UIBackgroundConfiguration, the background of cells and other
   views. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIGeometry.h>
#import <UIKit/UIConfigurationState.h>
NS_ASSUME_NONNULL_BEGIN
@class UIColor, UIImage, UIView, UIVisualEffect;
UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.0))
@interface UIBackgroundConfiguration : NSObject <NSCopying, NSSecureCoding>
+ (instancetype)clearConfiguration;
+ (instancetype)listCellConfiguration API_AVAILABLE(ios(18.0));
+ (instancetype)listHeaderConfiguration API_AVAILABLE(ios(18.0));
+ (instancetype)listFooterConfiguration API_AVAILABLE(ios(18.0));
+ (instancetype)listPlainCellConfiguration API_DEPRECATED_WITH_REPLACEMENT("listCellConfiguration", ios(14.0, 18.0));
+ (instancetype)listGroupedCellConfiguration API_DEPRECATED_WITH_REPLACEMENT("listCellConfiguration", ios(14.0, 18.0));
+ (instancetype)listSidebarCellConfiguration API_DEPRECATED_WITH_REPLACEMENT("listCellConfiguration", ios(14.0, 18.0));
- (instancetype)updatedConfigurationForState:(id<UIConfigurationState>)state NS_SWIFT_NAME(updated(for:));
@property (nonatomic, strong, nullable) UIView *customView;
@property (nonatomic) CGFloat cornerRadius;
@property (nonatomic) NSDirectionalEdgeInsets backgroundInsets;
@property (nonatomic) NSDirectionalRectEdge edgesAddingLayoutMarginsToBackgroundInsets;
@property (nonatomic, strong, nullable) UIColor *backgroundColor;
@property (nonatomic, copy, nullable) UIConfigurationColorTransformer backgroundColorTransformer;
- (UIColor *)resolvedBackgroundColorForTintColor:(UIColor *)tintColor;
@property (nonatomic, copy, nullable) UIVisualEffect *visualEffect;
@property (nonatomic, strong, nullable) UIImage *image API_AVAILABLE(ios(15.0));
@property (nonatomic) UIViewContentMode imageContentMode API_AVAILABLE(ios(15.0));
@property (nonatomic, strong, nullable) UIColor *strokeColor;
@property (nonatomic, copy, nullable) UIConfigurationColorTransformer strokeColorTransformer;
- (UIColor *)resolvedStrokeColorForTintColor:(UIColor *)tintColor;
@property (nonatomic) CGFloat strokeWidth;
@property (nonatomic) CGFloat strokeOutset;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
