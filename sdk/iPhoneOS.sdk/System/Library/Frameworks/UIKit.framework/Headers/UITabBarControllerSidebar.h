/* cerise: UITabBarControllerSidebar. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIView.h>
#import <UIKit/UIConfigurationState.h>
NS_ASSUME_NONNULL_BEGIN
@class UITabBarController, UITab;
@protocol UITabBarControllerSidebarDelegate;
typedef NS_ENUM(NSInteger, UITabBarControllerSidebarPlacement) {
    UITabBarControllerSidebarPlacementAutomatic = 0,
    UITabBarControllerSidebarPlacementSidebar = 1,
    UITabBarControllerSidebarPlacementTabBar = 2,
} API_AVAILABLE(ios(26.0));
/* The documentation lists the layouts in this order but gives no raw
   values. */
typedef NS_ENUM(NSInteger, UITabBarControllerSidebarLayout) {
    UITabBarControllerSidebarLayoutAutomatic = 0,
    UITabBarControllerSidebarLayoutOverlap = 1,
    UITabBarControllerSidebarLayoutTile = 2,
} API_AVAILABLE(ios(18.0));
UIKIT_EXTERN API_AVAILABLE(ios(18.0)) NS_SWIFT_UI_ACTOR
@interface UITabBarControllerSidebar : NSObject
@property (nonatomic, weak, nullable) id<UITabBarControllerSidebarDelegate> delegate;
@property (nonatomic, readwrite, assign, getter=isHidden) BOOL hidden;
@property (nonatomic, readonly, getter=isAvailable) BOOL available;
@property (nonatomic) UITabBarControllerSidebarLayout preferredLayout;
@property (nonatomic, strong, nullable) UIView *bottomBarView;
@property (nonatomic, copy, nullable) id<UIContentConfiguration> headerContentConfiguration;
@property (nonatomic, copy, nullable) id<UIContentConfiguration> footerContentConfiguration;
@property (nonatomic, readwrite, assign) UITabBarControllerSidebarPlacement preferredPlacement API_AVAILABLE(ios(26.0));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(18.0))
@protocol UITabBarControllerSidebarAnimating <NSObject>
- (void)addAnimations:(void (^)(void))animations;
- (void)addCompletion:(void (^)(void))completion;
@end
NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(18.0))
@protocol UITabBarControllerSidebarDelegate <NSObject>
@optional
- (void)tabBarController:(UITabBarController *)tabBarController sidebarVisibilityWillChange:(UITabBarControllerSidebar *)sidebar animator:(id<UITabBarControllerSidebarAnimating>)animator;
@end
NS_ASSUME_NONNULL_END
