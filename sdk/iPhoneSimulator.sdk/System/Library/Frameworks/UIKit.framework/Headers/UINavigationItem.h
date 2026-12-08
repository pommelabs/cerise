/* cerise: UINavigationItem. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIInterface.h>
#import <UIKit/UIBarButtonItem.h>
#import <UIKit/UINavigationBarAppearance.h>
#import <UIKit/UIBarMinimization.h>
NS_ASSUME_NONNULL_BEGIN
@class UIView, UIImage, UISearchController, UIMenu, UIDeferredMenuElement;
typedef NS_ENUM(NSInteger, UINavigationItemLargeTitleDisplayMode) {
    UINavigationItemLargeTitleDisplayModeAutomatic,
    UINavigationItemLargeTitleDisplayModeAlways,
    UINavigationItemLargeTitleDisplayModeNever,
    UINavigationItemLargeTitleDisplayModeInline API_AVAILABLE(ios(17.0)),
};
typedef NS_ENUM(NSInteger, UINavigationItemBackButtonDisplayMode) {
    UINavigationItemBackButtonDisplayModeDefault = 0,
    UINavigationItemBackButtonDisplayModeGeneric = 1,
    UINavigationItemBackButtonDisplayModeMinimal = 2,
};
typedef NS_ENUM(NSInteger, UINavigationItemSearchBarPlacement) {
    UINavigationItemSearchBarPlacementAutomatic = 0,
    UINavigationItemSearchBarPlacementInline = 1,
    UINavigationItemSearchBarPlacementStacked = 2,
    UINavigationItemSearchBarPlacementIntegrated API_AVAILABLE(ios(26.0)) = 3,
    UINavigationItemSearchBarPlacementIntegratedCentered API_AVAILABLE(ios(26.0)) = 4,
    UINavigationItemSearchBarPlacementIntegratedButton API_AVAILABLE(ios(26.0)) = 5,
};
typedef NS_ENUM(NSInteger, UINavigationItemStyle) {
    UINavigationItemStyleNavigator,
    UINavigationItemStyleBrowser,
    UINavigationItemStyleEditor,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UINavigationItem : NSObject <NSCoding>
- (instancetype)initWithTitle:(NSString *)title NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
- (instancetype)init;
@property (nullable, nonatomic, copy) NSString *title;
@property (nullable, nonatomic, strong) UIView *titleView;
@property (nullable, nonatomic, copy) NSString *subtitle API_AVAILABLE(ios(26.0));
@property (nullable, nonatomic, strong) UIView *subtitleView API_AVAILABLE(ios(26.0));
@property (nullable, nonatomic, copy) NSString *largeTitle API_AVAILABLE(ios(26.0));
@property (nullable, nonatomic, copy) NSString *largeSubtitle API_AVAILABLE(ios(26.0));
@property (nullable, nonatomic, strong) UIView *largeSubtitleView API_AVAILABLE(ios(26.0));
@property (nullable, nonatomic, copy) NSString *prompt;
@property (nullable, nonatomic, strong) UIBarButtonItem *backBarButtonItem;
@property (nullable, nonatomic, copy) NSString *backButtonTitle API_AVAILABLE(ios(11.0));
@property (nonatomic, assign) BOOL hidesBackButton;
- (void)setHidesBackButton:(BOOL)hidesBackButton animated:(BOOL)animated;
@property (nonatomic, assign) UINavigationItemBackButtonDisplayMode backButtonDisplayMode API_AVAILABLE(ios(14.0));
@property (nullable, nonatomic, copy) UIAction *backAction API_AVAILABLE(ios(16.0));
@property (nullable, nonatomic, copy) NSArray<UIBarButtonItem *> *leftBarButtonItems API_AVAILABLE(ios(5.0));
@property (nullable, nonatomic, copy) NSArray<UIBarButtonItem *> *rightBarButtonItems API_AVAILABLE(ios(5.0));
- (void)setLeftBarButtonItems:(nullable NSArray<UIBarButtonItem *> *)items animated:(BOOL)animated API_AVAILABLE(ios(5.0));
- (void)setRightBarButtonItems:(nullable NSArray<UIBarButtonItem *> *)items animated:(BOOL)animated API_AVAILABLE(ios(5.0));
@property (nonatomic) BOOL leftItemsSupplementBackButton API_AVAILABLE(ios(5.0));
@property (nullable, nonatomic, strong) UIBarButtonItem *leftBarButtonItem;
@property (nullable, nonatomic, strong) UIBarButtonItem *rightBarButtonItem;
- (void)setLeftBarButtonItem:(nullable UIBarButtonItem *)item animated:(BOOL)animated;
- (void)setRightBarButtonItem:(nullable UIBarButtonItem *)item animated:(BOOL)animated;
@property (nonatomic, copy) NSArray<UIBarButtonItemGroup *> *leadingItemGroups API_AVAILABLE(ios(16.0));
@property (nonatomic, copy) NSArray<UIBarButtonItemGroup *> *centerItemGroups API_AVAILABLE(ios(16.0));
@property (nonatomic, copy) NSArray<UIBarButtonItemGroup *> *trailingItemGroups API_AVAILABLE(ios(16.0));
@property (nonatomic, readwrite, assign) UINavigationItemStyle style API_AVAILABLE(ios(16.0));
@property (nonatomic, readwrite, assign) UINavigationItemLargeTitleDisplayMode largeTitleDisplayMode API_AVAILABLE(ios(11.0));
@property (nullable, nonatomic, readwrite, strong) UISearchController *searchController API_AVAILABLE(ios(11.0));
@property (nonatomic, readwrite, assign) BOOL hidesSearchBarWhenScrolling API_AVAILABLE(ios(11.0));
@property (nonatomic, readwrite, assign) UINavigationItemSearchBarPlacement preferredSearchBarPlacement API_AVAILABLE(ios(16.0));
@property (nonatomic, readonly, assign) UINavigationItemSearchBarPlacement searchBarPlacement API_AVAILABLE(ios(16.0));
@property (nonatomic, readwrite, assign) BOOL searchBarPlacementAllowsToolbarIntegration API_AVAILABLE(ios(26.0));
@property (nonatomic, readonly, strong) UIBarButtonItem *searchBarPlacementBarButtonItem API_AVAILABLE(ios(26.0));
@property (nonatomic, readwrite, assign) BOOL searchBarPlacementAllowsExternalIntegration API_AVAILABLE(ios(26.0));
@property (nonatomic, readwrite, copy, nullable) UINavigationBarAppearance *standardAppearance API_AVAILABLE(ios(13.0));
@property (nonatomic, readwrite, copy, nullable) UINavigationBarAppearance *compactAppearance API_AVAILABLE(ios(13.0));
@property (nonatomic, readwrite, copy, nullable) UINavigationBarAppearance *scrollEdgeAppearance API_AVAILABLE(ios(13.0));
@property (nonatomic, readwrite, copy, nullable) UINavigationBarAppearance *compactScrollEdgeAppearance API_AVAILABLE(ios(15.0));
@property (nonatomic, readwrite, copy, nullable) UIBarMinimization *navigationBarMinimization API_AVAILABLE(ios(27.0));
@property (nonatomic, strong, nullable) UIDeferredMenuElement *additionalOverflowItems API_AVAILABLE(ios(16.0));
@end
NS_ASSUME_NONNULL_END
