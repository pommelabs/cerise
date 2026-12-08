/* cerise: UITabBarAppearance. */
#import <UIKit/UIBarAppearance.h>
#import <UIKit/UIControl.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, UITabBarItemPositioning) {
    UITabBarItemPositioningAutomatic,
    UITabBarItemPositioningFill,
    UITabBarItemPositioningCentered,
};
typedef NS_ENUM(NSInteger, UITabBarItemAppearanceStyle) {
    UITabBarItemAppearanceStyleStacked,
    UITabBarItemAppearanceStyleInline,
    UITabBarItemAppearanceStyleCompactInline,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.0))
@interface UITabBarItemStateAppearance : NSObject
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@property (nonatomic, readwrite, copy) NSDictionary<NSAttributedStringKey, id> *titleTextAttributes;
@property (nonatomic, readwrite, assign) UIOffset titlePositionAdjustment;
@property (nonatomic, readwrite, strong, nullable) UIColor *iconColor;
@property (nonatomic, readwrite, assign) UIOffset badgePositionAdjustment;
@property (nonatomic, readwrite, strong, nullable) UIColor *badgeBackgroundColor;
@property (nonatomic, readwrite, copy) NSDictionary<NSAttributedStringKey, id> *badgeTextAttributes;
@property (nonatomic, readwrite, assign) UIOffset badgeTitlePositionAdjustment;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.0))
@interface UITabBarItemAppearance : NSObject <NSCopying, NSSecureCoding>
- (instancetype)init;
- (instancetype)initWithStyle:(UITabBarItemAppearanceStyle)style NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
- (instancetype)copy;
- (void)configureWithDefaultForStyle:(UITabBarItemAppearanceStyle)style;
@property (nonatomic, readonly, strong) UITabBarItemStateAppearance *normal;
@property (nonatomic, readonly, strong) UITabBarItemStateAppearance *selected;
@property (nonatomic, readonly, strong) UITabBarItemStateAppearance *disabled;
@property (nonatomic, readonly, strong) UITabBarItemStateAppearance *focused;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.0))
@interface UITabBarAppearance : UIBarAppearance
@property (nonatomic, readwrite, copy) UITabBarItemAppearance *stackedLayoutAppearance;
@property (nonatomic, readwrite, copy) UITabBarItemAppearance *inlineLayoutAppearance;
@property (nonatomic, readwrite, copy) UITabBarItemAppearance *compactInlineLayoutAppearance;
@property (nonatomic, readwrite, strong, nullable) UIColor *selectionIndicatorTintColor;
@property (nonatomic, readwrite, strong, nullable) UIImage *selectionIndicatorImage;
@property (nonatomic, readwrite, assign) UITabBarItemPositioning stackedItemPositioning;
@property (nonatomic, readwrite, assign) CGFloat stackedItemWidth;
@property (nonatomic, readwrite, assign) CGFloat stackedItemSpacing;
@end
NS_ASSUME_NONNULL_END
