/* cerise: list layouts for collection views, which look like table views
   (Apple's UICollectionLayoutListConfiguration documentation). */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIGeometry.h>

NS_ASSUME_NONNULL_BEGIN

@class UIColor, UISwipeActionsConfiguration, UIListSeparatorConfiguration;

typedef NS_ENUM(NSInteger, UICollectionLayoutListAppearance) {
    UICollectionLayoutListAppearancePlain,
    UICollectionLayoutListAppearanceGrouped,
    UICollectionLayoutListAppearanceInsetGrouped,
    UICollectionLayoutListAppearanceSidebar,
    UICollectionLayoutListAppearanceSidebarPlain,
} NS_SWIFT_NAME(UICollectionLayoutListConfiguration.Appearance) API_AVAILABLE(ios(14.0));

typedef NS_ENUM(NSInteger, UICollectionLayoutListHeaderMode) {
    UICollectionLayoutListHeaderModeNone,
    UICollectionLayoutListHeaderModeSupplementary,
    UICollectionLayoutListHeaderModeFirstItemInSection,
} NS_SWIFT_NAME(UICollectionLayoutListConfiguration.HeaderMode) API_AVAILABLE(ios(14.0));

typedef NS_ENUM(NSInteger, UICollectionLayoutListFooterMode) {
    UICollectionLayoutListFooterModeNone,
    UICollectionLayoutListFooterModeSupplementary,
} NS_SWIFT_NAME(UICollectionLayoutListConfiguration.FooterMode) API_AVAILABLE(ios(14.0));

typedef UISwipeActionsConfiguration * _Nullable (^UICollectionLayoutListSwipeActionsConfigurationProvider)(NSIndexPath *indexPath) NS_SWIFT_NAME(UICollectionLayoutListConfiguration.SwipeActionsConfigurationProvider) API_AVAILABLE(ios(14.0));

typedef NS_ENUM(NSInteger, UIListSeparatorVisibility) {
    UIListSeparatorVisibilityAutomatic,
    UIListSeparatorVisibilityVisible,
    UIListSeparatorVisibilityHidden,
} NS_SWIFT_NAME(UIListSeparatorConfiguration.Visibility) API_AVAILABLE(ios(14.5));

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.5))
@interface UIListSeparatorConfiguration : NSObject <NSCopying, NSSecureCoding>
- (instancetype)initWithListAppearance:(UICollectionLayoutListAppearance)listAppearance;
@property (nonatomic) UIListSeparatorVisibility topSeparatorVisibility;
@property (nonatomic) UIListSeparatorVisibility bottomSeparatorVisibility;
@property (nonatomic) NSDirectionalEdgeInsets topSeparatorInsets;
@property (nonatomic) NSDirectionalEdgeInsets bottomSeparatorInsets;
@property (nonatomic, strong) UIColor *color;
@property (nonatomic, strong) UIColor *multipleSelectionColor;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

typedef UIListSeparatorConfiguration * _Nonnull (^UICollectionLayoutListItemSeparatorHandler)(NSIndexPath *indexPath, UIListSeparatorConfiguration *sectionSeparatorConfiguration) NS_SWIFT_NAME(UICollectionLayoutListConfiguration.ItemSeparatorHandler) API_AVAILABLE(ios(14.5));

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.0))
@interface UICollectionLayoutListConfiguration : NSObject <NSCopying>
- (instancetype)initWithAppearance:(UICollectionLayoutListAppearance)appearance;
@property (nonatomic, readonly) UICollectionLayoutListAppearance appearance;
@property (nonatomic) BOOL showsSeparators;
@property (nonatomic, copy) UIListSeparatorConfiguration *separatorConfiguration API_AVAILABLE(ios(14.5));
@property (nonatomic, copy, nullable) UICollectionLayoutListItemSeparatorHandler itemSeparatorHandler API_AVAILABLE(ios(14.5));
@property (nonatomic, strong, nullable) UIColor *backgroundColor;
@property (nonatomic, copy, nullable) UICollectionLayoutListSwipeActionsConfigurationProvider leadingSwipeActionsConfigurationProvider;
@property (nonatomic, copy, nullable) UICollectionLayoutListSwipeActionsConfigurationProvider trailingSwipeActionsConfigurationProvider;
@property (nonatomic) UICollectionLayoutListHeaderMode headerMode;
@property (nonatomic) UICollectionLayoutListFooterMode footerMode;
@property (nonatomic) CGFloat headerTopPadding API_AVAILABLE(ios(15.0));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

NS_ASSUME_NONNULL_END
