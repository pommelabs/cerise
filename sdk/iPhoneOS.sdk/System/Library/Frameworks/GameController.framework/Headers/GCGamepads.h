/* cerise: the direction pad, the micro gamepad and the extended gamepad
   profiles. From Apple's public GameController documentation. */
#import <GameController/GCExtern.h>
#import <GameController/GCControllerElements.h>
NS_ASSUME_NONNULL_BEGIN
@class GCController, GCControllerDirectionPad;
typedef void (^GCControllerDirectionPadValueChangedHandler)(GCControllerDirectionPad *dpad, float xValue, float yValue);
API_AVAILABLE(ios(7.0))
@interface GCControllerDirectionPad : GCControllerElement
@property (nonatomic, copy, nullable) GCControllerDirectionPadValueChangedHandler valueChangedHandler;
@property (nonatomic, readonly) GCControllerAxisInput *xAxis;
@property (nonatomic, readonly) GCControllerAxisInput *yAxis;
@property (nonatomic, readonly) GCControllerButtonInput *up;
@property (nonatomic, readonly) GCControllerButtonInput *down;
@property (nonatomic, readonly) GCControllerButtonInput *left;
@property (nonatomic, readonly) GCControllerButtonInput *right;
- (void)setValueForXAxis:(float)xAxis yAxis:(float)yAxis API_AVAILABLE(ios(13.0));
@end
API_AVAILABLE(ios(14.0))
@interface GCPhysicalInputProfile : NSObject
@property (nonatomic, readonly, weak) id device;
@property (nonatomic, readonly) NSTimeInterval lastEventTimestamp;
@end
@class GCMicroGamepad;
typedef void (^GCMicroGamepadValueChangedHandler)(GCMicroGamepad *gamepad, GCControllerElement *element);
API_AVAILABLE(ios(7.0))
@interface GCMicroGamepad : GCPhysicalInputProfile
@property (nonatomic, readonly, weak) GCController *controller;
@property (nonatomic, copy, nullable) GCMicroGamepadValueChangedHandler valueChangedHandler;
@property (nonatomic, readonly) GCControllerDirectionPad *dpad;
@property (nonatomic, readonly) GCControllerButtonInput *buttonA;
@property (nonatomic, readonly) GCControllerButtonInput *buttonX;
@property (nonatomic, readonly) GCControllerButtonInput *buttonMenu API_AVAILABLE(ios(13.0));
@property (nonatomic) BOOL reportsAbsoluteDpadValues;
@property (nonatomic) BOOL allowsRotation;
@end
@class GCExtendedGamepad;
typedef void (^GCExtendedGamepadValueChangedHandler)(GCExtendedGamepad *gamepad, GCControllerElement *element);
API_AVAILABLE(ios(7.0))
@interface GCExtendedGamepad : GCPhysicalInputProfile
@property (nonatomic, readonly, weak) GCController *controller;
@property (nonatomic, copy, nullable) GCExtendedGamepadValueChangedHandler valueChangedHandler;
@property (nonatomic, readonly) GCControllerDirectionPad *dpad;
@property (nonatomic, readonly) GCControllerButtonInput *buttonA;
@property (nonatomic, readonly) GCControllerButtonInput *buttonB;
@property (nonatomic, readonly) GCControllerButtonInput *buttonX;
@property (nonatomic, readonly) GCControllerButtonInput *buttonY;
@property (nonatomic, readonly) GCControllerButtonInput *buttonMenu API_AVAILABLE(ios(13.0));
@property (nonatomic, readonly, nullable) GCControllerButtonInput *buttonOptions API_AVAILABLE(ios(13.0));
@property (nonatomic, readonly, nullable) GCControllerButtonInput *buttonHome API_AVAILABLE(ios(14.0));
@property (nonatomic, readonly) GCControllerDirectionPad *leftThumbstick;
@property (nonatomic, readonly) GCControllerDirectionPad *rightThumbstick;
@property (nonatomic, readonly) GCControllerButtonInput *leftShoulder;
@property (nonatomic, readonly) GCControllerButtonInput *rightShoulder;
@property (nonatomic, readonly) GCControllerButtonInput *leftTrigger;
@property (nonatomic, readonly) GCControllerButtonInput *rightTrigger;
@property (nonatomic, readonly, nullable) GCControllerButtonInput *leftThumbstickButton API_AVAILABLE(ios(12.1));
@property (nonatomic, readonly, nullable) GCControllerButtonInput *rightThumbstickButton API_AVAILABLE(ios(12.1));
@end
/* An Xbox wireless controller's extended gamepad profile, with its paddle
   buttons and share button. */
API_AVAILABLE(ios(14.0))
@interface GCXboxGamepad : GCExtendedGamepad
@property (nonatomic, readonly, nullable) GCControllerButtonInput *paddleButton1;
@property (nonatomic, readonly, nullable) GCControllerButtonInput *paddleButton2;
@property (nonatomic, readonly, nullable) GCControllerButtonInput *paddleButton3;
@property (nonatomic, readonly, nullable) GCControllerButtonInput *paddleButton4;
@property (nonatomic, readonly, nullable) GCControllerButtonInput *buttonShare API_AVAILABLE(ios(15.0));
@end
NS_ASSUME_NONNULL_END
