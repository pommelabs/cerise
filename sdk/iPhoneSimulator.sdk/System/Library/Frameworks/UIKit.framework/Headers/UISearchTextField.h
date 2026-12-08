/* cerise: UISearchTextField. */
#import <UIKit/UITextField.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.0))
@interface UISearchTextField : UITextField
@property (nonatomic, readwrite, strong, nullable) UIColor *tokenBackgroundColor;
@property (nonatomic, readwrite, assign) BOOL allowsDeletingTokens;
@property (nonatomic, readwrite, assign) BOOL allowsCopyingTokens;
@end
NS_ASSUME_NONNULL_END
