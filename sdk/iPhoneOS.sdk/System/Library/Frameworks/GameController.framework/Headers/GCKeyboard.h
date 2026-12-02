/* cerise: GCKeyboard, a hardware keyboard as a game input device. */
#import <GameController/GCExtern.h>
#import <GameController/GCController.h>
NS_ASSUME_NONNULL_BEGIN
GAMECONTROLLER_EXTERN NSNotificationName const GCKeyboardDidConnectNotification API_AVAILABLE(ios(14.0));
GAMECONTROLLER_EXTERN NSNotificationName const GCKeyboardDidDisconnectNotification API_AVAILABLE(ios(14.0));
API_AVAILABLE(ios(14.0))
@interface GCKeyboard : NSObject <GCDevice>
@property (class, atomic, strong, readonly, nullable) GCKeyboard *coalescedKeyboard;
@property (nonatomic, readonly, nullable) NSString *vendorName;
@property (nonatomic, readonly) NSString *productCategory;
@end
NS_ASSUME_NONNULL_END
