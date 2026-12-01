#import <UIKit/UIScene.h>
NS_ASSUME_NONNULL_BEGIN
@class UIWindow, UIScreen;

@interface UIWindowScene : UIScene
@property (nonatomic, readonly) UIScreen *screen;
@property (nonatomic, readonly) NSArray<UIWindow *> *windows;
@property (nonatomic, readonly, nullable) UIWindow *keyWindow;
@end

@protocol UIWindowSceneDelegate <UISceneDelegate>
@optional
@property (nullable, nonatomic, strong) UIWindow *window;
@end
NS_ASSUME_NONNULL_END
