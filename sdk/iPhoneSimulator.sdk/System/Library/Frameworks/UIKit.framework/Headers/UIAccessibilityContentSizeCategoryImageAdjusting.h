/* cerise: UIAccessibilityContentSizeCategoryImageAdjusting, by which buttons
   and image views enlarge their images for the larger accessibility text
   sizes. Written from Apple's UIKit documentation. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIButton.h>
#import <UIKit/UIImageView.h>
NS_ASSUME_NONNULL_BEGIN
NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(11.0))
@protocol UIAccessibilityContentSizeCategoryImageAdjusting <NSObject>
/* Whether the image grows with the accessibility content size categories. */
@property (nonatomic) BOOL adjustsImageSizeForAccessibilityContentSizeCategory;
@end
@interface UIButton (UIAccessibilityContentSizeCategoryImageAdjusting) <UIAccessibilityContentSizeCategoryImageAdjusting>
@end
@interface UIImageView (UIAccessibilityContentSizeCategoryImageAdjusting) <UIAccessibilityContentSizeCategoryImageAdjusting>
@end
NS_ASSUME_NONNULL_END
