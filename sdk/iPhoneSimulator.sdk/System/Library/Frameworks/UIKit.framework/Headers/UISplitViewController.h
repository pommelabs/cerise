/* cerise: UISplitViewController (core). */
#import <Foundation/Foundation.h>
#import <UIKit/UIViewController.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, UISplitViewControllerStyle) {
    UISplitViewControllerStyleUnspecified = 0,
    UISplitViewControllerStyleDoubleColumn = 1,
    UISplitViewControllerStyleTripleColumn = 2,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UISplitViewController : UIViewController
- (instancetype)initWithStyle:(UISplitViewControllerStyle)style NS_DESIGNATED_INITIALIZER;
@property (nonatomic, readonly) UISplitViewControllerStyle style;
@property (nonatomic, copy) NSArray<__kindof UIViewController *> *viewControllers;
@property (nonatomic, readonly, getter=isCollapsed) BOOL collapsed;
@end
NS_ASSUME_NONNULL_END
