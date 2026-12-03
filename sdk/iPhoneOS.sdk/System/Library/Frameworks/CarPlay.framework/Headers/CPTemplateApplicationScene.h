/* cerise: CPTemplateApplicationScene, the UIScene an app gets when it
   connects to CarPlay, and its delegate. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKit.h>
#import <CarPlay/CPInterfaceController.h>
NS_ASSUME_NONNULL_BEGIN
@class CPTemplateApplicationScene, CPWindow;
API_AVAILABLE(ios(13.0))
@protocol CPTemplateApplicationSceneDelegate <UISceneDelegate>
@optional
- (void)templateApplicationScene:(CPTemplateApplicationScene *)templateApplicationScene didConnectInterfaceController:(CPInterfaceController *)interfaceController API_AVAILABLE(ios(14.0));
- (void)templateApplicationScene:(CPTemplateApplicationScene *)templateApplicationScene didDisconnectInterfaceController:(CPInterfaceController *)interfaceController API_AVAILABLE(ios(14.0));
- (void)templateApplicationScene:(CPTemplateApplicationScene *)templateApplicationScene didConnectInterfaceController:(CPInterfaceController *)interfaceController toWindow:(CPWindow *)window;
- (void)templateApplicationScene:(CPTemplateApplicationScene *)templateApplicationScene didDisconnectInterfaceController:(CPInterfaceController *)interfaceController fromWindow:(CPWindow *)window;
@end
API_AVAILABLE(ios(13.0))
@interface CPTemplateApplicationScene : UIScene
@property (nullable, nonatomic, weak) id<CPTemplateApplicationSceneDelegate> delegate;
@property (nonatomic, strong, readonly) CPInterfaceController *interfaceController;
@property (nonatomic, strong, readonly) CPWindow *carWindow;

@end
UIKIT_EXTERN UISceneSessionRole const CPTemplateApplicationSceneSessionRoleApplication API_AVAILABLE(ios(13.0));
API_AVAILABLE(ios(12.0))
@interface CPWindow : UIWindow
@end
NS_ASSUME_NONNULL_END
