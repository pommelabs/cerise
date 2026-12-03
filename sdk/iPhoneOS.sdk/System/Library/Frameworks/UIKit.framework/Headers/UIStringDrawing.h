/* cerise: UIStringDrawing. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/NSStringDrawing.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, UIBaselineAdjustment) {
    UIBaselineAdjustmentAlignBaselines = 0,
    UIBaselineAdjustmentAlignCenters = 1,
    UIBaselineAdjustmentNone = 2,
};
/* The text attribute keys bars and buttons took before NSAttributedString
   keys replaced them. */
UIKIT_EXTERN NSString *const UITextAttributeFont API_DEPRECATED_WITH_REPLACEMENT("NSFontAttributeName", ios(5.0, 7.0));
UIKIT_EXTERN NSString *const UITextAttributeTextColor API_DEPRECATED_WITH_REPLACEMENT("NSForegroundColorAttributeName", ios(5.0, 7.0));
UIKIT_EXTERN NSString *const UITextAttributeTextShadowColor API_DEPRECATED_WITH_REPLACEMENT("NSShadowAttributeName", ios(5.0, 7.0));
UIKIT_EXTERN NSString *const UITextAttributeTextShadowOffset API_DEPRECATED_WITH_REPLACEMENT("NSShadowAttributeName", ios(5.0, 7.0));
NS_ASSUME_NONNULL_END
