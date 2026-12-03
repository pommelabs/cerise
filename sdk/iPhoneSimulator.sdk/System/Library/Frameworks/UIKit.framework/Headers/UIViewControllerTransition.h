/* cerise: UIViewControllerTransition (iOS 18), with the zoom transition and
   its options. Written from Apple's UIKit documentation. The UIKit Swift
   overlay gives ZoomOptions its alignmentRectProvider, whose Swift closure
   returns an optional rect (swift/overlays/UIKit/Transition.swift). */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIViewController.h>
NS_ASSUME_NONNULL_BEGIN
@class UIColor, UIBlurEffect, UIView;

@class UIZoomTransitionOptions, UIZoomTransitionSourceViewProviderContext;
UIKIT_EXTERN API_AVAILABLE(ios(18.0)) NS_SWIFT_UI_ACTOR
NS_SWIFT_NAME(UIViewController.Transition)
@interface UIViewControllerTransition : NSObject
+ (instancetype)zoomWithOptions:(nullable UIZoomTransitionOptions *)options
             sourceViewProvider:(UIView * _Nullable (^)(UIZoomTransitionSourceViewProviderContext *context))sourceViewProvider
    NS_SWIFT_NAME(zoom(options:sourceViewProvider:));
+ (instancetype)coverVerticalTransition NS_SWIFT_NAME(coverVertical());
+ (instancetype)flipHorizontalTransition NS_SWIFT_NAME(flipHorizontal());
+ (instancetype)crossDissolveTransition NS_SWIFT_NAME(crossDissolve());
+ (instancetype)partialCurlTransition NS_SWIFT_NAME(partialCurl());
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

@class UIZoomTransitionInteractionContext, UIZoomTransitionAlignmentRectContext;
UIKIT_EXTERN API_AVAILABLE(ios(18.0)) NS_SWIFT_UI_ACTOR
NS_SWIFT_NAME(UIViewController.Transition.ZoomOptions)
@interface UIZoomTransitionOptions : NSObject <NSCopying>
@property (nonatomic, copy, nullable) BOOL (^interactiveDismissShouldBegin)(UIZoomTransitionInteractionContext *context);
/* Returns CGRectNull for no alignment rect. */
@property (nonatomic, copy, nullable) CGRect (^alignmentRectProvider)(UIZoomTransitionAlignmentRectContext *context) NS_REFINED_FOR_SWIFT;
@property (nonatomic, copy, nullable) UIColor *dimmingColor;
@property (nonatomic, copy, nullable) UIBlurEffect *dimmingVisualEffect;
@end

UIKIT_EXTERN API_AVAILABLE(ios(18.0)) NS_SWIFT_UI_ACTOR
NS_SWIFT_NAME(UIViewController.Transition.ZoomOptions.InteractionContext)
@interface UIZoomTransitionInteractionContext : NSObject
@property (nonatomic, readonly) CGPoint location;
@property (nonatomic, readonly) CGVector velocity;
@property (nonatomic, readonly) BOOL willBegin;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

UIKIT_EXTERN API_AVAILABLE(ios(18.0)) NS_SWIFT_UI_ACTOR
NS_SWIFT_NAME(UIViewController.Transition.ZoomOptions.AlignmentRectContext)
@interface UIZoomTransitionAlignmentRectContext : NSObject
@property (nonatomic, readonly) UIViewController *sourceViewController;
@property (nonatomic, readonly) UIViewController *zoomedViewController;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

UIKIT_EXTERN API_AVAILABLE(ios(18.0)) NS_SWIFT_UI_ACTOR
NS_SWIFT_NAME(UIViewController.Transition.ZoomSourceViewProviderContext)
@interface UIZoomTransitionSourceViewProviderContext : NSObject
@property (nonatomic, readonly) UIViewController *sourceViewController;
@property (nonatomic, readonly) UIViewController *zoomedViewController;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end


@interface UIViewController (UIViewControllerTransition)
@property (nonatomic, strong, nullable) UIViewControllerTransition *preferredTransition API_AVAILABLE(ios(18.0));
@end
NS_ASSUME_NONNULL_END
