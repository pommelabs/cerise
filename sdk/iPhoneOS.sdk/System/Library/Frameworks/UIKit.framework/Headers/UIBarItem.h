/* cerise: UIBarItem. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIGeometry.h>
#import <UIKit/UIAppearance.h>
#import <UIKit/UIControl.h>
#import <UIKit/UIAccessibility.h>
NS_ASSUME_NONNULL_BEGIN
@class UIImage;
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIBarItem : NSObject <NSCoding, UIAppearance, UIAccessibilityIdentification>
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
@property (nonatomic, getter=isEnabled) BOOL enabled;
@property (nullable, nonatomic, copy) NSString *title;
@property (nullable, nonatomic, strong) UIImage *image;
@property (nullable, nonatomic, strong) UIImage *landscapeImagePhone API_AVAILABLE(ios(5.0));
@property (nullable, nonatomic, strong) UIImage *largeContentSizeImage API_AVAILABLE(ios(11.0));
@property (nonatomic) UIEdgeInsets imageInsets;
@property (nonatomic) UIEdgeInsets landscapeImagePhoneInsets API_AVAILABLE(ios(5.0));
@property (nonatomic) UIEdgeInsets largeContentSizeImageInsets API_AVAILABLE(ios(11.0));
@property (nonatomic) NSInteger tag;
@property (nullable, nonatomic, copy) NSString *accessibilityIdentifier;
- (void)setTitleTextAttributes:(nullable NSDictionary<NSAttributedStringKey, id> *)attributes forState:(UIControlState)state UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
- (nullable NSDictionary<NSAttributedStringKey, id> *)titleTextAttributesForState:(UIControlState)state UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
@end
NS_ASSUME_NONNULL_END
