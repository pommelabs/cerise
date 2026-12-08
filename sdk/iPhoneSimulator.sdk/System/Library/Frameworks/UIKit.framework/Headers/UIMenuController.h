/* cerise: UIMenuController, the edit menu API that UIEditMenuInteraction
   replaced, and UIMenuItem, a custom item in it. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIGeometry.h>
NS_ASSUME_NONNULL_BEGIN
@class UIView, UIMenuItem;
typedef NS_ENUM(NSInteger, UIMenuControllerArrowDirection) {
    UIMenuControllerArrowDefault,
    UIMenuControllerArrowUp,
    UIMenuControllerArrowDown,
    UIMenuControllerArrowLeft,
    UIMenuControllerArrowRight,
} API_DEPRECATED("", ios(3.2, 16.0));
UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_DEPRECATED("Use UIEditMenuInteraction", ios(3.0, 16.0))
@interface UIMenuController : NSObject
@property (class, nonatomic, readonly) UIMenuController *sharedMenuController;
@property (nonatomic, getter=isMenuVisible) BOOL menuVisible;
- (void)setMenuVisible:(BOOL)menuVisible animated:(BOOL)animated API_DEPRECATED("", ios(3.0, 13.0));
- (void)setTargetRect:(CGRect)targetRect inView:(UIView *)targetView API_DEPRECATED("", ios(3.0, 13.0));
- (void)showMenuFromView:(UIView *)targetView rect:(CGRect)targetRect API_AVAILABLE(ios(13.0));
- (void)hideMenuFromView:(UIView *)targetView API_AVAILABLE(ios(13.0));
- (void)hideMenu API_AVAILABLE(ios(13.0));
@property (nonatomic) UIMenuControllerArrowDirection arrowDirection API_AVAILABLE(ios(3.2));
@property (nullable, nonatomic, copy) NSArray<UIMenuItem *> *menuItems API_AVAILABLE(ios(3.2));
- (void)update;
@property (nonatomic, readonly) CGRect menuFrame;
@end
UIKIT_EXTERN NSNotificationName const UIMenuControllerWillShowMenuNotification;
UIKIT_EXTERN NSNotificationName const UIMenuControllerDidShowMenuNotification;
UIKIT_EXTERN NSNotificationName const UIMenuControllerWillHideMenuNotification;
UIKIT_EXTERN NSNotificationName const UIMenuControllerDidHideMenuNotification;
UIKIT_EXTERN NSNotificationName const UIMenuControllerMenuFrameDidChangeNotification;
UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_DEPRECATED("Use UIEditMenuInteraction", ios(3.2, 16.0))
API_AVAILABLE(ios(3.2))
@interface UIMenuItem : NSObject
- (instancetype)initWithTitle:(NSString *)title action:(SEL)action NS_DESIGNATED_INITIALIZER;
- (instancetype)init NS_UNAVAILABLE;
@property (nonatomic, copy) NSString *title;
@property (nonatomic) SEL action;
@end
NS_ASSUME_NONNULL_END
