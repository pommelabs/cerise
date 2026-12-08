/* cerise: UIPress. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class UIWindow, UIResponder, UIGestureRecognizer, UIKey;
typedef NS_ENUM(NSInteger, UIPressPhase) {
    UIPressPhaseBegan = 0,
    UIPressPhaseChanged = 1,
    UIPressPhaseStationary = 2,
    UIPressPhaseEnded = 3,
    UIPressPhaseCancelled = 4,
};
typedef NS_ENUM(NSInteger, UIPressType) {
    UIPressTypeUpArrow = 0,
    UIPressTypeDownArrow = 1,
    UIPressTypeLeftArrow = 2,
    UIPressTypeRightArrow = 3,
    UIPressTypeSelect = 4,
    UIPressTypeMenu = 5,
    UIPressTypePlayPause = 6,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(9.0))
@interface UIPress : NSObject
@property (nonatomic, readonly) NSTimeInterval timestamp;
@property (nonatomic, readonly) UIPressPhase phase;
@property (nonatomic, readonly) UIPressType type;
@property (nullable, nonatomic, readonly) UIWindow *window;
@property (nullable, nonatomic, readonly) UIResponder *responder;
@property (nullable, nonatomic, readonly, copy) NSArray<UIGestureRecognizer *> *gestureRecognizers;
@property (nonatomic, readonly) CGFloat force;
@property (nullable, nonatomic, readonly) UIKey *key;
@end
NS_ASSUME_NONNULL_END
