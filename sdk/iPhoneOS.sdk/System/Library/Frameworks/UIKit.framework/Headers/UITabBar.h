/* cerise: UITabBar. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIView.h>
#import <UIKit/UIInterface.h>
#import <UIKit/UITabBarItem.h>
#import <UIKit/UITabBarAppearance.h>
NS_ASSUME_NONNULL_BEGIN
@protocol UITabBarDelegate;
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UITabBar : UIView
@property (nullable, nonatomic, weak) id<UITabBarDelegate> delegate;
@property (nullable, nonatomic, copy) NSArray<UITabBarItem *> *items;
@property (nullable, nonatomic, weak) UITabBarItem *selectedItem;
- (void)setItems:(nullable NSArray<UITabBarItem *> *)items animated:(BOOL)animated;
@property (null_resettable, nonatomic, strong) UIColor *tintColor API_AVAILABLE(ios(5.0));
@property (nullable, nonatomic, strong) UIColor *barTintColor UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(7.0));
@property (nonatomic, readwrite, copy, nullable) UIColor *unselectedItemTintColor UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(10.0));
@property (nullable, nonatomic, strong) UIImage *backgroundImage UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
@property (nullable, nonatomic, strong) UIImage *selectionIndicatorImage UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
@property (nullable, nonatomic, strong) UIImage *shadowImage UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(6.0));
@property (nonatomic) UITabBarItemPositioning itemPositioning UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(7.0));
@property (nonatomic) CGFloat itemWidth UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(7.0));
@property (nonatomic) CGFloat itemSpacing UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(7.0));
@property (nonatomic) UIBarStyle barStyle UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(7.0));
@property (nonatomic, getter=isTranslucent) BOOL translucent API_AVAILABLE(ios(7.0));
@property (nonatomic, readwrite, copy) UITabBarAppearance *standardAppearance UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(13.0));
@property (nonatomic, readwrite, copy, nullable) UITabBarAppearance *scrollEdgeAppearance UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(15.0));
@end
NS_SWIFT_UI_ACTOR
@protocol UITabBarDelegate <NSObject>
@optional
- (void)tabBar:(UITabBar *)tabBar didSelectItem:(UITabBarItem *)item;
@end
NS_ASSUME_NONNULL_END
