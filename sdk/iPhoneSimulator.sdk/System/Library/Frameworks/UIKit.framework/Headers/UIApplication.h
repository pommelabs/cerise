/* cerise: UIApplication. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIContentSizeCategory.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIResponder.h>
#import <UIKit/UIInterface.h>
#import <UIKit/UIUserActivity.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, UIStatusBarStyle) {
    UIStatusBarStyleDefault = 0,
    UIStatusBarStyleLightContent = 1,
    UIStatusBarStyleDarkContent = 3,
};
typedef NS_ENUM(NSInteger, UIStatusBarAnimation) {
    UIStatusBarAnimationNone = 0,
    UIStatusBarAnimationFade = 1,
    UIStatusBarAnimationSlide = 2,
};
typedef NS_ENUM(NSInteger, UIInterfaceOrientation) {
    UIInterfaceOrientationUnknown = 0,
    UIInterfaceOrientationPortrait = 1,
    UIInterfaceOrientationPortraitUpsideDown = 2,
    UIInterfaceOrientationLandscapeRight = 3,
    UIInterfaceOrientationLandscapeLeft = 4,
};
typedef NS_OPTIONS(NSUInteger, UIInterfaceOrientationMask) {
    UIInterfaceOrientationMaskPortrait = 2,
    UIInterfaceOrientationMaskPortraitUpsideDown = 4,
    UIInterfaceOrientationMaskLandscapeRight = 8,
    UIInterfaceOrientationMaskLandscapeLeft = 16,
    UIInterfaceOrientationMaskLandscape = 24,
    UIInterfaceOrientationMaskAllButUpsideDown = 26,
    UIInterfaceOrientationMaskAll = 30,
};
typedef NS_ENUM(NSInteger, UIApplicationState) {
    UIApplicationStateActive = 0,
    UIApplicationStateInactive = 1,
    UIApplicationStateBackground = 2,
};
typedef NS_ENUM(NSInteger, UIBackgroundRefreshStatus) {
    UIBackgroundRefreshStatusRestricted = 0,
    UIBackgroundRefreshStatusDenied = 1,
    UIBackgroundRefreshStatusAvailable = 2,
};
typedef NS_ENUM(NSUInteger, UIBackgroundFetchResult) {
    UIBackgroundFetchResultNewData = 0,
    UIBackgroundFetchResultNoData = 1,
    UIBackgroundFetchResultFailed = 2,
};
typedef unsigned long UIBackgroundTaskIdentifier NS_TYPED_ENUM;
UIKIT_EXTERN const UIBackgroundTaskIdentifier UIBackgroundTaskInvalid API_AVAILABLE(ios(4.0));
UIKIT_EXTERN const NSTimeInterval UIMinimumKeepAliveTimeout API_AVAILABLE(ios(4.0));
UIKIT_EXTERN const NSTimeInterval UIApplicationBackgroundFetchIntervalMinimum API_AVAILABLE(ios(7.0));
UIKIT_EXTERN const NSTimeInterval UIApplicationBackgroundFetchIntervalNever API_AVAILABLE(ios(7.0));
static inline BOOL UIInterfaceOrientationIsPortrait(UIInterfaceOrientation orientation) {
    return ((orientation) == UIInterfaceOrientationPortrait || (orientation) == UIInterfaceOrientationPortraitUpsideDown);
}
static inline BOOL UIInterfaceOrientationIsLandscape(UIInterfaceOrientation orientation) {
    return ((orientation) == UIInterfaceOrientationLandscapeLeft || (orientation) == UIInterfaceOrientationLandscapeRight);
}
typedef NSString *UIApplicationOpenExternalURLOptionsKey NS_TYPED_ENUM;
typedef NSString *UIApplicationLaunchOptionsKey NS_TYPED_ENUM NS_SWIFT_NAME(UIApplication.LaunchOptionsKey);
typedef NSString *UIApplicationOpenURLOptionsKey NS_TYPED_ENUM NS_SWIFT_NAME(UIApplication.OpenURLOptionsKey);
typedef NSString *UIApplicationExtensionPointIdentifier NS_TYPED_ENUM;
@class UISceneActivationRequestOptions, UISceneDestructionRequestOptions;
@class UIView, UIWindow, UIScene, UISceneSession, UISceneConfiguration, UISceneConnectionOptions, UIApplicationShortcutItem, UNNotification;
@protocol UIApplicationDelegate;
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIApplication : UIResponder
@property (class, nonatomic, readonly) UIApplication *sharedApplication NS_EXTENSION_UNAVAILABLE_IOS("");
@property (nullable, nonatomic, assign) id<UIApplicationDelegate> delegate;
- (void)beginIgnoringInteractionEvents API_DEPRECATED("", ios(2.0, 13.0));
- (void)endIgnoringInteractionEvents API_DEPRECATED("", ios(2.0, 13.0));
@property (nonatomic, readonly, getter=isIgnoringInteractionEvents) BOOL ignoringInteractionEvents API_DEPRECATED("", ios(2.0, 13.0));
@property (nonatomic, getter=isIdleTimerDisabled) BOOL idleTimerDisabled;
- (BOOL)openURL:(NSURL *)url NS_SWIFT_NAME(openURL(_:)) API_DEPRECATED("", ios(2.0, 10.0));
- (BOOL)canOpenURL:(NSURL *)url NS_SWIFT_NAME(canOpenURL(_:));
- (void)openURL:(NSURL *)url options:(NSDictionary<UIApplicationOpenExternalURLOptionsKey, id> *)options completionHandler:(void (^ _Nullable)(BOOL success))completionHandler API_AVAILABLE(ios(10.0));
- (void)sendEvent:(UIEvent *)event NS_SWIFT_NAME(sendEvent(_:));
@property (nullable, nonatomic, readonly) UIWindow *keyWindow API_DEPRECATED("", ios(2.0, 13.0));
@property (nonatomic, readonly) NSArray<__kindof UIWindow *> *windows API_DEPRECATED("", ios(2.0, 15.0));
- (BOOL)sendAction:(SEL)action to:(nullable id)target from:(nullable id)sender forEvent:(nullable UIEvent *)event;
@property (nonatomic, getter=isNetworkActivityIndicatorVisible) BOOL networkActivityIndicatorVisible API_DEPRECATED("", ios(2.0, 13.0));
@property (readwrite, nonatomic) UIStatusBarStyle statusBarStyle API_DEPRECATED("Use -[UIViewController preferredStatusBarStyle]", ios(2.0, 9.0));
@property (readwrite, nonatomic, getter=isStatusBarHidden) BOOL statusBarHidden API_DEPRECATED("Use -[UIViewController prefersStatusBarHidden]", ios(2.0, 9.0));
/* Before view controllers decided the status bar's look (iOS 9; apps that
   set UIViewControllerBasedStatusBarAppearance to NO still use these). */
