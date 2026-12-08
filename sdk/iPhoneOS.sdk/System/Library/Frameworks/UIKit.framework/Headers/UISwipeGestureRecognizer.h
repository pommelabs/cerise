/* cerise: UISwipeGestureRecognizer. */
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIGestureRecognizer.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_OPTIONS(NSUInteger, UISwipeGestureRecognizerDirection) {
    UISwipeGestureRecognizerDirectionRight = 1,
    UISwipeGestureRecognizerDirectionLeft = 2,
    UISwipeGestureRecognizerDirectionUp = 4,
    UISwipeGestureRecognizerDirectionDown = 8,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(3.2))
@interface UISwipeGestureRecognizer : UIGestureRecognizer
@property (nonatomic) NSUInteger numberOfTouchesRequired;
@property (nonatomic) UISwipeGestureRecognizerDirection direction;
@end
NS_ASSUME_NONNULL_END
