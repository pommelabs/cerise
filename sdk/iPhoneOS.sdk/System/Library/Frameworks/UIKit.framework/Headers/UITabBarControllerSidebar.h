/* cerise: UITabBarControllerSidebar. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIView.h>
NS_ASSUME_NONNULL_BEGIN
@class UITabBarController, UITab;
@protocol UITabBarControllerSidebarDelegate;
typedef NS_ENUM(NSInteger, UITabBarControllerSidebarPlacement) {
    UITabBarControllerSidebarPlacementAutomatic = 0,
    UITabBarControllerSidebarPlacementSidebar = 1,
    UITabBarControllerSidebarPlacementTabBar = 2,
} API_AVAILABLE(ios(26.0));
UIKIT_EXTERN API_AVAILABLE(ios(18.0)) NS_SWIFT_UI_ACTOR
@interface UITabBarControllerSidebar : NSObject
@property (nonatomic, weak, nullable) id<UITabBarControllerSidebarDelegate> delegate;
@property (nonatomic, readwrite, assign, getter=isHidden) BOOL hidden;
@property (nonatomic, readwrite, assign) UITabBarControllerSidebarPlacement preferredPlacement API_AVAILABLE(ios(26.0));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(18.0))
@protocol UITabBarControllerSidebarDelegate <NSObject>
@end
NS_ASSUME_NONNULL_END
