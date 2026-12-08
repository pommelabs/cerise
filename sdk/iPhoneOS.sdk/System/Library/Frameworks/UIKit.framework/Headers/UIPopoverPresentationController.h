/* cerise: UIPopoverPresentationController, which shows a presented view
   controller in a popover anchored to a view, rect or bar button item. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIGeometry.h>
#import <UIKit/UIPresentationController.h>
#import <UIKit/UIPopoverSupport.h>
#import <UIKit/UIView.h>
#import <UIKit/UIBarButtonItem.h>
NS_ASSUME_NONNULL_BEGIN
@class UIPopoverPresentationController, UIBarButtonItem, UIColor, UIView;
/* Something a popover can point at: a view or a bar button item (iOS 16). */
API_AVAILABLE(ios(16.0)) NS_SWIFT_UI_ACTOR
@protocol UIPopoverPresentationControllerSourceItem <NSObject>
@optional
- (CGRect)frameInView:(UIView *)referenceView NS_SWIFT_NAME(frame(in:)) API_AVAILABLE(ios(17.0));
@end
NS_SWIFT_UI_ACTOR
@protocol UIPopoverPresentationControllerDelegate <UIAdaptivePresentationControllerDelegate>
@optional
- (void)prepareForPopoverPresentation:(UIPopoverPresentationController *)popoverPresentationController;
- (void)popoverPresentationController:(UIPopoverPresentationController *)popoverPresentationController willRepositionPopoverToRect:(inout CGRect *)rect inView:(inout UIView * _Nonnull * _Nonnull)view;
- (BOOL)popoverPresentationControllerShouldDismissPopover:(UIPopoverPresentationController *)popoverPresentationController API_DEPRECATED("", ios(8.0, 13.0));
- (void)popoverPresentationControllerDidDismissPopover:(UIPopoverPresentationController *)popoverPresentationController API_DEPRECATED("", ios(8.0, 13.0));
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(8.0))
@interface UIPopoverPresentationController : UIPresentationController
@property (nullable, nonatomic, weak) id<UIPopoverPresentationControllerDelegate> delegate;
@property (nonatomic) UIPopoverArrowDirection permittedArrowDirections;
@property (nullable, nonatomic, strong) UIView *sourceView;
@property (nonatomic) CGRect sourceRect;
@property (nullable, nonatomic, strong) id<UIPopoverPresentationControllerSourceItem> sourceItem API_AVAILABLE(ios(16.0));
@property (nonatomic) BOOL canOverlapSourceViewRect API_AVAILABLE(ios(9.0));
@property (nullable, nonatomic, strong) UIBarButtonItem *barButtonItem;
@property (nonatomic, readonly) UIPopoverArrowDirection arrowDirection;
@property (nullable, nonatomic, copy) NSArray<__kindof UIView *> *passthroughViews;
@property (nullable, nonatomic, copy) UIColor *backgroundColor;
@property (nonatomic) UIEdgeInsets popoverLayoutMargins;
@property (nullable, nonatomic, strong) Class popoverBackgroundViewClass;
@end
API_AVAILABLE(ios(16.0))
@interface UIView (UIPopoverPresentationControllerSourceItem) <UIPopoverPresentationControllerSourceItem>
@end
API_AVAILABLE(ios(16.0))
@interface UIBarButtonItem (UIPopoverPresentationControllerSourceItem) <UIPopoverPresentationControllerSourceItem>
@end
NS_ASSUME_NONNULL_END
