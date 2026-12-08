/* cerise: UITapGestureRecognizer. */
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIGestureRecognizer.h>
NS_ASSUME_NONNULL_BEGIN

UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(3.2))
@interface UITapGestureRecognizer : UIGestureRecognizer
@property (nonatomic) NSUInteger numberOfTapsRequired;
@property (nonatomic) NSUInteger numberOfTouchesRequired;
@property (nonatomic) UIEventButtonMask buttonMaskRequired API_AVAILABLE(ios(13.4));
@end
NS_ASSUME_NONNULL_END