- (void)setStatusBarStyle:(UIStatusBarStyle)statusBarStyle animated:(BOOL)animated API_DEPRECATED("", ios(2.0, 9.0));
- (void)setStatusBarHidden:(BOOL)hidden withAnimation:(UIStatusBarAnimation)animation API_DEPRECATED("", ios(3.2, 9.0));
@property (readonly, nonatomic) UIInterfaceOrientation statusBarOrientation API_DEPRECATED("", ios(2.0, 13.0));
- (UIInterfaceOrientationMask)supportedInterfaceOrientationsForWindow:(nullable UIWindow *)window API_AVAILABLE(ios(6.0));
@property (nonatomic, readonly) NSTimeInterval statusBarOrientationAnimationDuration API_DEPRECATED("", ios(2.0, 13.0));
@property (nonatomic, readonly) CGRect statusBarFrame API_DEPRECATED("", ios(2.0, 13.0));
@property (nonatomic) NSInteger applicationIconBadgeNumber API_DEPRECATED("", ios(2.0, 17.0));
@property (nonatomic) BOOL applicationSupportsShakeToEdit;
@property (nonatomic, readonly) UIApplicationState applicationState API_AVAILABLE(ios(4.0));
@property (nonatomic, readonly) NSTimeInterval backgroundTimeRemaining API_AVAILABLE(ios(4.0));
- (UIBackgroundTaskIdentifier)beginBackgroundTaskWithExpirationHandler:(void (^ _Nullable)(void))handler __attribute__((warn_unused_result)) API_AVAILABLE(ios(4.0));
- (UIBackgroundTaskIdentifier)beginBackgroundTaskWithName:(nullable NSString *)taskName expirationHandler:(void (^ _Nullable)(void))handler __attribute__((warn_unused_result)) API_AVAILABLE(ios(7.0));
- (void)endBackgroundTask:(UIBackgroundTaskIdentifier)identifier API_AVAILABLE(ios(4.0));
- (void)setMinimumBackgroundFetchInterval:(NSTimeInterval)minimumBackgroundFetchInterval API_DEPRECATED("", ios(7.0, 13.0));
@property (nonatomic, readonly) UIBackgroundRefreshStatus backgroundRefreshStatus API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly, getter=isProtectedDataAvailable) BOOL protectedDataAvailable API_AVAILABLE(ios(4.0));
@property (nonatomic, readonly) UIUserInterfaceLayoutDirection userInterfaceLayoutDirection API_AVAILABLE(ios(5.0));
@property (nonatomic, readonly) UIContentSizeCategory preferredContentSizeCategory API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly) NSSet<UIScene *> *connectedScenes API_AVAILABLE(ios(13.0));
@property (nonatomic, readonly) NSSet<UISceneSession *> *openSessions API_AVAILABLE(ios(13.0));
- (void)requestSceneSessionActivation:(nullable UISceneSession *)sceneSession userActivity:(nullable NSUserActivity *)userActivity options:(nullable UISceneActivationRequestOptions *)options errorHandler:(nullable void (^)(NSError *error))errorHandler API_AVAILABLE(ios(13.0));
- (void)requestSceneSessionDestruction:(UISceneSession *)sceneSession options:(nullable UISceneDestructionRequestOptions *)options errorHandler:(nullable void (^)(NSError *error))errorHandler API_AVAILABLE(ios(13.0));
- (void)requestSceneSessionRefresh:(UISceneSession *)sceneSession API_AVAILABLE(ios(13.0));
@property (nonatomic, readonly) BOOL supportsMultipleScenes API_AVAILABLE(ios(13.0));
@property (nullable, nonatomic, copy) NSArray<UIApplicationShortcutItem *> *shortcutItems API_AVAILABLE(ios(9.0));
@property (nonatomic, readonly) BOOL supportsAlternateIcons API_AVAILABLE(ios(10.3));
- (void)setAlternateIconName:(nullable NSString *)alternateIconName completionHandler:(void (^ _Nullable)(NSError *_Nullable error))completionHandler API_AVAILABLE(ios(10.3));
@property (nullable, readonly, nonatomic) NSString *alternateIconName API_AVAILABLE(ios(10.3));
@end
typedef NS_OPTIONS(NSUInteger, UIRemoteNotificationType) {
	UIRemoteNotificationTypeNone = 0,
	UIRemoteNotificationTypeBadge = 1 << 0,
	UIRemoteNotificationTypeSound = 1 << 1,
	UIRemoteNotificationTypeAlert = 1 << 2,
	UIRemoteNotificationTypeNewsstandContentAvailability = 1 << 3,
} API_DEPRECATED("Use UserNotifications Framework's UNAuthorizationOptions for user notifications and registerForRemoteNotifications for receiving remote notifications instead.", ios(3.0, 8.0));
@interface UIApplication (UIRemoteNotifications)
- (void)registerForRemoteNotificationTypes:(UIRemoteNotificationType)types API_DEPRECATED("Use -[UIApplication registerForRemoteNotifications] and UserNotifications Framework's -[UNUserNotificationCenter requestAuthorizationWithOptions:completionHandler:]", ios(3.0, 8.0));
- (UIRemoteNotificationType)enabledRemoteNotificationTypes API_DEPRECATED("Use -[UIApplication isRegisteredForRemoteNotifications] and UserNotifications Framework's -[UNUserNotificationCenter getNotificationSettingsWithCompletionHandler:]", ios(3.0, 8.0));
- (void)registerForRemoteNotifications API_AVAILABLE(ios(8.0));
- (void)unregisterForRemoteNotifications;
@property (nonatomic, readonly, getter=isRegisteredForRemoteNotifications) BOOL registeredForRemoteNotifications API_AVAILABLE(ios(8.0));
@end
@interface UIApplication (UIRemoteControlEvents)
- (void)beginReceivingRemoteControlEvents API_AVAILABLE(ios(4.0));
- (void)endReceivingRemoteControlEvents API_AVAILABLE(ios(4.0));
@end
NS_SWIFT_UI_ACTOR
@protocol UIApplicationDelegate <NSObject>
@optional
- (void)applicationDidFinishLaunching:(UIApplication *)application;
- (BOOL)application:(UIApplication *)application willFinishLaunchingWithOptions:(nullable NSDictionary<UIApplicationLaunchOptionsKey, id> *)launchOptions;
- (BOOL)application:(UIApplication *)application didFinishLaunchingWithOptions:(nullable NSDictionary<UIApplicationLaunchOptionsKey, id> *)launchOptions;
- (void)applicationDidBecomeActive:(UIApplication *)application;
- (void)applicationWillResignActive:(UIApplication *)application;
- (BOOL)application:(UIApplication *)app openURL:(NSURL *)url options:(NSDictionary<UIApplicationOpenURLOptionsKey, id> *)options;
- (void)applicationDidReceiveMemoryWarning:(UIApplication *)application;
- (void)applicationWillTerminate:(UIApplication *)application;
- (void)applicationSignificantTimeChange:(UIApplication *)application;
- (void)application:(UIApplication *)application didRegisterForRemoteNotificationsWithDeviceToken:(NSData *)deviceToken;
- (void)application:(UIApplication *)application didFailToRegisterForRemoteNotificationsWithError:(NSError *)error;
- (void)application:(UIApplication *)application didReceiveRemoteNotification:(NSDictionary *)userInfo fetchCompletionHandler:(void (^)(UIBackgroundFetchResult result))completionHandler;
- (void)application:(UIApplication *)application performFetchWithCompletionHandler:(void (^)(UIBackgroundFetchResult result))completionHandler;
- (void)application:(UIApplication *)application performActionForShortcutItem:(UIApplicationShortcutItem *)shortcutItem completionHandler:(void (^)(BOOL succeeded))completionHandler;
- (void)application:(UIApplication *)application handleEventsForBackgroundURLSession:(NSString *)identifier completionHandler:(void (^)(void))completionHandler;
- (void)applicationDidEnterBackground:(UIApplication *)application;
- (void)applicationWillEnterForeground:(UIApplication *)application;
- (void)applicationProtectedDataWillBecomeUnavailable:(UIApplication *)application;
- (void)applicationProtectedDataDidBecomeAvailable:(UIApplication *)application;
@property (nullable, nonatomic, strong) UIWindow *window;
- (UIInterfaceOrientationMask)application:(UIApplication *)application supportedInterfaceOrientationsForWindow:(nullable UIWindow *)window;
- (BOOL)application:(UIApplication *)application shouldAllowExtensionPointIdentifier:(UIApplicationExtensionPointIdentifier)extensionPointIdentifier;
- (BOOL)application:(UIApplication *)application willContinueUserActivityWithType:(NSString *)userActivityType;
- (BOOL)application:(UIApplication *)application continueUserActivity:(NSUserActivity *)userActivity restorationHandler:(void (^)(NSArray<id<UIUserActivityRestoring>> * _Nullable restorableObjects))restorationHandler;
- (void)application:(UIApplication *)application didFailToContinueUserActivityWithType:(NSString *)userActivityType error:(NSError *)error;
- (void)application:(UIApplication *)application didUpdateUserActivity:(NSUserActivity *)userActivity;
- (UISceneConfiguration *)application:(UIApplication *)application configurationForConnectingSceneSession:(UISceneSession *)connectingSceneSession options:(UISceneConnectionOptions *)options;
- (void)application:(UIApplication *)application didDiscardSceneSessions:(NSSet<UISceneSession *> *)sceneSessions;
- (BOOL)applicationShouldAutomaticallyLocalizeKeyCommands:(UIApplication *)application;
@end
UIKIT_EXTERN int UIApplicationMain(int argc, char * _Nullable argv[_Nonnull], NSString * _Nullable principalClassName, NSString * _Nullable delegateClassName) NS_REFINED_FOR_SWIFT;
UIKIT_EXTERN NSRunLoopMode const UITrackingRunLoopMode;
UIKIT_EXTERN NSNotificationName const UIApplicationDidEnterBackgroundNotification API_AVAILABLE(ios(4.0));
UIKIT_EXTERN NSNotificationName const UIApplicationWillEnterForegroundNotification API_AVAILABLE(ios(4.0));
UIKIT_EXTERN NSNotificationName const UIApplicationDidFinishLaunchingNotification;
UIKIT_EXTERN NSNotificationName const UIApplicationDidBecomeActiveNotification;
UIKIT_EXTERN NSNotificationName const UIApplicationWillResignActiveNotification;
UIKIT_EXTERN NSNotificationName const UIApplicationDidReceiveMemoryWarningNotification;
UIKIT_EXTERN NSNotificationName const UIApplicationWillTerminateNotification;
UIKIT_EXTERN NSNotificationName const UIApplicationSignificantTimeChangeNotification;
UIKIT_EXTERN NSNotificationName const UIApplicationWillChangeStatusBarFrameNotification API_DEPRECATED("", ios(2.0, 13.0));
UIKIT_EXTERN NSNotificationName const UIApplicationDidChangeStatusBarFrameNotification API_DEPRECATED("", ios(2.0, 13.0));
UIKIT_EXTERN NSString *const UIApplicationStatusBarFrameUserInfoKey API_DEPRECATED("", ios(2.0, 13.0));
UIKIT_EXTERN NSNotificationName const UIApplicationWillChangeStatusBarOrientationNotification API_DEPRECATED("", ios(2.0, 13.0));
UIKIT_EXTERN NSNotificationName const UIApplicationDidChangeStatusBarOrientationNotification API_DEPRECATED("", ios(2.0, 13.0));
UIKIT_EXTERN NSString *const UIApplicationStatusBarOrientationUserInfoKey API_DEPRECATED("", ios(2.0, 13.0));
UIKIT_EXTERN NSNotificationName const UIApplicationBackgroundRefreshStatusDidChangeNotification API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSNotificationName const UIApplicationProtectedDataWillBecomeUnavailable API_AVAILABLE(ios(4.0));
UIKIT_EXTERN NSNotificationName const UIApplicationProtectedDataDidBecomeAvailable API_AVAILABLE(ios(4.0));
UIKIT_EXTERN UIApplicationLaunchOptionsKey const UIApplicationLaunchOptionsURLKey;
UIKIT_EXTERN UIApplicationLaunchOptionsKey const UIApplicationLaunchOptionsSourceApplicationKey;
UIKIT_EXTERN UIApplicationLaunchOptionsKey const UIApplicationLaunchOptionsRemoteNotificationKey;
UIKIT_EXTERN UIApplicationLaunchOptionsKey const UIApplicationLaunchOptionsAnnotationKey API_AVAILABLE(ios(3.2));
UIKIT_EXTERN UIApplicationLaunchOptionsKey const UIApplicationLaunchOptionsLocationKey API_AVAILABLE(ios(4.0));
UIKIT_EXTERN UIApplicationLaunchOptionsKey const UIApplicationLaunchOptionsUserActivityDictionaryKey API_AVAILABLE(ios(8.0));
UIKIT_EXTERN UIApplicationLaunchOptionsKey const UIApplicationLaunchOptionsUserActivityTypeKey API_AVAILABLE(ios(8.0));
UIKIT_EXTERN UIApplicationLaunchOptionsKey const UIApplicationLaunchOptionsShortcutItemKey;
UIKIT_EXTERN UIApplicationOpenURLOptionsKey const UIApplicationOpenURLOptionsSourceApplicationKey API_AVAILABLE(ios(9.0));
UIKIT_EXTERN UIApplicationOpenURLOptionsKey const UIApplicationOpenURLOptionsAnnotationKey API_AVAILABLE(ios(9.0));
UIKIT_EXTERN UIApplicationOpenURLOptionsKey const UIApplicationOpenURLOptionsOpenInPlaceKey API_AVAILABLE(ios(9.0));
UIKIT_EXTERN UIApplicationOpenExternalURLOptionsKey const UIApplicationOpenURLOptionUniversalLinksOnly API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UIApplicationExtensionPointIdentifier const UIApplicationKeyboardExtensionPointIdentifier API_AVAILABLE(ios(8.0));
UIKIT_EXTERN NSString *const UIApplicationOpenSettingsURLString API_AVAILABLE(ios(8.0));
UIKIT_EXTERN NSNotificationName const UIApplicationUserDidTakeScreenshotNotification API_AVAILABLE(ios(7.0));
typedef NS_ENUM(NSInteger, UIApplicationCategory) {
    UIApplicationCategoryWebBrowser = 1,
} NS_SWIFT_NAME(UIApplication.Category) API_AVAILABLE(ios(18.2));
UIKIT_EXTERN NSErrorDomain const UIApplicationCategoryDefaultErrorDomain API_AVAILABLE(ios(18.2));
typedef NS_ERROR_ENUM(UIApplicationCategoryDefaultErrorDomain, UIApplicationCategoryDefaultErrorCode) {
    UIApplicationCategoryDefaultErrorRateLimited = 1,
} NS_SWIFT_NAME(UIApplication.CategoryDefaultError) API_AVAILABLE(ios(18.2));
UIKIT_EXTERN NSString *const UIApplicationCategoryDefaultStatusLastProvidedDateErrorKey NS_SWIFT_NAME(UIApplication.CategoryDefaultError.statusLastProvidedDateErrorKey) API_AVAILABLE(ios(18.2));
UIKIT_EXTERN NSString *const UIApplicationCategoryDefaultRetryAvailabilityDateErrorKey NS_SWIFT_NAME(UIApplication.CategoryDefaultError.retryAvailableDateErrorKey) API_AVAILABLE(ios(18.2));
@interface UIApplication (DefaultApplication)
- (BOOL)isDefaultApplicationForCategory:(UIApplicationCategory)category error:(NSError **)error NS_SWIFT_NAME(isDefault(_:)) __attribute__((swift_error(nonnull_error))) API_AVAILABLE(ios(18.2));
@end
NS_ASSUME_NONNULL_END
