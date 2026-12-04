/* cerise: UITabBarController. */
#import <Foundation/Foundation.h>
#import <UIKit/UIViewController.h>
#import <UIKit/UITabBar.h>
#import <UIKit/UITab.h>
#import <UIKit/UITabAccessory.h>
#import <UIKit/UITabBarControllerSidebar.h>
#import <UIKit/UINavigationController.h>
#import <UIKit/UIViewControllerTransitioning.h>
NS_ASSUME_NONNULL_BEGIN
@protocol UITabBarControllerDelegate;
typedef NS_ENUM(NSInteger, UITabBarControllerMode) {
    UITabBarControllerModeAutomatic = 0,
    UITabBarControllerModeTabBar = 1,
    UITabBarControllerModeTabSidebar = 2,
} API_AVAILABLE(ios(18.0));
typedef NS_ENUM(NSInteger, UITabBarMinimizeBehavior) {
    UITabBarMinimizeBehaviorAutomatic = 0,
    UITabBarMinimizeBehaviorNever = 1,
    UITabBarMinimizeBehaviorOnScrollDown = 2,
    UITabBarMinimizeBehaviorOnScrollUp = 3,
} API_AVAILABLE(ios(26.0));
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UITabBarController : UIViewController <UITabBarDelegate, NSCoding>
@property (nullable, nonatomic, copy) NSArray<__kindof UIViewController *> *viewControllers;
- (void)setViewControllers:(nullable NSArray<__kindof UIViewController *> *)viewControllers animated:(BOOL)animated;
@property (nullable, nonatomic, assign) __kindof UIViewController *selectedViewController;
@property (nonatomic) NSUInteger selectedIndex;
@property (nonatomic, readonly) UINavigationController *moreNavigationController;
@property (nullable, nonatomic, copy) NSArray<__kindof UIViewController *> *customizableViewControllers;
@property (nonatomic, readonly) UITabBar *tabBar;
@property (nullable, nonatomic, weak) id<UITabBarControllerDelegate> delegate;
@property (nonatomic, readwrite, assign) UITabBarControllerMode mode API_AVAILABLE(ios(18.0));
@property (nonatomic, readonly, strong) UITabBarControllerSidebar *sidebar API_AVAILABLE(ios(18.0));
@property (nonatomic, readwrite, copy) NSArray<UITab *> *tabs API_AVAILABLE(ios(18.0));
- (void)setTabs:(NSArray<UITab *> *)tabs animated:(BOOL)animated API_AVAILABLE(ios(18.0));
@property (nonatomic, readwrite, strong, nullable) UITab *selectedTab API_AVAILABLE(ios(18.0));
- (nullable UITab *)tabForIdentifier:(NSString *)identifier API_AVAILABLE(ios(18.0));
@property (nonatomic, readwrite, copy, nullable) NSString *customizationIdentifier API_AVAILABLE(ios(18.0));
@property (nonatomic, readwrite, assign, getter=isTabBarHidden) BOOL tabBarHidden API_AVAILABLE(ios(18.0));
- (void)setTabBarHidden:(BOOL)hidden animated:(BOOL)animated API_AVAILABLE(ios(18.0));
@property (nonatomic, readwrite, assign) UITabBarMinimizeBehavior tabBarMinimizeBehavior API_AVAILABLE(ios(26.0));
@property (nonatomic, readwrite, strong, nullable) UITabAccessory *bottomAccessory API_AVAILABLE(ios(26.0));
- (void)setBottomAccessory:(nullable UITabAccessory *)bottomAccessory animated:(BOOL)animated API_AVAILABLE(ios(26.0));
@property (nonatomic, readwrite, copy, nullable) NSString *prominentTabIdentifier API_AVAILABLE(ios(27.0));
@property (nonatomic, readonly, strong) UILayoutGuide *contentLayoutGuide API_AVAILABLE(ios(26.0));
- (void)setProminentTabIdentifier:(nullable NSString *)prominentTabIdentifier animated:(BOOL)animated API_AVAILABLE(ios(27.0));
@end
NS_SWIFT_UI_ACTOR
@protocol UITabBarControllerDelegate <NSObject>
@optional
- (BOOL)tabBarController:(UITabBarController *)tabBarController shouldSelectViewController:(UIViewController *)viewController;
- (void)tabBarController:(UITabBarController *)tabBarController didSelectViewController:(UIViewController *)viewController;
- (BOOL)tabBarController:(UITabBarController *)tabBarController shouldSelectTab:(UITab *)tab API_AVAILABLE(ios(18.0));
- (void)tabBarController:(UITabBarController *)tabBarController didSelectTab:(UITab *)selectedTab previousTab:(nullable UITab *)previousTab API_AVAILABLE(ios(18.0));
- (void)tabBarController:(UITabBarController *)tabBarController willBeginCustomizingViewControllers:(NSArray<__kindof UIViewController *> *)viewControllers;
- (void)tabBarController:(UITabBarController *)tabBarController willEndCustomizingViewControllers:(NSArray<__kindof UIViewController *> *)viewControllers changed:(BOOL)changed;
- (void)tabBarController:(UITabBarController *)tabBarController didEndCustomizingViewControllers:(NSArray<__kindof UIViewController *> *)viewControllers changed:(BOOL)changed;
- (UIInterfaceOrientationMask)tabBarControllerSupportedInterfaceOrientations:(UITabBarController *)tabBarController;
- (UIInterfaceOrientation)tabBarControllerPreferredInterfaceOrientationForPresentation:(UITabBarController *)tabBarController;
- (nullable id <UIViewControllerInteractiveTransitioning>)tabBarController:(UITabBarController *)tabBarController interactionControllerForAnimationController:(id <UIViewControllerAnimatedTransitioning>)animationController;
- (nullable id <UIViewControllerAnimatedTransitioning>)tabBarController:(UITabBarController *)tabBarController animationControllerForTransitionFromViewController:(UIViewController *)fromVC toViewController:(UIViewController *)toVC;
@end
NS_ASSUME_NONNULL_END
