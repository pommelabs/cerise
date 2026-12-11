/* cerise: controller elements: buttons and axes. */
#import <GameController/GCExtern.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, GCSystemGestureState) {
    GCSystemGestureStateEnabled = 0,
    GCSystemGestureStateAlwaysReceive,
    GCSystemGestureStateDisabled,
} NS_SWIFT_NAME(GCControllerElement.SystemGestureState) API_AVAILABLE(ios(14.0));
API_AVAILABLE(ios(7.0))
@interface GCControllerElement : NSObject
@property (nonatomic, readonly, getter=isBoundToSystemGesture) BOOL boundToSystemGesture API_AVAILABLE(ios(14.0));
@property (nonatomic) GCSystemGestureState preferredSystemGestureState API_AVAILABLE(ios(14.0));
@property (nonatomic, readonly, nullable) GCControllerElement *collection;
@property (nonatomic, readonly, getter=isAnalog) BOOL analog;
@property (nonatomic, copy, nullable) NSString *localizedName API_AVAILABLE(ios(14.0));
@property (nonatomic, copy, nullable) NSString *sfSymbolsName API_AVAILABLE(ios(14.0));
@end
@class GCControllerButtonInput, GCControllerAxisInput;
typedef void (^GCControllerButtonValueChangedHandler)(GCControllerButtonInput *button, float value, BOOL pressed);
typedef void (^GCControllerAxisValueChangedHandler)(GCControllerAxisInput *axis, float value);
API_AVAILABLE(ios(7.0))
@interface GCControllerButtonInput : GCControllerElement
@property (nonatomic, copy, nullable) GCControllerButtonValueChangedHandler valueChangedHandler;
@property (nonatomic, copy, nullable) GCControllerButtonValueChangedHandler pressedChangedHandler API_AVAILABLE(ios(8.0));
@property (nonatomic, readonly) float value;
@property (nonatomic, readonly, getter=isPressed) BOOL pressed;
@property (nonatomic, readonly, getter=isTouched) BOOL touched API_AVAILABLE(ios(14.0));
- (void)setValue:(float)value API_AVAILABLE(ios(13.0));
@end
API_AVAILABLE(ios(7.0))
@interface GCControllerAxisInput : GCControllerElement
@property (nonatomic, copy, nullable) GCControllerAxisValueChangedHandler valueChangedHandler;
@property (nonatomic, readonly) float value;
- (void)setValue:(float)value API_AVAILABLE(ios(13.0));
@end
NS_ASSUME_NONNULL_END
