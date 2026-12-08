/* cerise: UIPressesEvent. */
#import <Foundation/Foundation.h>
#import <UIKit/UIEvent.h>
#import <UIKit/UIPress.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(9.0))
@interface UIPressesEvent : UIEvent
@property (nonatomic, readonly) NSSet<UIPress *> *allPresses;
- (NSSet<UIPress *> *)pressesForGestureRecognizer:(UIGestureRecognizer *)gesture;
@end
NS_ASSUME_NONNULL_END
