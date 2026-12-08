/* cerise: UITab, UISearchTab and UITabGroup. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIViewController.h>
#import <UIKit/UIAccessibility.h>
NS_ASSUME_NONNULL_BEGIN
@class UIImage, UITabBarController, UITabGroup;
typedef NS_ENUM(NSInteger, UITabPlacement) {
    UITabPlacementAutomatic = 0,
    UITabPlacementDefault = 1,
    UITabPlacementOptional = 1,
    UITabPlacementMovable = 2,
    UITabPlacementPinned = 3,
    UITabPlacementFixed = 4,
    UITabPlacementSidebarOnly = 5,
} API_AVAILABLE(ios(18.0));
UIKIT_EXTERN API_AVAILABLE(ios(18.0)) NS_SWIFT_UI_ACTOR
@interface UITab : NSObject <UIAccessibilityIdentification>
@property (nonatomic, readonly, copy) NSString *identifier;
@property (nonatomic, readwrite, copy) NSString *title;
@property (nonatomic, readwrite, copy, nullable) UIImage *image;
@property (nonatomic, readwrite, copy, nullable) NSString *subtitle;
@property (nonatomic, readwrite, copy, nullable) NSString *badgeValue;
@property (nonatomic, readwrite, assign) UITabPlacement preferredPlacement;
@property (nonatomic, readwrite, strong, nullable) id userInfo;
@property (nonatomic, readonly, weak, nullable) UITabGroup *parent;
@property (nonatomic, readonly, weak, nullable) UITabBarController *tabBarController;
@property (nonatomic, readwrite, assign, getter=isEnabled) BOOL enabled API_AVAILABLE(ios(18.4));
@property (nonatomic, readwrite, assign, getter=isHidden) BOOL hidden;
@property (nonatomic, readwrite, assign) BOOL allowsHiding;
@property (nonatomic, readonly, assign, getter=isHiddenByDefault) BOOL hiddenByDefault;
@property (nonatomic, readonly, strong) __kindof UIViewController *viewController;
@property (nullable, nonatomic, copy) NSString *accessibilityIdentifier;
- (instancetype)initWithTitle:(NSString *)title image:(nullable UIImage *)image identifier:(NSString *)identifier viewControllerProvider:(UIViewController * (^ _Nullable)(__kindof UITab *tab))viewControllerProvider NS_DESIGNATED_INITIALIZER;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
UIKIT_EXTERN API_AVAILABLE(ios(18.0)) NS_SWIFT_UI_ACTOR
@interface UISearchTab : UITab
@property (nonatomic, readwrite, assign) BOOL automaticallyActivatesSearch API_AVAILABLE(ios(26.0));
- (instancetype)initWithViewControllerProvider:(UIViewController * (^ _Nullable)(__kindof UITab *tab))viewControllerProvider;
@end
UIKIT_EXTERN API_AVAILABLE(ios(18.0)) NS_SWIFT_UI_ACTOR
@interface UITabGroup : UITab
@property (nonatomic, readwrite, copy) NSArray<UITab *> *children;
@property (nonatomic, readonly, strong, nullable) UITab *selectedChild;
- (instancetype)initWithTitle:(NSString *)title image:(nullable UIImage *)image identifier:(NSString *)identifier children:(NSArray<UITab *> *)children viewControllerProvider:(UIViewController * (^ _Nullable)(__kindof UITab *tab))viewControllerProvider NS_DESIGNATED_INITIALIZER;
- (nullable UITab *)tabForIdentifier:(NSString *)identifier;
@end
@interface UIViewController (UITab)
@property (nonatomic, readonly, strong, nullable) UITab *tab API_AVAILABLE(ios(18.0));
@end
NS_ASSUME_NONNULL_END
