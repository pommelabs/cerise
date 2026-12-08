/* cerise: UISearchBar. */
#import <Foundation/Foundation.h>
#import <UIKit/UIView.h>
#import <UIKit/UIInterface.h>
#import <UIKit/UIBarCommon.h>
#import <UIKit/UIBarButtonItem.h>
#import <UIKit/UITextInputTraits.h>
#import <UIKit/UISearchTextField.h>
NS_ASSUME_NONNULL_BEGIN
@protocol UISearchBarDelegate;
typedef NS_ENUM(NSUInteger, UISearchBarIcon) {
    UISearchBarIconSearch,
    UISearchBarIconClear,
    UISearchBarIconBookmark,
    UISearchBarIconResultsList,
};
typedef NS_ENUM(NSUInteger, UISearchBarStyle) {
    UISearchBarStyleDefault,
    UISearchBarStyleProminent,
    UISearchBarStyleMinimal,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UISearchBar : UIView <UIBarPositioning, UITextInputTraits>
- (instancetype)init;
- (instancetype)initWithFrame:(CGRect)frame NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
@property (nonatomic) UIBarStyle barStyle;
@property (nullable, nonatomic, weak) id<UISearchBarDelegate> delegate;
@property (nullable, nonatomic, copy) NSString *text;
@property (nullable, nonatomic, copy) NSString *prompt;
@property (nullable, nonatomic, copy) NSString *placeholder;
@property (nonatomic) BOOL showsBookmarkButton;
@property (nonatomic, readonly) UISearchTextField *searchTextField API_AVAILABLE(ios(13.0));
@property (nonatomic) BOOL showsCancelButton;
- (void)setShowsCancelButton:(BOOL)showsCancelButton animated:(BOOL)animated;
@property (nonatomic) BOOL showsSearchResultsButton API_AVAILABLE(ios(3.2));
@property (nonatomic, getter=isSearchResultsButtonSelected) BOOL searchResultsButtonSelected API_AVAILABLE(ios(3.2));
@property (null_resettable, nonatomic, strong) UIColor *tintColor;
@property (nullable, nonatomic, strong) UIColor *barTintColor UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(7.0));
@property (nonatomic) UISearchBarStyle searchBarStyle API_AVAILABLE(ios(7.0));
@property (nonatomic, assign, getter=isTranslucent) BOOL translucent;
@property (nullable, nonatomic, copy) NSArray<NSString *> *scopeButtonTitles;
@property (nonatomic) NSInteger selectedScopeButtonIndex;
@property (nonatomic) BOOL showsScopeBar;
- (void)setShowsScope:(BOOL)show animated:(BOOL)animate;
@property (nonatomic, getter=isEnabled) BOOL enabled API_AVAILABLE(ios(16.4));
@property (nonatomic, getter=isLookToDictateEnabled) BOOL lookToDictateEnabled API_AVAILABLE(ios(17.0));
@property (nullable, nonatomic, readwrite, strong) UIView *inputAccessoryView;
@property (nullable, nonatomic, strong) UIImage *backgroundImage UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
@property (nullable, nonatomic, strong) UIImage *scopeBarBackgroundImage UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
- (void)setImage:(nullable UIImage *)iconImage forSearchBarIcon:(UISearchBarIcon)icon state:(UIControlState)state UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
- (nullable UIImage *)imageForSearchBarIcon:(UISearchBarIcon)icon state:(UIControlState)state UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
@property (nonatomic) UIOffset searchFieldBackgroundPositionAdjustment UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
@property (nonatomic) UIOffset searchTextPositionAdjustment UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
@end
NS_SWIFT_UI_ACTOR
@protocol UISearchBarDelegate <UIBarPositioningDelegate>
@optional
- (BOOL)searchBarShouldBeginEditing:(UISearchBar *)searchBar;
- (void)searchBarTextDidBeginEditing:(UISearchBar *)searchBar;
- (BOOL)searchBarShouldEndEditing:(UISearchBar *)searchBar;
- (void)searchBarTextDidEndEditing:(UISearchBar *)searchBar;
- (void)searchBar:(UISearchBar *)searchBar textDidChange:(NSString *)searchText;
- (BOOL)searchBar:(UISearchBar *)searchBar shouldChangeTextInRange:(NSRange)range replacementText:(NSString *)text;
- (void)searchBarSearchButtonClicked:(UISearchBar *)searchBar;
- (void)searchBarBookmarkButtonClicked:(UISearchBar *)searchBar;
- (void)searchBarCancelButtonClicked:(UISearchBar *)searchBar;
- (void)searchBarResultsListButtonClicked:(UISearchBar *)searchBar;
- (void)searchBar:(UISearchBar *)searchBar selectedScopeButtonIndexDidChange:(NSInteger)selectedScope;
@end
NS_ASSUME_NONNULL_END
