/* cerise: UISearchTextField. */
#import <UIKit/UITextField.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UISearchTextField : UITextField
@property (nonatomic, readwrite, strong, nullable) UIColor *tokenBackgroundColor;
@property (nonatomic, readwrite, assign) BOOL allowsDeletingTokens;
@property (nonatomic, readwrite, assign) BOOL allowsCopyingTokens;
@end
NS_ASSUME_NONNULL_END
