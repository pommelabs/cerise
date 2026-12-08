/* cerise: UIPopoverController, the iPad popover API that view controller
   presentation replaced. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIGeometry.h>
#import <UIKit/UIViewController.h>
#import <UIKit/UIPopoverSupport.h>
NS_ASSUME_NONNULL_BEGIN
@class UIBarButtonItem, UIColor, UIView, UIPopoverController;
API_DEPRECATED("Use UIPopoverPresentationController", ios(3.2, 9.0))
@protocol UIPopoverControllerDelegate <NSObject>
@optional
- (void)popoverController:(UIPopoverController *)popoverController willRepositionPopoverToRect:(inout CGRect *)rect inView:(inout UIView * _Nonnull * _Nonnull)view;
- (BOOL)popoverControllerShouldDismissPopover:(UIPopoverController *)popoverController;
- (void)popoverControllerDidDismissPopover:(UIPopoverController *)popoverController;
@end
UIKIT_EXTERN API_DEPRECATED("Use UIPopoverPresentationController", ios(3.2, 9.0))
API_AVAILABLE(ios(3.2))
@interface UIPopoverController : NSObject <UIAppearanceContainer>
- (instancetype)initWithContentViewController:(UIViewController *)viewController;
@property (nullable, nonatomic, weak) id<UIPopoverControllerDelegate> delegate;
@property (nonatomic, strong) UIViewController *contentViewController;
- (void)setContentViewController:(UIViewController *)viewController animated:(BOOL)animated;
@property (nonatomic) CGSize popoverContentSize;
- (void)setPopoverContentSize:(CGSize)size animated:(BOOL)animated;
@property (nonatomic, readonly, getter=isPopoverVisible) BOOL popoverVisible;
@property (nonatomic, readonly) UIPopoverArrowDirection popoverArrowDirection;
@property (nullable, nonatomic, copy) NSArray<__kindof UIView *> *passthroughViews;
- (void)presentPopoverFromRect:(CGRect)rect inView:(UIView *)view permittedArrowDirections:(UIPopoverArrowDirection)arrowDirections animated:(BOOL)animated;
- (void)presentPopoverFromBarButtonItem:(UIBarButtonItem *)item permittedArrowDirections:(UIPopoverArrowDirection)arrowDirections animated:(BOOL)animated;
- (void)dismissPopoverAnimated:(BOOL)animated;
@property (nullable, nonatomic, copy) UIColor *backgroundColor API_AVAILABLE(ios(7.0));
@property (nonatomic) UIEdgeInsets popoverLayoutMargins API_AVAILABLE(ios(5.0));
@end
NS_ASSUME_NONNULL_END
