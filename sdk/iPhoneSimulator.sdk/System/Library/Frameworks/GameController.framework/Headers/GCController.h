/* cerise: GCController. A subset: discovering controllers, their player
   index and light, and their physical input profile. */
#import <GameController/GCExtern.h>
#import <GameController/GCControllerElements.h>
#import <GameController/GCColor.h>
#import <GameController/GCGamepads.h>
NS_ASSUME_NONNULL_BEGIN
GAMECONTROLLER_EXTERN NSNotificationName const GCControllerDidConnectNotification API_AVAILABLE(ios(7.0));
GAMECONTROLLER_EXTERN NSNotificationName const GCControllerDidDisconnectNotification API_AVAILABLE(ios(7.0));
GAMECONTROLLER_EXTERN NSNotificationName const GCControllerDidBecomeCurrentNotification API_AVAILABLE(ios(14.0));
GAMECONTROLLER_EXTERN NSNotificationName const GCControllerDidStopBeingCurrentNotification API_AVAILABLE(ios(14.0));
typedef NS_ENUM(NSInteger, GCControllerPlayerIndex) {
    GCControllerPlayerIndexUnset = -1,
    GCControllerPlayerIndex1 = 0,
    GCControllerPlayerIndex2,
    GCControllerPlayerIndex3,
    GCControllerPlayerIndex4,
};
API_AVAILABLE(ios(14.0))
@interface GCDeviceLight : NSObject
@property (nonatomic, strong) GCColor *color;
@end
@protocol GCDevice <NSObject>
@property (nonatomic, readonly, nullable) NSString *vendorName;
@property (nonatomic, readonly) NSString *productCategory API_AVAILABLE(ios(13.0));
@end
@class GCHaptics;
API_AVAILABLE(ios(7.0))
@interface GCController : NSObject <GCDevice>
@property (class, atomic, strong, readonly, nullable) GCController *current API_AVAILABLE(ios(14.0));
@property (atomic, copy, nullable) void (^controllerPausedHandler)(GCController *controller);
@property (nonatomic, readonly, getter=isAttachedToDevice) BOOL attachedToDevice;
@property (nonatomic) GCControllerPlayerIndex playerIndex;
@property (nonatomic, retain, readonly, nullable) GCDeviceLight *light API_AVAILABLE(ios(14.0));
@property (nonatomic, retain, readonly, nullable) GCHaptics *haptics API_AVAILABLE(ios(14.0));
@property (nonatomic, readonly, nullable) NSString *vendorName;
@property (nonatomic, readonly) NSString *productCategory API_AVAILABLE(ios(13.0));
@property (nonatomic, retain, readonly, nullable) GCMicroGamepad *microGamepad API_AVAILABLE(ios(10.0));
@property (nonatomic, retain, readonly, nullable) GCExtendedGamepad *extendedGamepad;
@property (nonatomic, retain, readonly) GCPhysicalInputProfile *physicalInputProfile API_AVAILABLE(ios(14.0));
+ (NSArray<GCController *> *)controllers;
+ (void)startWirelessControllerDiscoveryWithCompletionHandler:(nullable void (^)(void))completionHandler;
+ (void)stopWirelessControllerDiscovery;
@end
NS_ASSUME_NONNULL_END
