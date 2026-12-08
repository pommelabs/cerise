/* cerise: the large content viewer. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIView.h>
#import <UIKit/UIInteraction.h>
#import <UIKit/UIGestureRecognizer.h>
NS_ASSUME_NONNULL_BEGIN
@class UIImage, UIViewController;
@protocol UILargeContentViewerInteractionDelegate;
NS_SWIFT_UI_ACTOR
@protocol UILargeContentViewerItem <NSObject>
@property (nonatomic, readonly) BOOL showsLargeContentViewer;
@property (nonatomic, readonly, nullable) NSString *largeContentTitle;
@property (nonatomic, readonly, nullable) UIImage *largeContentImage;
@property (nonatomic, readonly) BOOL scalesLargeContentImage;
@property (nonatomic, readonly) UIEdgeInsets largeContentImageInsets;
@end
@interface UIView (UILargeContentViewer) <UILargeContentViewerItem>
@property (nonatomic, readwrite) BOOL showsLargeContentViewer API_AVAILABLE(ios(13.0));
@property (nonatomic, readwrite, copy, nullable) NSString *largeContentTitle API_AVAILABLE(ios(13.0));
@property (nonatomic, readwrite, nullable) UIImage *largeContentImage API_AVAILABLE(ios(13.0));
@property (nonatomic, readwrite) BOOL scalesLargeContentImage API_AVAILABLE(ios(13.0));
@property (nonatomic, readwrite) UIEdgeInsets largeContentImageInsets API_AVAILABLE(ios(13.0));
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.0))
@interface UILargeContentViewerInteraction : NSObject <UIInteraction>
- (instancetype)initWithDelegate:(nullable id<UILargeContentViewerInteractionDelegate>)delegate NS_DESIGNATED_INITIALIZER;
- (instancetype)init;
@property (nonatomic, nullable, readonly, weak) id<UILargeContentViewerInteractionDelegate> delegate;
@property (nonatomic, readonly) UIGestureRecognizer *gestureRecognizerForExclusionRelationship;
@property (class, nonatomic, readonly, getter=isEnabled) BOOL enabled;
@end
UIKIT_EXTERN NSNotificationName const UILargeContentViewerInteractionEnabledStatusDidChangeNotification NS_SWIFT_NAME(UILargeContentViewerInteraction.enabledStatusDidChangeNotification) API_AVAILABLE(ios(13.0));
NS_SWIFT_UI_ACTOR
@protocol UILargeContentViewerInteractionDelegate <NSObject>
@optional
- (void)largeContentViewerInteraction:(UILargeContentViewerInteraction *)interaction didEndOnItem:(nullable id<UILargeContentViewerItem>)item atPoint:(CGPoint)point;
- (nullable id<UILargeContentViewerItem>)largeContentViewerInteraction:(UILargeContentViewerInteraction *)interaction itemAtPoint:(CGPoint)point;
- (UIViewController *)viewControllerForLargeContentViewerInteraction:(UILargeContentViewerInteraction *)interaction;
@end
NS_ASSUME_NONNULL_END
