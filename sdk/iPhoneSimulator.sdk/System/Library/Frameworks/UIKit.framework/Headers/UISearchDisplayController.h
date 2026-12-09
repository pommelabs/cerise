/* cerise: UISearchDisplayController, the search results controller that
   UISearchController replaced in iOS 8. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UILabel.h>
#import <UIKit/UITableView.h>
NS_ASSUME_NONNULL_BEGIN
@class UISearchBar, UITableView, UIViewController, UIPopoverController, UINavigationItem;
@protocol UISearchDisplayDelegate;
UIKIT_EXTERN API_DEPRECATED_WITH_REPLACEMENT("UISearchController", ios(3.0, 8.0))
@interface UISearchDisplayController : NSObject
- (instancetype)initWithSearchBar:(UISearchBar *)searchBar contentsController:(UIViewController *)viewController;
@property (nullable, nonatomic, assign) id<UISearchDisplayDelegate> delegate;
@property (nonatomic, getter=isActive) BOOL active;
- (void)setActive:(BOOL)visible animated:(BOOL)animated;
@property (nonatomic, readonly) UISearchBar *searchBar;
@property (nonatomic, readonly) UIViewController *searchContentsController;
@property (nonatomic, readonly) UITableView *searchResultsTableView;
@property (nullable, nonatomic, weak) id<UITableViewDataSource> searchResultsDataSource;
@property (nullable, nonatomic, weak) id<UITableViewDelegate> searchResultsDelegate;
@property (nullable, nonatomic, copy) NSString *searchResultsTitle API_AVAILABLE(ios(5.0));
@property (nonatomic, assign) BOOL displaysSearchBarInNavigationBar API_AVAILABLE(ios(7.0));
@property (nullable, nonatomic, readonly) UINavigationItem *navigationItem API_AVAILABLE(ios(7.0));
@end

API_DEPRECATED("Use UISearchControllerDelegate", ios(3.0, 8.0))
@protocol UISearchDisplayDelegate <NSObject>
@optional
- (void)searchDisplayControllerWillBeginSearch:(UISearchDisplayController *)controller;
- (void)searchDisplayControllerDidBeginSearch:(UISearchDisplayController *)controller;
- (void)searchDisplayControllerWillEndSearch:(UISearchDisplayController *)controller;
- (void)searchDisplayControllerDidEndSearch:(UISearchDisplayController *)controller;
- (void)searchDisplayController:(UISearchDisplayController *)controller didLoadSearchResultsTableView:(UITableView *)tableView;
- (void)searchDisplayController:(UISearchDisplayController *)controller willUnloadSearchResultsTableView:(UITableView *)tableView;
- (void)searchDisplayController:(UISearchDisplayController *)controller willShowSearchResultsTableView:(UITableView *)tableView;
- (void)searchDisplayController:(UISearchDisplayController *)controller didShowSearchResultsTableView:(UITableView *)tableView;
- (void)searchDisplayController:(UISearchDisplayController *)controller willHideSearchResultsTableView:(UITableView *)tableView;
- (void)searchDisplayController:(UISearchDisplayController *)controller didHideSearchResultsTableView:(UITableView *)tableView;
- (BOOL)searchDisplayController:(UISearchDisplayController *)controller shouldReloadTableForSearchString:(nullable NSString *)searchString;
- (BOOL)searchDisplayController:(UISearchDisplayController *)controller shouldReloadTableForSearchScope:(NSInteger)searchOption;
@end

@interface UIViewController (UISearchDisplayControllerSupport)
@property (nullable, nonatomic, readonly, strong) UISearchDisplayController *searchDisplayController API_DEPRECATED("", ios(3.0, 8.0));
@end
NS_ASSUME_NONNULL_END
