/* cerise: UIScreen. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UITraitCollection.h>
#import <UIKit/UIFocus.h>
NS_ASSUME_NONNULL_BEGIN
@class UIScreenMode, CADisplayLink, UIView;
@protocol UICoordinateSpace;
UIKIT_EXTERN NSNotificationName const UIScreenDidConnectNotification API_AVAILABLE(ios(3.2));
UIKIT_EXTERN NSNotificationName const UIScreenDidDisconnectNotification API_AVAILABLE(ios(3.2));
UIKIT_EXTERN NSNotificationName const UIScreenModeDidChangeNotification API_AVAILABLE(ios(3.2));
UIKIT_EXTERN NSNotificationName const UIScreenBrightnessDidChangeNotification API_AVAILABLE(ios(5.0));
UIKIT_EXTERN NSNotificationName const UIScreenCapturedDidChangeNotification API_AVAILABLE(ios(11.0));
typedef NS_ENUM(NSInteger, UIScreenOverscanCompensation) {
    UIScreenOverscanCompensationScale = 0,
    UIScreenOverscanCompensationInsetBounds = 1,
    UIScreenOverscanCompensationNone = 2,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIScreen : NSObject <UITraitEnvironment>
@property (class, nonatomic, readonly) NSArray<UIScreen *> *screens API_AVAILABLE(ios(3.2));
@property (class, nonatomic, readonly) UIScreen *mainScreen;
@property (nonatomic, readonly) CGRect bounds;
@property (nonatomic, readonly) CGRect applicationFrame API_DEPRECATED("Use the window scene's coordinate space or the safe area instead.", ios(2.0, 9.0));
@property (nonatomic, readonly) CGFloat scale API_AVAILABLE(ios(4.0));
@property (nonatomic, readonly, copy) NSArray<UIScreenMode *> *availableModes API_AVAILABLE(ios(3.2));
@property (nullable, nonatomic, readonly, strong) UIScreenMode *preferredMode API_AVAILABLE(ios(4.3));
@property (nullable, nonatomic, strong) UIScreenMode *currentMode API_AVAILABLE(ios(3.2));
@property (nonatomic) UIScreenOverscanCompensation overscanCompensation API_AVAILABLE(ios(5.0));
@property (nonatomic, readonly) UIEdgeInsets overscanCompensationInsets API_AVAILABLE(ios(9.0));
@property (nullable, nonatomic, readonly, strong) UIScreen *mirroredScreen API_AVAILABLE(ios(4.3));
@property (nonatomic, readonly, getter=isCaptured) BOOL captured API_AVAILABLE(ios(11.0));
/* How far above standard white (1.0) the screen can show and is showing
   high dynamic range content. */
@property (nonatomic, readonly) CGFloat currentEDRHeadroom API_AVAILABLE(ios(16.0));
@property (nonatomic, readonly) CGFloat potentialEDRHeadroom API_AVAILABLE(ios(16.0));
@property (nonatomic) CGFloat brightness API_AVAILABLE(ios(5.0));
@property (nonatomic) BOOL wantsSoftwareDimming API_AVAILABLE(ios(5.0));
@property (readonly) id <UICoordinateSpace> coordinateSpace API_AVAILABLE(ios(8.0));
@property (readonly) id <UICoordinateSpace> fixedCoordinateSpace API_AVAILABLE(ios(8.0));
@property (nonatomic, readonly) CGRect nativeBounds API_AVAILABLE(ios(8.0));
@property (nonatomic, readonly) CGFloat nativeScale API_AVAILABLE(ios(8.0));
- (nullable CADisplayLink *)displayLinkWithTarget:(id)target selector:(SEL)sel API_AVAILABLE(ios(4.0));
@property (readonly) NSInteger maximumFramesPerSecond API_AVAILABLE(ios(10.3));
@property (nonatomic, readonly) CFTimeInterval calibratedLatency API_AVAILABLE(ios(13.0));
@property (nullable, nonatomic, weak, readonly) id<UIFocusEnvironment> focusedEnvironment;
@property (nullable, nonatomic, weak, readonly) UIView *focusedView API_AVAILABLE(ios(9.0));
@property (nonatomic, readonly) BOOL supportsFocus API_AVAILABLE(ios(9.0));
@end
@interface UIScreen (UISnapshotting)
- (UIView *)snapshotViewAfterScreenUpdates:(BOOL)afterUpdates API_AVAILABLE(ios(7.0));
@end
NS_ASSUME_NONNULL_END
