/* cerise: GCMouse and GCMouseInput, a mouse or trackpad as a game input
 * device, and the notifications for mice connecting and becoming current.
 *
 * Written from Apple's public Game Controller documentation
 * (developer.apple.com/documentation/gamecontroller/gcmouse and
 * .../gcmouseinput).
 */
#import <GameController/GCExtern.h>
#import <GameController/GCController.h>
#import <GameController/GCGamepads.h>
NS_ASSUME_NONNULL_BEGIN
GAMECONTROLLER_EXTERN NSNotificationName const GCMouseDidConnectNotification API_AVAILABLE(ios(14.0));
GAMECONTROLLER_EXTERN NSNotificationName const GCMouseDidDisconnectNotification API_AVAILABLE(ios(14.0));
GAMECONTROLLER_EXTERN NSNotificationName const GCMouseDidBecomeCurrentNotification API_AVAILABLE(ios(14.0));
GAMECONTROLLER_EXTERN NSNotificationName const GCMouseDidStopBeingCurrentNotification API_AVAILABLE(ios(14.0));
@class GCMouseInput;
typedef void (^GCMouseMoved)(GCMouseInput *mouse, float deltaX, float deltaY) API_AVAILABLE(ios(14.0));
API_AVAILABLE(ios(14.0))
@interface GCMouseInput : GCPhysicalInputProfile
@property (nonatomic, copy, nullable) GCMouseMoved mouseMovedHandler;
@property (nonatomic, readonly) GCControllerDirectionPad *scroll;
@property (nonatomic, readonly) GCControllerButtonInput *leftButton;
@property (nonatomic, readonly, nullable) GCControllerButtonInput *rightButton;
@property (nonatomic, readonly, nullable) GCControllerButtonInput *middleButton;
@property (nonatomic, readonly, nullable) NSArray<GCControllerButtonInput *> *auxiliaryButtons;
@end
API_AVAILABLE(ios(14.0))
@interface GCMouse : NSObject <GCDevice>
@property (nonatomic, readonly, nullable) GCMouseInput *mouseInput;
@property (class, atomic, strong, readonly, nullable) GCMouse *current;
+ (NSArray<GCMouse *> *)mice;
@end
NS_ASSUME_NONNULL_END
