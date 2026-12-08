/* cerise: UIToolbarAppearance. */
#import <UIKit/UIBarAppearance.h>
#import <UIKit/UIBarButtonItemAppearance.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.0))
@interface UIToolbarAppearance : UIBarAppearance
@property (nonatomic, readwrite, copy) UIBarButtonItemAppearance *buttonAppearance;
@property (nonatomic, readwrite, copy) UIBarButtonItemAppearance *prominentButtonAppearance API_AVAILABLE(ios(26.0));
@property (nonatomic, readwrite, copy) UIBarButtonItemAppearance *doneButtonAppearance;
@end
NS_ASSUME_NONNULL_END
