/* cerise: UIAccessibilityIdentification adoption. */
#import <Foundation/Foundation.h>
#import <UIKit/UIAccessibility.h>
#import <UIKit/UIView.h>
#import <UIKit/UIImage.h>
NS_ASSUME_NONNULL_BEGIN
@interface UIView (UIAccessibility) <UIAccessibilityIdentification>
@end
@interface UIImage (UIAccessibility) <UIAccessibilityIdentification>
@end
@interface UIView (UIAccessibilityInvertColors)
@property (nonatomic, readwrite) BOOL accessibilityIgnoresInvertColors;
@end
NS_ASSUME_NONNULL_END
