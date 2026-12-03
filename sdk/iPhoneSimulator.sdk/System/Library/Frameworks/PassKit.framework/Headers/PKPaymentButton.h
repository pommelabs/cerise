/* cerise: PKPaymentButton, the standard Apple Pay button. */
#import <UIKit/UIKit.h>
#import <PassKit/PKConstants.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, PKPaymentButtonStyle) {
    PKPaymentButtonStyleWhite = 0,
    PKPaymentButtonStyleWhiteOutline,
    PKPaymentButtonStyleBlack,
    PKPaymentButtonStyleAutomatic API_AVAILABLE(ios(14.0)),
} API_AVAILABLE(ios(8.3));
typedef NS_ENUM(NSInteger, PKPaymentButtonType) {
    PKPaymentButtonTypePlain = 0,
    PKPaymentButtonTypeBuy,
    PKPaymentButtonTypeSetUp API_AVAILABLE(ios(9.0)),
    PKPaymentButtonTypeInStore API_AVAILABLE(ios(10.0)),
    PKPaymentButtonTypeDonate API_AVAILABLE(ios(10.2)),
    PKPaymentButtonTypeCheckout API_AVAILABLE(ios(12.0)),
    PKPaymentButtonTypeBook API_AVAILABLE(ios(12.0)),
    PKPaymentButtonTypeSubscribe API_AVAILABLE(ios(12.0)),
} API_AVAILABLE(ios(8.3));
PK_EXTERN API_AVAILABLE(ios(8.3))
@interface PKPaymentButton : UIButton
+ (instancetype)buttonWithType:(PKPaymentButtonType)buttonType style:(PKPaymentButtonStyle)buttonStyle;
- (instancetype)initWithPaymentButtonType:(PKPaymentButtonType)type paymentButtonStyle:(PKPaymentButtonStyle)style NS_DESIGNATED_INITIALIZER API_AVAILABLE(ios(9.0));
@property (nonatomic, assign) CGFloat cornerRadius API_AVAILABLE(ios(12.0));
@end
NS_ASSUME_NONNULL_END
