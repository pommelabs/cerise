/* cerise: UIArrangementViewController and its arrangements (iOS 27.1).
 * From Apple's public documentation. The documentation lists the placement
 * cases in this order but gives no raw values. */
#import <Foundation/Foundation.h>
#import <UIKit/UIViewController.h>
#import <UIKit/UIGeometry.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, UIArrangementViewControllerViewPlacement) {
    UIArrangementViewControllerViewPlacementNone,
    UIArrangementViewControllerViewPlacementPrimary,
    UIArrangementViewControllerViewPlacementSecondary,
} API_AVAILABLE(ios(27.1));

API_AVAILABLE(ios(27.1))
@interface UIArrangement : NSObject <NSCopying>
@end

API_AVAILABLE(ios(27.1))
@interface UISplitArrangementViewProperties : NSObject <NSCopying>
- (instancetype)init;
@property (nonatomic) CGFloat layoutPriority;
@end

API_AVAILABLE(ios(27.1))
@interface UISplitArrangement : UIArrangement
+ (instancetype)splitArrangement;
@property (nonatomic) UIAxis axes;
@property (nonatomic, copy, readonly) UISplitArrangementViewProperties *defaultViewProperties;
- (void)setViewProperties:(UISplitArrangementViewProperties *)viewProperties
             forPlacement:(UIArrangementViewControllerViewPlacement)placement;
@end

API_AVAILABLE(ios(27.1))
@interface UIOverlayArrangementViewProperties : NSObject <NSCopying>
- (instancetype)init;
@property (nonatomic) NSDirectionalRectEdge edge;
@end

API_AVAILABLE(ios(27.1))
@interface UIOverlayArrangement : UIArrangement
+ (instancetype)overlayArrangement;
@property (nonatomic) UIAxis axes;
@property (nonatomic, copy, readonly) UIOverlayArrangementViewProperties *defaultViewProperties;
- (void)setViewProperties:(UIOverlayArrangementViewProperties *)viewProperties
             forPlacement:(UIArrangementViewControllerViewPlacement)placement;
@end

API_AVAILABLE(ios(27.1))
@interface UIArrangementViewState : NSObject <NSCopying>
@property (nonatomic, readonly, getter=isHidden) BOOL hidden;
@property (nonatomic, readonly) UIAxis splitAxis;
@property (nonatomic, readonly) NSInteger zIndex;
@end

API_AVAILABLE(ios(27.1))
@interface UIArrangementViewController : UIViewController
- (instancetype)init;
- (void)setViewController:(nullable UIViewController *)viewController
             forPlacement:(UIArrangementViewControllerViewPlacement)placement;
- (void)setViewController:(nullable UIViewController *)viewController
             forPlacement:(UIArrangementViewControllerViewPlacement)placement
                 animated:(BOOL)animated;
- (nullable UIViewController *)viewControllerForPlacement:(UIArrangementViewControllerViewPlacement)placement;
- (UIArrangementViewControllerViewPlacement)placementForViewController:(UIViewController *)viewController;
- (nullable UIArrangementViewState *)stateForPlacement:(UIArrangementViewControllerViewPlacement)placement;
- (void)updateArrangement:(UIArrangement *)arrangement;
- (void)updateArrangement:(UIArrangement *)arrangement animated:(BOOL)animated;
@end
NS_ASSUME_NONNULL_END
