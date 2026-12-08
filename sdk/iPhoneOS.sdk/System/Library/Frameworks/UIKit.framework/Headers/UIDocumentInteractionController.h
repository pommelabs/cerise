/* cerise: UIDocumentInteractionController, which previews a file or offers
   apps that can open it. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIGeometry.h>
NS_ASSUME_NONNULL_BEGIN
@class UIDocumentInteractionController, UIImage, UIView, UIViewController, UIBarButtonItem, UIGestureRecognizer;
NS_SWIFT_UI_ACTOR
@protocol UIDocumentInteractionControllerDelegate <NSObject>
@optional
- (UIViewController *)documentInteractionControllerViewControllerForPreview:(UIDocumentInteractionController *)controller NS_SWIFT_NAME(documentInteractionControllerViewControllerForPreview(_:));
- (CGRect)documentInteractionControllerRectForPreview:(UIDocumentInteractionController *)controller NS_SWIFT_NAME(documentInteractionControllerRectForPreview(_:));
- (nullable UIView *)documentInteractionControllerViewForPreview:(UIDocumentInteractionController *)controller NS_SWIFT_NAME(documentInteractionControllerViewForPreview(_:));
- (void)documentInteractionControllerWillBeginPreview:(UIDocumentInteractionController *)controller;
- (void)documentInteractionControllerDidEndPreview:(UIDocumentInteractionController *)controller;
- (void)documentInteractionControllerWillPresentOptionsMenu:(UIDocumentInteractionController *)controller;
- (void)documentInteractionControllerDidDismissOptionsMenu:(UIDocumentInteractionController *)controller;
- (void)documentInteractionControllerWillPresentOpenInMenu:(UIDocumentInteractionController *)controller;
- (void)documentInteractionControllerDidDismissOpenInMenu:(UIDocumentInteractionController *)controller;
- (void)documentInteractionController:(UIDocumentInteractionController *)controller willBeginSendingToApplication:(nullable NSString *)application;
- (void)documentInteractionController:(UIDocumentInteractionController *)controller didEndSendingToApplication:(nullable NSString *)application;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(3.2))
@interface UIDocumentInteractionController : NSObject
+ (UIDocumentInteractionController *)interactionControllerWithURL:(NSURL *)url;
@property (nullable, nonatomic, weak) id<UIDocumentInteractionControllerDelegate> delegate;
@property (nullable, strong) NSURL *URL;
@property (nullable, nonatomic, copy) NSString *UTI;
@property (nullable, copy) NSString *name;
@property (nonatomic, readonly) NSArray<UIImage *> *icons;
@property (nullable, nonatomic, strong) id annotation;
- (BOOL)presentOptionsMenuFromRect:(CGRect)rect inView:(UIView *)view animated:(BOOL)animated;
- (BOOL)presentOptionsMenuFromBarButtonItem:(UIBarButtonItem *)item animated:(BOOL)animated;
- (BOOL)presentPreviewAnimated:(BOOL)animated;
- (BOOL)presentOpenInMenuFromRect:(CGRect)rect inView:(UIView *)view animated:(BOOL)animated;
- (BOOL)presentOpenInMenuFromBarButtonItem:(UIBarButtonItem *)item animated:(BOOL)animated;
- (void)dismissPreviewAnimated:(BOOL)animated;
- (void)dismissMenuAnimated:(BOOL)animated;
@property (nonatomic, readonly) NSArray<__kindof UIGestureRecognizer *> *gestureRecognizers;
@end
NS_ASSUME_NONNULL_END
