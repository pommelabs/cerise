/* cerise: UIActivityViewController, the share sheet. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIViewController.h>
#import <UIKit/UIActivity.h>
#import <UIKit/UIActivityItemProvider.h>
NS_ASSUME_NONNULL_BEGIN
typedef void (^UIActivityViewControllerCompletionWithItemsHandler)(UIActivityType _Nullable activityType, BOOL completed, NSArray * _Nullable returnedItems, NSError * _Nullable activityError);
typedef void (^UIActivityViewControllerCompletionHandler)(UIActivityType _Nullable activityType, BOOL completed) API_DEPRECATED("Use completionWithItemsHandler", ios(6.0, 8.0));
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(6.0))
@interface UIActivityViewController : UIViewController
- (instancetype)initWithNibName:(nullable NSString *)nibNameOrNil bundle:(nullable NSBundle *)nibBundleOrNil NS_UNAVAILABLE;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_UNAVAILABLE;
- (instancetype)initWithActivityItems:(NSArray *)activityItems applicationActivities:(nullable NSArray<__kindof UIActivity *> *)applicationActivities NS_DESIGNATED_INITIALIZER;
@property (nullable, nonatomic, copy) UIActivityViewControllerCompletionHandler completionHandler API_DEPRECATED("Use completionWithItemsHandler", ios(6.0, 8.0));
@property (nullable, nonatomic, copy) UIActivityViewControllerCompletionWithItemsHandler completionWithItemsHandler API_AVAILABLE(ios(8.0));
@property (nullable, nonatomic, copy) NSArray<UIActivityType> *excludedActivityTypes;
@property (nonatomic) BOOL allowsProminentActivity API_AVAILABLE(ios(15.4));
@end
NS_ASSUME_NONNULL_END
