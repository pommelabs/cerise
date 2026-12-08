/* cerise: UIScreen. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UITraitCollection.h>
#import <UIKit/UIFocus.h>
NS_ASSUME_NONNULL_BEGIN
@class UIScreenMode, CADisplayLink, UIView;
@protocol UICoordinateSpace;
UIKIT_EXTERN NSNotificationName const UIScreenDidConnectNotification;
UIKIT_EXTERN NSNotificationName const UIScreenDidDisconnectNotification;
UIKIT_EXTERN NSNotificationName const UIScreenModeDidChangeNotification;
UIKIT_EXTERN NSNotificationName const UIScreenBrightnessDidChangeNotification;
UIKIT_EXTERN NSNotificationName const UIScreenCapturedDidChangeNotification;
typedef NS_ENUM(NSInteger, UIScreenOverscanCompensation) {
    UIScreenOverscanCompensationScale = 0,
    UIScreenOverscanCompensationInsetBounds = 1,
    UIScreenOverscanCompensationNone = 2,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIScreen : NSObject <UITraitEnvironment>
@property (class, nonatomic, readonly) NSArray<UIScreen *> *screens;
@property (class, nonatomic, readonly) UIScreen *mainScreen;
@property (nonatomic, readonly) CGRect bounds;
@property (nonatomic, readonly) CGFloat scale;
@property (nonatomic, readonly, copy) NSArray<UIScreenMode *> *availableModes;
@property (nullable, nonatomic, readonly, strong) UIScreenMode *preferredMode;
@property (nullable, nonatomic, strong) UIScreenMode *currentMode;
@property (nonatomic) UIScreenOverscanCompensation overscanCompensation;
@property (nonatomic, readonly) UIEdgeInsets overscanCompensationInsets;
@property (nullable, nonatomic, readonly, strong) UIScreen *mirroredScreen;
@property (nonatomic, readonly, getter=isCaptured) BOOL captured API_AVAILABLE(ios(11.0));
/* How far above standard white (1.0) the screen can show and is showing
   high dynamic range content. */
@property (nonatomic, readonly) CGFloat currentEDRHeadroom API_AVAILABLE(ios(16.0));
@property (nonatomic, readonly) CGFloat potentialEDRHeadroom API_AVAILABLE(ios(16.0));
@property (nonatomic) CGFloat brightness;
@property (nonatomic) BOOL wantsSoftwareDimming;
@property (readonly) id <UICoordinateSpace> coordinateSpace;
@property (readonly) id <UICoordinateSpace> fixedCoordinateSpace;
@property (nonatomic, readonly) CGRect nativeBounds;
@property (nonatomic, readonly) CGFloat nativeScale;
- (nullable CADisplayLink *)displayLinkWithTarget:(id)target selector:(SEL)sel;
@property (readonly) NSInteger maximumFramesPerSecond API_AVAILABLE(ios(10.3));
@property (nonatomic, readonly) CFTimeInterval calibratedLatency API_AVAILABLE(ios(13.0));
@property (nullable, nonatomic, weak, readonly) id<UIFocusEnvironment> focusedEnvironment;
@property (nullable, nonatomic, weak, readonly) UIView *focusedView;
@property (nonatomic, readonly) BOOL supportsFocus;
@end
@interface UIScreen (UISnapshotting)
- (UIView *)snapshotViewAfterScreenUpdates:(BOOL)afterUpdates;
@end
NS_ASSUME_NONNULL_END
